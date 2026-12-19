# turbo-test — agent notes

## Releasing / version bumps
**Always bump the version in BOTH files together — they must never drift:**
- `package.json` → `"version"`
- `Cargo.toml` → `version`

A release where these disagree is a bug. Bump both in the same commit.

**Every tagged release MUST add a `CHANGELOG.md` entry — this is mandatory, no exceptions.**
- Add a `## [x.y.z] — <short title>` section (newest first, above the previous release and below
  `## [Unreleased]`) in the SAME commit as the version bump.
- Use Keep-a-Changelog headings (`### Added` / `### Fixed` / `### Performance` / `### Tests`, etc.).
- Record the *why*, not just the *what* — a future reader should understand the motivation.
- A tag without a matching `CHANGELOG.md` entry is an incomplete release. Do not tag without it.

## Build / test loop
- Native binary: `cargo build --release` → produces `target/release/turbo-test`.
- Keep Cargo targets source-specific. Sharing `CARGO_TARGET_DIR` across worktrees can
  reuse stale primary-package artifacts. Cargo's executable path and a binary hash alone
  do not prove which source was built. The profiling builder uses `<source>/target` by
  default; explicit targets must be new or owned by the same source. Choose a fresh path
  for populated unowned targets, and verify built-source identity before reporting results.
- `cli.js` prefers the prebuilt `bin/turbo-test-<platform>-<arch>` over `target/release`.
  After rebuilding, refresh it: `cp target/release/turbo-test bin/turbo-test-darwin-arm64`
  (or run `npm run build`). The staging helper follows Cargo's reported executable,
  including custom target directories and Windows `.exe` names. Otherwise you'll test a stale binary.
