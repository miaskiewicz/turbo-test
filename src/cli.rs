//! The `turbo-test` CLI driver — the body of `src/bin/turbo_test.rs`, split into testable pieces.
//!
//! Runs test files across N worker threads, each with its own V8 isolate booted from the
//! single shared framework snapshot (spec §4). Work-stealing via an atomic cursor balances
//! load; files are ordered slowest-first from persisted historical durations (duration-aware
//! scheduling) so the longest files start first and workers drain evenly. Results are
//! returned in-process (no IPC serialization needed for the thread model).
//!
//! Layout: [`parse_args`] turns the launcher's effective argv into [`Options`] (no side effects),
//! [`execute_file`] runs one file with the panic guard + transient/fresh-isolate retries against an
//! injectable [`Engine`], [`run_files`] is the worker pool, and the `render_*` / [`footer`] /
//! [`summary`] functions are the pure reporters. [`run`] glues them together and returns the
//! process exit code; the binary is a thin `exit(main_with_args(argv))` wrapper.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::Instant;

use crate::coverage;
use crate::runner::{self, TestCase, TestReport};

/// What running one test file produced: a report, or a load error message.
pub type FileOutcome = Result<TestReport, String>;

/// Printed (to stderr, exit 2) when no test files remain after argument parsing.
pub const USAGE: &str =
    "usage: turbo-test [--jobs N] [--shard i/n] [--reporter json] <file.test.ts> [more...]";

/// One test file's outcome, as the reporters consume it.
#[derive(Debug, Clone)]
pub struct FileResult {
    /// Index into the (sharded) file list.
    pub idx: usize,
    /// The default reporter's `PASS`/`FAIL`/`ERROR` line (with `✗ failure` continuation lines).
    pub line: String,
    pub passed: u32,
    pub failed: u32,
    pub load_error: bool,
    /// The file failed: it failed to load, a test failed, or a suite / file-level error was
    /// reported (a throwing `beforeAll` / `afterAll`, an empty `describe`) with no failed test.
    pub failed_file: bool,
    /// Load-error message (for the synthetic JUnit/TAP failing case); empty otherwise.
    pub error_msg: String,
    /// The JSON `message` of a file that loaded: its first file-level (top-level hook) error's
    /// message, else empty (turbo-test#426).
    pub file_message: String,
    /// Per-test cases (name/status/duration/message) for the per-testcase reporters.
    pub tests: Vec<TestCase>,
    /// One state per `describe` block ("pass" / "fail" / "skip" / "todo"), for the JSON counts.
    pub suites: Vec<String>,
    /// The file's snapshot counts, for the JSON report's `snapshot` summary.
    pub snapshot: Option<runner::SnapshotResult>,
    pub setup_us: f64,
    pub dur_ms: f64,
    /// The suites whose hooks failed (junit test cases of their own).
    pub suite_errors: Vec<runner::SuiteError>,
    /// The describes without tasks (runner `TestReport::empty_suites`, TAP).
    pub empty_suites: Vec<String>,
    /// The error a file failed to load with, when the runner saw one (junit's `<failure>`).
    pub load_error_info: Option<crate::failure::ErrorInfo>,
    /// Its console output: (`stdout` / `stderr`, the test's or suite's name path or `""` for
    /// the file, content), for vitest's human reporters.
    pub logs: Vec<(String, String, String)>,
    /// ms its tests waited on timers (the drive loop's clock jumps, turbo-test#95): vitest's
    /// file duration counts them.
    pub waited_ms: f64,
    /// Run-level errors: fail the process/history without rewriting Vitest test or suite states.
    pub unhandled_errors: Vec<String>,
    pub(crate) dependencies: Option<crate::run_history::Fingerprints>,
}

/// Which reporter to emit. Anything turbo-test does not implement is accepted-and-ignored and
/// falls back to `Default` (the text reporter) — never an error (vitest-compat requirement).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reporter {
    Default,
    Dot,
    Json,
    Junit,
    JestJunit,
    Html,
    Silent,
    Unsupported,
    Tap,
    TapFlat,
    Verbose,
}

impl Reporter {
    /// The reporter named by a `--reporter` value (`None` = the flag had no value).
    pub fn parse(v: Option<&str>) -> Reporter {
        if let Some(reporter) = v.and_then(crate::plugin_reporters::parse) {
            return reporter;
        }
        match v {
            Some("json") => Reporter::Json,
            Some("junit") => Reporter::Junit,
            Some("tap") => Reporter::Tap,
            Some("tap-flat") => Reporter::TapFlat,
            Some("verbose") => Reporter::Verbose,
            Some("dot") => Reporter::Dot,
            _ => Reporter::Default,
        }
    }

    /// `json/junit/tap` are machine artifacts — stdout carries only the artifact (the human
    /// summary line goes to stderr). `default/dot/verbose` are human reporters (stdout).
    pub fn is_artifact(self) -> bool {
        matches!(
            self,
            Reporter::Json
                | Reporter::Junit
                | Reporter::JestJunit
                | Reporter::Html
                | Reporter::Tap
                | Reporter::TapFlat
        )
    }
}

/// A coverage-configuration call requested by a `--coverage*` flag, applied in argv order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CoverageOp {
    Enable,
    OutDir(String),
    Thresholds(String),
    PerFile,
    All,
    Reporters(String),
    Include(String),
    Exclude(String),
}

impl CoverageOp {
    /// Apply this op to the process-global coverage configuration.
    pub fn apply(&self) {
        match self {
            CoverageOp::Enable => coverage::enable(),
            CoverageOp::OutDir(d) => coverage::set_out_dir(d),
            CoverageOp::Thresholds(v) => coverage::set_thresholds(v),
            CoverageOp::PerFile => coverage::set_per_file(true),
            CoverageOp::All => coverage::set_all(true),
            CoverageOp::Reporters(v) => coverage::set_reporters(v),
            CoverageOp::Include(v) => coverage::add_include(v),
            CoverageOp::Exclude(v) => coverage::add_exclude(v),
        }
    }
}

/// The runner-side options parsed from the launcher's effective argv.
#[derive(Debug, PartialEq)]
pub struct Options {
    pub files: Vec<PathBuf>,
    pub jobs: usize,
    pub shard: Option<(usize, usize)>,
    pub reporter: Reporter,
    /// `--reporter` was given (without it, vitest picks its agent reporter under an AI agent).
    pub reporter_explicit: bool,
    pub output_file: Option<String>,
    /// `--bail N`: stop pulling new files once cumulative failed tests >= N (0 = disabled).
    pub bail: usize,
    /// `--allowOnly` / `--no-allowOnly` (the last one given); `None` is vitest's default,
    /// `!isCI` (`crate::ci`): a `.only` fails on CI (turbo-test#75).
    pub allow_only: Option<bool>,
    /// Vitest opt-out: keep diagnostics but do not fail solely for run-level errors.
    pub ignore_unhandled_errors: Option<bool>,
    /// Env vars the runtime reads (`TURBO_TEST_TIMEOUT`, …), set in this order before the run.
    pub env: Vec<(&'static str, String)>,
    /// Coverage configuration calls, applied in this order before the run.
    pub coverage: Vec<CoverageOp>,
    /// `ignoring unsupported flag` warnings, printed to stderr in this order.
    pub warnings: Vec<String>,
}

/// Default worker count = `TURBO_JOBS` when it parses, else host logical cores. (Reducing this
/// to leave headroom for V8's GC helper threads looked like a big win on a warm 40-file
/// microbench but REGRESSED the full suite badly: +75% on a 431-file run — with the whole cold
/// suite in flight, all cores stay productively busy and the GC helpers are mostly idle, so fewer
/// workers just leaves cores empty. Lesson: measure parallelism changes on the FULL suite, never
/// a subset. A prior 0.8.1-RC patch capped this at 12 as a safety net for a payroll-app
/// scale regression that was later root-caused and fixed in `__runTest` [whole-body try/finally
/// made V8 compile a heavier async state machine], so the cap is unnecessary and removed.) An
/// explicit `--jobs` flag still wins (see [`parse_args`]).
pub fn default_jobs(turbo_jobs: Option<&str>) -> usize {
    turbo_jobs.and_then(|v| v.parse().ok()).unwrap_or_else(|| {
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4)
    })
}

/// Value-taking vitest flags with no effect on turbo-test (their value is consumed and dropped).
const IGNORED_VALUE_FLAGS: [&str; 4] = ["--pool", "--mode", "--project", "--exclude"];

/// Whether `key` (the part of a `--key=value` token before the first `=`) is a runner value flag,
/// so the token is its inline form rather than an unknown flag.
fn takes_inline_value(key: &str) -> bool {
    key.starts_with("--")
        && (crate::launcher::VALUE_FLAGS.contains(&key)
            || IGNORED_VALUE_FLAGS.contains(&key)
            || key == "--dangerouslyIgnoreUnhandledErrors")
}