- The runtime is built on chai (vitest's expect is a chai 6.3.0 Assertion, turbo-test#160): the
  binary loads the `chai` npm dependency into its snapshot from `TURBO_CHAI` (chai's `index.js`),
  which `cli.js` sets. Running `target/release/turbo-test` directly needs
  `TURBO_CHAI=$PWD/node_modules/chai/index.js` (after `npm ci`); without it the binary stops with
  an error. The test harnesses (`tests/common`, unit tests) use the repo's `node_modules/chai`.
- Coverage needs `node_modules/.bin/esbuild` in the project being tested (the module-runner
  CJS transform path emits the inline source map only via esbuild). A fixture without esbuild
  silently collects no coverage.

## Tests and the coverage gate
- `npm ci` first (npm 10 and npm 11 both supported; CI checks both against the committed
  lock — regenerate it with npm 11 `npm install --package-lock-only` if deps change).
- `cargo test --locked` runs unit tests (`src/*_tests.rs`, wired with `#[path]` from the
  module they test) and CLI integration tests (`tests/*.rs`, helper `tests/common/mod.rs`:
  throwaway projects outside the repo, isolated TMPDIR/TURBO_CACHE_DIR, spawning the real
  binary). Integration tests and the path/V8-sensitive unit modules are `cfg(unix)`.
- `cargo tarpaulin` (reads `tarpaulin.toml`: Llvm engine, `target/cov`, `fail-under = 99.75`)
  is the CI `coverage` gate. New code needs behaviour-asserting tests (happy path + edge
  cases) that keep every line covered; never add coverage-only no-op tests. Use the latest
  Linux artifact to identify missed lines; older counts in historical comments are not
  the current coverage result.
- Dependency-only DOM/V8 repins do not require another full coverage run when runner
  code is unchanged. Validate the fresh build, single-V8 graph, relevant runtime
  regressions and app correctness instead. Keep earlier coverage/timing evidence tied
  to its actual source revision. Rerun coverage for runner code changes or a specific
  coverage-related concern; the 99.75% floor and CI/release requirements stay unchanged.
- CI detection (snapshot update mode `none` on CI) is std-env's `isCI`: `src/ci.rs` over the
  provider table `src/ci_providers.json`. When vitest's std-env changes, re-check the table with
  `node scripts/check-ci-detection.mjs <dir with vitest installed>` (0 mismatches). The test
  harnesses (`tests/common`, `test/compat-api.test.mjs`) drop every variable of that table.
- In-process V8 unit tests must boot isolates from `runner::framework_snapshot()`: the
  read-only heap is process-wide, so a default-snapshot isolate alive alongside
  framework-snapshot ones aborts the test binary.

## Complexity gates
- CI jobs `complexity / rust (cc <= 7)` (`npm run complexity:rust`: turbo-html2pdf's `cc-check`,
  installed from its home at the pinned rev in ci.yml, over every tracked `.rs` file) and
  `complexity / js (cc <= 7)` (`npm run complexity:js`: oxlint `complexity` over the
  complete file list in [package.json](package.json)). That script is the source of truth
  for JavaScript gate inputs. One limit, no allow-list, no baseline.
- Both are blocking since 0.8.0 (turbo-test#240 cleared the backlog; lowered to <= 10 in 0.8.0
  and to <= 7 in 0.8.1 per turbo-test#263; on failure the step summary lists the functions over
  the limit). Every new or changed function stays <= 7: split it, never raise the limit, never
  add an allow-list or a lint-disable comment.

## Performance profiles

Follow [PERFORMANCE-PROFILING.md](docs/PERFORMANCE-PROFILING.md) and
[scripts/perf/README.md](scripts/perf/README.md). Use the saved native/V8/resource workflow,
keep its diagnostic builds out of A/B timings, and retain source/SDK/input provenance.
Commit compact profile JSON and Markdown findings; keep raw captures at a recorded durable path.

## Where the DOM and V8 live

- The in-memory Node stream implementation is `src/node_streams.js`, expanded into the
  runtime at its marker before creating the framework snapshot. It is runner-owned.
- The DOM binding (window/document/CSSOM/forms/events, its probes, Chrome controls and
  tests) is the `turbo-dom-browser-env` crate in miaskiewicz/turbo-dom
  (`crates/turbo-dom-browser-env`); the runner only calls
  `turbo_dom_browser_env::browser_env::{install, enabled, reset, flush_ownership}`. Fix DOM behaviour there.
- V8 is turbo-dom's rusty_v8 fork `turbo-dom-v8` (aliased `v8`). No V8 source is vendored
  here. `bash scripts/check-single-v8.sh` must pass (one turbo-dom-v8, no v8/v8x/turbo-surf-v8).
- The 0.8.11 release uses verified published DOM-family 0.8.11 registry packages
  with their real registry checksums and no private local archive replacement.
  Build, package and platform acceptance remain release gates. Producer-source prep is optional development. Follow
  [BUILDING.md](docs/BUILDING.md) for registry builds and explicit checksum-verified V8 158
  SDK inputs. [RELEASING.md](RELEASING.md) describes the required release checks and
  the tag's registry-only guard.

## Coverage CLI (v0.2.3+)
`--coverage` `--coverage-dir DIR` `--coverage-thresholds lines=,functions=,branches=,statements=`
`--coverage-per-file` `--coverage-reporter lcov,json-summary,text,html`
`--coverage-include GLOB` `--coverage-exclude GLOB` `--coverage-all` (v0.8.3+: unexecuted matching files at zero).
Thresholds/include/exclude are auto-read from the vitest config `coverage` block by the native launcher
when not passed explicitly (flags win).
`statements` (v0.2.6+) is DERIVED: oxc parses each source once (shared with the branch pass —
no extra parse cost) and each executable statement's position is correlated with V8's covered
ranges, the same as branches. It appears in json-summary / text / html and is gateable; lcov has
no statement field so it's omitted there. Tracks lines closely (c8-style).
Include/exclude globs support `{a,b}` brace alternation. The multi-glob separator is a TOP-LEVEL
comma only — commas inside `{ts,tsx}` are NOT split (v0.2.7 fix; the canonical vitest include
`src/**/*.{ts,tsx}` is forwarded comma-joined and was being torn into malformed globs).
Under `--coverage`, 0 instrumented files is a hard FAIL (non-zero exit), never a vacuous 0/0
green — guards against a misconfigured include silently covering nothing.
Mapping V8 ranges back through esbuild's inline map (src/coverage.rs) must respect three things
(turbo-test#34; expected values = vitest's v8 provider, checked against node's V8):
the ESM->CJS interop prologue (export getters + `module.exports = __toCommonJS(...)`) maps to
(0, 0) and is NOT source code (no FN/DA/ranges on line 1 from it); top-level code is counted
only by the module-wide ranges, which open on the wrapper line and close past the map comment
(clamped to the source start/end); and segments often begin with blank columns (indentation,
the space before a token) — skip that lead-in before applying the 1:1 column delta, and credit
a line whose first segment is blank only with the count of the token it points back to.