/// Parse the runner flags + test files (the launcher already consumed its own flags and resolved
/// the file set). Pure: env vars, coverage calls and warnings are returned, not applied.
pub fn parse_args<I: IntoIterator<Item = String>>(argv: I, default_jobs: usize) -> Options {
    let mut o = Options {
        files: Vec::new(),
        jobs: default_jobs,
        shard: None,
        reporter: Reporter::Default,
        reporter_explicit: false,
        output_file: None,
        bail: 0,
        allow_only: None,
        ignore_unhandled_errors: None,
        env: Vec::new(),
        coverage: Vec::new(),
        warnings: Vec::new(),
    };
    let mut args = argv.into_iter();
    while let Some(a) = args.next() {
        // `--flag=value` (vitest/cac accept it for every value flag) is the one-token form of
        // `--flag value`: split it so both forms share one arm. The inline value is the WHOLE
        // value (`--testNamePattern=a=b` → `a=b`) and the next token is never consumed for it.
        let (key, mut inline) = match a.split_once('=') {
            Some((k, v)) if takes_inline_value(k) => (k.to_string(), Some(v.to_string())),
            _ => (a.clone(), None),
        };
        let mut value = || inline.take().or_else(|| args.next());
        match key.as_str() {
            // `--maxWorkers N` is vitest's name for the worker count → maps to --jobs.
            "--jobs" | "-j" | "--maxWorkers" => {
                o.jobs = value().and_then(|v| v.parse().ok()).unwrap_or(o.jobs)
            }
            // turbo-test has no minimum-worker concept; accept-and-ignore the value (documented).
            "--minWorkers" => {
                let _ = value();
            }
            // `--testTimeout N` → default per-test timeout (ms); runtime reads __TT_DEFAULT_TIMEOUT.
            "--testTimeout" => push_u64_env(&mut o.env, "TURBO_TEST_TIMEOUT", value()),
            // `--hookTimeout N` → default hook timeout (ms): __TT_HOOK_TIMEOUT (turbo-test#255)
            "--hookTimeout" => push_u64_env(&mut o.env, "TURBO_HOOK_TIMEOUT", value()),
            // `--maxConcurrency N` / `--sequence.concurrent` → how many concurrent tests run at
            // once / every test concurrent (turbo-test#256)
            "--maxConcurrency" => push_u64_env(&mut o.env, "TURBO_MAX_CONCURRENCY", value()),
            "--sequence.concurrent" => o.env.push(("TURBO_SEQUENCE_CONCURRENT", "1".to_string())),
            // `--retry N` → global default retry count; runtime reads __TT_DEFAULT_RETRY.
            "--retry" => push_u64_env(&mut o.env, "TURBO_TEST_RETRY", value()),
            // `--bail N` → stop the run after N failed tests total (cross-worker, file-granular).
            "--bail" => o.bail = value().and_then(|v| v.parse().ok()).unwrap_or(0),
            // `--silent` → suppress test console.* output; runtime reads __TT_SILENT.
            "--dangerouslyIgnoreUnhandledErrors" => {
                o.ignore_unhandled_errors = Some(inline.take().as_deref() != Some("false"));
            }
            "--no-dangerouslyIgnoreUnhandledErrors" => o.ignore_unhandled_errors = Some(false),
            "--silent" => o.env.push(("TURBO_TEST_SILENT", "1".to_string())),
            "--chrome-media" => o.env.push(("TURBO_CHROME_MEDIA", "1".to_string())),
            "--no-chrome-media" => o.env.push(("TURBO_CHROME_MEDIA", "0".to_string())),
            "--css-transitions" => o.env.push(("TURBO_CSS_TRANSITIONS", "1".to_string())),
            "--no-css-transitions" => o.env.push(("TURBO_CSS_TRANSITIONS", "0".to_string())),
            // `--compat jest|vitest|auto`: which runner's behaviour where they differ (`.each`
            // titles, …); `auto` (the default) detects it per file from the nearest config.
            "--compat" => push_compat(&mut o, value()),
            // `--node-features 22|24|26` (default 22) — which Node version's behaviour
            // baseline-vs-opt-in toggles select at runtime (turbo-test#453). The runtime reads
            // globalThis.__ttNodeFeatures at site-of-use so the flag is live per run.
            "--node-features" => push_node_features(&mut o, value()),
            "--zero-delay-timers" => o.env.push(("TURBO_ZERO_DELAY_TIMERS", "1".to_string())),
            "--no-zero-delay-timers" => o.env.push(("TURBO_ZERO_DELAY_TIMERS", "0".to_string())),
            // `--allowOnly` / `--no-allowOnly` → permit or forbid `.only` tests (default: !isCI).
            "--allowOnly" => o.allow_only = Some(true),
            "--no-allowOnly" => o.allow_only = Some(false),
            "--shard" => {
                o.shard = value().as_deref().and_then(parse_shard).or(o.shard);
            }
            // `--reporter <r>`: select an output reporter. Implemented: default, dot, json,
            // junit, tap, verbose. Any other value (html, tap-flat, hanging-process, …) is
            // accepted-and-ignored → falls back to the text reporter (never an error).
            "--reporter" | "--reporters" => {
                o.reporter = Reporter::parse(value().as_deref());
                o.reporter_explicit = true;
            }
            // `--outputFile <path>`: write the active reporter's output to a file (vitest writes
            // the reporter artifact here — JUnit XML, TAP, JSON). Text/dot/verbose still print.
            "--outputFile" | "--output-file" => o.output_file = value(),
            // `-t <re>` / `--testNamePattern <re>` — run only tests whose full `describe > it`
            // name matches the regex (vitest semantics: unanchored, case-sensitive). Plumbed to
            // the runtime via env → `globalThis.__TT_NAME_PATTERN` (see runner bootstrap).
            "-t" | "--testNamePattern" => {
                push_optional_env(&mut o.env, "TURBO_TEST_NAME_PATTERN", value());
            }
            // `--tagsFilter <expr>` (also `--tags-filter`, repeatable: every expression must
            // match) — run only the tests whose tags satisfy it. Plumbed via env →
            // `globalThis.__TT_TAGS_FILTER`; the runtime parses it (vitest's test tags).
            "--tagsFilter" | "--tags-filter" => push_tags_filter(&mut o.env, value()),
            // `--strictTags` / `--no-strictTags` (also kebab-case): whether a test tag the
            // config does not define is an error (vitest's default: it is).
            "--strictTags" | "--strict-tags" => o.env.push((STRICT_TAGS_ENV, "1".to_string())),
            "--no-strictTags" | "--no-strict-tags" => {
                o.env.push((STRICT_TAGS_ENV, "0".to_string()))
            }
            // `--includeTaskLocation`: record each test's location (`location` in the JSON report).
            "--includeTaskLocation" => o.env.push(("TURBO_TASK_LOCATION", "1".to_string())),
            // `-u` / `--update` — write missing/changed snapshots instead of failing (vitest
            // `--update`). Plumbed to the runtime via env → globalThis.__TT_UPDATE_SNAPSHOTS.
            "-u" | "--update" => o.env.push(("TURBO_UPDATE_SNAPSHOTS", "1".to_string())),
            "--coverage" => o.coverage.push(CoverageOp::Enable),
            // `--coverage-dir <path>` sets the lcov output dir (and implies --coverage).
            "--coverage-dir" => push_coverage(&mut o.coverage, CoverageOp::OutDir, value()),
            // `--coverage-thresholds lines=90,functions=80,branches=80` — gate (implies --coverage).
            "--coverage-thresholds" | "--coverage-threshold" => {
                push_coverage(&mut o.coverage, CoverageOp::Thresholds, value())
            }
            // apply thresholds to EACH reported file, not just the total.
            "--coverage-per-file" => {
                o.coverage.push(CoverageOp::Enable);
                o.coverage.push(CoverageOp::PerFile);
            }
            // `--coverage-reporter lcov,json-summary,text,html` (repeatable / comma-list).
            "--coverage-reporter" | "--coverage-reporters" => {
                push_coverage(&mut o.coverage, CoverageOp::Reporters, value())
            }
            // include/exclude globs (cwd-relative) — usually injected from vitest config by the
            // launcher.
            "--coverage-include" => push_coverage(&mut o.coverage, CoverageOp::Include, value()),
            "--coverage-exclude" => push_coverage(&mut o.coverage, CoverageOp::Exclude, value()),
            "--coverage-all" => {
                o.coverage.push(CoverageOp::Enable);
                o.coverage.push(CoverageOp::All);
            }
            // `--no-file-parallelism` (vitest: run test files serially) → jobs = 1.
            "--no-file-parallelism" => o.jobs = 1,
            // Value-taking vitest flags with no effect on a native single-run runner. Consume the
            // value (inline, or the following token — the launcher forwards flag+value together)
            // so it isn't mistaken for a test-file path.
            "--pool" | "--mode" | "--project" | "--exclude" => {
                let _ = value();
            }
            // Boolean / no-effect vitest flags — silently accepted (NOT warned) so scripts and CI
            // passing them stay quiet.
            "--run"
            | "--watch"
            | "-w"
            | "--no-watch"
            | "--logHeapUsage"
            | "--hideSkippedTests"
            | "--no-color"
            | "--color"
            | "--dom"
            | "--segfaultRetry"
            | "--printConsoleTrace"
            | "--disableConsoleIntercept" => {}
            _ if a.starts_with("--sequence")
                || a.starts_with("--inspect")
                || a.starts_with("--browser") => {}
            // Unknown `-`/`--` token: a vitest flag turbo-test does not model. Warn + ignore —
            // NEVER treat it as a test-file path (that reached the runner as a hard load-error and
            // flipped the exit code). Test files and globs never start with `-`.
            other if other.starts_with('-') => o
                .warnings
                .push(format!("turbo-test: ignoring unsupported flag '{other}'")),
            _ => o.files.push(PathBuf::from(a)),
        }
    }
    o
}

/// Env var carrying vitest's `strictTags` (`0` = tags the config does not define are allowed).
pub(crate) const STRICT_TAGS_ENV: &str = "TURBO_TEST_STRICT_TAGS";
/// Env var carrying the config's tag definitions (a JSON array).
pub(crate) const TAGS_ENV: &str = "TURBO_TEST_TAGS";
/// Env var carrying the tags filter expressions, joined with the unit separator `\u{1f}`.
pub(crate) const TAGS_FILTER_ENV: &str = "TURBO_TEST_TAGS_FILTER";

/// `--tagsFilter <expr>`: a repeated flag adds an expression to the one env value.
fn push_tags_filter(env: &mut Vec<(&'static str, String)>, v: Option<String>) {
    let Some(v) = v else { return };
    match env.iter_mut().find(|(key, _)| *key == TAGS_FILTER_ENV) {
        Some((_, joined)) => {
            joined.push('\u{1f}');
            joined.push_str(&v);
        }
        None => env.push((TAGS_FILTER_ENV, v)),
    }
}

fn push_optional_env(env: &mut Vec<(&'static str, String)>, key: &'static str, v: Option<String>) {
    if let Some(v) = v {
        env.push((key, v));
    }
}

/// `--compat <mode>` → `TURBO_TEST_COMPAT` (jest / vitest / auto, any case); another value is
/// warned about and ignored.
fn push_compat(o: &mut Options, v: Option<String>) {
    let v = v.unwrap_or_default();
    let mode = v.to_ascii_lowercase();
    if matches!(mode.as_str(), "jest" | "vitest" | "auto") {
        o.env.push(("TURBO_TEST_COMPAT", mode));
    } else {
        o.warnings.push(format!(
            "turbo-test: ignoring --compat '{v}' (expected jest, vitest or auto)"
        ));
    }
}

/// `--node-features <n>` → `TURBO_NODE_FEATURES` (`22`, `24`, `26`). Any other value is
/// warned about and ignored (the runtime then falls back to env/config/default 22).
fn push_node_features(o: &mut Options, v: Option<String>) {
    let v = v.unwrap_or_default();
    if matches!(v.as_str(), "22" | "24" | "26") {
        o.env.push(("TURBO_NODE_FEATURES", v));
    } else {
        o.warnings.push(format!(
            "turbo-test: ignoring --node-features '{v}' (expected 22, 24 or 26)"
        ));
    }
}

/// `env` gains (`key`, `v`) when `v` is a whole number.
fn push_u64_env(env: &mut Vec<(&'static str, String)>, key: &'static str, v: Option<String>) {
    // vitest's withTimeout treats `<= 0 || Infinity` as "no timeout" (turbo-test#273); forward
    // the literal `Infinity` to the runtime alongside u64 values.
    if let Some(v) = v.filter(|v| v.parse::<u64>().is_ok() || v == "Infinity") {
        env.push((key, v));
    }
}

/// `--shard i/n` as (i, n); `None` when it is not two whole numbers.
fn parse_shard(v: &str) -> Option<(usize, usize)> {
    let (i, n) = v.split_once('/')?;
    Some((i.parse().ok()?, n.parse().ok()?))
}

/// A coverage value flag: enables coverage, and records `op(v)` when it has a value.
fn push_coverage(ops: &mut Vec<CoverageOp>, op: fn(String) -> CoverageOp, v: Option<String>) {
    ops.push(CoverageOp::Enable);
    if let Some(v) = v {
        ops.push(op(v));
    }
}

/// How the reports name each file: relative to `root` (`--root`, the launcher's `TURBO_ROOT`), as
/// vitest names files relative to its root; without one, or for a file outside it, as given (the
/// launcher names discovered files relative to the working directory).
pub fn display_names(files: &[PathBuf], root: Option<&Path>) -> Vec<PathBuf> {
    files
        .iter()
        .map(|f| {
            root.and_then(|r| {
                std::path::absolute(f)
                    .ok()?
                    .strip_prefix(std::path::absolute(r).ok()?)
                    .ok()
                    .map(Path::to_path_buf)
            })
            .unwrap_or_else(|| f.clone())
        })
        .collect()
}

/// Sharding: deterministic partition by index (spec §M6). An out-of-range `i/n` keeps every file.
pub fn apply_shard(files: Vec<PathBuf>, shard: Option<(usize, usize)>) -> Vec<PathBuf> {
    if let Some((i, n)) = shard {
        if n >= 1 && i >= 1 && i <= n {
            return files
                .into_iter()
                .enumerate()
                .filter(|(k, _)| k % n == i - 1)
                .map(|(_, f)| f)
                .collect();
        }
    }
    files
}

/// Where the per-file duration history lives (`<tmp>/turbo-test-cache/durations.tsv`).
pub fn durations_path() -> PathBuf {
    std::env::temp_dir()
        .join("turbo-test-cache")
        .join("durations.tsv")
}

/// Load the `path\tms` duration history (missing file / malformed lines → ignored). `f64` parsing
/// accepts `NaN`/`inf`; such entries are malformed too (a hand-edited or corrupt cache) → ignored.
pub fn load_durations(path: &Path) -> HashMap<String, f64> {
    let mut m = HashMap::new();
    if let Ok(s) = std::fs::read_to_string(path) {
        for line in s.lines() {
            if let Some((p, d)) = line.split_once('\t') {
                if let Some(ms) = d.parse::<f64>().ok().filter(|ms| ms.is_finite()) {
                    m.insert(p.to_string(), ms);
                }
            }
        }
    }
    m
}

/// Persist the duration history (best effort: errors are ignored).
pub fn save_durations(path: &Path, m: &HashMap<String, f64>) {
    let _ = std::fs::create_dir_all(path.parent().unwrap());
    let mut out = String::new();
    for (p, d) in m {
        out.push_str(&format!("{p}\t{d}\n"));
    }
    let _ = std::fs::write(path, out);
}

/// Duration-aware order: slowest historical first (unknown = 0 ms; ties keep argv order —
/// work-stealing handles the rest). Returns indices into `files`. `total_cmp`, not
/// `partial_cmp().unwrap()`: a non-finite duration (which `load_durations` already drops) must
/// never panic the run.
pub fn schedule_order(files: &[PathBuf], hist: &HashMap<String, f64>) -> Vec<usize> {
    let mut order: Vec<usize> = (0..files.len()).collect();
    order.sort_by(|&a, &b| {
        let da = hist.get(&history_key(&files[a])).copied().unwrap_or(0.0);
        let db = hist.get(&history_key(&files[b])).copied().unwrap_or(0.0);
        db.total_cmp(&da)
    });
    order
}

/// A file's absolute path: its duration-history key and its JSON report name (the launcher names
/// files relative to the working directory; the history is shared by runs from any directory).
/// Only an empty path has none: it is empty.
fn history_key(f: &Path) -> String {
    std::path::absolute(f)
        .unwrap_or_default()
        .to_string_lossy()
        .to_string()
}

/// The history to persist after a run: the old one with every file that ran updated.
pub fn update_history(
    mut hist: HashMap<String, f64>,
    files: &[PathBuf],
    res: &[FileResult],
) -> HashMap<String, f64> {
    for r in res {
        hist.insert(history_key(&files[r.idx]), r.dur_ms);
    }
    hist
}

/// The test-execution hooks [`execute_file`] / [`run_files`] drive. [`Engine::v8`] is the real
/// runner; tests substitute scripted closures.
pub struct Engine<'a> {
    /// Run one file (on the worker's reused isolate when reuse is on).
    pub run: &'a (dyn Fn(&Path) -> FileOutcome + Sync),
    /// Run one file on a FRESH isolate (panic-safe; restores the worker's reuse registry).
    pub run_fresh: &'a (dyn Fn(&Path) -> FileOutcome + Sync),
    /// Whether isolate reuse is active for this run.
    pub reuse_enabled: &'a (dyn Fn() -> bool + Sync),
    /// Panic recovery: leak the dead isolate's registry handles.
    pub forget_registry: &'a (dyn Fn() + Sync),
    /// End-of-worker teardown of the persistent isolate (no-op without reuse).
    pub end_worker: &'a (dyn Fn() -> Result<(), String> + Sync),
}

impl Engine<'static> {
    /// The real V8 runner.
    pub fn v8() -> Self {
        Engine {
            run: &runner::run_test_file,
            run_fresh: &runner::run_test_file_fresh,
            reuse_enabled: &runner::is_reuse_enabled,
            forget_registry: &runner::forget_registry,
            end_worker: &runner::finish_worker,
        }
    }
}

/// A caught panic payload as text (`&str` / `String` payloads; anything else → `"panic"`).
pub fn panic_message(p: &(dyn std::any::Any + Send)) -> String {
    p.downcast_ref::<&str>()
        .map(|s| s.to_string())
        .or_else(|| p.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "panic".into())
}

/// Whether a file is worth re-running on the same kind of isolate: only a file that did not run
/// its tests (a load error, a panic). A report — however many of its tests failed — is what
/// vitest reports from its one run of the file (turbo-test#144); the old all-failing /
/// "document is not defined" heuristic guarded a DOM init race in the shared turbo-dom `.node`
/// addon, which the in-process turbo-dom-browser-env binding does not have.
pub fn looks_transient(r: &FileOutcome) -> bool {
    match r {
        Ok(_) => false,
        // A file the heap guard stopped: same-mode retries would only run out of memory again
        // (under reuse the fresh-isolate retry below still gives it a clean heap).
        Err(e) => !crate::heap_guard::is_oom(e),
    }
}

/// Rank attempts: more passes first, then fewer failures; a load error is the worst.
pub fn score(r: &FileOutcome) -> i64 {
    match r {
        Ok(rep) => (rep.passed as i64) * 1000 - (rep.failed as i64),
        Err(_) => i64::MIN,
    }
}

/// Whether a file's run under isolate reuse is what vitest `isolate: false` reports
/// (turbo-test#126): its tests were collected (no load error, no "no test suite" report, no
/// failed hook) and each failed test failed an assertion. vitest runs each file once on the shared worker and
/// reports that run — a test failing an `expect` is reported, even when state an earlier file
/// left caused it. Anything else (a test throwing a TypeError, a load error, a panic, the heap
/// guard's out-of-memory abort) may be the reused isolate's own state — a turbo-test reuse
/// artifact vitest would not show — and gets one run on a fresh isolate.
pub fn reuse_result_is_final(r: &FileOutcome) -> bool {
    let Ok(rep) = r else { return false };
    let failed: Vec<&TestCase> = rep.tests.iter().filter(|t| t.status == "failed").collect();
    rep.suite_errors.is_empty()
        && !rep.failures.iter().any(|f| f.starts_with(NO_SUITE_FOUND))
        && !rep.tests.is_empty()
        && failed.len() == rep.failed as usize
        && failed
            .iter()
            .all(|t| !t.errors.is_empty() && t.errors.iter().all(|e| e.name == "AssertionError"))
}

/// Run one file: panic-guarded, re-run up to 2 more times while it did not run its tests
/// ([`looks_transient`], keeping the best attempt), then — under isolate reuse, unless the result is final
/// ([`reuse_result_is_final`]) — re-run on a fresh isolate whose (best-of-3) result is
/// authoritative.
pub fn execute_file(engine: &Engine, file: &Path) -> FileOutcome {
    // A file that did not run its tests is re-run (up to 3x), keeping the best attempt. A report
    // never is (turbo-test#144) — under reuse a second run on the reused isolate would also find
    // the file's module already evaluated and collect no tests ("No test suite found").
    let r = retry_best(|| execute_file_once(engine, file));
    // Fresh-isolate retry (turbo-test#126): reuse is vitest's `isolate: false` (the config or
    // `--no-isolate`), which runs each file once and reports it, so a passing file or one whose
    // failures are assertion failures is final — re-running it fresh doubled its cost and could
    // only hide what vitest shows. Any other result may be a reuse artifact (a module left
    // half-linked by an earlier file, a stale DOM wrapper, the accumulated heap): one run on a
    // fresh isolate, whose result is authoritative.
    if (engine.reuse_enabled)() && !reuse_result_is_final(&r) {
        // fresh is the source of truth — adopt it (even if it also fails: that's real).
        return retry_best(|| (engine.run_fresh)(file));
    }
    r
}

/// Run one attempt of a file: panic-guarded; a panic in V8/loader is reported as an error (the
/// dead isolate's handles are leaked by `forget_registry`).
fn execute_file_once(engine: &Engine, file: &Path) -> FileOutcome {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (engine.run)(file))) {
        Ok(r) => r,
        Err(p) => {
            (engine.forget_registry)();
            Err(format!("panicked: {}", panic_message(&*p)))
        }
    }
}

/// Run `attempt` up to 3 times while the result looks transient, returning the best-scoring one.
fn retry_best(mut attempt: impl FnMut() -> FileOutcome) -> FileOutcome {
    let mut r = attempt();
    let mut tries = 0;
    while looks_transient(&r) && tries < 2 {
        tries += 1;
        let r2 = attempt();
        if score(&r2) > score(&r) {
            r = r2;
        }
    }
    r
}

/// How the runtime words vitest's file-level error for a file that collected no test or suite at
/// all (runtime.js `__tt.run`): the report's only `failures` entry, with no failed test.
pub const NO_SUITE_FOUND: &str = "No test suite found in file ";

/// Turn one file's outcome into the reporters' [`FileResult`]. A "no test suite found" report is
/// a file-level error, reported exactly like a load error (ERROR line, JSON `error`, a failing
/// JUnit case, TAP `not ok`, counted as a failed file).
pub fn file_result(idx: usize, file: &Path, r: FileOutcome, dur_ms: f64) -> FileResult {
    let r = match r {
        Ok(rep)
            if rep.failed == 0 && rep.failures.iter().any(|f| f.starts_with(NO_SUITE_FOUND)) =>
        {
            Err(rep.failures.join("; "))
        }
        r => r,
    };
    match r {
        Ok(rep) => {
            let mark = if rep.ok() { "PASS" } else { "FAIL" };
            let mut line = format!(
                "{mark}  {}  ({} passed, {} failed)",
                file.display(),
                rep.passed,
                rep.failed
            );
            for f in &rep.failures {
                line.push_str(&format!("\n        ✗ {f}"));
            }
            FileResult {
                idx,
                line,
                passed: rep.passed,
                failed: rep.failed,
                load_error: false,
                failed_file: !rep.ok(),
                error_msg: String::new(),
                file_message: rep.file_errors.into_iter().next().unwrap_or_default(),
                tests: rep.tests,
                suites: rep.suites,
                snapshot: rep.snapshot,
                setup_us: rep.setup_us,
                dur_ms,
                suite_errors: rep.suite_errors,
                empty_suites: rep.empty_suites,
                load_error_info: None,
                logs: rep.logs,
                waited_ms: rep.waited_ms,
                unhandled_errors: rep.unhandled_errors,
                dependencies: None,
            }
        }
        Err(e) => FileResult {
            idx,
            line: format!("ERROR {}  ({})", file.display(), without_load_phase(&e)),
            passed: 0,
            failed: 0,
            load_error: true,
            failed_file: true,
            error_msg: e,
            file_message: String::new(),
            tests: Vec::new(),
            suites: Vec::new(),
            snapshot: None,
            setup_us: 0.0,
            dur_ms,
            suite_errors: Vec::new(),
            empty_suites: Vec::new(),
            load_error_info: runner::take_load_error(),
            logs: Vec::new(),
            waited_ms: 0.0,
            unhandled_errors: Vec::new(),
            dependencies: None,
        },
    }
}

/// The worker pool: `jobs` threads pull files in `order` from a shared cursor. Under `bail > 0`,
/// workers stop pulling NEW files once the cumulative failed-test count reaches `bail` (a worker
/// mid-file finishes that file — file-granular, see vitest.compat.md). Results sorted by index.
/// `names[i]` is how the reports name `files[i]` ([`display_names`]).
pub fn run_files(
    engine: &Engine,
    files: &[PathBuf],
    names: &[PathBuf],
    order: &[usize],
    jobs: usize,
    bail: usize,
) -> Vec<FileResult> {
    run_files_reporting(engine, files, names, order, jobs, bail, None)
}

fn run_files_reporting(
    engine: &Engine,
    files: &[PathBuf],
    names: &[PathBuf],
    order: &[usize],
    jobs: usize,
    bail: usize,
    checkpoint: Option<JsonCheckpoint<'_>>,
) -> Vec<FileResult> {
    let cursor = AtomicUsize::new(0);
    let results = Mutex::new((Vec::<FileResult>::new(), false));
    let ready = Condvar::new();
    let checkpointing = checkpoint.is_some();
    let failed_total = AtomicUsize::new(0);
    std::thread::scope(|s| {
        let reporter = checkpoint.map(|checkpoint| {
            let (results, ready) = (&results, &ready);
            s.spawn(move || checkpoint_results(checkpoint, results, ready))
        });
        let handles: Vec<_> = (0..jobs)
            .map(|pool| {
                let (cursor, results, failed_total, ready) =
                    (&cursor, &results, &failed_total, &ready);
                s.spawn(move || {
                    let mut last_file = None;
                    loop {
                        if bail > 0 && failed_total.load(Ordering::Relaxed) >= bail {
                            break;
                        }
                        let i = cursor.fetch_add(1, Ordering::Relaxed);
                        if i >= order.len() {
                            break;
                        }
                        let idx = order[i];
                        last_file = Some(idx);
                        let file = &files[idx];
                        runner::set_worker_slot(pool, i);
                        let t = Instant::now();
                        crate::run_history::begin(file);
                        let r = execute_file(engine, file);
                        let dependencies = crate::run_history::finish();
                        let mut fr =
                            file_result(idx, &names[idx], r, t.elapsed().as_secs_f64() * 1000.0);
                        fr.dependencies = dependencies;
                        if bail > 0 {
                            failed_total.fetch_add(fr.failed as usize, Ordering::Relaxed);
                        }
                        record_file_result(results, ready, checkpointing, fr);
                    }
                    // reuse path: tear down this worker's persistent isolate cleanly (no-op otherwise)
                    if let Err(error) = (engine.end_worker)() {
                        record_worker_cleanup_error(results, ready, last_file, error);
                    }
                })
            })
            .collect();
        let outcomes: Vec<_> = handles.into_iter().map(|handle| handle.join()).collect();
        if let Some(reporter) = reporter {
            results.lock().unwrap().1 = true;
            ready.notify_one();
            reporter.join().unwrap();
        }
        for outcome in outcomes {
            outcome.unwrap();
        }
    });
    let (mut res, _) = results.into_inner().unwrap();
    res.sort_by_key(|r| r.idx);
    res
}

fn record_worker_cleanup_error(
    results: &Mutex<(Vec<FileResult>, bool)>,
    ready: &Condvar,
    last: Option<usize>,
    error: String,
) {
    let mut state = results.lock().unwrap();
    // A worker with no test context cannot own fixtures. Never turn a broken engine hook green.
    let last =
        last.unwrap_or_else(|| panic!("Worker cleanup failed without a test context: {error}"));
    let result = state
        .0
        .iter_mut()
        .find(|result| result.idx == last)
        .expect("worker cleanup keeps its last test result");
    result.failed_file = true;
    result.file_message = error.clone();
    result.unhandled_errors.push(error);
    ready.notify_one();
}

fn record_file_result(
    results: &Mutex<(Vec<FileResult>, bool)>,
    ready: &Condvar,
    checkpointing: bool,
    result: FileResult,
) {
    let mut state = results.lock().unwrap();
    state.0.push(result);
    if checkpointing && state.0.len() == 1 {
        ready.notify_one();
    }
}

/// Run-wide counts.
#[derive(Debug, Default, PartialEq)]
pub struct Totals {
    pub passed: u32,
    pub failed: u32,
    /// Files that failed to load.
    pub errors: u32,
    /// Files that failed (to load, a test, or a suite / file-level error).
    pub failed_files: u32,
    /// Sum / count of env-setup µs over the files that loaded.
    pub setup_sum: f64,
    pub setup_n: u32,
}

pub fn tally(res: &[FileResult]) -> Totals {
    let mut t = Totals::default();
    for r in res {
        t.passed += r.passed;
        t.failed += r.failed;
        t.failed_files += u32::from(r.failed_file);
        if r.load_error {
            t.errors += 1;
        } else {
            t.setup_sum += r.setup_us;
            t.setup_n += 1;
        }
    }
    t
}

/// The legacy human reporters' (`TURBO_LEGACY_REPORTER=1`) per-file stdout (default: PASS/FAIL lines; dot: one char per file + a
/// newline; verbose: PASS/FAIL line + one `✓/✗/- name (Nms)` line per test). Empty for artifacts.
pub fn render_human(reporter: Reporter, res: &[FileResult]) -> String {
    let mut out = String::new();
    for r in res {
        match reporter {
            Reporter::Default => push_default_file_line(r, &mut out),
            Reporter::Dot => out.push_str(dot_char(r)),
            Reporter::Verbose => push_verbose_file(r, &mut out),
            _ => {}
        }
    }
    if reporter == Reporter::Dot {
        out.push('\n');
    }
    out
}

fn push_default_file_line(r: &FileResult, out: &mut String) {
    out.push_str(&r.line);
    out.push('\n');
}

fn dot_char(r: &FileResult) -> &'static str {
    if r.load_error {
        "!"
    } else if !r.failed_file {
        "."
    } else {
        "x"
    }
}

fn push_verbose_file(r: &FileResult, out: &mut String) {
    out.push_str(&r.line);
    out.push('\n');
    for t in &r.tests {
        let mark = match t.status.as_str() {
            "passed" => "✓",
            "failed" => "✗",
            _ => "-",
        };
        out.push_str(&format!("   {mark} {} ({:.0}ms)\n", t.name, t.duration_ms));
    }
}

/// XML-escape a string for JUnit attribute/text content, as vitest's `escapeXML`: the five
/// entities, and characters XML 1.0 forbids or discourages left out.
pub fn xml_esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&apos;"),
            '\0'..='\x08'
            | '\x0b'
            | '\x0c'
            | '\x0e'..='\x1f'
            | '\u{7f}'..='\u{84}'
            | '\u{86}'..='\u{9f}' => {}
            '\u{fdd0}'..='\u{fdef}' | '\u{fffd}'..='\u{ffff}' => {}
            c if (c as u32) & 0xfffe == 0xfffe => {}
            _ => o.push(c),
        }
    }
    o
}

/// A number as JavaScript's `JSON.stringify` writes it (integers without a fraction).
fn js_num(x: f64) -> String {
    if x.fract() == 0.0 && x.abs() < 1e21 {
        format!("{}", x as i64)
    } else {
        format!("{x}")
    }
}

/// A JSON string literal.
fn json_str(s: &str) -> String {
    serde_json::to_string(s).unwrap()
}

/// A JSON array of strings.
fn json_strs(items: &[String]) -> String {
    let items: Vec<String> = items.iter().map(|s| json_str(s)).collect();
    format!("[{}]", items.join(","))
}

/// A load error without turbo-test's load-phase prefix (`module errored: `, `evaluate threw: `,
/// `instantiate: `, the ESM-graph loader's), as the module runner reports it (turbo-test#164).
pub(crate) fn without_load_phase(error_msg: &str) -> &str {
    ["module errored: ", "evaluate threw: ", "instantiate: "]
        .iter()
        .find_map(|p| error_msg.strip_prefix(p))
        .unwrap_or(error_msg)
}

/// A load error's message as vitest's JSON `message` shows it: the error's own message, without
/// turbo-test's load-phase prefix (`module errored: `, …) and the error's `<Name>: ` prefix.
pub(crate) fn file_message(error_msg: &str) -> String {
    let mut m = without_load_phase(error_msg);
    if let Some((name, rest)) = m.split_once(": ") {
        if name.ends_with("Error") && name.chars().all(|c| c.is_ascii_alphanumeric()) {
            m = rest;
        }
    }
    m.to_string()
}

/// vitest's `snapshot` summary block: the files' snapshot results added up as @vitest/snapshot's
/// `addSnapshotResult` does; `didUpdate` is whether `-u` / `--update` was given.
fn snapshot_summary(files: &[PathBuf], res: &[FileResult], did_update: bool) -> String {
    let (mut added, mut matched, mut unmatched, mut updated, mut unchecked) = (0, 0, 0, 0, 0);
    let (mut f_added, mut f_removed, mut f_unmatched, mut f_updated) = (0, 0, 0, 0);
    let mut by_file = Vec::new();
    for r in res {
        let Some(s) = &r.snapshot else { continue };
        f_added += u32::from(s.added > 0);
        f_removed += u32::from(s.file_deleted);
        f_unmatched += u32::from(s.unmatched > 0);
        f_updated += u32::from(s.updated > 0);
        added += s.added;
        matched += s.matched;
        unmatched += s.unmatched;
        updated += s.updated;
        unchecked += s.unchecked;
        if !s.unchecked_keys.is_empty() {
            by_file.push(format!(
                "{{\"filePath\":{},\"keys\":{}}}",
                json_str(&history_key(&files[r.idx])),
                json_strs(&s.unchecked_keys)
            ));
        }
    }
    let total = added + matched + unmatched + updated;
    format!(
        "{{\"added\":{added},\"failure\":false,\"filesAdded\":{f_added},\"filesRemoved\":{f_removed},\
         \"filesRemovedList\":[],\"filesUnmatched\":{f_unmatched},\"filesUpdated\":{f_updated},\
         \"matched\":{matched},\"total\":{total},\"unchecked\":{unchecked},\
         \"uncheckedKeysByFile\":[{}],\"unmatched\":{unmatched},\"updated\":{updated},\
         \"didUpdate\":{did_update}}}",
        by_file.join(",")
    )
}

/// One `assertionResults` entry, in vitest 4.1.12's key order (`duration` only for a test that
/// ran, `location` only under `includeTaskLocation`).
fn assertion_result(t: &TestCase) -> String {
    let mut full = t.ancestors.clone();
    if !t.title.is_empty() {
        full.push(t.title.clone());
    }
    let ran = (t.status == "passed" || t.status == "failed") && !t.not_run;
    let location = t.location.map_or(String::new(), |(line, column)| {
        format!(",\"location\":{{\"line\":{line},\"column\":{column}}}")
    });
    let duration = if ran {
        format!("\"duration\":{},", js_num(t.duration_ms))
    } else {
        String::new()
    };
    format!(
        "{{\"ancestorTitles\":{},\"fullName\":{},\"status\":{},\"title\":{},{duration}\"failureMessages\":{}{location},\"meta\":{{}},\"tags\":{}}}",
        json_strs(&t.ancestors),
        json_str(&full.join(" ")),
        json_str(&t.status),
        json_str(&t.title),
        {
            let items: Vec<String> = t
                .failure_messages
                .iter()
                .map(|m| m.as_deref().map_or("null".to_string(), json_str))
                .collect();
            format!("[{}]", items.join(","))
        },
        json_strs(&t.tags),
    )
}

/// `--reporter json`: vitest 4.1.12's JSON report — run-wide test-suite and test counts (the
/// files and their `describe` blocks are the suites), the snapshot summary, `startTime`
/// (`start_ms`, the run's start in epoch ms), `success`, and per file its `assertionResults`
/// (one per test, skipped / todo ones included), start / end time, status, load-error message
/// and absolute `name`. `did_update`: `-u` was given.
pub fn render_json(
    files: &[PathBuf],
    res: &[FileResult],
    start_ms: f64,
    did_update: bool,
) -> String {
    render_json_state(files, res, start_ms, did_update, true)
}

fn render_json_state(
    files: &[PathBuf],
    res: &[FileResult],
    start_ms: f64,
    did_update: bool,
    complete: bool,
) -> String {
    let count = |st: &str| -> usize {
        res.iter()
            .map(|r| r.tests.iter().filter(|t| t.status == st).count())
            .sum()
    };
    let total_tests: usize = res.iter().map(|r| r.tests.len()).sum();
    let (failed_tests, passed_tests) = (count("failed"), count("passed"));
    let suites = |st: &str| -> usize {
        res.iter()
            .map(|r| r.suites.iter().filter(|s| *s == st).count())
            .sum()
    };
    let total_suites = res.len() + res.iter().map(|r| r.suites.len()).sum::<usize>();
    let failed_suites = res.iter().filter(|r| r.failed_file).count() + suites("fail");
    let pending_suites = suites("todo");
    let mut out = String::from("{");
    out.push_str(&format!("\"numTotalTestSuites\":{total_suites},"));
    out.push_str(&format!(
        "\"numPassedTestSuites\":{},",
        total_suites - failed_suites - pending_suites
    ));
    out.push_str(&format!("\"numFailedTestSuites\":{failed_suites},"));
    out.push_str(&format!("\"numPendingTestSuites\":{pending_suites},"));
    out.push_str(&format!("\"numTotalTests\":{total_tests},"));
    out.push_str(&format!("\"numPassedTests\":{passed_tests},"));
    out.push_str(&format!("\"numFailedTests\":{failed_tests},"));
    out.push_str(&format!("\"numPendingTests\":{},", count("skipped")));
    out.push_str(&format!("\"numTodoTests\":{},", count("todo")));
    out.push_str(&format!(
        "\"snapshot\":{},",
        snapshot_summary(files, res, did_update)
    ));
    out.push_str(&format!("\"startTime\":{},", js_num(start_ms)));
    out.push_str(&format!(
        "\"success\":{},",
        complete && !files.is_empty() && failed_suites == 0 && failed_tests == 0
    ));
    if !complete {
        out.push_str("\"message\":\"turbo-test run did not complete (partial results)\",");
    }
    out.push_str("\"testResults\":[");
    let items: Vec<String> = res
        .iter()
        .map(|r| {
            let ran: Vec<&TestCase> = r
                .tests
                .iter()
                .filter(|t| t.status == "passed" || t.status == "failed")
                .collect();
            let start = ran
                .iter()
                .map(|t| t.start_ms)
                .reduce(f64::min)
                .unwrap_or(start_ms);
            let end = ran
                .iter()
                .map(|t| t.start_ms + t.duration_ms)
                .fold(start, f64::max);
            let results: Vec<String> = r.tests.iter().map(assertion_result).collect();
            format!(
                "{{\"assertionResults\":[{}],\"startTime\":{},\"endTime\":{},\"status\":\"{}\",\"message\":{},\"name\":{}}}",
                results.join(","),
                js_num(start),
                js_num(end),
                if r.failed_file { "failed" } else { "passed" },
                json_str(&if r.load_error {
                    file_message(&r.error_msg)
                } else {
                    r.file_message.clone()
                }),
                json_str(&history_key(&files[r.idx])),
            )
        })
        .collect();
    out.push_str(&items.join(","));
    out.push_str("]}");
    out
}

/// JUnit XML as vitest 4.1.12's junit reporter writes it (turbo-test#81): `<testsuites name="vitest
/// tests">`, a `<testsuite>` per file (`timestamp`, `hostname`, `skipped`), a `<testcase>` per
/// test (skipped / todo ones with `<skipped/>`) with its console output (`<system-out>` /
/// `<system-err>`) and its `<failure message type>` holding the printed error
/// ([`crate::failure::print_error`]), then a test case per suite whose hooks failed; a file that
/// failed to load is one failing test case named after the file. Four-space indentation, every
/// element's closing tag on a line of its own; durations in seconds as JavaScript prints them.
/// `root` is the directory the failure frames are named relative to.
pub fn render_junit(names: &[PathBuf], res: &[FileResult], root: &Path) -> String {
    let host = hostname();
    let mut lines: Vec<String> = vec!["<?xml version=\"1.0\" encoding=\"UTF-8\" ?>".to_string()];
    let mut suites: Vec<Vec<String>> = Vec::new();
    let (mut tests, mut failures, mut time) = (0usize, 0usize, 0.0f64);
    for r in res {
        let name = names[r.idx].to_string_lossy().to_string();
        let (cases, n, failed, skipped) = junit_cases(r, &name, root);
        let dur = if r.load_error { 0.0 } else { r.dur_ms };
        suites.push(junit_suite(&name, &host, n, failed, skipped, dur, cases));
        tests += n;
        failures += failed;
        time += dur;
    }
    lines.push(format!(
        "<testsuites name=\"vitest tests\" tests=\"{tests}\" failures=\"{failures}\" errors=\"0\" time=\"{}\">",
        seconds(time)
    ));
    lines.extend(suites.into_iter().flatten());
    lines.push("</testsuites>".to_string());
    lines.join("\n")
}

/// Cases and counters for one file's `<testsuite>`.
fn junit_cases(r: &FileResult, name: &str, root: &Path) -> (Vec<String>, usize, usize, usize) {
    let mut cases: Vec<String> = Vec::new();
    let (mut n, mut failed, mut skipped) = (0usize, 0usize, 0usize);
    for t in &r.tests {
        junit_count_test(t, &mut n, &mut failed, &mut skipped);
        cases.push(testcase(
            name,
            &t.name,
            t.duration_ms,
            junit_test_body(t, root),
        ));
    }
    for se in &r.suite_errors {
        n += 1;
        failed += 1;
        let body = se
            .errors
            .iter()
            .flat_map(|e| failure_element(e, root))
            .collect();
        cases.push(testcase(name, &se.name, se.duration_ms, body));
    }
    if n == 0 && r.failed_file {
        n = 1;
        failed = 1;
        let e = r
            .load_error_info
            .clone()
            .unwrap_or_else(|| load_error_info(&r.error_msg));
        cases.push(testcase(name, name, 0.0, failure_element(&e, root)));
    }
    (cases, n, failed, skipped)
}

fn junit_count_test(t: &TestCase, n: &mut usize, failed: &mut usize, skipped: &mut usize) {
    *n += 1;
    if t.status == "skipped" || t.status == "todo" {
        *skipped += 1;
    }
    if t.status == "failed" {
        *failed += 1;
    }
}

#[allow(clippy::too_many_arguments)]
fn junit_suite(
    name: &str,
    host: &str,
    n: usize,
    failed: usize,
    skipped: usize,
    dur: f64,
    cases: Vec<String>,
) -> Vec<String> {
    let mut suite = vec![format!(
        "    <testsuite name=\"{}\" timestamp=\"{}\" hostname=\"{}\" tests=\"{n}\" failures=\"{failed}\" errors=\"0\" skipped=\"{skipped}\" time=\"{}\">",
        xml_esc(name),
        iso_now(),
        xml_esc(host),
        seconds(dur)
    )];
    suite.extend(cases);
    suite.push("    </testsuite>".to_string());
    suite
}

/// A `<testcase>`'s body: its console output, `<skipped/>`, its annotations and its failures.
fn junit_test_body(t: &TestCase, root: &Path) -> Vec<String> {
    let mut body = Vec::new();
    append_log_streams(&mut body, t);
    if t.status == "skipped" || t.status == "todo" {
        body.push("            <skipped/>".to_string());
    }
    append_annotations(&mut body, t);
    if t.status == "failed" {
        append_failures(&mut body, t, root);
    }
    body
}

/// Emit `<system-out>` / `<system-err>` blocks for the test's captured logs.
fn append_log_streams(body: &mut Vec<String>, t: &TestCase) {
    for (stream, tag) in [("stdout", "system-out"), ("stderr", "system-err")] {
        let logs: Vec<&(String, String)> = r_logs(t, stream);
        if logs.is_empty() {
            continue;
        }
        body.push(format!("            <{tag}>"));
        for (_, content) in logs {
            body.push(xml_esc(content));
        }
        body.push(format!("            </{tag}>"));
    }
}

/// Emit a `<properties>` block (one `<property>` per annotation) when the test has annotations.
fn append_annotations(body: &mut Vec<String>, t: &TestCase) {
    if t.annotations.is_empty() {
        return;
    }
    body.push("            <properties>".to_string());
    for a in &t.annotations {
        body.push(format!(
            "                <property name=\"{}\" value=\"{}\">",
            xml_esc(&a.kind),
            xml_esc(&a.message)
        ));
        body.push("                </property>".to_string());
    }
    body.push("            </properties>".to_string());
}

/// Emit `<failure>` elements for a failed test's errors (falling back to its message).
fn append_failures(body: &mut Vec<String>, t: &TestCase, root: &Path) {
    // a failure the runtime recorded no error object for (a forbidden `.only`)
    let fallback = [load_error_info(&t.message)];
    let errors = if t.errors.is_empty() {
        &fallback[..]
    } else {
        &t.errors[..]
    };
    for e in errors {
        body.extend(failure_element(e, root));
    }
}

/// A test's captured console output on `stream`.
fn r_logs<'t>(t: &'t TestCase, stream: &str) -> Vec<&'t (String, String)> {
    t.logs.iter().filter(|(s, _)| s == stream).collect()
}

/// One `<testcase>` with its child lines.
fn testcase(classname: &str, name: &str, ms: f64, body: Vec<String>) -> String {
    let mut out = vec![format!(
        "        <testcase classname=\"{}\" name=\"{}\" time=\"{}\">",
        xml_esc(classname),
        xml_esc(name),
        seconds(ms)
    )];
    out.extend(body);
    out.push("        </testcase>".to_string());
    out.join("\n")
}

/// A `<failure>` element's lines for `e`.
/// Its `message` / `type` attributes are the error's message and name, each left out when the
/// error has none (turbo-test#97: a thrown primitive has no name, an object maybe neither).
fn failure_element(e: &crate::failure::ErrorInfo, root: &Path) -> Vec<String> {
    let mut open = "            <failure".to_string();
    if !e.no_message {
        open.push_str(&format!(" message=\"{}\"", xml_esc(&e.message)));
    }
    if !e.no_name {
        open.push_str(&format!(" type=\"{}\"", xml_esc(&e.name)));
    }
    open.push('>');
    vec![
        open,
        xml_esc(&crate::failure::print_error(e, root)),
        "            </failure>".to_string(),
    ]
}

/// A load error without the runner's error object (a setup file, a graph that did not load):
/// its message as `Name: message` (the error name, else `Error`).
fn load_error_info(error_msg: &str) -> crate::failure::ErrorInfo {
    let m = without_load_phase(error_msg);
    let (name, message) = match m.split_once(": ") {
        Some((name, rest))
            if name.ends_with("Error") && name.chars().all(|c| c.is_ascii_alphanumeric()) =>
        {
            (name, rest)
        }
        _ => ("Error", m),
    };
    crate::failure::ErrorInfo {
        name: name.to_string(),
        message: message.to_string(),
        ..Default::default()
    }
}

/// Milliseconds as vitest's junit `executionTime` prints seconds: `(ms / 1000).toLocaleString('en-US',
/// { useGrouping: false, maximumFractionDigits: 10 })`.
pub fn seconds(ms: f64) -> String {
    let s = format!("{:.10}", ms / 1000.0);
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// The current time as JavaScript's `new Date().toISOString()` (UTC, milliseconds).
fn iso_now() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    iso_time(now.as_millis() as i64)
}

/// `new Date(ms).toISOString()` for a time after 1970.
pub fn iso_time(ms: i64) -> String {
    let (days, rem) = (ms.div_euclid(86_400_000), ms.rem_euclid(86_400_000));
    // civil-from-days (Howard Hinnant)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{:03}Z",
        rem / 3_600_000,
        rem / 60_000 % 60,
        rem / 1000 % 60,
        rem % 1000
    )
}

/// The machine's host name, as Node's `os.hostname()` (the `hostname` command; `localhost`
/// when it cannot run).
fn hostname() -> String {
    std::process::Command::new("hostname")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|h| h.trim().to_string())
        .filter(|h| !h.is_empty())
        .unwrap_or_else(|| "localhost".to_string())
}

/// vitest 4.1.12's TapReporter (`--reporter tap`) and TapFlatReporter (`tap-flat`), turbo-test#170.
/// `tap`: every file a subtest (`ok N - a.test.ts # time=…ms {` … `}`) holding its tests and
/// describes in declaration order, a describe that ran nested the same way, one that never ran
/// `# SKIP`; `tap-flat`: one plan over every test, named `file > describe > test`. A failed test
/// carries vitest's `error:` / `at:` / `actual:` / `expected:` block, an annotated one its
/// `# <type>: <message>` lines; a file that failed to load is a leaf with its error's block.
pub fn render_tap(files: &[PathBuf], res: &[FileResult], flat: bool) -> String {
    let mut nodes = Vec::new();
    for r in res {
        let name = files[r.idx].display().to_string();
        if r.load_error {
            let e = r
                .load_error_info
                .clone()
                .unwrap_or_else(|| load_error_info(&r.error_msg));
            nodes.push(TapNode::Failed(name, Box::new(e)));
            continue;
        }
        let mut children: Vec<TapNode> = Vec::new();
        let empty = parse_empty_suites(&r.empty_suites);
        for i in 0..=r.tests.len() {
            insert_empty_at(&mut children, &empty, i);
            if let Some(t) = r.tests.get(i) {
                tap_insert(&mut children, &t.ancestors, t);
            }
        }
        let errored = r.suite_errors.iter().map(|e| e.name.clone()).collect();
        if flat {
            tap_flatten(&children, &name, &mut nodes);
        } else {
            nodes.push(TapNode::Suite {
                name,
                children,
                file: Some((!r.failed_file, r.dur_ms, errored)),
            });
        }
    }
    let mut out = String::from("TAP version 13\n");
    tap_tasks(&mut out, &nodes, 0, "", &[]);
    out
}

/// A task of the TAP tree: a test, a describe (or a file), or a leaf that failed with an error
/// and has no tests (a file that did not load).
enum TapNode<'a> {
    Test(String, &'a runner::TestCase),
    Suite {
        name: String,
        children: Vec<TapNode<'a>>,
        /// a file: (it passed, its duration, the `describe > …` paths whose hooks failed)
        file: Option<(bool, f64, Vec<String>)>,
    },
    Failed(String, Box<crate::failure::ErrorInfo>),
    /// A describe without tasks (its TAP name, its mode: `run` (it fails: "No test found in
    /// suite <its own name>"), `skip`, `todo`; its own name).
    Empty(String, String, String),
}

/// Put `t` under its describes (`ancestors`): a describe is the last child of that name.
/// Parse empty-suite records (`at\u{1f}mode\u{1f}path...`) into tuples.
fn parse_empty_suites(records: &[String]) -> Vec<(usize, Vec<String>, String)> {
    records
        .iter()
        .filter_map(|e| {
            let mut parts = e.split('\u{1f}');
            let at = parts.next()?.parse().ok()?;
            let mode = parts.next()?.to_string();
            Some((at, parts.map(str::to_string).collect(), mode))
        })
        .collect()
}

/// Insert every empty-suite record whose `at == i` into `children`.
fn insert_empty_at<'a>(
    children: &mut Vec<TapNode<'a>>,
    empty: &[(usize, Vec<String>, String)],
    i: usize,
) {
    for (_, path, mode) in empty.iter().filter(|(at, ..)| *at == i) {
        if let Some((name, above)) = path.split_last() {
            tap_insert_node(
                children,
                above,
                TapNode::Empty(name.clone(), mode.clone(), name.clone()),
            );
        }
    }
}

fn tap_insert<'a>(nodes: &mut Vec<TapNode<'a>>, ancestors: &[String], t: &'a runner::TestCase) {
    tap_insert_node(nodes, ancestors, TapNode::Test(t.title.clone(), t));
}

fn tap_insert_node<'a>(nodes: &mut Vec<TapNode<'a>>, ancestors: &[String], node: TapNode<'a>) {
    let Some((first, rest)) = ancestors.split_first() else {
        nodes.push(node);
        return;
    };
    if !matches!(nodes.last(), Some(TapNode::Suite { name, .. }) if name == first) {
        nodes.push(TapNode::Suite {
            name: first.clone(),
            children: Vec::new(),
            file: None,
        });
    }
    if let Some(TapNode::Suite { children, .. }) = nodes.last_mut() {
        tap_insert_node(children, rest, node);
    }
}

/// vitest's flattenTasks: each test named by its describes' path under `base`.
fn tap_flatten<'a>(nodes: &[TapNode<'a>], base: &str, out: &mut Vec<TapNode<'a>>) {
    for n in nodes {
        match n {
            TapNode::Test(name, t) => out.push(TapNode::Test(format!("{base} > {name}"), t)),
            TapNode::Suite { name, children, .. } => {
                tap_flatten(children, &format!("{base} > {name}"), out)
            }
            TapNode::Empty(name, mode, own) => out.push(TapNode::Empty(
                format!("{base} > {name}"),
                mode.clone(),
                own.clone(),
            )),
            TapNode::Failed(..) => {}
        }
    }
}

/// The tests below a node.
fn tap_tests<'a>(n: &TapNode<'a>, out: &mut Vec<&'a runner::TestCase>) {
    match n {
        TapNode::Test(_, t) => out.push(t),
        TapNode::Suite { children, .. } => children.iter().for_each(|c| tap_tests(c, out)),
        TapNode::Failed(..) | TapNode::Empty(..) => {}
    }
}

/// A describe without tests (a failing one) below a node.
fn tap_has_empty_failure(n: &TapNode) -> bool {
    match n {
        TapNode::Empty(_, mode, _) => mode == "run",
        TapNode::Suite { children, .. } => children.iter().any(tap_has_empty_failure),
        _ => false,
    }
}

/// A test that never ran (vitest: its mode is skip / todo).
fn tap_not_run(t: &runner::TestCase) -> bool {
    matches!(t.status.as_str(), "skipped" | "todo" | "pending")
}

/// vitest's tapString: `\` and `#` escaped, line breaks as spaces.
fn tap_string(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('#', "\\#")
        .replace('\n', " ")
}

/// vitest's yamlString: double-quoted with `"` escaped, empty for an empty string.
fn yaml_string(s: &str) -> String {
    if s.is_empty() {
        String::new()
    } else {
        format!("\"{}\"", s.replace('"', "\\\""))
    }
}

/// TapReporter.logTasks at `depth` (four spaces a level); `prefix` names the describes above,
/// `errored` the file's describes whose hooks failed (by that path).
fn tap_tasks(out: &mut String, nodes: &[TapNode], depth: usize, prefix: &str, errored: &[String]) {
    let ind = "    ".repeat(depth);
    out.push_str(&format!("{ind}1..{}\n", nodes.len()));
    for (i, n) in nodes.iter().enumerate() {
        let id = i + 1;
        match n {
            TapNode::Failed(name, e) => {
                out.push_str(&format!("{ind}not ok {id} - {}\n", tap_string(name)));
                tap_errors(out, std::slice::from_ref(e), depth + 1);
            }
            TapNode::Empty(name, mode, raw) => tap_empty(out, &ind, id, depth, (name, mode, raw)),
            TapNode::Test(name, t) => tap_test(out, &ind, id, depth, name, t),
            TapNode::Suite {
                name,
                children,
                file,
            } => {
                let path = if file.is_some() || prefix.is_empty() {
                    name.clone()
                } else {
                    format!("{prefix} > {name}")
                };
                let (ok, comment) = tap_suite_status(n, file.as_ref(), &path, errored);
                let ok = if ok { "ok" } else { "not ok" };
                out.push_str(&format!(
                    "{ind}{ok} {id} - {}{comment} {{\n",
                    tap_string(name)
                ));
                match file {
                    Some((_, _, errored)) => tap_tasks(out, children, depth + 1, "", errored),
                    None => tap_tasks(out, children, depth + 1, &path, errored),
                }
                out.push_str(&format!("{ind}}}\n"));
            }
        }
    }
}

/// A suite with no tests (`mode` todo / skip, else a failure naming `raw`).
fn tap_empty(
    out: &mut String,
    ind: &str,
    id: usize,
    depth: usize,
    (name, mode, raw): (&str, &str, &str),
) {
    let name = tap_string(name);
    match mode {
        "todo" => out.push_str(&format!("{ind}ok {id} - {name} # TODO\n")),
        "skip" => out.push_str(&format!("{ind}ok {id} - {name} # SKIP\n")),
        _ => {
            out.push_str(&format!("{ind}not ok {id} - {name} # time=0.00ms\n"));
            let e = crate::failure::ErrorInfo {
                name: "Error".into(),
                message: format!("No test found in suite {raw}"),
                ..Default::default()
            };
            tap_errors(out, &[e], depth + 1);
        }
    }
}

/// A test's line, its annotations and (failed) its errors.
fn tap_test(out: &mut String, ind: &str, id: usize, depth: usize, name: &str, t: &TestCase) {
    let comment = match t.status.as_str() {
        "skipped" | "pending" => " # SKIP".to_string(),
        "todo" => " # TODO".to_string(),
        _ if t.not_run => String::new(),
        _ => format!(" # time={:.2}ms", t.duration_ms),
    };
    let ok = if t.status == "failed" { "not ok" } else { "ok" };
    out.push_str(&format!("{ind}{ok} {id} - {}{comment}\n", tap_string(name)));
    for a in &t.annotations {
        out.push_str(&format!("{ind}    # {}: {}\n", a.kind, a.message));
    }
    if t.status == "failed" {
        let errors = if t.errors.is_empty() && !t.message.is_empty() {
            vec![load_error_info(&t.message)]
        } else {
            t.errors.clone()
        };
        tap_errors(out, &errors, depth + 1);
    }
}

/// A suite's (ok, comment): a file's own; a describe's from its tests, empty failures and the
/// failed hooks at or below `path`.
fn tap_suite_status(
    n: &TapNode,
    file: Option<&(bool, f64, Vec<String>)>,
    path: &str,
    errored: &[String],
) -> (bool, String) {
    let mut tests = Vec::new();
    tap_tests(n, &mut tests);
    if let Some((passed, ms, _)) = file {
        return (*passed, format!(" # time={ms:.2}ms"));
    }
    let below = format!("{path} > ");
    let failed = tests.iter().any(|t| t.status == "failed")
        || tap_has_empty_failure(n)
        || errored.iter().any(|e| *e == path || e.starts_with(&below));
    if !failed && !tests.is_empty() && tests.iter().all(|t| tap_not_run(t)) {
        (true, " # SKIP".to_string())
    } else {
        let ms: f64 = tests.iter().map(|t| t.duration_ms).sum();
        (!failed, format!(" # time={ms:.2}ms"))
    }
}

/// vitest's failure block at `depth`: per error `---`, `error:` (`name`, `message`), `at:` its
/// first frame, `actual:` / `expected:` when it shows a diff; then `...`.
fn tap_errors(out: &mut String, errors: &[crate::failure::ErrorInfo], depth: usize) {
    let ind = "    ".repeat(depth);
    for e in errors {
        let name = if e.name.is_empty() {
            "Unknown Error"
        } else {
            &e.name
        };
        out.push_str(&format!("{ind}---\n{ind}error:\n"));
        out.push_str(&format!("{ind}    name: {}\n", yaml_string(name)));
        out.push_str(&format!("{ind}    message: {}\n", yaml_string(&e.message)));
        if let Some(f) = e.frames.first() {
            let at = format!("{}:{}:{}", f.file.display(), f.line, f.col);
            out.push_str(&format!("{ind}at: {}\n", yaml_string(&at)));
        }
        if e.show_diff {
            out.push_str(&format!(
                "{ind}actual: {}\n",
                yaml_string(e.actual.as_deref().unwrap_or(""))
            ));
            out.push_str(&format!(
                "{ind}expected: {}\n",
                yaml_string(e.expected.as_deref().unwrap_or(""))
            ));
        }
    }
    out.push_str(&format!("{ind}...\n"));
}

/// The active artifact reporter's output (json/junit/tap); `None` for the human reporters.
/// JUnit / TAP name the files by `names`, the JSON report by their absolute `files` path;
/// `start_ms` (the run's start, epoch ms) and `did_update` (`-u`) feed the JSON report.
pub fn render_artifact(
    reporter: Reporter,
    files: &[PathBuf],
    names: &[PathBuf],
    res: &[FileResult],
    start_ms: f64,
    did_update: bool,
) -> Option<String> {
    match reporter {
        Reporter::Json => Some(render_json(files, res, start_ms, did_update)),
        Reporter::Junit => Some(render_junit(names, res, &junit_root())),
        Reporter::JestJunit => Some(crate::plugin_reporters::render_junit(names, res)),
        Reporter::Html => Some(crate::plugin_reporters::render_html(names, res)),
        Reporter::Tap => Some(render_tap(names, res, false)),
        Reporter::TapFlat => Some(render_tap(names, res, true)),
        _ => None,
    }
}

/// The vitest human reporter for this run (`None`: an artifact reporter, or
/// `TURBO_LEGACY_REPORTER` set to anything but `0` — turbo-test's own PASS / FAIL lines).
pub fn human_kind(reporter: Reporter, explicit: bool) -> Option<crate::human::Kind> {
    let legacy = std::env::var("TURBO_LEGACY_REPORTER").is_ok_and(|v| !v.is_empty() && v != "0");
    human_kind_for(reporter, explicit, legacy, crate::agent::is_agent_env())
}

/// [`human_kind`] for a `legacy` switch and whether an AI `agent` runs the tests: without
/// `--reporter` (`explicit`) an agent gets vitest's agent reporter.
pub fn human_kind_for(
    reporter: Reporter,
    explicit: bool,
    legacy: bool,
    agent: bool,
) -> Option<crate::human::Kind> {
    use crate::human::Kind;
    match reporter {
        _ if legacy => None,
        Reporter::Verbose => Some(Kind::Verbose),
        Reporter::Dot => Some(Kind::Dot),
        Reporter::Default if agent && !explicit => Some(Kind::Agent),
        Reporter::Default => Some(Kind::Default),
        _ => None,
    }
}

/// `new Date(ms).toTimeString().split(' ')[0]`: the local `HH:MM:SS` (`TZ` decides the zone).
pub fn local_hms(epoch_ms: f64) -> String {
    let secs = (epoch_ms / 1000.0) as libc::time_t;
    // SAFETY: localtime_r / localtime_s write into `tm`, which outlives the call.
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    #[cfg(not(windows))]
    unsafe {
        libc::localtime_r(&secs, &mut tm)
    };
    #[cfg(windows)]
    unsafe {
        libc::localtime_s(&mut tm, &secs)
    };
    format!("{:02}:{:02}:{:02}", tm.tm_hour, tm.tm_min, tm.tm_sec)
}

/// The directory junit names failure frames relative to: `--root` (TURBO_ROOT), else the
/// working directory.
fn junit_root() -> PathBuf {
    let root = std::env::var_os("TURBO_ROOT")
        .map(PathBuf::from)
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_default();
    crate::canon::canonicalize(&root).unwrap_or(root)
}

/// Keep a usable JSON report if the process dies before the final report. Checkpoint the
/// first completed file immediately, then batch writes so large suites don't rewrite the
/// whole report on every completion.
struct JsonCheckpoint<'a> {
    path: &'a str,
    files: &'a [PathBuf],
    start_ms: f64,
    did_update: bool,
    written: usize,
}

impl<'a> JsonCheckpoint<'a> {
    fn new(opts: &'a Options, files: &'a [PathBuf], start_ms: f64) -> Option<Self> {
        opts.output_file
            .as_deref()
            .filter(|_| opts.reporter == Reporter::Json)
            .map(|path| Self {
                path,
                files,
                start_ms,
                did_update: opts.env.iter().any(|(k, _)| *k == "TURBO_UPDATE_SNAPSHOTS"),
                written: 0,
            })
    }

    fn record(&mut self, results: &[FileResult]) {
        if results.len() == self.written {
            return;
        }
        let report = render_json_state(self.files, results, self.start_ms, self.did_update, false);
        if write_json_report(self.path, &report).is_empty() {
            self.written = results.len();
        }
    }
}

// Wake immediately for the first result and on completion. A timer flushes results that
// arrive in the meantime even if the remaining workers never finish their next file.
fn checkpoint_results(
    mut checkpoint: JsonCheckpoint<'_>,
    results: &Mutex<(Vec<FileResult>, bool)>,
    ready: &Condvar,
) {
    let mut state = results.lock().unwrap();
    loop {
        checkpoint.record(&state.0);
        if state.1 {
            break;
        }
        state = if state.0.is_empty() {
            ready.wait(state).unwrap()
        } else {
            ready
                .wait_timeout(state, std::time::Duration::from_millis(250))
                .unwrap()
                .0
        };
    }
}

// Replace the report only after the complete JSON is written, so termination during
// a checkpoint or the final write leaves the previous readable report in place.
fn write_json_report(path: &str, text: &str) -> String {
    use std::io::Write;
    static OUTPUT_SEQ: AtomicUsize = AtomicUsize::new(0);

    let write = || -> std::io::Result<()> {
        let path = Path::new(path);
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        std::fs::create_dir_all(parent)?;
        let seq = OUTPUT_SEQ.fetch_add(1, Ordering::Relaxed);
        let temporary = parent.join(format!(
            ".turbo-test-report-{}-{seq}.tmp",
            std::process::id()
        ));
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        let result = file.write_all(text.as_bytes());
        drop(file);
        let result = result.and_then(|_| std::fs::rename(&temporary, path));
        if result.is_err() {
            let _ = std::fs::remove_file(&temporary);
        }
        result
    };
    match write() {
        Ok(()) => String::new(),
        Err(e) => format!("turbo-test: failed to write --outputFile '{path}': {e}\n"),
    }
}

/// Drop a minimal "run did not complete" placeholder at the `--outputFile` path before
/// discovery so a crash before the final write leaves CI with a parseable file that signals
/// failure rather than a missing file that looks identical to "the job never started"
/// (turbo-test#457). A clean run overwrites this with the real artifact.
fn write_incomplete_run_placeholder(opts: &Options) {
    let Some(path) = opts.output_file.as_deref() else {
        return;
    };
    let text = match opts.reporter {
        Reporter::Json => "{\"numTotalTestSuites\":0,\"numPassedTestSuites\":0,\"numFailedTestSuites\":0,\"numPendingTestSuites\":0,\"numTotalTests\":0,\"numPassedTests\":0,\"numFailedTests\":0,\"numPendingTests\":0,\"numTodoTests\":0,\"testResults\":[],\"success\":false,\"message\":\"turbo-test run did not complete (placeholder — the process crashed or was killed before writing the final report)\"}".to_string(),
        Reporter::Junit | Reporter::JestJunit => "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<testsuites name=\"turbo-test\" tests=\"0\" failures=\"0\" errors=\"1\" time=\"0\">\n  <testsuite name=\"turbo-test\" tests=\"0\" failures=\"0\" errors=\"1\" time=\"0\">\n    <testcase name=\"turbo-test run did not complete\" classname=\"turbo-test\"><error message=\"placeholder\">the process crashed or was killed before writing the final report</error></testcase>\n  </testsuite>\n</testsuites>\n".to_string(),
        Reporter::Html => "<!doctype html><meta charset=\"utf-8\"><title>Incomplete test run</title><p>turbo-test run did not complete (placeholder)</p>".into(),
        Reporter::Tap | Reporter::TapFlat => "TAP version 13\n1..0 # turbo-test run did not complete (placeholder)\n".to_string(),
        _ => return,
    };
    let _ = write_reporter_output(opts.reporter, path, &text);
}

/// Write `text` to the `--outputFile` `path`, creating missing parent dirs. Returns the stderr
/// message for a failed write (empty on success).
fn write_output_file(path: &str, text: &str) -> String {
    if let Some(parent) = Path::new(path).parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    match std::fs::write(path, text) {
        Ok(()) => String::new(),
        Err(e) => format!("turbo-test: failed to write --outputFile '{path}': {e}\n"),
    }
}

fn write_reporter_output(reporter: Reporter, path: &str, text: &str) -> String {
    if reporter == Reporter::Json {
        write_json_report(path, text)
    } else {
        write_output_file(path, text)
    }
}

/// Deliver the artifact: to `output_file` when given (parent dirs created), else to stdout. With
/// a human reporter + `--outputFile`, the plain PASS/FAIL lines are written there (parent dirs
/// created too) so the flag is never silently ignored. Returns the `(stdout, stderr)` text to
/// print; stderr is non-empty exactly when writing `--outputFile` failed, which fails the run.
pub fn emit_output(
    artifact: Option<&str>,
    reporter: Reporter,
    output_file: Option<&str>,
    res: &[FileResult],
) -> (String, String) {
    let (mut stdout, mut stderr) = (String::new(), String::new());
    if let Some(text) = artifact {
        match output_file {
            Some(path) => {
                // vitest's junit writes each line with its newline; its JSON report is one line
                // without one. Both say where the report went (`JUNIT report written to …`).
                let (kind, text) = match reporter {
                    Reporter::Junit => ("JUNIT", format!("{text}\n")),
                    Reporter::Json => ("JSON", text.to_string()),
                    _ => ("", text.to_string()),
                };
                stderr = write_reporter_output(reporter, path, &text);
                if stderr.is_empty() && !kind.is_empty() {
                    let abs = std::path::absolute(path).unwrap_or_else(|_| PathBuf::from(path));
                    stdout = format!("{kind} report written to {}\n", abs.display());
                }
            }
            None => stdout = format!("{text}\n"),
        }
    } else if let (Some(path), false) = (output_file, reporter.is_artifact()) {
        let text: String = res.iter().map(|r| format!("{}\n", r.line)).collect();
        stderr = write_output_file(path, &text);
    }
    (stdout, stderr)
}

/// Wall time as vitest prints it: `1.23s` from one second up, else `456ms`.
pub fn format_duration(wall_ms: f64) -> String {
    if wall_ms >= 1000.0 {
        format!("{:.2}s", wall_ms / 1000.0)
    } else {
        format!("{:.0}ms", wall_ms)
    }
}

/// vitest's `getStateString`: `a failed | b passed | c expected fail | d skipped | e todo
/// (total)` from `[failed, passed, expected fail, skipped, todo]`, the zero parts left out, and
/// `no tests` when the total is 0 (turbo-test#78).
pub fn state_string(counts: [usize; 5], total: usize) -> String {
    state_string_colored(counts, total, &crate::colors::Colors::default())
}

/// [`state_string`] in vitest's colours: failed bold red, passed bold green, expected fail cyan,
/// skipped yellow, todo gray, the separators dim, the total gray (`no tests` dim).
pub fn state_string_colored(counts: [usize; 5], total: usize, c: &crate::colors::Colors) -> String {
    if total == 0 {
        return c.dim("no tests");
    }
    let parts: Vec<String> = counts
        .iter()
        .zip(["failed", "passed", "expected fail", "skipped", "todo"])
        .filter(|(n, _)| **n > 0)
        .map(|(n, label)| {
            let text = format!("{n} {label}");
            match label {
                "failed" => c.bold(&c.red(&text)),
                "passed" => c.bold(&c.green(&text)),
                "expected fail" => c.cyan(&text),
                "skipped" => c.yellow(&text),
                _ => c.gray(&text),
            }
        })
        .collect();
    format!(
        "{}{}",
        parts.join(&c.dim(" | ")),
        c.gray(&format!(" ({total})"))
    )
}

/// Vitest's summary footer (`Test Files` / `Tests` / `Duration`), both lines as its
/// `getStateString`. A file fails if it failed to load, a test failed or a suite / file-level
/// error was reported; one with tasks none of which ran (skipped / todo / pending tests, or
/// only skipped / todo suites) is `skipped`.
/// The `Tests` total counts every test record, pending ones included. Counted from actual
/// results, not `file_count` — under `--bail` some files never run, and those must NOT be
/// reported as passed; the total stays the discovered file count.
pub fn footer(file_count: usize, res: &[FileResult], wall_ms: f64) -> String {
    let (files, tests) = footer_counts(file_count, res, &crate::colors::Colors::default());
    format!(
        "\n Test Files  {files}\n      Tests  {tests}\n   Duration  {}",
        format_duration(wall_ms),
    )
}

/// The footer's `Test Files` and `Tests` values (vitest's `getStateString`).
pub fn footer_counts(
    file_count: usize,
    res: &[FileResult],
    c: &crate::colors::Colors,
) -> (String, String) {
    let files = count_file_slots(res);
    let all: Vec<&TestCase> = res.iter().flat_map(|r| &r.tests).collect();
    let tests = count_test_slots(&all);
    (
        state_string_colored(files, file_count, c),
        state_string_colored(tests, all.len(), c),
    )
}

fn count_file_slots(res: &[FileResult]) -> [usize; 5] {
    let mut files = [0usize; 5];
    for r in res {
        files[file_slot(r)] += 1;
    }
    files
}

fn file_slot(r: &FileResult) -> usize {
    let ran = r
        .tests
        .iter()
        .any(|t| t.status == "passed" || t.status == "failed");
    if r.failed_file {
        0
    } else if !ran && !(r.tests.is_empty() && r.suites.is_empty()) {
        3
    } else {
        1
    }
}

fn count_test_slots(all: &[&TestCase]) -> [usize; 5] {
    let mut tests = [0usize; 5];
    for t in all {
        let slot = match t.status.as_str() {
            "failed" => 0,
            "passed" if t.expected_fail => 2,
            "passed" => 1,
            "skipped" => 3,
            "todo" => 4,
            _ => continue,
        };
        tests[slot] += 1;
    }
    tests
}

/// turbo-test's diagnostic summary line (files, counts, jobs, wall, env setup, cache hit-rate).
pub fn summary(
    file_count: usize,
    t: &Totals,
    jobs: usize,
    wall_ms: f64,
    cache: (u64, u64),
) -> String {
    let avg_setup = if t.setup_n > 0 {
        t.setup_sum / t.setup_n as f64
    } else {
        0.0
    };
    let (hits, misses) = cache;
    let hit_rate = if hits + misses > 0 {
        100.0 * hits as f64 / (hits + misses) as f64
    } else {
        0.0
    };
    format!(
        "\n{} files | {} passed | {} failed | {} load-errors | {} jobs | wall {:.0} ms | env setup {:.2} ms/file | cache {:.0}% hit",
        file_count,
        t.passed,
        t.failed,
        t.errors,
        jobs,
        wall_ms,
        avg_setup / 1000.0,
        hit_rate
    )
}

/// 0 when nothing failed (no failed test, no file that failed to load or reported a suite /
/// file-level error) and the run's other gates passed (`gates_ok`: the coverage gate, if any, and
/// the `--outputFile` write); else 1.
pub fn exit_code(t: &Totals, gates_ok: bool) -> i32 {
    if t.failed == 0 && t.errors == 0 && t.failed_files == 0 && gates_ok {
        0
    } else {
        1
    }
}

/// The whole CLI: launcher front-end (subcommand stripping, config/discovery, `--changed`, …;
/// may exit for terminal cases), then [`parse_args`] + [`run`]. Returns the exit code.
pub fn main_with_args(raw: Vec<String>) -> i32 {
    if let Some((text, code)) = crate::launcher::meta_command(&raw) {
        return print_meta(&text, code);
    }
    let jobs = default_jobs(std::env::var("TURBO_JOBS").ok().as_deref());
    run(parse_args(crate::launcher::prepare(raw), jobs))
}

/// Print a [`crate::launcher::meta_command`] text (stdout when it succeeded, else stderr) and
/// return its exit code.
fn print_meta(text: &str, code: i32) -> i32 {
    if code == 0 {
        print!("{text}");
    } else {
        eprint!("{text}");
    }
    code
}

/// Apply `opts` (env, coverage config), run every file and print the reports. Returns the exit
/// code (2 = usage: no test files).
pub fn run(mut opts: Options) -> i32 {
    if let Err(error) = crate::plugin_reporters::prepare(&mut opts) {
        eprintln!("turbo-test: {error}");
        return 2;
    }
    run_prepared(opts)
}

fn run_prepared(opts: Options) -> i32 {
    if let Some(code) = apply_cli_prelude(&opts) {
        return code;
    }
    // Write a crash-placeholder artifact at the outputFile path BEFORE discovery / V8 init:
    // a CI pipeline that `--reporter json --outputFile report.json` then parses report.json
    // can tell "process crashed before finishing" (placeholder with `success:false`) from
    // "no test files were discovered" (regular empty-ok report) from "run finished". The
    // final write at the end of `run` overwrites this placeholder with the real artifact
    // (turbo-test#457).
    write_incomplete_run_placeholder(&opts);
    let files = apply_shard(opts.files.clone(), opts.shard);
    // An artifact printed to stdout must be the ONLY thing there: test console output goes to
    // stderr then (like the summary line below).
    let artifact_on_stdout = opts.reporter.is_artifact() && opts.output_file.is_none();
    runner::CONSOLE_TO_STDERR.store(artifact_on_stdout, Ordering::Relaxed);
    // vitest's human reporters (turbo-test#94) unless TURBO_LEGACY_REPORTER keeps turbo-test's
    // compact PASS / FAIL lines; without --reporter an AI agent gets vitest's agent reporter.
    // They, and junit (vitest), print each task's console output with its task, and failure
    // frames named in the original source (the test file's transform map, location.rs)
    let human = human_kind(opts.reporter, opts.reporter_explicit);
    let colors = reporter_env(opts.reporter, human.is_some());

    runner::plan_worker_parallelism(opts.jobs);
    runner::plan_window_snapshot(&files);
    runner::init_v8(); // builds the framework snapshot once, before workers spawn

    let history_root = std::env::var_os("TURBO_RUN_HISTORY_ROOT")
        .map(PathBuf::from)
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_default();
    let hist_path = durations_path();
    let hist = load_durations(&hist_path);
    let order = schedule_order(&files, &hist);
    let jobs = opts.jobs.min(files.len()).max(1);

    let start_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_millis() as f64);
    let wall = Instant::now();
    let names = display_names(
        &files,
        std::env::var_os("TURBO_ROOT").map(PathBuf::from).as_deref(),
    );
    let projects = match runner::vitest_projects() {
        Ok(projects) => projects,
        Err(error) => {
            eprintln!("{error}");
            return 1;
        }
    };
    let mut all_files = Vec::new();
    let mut res = Vec::new();
    let mut teardown_failed = false;
    for project in &projects {
        runner::activate_vitest_project(project);
        let result = execute_project(&opts, &files, &names, &order, jobs, start_ms, &history_root);
        let (mut results, failed) = match result {
            Ok(result) => result,
            Err(code) => return code,
        };
        results
            .iter_mut()
            .for_each(|result| result.idx += all_files.len());
        all_files.extend(files.iter().cloned());
        res.extend(results);
        teardown_failed |= failed;
    }
    let files = all_files;
    let names = display_names(
        &files,
        std::env::var_os("TURBO_ROOT").map(PathBuf::from).as_deref(),
    );
    let wall_ms = wall.elapsed().as_secs_f64() * 1000.0;

    let t = tally(&res);
    let code = match human {
        Some(kind) => report_human(
            kind, &opts, &files, &names, &res, &t, &colors, start_ms, wall_ms, &hist_path, hist,
        ),
        None => report_machine(
            &opts, &files, &names, &res, &t, start_ms, wall_ms, jobs, &hist_path, hist,
        ),
    };
    // Opt-out affects only run errors; assertion, load, hook and coverage failures still fail.
    let unhandled = render_unhandled_errors(&res, &names);
    eprint!("{unhandled}");
    code.max(i32::from(teardown_failed))
        .max(unhandled_exit_code(&opts, &files, !unhandled.is_empty()))
}

#[allow(clippy::too_many_arguments)]
fn execute_project(
    opts: &Options,
    files: &[PathBuf],
    names: &[PathBuf],
    order: &[usize],
    jobs: usize,
    start_ms: f64,
    history_root: &Path,
) -> Result<(Vec<FileResult>, bool), i32> {
    std::env::remove_var("TURBO_VITEST_PROVIDED");
    // one context for globalSetup and globalTeardown, made only when the project has either
    let mut globals = None;
    crate::run_history::begin(Path::new(""));
    crate::run_history::capture_project_inputs(history_root);
    if let Some(path) = std::env::var_os("TURBO_TRACK_FORCED_CONFIG") {
        crate::run_history::capture_with_imports(Path::new(&path));
    }
    if let Some(code) = run_jest_global_script(&mut globals, "globalSetup") {
        return Err(code);
    }
    let mut global_dependencies = crate::run_history::finish();
    let vite_start = std::time::SystemTime::now();
    let checkpoint = JsonCheckpoint::new(opts, files, start_ms);
    let mut res = run_files_reporting(
        &Engine::v8(),
        files,
        names,
        order,
        jobs,
        opts.bail,
        checkpoint,
    );
    let (vite_dependencies, vite_failed) =
        collect_vite_inputs(history_root, files, &res, vite_start);
    merge_vite_inputs(files, &mut res, &vite_dependencies);
    crate::run_history::begin(Path::new(""));
    let teardown_failed = run_jest_global_script(&mut globals, "globalTeardown").is_some();
    merge_run_inputs(&mut global_dependencies, crate::run_history::finish());
    record_run_dependencies(
        history_root,
        files,
        &mut res,
        global_dependencies,
        opts,
        vite_failed || teardown_failed,
    );
    drop(globals);
    Ok((res, teardown_failed))
}

fn unhandled_exit_code(opts: &Options, files: &[PathBuf], has_errors: bool) -> i32 {
    let ignore = opts.ignore_unhandled_errors.unwrap_or_else(|| {
        files
            .first()
            .is_some_and(|file| runner::vitest_ignore_unhandled_errors(file))
    });
    i32::from(has_errors && !ignore)
}

fn render_unhandled_errors(results: &[FileResult], names: &[PathBuf]) -> String {
    let mut output = String::new();
    for result in results {
        let name = names
            .get(result.idx)
            .map_or_else(String::new, |path| path.display().to_string());
        for error in &result.unhandled_errors {
            output.push_str(&format!("\nUnhandled error in {name}:\n{error}\n"));
        }
    }
    output
}

fn collect_vite_inputs(
    root: &Path,
    files: &[PathBuf],
    results: &[FileResult],
    started: std::time::SystemTime,
) -> (HashMap<String, crate::run_history::Fingerprints>, bool) {
    let Some(config) = std::env::var_os("TURBO_VITE_WATCH_CONFIG") else {
        return (HashMap::new(), false);
    };
    let (tests, loaded) = loaded_vite_entries(files, results);
    match crate::vite_watch::collect_with_loaded(root, Path::new(&config), &tests, &loaded) {
        Ok(graph) => {
            let changed_during_run = graph.values().flatten().any(|path| {
                std::fs::metadata(path)
                    .and_then(|m| m.modified())
                    .is_ok_and(|time| time > started)
            });
            (
                graph
                    .into_iter()
                    .map(|(test, paths)| {
                        let deps = paths
                            .into_iter()
                            .map(|path| {
                                let hash =
                                    crate::run_history::fingerprint(&path).unwrap_or_default();
                                (path.to_string_lossy().into_owned(), hash)
                            })
                            .collect();
                        (test, deps)
                    })
                    .collect(),
                changed_during_run,
            )
        }
        Err(error) => {
            eprintln!("turbo-test: --since-last-run: {error}; affected tests will rerun until the graph is available.");
            (HashMap::new(), true)
        }
    }
}

fn loaded_vite_entries(
    files: &[PathBuf],
    results: &[FileResult],
) -> (Vec<PathBuf>, HashMap<String, Vec<PathBuf>>) {
    let mut tests = Vec::new();
    let mut loaded = HashMap::new();
    for result in results {
        let (Some(file), Some(deps)) = (files.get(result.idx), &result.dependencies) else {
            continue;
        };
        let file = crate::vite_watch::absolute(file);
        let entries = deps
            .keys()
            .map(PathBuf::from)
            .filter(|path| is_vite_source(path))
            .collect();
        loaded.insert(file.to_string_lossy().into_owned(), entries);
        tests.push(file);
    }
    (tests, loaded)
}

fn is_vite_source(path: &Path) -> bool {
    // Resolution markers are history metadata, not files to probe or hand to Vite.
    path.is_absolute() && path.extension().is_none_or(|ext| ext != "snap") && path.is_file()
}

fn merge_vite_inputs(
    files: &[PathBuf],
    results: &mut [FileResult],
    graph: &HashMap<String, crate::run_history::Fingerprints>,
) {
    for result in results {
        let Some(deps) = result.dependencies.as_mut() else {
            continue;
        };
        let Some(file) = files.get(result.idx) else {
            continue;
        };
        let key = crate::vite_watch::absolute(file)
            .to_string_lossy()
            .into_owned();
        if let Some(vite) = graph.get(&key) {
            deps.extend(vite.clone());
        }
    }
}

// Keep the first observed fingerprint when setup and teardown read the same input.
fn merge_run_inputs(
    global: &mut Option<crate::run_history::Fingerprints>,
    more: Option<crate::run_history::Fingerprints>,
) {
    let Some(more) = more else { return };
    let global = global.get_or_insert_with(HashMap::new);
    for (path, hash) in more {
        global.entry(path).or_insert(hash);
    }
}

fn record_run_dependencies(
    root: &Path,
    files: &[PathBuf],
    results: &mut [FileResult],
    global: Option<crate::run_history::Fingerprints>,
    opts: &Options,
    graph_failed: bool,
) {
    if let Some(global) = global {
        for result in results.iter_mut() {
            if let Some(deps) = &mut result.dependencies {
                for (path, hash) in &global {
                    deps.entry(path.clone()).or_insert_with(|| hash.clone());
                }
            }
        }
    }
    // a name pattern or a tags filter (from the flag, or the config's `tagsFilter`) selects a
    // subset of each file, so the run is not a full record of it
    let partial = opts
        .env
        .iter()
        .any(|(key, _)| *key == "TURBO_TEST_NAME_PATTERN")
        || std::env::var_os(TAGS_FILTER_ENV).is_some();
    crate::run_history::record(root, files, results, partial, graph_failed);
}

/// Run a jest `globalSetup` or `globalTeardown` script if configured.
/// Returns `Some(1)` when the script fails (for globalSetup: abort the run).
fn run_jest_global_script(globals: &mut Option<runner::JestGlobalRealm>, key: &str) -> Option<i32> {
    let cwd = std::env::current_dir().unwrap_or_default();
    if runner::jest_global_scripts(&cwd).is_none() {
        return run_vitest_global_script(globals, key, &cwd);
    }
    let scripts = runner::jest_global_scripts(&cwd)?;
    let path = if key == "globalSetup" {
        scripts.setup
    } else {
        scripts.teardown
    };
    let path = path?;
    let realm = globals.get_or_insert_with(runner::JestGlobalRealm::default);
    if let Err(e) = realm.run(&path, &scripts.root_dir) {
        eprintln!("{key} failed: {e}");
        return Some(1);
    }
    None
}

fn run_vitest_global_script(
    globals: &mut Option<runner::JestGlobalRealm>,
    key: &str,
    cwd: &Path,
) -> Option<i32> {
    let paths = runner::vitest_global_scripts(cwd);
    if paths.is_empty() {
        return None;
    }
    let realm = globals.get_or_insert_with(runner::JestGlobalRealm::default);
    let result = if key == "globalSetup" {
        paths
            .iter()
            .try_for_each(|path| realm.run_vitest(Some(path), cwd))
    } else {
        realm.run_vitest(None, cwd)
    };
    result.err().map(|error| {
        eprintln!("{key} failed: {error}");
        1
    })
}

/// Apply `opts`'s side effects (warnings, env, coverage, allowOnly). Returns `Some(code)` when
/// the CLI should exit immediately (no test files → 2).
fn apply_cli_prelude(opts: &Options) -> Option<i32> {
    for w in &opts.warnings {
        eprintln!("{w}");
    }
    for (k, v) in &opts.env {
        std::env::set_var(k, v);
    }
    for op in &opts.coverage {
        op.apply();
    }
    if opts.files.is_empty() {
        eprintln!("{USAGE}");
        return Some(2);
    }
    // allowOnly off (--no-allowOnly, or vitest's default on CI): plumb to the runtime, which
    // fails the `.only` tasks.
    if !opts.allow_only.unwrap_or_else(|| !crate::ci::is_ci_env()) {
        std::env::set_var("TURBO_TEST_FORBID_ONLY", "1");
    }
    None
}

/// `run`'s human-reporter branch (vitest's default / agent reporters).
#[allow(clippy::too_many_arguments)]
fn report_human(
    kind: crate::human::Kind,
    opts: &Options,
    files: &[PathBuf],
    names: &[PathBuf],
    res: &[FileResult],
    t: &Totals,
    colors: &crate::colors::Colors,
    start_ms: f64,
    wall_ms: f64,
    hist_path: &Path,
    hist: HashMap<String, f64>,
) -> i32 {
    save_durations(hist_path, &update_history(hist, files, res));
    let root = junit_root();
    let (test_files, tests) = footer_counts(files.len(), res, colors);
    let run = crate::human::Run {
        root: &root,
        names,
        wall_ms,
        start: local_hms(start_ms),
        test_files,
        tests,
        did_update: opts.env.iter().any(|(k, _)| *k == "TURBO_UPDATE_SNAPSHOTS"),
        colors: *colors,
    };
    let (out, err) = crate::human::render(kind, res, &run);
    // vitest's human reporters write no --outputFile
    print!("{out}");
    eprint!("{err}");
    let cov_ok = !coverage::enabled() || coverage::report();
    exit_code(t, cov_ok)
}

/// `run`'s machine-reporter / legacy-human branch.
#[allow(clippy::too_many_arguments)]
fn report_machine(
    opts: &Options,
    files: &[PathBuf],
    names: &[PathBuf],
    res: &[FileResult],
    t: &Totals,
    start_ms: f64,
    wall_ms: f64,
    jobs: usize,
    hist_path: &Path,
    hist: HashMap<String, f64>,
) -> i32 {
    if opts.reporter == Reporter::Silent {
        eprint!("{}", crate::plugin_reporters::render_silent(names, res));
    } else {
        print!("{}", render_human(opts.reporter, res));
    }
    save_durations(hist_path, &update_history(hist, files, res));

    let did_update = opts.env.iter().any(|(k, _)| *k == "TURBO_UPDATE_SNAPSHOTS");
    let artifact = render_artifact(opts.reporter, files, names, res, start_ms, did_update);
    let (out, err) = emit_output(
        artifact.as_deref(),
        opts.reporter,
        opts.output_file.as_deref(),
        res,
    );
    print!("{out}");
    eprint!("{err}");
    let output_ok = err.is_empty();

    let summary = summary(
        files.len(),
        t,
        jobs,
        wall_ms,
        runner::transform_cache_stats(),
    );
    // Keep stdout clean for machine artifacts (json/junit/tap) printed to stdout — send the human
    // summary to stderr so it doesn't corrupt the parsed output. Written to --outputFile, the
    // artifact reporters print no footer either (vitest prints only `… report written to …`).
    if opts.reporter == Reporter::Silent {
        // Quiet reporter has no footer; failures above still fail the run.
    } else if opts.reporter.is_artifact() {
        eprintln!("{summary}");
    } else {
        // Human reporters get the vitest-style footer; the turbo diagnostic line follows it.
        println!("{}", footer(files.len(), res, wall_ms));
        println!("{summary}");
    }
    let cov_ok = !coverage::enabled() || coverage::report();
    exit_code(t, cov_ok && output_ok)
}

/// The colours of the reporters, with the runtime's reporter switches set (`human`: vitest's
/// human reporters).
fn reporter_env(reporter: Reporter, human: bool) -> crate::colors::Colors {
    // vitest colours its human reporters as tinyrainbow decides, never under an AI agent; the
    // runtime colours console values and diffs to match
    let colors = crate::colors::Colors {
        on: human
            && !crate::agent::is_agent_env()
            && crate::colors::supported(
                |k| std::env::var(k).ok(),
                &std::env::args().collect::<Vec<_>>(),
            ),
    };
    if colors.on {
        std::env::set_var("TURBO_COLORS", "1");
    }
    if human
        || matches!(
            reporter,
            Reporter::Junit | Reporter::JestJunit | Reporter::Html | Reporter::Silent
        )
    {
        std::env::set_var("TURBO_CAPTURE_LOGS", "1");
        std::env::set_var("TURBO_TASK_LOCATION", "1");
        std::env::set_var("TURBO_ERROR_FRAMES", "1");
    } else if matches!(reporter, Reporter::Tap | Reporter::TapFlat) {
        // a load failure's `at:` (turbo-test#166)
        std::env::set_var("TURBO_TASK_LOCATION", "1");
        std::env::set_var("TURBO_ERROR_FRAMES", "1");
    }
    colors
}

#[cfg(all(test, unix))]
#[path = "cli_tests.rs"]
mod tests;
