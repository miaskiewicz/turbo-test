//! M1 consolidated ModuleRunner — the end-to-end native module substrate.
//!
//! Folds the proven spikes (ESM loader, CJS + interop, oxc transform) into one engine
//! and adds the remaining M1 surface: `import.meta`, dynamic `import()`, and `vi.mock`
//! interception/hoisting at the loader level. Ships a minimal test runtime
//! (describe/it/expect/vi) so real logic test files run end-to-end and report pass/fail.
//! The minimal runtime is a placeholder for the REAL @vitest/* framework baked in at M3.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Allocate a `v8::String` from a Rust `&str` or panic. Collapses the OOM-guard pattern
/// `let Some(x) = v8::String::new(scope, s) else { return; };` (which ran 3 lines, two of
/// them unreachable in test scope) to a single call. V8 string allocation only returns None
/// on out-of-memory / overflow: effectively unreachable in the runner's test workload, so a
/// panic matches how `.expect()` is used elsewhere for provably-unreachable V8 failures.
macro_rules! v8_str {
    ($scope:expr, $s:expr) => {
        v8::String::new($scope, $s).expect("v8::String::new failed (OOM)")
    };
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Esm,
    Cjs,
}

/// A graph request's view of a CommonJS module (`esm_cjs::graph_interop_rewrite`).
#[derive(Clone, Copy, PartialEq)]
enum Variant {
    /// `?__tt_ns`: its default export is vitest's interop namespace object
    Ns,
    /// `?__tt_star`: that namespace's names (what `export *` re-exports)
    Star,
    /// `?__tt_node`: Node's namespace (default `module.exports`, `'module.exports'`, names)
    Node,
}

#[path = "jest_esm_mocks.rs"]
mod jest_esm_mocks;

#[derive(Default)]
struct Registry {
    jest_esm_pending: HashMap<i32, jest_esm_mocks::PendingNamespace>,
    jest_esm_modules: HashMap<String, v8::Global<v8::Module>>,
    jest_esm_setup_modules: HashMap<String, v8::Global<v8::Module>>,
    jest_esm_module_scopes: Vec<HashMap<String, v8::Global<v8::Module>>>,
    propagated_cjs_errors: HashMap<PathBuf, Vec<v8::Global<v8::Value>>>,
    esm_by_path: HashMap<PathBuf, v8::Global<v8::Module>>,
    coverage_scripts: HashMap<(PathBuf, i32), Arc<crate::coverage::CompiledScript>>,
    cjs_synth_by_path: HashMap<PathBuf, v8::Global<v8::Module>>,
    cjs_exports: HashMap<PathBuf, v8::Global<v8::Value>>,
    /// A package bundle's sub-modules (turbo-test#316): path -> the bundle's lazy `require_mN`
    /// init, run by the module's first require so it shares the bundle's instance.
    cjs_lazy: HashMap<PathBuf, v8::Global<v8::Function>>,
    /// Genuine (unmocked) exports of every real module loaded via load_cjs, kept even after a
    /// mock overwrites cjs_exports — so vi.importActual/importOriginal returns the real module
    /// without re-running it (avoids dual instances of singletons like react-query).
    real_exports: HashMap<PathBuf, v8::Global<v8::Value>>,
    /// The REAL ES module record of a mocked path, linked by an external package's own `import`
    /// (Node loads that package, never seeing vi.mock; turbo-test#218).
    real_esm: HashMap<PathBuf, v8::Global<v8::Module>>,
    cjs_export_names: HashMap<PathBuf, Vec<String>>,
    path_by_hash: HashMap<i32, PathBuf>,
    /// The ES-module graph's synthetic modules of a CommonJS module's namespace (`?__tt_ns` /
    /// `?__tt_star` / `?__tt_node` requests, turbo-test#133): module hash -> (module path, kind,
    /// export names).
    variant_by_hash: HashMap<i32, (PathBuf, Variant, Vec<String>)>,
    /// vi.mock interception: resolved path -> factory source. Consulted on load.
    mocks: HashMap<PathBuf, String>,
    /// CJS modules currently executing (path -> their `module` object). A circular require()
    /// returns the in-progress module's live `exports` (Node behavior) instead of reloading.
    loading: HashMap<PathBuf, v8::Global<v8::Object>>,
    /// Named imports requested from a mock path by bundle code — so the synthetic module
    /// exposes them even if the mock factory omitted them (vitest's lenient behavior:
    /// missing named exports read as undefined rather than a link-time SyntaxError).
    extra_exports: HashMap<PathBuf, Vec<String>>,
    /// Layer-B lazy module stubs (TURBO_LAZY_STUBS): per-isolate Proxy namespace per barrel
    /// specifier. Built once on first require, reused for every importer in this file's isolate.
    lazy_stub_ns: HashMap<String, v8::Global<v8::Value>>,
    legacy_esm: HashMap<PathBuf, LegacyEsmModule>,
    /// Reverse dependency map for isolate-reuse mock-graph invalidation: imported path -> set of
    /// paths that require()d it. When a file mocks module M, every (transitive) importer of M is
    /// evicted so it re-imports the mock instead of the version it captured under an old mock.
    import_edges: HashMap<PathBuf, std::collections::HashSet<PathBuf>>,
    /// Generated ESM bundle (cache path) -> the ORIGINAL source dir it was built from. The bundle
    /// lives in the cache dir (no node_modules beside it), so resolve_callback resolves its
    /// externalized bare imports relative to this dir instead of the cache file's location.
    bundle_src_dir: HashMap<PathBuf, PathBuf>,
}

struct LegacyEsmModule {
    exports: v8::Global<v8::Value>,
    module: v8::Global<v8::Module>,
    names: Vec<String>,
}

thread_local! {
    static REGISTRY: RefCell<Registry> = RefCell::new(Registry::default());
    /// Force a single file onto the FRESH (per-file isolate) path even when reuse is enabled —
    /// used by the fresh-retry: a file that failed under reuse is re-run in a clean isolate
    /// (authoritative) so cross-file leak artifacts don't count as real failures.
    static FORCE_FRESH: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Isolate-reuse (TURBO_REUSE_ISOLATE): one persistent isolate + context per worker thread,
    /// reused across files so node_modules barrels are evaluated once, not per file.
    static REUSE_ISO: RefCell<Option<v8::OwnedIsolate>> = const { RefCell::new(None) };
    static REUSE_CTX: RefCell<Option<v8::Global<v8::Context>>> = const { RefCell::new(None) };
    static DOM_INSTALLED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// CommonJS-first module resolution (jest/node backend projects). Set once per run from the
    /// entry's project: a jest config with a node test environment resolves the `require` export
    /// condition (the build Node uses), so sequelize/tslib/lexical/etc. get their working CJS
    /// build instead of an ESM build that breaks once bundled to CJS (imports too). Off (ESM-first:
    /// Node's conditions, `import` for an import and `require` for a require(), turbo-test#134)
    /// for vitest/React projects.
    static CJS_FIRST_RESOLUTION: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The file belongs to a jest project (a jest config, no vitest config nearer or above it):
    /// jest's per-file environment (JEST_WORKER_ID) applies whatever its testEnvironment.
    static JEST_PROJECT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// This file's raw source has a top-level `import` statement BEFORE every top-level
    /// `const/let/var` declaration: under jest, `babel-plugin-jest-hoist` moves `jest.mock(...)`
    /// above that import, so the hoisted factory's require loads the mocked module before the
    /// mock-prefixed const runs — a TDZ real Jest 30 reports. Guards the jest branch of
    /// `hoist_mock_lines` (turbo-test#445). Set per-file by `finish_mr_cjs` / `native_transform_cjs`.
    static JEST_IMPORT_BEFORE_MOCK_CONST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Module specs of the file's top-level `import` statements that appear BEFORE the first
    /// top-level `const/let/var` in authored source. Esbuild hoists every ES import to the top
    /// of the CJS output, erasing that source order; the jest-flavored hoist uses this set to
    /// restore it — a require whose spec is here stays BEFORE the mock-prefixed const, while an
    /// import that was authored AFTER the const (turbo-test#429's `./service`) moves after it,
    /// matching ts-jest's source-order emission. Set per-file by `finish_mr_cjs` /
    /// `native_transform_cjs`.
    static JEST_IMPORTS_BEFORE_MOCK_CONST: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// Jest `moduleDirectories`: additional directories to search for bare modules besides
    /// `node_modules` (turbo-test#345). Empty when unconfigured (only `node_modules`).
    static CUSTOM_MODULE_DIRS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// Jest `customExportConditions`: additional package.json export conditions appended to
    /// the resolver's condition set (turbo-test#345). Empty when unconfigured.
    static CUSTOM_EXPORT_CONDITIONS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// Jest `moduleNameMapper`: pairs of (prefix, replacement) derived from the jest config's
    /// moduleNameMapper object (turbo-test#335). Each entry maps a simple `^prefix(.*)$`
    /// pattern to a replacement path (`$1` is the capture). Empty when unconfigured.
    static MODULE_NAME_MAPPER: RefCell<Vec<NameMapping>> = const { RefCell::new(Vec::new()) };
    /// `resolve_config_id` of the jest config the resolver options above come from (0: none).
    static RESOLVE_CONFIG_ID: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    /// Set while resolve+drain of pending vi.mock factories is in progress. An async factory's
    /// `await import('<self>')` re-enters load_cjs(drain_mocks=true) for the real module; without
    /// this guard that nested call would drain (and clear) the very queue we're mid-resolving,
    /// registering the still-pending factory promise as an empty mock. While set, load_cjs leaves
    /// the pending-mock queue untouched so the outer drain registers the resolved exports.
    static RESOLVING_MOCKS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Mock targets registered by setup files (run once per worker) — kept across files in the
    /// reuse path so e.g. the analytics mock survives, while per-file test mocks are evicted.
    static SETUP_MOCKS: RefCell<std::collections::HashSet<PathBuf>> = RefCell::new(std::collections::HashSet::new());
    /// The error of a setup file that threw when the reused isolate ran them (once per worker):
    /// every file on that isolate fails with it, as each would under vitest.
    static REUSE_SETUP_ERROR: RefCell<Option<String>> = const { RefCell::new(None) };
    /// Snapshot (shallow clone) of each setup-mock's exports taken after the first file. A test
    /// file that re-mocks a setup path mutates the shared exports in place (to preserve identity
    /// for cached importers); restoring from this snapshot before the next file undoes that, so
    /// one file's analytics mock doesn't leak into the rest.
    static SETUP_MOCK_SNAPSHOT: RefCell<HashMap<PathBuf, v8::Global<v8::Value>>> = RefCell::new(HashMap::new());
}

/// The registered CommonJS exports of the items' paths that have them: (path, item, exports).
fn live_cjs_exports<T>(items: Vec<(PathBuf, T)>) -> Vec<(PathBuf, T, v8::Global<v8::Value>)> {
    REGISTRY.with(|r| {
        let reg = r.borrow();
        let live = |(p, t): (PathBuf, T)| Some((reg.cjs_exports.get(&p)?.clone(), p, t));
        items
            .into_iter()
            .filter_map(live)
            .map(|(g, p, t)| (p, t, g))
            .collect()
    })
}

/// Shallow-clone each setup-mock's current exports into SETUP_MOCK_SNAPSHOT (called once, after
/// the first file's setup runs).
fn snapshot_setup_mocks(scope: &mut v8::PinScope) {
    let paths: Vec<(PathBuf, ())> =
        SETUP_MOCKS.with(|s| s.borrow().iter().map(|p| (p.clone(), ())).collect());
    let global = scope.get_current_context().global(scope);
    for (p, (), g) in live_cjs_exports(paths) {
        let obj = v8::Local::new(scope, &g);
        // (exports that are not an object have nothing to snapshot)
        if let Some(o) = obj.to_object(scope) {
            let names = object_keys(scope, global, obj);
            let clone = v8::Object::new(scope);
            for n in &names {
                if let Some(k) = v8::String::new(scope, n) {
                    if let Some(v) = o.get(scope, k.into()) {
                        clone.set(scope, k.into(), v);
                    }
                }
            }
            let clone_val: v8::Local<v8::Value> = clone.into();
            let cg = v8::Global::new(scope, clone_val);
            SETUP_MOCK_SNAPSHOT.with(|s| s.borrow_mut().insert(p, cg));
        }
    }
}

/// Restore each setup-mock's exports from its snapshot (called before every file after the
/// first), copying the saved props back onto the live (identity-preserved) exports object.
fn restore_setup_mocks(scope: &mut v8::PinScope) {
    let snaps: Vec<(PathBuf, v8::Global<v8::Value>)> = SETUP_MOCK_SNAPSHOT.with(|s| {
        s.borrow()
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    });
    let global = scope.get_current_context().global(scope);
    for (_, cg, lg) in live_cjs_exports(snaps) {
        let live = v8::Local::new(scope, &lg);
        let clone = v8::Local::new(scope, &cg);
        if let (Some(dst), Some(src)) = (live.to_object(scope), clone.to_object(scope)) {
            let names = object_keys(scope, global, clone);
            for n in &names {
                if let Some(k) = v8::String::new(scope, n) {
                    if let Some(v) = src.get(scope, k.into()) {
                        dst.set(scope, k.into(), v);
                    }
                }
            }
        }
    }
}

/// Zero-config speed mode: reuse the worker's isolate across files (like vitest `isolate:false`).
/// Reads the decision cached by reuse_decision() (set at the top of run_test_file); false until then.
fn reuse_isolate_enabled() -> bool {
    REUSE_DECISION.load(std::sync::atomic::Ordering::Relaxed)
}

/// Whether the CURRENT file runs on the reuse path (the persistent isolate). Under the reuse
/// switch some files still run on a fresh per-file isolate: the fresh-isolate retry
/// (FORCE_FRESH) and every file under `--coverage` (run_test_file's dispatch). Mock
/// registration's reuse-only behaviour (patching a re-mock into the existing exports object,
/// mock-graph invalidation) must follow the path, not the switch.
fn on_reuse_path() -> bool {
    reuse_isolate_enabled() && !FORCE_FRESH.with(|f| f.get()) && !crate::coverage::enabled()
}

/// Mock-graph invalidation: when `target` is (re-)mocked, evict every app module that
/// (transitively) require()d it, so each re-imports the new mock instead of the stale version it
/// captured under a prior mock/real load. node_modules importers are NOT evicted (re-evaluating
/// them would re-trigger the emotion/MUI singleton accumulation that keeping modules warm avoids).
/// A MOCKED importer is neither evicted nor walked through: its exports are its mock, which does
/// not depend on what it imports (evicting them left it "mocked but no exports", read as `{}`),
/// and its importers already see that mock.
fn invalidate_importers(target: &Path) {
    REGISTRY.with(|r| {
        let mut reg = r.borrow_mut();
        let mut stack = vec![target.to_path_buf()];
        let mut seen = std::collections::HashSet::new();
        let mut to_evict: Vec<PathBuf> = Vec::new();
        while let Some(m) = stack.pop() {
            let importers = reg.import_edges.get(&m).cloned().unwrap_or_default();
            for imp in importers {
                if imp.to_string_lossy().contains("/node_modules/") || reg.mocks.contains_key(&imp)
                {
                    continue;
                }
                if !seen.insert(imp.clone()) {
                    continue;
                }
                to_evict.push(imp.clone());
                stack.push(imp);
            }
        }
        for p in &to_evict {
            reg.cjs_exports.remove(p);
            reg.cjs_synth_by_path.remove(p);
            reg.cjs_export_names.remove(p);
            reg.real_exports.remove(p);
            reg.esm_by_path.remove(p);
        }
    });
}

/// The ES modules of the registry that a failed file left linked but never evaluated: a module
/// that threw while the graph evaluated stops the modules after it, which stay bound to that
/// file's mocks (turbo-test#79). Evaluating one in a later file would evaluate those stale
/// links, so the reuse reset drops them and the next importer loads them afresh.
fn unevaluated_modules(scope: &mut v8::PinScope) -> Vec<PathBuf> {
    let modules: Vec<(PathBuf, v8::Global<v8::Module>)> = REGISTRY.with(|r| {
        let reg = r.borrow();
        reg.esm_by_path
            .iter()
            .map(|(p, m)| (p.clone(), m.clone()))
            .collect()
    });
    modules
        .into_iter()
        .filter(|(_, m)| {
            !matches!(
                v8::Local::new(scope, m).get_status(),
                v8::ModuleStatus::Evaluated | v8::ModuleStatus::Errored
            )
        })
        .map(|(p, _)| p)
        .collect()
}

/// Per-file registry reset for the reuse path: drop app modules + ALL mocks, but KEEP genuinely
/// evaluated node_modules modules so the next file reuses them (the whole point). Any node_modules
/// path that was MOCKED in the prior file is evicted too, so the next file gets the real module,
/// and so is every module in `stale` (unevaluated_modules).
fn reset_app_registry(stale: &[PathBuf]) {
    REGISTRY.with(|r| {
        let mut reg = r.borrow_mut();
        let setup_mocks = SETUP_MOCKS.with(|s| s.borrow().clone());
        // vitest isolate:false caches the WHOLE module graph (app + node_modules) across files
        // and only re-runs each unique entry test file. Re-evaluating app modules per file would
        // re-register into kept singletons (emotion/MUI styled caches, react-transition-group)
        // until rendering breaks (~100 files in). So KEEP every evaluated module; evict only the
        // modules a TEST file mocked (not setup mocks), so the next file re-resolves the real
        // module (or applies its own mock). The entry test files are each loaded once (unique
        // path) so they never collide; their describe/it re-run because each is a fresh entry.
        let test_mocked: Vec<PathBuf> = reg
            .mocks
            .keys()
            .filter(|p| !setup_mocks.contains(*p))
            .cloned()
            .collect();
        let evict = |p: &PathBuf| test_mocked.contains(p) || stale.contains(p);
        reg.cjs_exports.retain(|p, _| !evict(p));
        reg.cjs_synth_by_path.retain(|p, _| !evict(p));
        reg.cjs_lazy.retain(|p, _| !evict(p));
        reg.cjs_export_names.retain(|p, _| !evict(p));
        reg.real_exports.retain(|p, _| !evict(p));
        reg.real_esm.retain(|p, _| !evict(p));
        reg.esm_by_path.retain(|p, _| !evict(p));
        let live: std::collections::HashSet<PathBuf> = reg
            .cjs_exports
            .keys()
            .chain(reg.esm_by_path.keys())
            .cloned()
            .collect();
        reg.path_by_hash.retain(|_, p| live.contains(p));
        reg.variant_by_hash.retain(|_, (p, _, _)| live.contains(p));
        // keep setup mocks in the mock registry; drop test-file mocks
        reg.mocks.retain(|p, _| setup_mocks.contains(p));
        reg.extra_exports.clear();
        reg.loading.clear();
        reg.propagated_cjs_errors.clear();
        reg.lazy_stub_ns.clear();
        reg.legacy_esm.clear();
    });
}

/// Parsed `resolve.alias`/`test.alias` (from launcher's TURBO_ALIAS), as oxc alias entries. Cached
/// for the process — the config is fixed for a whole run. Empty when no aliases are configured.
fn config_alias_list() -> oxc_resolver::Alias {
    thread_local! {
        static ALIASES: RefCell<Option<oxc_resolver::Alias>> = const { RefCell::new(None) };
    }
    ALIASES.with(|c| {
        if let Some(a) = c.borrow().as_ref() {
            return a.clone();
        }
        let parsed: oxc_resolver::Alias = std::env::var("TURBO_ALIAS")
            .ok()
            .map(|raw| parse_alias_list(&raw))
            .unwrap_or_default();
        *c.borrow_mut() = Some(parsed.clone());
        parsed
    })
}

/// Parse the TURBO_ALIAS wire format: records separated by U+001E, each `key U+001F path`.
/// Records with an empty key or path (or no separator) are dropped.
fn parse_alias_list(raw: &str) -> oxc_resolver::Alias {
    raw.split('\u{1e}')
        .filter_map(|rec| {
            let (k, v) = rec.split_once('\u{1f}')?;
            if k.is_empty() || v.is_empty() {
                return None;
            }
            Some((
                k.to_string(),
                vec![oxc_resolver::AliasValue::Path(v.to_string())],
            ))
        })
        .collect()
}

/// Cached node-resolution Resolver (oxc_resolver) for bare specifiers / node_modules.
fn base_resolve_options(
    tsconfig: Option<PathBuf>,
    esm: bool,
    require_fallback: bool,
) -> oxc_resolver::ResolveOptions {
    let strs = |xs: &[&str]| xs.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    // As Node resolves for vitest (which runs packages through Node, turbo-test#134): an `import`
    // matches a package's `import` condition, a `require()` its `require` condition; either reads
    // `main` before `module` (Node ignores `module`; it stays the fallback of a package without
    // `main`). A package without a dual build is then one instance for both; one with an
    // `import` and a `require` build is two, as under Node (the dual-package hazard is the
    // package's). `module` is not a condition (vitest 4.1.12 loads `{ module, default }`'s
    // `default` build, as Node); the `module` main field still covers packages without `main`.
    //
    // NO "node" condition: turbo-test runs in a browser-like V8 (turbo-dom, esbuild
    // --platform=browser), and packages' `node` builds target the real Node runtime — they pull
    // node-only APIs and, worse, TOP-LEVEL AWAIT (e.g. lexical's *.node.mjs does
    // `const mod = await import(...)`), which esbuild cannot emit as --format=cjs. That bundle
    // then fails and falls back to a raw-.mjs CJS compile → "Unexpected token 'export'" load
    // errors. Dropping `node` makes the resolver pick the package's `default`/`browser` build,
    // which is the right target for this env and CJS-compiles cleanly.
    //
    // `development` is a condition (turbo-test#211): vitest runs in development mode and matches
    // it, for an import and a require() alike (@emotion/sheet's development build).
    //
    // `require` is never a condition of an import (turbo-test#200): oxc matches the package's keys
    // in ITS order, so `{ require, default }` would pick the CJS build where Node/vitest load
    // `default`. Only an import that resolves nothing retries with `require` appended
    // (`require_fallback`) so require-only packages still load; a require() that resolves nothing
    // retries as an import (`resolve_spec_as_uncached`).
    //
    // A jest/node backend (NestJS, sequelize, ts-jest) is a CommonJS world: packages are
    // `require()`d, so their `require`/`node`/`default` export condition is the build that works
    // (sequelize's `lib/index.mjs` ESM build, picked by the `import` condition, loses
    // `DataTypes.ENUM` once bundled to CJS; `lib/index.js` is correct). Resolve CJS-first for such
    // projects, imports included. `node`/`default` cover packages that only ship ESM, and a
    // CJS-first bundle of an ESM file still works (esbuild ESM->CJS).
    // Condition matching is by the package's own key order against this SET — so to make `require`
    // win we must OMIT `import`/`module`/`browser`, not merely reorder. `node`/`default` still
    // cover packages without a `require` condition.
    let (conditions, mains): (&[&str], &[&str]) = if CJS_FIRST_RESOLUTION.with(|c| c.get()) {
        (
            &["require", "node", "default"],
            &["main", "module", "browser"],
        )
    } else if esm && require_fallback {
        (
            &["development", "import", "browser", "default", "require"],
            &["browser", "main", "module"],
        )
    } else if esm {
        (
            &["development", "import", "browser", "default"],
            &["browser", "main", "module"],
        )
    } else {
        (
            &["development", "require", "browser", "default"],
            &["browser", "main", "module"],
        )
    };
    // turbo-test#345: jest `customExportConditions` — additional conditions appended to the set.
    let mut cond_names = strs(conditions);
    CUSTOM_EXPORT_CONDITIONS.with(|c| cond_names.extend(c.borrow().iter().cloned()));
    // turbo-test#345: jest `moduleDirectories` — custom resolve directories besides
    // `node_modules`. The default is `["node_modules"]`; when configured, the value replaces
    // the default (jest semantics).
    let modules = CUSTOM_MODULE_DIRS.with(|m| {
        let v = m.borrow();
        if v.is_empty() {
            strs(&["node_modules"])
        } else {
            v.clone()
        }
    });
    oxc_resolver::ResolveOptions {
        extensions: strs(&[
            ".ts", ".tsx", ".mjs", ".js", ".jsx", ".cjs", ".json", ".node",
        ]),
        condition_names: cond_names,
        main_fields: strs(mains),
        modules,
        // vitest/vite `resolve.alias` + `test.alias` (launcher → TURBO_ALIAS). oxc matches an alias
        // key exactly or as a `key/`-prefixed path, so `@` -> /abs/src turns `@/foo` into
        // /abs/src/foo (and leaves `@scope/pkg` alone). tsconfig `paths` stay separate (below).
        alias: config_alias_list(),
        // tsconfig `paths` aliases (e.g. "@/*" -> "./src/*"): the module-runner keeps
        // `require("@/...")` in transformed output (esbuild transform doesn't apply paths), so
        // the resolver must. Manual with the nearest tsconfig (Auto discovers from cwd, wrong).
        tsconfig: tsconfig.map(|config_file| {
            oxc_resolver::TsconfigDiscovery::Manual(oxc_resolver::TsconfigOptions {
                config_file,
                references: oxc_resolver::TsconfigReferences::Auto,
            })
        }),
        ..Default::default()
    }
}

/// Nearest tsconfig.json walking up from `dir` (so `paths` aliases resolve per project).
fn nearest_tsconfig(dir: &Path) -> Option<PathBuf> {
    if let Some(project) = crate::plugin_transforms::selected_tsconfig() {
        return Some(project);
    }
    // E12: memoize per-dir. Pure function of the filesystem layout, stable for a whole run, but
    // called on EVERY resolve (resolver_for) and re-walks the tree with is_file() syscalls each
    // time. A thread-local cache turns repeat lookups for the same dir into a hashmap hit.
    if e12_enabled() {
        thread_local! {
            static TSC_MEMO: RefCell<HashMap<PathBuf, Option<PathBuf>>> = RefCell::new(HashMap::new());
        }
        if let Some(v) = TSC_MEMO.with(|m| m.borrow().get(dir).cloned()) {
            return v;
        }
        let v = nearest_tsconfig_uncached(dir);
        TSC_MEMO.with(|m| m.borrow_mut().insert(dir.to_path_buf(), v.clone()));
        return v;
    }
    nearest_tsconfig_uncached(dir)
}

fn nearest_tsconfig_uncached(dir: &Path) -> Option<PathBuf> {
    // turbo-test#317: a dependency's published tsconfig (e.g. `side-channel/tsconfig.json`
    // extending a dev-only `@ljharb/tsconfig` not installed by the consumer) must not poison
    // the resolver. tsconfig `paths` are only useful for the project's own code, so skip any
    // tsconfig found inside `node_modules`.
    if in_node_modules(dir) {
        return None;
    }
    let mut d = Some(dir);
    while let Some(cur) = d {
        let tc = cur.join("tsconfig.json");
        if tc.is_file() {
            return Some(tc);
        }
        d = cur.parent();
    }
    None
}

/// Whether `dir` is inside a `node_modules` tree (any ancestor is named `node_modules`).
fn in_node_modules(dir: &Path) -> bool {
    dir.components().any(|c| c.as_os_str() == "node_modules")
}

/// Is `abs` an ES module (so its imports resolve with the "import" condition)? .mjs/.ts/.tsx are
/// ESM; .cjs is CJS; .js follows the nearest package.json "type".
fn is_esm_module(abs: &Path) -> bool {
    // E12: memoize per-file. Pure function of the filesystem layout, stable for a whole run, but
    // called on every module load (native_require) and re-reads package.json up the tree each time.
    if e12_enabled() {
        thread_local! {
            static ESM_MEMO: RefCell<HashMap<PathBuf, bool>> = RefCell::new(HashMap::new());
        }
        if let Some(v) = ESM_MEMO.with(|m| m.borrow().get(abs).copied()) {
            return v;
        }
        let v = is_esm_module_uncached(abs);
        ESM_MEMO.with(|m| m.borrow_mut().insert(abs.to_path_buf(), v));
        return v;
    }
    is_esm_module_uncached(abs)
}

fn is_esm_module_uncached(abs: &Path) -> bool {
    match abs.extension().and_then(|e| e.to_str()) {
        Some("mjs" | "mts" | "ts" | "tsx" | "jsx") => true,
        Some("cjs" | "cts") => false,
        _ => {
            let mut d = abs.parent();
            while let Some(dir) = d {
                if let Ok(s) = std::fs::read_to_string(dir.join("package.json")) {
                    return s.contains("\"type\": \"module\"") || s.contains("\"type\":\"module\"");
                }
                d = dir.parent();
            }
            false
        }
    }
}

/// The resolvers by (nearest tsconfig, ESM importer, CJS-first resolution, require_fallback,
/// custom module dirs, custom export conditions).
type ProjectResolver = oxc_resolver::ResolverGeneric<crate::ts_cjs_interop::ConfigFileSystem>;

type ResolverCache = HashMap<
    (
        Option<PathBuf>,
        bool,
        bool,
        bool,
        Vec<String>,
        Vec<String>,
        bool,
    ),
    std::rc::Rc<ProjectResolver>,
>;

/// A resolver configured for the nearest tsconfig of `from_dir` + the importer's module kind
/// (ESM vs CJS conditions), cached per (tsconfig, esm).
fn resolver_for(from_dir: &Path, esm: bool) -> std::rc::Rc<ProjectResolver> {
    resolver_with(from_dir, esm, false)
}

/// `resolver_for`, optionally with the import conditions' `require` fallback (turbo-test#200).
fn resolver_with(
    from_dir: &Path,
    esm: bool,
    require_fallback: bool,
) -> std::rc::Rc<ProjectResolver> {
    thread_local! {
        static RESOLVERS: RefCell<ResolverCache> = RefCell::new(HashMap::new());
    }
    // CJS-first mode, custom module dirs and export conditions are part of the key so a flip
    // rebuilds the resolver (they change the resolve options).
    let key = (
        nearest_tsconfig(from_dir),
        esm,
        CJS_FIRST_RESOLUTION.with(|c| c.get()),
        require_fallback,
        CUSTOM_MODULE_DIRS.with(|m| m.borrow().clone()),
        CUSTOM_EXPORT_CONDITIONS.with(|c| c.borrow().clone()),
        crate::vue::enabled(from_dir),
    );
    RESOLVERS.with(|m| {
        if let Some(r) = m.borrow().get(&key) {
            return r.clone();
        }
        let mut options = base_resolve_options(key.0.clone(), esm, require_fallback);
        if key.6 {
            options.extensions.push(".vue".into());
        }
        let files = crate::ts_cjs_interop::ConfigFileSystem::for_config(key.0.as_deref());
        let r = std::rc::Rc::new(ProjectResolver::new_with_file_system(files, options));
        m.borrow_mut().insert(key, r.clone());
        r
    })
}

/// Decide CJS-first resolution for a project: true when the nearest config is a jest config with a
/// node (non-DOM) test environment and there's no vitest config — i.e. a CommonJS backend. Walks
/// up from `entry`; a vitest config short-circuits to ESM-first.
fn cjs_first_project(entry: &Path) -> bool {
    // E12: memoize keyed by the start dir (entry.parent()). The result is a pure function of the
    // directory's ancestor chain — NOT the filename — so every test file in a directory shares one
    // answer, yet each file otherwise re-walks up reading ~11 config names + package.json per dir.
    if e12_enabled() {
        if let Some(dir) = entry.parent() {
            thread_local! {
                static CJS_MEMO: RefCell<HashMap<PathBuf, bool>> = RefCell::new(HashMap::new());
            }
            if let Some(v) = CJS_MEMO.with(|m| m.borrow().get(dir).copied()) {
                return v;
            }
            let v = cjs_first_project_uncached(entry);
            CJS_MEMO.with(|m| m.borrow_mut().insert(dir.to_path_buf(), v));
            return v;
        }
    }
    cjs_first_project_uncached(entry)
}

/// Whether `entry` runs with Jest's behaviour where Jest and vitest differ (`.each` titles,
/// `toThrow`, …): `TURBO_TEST_COMPAT=jest|vitest` (`--compat`) when set, else detected.
fn jest_project(entry: &Path) -> bool {
    compat_override().unwrap_or_else(|| jest_config_governs(entry))
}

/// `TURBO_TEST_COMPAT`: `jest` → Some(true), `vitest` → Some(false), unset / `auto` / anything
/// else → None (detect).
fn compat_override() -> Option<bool> {
    match std::env::var("TURBO_TEST_COMPAT")
        .ok()?
        .to_ascii_lowercase()
        .as_str()
    {
        "jest" => Some(true),
        "vitest" => Some(false),
        _ => None,
    }
}

/// Whether `entry` is governed by a jest config: walking up, a jest config (file or package.json
/// block) found before any vitest config (the rule `runtime_config_for` reads configs by).
fn jest_config_governs(entry: &Path) -> bool {
    if let Some(config) = selected_run_config_for(entry) {
        return config.jest;
    }
    for d in entry.ancestors().skip(1) {
        if VITEST_CONFIG_FILES.iter().any(|v| d.join(v).is_file()) {
            return false;
        }
        if jest_config_text(d).is_some() {
            return true;
        }
    }
    false
}

fn cjs_first_project_uncached(entry: &Path) -> bool {
    if let Some(config) = selected_run_config_for(entry) {
        return config.jest && jest_cjs_first(&config.text);
    }
    let mut dir = entry.parent();
    while let Some(d) = dir {
        for v in VITEST_CONFIG_FILES {
            if d.join(v).is_file() {
                return false; // vitest project → ESM-first
            }
        }
        let jest_cfg = [
            "jest.config.js",
            "jest.config.cjs",
            "jest.config.mjs",
            "jest.config.ts",
            "jest.config.json",
        ]
        .iter()
        .map(|n| d.join(n))
        .find(|p| p.is_file());
        let pkg_jest = std::fs::read_to_string(d.join("package.json"))
            .ok()
            .and_then(|s| package_json_jest_block(&s));
        if let Some(text) = jest_cfg
            .and_then(|p| std::fs::read_to_string(p).ok())
            .or(pkg_jest)
        {
            // node test env (jest's default) unless it explicitly asks for a DOM env.
            return jest_cjs_first(&text);
        }
        dir = d.parent();
    }
    false
}

fn jest_cjs_first(text: &str) -> bool {
    !matches!(
        config_string_value(text, "testEnvironment").as_deref(),
        Some("jsdom") | Some("happy-dom") | Some("jest-environment-jsdom")
    )
}

/// Nearest package.json `"type"` for a file (Node's module-determination rule).
fn nearest_pkg_type(path: &Path) -> Option<&'static str> {
    // E12: memoize keyed by the start dir (path.parent()). The nearest package.json "type" is a
    // pure function of the ancestor chain — NOT the filename — so all files/modules in a directory
    // share one answer; called on every module load (detect_kind), re-reading package.json up-tree.
    if e12_enabled() {
        if let Some(dir) = path.parent() {
            thread_local! {
                static PKG_TYPE_MEMO: RefCell<HashMap<PathBuf, Option<&'static str>>> = RefCell::new(HashMap::new());
            }
            if let Some(v) = PKG_TYPE_MEMO.with(|m| m.borrow().get(dir).copied()) {
                return v;
            }
            let v = nearest_pkg_type_uncached(path);
            PKG_TYPE_MEMO.with(|m| m.borrow_mut().insert(dir.to_path_buf(), v));
            return v;
        }
    }
    nearest_pkg_type_uncached(path)
}

fn nearest_pkg_type_uncached(path: &Path) -> Option<&'static str> {
    let mut dir = path.parent();
    while let Some(d) = dir {
        let pj = d.join("package.json");
        if pj.is_file() {
            let s = std::fs::read_to_string(&pj).unwrap_or_default();
            if s.contains("\"type\": \"module\"") || s.contains("\"type\":\"module\"") {
                return Some("module");
            }
            if s.contains("\"type\": \"commonjs\"") || s.contains("\"type\":\"commonjs\"") {
                return Some("commonjs");
            }
            return None; // package.json present, no explicit type => CJS default by ext
        }
        dir = d.parent();
    }
    None
}

/// Kind for a resolved file. `.mjs`/`.ts`/`.tsx` are ESM, `.cjs` is CJS; ambiguous `.js`
/// follows the nearest package.json `"type"` (Node's rule), falling back to Node's syntax
/// detection: ES module syntax makes it ESM, anything else is CommonJS (turbo-test#79 item 5:
/// a comment mentioning "import " no longer makes tsc's CJS output an ES module).
fn detect_kind(path: &Path) -> Kind {
    match path.extension().and_then(|e| e.to_str()) {
        Some("cjs") => Kind::Cjs,
        Some("mjs" | "mts" | "ts" | "tsx" | "jsx") => Kind::Esm,
        _ => match nearest_pkg_type(path) {
            Some("module") => Kind::Esm,
            Some("commonjs") => Kind::Cjs,
            _ => {
                let src = std::fs::read_to_string(path).unwrap_or_default();
                if crate::transform::has_module_syntax(&src) {
                    Kind::Esm
                } else {
                    Kind::Cjs
                }
            }
        },
    }
}

pub fn resolve_spec(spec: &str, from_dir: &Path) -> Option<PathBuf> {
    resolve_spec_as(spec, from_dir, true)
}

/// Resolutions keyed by specifier, importer, module/condition mode, config and pnpm opt-in.
type ResolveKey = (String, PathBuf, bool, bool, u64, bool, bool);
type ResolveMemo = HashMap<ResolveKey, Option<PathBuf>>;

/// Project mappings must retain their original import/require conditions.
fn vue_runtime_resolution(spec: &str, from: &Path, esm: bool, resolved: PathBuf) -> PathBuf {
    if !crate::vue::runtime_esm(spec, from) || explicitly_mapped(spec) {
        return resolved;
    }
    let mut options = base_resolve_options(None, esm, false);
    options.alias.clear();
    let plain = oxc_resolver::Resolver::new(options)
        .resolve(from, spec)
        .ok()
        .and_then(|result| crate::canon::canonicalize(result.path()).ok());
    if plain.as_ref() != Some(&resolved) {
        return resolved;
    }
    crate::vue::runtime_path(spec, &resolved).unwrap_or(resolved)
}

fn explicitly_mapped(spec: &str) -> bool {
    config_alias_list().iter().any(|(name, _)| {
        let bare = name.trim_end_matches('$');
        spec == bare || (!name.ends_with('$') && spec.starts_with(&format!("{bare}/")))
    }) || apply_module_name_mapper(spec).is_some()
}

/// Resolve with the importer's module kind (`esm`) selecting ESM vs CJS export conditions.
pub fn resolve_spec_as(spec: &str, from_dir: &Path, esm: bool) -> Option<PathBuf> {
    let result = resolve_spec_recorded(spec, from_dir, esm);
    if let Some(path) = &result {
        crate::run_history::capture(path);
    } else if !spec.starts_with("node:") && !is_node_builtin(spec) && !is_test_api_module(spec) {
        crate::run_history::capture_unresolved(spec, from_dir);
    }
    result
}

fn resolve_spec_recorded(spec: &str, from_dir: &Path, esm: bool) -> Option<PathBuf> {
    // E12: memoize per (spec, from_dir, esm, cjs-first). native_require repeats the same
    // specifier from the same importer dir across every module/file that imports it; the oxc
    // resolve + canonicalize is deterministic for a run. cjs-first is in the key because it
    // flips the resolver conditions (mirrors resolver_for's own cache key). The pnpm flag
    // is also part of the key so toggling it cannot reuse an earlier miss or hit.
    if e12_enabled() {
        thread_local! {
            static RES_MEMO: RefCell<ResolveMemo> = RefCell::new(HashMap::new());
            static RES_INPUT_MEMO: RefCell<HashMap<ResolveKey, crate::run_history::Fingerprints>> = RefCell::new(HashMap::new());
        }
        let cjs = CJS_FIRST_RESOLUTION.with(|c| c.get());
        let cfg = RESOLVE_CONFIG_ID.with(|c| c.get());
        let key = (
            spec.to_string(),
            from_dir.to_path_buf(),
            esm,
            cjs,
            cfg,
            crate::pnpm_ancestor::enabled(),
            crate::vue::enabled(from_dir),
        );
        if let Some(v) = RES_MEMO.with(|m| m.borrow().get(&key).cloned()) {
            if !crate::run_history::enabled() {
                return v;
            }
            let replayed = RES_INPUT_MEMO.with(|memo| {
                let memo = memo.borrow();
                let Some(inputs) = memo.get(&key) else {
                    return false;
                };
                crate::run_history::replay_resolution_inputs(inputs);
                true
            });
            if replayed {
                return v;
            }
        }
        let (v, inputs) = crate::run_history::collect_resolution_inputs(|| {
            resolve_spec_as_uncached(spec, from_dir, esm)
        });
        if let Some(inputs) = inputs {
            RES_INPUT_MEMO.with(|m| m.borrow_mut().insert(key.clone(), inputs));
        }
        RES_MEMO.with(|m| m.borrow_mut().insert(key, v.clone()));
        return v;
    }
    resolve_spec_as_uncached(spec, from_dir, esm)
}

fn resolve_spec_as_uncached(spec: &str, from_dir: &Path, esm: bool) -> Option<PathBuf> {
    if let Some(qpos) = spec.find('?') {
        return resolve_queried_spec(spec, qpos, from_dir, esm);
    }
    if let Some(targets) = apply_module_name_mapper(spec) {
        return targets
            .iter()
            .find_map(|t| resolve_unmapped_spec(t, from_dir, esm));
    }
    resolve_unmapped_spec(spec, from_dir, esm)
}

/// `resolve_spec_as` after moduleNameMapper (jest does not map a mapped spec again).
fn resolve_unmapped_spec(spec: &str, from_dir: &Path, esm: bool) -> Option<PathBuf> {
    // A `node_modules/<pkg>/...` import (some tests `await import('node_modules/x/dist/y')`)
    // is really a bare specifier — strip the prefix so oxc resolves it from node_modules.
    let spec = spec.strip_prefix("node_modules/").unwrap_or(spec);
    if let Some(p) = resolve_via_oxc(spec, from_dir, esm) {
        return Some(vue_runtime_resolution(spec, from_dir, esm, p));
    }
    // fallback: manual probing for local files oxc may skip (incl. bare "." / ".." directory specs)
    if spec.starts_with('.') || spec.starts_with('/') {
        return probe_local_file(from_dir, spec);
    }
    crate::pnpm_ancestor::resolve(spec, from_dir, crate::pnpm_ancestor::enabled(), |lookup| {
        resolve_via_oxc_from(spec, from_dir, lookup, esm)
    })
    .or_else(|| crate::plugin_mocks::resolve(spec))
    .or_else(|| crate::plugin_deep_ws::resolve(spec, &cache_dir()))
    .or_else(|| crate::plugin_canvas_axe::resolve(spec, from_dir, &cache_dir()))
}

/// Vite/plugin query suffixes (`./icon.svg?react`, `./x.svg?url`, `./y?raw`). oxc can't resolve a
/// spec with a `?query`, so peel it off. `?react` (vite-plugin-svgr) is special: it yields a React
/// component — resolve to a shared render-safe SVGR stub. Every other query resolves the base file
/// (its content is served by the asset loader / text), so the import never hard-errors.
fn resolve_queried_spec(spec: &str, qpos: usize, from_dir: &Path, esm: bool) -> Option<PathBuf> {
    let (base, query) = (&spec[..qpos], &spec[qpos + 1..]);
    // svgr: the `react` query flag (`?react`, `?react&foo`) — a bare flag token split on `&`,
    // NOT a value like `?foo=react`. `.svg` extension required.
    if base.ends_with(".svg") && query.split('&').any(|t| t == "react") {
        if crate::svgr::enabled() {
            let path = resolve_spec_as_uncached(base, from_dir, esm)
                .unwrap_or_else(|| from_dir.join(base));
            let react = resolve_spec("react", from_dir);
            return crate::svgr::resolve(&path, &cache_dir(), react.as_deref());
        }
        return svgr_stub_path(from_dir);
    }
    resolve_spec_as_uncached(base, from_dir, esm)
}

/// Unified Node resolution (relative + bare) via oxc_resolver — handles package.json
/// main/exports/imports, conditions, index files, and extensions uniformly. This is
/// what makes deep node_modules graphs (@mui internal "./styles" etc.) resolve.
/// A require() of a package with no `require` / `default` build: as an import (an ES-only
/// package, which Node's require(esm) loads).
fn resolve_via_oxc(spec: &str, from_dir: &Path, esm: bool) -> Option<PathBuf> {
    resolve_via_oxc_from(spec, from_dir, from_dir, esm)
}

fn resolve_via_oxc_from(
    spec: &str,
    config_dir: &Path,
    lookup_dir: &Path,
    esm: bool,
) -> Option<PathBuf> {
    let resolved = resolve_with_recorded_inputs(&resolver_for(config_dir, esm), lookup_dir, spec)
        .or_else(|e| {
            if esm {
                resolve_with_recorded_inputs(
                    &resolver_with(config_dir, true, true),
                    lookup_dir,
                    spec,
                )
                .map_err(|_| e)
            } else {
                resolve_with_recorded_inputs(&resolver_for(config_dir, true), lookup_dir, spec)
            }
        });
    let res = resolved.ok()?;
    let c = crate::canon::canonicalize(res.path()).ok()?;
    // Directories are handled by the manual index probing below.
    c.is_file().then_some(c)
}

fn resolve_with_recorded_inputs(
    resolver: &ProjectResolver,
    directory: &Path,
    spec: &str,
) -> Result<oxc_resolver::Resolution, oxc_resolver::ResolveError> {
    if !crate::run_history::enabled() {
        return resolver.resolve(directory, spec);
    }
    let mut inputs = oxc_resolver::ResolveContext::default();
    let resolved = resolver.resolve_with_context(directory, spec, None, &mut inputs);
    for path in inputs.file_dependencies {
        crate::run_history::capture_resolution_input(&path);
    }
    for path in inputs.missing_dependencies {
        crate::run_history::capture_resolution_candidate(&path);
    }
    if let Some(package) = resolved
        .as_ref()
        .ok()
        .and_then(|value| value.package_json())
    {
        crate::run_history::capture_resolution_input(package.path());
    }
    resolved
}

/// Try each extension / index.* form that a Node-style local import may actually mean, returning
/// the first file that exists (canonicalized). Only used for `./` / `/` specs.
fn probe_local_file(from_dir: &Path, spec: &str) -> Option<PathBuf> {
    let base = from_dir.join(spec);
    for c in [
        base.clone(),
        base.with_extension("mjs"),
        base.with_extension("js"),
        base.with_extension("mts"),
        base.with_extension("ts"),
        base.with_extension("tsx"),
        base.with_extension("cjs"),
        base.join("index.mjs"),
        base.join("index.js"),
        base.join("index.ts"),
        base.join("index.tsx"),
        base.join("index.jsx"),
        base.join("index.cjs"),
    ] {
        if c.is_file() {
            crate::run_history::capture_resolution_input(&c);
            return crate::canon::canonicalize(c).ok();
        }
    }
    None
}

/// A vite-plugin-svgr stub: a `./x.svg?react` import resolves here. A `forwardRef` React component
/// that renders a real `<svg>` with the caller's props AND ref forwarded — enough for the
/// near-universal test patterns (render it, query by role/testid, assert a forwarded ref) without
/// svgr's real SVG→JSX transform. It builds the element with React's OWN `createElement`, so the
/// element carries the version-correct `$$typeof` (React 18 vs 19 differ) and refs work — a
/// hand-built element would hard-code one React era's symbol and silently drop refs.
///
/// `react` is imported by the CONCRETE PATH resolved from the importer (`from_dir`), not bare — the
/// stub lives in the cache dir (no `node_modules`), and resolving react per-importer + keying the
/// stub file by that path means every importer binds to exactly the react instance it would itself
/// resolve (monorepo-safe: two packages with different react copies get two stub files, each bound
/// correctly — no shared last-writer-wins state). Falls back to a bare `react` import when react
/// can't be resolved. The filename also hashes the stub body, so an upgraded turbo-test never reuses
/// a stale stub from the shared temp cache. `default` and legacy `ReactComponent` are the same
/// component (svgr exports both).
fn svgr_stub_path(from_dir: &Path) -> Option<PathBuf> {
    // Import react by the exact path this importer resolves (so the stub shares the one instance);
    // fall back to bare `react`. Single-quote + escape for embedding in the generated JS.
    let react_spec = resolve_spec("react", from_dir)
        .map(|p| {
            let esc = p
                .to_string_lossy()
                .replace('\\', "\\\\")
                .replace('\'', "\\'")
                .replace('\n', "\\n")
                .replace('\r', "\\r")
                .replace('\u{2028}', "\\u2028")
                .replace('\u{2029}', "\\u2029");
            format!("'{esc}'")
        })
        .unwrap_or_else(|| "'react'".to_string());
    let src = SVGR_STUB_TEMPLATE.replace("__REACT_SPEC__", &react_spec);
    // Name the file by a hash of its CONTENT (which includes the resolved react path) so distinct
    // react instances get distinct stubs and a changed stub never collides with a stale one.
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    src.hash(&mut h);
    let path = cache_dir().join(format!("__turbo_svgr_stub_{:016x}.mjs", h.finish()));
    if !path.exists() {
        write_atomic(&path, &src);
    }
    crate::canon::canonicalize(&path).ok()
}

/// Body of the svgr `?react` stub; `__REACT_SPEC__` is replaced with the quoted react import spec.
const SVGR_STUB_TEMPLATE: &str = r#"// turbo-test: vite-plugin-svgr `?react` mock — a render-safe <svg> component.
import { createElement, forwardRef } from __REACT_SPEC__;
const SvgrMock = forwardRef(function SvgrMock(props, ref) {
  var p = {};
  if (props) { for (var k in props) { if (k !== 'ref' && k !== 'key') p[k] = props[k]; } }
  if (p['aria-hidden'] === undefined && p['aria-label'] === undefined && p.title === undefined && p.role === undefined) {
    p['aria-hidden'] = true;
  }
  if (ref !== undefined && ref !== null) p.ref = ref;
  return createElement('svg', p);
});
export default SvgrMock;
export { SvgrMock as ReactComponent };
"#;

/// Non-JS assets that Vite/Vitest stub: importing them must not crash the graph.
fn is_asset(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()),
        Some(
            "css"
                | "scss"
                | "sass"
                | "less"
                | "styl"
                | "svg"
                | "png"
                | "jpg"
                | "jpeg"
                | "gif"
                | "webp"
                | "avif"
                | "ico"
                | "woff"
                | "woff2"
                | "ttf"
                | "eot"
                | "otf"
                | "mp4"
                | "webm"
                | "wav"
                | "mp3"
                | "txt"
        )
    )
}

/// The origin of a CommonJS module wrapper (a classic script) named `name`: as
/// [`module_origin`]'s, not a module.
fn script_origin<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    name: v8::Local<'s, v8::String>,
) -> v8::ScriptOrigin<'s> {
    v8::ScriptOrigin::new(
        scope,
        name.into(),
        0,
        0,
        false,
        coverage_origin_id(),
        None,
        false,
        false,
        false,
        None,
    )
}

fn coverage_origin_id() -> i32 {
    if crate::coverage::enabled() {
        -1
    } else {
        123
    }
}

fn module_origin<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    name: v8::Local<'s, v8::String>,
) -> v8::ScriptOrigin<'s> {
    v8::ScriptOrigin::new(
        scope,
        name.into(),
        0,
        0,
        false,
        coverage_origin_id(),
        None,
        false,
        false,
        true,
        None,
    )
}

/// CJS modules get `__dirname`/`__filename` as wrapper-function params (see `load_cjs_inner`); a
/// real ES module (the `load_graph` path) has neither in scope, so an app `.ts` file that reads
/// `const COUNTRIES_DIR = __dirname` at top level throws `ReferenceError: __dirname is not defined`.
/// Node's ESM doesn't expose these, but our graph path loads app code authored for the CJS world —
/// so we inject module-local `const` bindings matching Node's CJS semantics (`__filename` = the
/// file, `__dirname` = its directory).
///
/// Injected only when the (already-transformed) body actually references the identifier and does
/// not declare it itself — so esbuild bundles that already shim `__dirname`, or files that bind it
/// locally, are left untouched (avoids a redeclaration `SyntaxError`). The prelude carries no
/// newline, so existing line numbers (stack traces / source maps) are preserved.
fn inject_dirname_esm(abs: &Path, body: &str) -> Option<String> {
    let needs_dir = references_ident(body, "__dirname") && !declares_ident(body, "__dirname");
    let needs_file = references_ident(body, "__filename") && !declares_ident(body, "__filename");
    if !needs_dir && !needs_file {
        return None;
    }
    let mut prelude = String::new();
    if needs_file {
        let file = js_string_literal(&abs.to_string_lossy());
        prelude.push_str(&format!("const __filename={file};"));
    }
    if needs_dir {
        let dir = abs.parent().unwrap_or_else(|| Path::new("/"));
        let dir = js_string_literal(&dir.to_string_lossy());
        prelude.push_str(&format!("const __dirname={dir};"));
    }
    crate::coverage::source::inserted(body, 0, &prelude);
    Some(format!("{prelude}{body}"))
}

/// `ident` appears as a whole-word token (not as a substring of a longer identifier and not in the
/// `foo.__dirname` member-access position). Cheap heuristic — good enough to gate the injection.
fn references_ident(src: &str, ident: &str) -> bool {
    let bytes = src.as_bytes();
    let id_len = ident.len();
    let mut i = 0;
    while let Some(rel) = src.get(i..).and_then(|s| s.find(ident)) {
        let at = i + rel;
        if is_standalone_identifier(bytes, at, id_len) {
            return true;
        }
        i = at + id_len;
    }
    false
}

/// The match at byte `at` of length `id_len` is a standalone identifier reference
/// (word-bounded on both sides and not a `.`-prefixed property access).
fn is_standalone_identifier(bytes: &[u8], at: usize, id_len: usize) -> bool {
    let before_ok = at == 0 || !is_ident_byte(bytes[at - 1]);
    let after = at + id_len;
    let after_ok = after >= bytes.len() || !is_ident_byte(bytes[after]);
    // skip `.`-prefixed member access (`x.__dirname`) — that's a property, not the global.
    let not_member = at == 0 || bytes[at - 1] != b'.';
    before_ok && after_ok && not_member
}

/// The body declares `ident` via `const`/`let`/`var` at any position (so we must not re-inject).
fn declares_ident(src: &str, ident: &str) -> bool {
    for kw in ["const ", "let ", "var "] {
        let needle = format!("{kw}{ident}");
        let mut i = 0;
        while let Some(rel) = src.get(i..).and_then(|s| s.find(&needle)) {
            let at = i + rel + needle.len();
            // next char must end the identifier (`=`, space, `,`, `;`, etc.) — not extend it.
            if at >= src.len() || !is_ident_byte(src.as_bytes()[at]) {
                return true;
            }
            i = at;
        }
    }
    false
}

fn is_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'$'
}

/// Build a double-quoted JS string literal for `s` (escapes the metacharacters that appear in
/// filesystem paths). Used to embed `__dirname`/`__filename` path constants in injected source.
pub(crate) fn js_string_literal(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

use std::sync::atomic::{AtomicU64, Ordering};
static CACHE_HITS: AtomicU64 = AtomicU64::new(0);
static CACHE_MISSES: AtomicU64 = AtomicU64::new(0);
static ATOMIC_SEQ: AtomicU64 = AtomicU64::new(0);

/// Write a cache file atomically (temp + rename) so parallel workers never read a half-written
/// transform — a same-content content-addressed write racing across jobs otherwise corrupts it.
pub(crate) fn write_atomic(path: &Path, content: &str) {
    let seq = ATOMIC_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = path.with_extension(format!("tmp{}-{}", std::process::id(), seq));
    if std::fs::write(&tmp, content).is_ok() {
        let _ = std::fs::rename(&tmp, path);
    }
}

/// Cache hit-rate over this process (warm-run KPI, spec §8 >90%).
pub fn transform_cache_stats() -> (u64, u64) {
    (
        CACHE_HITS.load(Ordering::Relaxed),
        CACHE_MISSES.load(Ordering::Relaxed),
    )
}

const TRANSFORM_VERSION: &str = "oxc-0.134-v1";

/// The default transform cache under `tmp`: one directory per turbo-test build
/// (`turbo-test-cache/<version>-<build id>`, build.rs), so an entry another build wrote (an older
/// release, a pre-release, another worktree) is never served as a hit (turbo-test#207).
/// This build's name: `<version>-<build id>`, the build id hashing every source the binary embeds
/// (the runtime included) and Cargo.lock (build.rs).
const BUILD_TAG: &str = concat!(env!("CARGO_PKG_VERSION"), "-", env!("TT_BUILD_ID"));

fn default_cache_dir(tmp: &Path) -> PathBuf {
    build_cache_dir(&tmp.join("turbo-test-cache"))
}

/// The folder under a cache root (the shared temp one, or the user's TURBO_CACHE_DIR) that holds
/// this build's artifacts: every cached transform, bundle, bytecode cache and startup snapshot is
/// keyed by its own inputs, not by the build, so a root shared across builds (a persisted CI
/// cache, an upgrade) must never let one build read another's (turbo-test#207).
fn build_cache_dir(root: &Path) -> PathBuf {
    root.join(BUILD_TAG)
}

fn cache_dir() -> PathBuf {
    // TURBO_CACHE_DIR overrides the shared temp cache root — lets a test run against an isolated,
    // freshly-cleared cache without disturbing other concurrent turbo-test processes that share
    // the default location.
    let d = std::env::var_os("TURBO_CACHE_DIR")
        .map(|root| build_cache_dir(Path::new(&root)))
        .unwrap_or_else(|| default_cache_dir(&std::env::temp_dir()));
    let d = crate::plugin_transforms::cache_scope(d);
    // create_dir_all runs on every call (9 call sites per module load) though the dir only needs
    // creating once. Memoize the (dir -> created) fact in a OnceLock keyed by the resolved path so
    // the syscall fires exactly once per distinct cache dir for the life of the process.
    static ENSURED: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<PathBuf>>> =
        std::sync::OnceLock::new();
    let ensured = ENSURED.get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()));
    let mut set = ensured.lock().unwrap();
    if set.insert(d.clone()) {
        let _ = std::fs::create_dir_all(&d);
    }
    d
}

/// Content-addressed key: hash(source + extension + transform-tool version).
/// A change in any input misses the cache; identical inputs hit across runs/workers.
fn cache_key(abs: &Path, src: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    src.hash(&mut h);
    abs.extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .hash(&mut h);
    TRANSFORM_VERSION.hash(&mut h);
    h.finish()
}

/// Nearest project root containing esbuild (for dep bundling).
fn project_root(file: &Path) -> Option<PathBuf> {
    // E12: memoize keyed by the start dir (file.parent()). The esbuild project root is a pure
    // function of the ancestor chain — NOT the filename — so all files/modules in a directory share
    // one answer; called from many load paths, each re-walking with an exists() syscall per dir.
    if e12_enabled() {
        if let Some(dir) = file.parent() {
            thread_local! {
                static ROOT_MEMO: RefCell<HashMap<PathBuf, Option<PathBuf>>> = RefCell::new(HashMap::new());
            }
            if let Some(v) = ROOT_MEMO.with(|m| m.borrow().get(dir).cloned()) {
                return v;
            }
            let v = project_root_uncached(file);
            ROOT_MEMO.with(|m| m.borrow_mut().insert(dir.to_path_buf(), v.clone()));
            return v;
        }
    }
    project_root_uncached(file)
}

fn project_root_uncached(file: &Path) -> Option<PathBuf> {
    let mut d = file.parent();
    while let Some(dir) = d {
        if crate::esbuild_path::local(dir).is_some() {
            return Some(dir.to_path_buf());
        }
        d = dir.parent();
    }
    // No project-local esbuild: pnpm keeps a transitive esbuild under node_modules/.pnpm and links
    // no node_modules/.bin/esbuild, so every vi.mock factory used to fall back to raw (untransformed)
    // evaluation. With turbo-test's own esbuild available (TURBO_ESBUILD, set by cli.js), the nearest
    // ancestor that has node_modules is the root: bare imports resolve from there and the prepass
    // writes into its node_modules.
    if std::env::var_os("TURBO_ESBUILD").is_some() {
        let mut d = file.parent();
        while let Some(dir) = d {
            if dir.join("node_modules").is_dir() {
                return Some(dir.to_path_buf());
            }
            d = dir.parent();
        }
    }
    None
}

/// The esbuild binary for `root`: the project's platform-specific npm entry point when present,
/// otherwise turbo-test's bundled esbuild (`TURBO_ESBUILD`, resolved by cli.js).
fn esbuild_bin(root: &Path) -> PathBuf {
    if let Some(local) = crate::esbuild_path::local(root) {
        return local;
    }
    match std::env::var_os("TURBO_ESBUILD") {
        Some(p) => PathBuf::from(p),
        None => root.join("node_modules/.bin/esbuild"),
    }
}

/// Nearest ancestor with `node_modules/typescript` — the root `tsc_transform_esm` needs. Unlike
/// `project_root` this does NOT require esbuild (ts-jest backends often ship typescript but not
/// esbuild), so the emitDecoratorMetadata→tsc routing fires for them.
fn tsc_root(file: &Path) -> Option<PathBuf> {
    let mut d = file.parent();
    while let Some(dir) = d {
        if dir.join("node_modules/typescript/package.json").exists() {
            return Some(dir.to_path_buf());
        }
        d = dir.parent();
    }
    None
}

/// Bundle a test file (and ALL its node_modules deps) into one clean ESM file via esbuild
/// — the Vite approach. This is what makes @mui / @testing-library / react-dom / emotion etc.
/// load reliably instead of hand-rolling CJS/ESM interop across the whole dep tree. `vitest`
/// is externalized (we provide it); CSS/assets get stub loaders. Returns the bundled path,
/// or None to fall back to the native per-module loader. Cached by source path + mtime.
///
/// Bundle a test/setup file. `externals` are vi.mock specifiers kept OUT of the bundle so the
/// native loader (+ mock registry) intercepts them; after bundling they are rewritten from
/// their (file-relative) form to the resolved ABSOLUTE path so they resolve correctly from
/// the bundle's cache location and match the mock registered under the same absolute path.
fn esbuild_bundle(file: &Path, externals: &[String]) -> Option<PathBuf> {
    esbuild_bundle_full(file, externals, &std::collections::HashMap::new(), None)
}

/// last path segment of a specifier (the module "basename"), e.g. "../../x/analytics" -> "analytics".
fn spec_basename(spec: &str) -> String {
    spec.trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or(spec)
        .to_string()
}

/// Bundle with externalized mock specifiers, rewriting each externalized import to the single
/// absolute mock target for its basename (all depth-variants of a relative mock specifier
/// point at the same module). `root_override` forces the node_modules base for generated files.
fn esbuild_bundle_full(
    file: &Path,
    externals: &[String],
    rewrite_map: &std::collections::HashMap<String, PathBuf>,
    root_override: Option<&Path>,
) -> Option<PathBuf> {
    if std::env::var("TURBO_NO_BUNDLE").is_ok() {
        return None;
    }
    let root = match root_override {
        Some(r) => r.to_path_buf(),
        None => project_root(file)?,
    };
    let esbuild = esbuild_bin(&root);
    let out = bundle_full_cache_path(file, externals, rewrite_map);
    // Record the source dir so resolve_callback can resolve this bundle's externalized bare
    // imports (the cache file has no node_modules of its own).
    if let Some(src_dir) = file.parent() {
        REGISTRY.with(|r| {
            r.borrow_mut()
                .bundle_src_dir
                .insert(out.clone(), src_dir.to_path_buf())
        });
    }
    if out.exists() {
        CACHE_HITS.fetch_add(1, Ordering::Relaxed);
        return Some(out);
    }
    CACHE_MISSES.fetch_add(1, Ordering::Relaxed);
    // tsconfig (for path aliases like "@/*") — esbuild resolves them when pointed at it.
    let tsconfig = find_tsconfig_up_to(file, &root);
    esbuild_bundle_full_build(
        file,
        externals,
        rewrite_map,
        &root,
        &esbuild,
        &out,
        tsconfig,
    )
}

/// Content-addressed cache path for `esbuild_bundle_full` (file, mtime, externals, rewrites).
fn bundle_full_cache_path(
    file: &Path,
    externals: &[String],
    rewrite_map: &std::collections::HashMap<String, PathBuf>,
) -> PathBuf {
    use std::hash::{Hash, Hasher};
    let mtime = std::fs::metadata(file)
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let mut h = std::collections::hash_map::DefaultHasher::new();
    file.hash(&mut h);
    mtime.hash(&mut h);
    for e in externals {
        e.hash(&mut h);
    }
    let mut rw: Vec<_> = rewrite_map.iter().collect();
    rw.sort();
    for (k, v) in rw {
        k.hash(&mut h);
        v.hash(&mut h);
    }
    "esb-v7-hoisted-setup-import-origin".hash(&mut h);
    mr_enabled().hash(&mut h);
    cache_dir().join(format!("esb-{:016x}.mjs", h.finish()))
}

/// Nearest `tsconfig.json` from `file`'s dir up to (and including) `root`.
fn find_tsconfig_up_to(file: &Path, root: &Path) -> Option<PathBuf> {
    if let Some(project) = crate::plugin_transforms::selected_tsconfig() {
        return Some(project);
    }
    let mut d = file.parent();
    while let Some(dir) = d {
        let tc = dir.join("tsconfig.json");
        if tc.is_file() {
            return Some(tc);
        }
        if dir == root {
            break;
        }
        d = dir.parent();
    }
    None
}

/// Run esbuild for `esbuild_bundle_full` into a temp file, rewrite mock imports, publish to `out`.
fn esbuild_bundle_full_build(
    file: &Path,
    externals: &[String],
    rewrite_map: &std::collections::HashMap<String, PathBuf>,
    root: &Path,
    esbuild: &Path,
    out: &Path,
    tsconfig: Option<PathBuf>,
) -> Option<PathBuf> {
    let mut cmd = build_full_bundle_cmd(file, externals, root, esbuild, tsconfig);
    // Write to a UNIQUE temp outfile, then atomically rename into the content-addressed cache
    // path. esbuild's --outfile writes NON-atomically (it truncates+streams to the target), so
    // pointing it straight at `out` lets a concurrent worker — which only checks `out.exists()`
    // (above) — read a half-written / empty bundle. An empty setup bundle silently imports
    // nothing, so `setupFiles`' `expect.extend` never runs and that whole worker loses its custom
    // matchers for every file (the jest-dom "toBeInTheDocument is not a function" cascade). Every
    // OTHER esbuild cache path already goes through write_atomic for this exact reason; this one
    // used --outfile directly. Mirror the temp+rename here.
    let seq = ATOMIC_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = out.with_extension(format!("tmp{}-{}.mjs", std::process::id(), seq));
    cmd.arg(format!("--outfile={}", tmp.display()))
        .stdout(std::process::Stdio::null());
    if std::env::var("TURBO_ESBUILD_DEBUG").is_err() {
        cmd.stderr(std::process::Stdio::null());
    }
    let status = cmd.status().ok();
    if !status.map(|s| s.success()).unwrap_or(false) || !tmp.exists() {
        let _ = std::fs::remove_file(&tmp);
        return None;
    }
    // Rewrite every externalized mock import to the single absolute mock target for its
    // basename. All depth-variants of a relative mock specifier ("../analytics",
    // "../../../analytics", ...) point at the same module, so they map to one abs path that
    // matches the mock registered under that path — regardless of which nested module wrote
    // the import (whose depth differs from the entry's). Done on the temp file, before publish.
    if !externals.is_empty() && !rewrite_map.is_empty() {
        rewrite_mock_imports_in(&tmp, externals, rewrite_map);
    }
    // Publish atomically: `out` only ever becomes visible fully-written. A racing worker either
    // sees no `out` (and builds its own temp) or the complete file — never a partial one.
    publish_bundle(&tmp, out).then(|| out.to_path_buf())
}

/// Build the esbuild command-line for `esbuild_bundle_full_build`, up to (but not including) the
/// output-file argument.
fn build_full_bundle_cmd(
    file: &Path,
    externals: &[String],
    root: &Path,
    esbuild: &Path,
    tsconfig: Option<PathBuf>,
) -> std::process::Command {
    let mut cmd = std::process::Command::new(esbuild);
    cmd.current_dir(root).arg(file).args([
        "--bundle",
        "--format=esm",
        "--platform=browser",
        "--jsx=automatic",
        "--external:vitest",
        "--loader:.css=empty",
        "--loader:.scss=empty",
        "--loader:.sass=empty",
        "--loader:.less=empty",
        "--loader:.svg=text",
        "--loader:.png=dataurl",
        "--loader:.jpg=dataurl",
        "--loader:.jpeg=dataurl",
        "--loader:.gif=dataurl",
        "--loader:.webp=dataurl",
        "--log-level=silent",
        "--define:process.env.NODE_ENV=globalThis.process.env.NODE_ENV",
    ]);
    crate::plugin_transforms::apply_react(&mut cmd);
    for e in externals {
        cmd.arg(format!("--external:{e}"));
    }
    // Under the module-runner, this ESM bundle (setup-file fallback) must NOT inline node_modules
    // packages: the entry + its require-graph load every package via the shared CJS dep cache
    // (esbuild_bundle_dep_cjs uses --packages=external), so any package this bundle inlines
    // becomes a SECOND, separate instance. For a module-level singleton (react's dispatcher,
    // an emotion cache, a MUI theme context, a react-query client) that split silently breaks
    // things — the classic symptom is a setup-bundled component rendering against a second react
    // ("Invalid hook call / Cannot read properties of null (reading 'useRef')"). Externalize ALL
    // packages (generic — no library names) so each bare import resolves via resolve_callback ->
    // native_require to the ONE shared instance, exactly like the CJS dep-bundle path. The bundle
    // then carries only this file's own (relative) code; resolve_callback resolves the externals
    // from the bundle's recorded source dir (registered below) and lazy-loads them on demand.
    if mr_enabled() {
        cmd.arg("--packages=external");
        // --packages=external does not cover absolute package entry paths. Setup files
        // importing those must still share the runtime's vitest and dependency instances.
        for base in root.ancestors() {
            let packages = base
                .join("node_modules")
                .to_string_lossy()
                .replace('\\', "/");
            cmd.arg(format!("--external:{packages}/*"));
        }
    }
    if let Some(tc) = &tsconfig {
        cmd.arg(format!("--tsconfig={}", tc.display()));
    }
    cmd
}

/// Rewrite the externalized mock import specifiers in the bundle at `tmp` to their abs targets.
fn rewrite_mock_imports_in(
    tmp: &Path,
    externals: &[String],
    rewrite_map: &std::collections::HashMap<String, PathBuf>,
) {
    if let Ok(mut text) = std::fs::read_to_string(tmp) {
        let mut changed = false;
        for spec in externals {
            if let Some(abs) = rewrite_map.get(&spec_basename(spec)) {
                let abs_s = abs.to_string_lossy();
                // only the import specifiers esbuild writes (`from "x"`, `import "x"`,
                // `import("x")`): a string literal quoting the specifier (a `vi.mock` call's
                // argument, a message) keeps it (turbo-test#196)
                for (q, lead) in [('"', "from "), ('"', "import "), ('"', "import(")]
                    .into_iter()
                    .chain([('\'', "from "), ('\'', "import "), ('\'', "import(")])
                {
                    let from = format!("{lead}{q}{spec}{q}");
                    let to = format!("{lead}{q}{abs_s}{q}");
                    if text.contains(&from) {
                        text = text.replace(&from, &to);
                        changed = true;
                    }
                }
            }
        }
        if changed {
            let _ = std::fs::write(tmp, &text);
        }
    }
}

/// Rename the finished temp bundle onto its cache path. Rename can fail if another worker already
/// published an identical `out`; fall back to it when present, else give up (and clean the temp).
/// Returns whether `out` is usable.
fn publish_bundle(tmp: &Path, out: &Path) -> bool {
    if std::fs::rename(tmp, out).is_err() {
        let _ = std::fs::remove_file(tmp);
        if !out.exists() {
            return false;
        }
    }
    true
}

/// Parse a per-file `// @vitest-environment <env>` pragma (vitest honors a docblock comment at
/// the top of a test file). Returns the lowercased environment name if present. We scan the
/// whole file (cheap) rather than only the leading docblock — a stray mention is unlikely and
/// matching vitest's exact docblock placement isn't worth the parse.
fn file_env_pragma(s: &str) -> Option<String> {
    let i = s.find("@vitest-environment")?;
    let rest = &s[i + "@vitest-environment".len()..];
    let name: String = rest
        .trim_start_matches([' ', ':', '\t'])
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect();
    if name.is_empty() {
        None
    } else {
        Some(name.to_ascii_lowercase())
    }
}

/// Resolve the effective environment for a file: a per-file `@vitest-environment` pragma wins,
/// then the run-level `TURBO_ENV` (set by cli.js from `--environment` / config `test.environment`),
/// else `None` (auto — fall back to the content heuristic). Recognized: node | jsdom | happy-dom.
fn forced_env(s: &str) -> Option<String> {
    file_env_pragma(s).or_else(|| {
        if std::env::var("TURBO_ENV_FROM_CONFIG").as_deref() == Ok("1") {
            return None;
        }
        std::env::var("TURBO_ENV")
            .ok()
            .map(|v| v.to_ascii_lowercase())
    })
}

fn configured_environment(entry: &Path) -> Option<String> {
    if let Some(config) = selected_run_config_for(entry) {
        return if config.jest {
            Some(
                crate::launcher::jest_environment_value(&config.text)
                    .unwrap_or_else(|| "node".into()),
            )
        } else {
            config_string_value(&config.text, "environment")
        };
    }
    for directory in entry.ancestors().skip(1) {
        for filename in VITEST_CONFIG_FILES {
            if let Ok(text) = std::fs::read_to_string(directory.join(filename)) {
                return config_string_value(&text, "environment");
            }
        }
        // The nearest framework config owns the file even when it omits an environment.
        if let Some(text) = jest_config_text(directory) {
            return Some(
                crate::launcher::jest_environment_value(&text).unwrap_or_else(|| "node".into()),
            );
        }
    }
    None
}
fn effective_file_environment(entry: &Path, source: &str) -> Option<String> {
    forced_env(source)
        .or_else(|| configured_environment(entry))
        .map(|env| env.to_ascii_lowercase())
}
fn runtime_profile(entry: &Path) -> crate::runtime_profile::RuntimeProfile {
    crate::runtime_profile::RuntimeProfile::from_dom(needs_dom(entry))
}

thread_local! {
    /// This worker thread's pool slot (0-based) and the run-wide sequence number of the file it
    /// is running ([`set_worker_slot`]).
    static WORKER_SLOT: std::cell::Cell<(usize, usize)> = const { std::cell::Cell::new((0, 0)) };
}

/// Called by the worker pool before each file: `pool` is the worker's 0-based slot, `seq` the
/// file's position in the run (vitest's VITEST_POOL_ID / VITEST_WORKER_ID, [`set_file_env`]).
pub fn set_worker_slot(pool: usize, seq: usize) {
    WORKER_SLOT.with(|w| w.set((pool, seq)));
}

thread_local! { static NODE_HTTPS_ALLOWED: std::cell::Cell<bool> = const { std::cell::Cell::new(true) }; }
pub(crate) fn node_https_allowed() -> bool {
    NODE_HTTPS_ALLOWED.with(std::cell::Cell::get)
}

/// The per-file part of vitest's process.env (turbo-test#123, #156): vite's `SSR` (`''` under a
/// DOM environment — `jsdom` / `happy-dom`, configured or by pragma, vitest's web transform mode
/// — else `'1'`), `VITEST_POOL_ID` (the worker, from 1) and `VITEST_WORKER_ID` (vitest numbers a
/// fresh worker per file from 0; a reused isolate keeps its worker's). Also `expect.getState()`'s
/// `environment`.
fn set_file_env(scope: &mut v8::PinScope, file: &Path) {
    let s = std::fs::read_to_string(file).unwrap_or_default();
    let env = effective_file_environment(file, &s);
    let web = needs_dom(file);
    NODE_HTTPS_ALLOWED
        .with(|allowed| allowed.set(env.as_deref().map_or(!web, |name| name == "node")));
    let (pool, seq) = WORKER_SLOT.with(|w| w.get());
    let worker = if on_reuse_path() { pool } else { seq };
    let jest = JEST_PROJECT.with(|c| c.get());
    let jest_worker = if jest {
        format!(" globalThis.process.env.JEST_WORKER_ID = '{}';", pool + 1)
    } else {
        String::new()
    };
    run_js(scope, &format!("globalThis.__ttJestProject = {jest};"));
    run_js(
        scope,
        &format!(
            "globalThis.process.env.SSR = '{}'; globalThis.process.env.VITEST_POOL_ID = '{}'; \
             globalThis.process.env.VITEST_WORKER_ID = '{}';{jest_worker} globalThis.__ttEnvName = {};",
            if web { "" } else { "1" },
            pool + 1,
            worker,
            json_string(match env.as_deref() {
                Some("happydom") => "happy-dom",
                Some(e) => e,
                None => if web { "jsdom" } else { "node" },
            }),
        ),
    );
}

/// Whether an environment name is a DOM one: vitest's `jsdom` / `happy-dom`, or `turbo-dom`, the
/// name of the built-in DOM itself (turbo-test#217) — each installs the DOM for every file.
fn is_dom_env(env: &str) -> bool {
    matches!(
        env,
        "jsdom"
            | "happy-dom"
            | "happydom"
            | "turbo-dom"
            | "jest-environment-jsdom"
            | "jest-environment-happy-dom"
    )
}

/// Whether a file needs a DOM environment (so we don't impose one on pure-logic tests,
/// which keeps their clean globals — mirrors vitest's per-file environment).
///
/// An explicit environment (per-file pragma or `TURBO_ENV`) is authoritative: `node` SKIPS the
/// DOM install even for a `.tsx` file; `jsdom`/`happy-dom` FORCE it on. With no explicit env we
/// fall back to the content heuristic (extension + DOM-API mentions).
fn needs_dom(file: &Path) -> bool {
    let s = std::fs::read_to_string(file).unwrap_or_default();
    match effective_file_environment(file, &s).as_deref() {
        Some("node") => return false,
        // turbo-dom is our single DOM impl; jsdom/happy-dom both map onto it.
        Some(e) if is_dom_env(e) => return true,
        _ => {}
    }
    if matches!(
        file.extension().and_then(|e| e.to_str()),
        Some("tsx" | "jsx")
    ) {
        return true;
    }
    source_mentions_dom(&s)
}

/// Whether `s` mentions any of the DOM-API fingerprints that make the content heuristic flip on.
fn source_mentions_dom(s: &str) -> bool {
    const NEEDLES: &[&str] = &[
        "@testing-library",
        "react-dom",
        "ReactDOM",
        "document",
        "window.",
        "getComputedStyle",
        "happy-dom",
        "jsdom",
        "@vitest-environment",
    ];
    NEEDLES.iter().any(|n| s.contains(n))
}

/// Whether the project asks for non-isolated runs (`isolate: false`) in any of its vitest
/// configs near `entry`. turbo-test then reuses one isolate per worker (vitest isolate:false
/// semantics) — node_modules barrels evaluate once, not per file. The env var TURBO_REUSE_ISOLATE
/// forces it on regardless; TURBO_NO_REUSE forces it off.
fn vitest_isolate_false(entry: &Path) -> bool {
    if let Some(config) = selected_run_config_for(entry) {
        return *config
            .reuse
            .get_or_init(|| !config.jest && isolate_false_config(&config.text));
    }
    discovered_isolate_false(entry)
}
fn discovered_isolate_false(entry: &Path) -> bool {
    let mut dir = entry.parent();
    while let Some(d) = dir {
        // any vitest config variant the project uses (dev/ci/coverage/shard commonly set isolate)
        let variants = ["vitest.config.dev.ts", "vitest.config.ci.ts"];
        for cfg in VITEST_CONFIG_FILES.iter().chain(&variants) {
            if let Ok(s) = std::fs::read_to_string(d.join(cfg)) {
                if isolate_false_config(&s) {
                    return true;
                }
            }
        }
        // stop at the project root (nearest package.json outside node_modules)
        if d.join("package.json").is_file() && !d.to_string_lossy().contains("node_modules") {
            break;
        }
        dir = d.parent();
    }
    false
}

fn isolate_false_config(source: &str) -> bool {
    let Some(test) = config_object_literal(source, "test") else {
        return false;
    };
    let source = format!("({test})");
    let allocator = oxc_allocator::Allocator::default();
    let Ok(expression) =
        oxc_parser::Parser::new(&allocator, &source, oxc_span::SourceType::ts()).parse_expression()
    else {
        return false;
    };
    let object = project_test_object(&expression).expect("parsed object literal retains its kind");
    object.properties.iter().filter_map(|property|property.as_property()).any(|property| {
        property.key.static_name().as_deref()==Some("isolate") && matches!(property.value.without_parentheses(),oxc_ast::ast::Expression::BooleanLiteral(value) if !value.value)
    })
}
static REUSE_DECISION: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn reuse_decision(entry: &Path) -> bool {
    let value = configured_reuse_decision(entry);
    REUSE_DECISION.store(value, std::sync::atomic::Ordering::Relaxed);
    value
}
fn configured_reuse_decision(entry: &Path) -> bool {
    if std::env::var("TURBO_NO_REUSE").is_ok() {
        return false;
    }
    std::env::var("TURBO_REUSE_ISOLATE").is_ok() || vitest_isolate_false(entry)
}

/// Find the project's vitest setupFiles (registers jest-dom matchers etc.) by parsing the
/// nearest vitest/vite config. Returns resolved absolute paths.
/// Find a config object key (e.g. `setupFiles`) — the occurrence actually used as a key
/// (`key:`, or the quoted JSON form `"key":` / `'key':`), skipping mentions inside `//`
/// comments or prose (e.g. a doc comment that names `setupFiles`) and longer names that merely
/// end in `key`. Returns the byte offset of the key name.
pub(crate) fn find_config_key(s: &str, key: &str) -> Option<usize> {
    let mut search = 0;
    while let Some(i) = s[search..].find(key) {
        let at = search + i;
        search = at + key.len();
        let before = s[..at].chars().next_back();
        let mut after = &s[at + key.len()..];
        // a quoted key: the same quote must close it
        if let Some(q) = before.filter(|c| *c == '"' || *c == '\'') {
            match after.strip_prefix(q) {
                Some(rest) => after = rest,
                None => continue,
            }
        } else if before.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '$') {
            continue; // `myjest:` is not `jest:`
        }
        // must be immediately followed (after optional whitespace) by ':'
        if !after.trim_start().starts_with(':') {
            continue;
        }
        // skip a key inside a `//` or `/* */` comment (strings and regexes start none): the
        // comment stripper then drops the key itself
        if !crate::launcher::strip_comments(&s[..at + key.len()]).ends_with(key) {
            continue;
        }
        return Some(at);
    }
    None
}

fn vitest_setup_files(entry: &Path) -> Vec<PathBuf> {
    // E12: memoize keyed by the start dir (entry.parent()). The setup-file list is a pure function
    // of the ancestor chain — NOT the filename (resolved relative to the config dir, not the entry)
    // — so every test file in a directory shares one answer; each otherwise re-walks configs up-tree.
    if e12_enabled() {
        if let Some(dir) = entry.parent() {
            thread_local! {
                static SETUP_MEMO: RefCell<HashMap<PathBuf, Vec<PathBuf>>> = RefCell::new(HashMap::new());
            }
            if let Some(v) = SETUP_MEMO.with(|m| m.borrow().get(dir).cloned()) {
                return v;
            }
            let v = vitest_setup_files_uncached(entry);
            SETUP_MEMO.with(|m| m.borrow_mut().insert(dir.to_path_buf(), v.clone()));
            return v;
        }
    }
    vitest_setup_files_uncached(entry)
}

pub(crate) fn dependency_setup_files(entry: &Path) -> Vec<PathBuf> {
    let mut files = vitest_setup_files(entry);
    if let Some(config) = selected_run_config_for(entry) {
        if config.jest {
            let _ = jest_setup_files_from(&config.dir, &config.text);
            files.extend(JEST_EARLY_SETUP.with(|early| early.borrow().clone()));
        }
        return files;
    }
    let mut dir = entry.parent();
    while let Some(current) = dir {
        if vitest_setup_files_in_dir(current).is_some() {
            break;
        }
        if let Some(text) = jest_config_text(current) {
            let _ = jest_setup_files_from(current, &text);
            files.extend(JEST_EARLY_SETUP.with(|early| early.borrow().clone()));
            break;
        }
        dir = current.parent();
    }
    files
}

use crate::launcher::VITEST_CONFIG_FILES;

fn vitest_setup_files_uncached(entry: &Path) -> Vec<PathBuf> {
    if let Some(config) = selected_run_config_for(entry) {
        return if config.jest {
            jest_setup_files_from(&config.dir, &config.text).unwrap_or_default()
        } else {
            parse_setup_files_array(&config.text, &config.dir)
        };
    }
    let mut dir = entry.parent();
    while let Some(d) = dir {
        if let Some(out) = vitest_setup_files_in_dir(d) {
            return out;
        }
        // No vitest config in this dir — try a jest config (drop-in for jest projects).
        if let Some(found) = jest_setup_files(d) {
            return found;
        }
        dir = d.parent();
    }
    Vec::new()
}

/// `setupFiles` resolved against directory `d` if any vitest config lives here; `None` when none
/// does (so the caller keeps walking up). An empty vec means "config found, no setupFiles".
fn vitest_setup_files_in_dir(d: &Path) -> Option<Vec<PathBuf>> {
    for cfg in VITEST_CONFIG_FILES {
        let p = d.join(cfg);
        let Ok(s) = std::fs::read_to_string(&p) else {
            continue;
        };
        return Some(parse_setup_files_array(&s, d));
    }
    None
}

/// The `setupFiles: [...]` entries in `s`, each resolved against `d`; an empty vec means no
/// resolvable entries (or no `setupFiles` key at all — vitest's default).
fn parse_setup_files_array(s: &str, d: &Path) -> Vec<PathBuf> {
    let Some(start) = find_config_key(s, "setupFiles") else {
        return Vec::new();
    };
    let tail = &s[start..];
    let Some(lb) = tail.find('[') else {
        return Vec::new();
    };
    let Some(rb) = tail[lb..].find(']') else {
        return Vec::new();
    };
    let inner = &tail[lb + 1..lb + rb];
    let mut out = Vec::new();
    for part in inner.split(',') {
        let q = part
            .trim()
            .trim_matches(|c| c == '\'' || c == '"' || c == '`');
        if q.is_empty() {
            continue;
        }
        if let Some(abs) = resolve_spec(q, d) {
            out.push(abs);
        }
    }
    out
}

/// vitest's `snapshotSerializers` (turbo-test#167): the paths in the nearest vitest config,
/// resolved against its directory (vitest resolves them against the root), memoized by the
/// test file's directory as the setup files are.
fn vitest_snapshot_serializers(entry: &Path) -> Vec<PathBuf> {
    // (a test file's path always has a directory)
    let dir = entry.parent().unwrap_or(entry);
    thread_local! {
        static SERIALIZERS_MEMO: RefCell<HashMap<PathBuf, Vec<PathBuf>>> = RefCell::new(HashMap::new());
    }
    if let Some(v) = SERIALIZERS_MEMO.with(|m| m.borrow().get(dir).cloned()) {
        return v;
    }
    let v = vitest_snapshot_serializers_uncached(dir);
    SERIALIZERS_MEMO.with(|m| m.borrow_mut().insert(dir.to_path_buf(), v.clone()));
    v
}

fn vitest_snapshot_serializers_uncached(start: &Path) -> Vec<PathBuf> {
    let mut dir = Some(start);
    while let Some(d) = dir {
        for cfg in VITEST_CONFIG_FILES {
            if let Ok(s) = std::fs::read_to_string(d.join(cfg)) {
                return config_string_list(&s, "snapshotSerializers")
                    .into_iter()
                    .map(|f| normalize_path(&d.join(f)))
                    .collect();
            }
        }
        dir = d.parent();
    }
    Vec::new()
}

/// The parts of the nearest vitest config the runtime reads (`__ttApplyConfig`), as a JS object
/// literal, memoized by the test file's directory: `test.fakeTimers`' `{ ... }` source
/// (turbo-test#180) and the `clearMocks` / `mockReset` / `restoreMocks` / `unstubEnvs` /
/// `unstubGlobals` switches set to `true` (turbo-test#183).
fn vitest_runtime_config(entry: &Path) -> Option<String> {
    let dir = entry.parent()?;
    thread_local! {
        static RUNTIME_CONFIG_MEMO: RefCell<HashMap<PathBuf, Option<String>>> = RefCell::new(HashMap::new());
    }
    if let Some(v) = RUNTIME_CONFIG_MEMO.with(|m| m.borrow().get(dir).cloned()) {
        return v;
    }
    let v = vitest_runtime_config_uncached(dir);
    RUNTIME_CONFIG_MEMO.with(|m| m.borrow_mut().insert(dir.to_path_buf(), v.clone()));
    v
}

fn vitest_runtime_config_uncached(start: &Path) -> Option<String> {
    let env = std::env::var("TURBO_ZERO_DELAY_TIMERS").ok();
    static WARNED: std::sync::Once = std::sync::Once::new();
    if let Some(w) = zero_delay_env_warning(env.as_deref()) {
        WARNED.call_once(|| eprintln!("{w}"));
    }
    runtime_config_for(start, env.as_deref())
}

/// The runtime literal for files under `start`: the nearest config's settings, and the
/// zeroDelayTimers env switch (what the CLI flag sets) with or without a config file.
fn runtime_config_for(start: &Path, env: Option<&str>) -> Option<String> {
    if let Some(config) = selected_run_config_for(start) {
        return if config.jest {
            jest_runtime_config_literal(&config.text, env)
        } else {
            runtime_config_literal_with(&config.text, env)
        };
    }
    discovered_runtime_config(start, env)
}

pub(crate) fn vitest_ignore_unhandled_errors(entry: &Path) -> bool {
    runtime_config_for(entry.parent().unwrap_or(Path::new(".")), None)
        .is_some_and(|config| config_is_true(&config, "dangerouslyIgnoreUnhandledErrors"))
}

fn discovered_runtime_config(start: &Path, env: Option<&str>) -> Option<String> {
    // A jest config is read only when no vitest config governs the project (README): the
    // nearest jest config is kept while the walk goes on, and any vitest config above wins.
    let mut jest: Option<String> = None;
    let mut dir = Some(start);
    while let Some(d) = dir {
        for cfg in VITEST_CONFIG_FILES {
            if let Ok(s) = std::fs::read_to_string(d.join(cfg)) {
                return runtime_config_literal_with(&s, env);
            }
        }
        if jest.is_none() {
            jest = jest_config_text(d);
        }
        dir = d.parent();
    }
    match jest {
        Some(s) => jest_runtime_config_literal(&s, env),
        None => runtime_config_literal_with("", env),
    }
}

/// A jest config's runtime literal (turbo-test#186): its `fakeTimers` block as `jestFakeTimers`
/// (enableGlobally and jest.useFakeTimers' defaults, runtime.js), and the zeroDelayTimers env
/// switch as for a vitest config.
fn jest_runtime_config_literal(s: &str, env: Option<&str>) -> Option<String> {
    let base = runtime_config_literal_with("", env);
    let parts = jest_config_parts(s);
    if parts.is_empty() {
        return base;
    }
    Some(match base {
        Some(b) => format!("{{ {}, {}", parts.join(", "), &b[2..]),
        None => format!("{{ {} }}", parts.join(", ")),
    })
}

/// Collect the Jest config fields that map into the runtime config literal.
fn jest_config_parts(s: &str) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    if let Some(ft) = config_object_literal(s, "fakeTimers") {
        parts.push(format!("jestFakeTimers: {ft}"));
    }
    if config_is_true(s, "automock") {
        parts.push("jestAutomock: true".to_string());
    }
    if let Some(ms) = config_u64_value(s, "testTimeout") {
        parts.push(format!("jestTestTimeout: {ms}"));
    }
    for (key, field) in [
        ("clearMocks", "clearMocks"),
        ("resetMocks", "mockReset"),
        ("restoreMocks", "restoreMocks"),
    ] {
        if config_is_true(s, key) {
            parts.push(format!("{field}: true"));
        }
    }
    parts
}

/// The warning for a `TURBO_ZERO_DELAY_TIMERS` value that is not `0|1|true|false` (ignored).
fn zero_delay_env_warning(env: Option<&str>) -> Option<String> {
    match env {
        None | Some("0" | "1" | "true" | "false") => None,
        Some(v) => Some(format!(
            "turbo-test: ignoring TURBO_ZERO_DELAY_TIMERS={v:?} (expected 0, 1, true or false)"
        )),
    }
}

/// [`vitest_runtime_config`]'s literal from a config's text (`None` when it sets none of them).
#[cfg(test)]
fn runtime_config_literal(s: &str) -> Option<String> {
    runtime_config_literal_with(s, None)
}

fn runtime_config_project_name(source: &str, parts: &mut Vec<String>) {
    for key in ["name", "attachmentsDir", "root"] {
        if let Some(value) = config_string_value(source, key) {
            parts.push(format!("{key}:{}", json_string(&value)));
        }
    }
}
fn runtime_config_literal_with(s: &str, env: Option<&str>) -> Option<String> {
    let mut parts = Vec::new();
    runtime_config_project_name(s, &mut parts);
    for key in ["fakeTimers", "expect", "provide", "benchmark"] {
        if let Some(value) = config_object_literal(s, key) {
            parts.push(format!("{key}: {value}"));
        }
    }
    for key in [
        "clearMocks",
        "mockReset",
        "restoreMocks",
        "unstubEnvs",
        "unstubGlobals",
        "dangerouslyIgnoreUnhandledErrors",
    ] {
        if config_is_true(s, key) {
            parts.push(format!("{key}: true"));
        } else if config_is_false(s, key) {
            parts.push(format!("{key}: false"));
        }
    }
    if let Some(on) = zero_delay_timers_from(env, s) {
        parts.push(format!("zeroDelayTimers: {on}"));
    }
    (!parts.is_empty()).then(|| format!("{{ {} }}", parts.join(", ")))
}

/// The zeroDelayTimers switch when something sets it (the runtime's default is on):
/// `TURBO_ZERO_DELAY_TIMERS=0|1` (what `--[no-]zero-delay-timers` sets) wins over the config's
/// `test.zeroDelayTimers: true|false`.
fn zero_delay_timers_from(env: Option<&str>, s: &str) -> Option<bool> {
    match env {
        Some("0" | "false") => return Some(false),
        Some("1" | "true") => return Some(true),
        _ => {}
    }
    let start = find_config_key(s, "zeroDelayTimers")?;
    let (_, v) = s[start..].split_once(':')?;
    let v = v.trim_start();
    v.starts_with("true")
        .then_some(true)
        .or_else(|| v.starts_with("false").then_some(false))
}

/// A DOM switch: Chrome's behaviour or jsdom's (the default, vitest parity), from the env
/// variable `var` (what the CLI flag sets) or the nearest config's `test.<key>`, memoized by
/// the test file's directory. `TURBO_CHROME_MEDIA` / `chromeMedia`: turbo-dom `MediaMode`
/// (a live `matchMedia`, `@media` against the 1024x768 viewport). `TURBO_CSS_TRANSITIONS` /
/// `cssTransitions`: CSS transitions, `@keyframes` animations and Web Animations.
fn dom_switch(entry: &Path, var: &'static str, key: &str) -> bool {
    let dir = entry.parent().unwrap_or(entry);
    thread_local! {
        static SWITCH_MEMO: RefCell<HashMap<(&'static str, PathBuf), bool>> = RefCell::new(HashMap::new());
    }
    let memo_key = (var, dir.to_path_buf());
    if let Some(v) = SWITCH_MEMO.with(|m| m.borrow().get(&memo_key).copied()) {
        return v;
    }
    let env = std::env::var(var).ok();
    warn_switch_env_once(var, env.as_deref());
    let v = switch_for(dir, env.as_deref(), key);
    SWITCH_MEMO.with(|m| m.borrow_mut().insert(memo_key, v));
    v
}

/// [`dom_switch`] for files under `start`: the nearest config's `test.<key>`, or the env
/// switch with or without a config file.
fn switch_for(start: &Path, env: Option<&str>, key: &str) -> bool {
    let mut dir = Some(start);
    while let Some(d) = dir {
        for cfg in VITEST_CONFIG_FILES {
            if let Ok(s) = std::fs::read_to_string(d.join(cfg)) {
                return switch_from(env, &s, key);
            }
        }
        dir = d.parent();
    }
    switch_from(env, "", key)
}

/// The env switch `0|1|true|false` (what the flag sets) wins over the config's
/// `test.<key>: true|false`; neither set means jsdom's behaviour.
fn switch_from(env: Option<&str>, s: &str, key: &str) -> bool {
    match env {
        Some("0" | "false") => false,
        Some("1" | "true") => true,
        _ => config_is_true(s, key),
    }
}

/// Print [`switch_env_warning`] the first time `var` has a bad value; whether it printed.
fn warn_switch_env_once(var: &'static str, env: Option<&str>) -> bool {
    static WARNED: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());
    let Some(w) = switch_env_warning(var, env) else {
        return false;
    };
    let mut warned = WARNED.lock().unwrap();
    if warned.contains(&var) {
        return false;
    }
    warned.push(var);
    eprintln!("{w}");
    true
}

/// The warning for an env switch value that is not `0|1|true|false` (ignored).
fn switch_env_warning(var: &str, env: Option<&str>) -> Option<String> {
    match env {
        None | Some("0" | "1" | "true" | "false") => None,
        Some(v) => Some(format!(
            "turbo-test: ignoring {var}={v:?} (expected 0, 1, true or false)"
        )),
    }
}

/// Whether a config key's value is `true`.
fn config_is_true(s: &str, key: &str) -> bool {
    find_config_key(s, key).is_some_and(|start| {
        s[start..]
            .split_once(':')
            .is_some_and(|(_, v)| v.trim_start().starts_with("true"))
    })
}

fn config_is_false(s: &str, key: &str) -> bool {
    find_config_key(s, key).is_some_and(|start| {
        s[start..]
            .split_once(':')
            .is_some_and(|(_, v)| v.trim_start().starts_with("false"))
    })
}

/// One jest `moduleNameMapper` entry: its key as an ECMAScript-style regex (lookaround and
/// backreferences included) and its target(s), `<rootDir>` resolved.
pub(crate) struct NameMapping {
    pattern: fancy_regex::Regex,
    targets: Vec<String>,
}

/// Apply jest `moduleNameMapper` to a specifier: the first entry whose regex matches (config
/// order) gives its targets with `$n` replaced by the n-th capture (empty when absent), as jest's
/// resolver does. `None` when no entry matches.
fn apply_module_name_mapper(spec: &str) -> Option<Vec<String>> {
    MODULE_NAME_MAPPER.with(|m| {
        m.borrow().iter().find_map(|nm| {
            let caps = nm.pattern.captures(spec).ok()??;
            Some(
                nm.targets
                    .iter()
                    .map(|t| substitute_captures(t, &caps))
                    .collect(),
            )
        })
    })
}

/// `target` with each `$n` replaced by capture `n` of `caps` (empty when it did not take part).
fn substitute_captures(target: &str, caps: &fancy_regex::Captures<str>) -> String {
    let mut out = String::with_capacity(target.len());
    let mut rest = target;
    while let Some(at) = rest.find('$') {
        out.push_str(&rest[..at]);
        let digits = rest[at + 1..]
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest.len() - at - 1);
        let group = rest[at + 1..at + 1 + digits].parse::<usize>().ok();
        match group {
            Some(n) => out.push_str(caps.get(n).map_or("", |m| m.as_str())),
            None => out.push('$'),
        }
        rest = &rest[at + 1 + digits..];
    }
    out.push_str(rest);
    out
}

/// Parse jest `moduleNameMapper` from config text: the object literal's entries in order, each
/// key compiled as a regex (an invalid one is skipped) and each value a target string, a list of
/// them, a template literal, or `require.resolve('<spec>')` (resolved now, from `config_dir`, as
/// jest evaluates it in the config file). An entry whose value is computed has no target and is
/// skipped, so the specifiers it matches resolve as without it. What the text cannot hold — a
/// spread, a mapper built in code — is reported once on stderr.
fn parse_module_name_mapper(s: &str, root_dir: &Path, config_dir: &Path) -> Vec<NameMapping> {
    let Some(obj) = config_object_literal(s, "moduleNameMapper") else {
        if find_config_key(s, "moduleNameMapper").is_some() {
            warn_mapper_unread("its value is not an object literal");
        }
        return Vec::new();
    };
    let src = format!("({obj})");
    let alloc = oxc_allocator::Allocator::default();
    // TypeScript: a jest.config.ts mapper may carry type syntax
    let parsed =
        oxc_parser::Parser::new(&alloc, &src, oxc_span::SourceType::ts()).parse_expression();
    let Ok(oxc_ast::ast::Expression::ObjectExpression(obj)) =
        parsed.as_ref().map(|e| e.without_parentheses())
    else {
        warn_mapper_unread("its text does not parse");
        return Vec::new();
    };
    if obj.properties.iter().any(|p| p.as_property().is_none()) {
        warn_mapper_unread("a spread (`...x`) in it is not evaluated");
    }
    if obj
        .properties
        .iter()
        .filter_map(|p| p.as_property())
        .any(|p| p.key.static_name().is_none() || mapper_targets(&p.value).is_empty())
    {
        warn_mapper_unread("computed keys or targets in it are not evaluated");
    }
    let root = root_dir.to_string_lossy();
    let target = |(t, resolved): (String, bool)| match resolved {
        true => resolve_spec(&t, config_dir).map_or(t, |p| p.to_string_lossy().into_owned()),
        false => t.replace("<rootDir>", &root),
    };
    obj.properties
        .iter()
        .filter_map(|p| p.as_property())
        .filter_map(|p| {
            let pattern = fancy_regex::Regex::new(&p.key.static_name()?).ok()?;
            let targets: Vec<String> = mapper_targets(&p.value).into_iter().map(target).collect();
            (!targets.is_empty()).then_some(NameMapping { pattern, targets })
        })
        .collect()
}

/// Tell the user once that part of their moduleNameMapper is not applied.
fn warn_mapper_unread(why: &str) {
    static WARNED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if !WARNED.swap(true, std::sync::atomic::Ordering::Relaxed) {
        eprintln!(
            "turbo-test: WARNING: incomplete moduleNameMapper: jest moduleNameMapper is read from the config text and {why}; \
             write those mappings as literal entries."
        );
    }
}

/// A `moduleNameMapper` value's target specs: `'t'`, `` `t` ``, `['t1', 't2']` or
/// `require.resolve('t')` (flagged `true`).
fn mapper_targets(value: &oxc_ast::ast::Expression) -> Vec<(String, bool)> {
    use oxc_ast::ast::Expression;
    match value.without_parentheses() {
        Expression::ArrayExpression(a) => a
            .elements
            .iter()
            .filter_map(|e| e.as_expression())
            .filter_map(literal_string)
            .map(|t| (t, false))
            .collect(),
        Expression::CallExpression(c) if c.callee_name() == Some("resolve") => c
            .arguments
            .first()
            .and_then(|a| a.as_expression())
            .and_then(literal_string)
            .map(|t| (t, true))
            .into_iter()
            .collect(),
        e => literal_string(e).map(|t| (t, false)).into_iter().collect(),
    }
}

/// A string or expression-free template literal's text.
fn literal_string(e: &oxc_ast::ast::Expression) -> Option<String> {
    use oxc_ast::ast::Expression;
    match e.without_parentheses() {
        Expression::StringLiteral(s) => Some(s.value.to_string()),
        Expression::TemplateLiteral(t) if t.expressions.is_empty() => {
            t.quasis.first()?.value.cooked.map(|c| c.to_string())
        }
        _ => None,
    }
}

/// A config key's unsigned integer value (`None` when absent or not a whole number).
fn config_u64_value(s: &str, key: &str) -> Option<u64> {
    let start = find_config_key(s, key)?;
    let after = s[start..].split_once(':')?.1.trim_start();
    let end = after
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(after.len());
    after[..end].parse().ok()
}

/// The `{ ... }` value of a config key, braces included (`None` when the key is absent or its
/// value is not an object literal).
fn config_object_literal(s: &str, key: &str) -> Option<String> {
    let start = find_config_key(s, key)?;
    let colon = start + s[start..].find(':')?;
    let open = colon + 1 + s[colon + 1..].find(|c: char| !c.is_whitespace())?;
    if s.as_bytes()[open] != b'{' {
        return None;
    }
    let (inner, _) = crate::launcher::balanced_block_end(s, open)?;
    Some(format!("{{{inner}}}"))
}

/// The quoted strings of a config key's `[...]` list: empty when the key is absent or its value
/// is not a literal list (a variable's list is not another key's, turbo-test#191).
fn config_string_list(s: &str, key: &str) -> Vec<String> {
    let list = || {
        let start = find_config_key(s, key)?;
        let colon = start + s[start..].find(':')?;
        let rest = s[colon + 1..].trim_start().strip_prefix('[')?;
        Some(&rest[..rest.find(']')?])
    };
    list().map_or_else(Vec::new, |inner| {
        inner
            .split(',')
            .map(|part| {
                part.trim()
                    .trim_matches(|c| c == '\'' || c == '"' || c == '`')
                    .to_string()
            })
            .filter(|q| !q.is_empty())
            .collect()
    })
}

/// Add the config's snapshot serializers (`__ttLoadSnapshotSerializers` in runtime.js): a file
/// whose module has no default object, or whose default cannot print, fails with vitest's error.
fn load_snapshot_serializers(scope: &mut v8::PinScope, files: &[PathBuf]) -> Result<(), String> {
    let list: Vec<String> = files.iter().map(|f| f.display().to_string()).collect();
    let js = format!(
        "globalThis.__ttLoadSnapshotSerializers({})",
        serde_json::to_string(&list).unwrap_or_else(|_| "[]".to_string())
    );
    let tc = std::pin::pin!(v8::TryCatch::new(scope));
    let tc = &mut tc.init();
    if let Some(code) = v8::String::new(tc, &js) {
        if let Some(script) = v8::Script::compile(tc, code, None) {
            script.run(tc);
        }
    }
    caught_message(tc, "snapshot serializers failed").map_or(Ok(()), Err)
}

/// Jest config parity: read `setupFiles` + `setupFilesAfterEnv` from a jest config in `dir`
/// (`jest.config.{js,cjs,mjs,ts,json}` or a `"jest"` block in package.json), resolving Jest's
/// `<rootDir>` token (rootDir defaults to the config dir). Returns None if no jest config here
/// (so the caller keeps walking up); Some(possibly-empty) once a jest config is found.
fn jest_setup_files(dir: &Path) -> Option<Vec<PathBuf>> {
    let s = jest_config_text(dir)?;
    jest_setup_files_from(dir, &s)
}

/// The text of the jest config in `dir`: `jest.config.{js,cjs,mjs,ts,json}`, else the `"jest"`
/// block of package.json; None when `dir` has neither.
fn jest_config_text(dir: &Path) -> Option<String> {
    let names = [
        "jest.config.js",
        "jest.config.cjs",
        "jest.config.mjs",
        "jest.config.ts",
        "jest.config.json",
    ];
    let mut text: Option<String> = None;
    for n in &names {
        if let Ok(s) = std::fs::read_to_string(dir.join(n)) {
            text = Some(s);
            break;
        }
    }
    // package.json "jest" block (only if no standalone config file)
    if text.is_none() {
        text = std::fs::read_to_string(dir.join("package.json"))
            .ok()
            .and_then(|pkg| package_json_jest_block(&pkg));
    }
    text
}

fn jest_setup_files_from(dir: &Path, s: &str) -> Option<Vec<PathBuf>> {
    let root_dir = config_string_value(s, "rootDir")
        .map(|r| normalize_path(&dir.join(&r)))
        .unwrap_or_else(|| dir.to_path_buf());
    let mut early = Vec::new();
    collect_jest_setup_entries(s, "setupFiles", dir, &root_dir, &mut early);
    JEST_EARLY_SETUP.with(|f| *f.borrow_mut() = early);
    let mut out = Vec::new();
    collect_jest_setup_entries(s, "setupFilesAfterEnv", dir, &root_dir, &mut out);
    Some(out)
}

/// Collect entries from one jest setup-files key (`setupFiles` or `setupFilesAfterEnv`).
fn collect_jest_setup_entries(
    s: &str,
    key: &str,
    dir: &Path,
    root_dir: &Path,
    out: &mut Vec<PathBuf>,
) {
    let Some(start) = find_config_key(s, key) else {
        return;
    };
    let tail = &s[start..];
    let Some(lb) = tail.find('[') else { return };
    let Some(rb) = tail[lb..].find(']') else {
        return;
    };
    for part in tail[lb + 1..lb + rb].split(',') {
        let q = part
            .trim()
            .trim_matches(|c| c == '\'' || c == '"' || c == '`');
        if q.is_empty() {
            continue;
        }
        push_jest_setup_entry(q, dir, root_dir, out);
    }
}

fn push_jest_setup_entry(q: &str, dir: &Path, root_dir: &Path, out: &mut Vec<PathBuf>) {
    // substitute <rootDir>, then resolve relative to root_dir (or config dir)
    let replaced = q.replace("<rootDir>", &root_dir.to_string_lossy());
    let candidate = if Path::new(&replaced).is_absolute() {
        normalize_path(Path::new(&replaced))
    } else {
        normalize_path(&dir.join(&replaced))
    };
    if candidate.is_file() {
        out.push(candidate);
    } else if let Some(abs) = resolve_spec(q, dir) {
        out.push(abs);
    }
}

/// First string value for a config key (`key: 'value'` / `"value"`). Used for jest `rootDir`.
pub(crate) fn config_string_value(s: &str, key: &str) -> Option<String> {
    let start = find_config_key(s, key)?;
    let tail = s[start..].trim_start();
    // skip the key name + colon
    let after_colon = tail.find(':').map(|c| &tail[c + 1..])?.trim_start();
    read_quoted(after_colon)
}

#[derive(Debug)]
struct RunConfig {
    dir: PathBuf,
    text: String,
    jest: bool,
    allow_nested_jest: bool,
    reuse: std::sync::OnceLock<bool>,
}

static GLOBAL_SELECTION: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
static GLOBAL_WORKERS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);

static SELECTED_RUN_CONFIG: std::sync::OnceLock<Arc<RunConfig>> = std::sync::OnceLock::new();

// Only this invocation's plan selects a config; inherited internal env cannot select a child run.
pub(crate) fn configure_run_config(env: &[(&str, String)]) -> Result<(), String> {
    if let Some((_, value)) = env.iter().find(|(key, _)| *key == "TURBO_GLOBAL_SELECTION") {
        let metadata = parse_global_selection(value)?;
        let _ = GLOBAL_SELECTION.set(metadata);
    }
    if let Some((_, dir)) = env.iter().find(|(key, _)| *key == "TURBO_RUN_CONFIG_EMPTY") {
        let _ = SELECTED_RUN_CONFIG.set(Arc::new(RunConfig {
            dir: dir.into(),
            text: String::new(),
            jest: false,
            allow_nested_jest: true,
            reuse: std::sync::OnceLock::new(),
        }));
        return Ok(());
    }
    let Some((_, path)) = env.iter().find(|(key, _)| *key == "TURBO_RUN_CONFIG") else {
        return Ok(());
    };
    let jest = env
        .iter()
        .any(|(key, value)| *key == "TURBO_RUN_CONFIG_KIND" && value == "jest");
    let mut config = load_run_config(Path::new(path), jest)?;
    config.allow_nested_jest = env
        .iter()
        .any(|(key, value)| *key == "TURBO_RUN_CONFIG_NESTED_JEST" && value == "1");
    let _ = SELECTED_RUN_CONFIG.set(Arc::new(config));
    Ok(())
}

fn parse_global_selection(value: &str) -> Result<serde_json::Value, String> {
    let metadata: serde_json::Value = serde_json::from_str(value)
        .map_err(|error| format!("invalid global setup selection: {error}"))?;
    if !metadata.is_object() {
        return Err("global setup selection must be an object".into());
    }
    Ok(metadata)
}

fn load_run_config(path: &Path, jest: bool) -> Result<RunConfig, String> {
    let mut text = std::fs::read_to_string(path)
        .map_err(|error| format!("cannot read selected config {}: {error}", path.display()))?;
    if jest && path.file_name().is_some_and(|name| name == "package.json") {
        text = package_json_jest_block(&text)
            .ok_or_else(|| "selected package.json has no Jest config object".to_string())?;
    }
    Ok(RunConfig {
        dir: path.parent().unwrap_or(Path::new(".")).to_path_buf(),
        text,
        jest,
        allow_nested_jest: false,
        reuse: std::sync::OnceLock::new(),
    })
}

static ACTIVE_PROJECT: std::sync::RwLock<Option<Arc<RunConfig>>> = std::sync::RwLock::new(None);

fn selected_run_config() -> Option<Arc<RunConfig>> {
    ACTIVE_PROJECT
        .read()
        .expect("project config lock")
        .clone()
        .or_else(|| SELECTED_RUN_CONFIG.get().map(Arc::clone))
}

fn selected_run_config_for(start: &Path) -> Option<Arc<RunConfig>> {
    selected_run_config().map(|config| run_config_for_start(config, start))
}
fn run_config_for_start(config: Arc<RunConfig>, start: &Path) -> Arc<RunConfig> {
    if !config.allow_nested_jest {
        return config;
    }
    for dir in start
        .ancestors()
        .take_while(|dir| dir.starts_with(&config.dir))
    {
        if let Some(text) = jest_config_text(dir) {
            return Arc::new(RunConfig {
                dir: dir.to_path_buf(),
                text,
                jest: true,
                allow_nested_jest: false,
                reuse: std::sync::OnceLock::new(),
            });
        }
    }
    config
}

#[derive(Clone)]
pub(crate) struct VitestProject(Option<Arc<RunConfig>>);
pub(crate) fn activate_vitest_project(project: &VitestProject) {
    *ACTIVE_PROJECT.write().expect("project config lock") = project.0.clone();
}
pub(crate) fn vitest_projects() -> Result<Vec<VitestProject>, String> {
    let Some(config) = SELECTED_RUN_CONFIG.get().filter(|config| !config.jest) else {
        return Ok(vec![VitestProject(None)]);
    };
    let Some(test) = config_object_literal(&config.text, "test") else {
        return Ok(vec![VitestProject(None)]);
    };
    parse_vitest_projects(config, &test)
}
fn project_fields(
    object: &oxc_ast::ast::ObjectExpression<'_>,
    source: &str,
) -> Result<std::collections::BTreeMap<String, String>, String> {
    use oxc_span::GetSpan;
    object
        .properties
        .iter()
        .map(|property| {
            let property = property
                .as_property()
                .ok_or("Project config spreads must be resolved before use")?;
            let name = property
                .key
                .static_name()
                .ok_or("Project config keys must be static")?
                .to_string();
            let span = property.value.span();
            Ok((
                name,
                source[span.start as usize..span.end as usize].to_string(),
            ))
        })
        .collect()
}
fn project_test_object<'a>(
    expression: &'a oxc_ast::ast::Expression<'a>,
) -> Result<&'a oxc_ast::ast::ObjectExpression<'a>, String> {
    match expression.without_parentheses() {
        oxc_ast::ast::Expression::ObjectExpression(object) => Ok(object),
        _ => Err("Inline project config must be an object literal".into()),
    }
}
fn parse_vitest_projects(
    config: &Arc<RunConfig>,
    test: &str,
) -> Result<Vec<VitestProject>, String> {
    let allocator = oxc_allocator::Allocator::default();
    let source = format!("({test})");
    let parsed = oxc_parser::Parser::new(&allocator, &source, oxc_span::SourceType::ts())
        .parse_expression()
        .map_err(|errors| format!("Invalid project config: {errors:?}"))?;
    let object = project_test_object(&parsed)?;
    let Some(projects) = object
        .properties
        .iter()
        .filter_map(|property| property.as_property())
        .find(|property| property.key.static_name().as_deref() == Some("projects"))
    else {
        return Ok(vec![VitestProject(None)]);
    };
    let oxc_ast::ast::Expression::ArrayExpression(projects) = projects.value.without_parentheses()
    else {
        return Err("test.projects must be an array".into());
    };
    projects
        .elements
        .iter()
        .map(|element| {
            let expression = element
                .as_expression()
                .ok_or("Project entries cannot be spreads or holes")?;
            inline_vitest_project(config, object, expression, &source)
        })
        .collect()
}
fn inherited_project_fields(
    root: &oxc_ast::ast::ObjectExpression<'_>,
    fields: &std::collections::BTreeMap<String, String>,
    source: &str,
) -> Result<std::collections::BTreeMap<String, String>, String> {
    if fields.get("extends").is_some_and(|value| value == "false") {
        Ok(std::collections::BTreeMap::new())
    } else {
        project_fields(root, source)
    }
}
fn replace_project_test_config(config: &RunConfig, fields: &str) -> String {
    let replacement = format!("{{{fields}}}");
    let test = config_object_literal(&config.text, "test")
        .expect("inline projects come from a test object literal");
    config.text.replacen(&test, &replacement, 1)
}
fn inline_vitest_project(
    config: &Arc<RunConfig>,
    root: &oxc_ast::ast::ObjectExpression<'_>,
    expression: &oxc_ast::ast::Expression<'_>,
    source: &str,
) -> Result<VitestProject, String> {
    let object = project_test_object(expression)?;
    let fields = project_fields(object, source)?;
    let mut test = inherited_project_fields(root, &fields, source)?;
    test.remove("projects");
    if let Some(value) = object
        .properties
        .iter()
        .filter_map(|property| property.as_property())
        .find(|property| property.key.static_name().as_deref() == Some("test"))
    {
        test.extend(project_fields(project_test_object(&value.value)?, source)?);
    }
    let fields = test
        .into_iter()
        .map(|(key, value)| format!("{}:{value}", json_string(&key)))
        .collect::<Vec<_>>()
        .join(",");
    Ok(VitestProject(Some(Arc::new(RunConfig {
        dir: config.dir.clone(),
        text: replace_project_test_config(config, &fields),
        jest: false,
        allow_nested_jest: false,
        reuse: std::sync::OnceLock::new(),
    }))))
}

fn nearest_jest_config(start: &Path) -> Option<Arc<RunConfig>> {
    if let Some(config) = selected_run_config_for(start) {
        return config.jest.then_some(config);
    }
    for dir in start.ancestors() {
        if VITEST_CONFIG_FILES
            .iter()
            .any(|name| dir.join(name).is_file())
        {
            return None;
        }
        if let Some(text) = jest_config_text(dir) {
            return Some(Arc::new(RunConfig {
                dir: dir.to_path_buf(),
                text,
                jest: true,
                allow_nested_jest: false,
                reuse: std::sync::OnceLock::new(),
            }));
        }
    }
    None
}

/// A jest project's `globalSetup` / `globalTeardown` scripts and its `rootDir` (#335).
pub struct JestGlobalScripts {
    pub setup: Option<PathBuf>,
    pub teardown: Option<PathBuf>,
    pub root_dir: PathBuf,
}

/// The nearest jest config at or above `cwd`'s global scripts, resolved as jest does: `<rootDir>`
/// substituted, a relative path against rootDir, else a module name (a package's script).
pub fn jest_global_scripts(cwd: &Path) -> Option<JestGlobalScripts> {
    let config = nearest_jest_config(cwd)?;
    let dir = &config.dir;
    let text = &config.text;
    let root_dir = config_string_value(text, "rootDir")
        .map(|r| normalize_path(&dir.join(r)))
        .unwrap_or_else(|| dir.to_path_buf());
    let resolve = |key: &str| {
        let val = config_string_value(text, key)?;
        jest_config_path(&val, &root_dir)
    };
    Some(JestGlobalScripts {
        setup: resolve("globalSetup"),
        teardown: resolve("globalTeardown"),
        root_dir,
    })
}

/// Vitest global setup modules, in configured order. Missing files must fail the run.
pub fn vitest_global_scripts(cwd: &Path) -> Vec<PathBuf> {
    let config = selected_run_config()
        .filter(|config| !config.jest)
        .or_else(|| {
            VITEST_CONFIG_FILES.iter().find_map(|name| {
                let path = cwd.join(name);
                let text = std::fs::read_to_string(path).ok()?;
                Some(Arc::new(RunConfig {
                    dir: cwd.to_path_buf(),
                    text,
                    jest: false,
                    allow_nested_jest: false,
                    reuse: std::sync::OnceLock::new(),
                }))
            })
        });
    let Some(config) = config else {
        return Vec::new();
    };
    let paths = config_string_value(&config.text, "globalSetup")
        .map(|path| vec![path])
        .unwrap_or_else(|| config_string_list(&config.text, "globalSetup"));
    paths
        .into_iter()
        .map(|path| normalize_path(&config.dir.join(path)))
        .collect()
}

/// A jest config path value: `<rootDir>/…`, absolute, rootDir-relative, or a module name.
fn jest_config_path(val: &str, root_dir: &Path) -> Option<PathBuf> {
    let val = val.replace("<rootDir>", &root_dir.to_string_lossy());
    let p = normalize_path(&root_dir.join(&val));
    let p = if p.is_file() {
        p
    } else {
        resolve_spec(&val, root_dir)?
    };
    Some(crate::canon::canonicalize(&p).unwrap_or(p))
}

/// The quoted string value starting at `s` (first byte a quote), or `None`.
fn read_quoted(s: &str) -> Option<String> {
    let q = s.chars().next()?;
    if q != '\'' && q != '"' && q != '`' {
        return None;
    }
    let rest = &s[1..];
    let end = rest.find(q)?;
    Some(rest[..end].to_string())
}

/// The top-level `"jest"` object of a package.json, re-serialized as JSON text (Jest reads its
/// config from that key only; a `jest` key nested elsewhere, e.g. under `scripts`, is not it).
/// None when package.json is not valid JSON or has no `"jest"` object.
fn package_json_jest_block(pkg: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(pkg).ok()?;
    let jest = v.get("jest")?;
    jest.is_object().then(|| jest.to_string())
}

/// Normalize a path lexically (resolve `..`/`.`) without touching the filesystem.
pub(crate) fn normalize_path(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in p.components() {
        match comp {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// Run a setup module in the current context. Module-runner: like the test file itself (vitest
/// runs setup files through the same module runner), so its vi.mock()s are hoisted above its own
/// imports: the mock prepass registers them, then the setup module loads as CJS with its requires
/// below its vi.mock calls. Otherwise (no esbuild CJS transform, e.g. top-level await): bundled,
/// with mock specifiers externalized, then any vi.mock() calls it made are drained (resolved
/// relative to the setup file's dir) — they reach the test files, not the setup's own imports.
/// Jest `setupFiles` (pre-framework, turbo-test#344): run each early setup file with test
/// framework globals (`expect`, `test`, `it`, `describe`) temporarily hidden, matching Jest's
/// two-phase lifecycle where `setupFiles` execute before the test environment.
fn run_jest_early_setup(scope: &mut v8::PinScope, plan: &EntryPlan) -> Result<(), String> {
    let early: Vec<PathBuf> = JEST_EARLY_SETUP.with(|f| f.borrow().clone());
    if early.is_empty() {
        return Ok(());
    }
    run_js(
        scope,
        "globalThis.__ttHideFramework && globalThis.__ttHideFramework();",
    );
    for sf in &early {
        run_setup_file(scope, sf, plan.externals, plan.mock_targets)?;
    }
    run_js(
        scope,
        "globalThis.__ttRestoreFramework && globalThis.__ttRestoreFramework();",
    );
    Ok(())
}

fn setup_cjs_transformable(file: &Path) -> bool {
    mr_entry_transformable(file)
        || (jest_project(file) && is_commonjs_file(file) && native_entry_transformable(file))
}

fn run_setup_file(
    scope: &mut v8::PinScope,
    file: &Path,
    externals: &[String],
    rewrite_map: &std::collections::HashMap<String, PathBuf>,
) -> Result<(), String> {
    // A setup file that throws fails every test file that uses it, with its error (vitest).
    let failed = |e: String| Err(format!("setup file {}: {e}", file.display()));
    if mr_enabled() {
        if setup_cjs_transformable(file) {
            return run_setup_file_mr(scope, file, &failed);
        }
        // esbuild's CJS transform rejects top-level await. Keep setup and the test on
        // the same module registry by running the native transform in an async wrapper.
        if let Some(code) = async_setup_code(file) {
            return run_async_setup(scope, file, &code).or_else(failed);
        }
    }
    // vitest hoists the setup's vi.mock calls above its imports here too (turbo-test#194): the
    // mock prepass registers them before the bundle's externalized imports load (every loader
    // path: turbo-test#196)
    run_entry_mocks(scope, file).or_else(failed)?;
    run_js(
        scope,
        "globalThis.__hoistedCache = []; globalThis.__hoistedIdx = 0;",
    );
    // reset the pending-mock queue before this setup file runs
    reset_pending_mocks(scope);
    let target = esbuild_bundle_full(file, externals, rewrite_map, None)
        .unwrap_or_else(|| file.to_path_buf());
    let err = load_setup_bundle_error(scope, &target);
    resolve_pending_mocks(scope);
    drain_pending_mocks(scope, file.parent().unwrap_or(Path::new(".")), true);
    err.map_or(Ok(()), failed)
}

/// Module-runner setup path: runs the file via `load_cjs` after resolving its hoisted mocks.
fn run_setup_file_mr(
    scope: &mut v8::PinScope,
    file: &Path,
    failed: &dyn Fn(String) -> Result<(), String>,
) -> Result<(), String> {
    run_entry_mocks(scope, file).or_else(failed)?;
    // the setup's vi.hoisted() calls re-hit the prepass cache by index; afterwards the cache
    // is cleared so the test file's own vi.hoisted() calls never read the setup's values
    run_js(scope, "globalThis.__hoistedIdx = 0;");
    let err = {
        let tc = std::pin::pin!(v8::TryCatch::new(scope));
        let tc = &mut tc.init();
        let loaded = load_cjs(tc, file, false).is_some();
        if loaded {
            tc.perform_microtask_checkpoint();
        }
        caught_message(tc, "load failed").or_else(|| (!loaded).then(|| "load failed".to_string()))
    };
    run_js(
        scope,
        "globalThis.__hoistedCache = []; globalThis.__hoistedIdx = 0;",
    );
    err.map_or(Ok(()), failed)
}

// Preserve ESM link errors when the synchronous transform is unavailable for another
// reason. Only an actual module-level await requires the async CommonJS wrapper.
fn async_setup_code(file: &Path) -> Option<String> {
    let source = std::fs::read_to_string(file).ok()?;
    let ty = oxc_span::SourceType::from_path(file)
        .ok()?
        .with_module(true);
    let alloc = oxc_allocator::Allocator::default();
    let parsed = oxc_parser::Parser::new(&alloc, &source, ty).parse();
    let mut found = TopLevelAwait(false);
    oxc_ast_visit::Visit::visit_program(&mut found, &parsed.program);
    found.0.then(|| native_transform_cjs(file)).flatten()
}

struct TopLevelAwait(bool);

impl<'a> oxc_ast_visit::Visit<'a> for TopLevelAwait {
    fn visit_await_expression(&mut self, _: &oxc_ast::ast::AwaitExpression<'a>) {
        self.0 = true;
    }

    fn visit_for_of_statement(&mut self, statement: &oxc_ast::ast::ForOfStatement<'a>) {
        self.0 |= statement.r#await;
        oxc_ast_visit::walk::walk_for_of_statement(self, statement);
    }

    fn visit_function(&mut self, _: &oxc_ast::ast::Function<'a>, _: oxc_semantic::ScopeFlags) {}

    fn visit_arrow_function_expression(&mut self, _: &oxc_ast::ast::ArrowFunctionExpression<'a>) {}
}

fn run_async_setup(scope: &mut v8::PinScope, file: &Path, code: &str) -> Result<(), String> {
    run_entry_mocks(scope, file)?;
    run_js(scope, "globalThis.__hoistedIdx = 0;");
    let result = evaluate_async_setup(scope, file, code);
    settle_module_mocks(scope, file, false);
    run_js(
        scope,
        "globalThis.__hoistedCache = []; globalThis.__hoistedIdx = 0;",
    );
    result
}

fn evaluate_async_setup(scope: &mut v8::PinScope, file: &Path, code: &str) -> Result<(), String> {
    let tc = std::pin::pin!(v8::TryCatch::new(scope));
    let tc = &mut tc.init();
    let wrapped = wrap_cjs_source(file, code).replacen("(function", "(async function", 1);
    let source = v8_str!(tc, &wrapped);
    let origin = named_script_origin(tc, file);
    let wrapper = v8::Script::compile(tc, source, origin.as_ref())
        .and_then(|script| script.run(tc))
        .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())
        .ok_or_else(|| {
            caught_message(tc, "setup compile failed")
                .unwrap_or_else(|| "setup compile failed".into())
        })?;
    let (exports, module, _) = build_cjs_module_object(tc).ok_or("cannot create setup module")?;
    let ctx = build_cjs_call_ctx(tc, file).ok_or("cannot create setup require")?;
    let prev_dir = swap_in_tt_dir(tc, ctx.global, ctx.dir_str);
    let result = await_setup_wrapper(
        tc,
        wrapper,
        [
            exports.into(),
            module.into(),
            ctx.require,
            ctx.filename.into(),
            ctx.dir_str.into(),
        ],
        ctx.global,
    );
    restore_tt_dir(tc, ctx.global, prev_dir);
    result
}

fn await_setup_wrapper<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    wrapper: v8::Local<'s, v8::Function>,
    args: [v8::Local<'s, v8::Value>; 5],
    global: v8::Local<'s, v8::Object>,
) -> Result<(), String> {
    let receiver = v8::undefined(scope).into();
    let promise = wrapper
        .call(scope, receiver, &args)
        .and_then(|value| v8::Local::<v8::Promise>::try_from(value).ok())
        .ok_or("setup wrapper did not return a promise")?;
    run_event_loop(scope, global, promise, 100_000)
}

fn reset_pending_mocks(scope: &mut v8::PinScope) {
    let global = scope.get_current_context().global(scope);
    if let Some(key) = v8::String::new(scope, "__pendingMocks") {
        let empty = v8::Array::new(scope, 0);
        global.set(scope, key.into(), empty.into());
    }
}

fn load_setup_bundle_error(scope: &mut v8::PinScope, target: &Path) -> Option<String> {
    match load_entry_graph(scope, target) {
        Err(e) => Some(e),
        Ok(module) => {
            let tc = std::pin::pin!(v8::TryCatch::new(scope));
            let tc = &mut tc.init();
            if module.instantiate_module(tc, resolve_callback) == Some(true) {
                let ev = module.evaluate(tc);
                tc.perform_microtask_checkpoint();
                let caught = caught_message(tc, "unknown");
                let exc = match module.get_status() {
                    v8::ModuleStatus::Errored => Some(module.get_exception()),
                    _ => tc.exception(),
                };
                note_load_error(tc, exc);
                evaluate_error(caught, ev.is_some(), module.get_status(), || {
                    module.get_exception().to_rust_string_lossy(tc)
                })
            } else {
                Some(instantiate_error(caught_message(tc, "unknown")))
            }
        }
    }
}

/// The ESM-graph mock prepass: run `first` (the hoisted declarations + the vi.mock calls), else
/// `fallback` (the calls alone) when it throws or does not compile. A prepass that cannot
/// compile at all fails the file with the SyntaxError: its mocks would otherwise fall through
/// silently to the real modules (turbo-test#79 item 1). A factory that throws registers its
/// error stand-in in runtime.js.
fn run_prepass(
    scope: &mut v8::PinScope,
    entry: &Path,
    first: &str,
    fallback: &str,
) -> Result<(), String> {
    if run_js_ok(scope, first, entry) {
        return Ok(());
    }
    let tc = std::pin::pin!(v8::TryCatch::new(scope));
    let tc = &mut tc.init();
    let code = v8::String::new(tc, fallback).ok_or("prepass too long")?;
    let origin = named_script_origin(tc, entry);
    match v8::Script::compile(tc, code, origin.as_ref()) {
        Some(script) => {
            let _ = script.run(tc);
            Ok(())
        }
        None => Err(format!(
            "{} (in the file's vi.mock factories)",
            caught_message(tc, "SyntaxError").unwrap_or_default()
        )),
    }
}

/// Run `js` as a script; whether it completed without throwing (the exception is cleared).
fn run_js_ok(scope: &mut v8::PinScope, js: &str, entry: &Path) -> bool {
    let tc = std::pin::pin!(v8::TryCatch::new(scope));
    let tc = &mut tc.init();
    let origin = named_script_origin(tc, entry);
    v8::String::new(tc, js)
        .and_then(|code| v8::Script::compile(tc, code, origin.as_ref()))
        .and_then(|s| s.run(tc))
        .is_some()
}

/// Run a short framework snippet and read its result as a string.
fn eval_string(scope: &mut v8::PinScope, js: &str) -> Option<String> {
    let code = v8::String::new(scope, js)?;
    let value = v8::Script::compile(scope, code, None)?.run(scope)?;
    Some(value.to_rust_string_lossy(scope))
}

/// Run a short framework snippet in the current context.
fn run_js(scope: &mut v8::PinScope, js: &str) {
    if let Some(code) = v8::String::new(scope, js) {
        if let Some(s) = v8::Script::compile(scope, code, None) {
            s.run(scope);
        }
    }
}

/// Extract the `vi.hoisted(...)` statements (full statements) so they can be replayed in the
/// mock prepass — mock factories commonly close over hoisted vars. A declared call
/// (`const|let|var <binding> = [await] vi.hoisted(...)`) is taken from its keyword; a bare call
/// (`[await] vi.hoisted(...)`, also hoisted by vitest) from the call itself. A statement ends at
/// the call's closing paren, plus a `;` that follows it.
fn extract_hoisted(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = src.as_bytes();
    let mut i = 0;
    while let Some(p) = src.get(i..).and_then(|s| s.find("vi.hoisted(")) {
        let at = i + p;
        i = at + "vi.hoisted(".len();
        let head = src.get(..at).unwrap_or("");
        let call_start = hoisted_call_start(head, at);
        let start = hoisted_stmt_start(head, src, call_start);
        let k = hoisted_stmt_end(bytes, i);
        out.push(src.get(start..k).unwrap_or("").to_string());
        i = k.max(at + 1);
    }
    out
}

fn hoisted_is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '$'
}

/// `await` directly before the call belongs to it: returns the call start (incl. `await`).
fn hoisted_call_start(head: &str, at: usize) -> usize {
    let lead = head.trim_end();
    match lead.strip_suffix("await") {
        Some(pre) if !pre.chars().next_back().is_some_and(hoisted_is_ident) => pre.len(),
        _ => at,
    }
}

/// Declared: the nearest `const `/`let `/`var ` keyword whose text up to the call is just
/// `<binding> =` (no statement boundary in between); otherwise a bare call.
fn hoisted_stmt_start(head: &str, src: &str, call_start: usize) -> usize {
    let before_call = src.get(..call_start).unwrap_or("").trim_end();
    ["const ", "let ", "var "]
        .iter()
        .filter_map(|kw| head.rfind(kw))
        .max()
        .filter(|&kw| {
            let between = src.get(kw..call_start).unwrap_or("");
            !head[..kw].chars().next_back().is_some_and(hoisted_is_ident)
                && before_call.ends_with('=')
                && !before_call.ends_with("==")
                && !between.contains(';')
                && !between.contains("vi.hoisted(")
        })
        .unwrap_or(call_start)
}

/// Balance parens from vi.hoisted( to its close, then include a following `;`.
fn hoisted_stmt_end(bytes: &[u8], i: usize) -> usize {
    let k = balance_parens(bytes, i);
    let mut end = k;
    while end < bytes.len() && (bytes[end] as char).is_whitespace() {
        end += 1;
    }
    if end < bytes.len() && bytes[end] as char == ';' {
        return end + 1;
    }
    k
}

fn balance_parens(bytes: &[u8], i: usize) -> usize {
    let mut depth = 1i32;
    let mut k = i;
    while k < bytes.len() && depth > 0 {
        match bytes[k] as char {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        k += 1;
    }
    k
}

/// Register the ENTRY file's own vi.mock()s before it instantiates. The mock calls are
/// emitted into a generated pre-pass module, bundled with esbuild (so JSX/import factories
/// transform correctly), executed (factories run → __pendingMocks), then drained relative to
/// the entry dir. This is how hoisted entry mocks work with bundling.
fn run_entry_mocks(scope: &mut v8::PinScope, entry: &Path) -> Result<(), String> {
    let src = std::fs::read_to_string(entry).unwrap_or_default();
    if !jest_config_governs(entry) {
        crate::vitest_hoist::validate(entry, &src)?;
    }
    let dir = entry.parent().unwrap_or(Path::new("."));
    // The dir the entry's runtime vi.mock / vi.doMock calls resolve from when the module has no
    // __ttDir (ESM graph): its hoisted calls' prepass keys (runtime.js __ttPrepassMocks) and
    // immediate registration of a vi.doMock. Set for every entry (also one without vi.mock).
    let entry_dir = js_string_literal(&dir.to_string_lossy());
    run_js(scope, &format!("globalThis.__ttEntryDir = {entry_dir};"));
    let mocks = extract_mocks(&src);
    // A file with no vi.mock but with vi.hoisted(...) still needs the prepass: vitest runs
    // every hoisted body BEFORE the file's static-import graph is evaluated, so the body can
    // seed process.env (or any other global) a statically-imported module reads at load time
    // (turbo-test#464). The untransformed path handles the mock-less case without building a
    // bundled prepass.
    if mocks.is_empty() {
        if extract_hoisted(&src).is_empty() {
            return Ok(());
        }
        return run_entry_mocks_untransformed(scope, entry, &src, &entry_dir, &mocks);
    }
    let Some(root) = project_root(entry) else {
        return run_entry_mocks_untransformed(scope, entry, &src, &entry_dir, &mocks);
    };
    run_project_mock_prepass(scope, entry, &src, &root, &mocks)
}

fn run_project_mock_prepass(
    scope: &mut v8::PinScope,
    entry: &Path,
    src: &str,
    root: &Path,
    mocks: &[(String, String)],
) -> Result<(), String> {
    let shared = shared_mock_lets(src);
    let bind_esm_locals = needs_esm_mock_bindings(entry, &shared);
    let rewritten = if bind_esm_locals { &[][..] } else { &shared };
    let p = write_entry_prepass(root, src, mocks, rewritten);
    {
        let global = scope.get_current_context().global(scope);
        if let Some(key) = v8::String::new(scope, "__pendingMocks") {
            let empty = v8::Array::new(scope, 0);
            global.set(scope, key.into(), empty.into());
        }
    }
    if mr_enabled() {
        run_entry_mocks_mr(scope, entry, src, &p, !bind_esm_locals);
        return Ok(());
    }
    run_entry_mocks_bundled(scope, entry, &p);
    Ok(())
}

// The entry's ESM fallback registers accessors for its real binding. A prepass
// rewritten to read __ms would bypass those accessors and see an uninitialized slot.
fn needs_esm_mock_bindings(entry: &Path, shared: &[String]) -> bool {
    !shared.is_empty()
        && mr_enabled()
        && TEST_FILE.with(|file| *file.borrow() == entry)
        && !mr_entry_transformable(entry)
}

/// The `vi.mock(...)` / `jest.mock(...)` replay calls of the entry's prepass (one per mock).
fn prepass_mock_calls(src: &str, mocks: &[(String, String)]) -> String {
    // a jest.mock stays one: its factory is its own default (turbo-test#137)
    let jest = extract_mock_calls(src, ["jest.mock(", "jest.mock("]);
    mocks
        .iter()
        .map(|(spec, factory)| {
            let s = js_string_literal(spec);
            let api = if jest.iter().any(|(j, f)| j == spec && f == factory) {
                "jest"
            } else {
                "vi"
            };
            if factory.is_empty() {
                format!("{api}.mock({s});\n")
            } else {
                format!("{api}.mock({s}, {factory});\n")
            }
        })
        .collect()
}

/// Entry mocks without an esbuild project (ESM graph).
fn run_entry_mocks_untransformed(
    scope: &mut v8::PinScope,
    entry: &Path,
    src: &str,
    entry_dir: &str,
    mocks: &[(String, String)],
) -> Result<(), String> {
    let dir = entry.parent().unwrap_or(Path::new("."));
    // No esbuild project (ESM graph): the runtime runs this file's prepass like the esbuild
    // one, just untransformed — one script that replays the file's vi.hoisted declarations
    // and then its vi.mock calls, so factories close over the hoisted values (vitest); async
    // factories are awaited by the resolve + drain below. __ttDir is the entry dir only
    // while it runs (automocks and importOriginal resolve from it). A throwing factory
    // registers runtime.js's error stand-in, as the module's own call would. If the
    // replayed declarations fail, the mocks are registered without them.
    let hoisted = extract_hoisted(src).join("\n");
    let calls = prepass_mock_calls(src, mocks);
    run_js(
        scope,
        &format!(
            "globalThis.__ttPrevDir = globalThis.__ttDir; globalThis.__ttDir = {entry_dir}; \
             globalThis.__hoistedCache = []; globalThis.__hoistedIdx = 0; \
             globalThis.__ttNoLazyJestMock = true;"
        ),
    );
    // the factories see the file's top-level bindings through its scope (mock_scope.rs)
    let bindings = factory_bindings(entry, src, false);
    // the factories (and hoisted declarations) get the file's own TS / JSX transform, as
    // vitest transforms the whole file; in the script it becomes, `import.meta` is the
    // entry's and `require` (the JSX runtime's) resolves from it (turbo-test#79 item 1)
    let scoped = |code: String| scope_prepass_code(entry, entry_dir, &bindings, code);
    let prepass = run_prepass(
        scope,
        entry,
        &scoped(format!("(() => {{\n{hoisted}\n{calls}}})();")),
        &scoped(format!("(() => {{\n{calls}}})();")),
    );
    flush_prepass_mocks(scope);
    run_js(
        scope,
        "globalThis.__ttDir = globalThis.__ttPrevDir; globalThis.__ttNoLazyJestMock = false;",
    );
    prepass?;
    resolve_pending_mocks(scope);
    drain_pending_mocks(scope, dir, false);
    // These registrations are this file's prepass: the module's own vi.mock call keeps them
    // instead of re-running the factory.
    for (spec, _) in mocks {
        let Some(abs) = runtime_mock_key(spec, dir) else {
            continue;
        };
        if REGISTRY.with(|r| r.borrow().mocks.contains_key(&abs)) {
            let key = js_string_literal(&abs.to_string_lossy());
            run_js(scope, &format!("__ttPrepassMocks.add({key});"));
        }
    }
    Ok(())
}

/// Transform one untransformed-prepass script like the entry: TS/JSX, `import.meta`, the file's
/// top-level bindings scope, and the entry's `require`.
fn scope_prepass_code(
    entry: &Path,
    entry_dir: &str,
    bindings: &[crate::mock_scope::Binding],
    code: String,
) -> String {
    let ext = entry.extension().and_then(|e| e.to_str()).unwrap_or("js");
    let require = format!("globalThis.__mkRequire({entry_dir}, true)");
    // (runtime.js __ttImportMeta: url / filename / dirname / env, turbo-test#123)
    let meta = format!(
        "globalThis.__ttImportMeta({})",
        js_string_literal(&entry.to_string_lossy()),
    );
    let code = if crate::transform::needs_transform(entry) {
        crate::transform::transform(Path::new(&format!("prepass.{ext}")), &code).unwrap_or(code)
    } else {
        code
    };
    let code = crate::transform::replace_import_meta(&code, &meta);
    let code = if bindings.is_empty() {
        code
    } else {
        crate::mock_scope::with_scope(&code, bindings, entry)
    };
    // the transform's own `require("react/jsx-runtime")` (a file without imports)
    format!("((require) => {{\n{code}\n}})({require});")
}

/// Write the entry's esbuild mock prepass module (hashed, inside node_modules) and return it.
fn write_entry_prepass(
    root: &Path,
    src: &str,
    mocks: &[(String, String)],
    shared: &[String],
) -> PathBuf {
    // React is imported here too: mock factories commonly reference the test's module-scope
    // `React` (e.g. `React.useEffect` inside a returned component) which isn't in this prepass.
    let mut content = String::from("import { vi } from 'vitest';\nimport React from 'react';\n");
    // vi.hoisted() declarations that the mock factories reference must exist in the prepass.
    for decl in extract_hoisted(src) {
        content.push_str(&decl);
        content.push('\n');
    }
    for (spec, factory) in mocks {
        content.push_str(&format!("vi.mock({:?}, {});\n", spec, factory));
    }
    // Route module-`let`s the factories close over through globalThis.__ms so they share the
    // SAME binding as the entry module (which esbuild_transform_cjs rewrites identically).
    if !shared.is_empty() {
        content = rewrite_shared_lets(&content, shared);
    }
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    content.hash(&mut h);
    // Write the prepass INSIDE node_modules (gitignored) so esbuild resolves bare imports
    // injected by the JSX transform (react/jsx-runtime) from the file's directory upward.
    let pre_dir = root.join("node_modules/.turbo-test-prepass");
    let _ = std::fs::create_dir_all(&pre_dir);
    let p = pre_dir.join(format!("prepass-{:016x}.tsx", h.finish()));
    // atomic write (temp + rename) so parallel jobs writing the same-hash prepass file don't
    // race a reader into a partial file ("entry load failed" flakiness under -j).
    if std::fs::read_to_string(&p).ok().as_deref() != Some(content.as_str()) {
        write_atomic(&p, &content);
    }
    p
}

/// Module-runner entry prepass: the factories run IN THE CURRENT realm.
fn run_entry_mocks_mr(
    scope: &mut v8::PinScope,
    entry: &Path,
    src: &str,
    p: &Path,
    rewritten_shared_lets: bool,
) {
    let dir = entry.parent().unwrap_or(Path::new("."));
    // Module-runner: run the mock factories IN THE CURRENT realm (CJS transform + wrapper)
    // so their require('react')/jsx-runtime resolve to the SAME shared react the test uses
    // — React-component mocks then render correctly (no dual-react). Runs before the entry.
    // Guard the whole prepass: an async factory's `await import('<self>')` resolves during the
    // microtask checkpoint below, re-entering load_cjs for the real module. Its nested drain
    // would clear the pending-mock queue and register the still-pending factory promise as an
    // empty mock (so the real module wins and named imports never rebind to the spies). The
    // flag makes load_cjs leave the queue alone until the outer drain runs here.
    let prev_resolving = RESOLVING_MOCKS.with(|f| f.replace(true));
    set_mock_prepass(scope, true);
    if let Some(raw) = esbuild_transform_cjs(p, false) {
        // the factories see the file's top-level bindings through its scope (mock_scope.rs)
        let bindings = factory_bindings(entry, src, rewritten_shared_lets);
        let raw = if bindings.is_empty() {
            raw
        } else {
            crate::mock_scope::with_scope(&raw, &bindings, entry)
        };
        run_prepass_wrapper(scope, entry, dir, &raw);
    }
    flush_prepass_mocks(scope);
    set_mock_prepass(scope, false);
    resolve_pending_mocks(scope);
    drain_pending_mocks(scope, entry.parent().unwrap_or(Path::new(".")), false);
    RESOLVING_MOCKS.with(|f| f.set(prev_resolving));
}

/// Compile + call the CJS-wrapped module-runner prepass with the entry's require / dir.
fn run_prepass_wrapper(scope: &mut v8::PinScope, entry: &Path, dir: &Path, raw: &str) {
    let wrapped =
        format!("(function (exports, module, require, __filename, __dirname) {{\n{raw}\n}})");
    let code = v8_str!(scope, &wrapped);
    let tc = std::pin::pin!(v8::TryCatch::new(scope));
    let tc = &mut tc.init();
    let origin = named_script_origin(tc, entry);
    let Some(wf) = v8::Script::compile(tc, code, origin.as_ref())
        .and_then(|s| s.run(tc))
        .and_then(|v| v8::Local::<v8::Function>::try_from(v).ok())
    else {
        return;
    };
    let exports_obj = v8::Object::new(tc);
    let module_obj = v8::Object::new(tc);
    if let Some(ek) = v8::String::new(tc, "exports") {
        module_obj.set(tc, ek.into(), exports_obj.into());
    }
    let dir_str = v8_str!(tc, &dir.to_string_lossy());
    let g = tc.get_current_context().global(tc);
    // expose the entry dir for vi.importActual('...') used inside factories
    if let Some(k) = v8::String::new(tc, "__ttDir") {
        g.set(tc, k.into(), dir_str.into());
    }
    prepass_reset_hoisted(tc);
    let Some(require) = prepass_build_require(tc, g, dir_str) else {
        return;
    };
    let undef = v8::undefined(tc).into();
    let fname = v8_str!(tc, &entry.to_string_lossy());
    wf.call(
        tc,
        undef,
        &[
            exports_obj.into(),
            module_obj.into(),
            require,
            fname.into(),
            dir_str.into(),
        ],
    );
    tc.perform_microtask_checkpoint();
}

/// fresh vi.hoisted cache for this file; the prepass fills it (the entry
/// reuses it by index so `const x = vi.hoisted(...)` is one shared object).
fn prepass_reset_hoisted(tc: &mut v8::PinScope) {
    let code = v8_str!(
        tc,
        "globalThis.__hoistedCache = []; globalThis.__hoistedIdx = 0;"
    );
    if let Some(s) = v8::Script::compile(tc, code, None) {
        s.run(tc);
    }
}

fn prepass_build_require<'s>(
    tc: &mut v8::PinScope<'s, '_>,
    g: v8::Local<'s, v8::Object>,
    dir_str: v8::Local<'s, v8::String>,
) -> Option<v8::Local<'s, v8::Value>> {
    let req: v8::Local<v8::Function> = v8::String::new(tc, "__mkRequire")
        .and_then(|k| g.get(tc, k.into()))
        .and_then(|v| v8::Local::<v8::Function>::try_from(v).ok())?;
    let undef = v8::undefined(tc).into();
    req.call(
        tc,
        undef,
        &[dir_str.into(), v8::Boolean::new(tc, true).into()],
    )
}

/// Non-module-runner entry prepass: bundle it with esbuild and evaluate it as an ES module.
fn run_entry_mocks_bundled(scope: &mut v8::PinScope, entry: &Path, p: &Path) {
    let dir = entry.parent().unwrap_or(Path::new("."));
    let bundled = esbuild_bundle(p, &[]).unwrap_or_else(|| p.to_path_buf());
    set_mock_prepass(scope, true);
    // the factories' relative specifiers (a factory-less mock's automock importActual, and
    // vi.importActual / importOriginal inside factories) resolve from the entry dir, as on the
    // module-runner branch above; the bundle itself lives in the cache dir
    let global = scope.get_current_context().global(scope);
    if let (Some(k), Some(v)) = (
        v8::String::new(scope, "__ttDir"),
        v8::String::new(scope, &dir.to_string_lossy()),
    ) {
        global.set(scope, k.into(), v.into());
    }
    {
        // (a load error the prepass throws is the entry's own, reported when the entry loads)
        let tc = std::pin::pin!(v8::TryCatch::new(scope));
        let tc = &mut tc.init();
        if let Some(module) = load_graph(tc, &bundled) {
            if module.instantiate_module(tc, resolve_callback) == Some(true) {
                let _ = module.evaluate(tc);
                tc.perform_microtask_checkpoint();
            }
        }
    }
    flush_prepass_mocks(scope);
    scope.perform_microtask_checkpoint();
    set_mock_prepass(scope, false);
    resolve_pending_mocks(scope);
    drain_pending_mocks(scope, entry.parent().unwrap_or(Path::new(".")), false);
}

/// Run the entry prepass's queued mocks (runtime.js `__ttPrepassFlush`): its calls only queue
/// them, so every hoisted mock is known before any factory runs and a factory's
/// requireActual / importOriginal sees the file's later mocks too, as in jest and vitest
/// (turbo-test#430). Called while the prepass flag is still set.
fn flush_prepass_mocks(scope: &mut v8::PinScope) {
    run_js(scope, "globalThis.__ttPrepassFlush();");
}

/// Mark the entry's mock prepass for runtime.js. The prepass runs the factories outside the
/// module's scope (no imports or module-level bindings), so a factory that throws THERE is not a
/// factory error: it is not registered, and the module's own `vi.mock` call (which re-runs the
/// factory in scope) decides. Registering it would break the module's "needed" requires that load
/// the mocked module before that call (e.g. for a later `vi.mocked(x)`).
fn set_mock_prepass(scope: &mut v8::PinScope, on: bool) {
    let global = scope.get_current_context().global(scope);
    if let Some(k) = v8::String::new(scope, "__ttMockPrepass") {
        let v = v8::Boolean::new(scope, on);
        global.set(scope, k.into(), v.into());
    }
}

/// Set up the DOM environment in the current context: bind the all-Rust DOM (rtdom) natively so
/// document/window exist before the test evaluates. (The legacy JS turbo-dom bootstrap —
/// installGlobals + the `.node` parser — was removed in v0.3.0; rtdom is the only DOM now.)
fn setup_dom(scope: &mut v8::PinScope, entry: &Path) {
    crate::runtime_profile::install_dom(scope);
    turbo_dom_browser_env::browser_env::install(scope);
    // The test host supplies its URL; a browser document starts at about:blank.
    let global = scope.get_current_context().global(scope);
    let key = v8::String::new(scope, "document").unwrap();
    let document = global.get(scope, key.into()).unwrap();
    let document = v8::Local::<v8::Object>::try_from(document).unwrap();
    assert!(
        turbo_dom_browser_env::host_internals::seed_primary_document_location(
            scope,
            document,
            "http://localhost/",
        )
    );
    // jsdom's media by default (vitest parity); Chrome's with --chrome-media,
    // TURBO_CHROME_MEDIA=1 or test.chromeMedia: true
    turbo_dom_browser_env::browser_env::set_media_mode(
        scope,
        if dom_switch(entry, "TURBO_CHROME_MEDIA", "chromeMedia") {
            turbo_dom_browser_env::browser_env::MediaMode::Chrome
        } else {
            turbo_dom_browser_env::browser_env::MediaMode::Jsdom
        },
    );
    // jsdom's: no CSS transitions / animations and no Web Animations by default (vitest
    // parity); Chrome's with --css-transitions, TURBO_CSS_TRANSITIONS=1 or
    // test.cssTransitions: true. Independent of the media switch.
    // turbo-dom 0.8 gates transitions and @keyframes animations separately (turbo-dom#313);
    // turbo-test's one switch drives both, so the default stays jsdom's (neither runs).
    let css_motion = dom_switch(entry, "TURBO_CSS_TRANSITIONS", "cssTransitions");
    turbo_dom_browser_env::browser_env::set_css_transitions(scope, css_motion);
    turbo_dom_browser_env::browser_env::set_css_animations(scope, css_motion);
    set_environment_modes(scope, entry);
    // the embedder's window members: open / alert / print / postMessage … (turbo-test#208)
    run_js(
        scope,
        "globalThis.__ttInstallWindowMembers && globalThis.__ttInstallWindowMembers();",
    );
    // opt-in jsdom quirks (TURBO_JSDOM_QUIRKS=1, turbo-test#210): under environment jsdom,
    // getComputedStyle reports jsdom's cascaded declared values; off (the default) it stays Chrome's
    let quirks = std::env::var("TURBO_JSDOM_QUIRKS").is_ok_and(|v| v == "1" || v == "true");
    run_js(scope, &format!("globalThis.__ttJsdomQuirks = {quirks};"));
}

/// The DOM's jsdom-compatibility modes for the file's environment (independent of the media and
/// CSS motion switches): under jsdom and happy-dom — and the auto DOM, turbo-test's jsdom-parity
/// default — TouchEvent lists keep plain-object entries (`fireEvent.touchStart(el, { touches:
/// [{ clientX }] })`) and computed `text-decoration` is the declared shorthand (jest-dom's
/// `toHaveStyle({ textDecoration: 'line-through' })`), as both libraries do; the native
/// `turbo-dom` environment is Chrome's (branded `Touch` only, `line-through rgb(0, 0, 0)`).
fn set_environment_modes(scope: &mut v8::PinScope, entry: &Path) {
    use turbo_dom_browser_env::browser_env::{
        set_computed_style_mode, set_touch_event_mode, ComputedStyleMode, TouchEventMode,
    };
    let src = std::fs::read_to_string(entry).unwrap_or_default();
    let chrome = effective_file_environment(entry, &src).as_deref() == Some("turbo-dom");
    let (touch, style) = match chrome {
        true => (TouchEventMode::Chrome, ComputedStyleMode::Chrome),
        false => (TouchEventMode::Jsdom, ComputedStyleMode::Jsdom),
    };
    set_touch_event_mode(scope, touch);
    set_computed_style_mode(scope, style);
}

/// Transform a TS file to **ESM** JS using the PROJECT'S OWN TypeScript (`ts.transpileModule`),
/// lowering decorators + `emitDecoratorMetadata` with exact ts-jest parity. Unlike esbuild (no
/// metadata) and oxc 0.134 (emits `Object` for type-alias / nullable types), tsc resolves local
/// type aliases (`type Percentage = number` -> `Number`) so NestJS/Mongoose decorators get the
/// right `design:type`. Module syntax is kept as ESM so the caller's esbuild ESM->CJS pass gives
/// the same `var import_X = require(...)` shape the rest of the pipeline (vi.mock hoisting) needs.
/// Imports used only in type positions are first moved onto a namespace import (TypeScript's own
/// remedy for TS1272), so on the ESM graph an interface's metadata reads `ns.Iface` (undefined →
/// `Object`) instead of naming an export that doesn't exist.
/// Returns None if the project ships no `typescript` (caller falls back to oxc).
fn tsc_transform_esm(file: &Path, root: &Path) -> Option<String> {
    tsc_transform_with_kind(file, root, "esm")
}

/// CJS-first Jest backends need TypeScript's partial-export initialization for circular
/// decorator metadata. ESM graph callers retain ESNext and their live-binding TDZ semantics.
fn tsc_transform_with_kind(file: &Path, root: &Path, module_kind: &str) -> Option<String> {
    let src = read_app_source(file)?;
    tsc_transform_source_with_kind(file, root, module_kind, &src)
}

fn tsc_transform_source_with_kind(
    file: &Path,
    root: &Path,
    module_kind: &str,
    src: &str,
) -> Option<String> {
    let ts_dir = root.join("node_modules/typescript");
    if !ts_dir.join("package.json").is_file() {
        return None;
    }
    // Fast path: a persistent `node` worker that keeps `require("typescript")` loaded
    // across files. On any worker / protocol failure the caller falls through to the
    // one-shot `node -e <inline>` spawn below, so correctness never depends on it.
    if !configured_transform_compat() {
        if let Some(code) = crate::tsc_worker::transform(root, &ts_dir, file, module_kind, src) {
            if !code.trim().is_empty() {
                return Some(code);
            }
        }
    }
    // Small node program: transpile with the project's TS (no checker — same isolatedModules
    // semantics ts-jest uses), with the requested module kind + inlined helpers + decorator metadata.
    const SCRIPT: &str = r#"
const ts = require(process.argv[1]);
const fs = require('fs');
const file = process.argv[2];
const src = fs.readFileSync(0, 'utf8'); // the module's source (import.meta.glob expanded)
const isTsx = file.endsWith('.tsx');
const configFile = process.env.__TT_COMPAT_TSCONFIG || ts.findConfigFile(require('path').dirname(file), ts.sys.fileExists);
const parsedConfig = configFile && ts.getParsedCommandLineOfConfigFile(configFile, {}, { ...ts.sys, onUnRecoverableConfigFileDiagnostic() {} });
const projectOptions = parsedConfig && parsedConfig.options;
const commonjsNoInterop = projectOptions && projectOptions.module === ts.ModuleKind.CommonJS && projectOptions.esModuleInterop === false;
// isolatedModules + emitDecoratorMetadata: a value import of a name used only as a type (an
// interface) is kept for its `design:type` reference and then fails ESM linking (no such export).
// TypeScript's own remedy (TS1272) is a namespace import: `ns.Shape` reads as undefined -> Object.
// So import bindings referenced only in type positions are moved to a namespace import and their
// type references qualified with it. Names that are shadowed or used as values are left alone.
function nsTypeOnlyImports(text, savedEdits) {
  const sf = ts.createSourceFile(file, text, ts.ScriptTarget.Latest, true, isTsx ? ts.ScriptKind.TSX : ts.ScriptKind.TS);
  const binds = new Map();
  for (const st of sf.statements) {
    const ic = ts.isImportDeclaration(st) && st.importClause;
    if (!ic || ic.isTypeOnly) continue;
    const add = (local, imported, el) => binds.set(local.text, { st, el, imported, refs: [], ok: true });
    if (ic.name) add(ic.name, 'default', ic);
    if (ic.namedBindings && ts.isNamedImports(ic.namedBindings)) {
      for (const el of ic.namedBindings.elements) {
        const imp = el.propertyName || el.name;
        if (!el.isTypeOnly && ts.isIdentifier(imp)) add(el.name, imp.text, el);
      }
    }
  }
  if (!binds.size) return text;
  const declKinds = [ts.isVariableDeclaration, ts.isParameter, ts.isFunctionDeclaration, ts.isFunctionExpression,
    ts.isClassDeclaration, ts.isClassExpression, ts.isInterfaceDeclaration, ts.isTypeAliasDeclaration,
    ts.isEnumDeclaration, ts.isModuleDeclaration, ts.isTypeParameterDeclaration, ts.isBindingElement,
    ts.isImportEqualsDeclaration, ts.isNamespaceImport, ts.isImportSpecifier, ts.isImportClause];
  const typeUse = (id) => {
    for (let n = id, q = id.parent; q; n = q, q = q.parent) {
      if (ts.isTypeQueryNode(q) || ts.isComputedPropertyName(q)) return false;
      if (ts.isExpressionWithTypeArguments(q)) {
        const h = q.parent;
        return ts.isHeritageClause(h) && (h.token === ts.SyntaxKind.ImplementsKeyword || ts.isInterfaceDeclaration(h.parent));
      }
      if (ts.isTypeNode(q)) return true;
    }
    return false;
  };
  const visit = (node) => {
    const b = ts.isIdentifier(node) && binds.get(node.text);
    if (b) {
      const p = node.parent;
      if (p === b.el) { /* the import binding itself */ }
      else if (declKinds.some((k) => k(p)) && p.name === node) b.ok = false; // shadowed
      else if (ts.isExportSpecifier(p)) b.ok = false; // re-exported: needs the binding
      else if ((ts.isPropertyAccessExpression(p) && p.name === node) || (ts.isQualifiedName(p) && p.right === node)
        || (p.propertyName === node) || (p.name === node && !ts.isShorthandPropertyAssignment(p))
        || ts.isLabeledStatement(p) || ts.isBreakOrContinueStatement(p)) { /* a member name, not a reference */ }
      else if (typeUse(node)) b.refs.push(node);
      else b.ok = false; // a value reference
    }
    ts.forEachChild(node, visit);
  };
  visit(sf);
  const edits = [];
  const perDecl = new Map();
  for (const b of binds.values()) {
    if (!b.ok || !b.refs.length) continue;
    if (!perDecl.has(b.st)) perDecl.set(b.st, { ns: '__tt_ns' + perDecl.size, moved: new Set() });
    const d = perDecl.get(b.st);
    d.moved.add(b.el);
    for (const r of b.refs) edits.push([r.getStart(sf), r.end, d.ns + '.' + b.imported]);
  }
  for (const [st, d] of perDecl) {
    const ic = st.importClause;
    const nb = ic.namedBindings;
    const keepDefault = ic.name && !d.moved.has(ic);
    const keepNamed = nb && ts.isNamedImports(nb) ? nb.elements.filter((e) => !d.moved.has(e)) : [];
    const from = st.moduleSpecifier.getText(sf);
    const parts = [];
    if (keepDefault) parts.push(ic.name.text);
    if (nb && ts.isNamespaceImport(nb)) parts.push(nb.getText(sf));
    if (keepNamed.length) parts.push('{ ' + keepNamed.map((e) => e.getText(sf)).join(', ') + ' }');
    const clause = parts.length ? 'import ' + parts.join(', ') + ' from ' + from + '; ' : '';
    edits.push([st.getStart(sf), st.end, clause + 'import * as ' + d.ns + ' from ' + from + ';']);
  }
  edits.sort((a, b) => b[0] - a[0]);
  if (savedEdits) savedEdits.push(...edits);
  let out = text;
  for (const [s, e, r] of edits) out = out.slice(0, s) + r + out.slice(e);
  return out;
}
const mapped = process.env.__TT_TSC_COVERAGE === 'true';
const edits = mapped ? [] : undefined;
let input = src;
try { input = nsTypeOnlyImports(src, edits); } catch (e) {} // e.g. a typescript without the parser API
let dynamicName = '__ttDynamicNamespace';
while (input.includes(dynamicName)) dynamicName += '_';
let usesDynamicNamespace = false;
function preserveDynamicNamespaces(context) {
  const visit = (node) => {
    if (ts.isCallExpression(node) && node.expression.kind === ts.SyntaxKind.ImportKeyword) {
      usesDynamicNamespace = true;
      return ts.factory.createCallExpression(ts.factory.createIdentifier(dynamicName), undefined, node.arguments.map(arg => ts.visitNode(arg, visit)));
    }
    return ts.visitEachChild(node, visit, context);
  };
  return source => ts.visitNode(source, visit);
}
// Follow the project's tsconfig `target` + `useDefineForClassFields` (ts-jest 30 semantics,
// turbo-test#438). Defaults when unspecified: TypeScript's own rule — `useDefineForClassFields`
// is true iff target >= ES2022. An uninitialized class field is then preserved as an own
// undefined property (recovery.spec); for older targets it stays elided, as tsc has always done.
const projectTarget = projectOptions && projectOptions.target;
const effectiveTarget = projectTarget !== undefined && projectTarget !== null ? projectTarget : ts.ScriptTarget.ES2021;
const useDefineForClassFields = projectOptions && projectOptions.useDefineForClassFields !== undefined
  ? projectOptions.useDefineForClassFields
  : effectiveTarget >= ts.ScriptTarget.ES2022;
const reactCompat = process.env.TURBO_VITE_COMPAT === '1' ? JSON.parse(process.env.TURBO_REACT_OPTIONS || '{}') : {};
const out = ts.transpileModule(input, {
  transformers: { before: process.argv[3] === 'commonjs' && commonjsNoInterop ? [preserveDynamicNamespaces] : [] },
  fileName: file,
  compilerOptions: {
    module: process.argv[3] === 'commonjs' ? ts.ModuleKind.CommonJS : ts.ModuleKind.ESNext,
    target: effectiveTarget,
    experimentalDecorators: true,
    emitDecoratorMetadata: true,
    inlineSourceMap: process.env.__TT_TSC_COVERAGE === 'true',
    inlineSources: process.env.__TT_TSC_COVERAGE === 'true',
    esModuleInterop: !(process.argv[3] === 'commonjs' && commonjsNoInterop),
    importHelpers: false,
    isolatedModules: true,
    jsx: isTsx ? (reactCompat.jsxRuntime === 'classic' ? ts.JsxEmit.React : ts.JsxEmit.ReactJSX) : undefined,
    jsxImportSource: reactCompat.jsxImportSource,
    jsxFactory: reactCompat.jsxFactory,
    jsxFragmentFactory: reactCompat.jsxFragment,
    useDefineForClassFields,
  },
});
const dynamicHelper = usesDynamicNamespace ? '\nfunction '+dynamicName+'(spec) { return Promise.resolve().then(() => require(spec)); }\n' : '';
const code = mapped ? __ttComposeMetadataMap(out.outputText, file, src, input, edits) : out.outputText;
process.stdout.write(code + dynamicHelper);
"#;
    let script = format!("{}\n{SCRIPT}", include_str!("tsc_source_maps.js"));
    run_tsc_transpile(root, &ts_dir, file, &script, src, module_kind)
}

fn run_tsc_transpile(
    root: &Path,
    ts_dir: &Path,
    file: &Path,
    script: &str,
    src: &str,
    module_kind: &str,
) -> Option<String> {
    let out = spawn_tsc_stdin(root, ts_dir, file, script, src, module_kind)?;
    if !out.status.success() {
        return None;
    }
    let code = String::from_utf8(out.stdout).ok()?;
    if code.trim().is_empty() {
        return None;
    }
    Some(code)
}

fn spawn_tsc_stdin(
    root: &Path,
    ts_dir: &Path,
    file: &Path,
    script: &str,
    src: &str,
    module_kind: &str,
) -> Option<std::process::Output> {
    let mut child = std::process::Command::new("node")
        .current_dir(root)
        .env("__TT_TSC_COVERAGE", cjs_source_maps_enabled().to_string())
        .env(
            "__TT_COMPAT_TSCONFIG",
            crate::plugin_transforms::selected_tsconfig().unwrap_or_default(),
        )
        .args([
            "-e",
            script,
            &ts_dir.to_string_lossy(),
            &file.to_string_lossy(),
            module_kind,
        ])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .ok()?;
    {
        use std::io::Write;
        child.stdin.take()?.write_all(src.as_bytes()).ok()?;
    }
    child.wait_with_output().ok()
}

/// Convert JS module syntax ESM->CJS with esbuild (stdin), no bundling/resolution — imports stay
/// as `require(...)` and exports become `module.exports`/`exports.x`. Used as the second pass for
/// the oxc decorator-metadata output (which oxc leaves as ESM). The input is already plain JS
/// (TS/decorators lowered), so this is a pure format conversion.
fn esbuild_format_cjs(root: &Path, js: &str) -> Option<String> {
    use std::io::Write;
    let esbuild = esbuild_bin(root);
    let mut child = std::process::Command::new(&esbuild)
        .current_dir(root)
        .args([
            "--format=cjs",
            "--platform=node",
            "--loader=js",
            "--log-level=silent",
        ])
        .args(cjs_source_maps_enabled().then_some("--sourcemap=inline"))
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .ok()?;
    child.stdin.take()?.write_all(js.as_bytes()).ok()?;
    let out = child.wait_with_output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(postprocess_mr_cjs(String::from_utf8(out.stdout).ok()?))
}

/// Does the nearest tsconfig enable `emitDecoratorMetadata`? Cached per tsconfig path (the file
/// is read once per project). Used to decide whether decorator files need the oxc metadata path.
fn decorator_metadata_enabled(file: &Path) -> bool {
    if let Some(enabled) = crate::plugin_transforms::selected_metadata() {
        return enabled;
    }
    thread_local! {
        static CACHE: RefCell<HashMap<PathBuf, bool>> = RefCell::new(HashMap::new());
    }
    let Some(tc) = nearest_tsconfig(file.parent().unwrap_or(Path::new("."))) else {
        return false;
    };
    if let Some(v) = CACHE.with(|c| c.borrow().get(&tc).copied()) {
        return v;
    }
    // Strip `//` line comments before scanning so a commented mention doesn't false-positive.
    let on = std::fs::read_to_string(&tc)
        .map(|s| {
            let stripped: String = s
                .lines()
                .map(|l| l.split("//").next().unwrap_or(""))
                .collect::<Vec<_>>()
                .join("\n");
            let norm = stripped.replace(char::is_whitespace, "");
            norm.contains("\"emitDecoratorMetadata\":true")
        })
        .unwrap_or(false);
    CACHE.with(|c| c.borrow_mut().insert(tc, on));
    on
}

/// Detect decorators from syntax, including inline classes/members and spaced parameters.
fn file_has_decorator(src: &str) -> bool {
    if !src.contains('@') {
        return false;
    }
    parsed_decorator_presence(src, oxc_span::SourceType::ts())
        .or_else(|| parsed_decorator_presence(src, oxc_span::SourceType::tsx()))
        .unwrap_or(false)
}

fn parsed_decorator_presence(src: &str, source_type: oxc_span::SourceType) -> Option<bool> {
    use oxc_ast_visit::Visit;
    struct Probe(bool);
    impl<'a> Visit<'a> for Probe {
        fn visit_decorator(&mut self, _: &oxc_ast::ast::Decorator<'a>) {
            self.0 = true;
        }
    }
    let allocator = oxc_allocator::Allocator::default();
    let parsed = oxc_parser::Parser::new(&allocator, src, source_type)
        .with_options(oxc_parser::ParseOptions {
            allow_return_outside_function: true,
            ..Default::default()
        })
        .parse();
    if !parsed.errors.is_empty() {
        return None;
    }
    let mut probe = Probe(false);
    probe.visit_program(&parsed.program);
    Some(probe.0)
}

/// Native (oxc) counterpart of `esbuild_transform_cjs` for app files (P2a). Emits the same
/// esbuild-shaped, runner-friendly CJS via `esm_cjs::emit` (no esbuild subprocess, no
/// `postprocess_mr_cjs` — native output already has configurable getters + identity `__toESM`),
/// then applies the SAME vi.mock hoisting + shared-let rewrite as the esbuild path so mocks behave
/// identically. Content-cached under a distinct key. Returns `None` on any unhandled form → caller
/// falls back to esbuild.
fn native_transform_cjs(file: &Path) -> Option<String> {
    use std::hash::{Hash, Hasher};
    let raw = with_binder(file, read_app_source(file)?, true);
    let mut h = std::collections::hash_map::DefaultHasher::new();
    raw.hash(&mut h);
    file.extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .hash(&mut h);
    // v4: await_do_mocks_on_import; v5: import.meta (turbo-test#123); v6: `__toESM` is
    // runtime.js's `__ttToESM` (turbo-test#122)
    // v7: ES-module namespaces without `__esModule`, `export *` of the namespace (turbo-test#133)
    // v8: export getters take runtime.js's jest setter (writable namespace exports under jest)
    "native-cjs-v9-dynamic-import".hash(&mut h);
    ts_commonjs_no_interop(file).hash(&mut h);
    // Legacy-decorator lowering happens inside esm_cjs::emit when the project enables
    // experimentalDecorators/emitDecoratorMetadata AND this file uses a decorator. Without it the
    // native emitter leaves `@Decorator` syntax intact (→ "Unexpected token 'export'") or lowers
    // it with 2022-standard semantics (→ "Cannot access 'X' before initialization" TDZ). Key the
    // cache on this decision so a config/file change can't serve stale (mis-lowered) output.
    let legacy_decorators = decorator_metadata_enabled(file) && file_has_decorator(&raw);
    legacy_decorators.hash(&mut h);
    // coverage output carries an inline source map → key it separately so the no-map and with-map
    // forms never collide in the cache.
    crate::coverage::enabled().hash(&mut h);
    let cache = cache_dir().join(format!("ntv-{:016x}.cjs", h.finish()));
    if let Ok(c) = std::fs::read_to_string(&cache) {
        CACHE_HITS.fetch_add(1, Ordering::Relaxed);
        return Some(c);
    }
    CACHE_MISSES.fetch_add(1, Ordering::Relaxed);
    let emitted = crate::esm_cjs::emit_with(file, &raw, legacy_decorators)?;
    JEST_IMPORT_BEFORE_MOCK_CONST.with(|c| c.set(jest_import_before_const(&raw)));
    JEST_IMPORTS_BEFORE_MOCK_CONST.with(|c| *c.borrow_mut() = jest_imports_before_const(&raw));
    let mut code = hoist_mock_setup(&await_do_mocks_on_import(emitted));
    JEST_IMPORT_BEFORE_MOCK_CONST.with(|c| c.set(false));
    JEST_IMPORTS_BEFORE_MOCK_CONST.with(|c| c.borrow_mut().clear());
    let shared = shared_mock_lets(&raw);
    if !shared.is_empty() {
        code = rewrite_shared_lets(&code, &shared);
    }
    write_atomic(&cache, &code);
    Some(code)
}

/// `native_transform_cjs` for the test file under test locations (location.rs): the same code,
/// built uncached with the emitter's source map, whose lines follow the mock hoisting and the
/// shared-`let` prelude so the map stays aligned with the code that runs.
fn native_transform_cjs_located(file: &Path) -> Option<String> {
    let (code, segs, raw) = native_transform_cjs_mapped(file)?;
    crate::location::set_map(file, segs, &raw);
    Some(code)
}

/// `native_transform_cjs` with the map of its lines back to the source (and that source): the
/// test file's for test locations, another app module's while failure frames are printed.
/// The map of an app module's `native_transform_cjs` lines back to its source, for a failure
/// frame in it (`location::set_module_map_lazy`): the mapped transform emits the same code.
fn native_module_segments(file: &Path) -> Option<crate::location::Segments> {
    native_transform_cjs_mapped(file).map(|(_, segs, _)| segs)
}

#[cfg(test)]
thread_local! {
    /// Uncached mapped transforms on this thread (the gate in `runner_tests_a`).
    static MAPPED_TRANSFORMS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
fn native_transform_cjs_mapped(file: &Path) -> Option<(String, crate::location::Segments, String)> {
    #[cfg(test)]
    MAPPED_TRANSFORMS.with(|n| n.set(n.get() + 1));
    let raw = with_binder(file, read_app_source(file)?, true);
    let legacy_decorators = decorator_metadata_enabled(file) && file_has_decorator(&raw);
    let emitted = crate::esm_cjs::emit_mapped(file, &raw, legacy_decorators)?;
    let map = crate::coverage::inline_segments(&emitted)?;
    JEST_IMPORT_BEFORE_MOCK_CONST.with(|c| c.set(jest_import_before_const(&raw)));
    JEST_IMPORTS_BEFORE_MOCK_CONST.with(|c| *c.borrow_mut() = jest_imports_before_const(&raw));
    let (mut code, mut origins) = hoist_mock_setup_tracked(&await_do_mocks_on_import(emitted));
    JEST_IMPORT_BEFORE_MOCK_CONST.with(|c| c.set(false));
    JEST_IMPORTS_BEFORE_MOCK_CONST.with(|c| c.borrow_mut().clear());
    let shared = shared_mock_lets(&raw);
    if !shared.is_empty() {
        code = rewrite_shared_lets(&code, &shared);
        origins.insert(0, None);
    }
    let segs = origins
        .iter()
        .map(|o| o.and_then(|i| map.get(i).cloned()).unwrap_or_default())
        .collect();
    Some((code, segs, raw))
}

/// Native (oxc) counterpart of `esbuild_bundle_dep_cjs` for node_modules files (P2b). Instead of
/// bundling a package's relative files into one module (esbuild `--bundle --packages=external`),
/// transform the SINGLE file ESM→CJS via `esm_cjs::emit` and let the loader resolve its relative +
/// bare `require`s on demand — bare imports stay `require("react")` etc., so singletons resolve to
/// ONE instance via the require cache exactly like `--packages=external`. CJS/plain files pass
/// through unchanged (emit's no-module-syntax path). No vi.mock hoisting (deps don't mock). Cached.
/// Returns `None` on an unhandled form → caller falls back to the esbuild bundle.
type DependencyTransformFlights =
    std::sync::Mutex<HashMap<PathBuf, std::sync::Weak<std::sync::Mutex<()>>>>;

// Weak entries are pruned on each cold lookup, so completed keys do not accumulate.
// Held only around pure dependency transformation, never around module evaluation.
fn dependency_transform_flights() -> &'static DependencyTransformFlights {
    static FLIGHTS: std::sync::OnceLock<DependencyTransformFlights> = std::sync::OnceLock::new();
    FLIGHTS.get_or_init(Default::default)
}

fn dependency_transform_flight(cache: &Path) -> std::sync::Arc<std::sync::Mutex<()>> {
    let mut flights = dependency_transform_flights().lock().unwrap();
    flights.retain(|_, flight| flight.strong_count() > 0);
    if let Some(flight) = flights.get(cache).and_then(std::sync::Weak::upgrade) {
        return flight;
    }
    let flight = std::sync::Arc::new(std::sync::Mutex::new(()));
    flights.insert(cache.to_path_buf(), std::sync::Arc::downgrade(&flight));
    flight
}

#[cfg(test)]
type NativeDepRaceHook = (
    std::sync::Arc<std::sync::Barrier>,
    std::sync::Arc<std::sync::atomic::AtomicUsize>,
);
#[cfg(test)]
fn native_dep_race_hooks() -> &'static std::sync::Mutex<HashMap<PathBuf, NativeDepRaceHook>> {
    static HOOKS: std::sync::OnceLock<std::sync::Mutex<HashMap<PathBuf, NativeDepRaceHook>>> =
        std::sync::OnceLock::new();
    HOOKS.get_or_init(Default::default)
}
#[cfg(test)]
fn native_dep_race_probe(file: &Path) -> Option<std::sync::Arc<std::sync::atomic::AtomicUsize>> {
    let (barrier, count) = native_dep_race_hooks().lock().unwrap().get(file).cloned()?;
    barrier.wait();
    Some(count)
}

fn native_dep_cjs(file: &Path) -> Option<String> {
    use std::hash::{Hash, Hasher};
    let raw = std::fs::read_to_string(file).ok()?;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    raw.hash(&mut h);
    file.extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .hash(&mut h);
    // v4: import.meta (turbo-test#123); v5: `__toESM` is runtime.js's `__ttToESM` (turbo-test#122)
    // v6: package interop `__ttToESMDep`, Node's for a package Node runs as ES modules
    // (turbo-test#133)
    // v7: package ES modules marked "pkg" (turbo-test#159)
    // v8: each module's closure takes the bundle's helpers as parameters (turbo-test#230)
    // v9: sub-module registration for singleton identity (turbo-test#316)
    // v10: sub-modules registered through __ttRegBundled at definition (turbo-test#316)
    "native-dep-v10-bundle".hash(&mut h);
    // the bundle inlines the package's whole relative graph, not just this file: two installs
    // with the same entry file (user-event 14.6.1 / 14.6.8) differ inside, so the key names this
    // install (its path) and its package.json (turbo-test#213)
    file.hash(&mut h);
    if let Some(manifest) = file
        .ancestors()
        .skip(1)
        .map(|d| d.join("package.json"))
        .find(|p| p.is_file())
    {
        std::fs::read(&manifest).unwrap_or_default().hash(&mut h);
    }
    let node = is_esm_module(file);
    node.hash(&mut h);
    let cache = cache_dir().join(format!("ntvdep-{:016x}.cjs", h.finish()));
    if let Ok(c) = std::fs::read_to_string(&cache) {
        CACHE_HITS.fetch_add(1, Ordering::Relaxed);
        return Some(c);
    }
    #[cfg(test)]
    let race_count = native_dep_race_probe(file);
    let flight = dependency_transform_flight(&cache);
    let _guard = flight
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    // Another worker can publish while this worker waits. Failed transforms are not cached.
    if let Ok(code) = std::fs::read_to_string(&cache) {
        CACHE_HITS.fetch_add(1, Ordering::Relaxed);
        return Some(code);
    }
    CACHE_MISSES.fetch_add(1, Ordering::Relaxed);
    // Bundle the package's relative graph with lazy __commonJS init wrappers (circular-safe),
    // bare imports left external (shared via require cache). None → caller falls back to esbuild.
    #[cfg(test)]
    if let Some(count) = race_count {
        count.fetch_add(1, Ordering::Relaxed);
    }
    let code = dep_interop(crate::bundler::bundle(file)?, node);
    write_atomic(&cache, &code);
    Some(code)
}

/// Module-runner mode: transform a single APP module to CJS (no bundle) so imports become
/// live `require(...).name` property access (mutable → spyOn/vi.mock work), and post-process
/// esbuild's export getters to be CONFIGURABLE (so spyOn can redefine them). Cached.
fn esbuild_transform_cjs(file: &Path, prefer_metadata: bool) -> Option<String> {
    let root = project_root(file)?;
    // the test / setup file's factory-scope binder (turbo-test#205, #222), as native_transform_cjs
    let raw = with_binder(file, read_app_source(file)?, true);
    let use_meta = wants_decorator_metadata(file, prefer_metadata, &raw);
    let cov = cjs_source_maps_enabled();
    let cache = mr_cjs_cache_path(file, &root, &raw, use_meta, cov);
    let code = esbuild_transform_cjs_body(file, &root, &raw, use_meta, cov, &cache)?;
    // Under --coverage the entry test file takes the esbuild path (native is skipped) — its
    // transform's inline source map must still reach location.rs so failure frames in it map
    // back to the authored line:col, as the native-transform path does without --coverage
    // (turbo-test#444).
    maybe_register_cjs_map(file, &raw, &code);
    Some(code)
}

/// Dispatch the three transform routes `esbuild_transform_cjs` holds (cache hit, decorator-
/// metadata path, plain esbuild).
fn esbuild_transform_cjs_body(
    file: &Path,
    root: &Path,
    raw: &str,
    use_meta: bool,
    cov: bool,
    cache: &Path,
) -> Option<String> {
    if let Some(c) = read_cached_cjs(cache) {
        return Some(c);
    }
    if use_meta {
        if let Some(code) = esbuild_transform_cjs_meta(file, root, raw, cache) {
            return Some(code);
        }
        // fall through to the plain esbuild transform below (metadata-less, but loads)
    }
    esbuild_transform_cjs_plain(file, root, raw, cache, cov)
}

/// Keep opted-in configured transforms mapped for both entries and imported helpers.
fn maybe_register_cjs_map(file: &Path, raw: &str, code: &str) {
    if !cjs_source_maps_enabled() {
        return;
    }
    let entry = crate::location::is_entry(file);
    if !entry && !(configured_transform_compat() && crate::location::frames_enabled()) {
        return;
    }
    let Some(segments) = crate::coverage::inline_segments(code) else {
        return;
    };
    if entry {
        crate::location::set_map(file, segments, raw);
    } else {
        crate::location::set_module_map(file, segments, 1);
    }
}

fn wants_decorator_metadata(file: &Path, prefer_metadata: bool, raw: &str) -> bool {
    prefer_metadata && decorator_metadata_enabled(file) && file_has_decorator(raw)
}

fn esbuild_transform_cjs_plain(
    file: &Path,
    root: &Path,
    raw: &str,
    cache: &Path,
    cov: bool,
) -> Option<String> {
    let esbuild = esbuild_bin(root);
    let tsconfig = find_tsconfig_up_to(file, root);
    let code = esbuild_cjs_run(file, root, &esbuild, raw, cache, cov, tsconfig)?;
    let code = finalize_esbuild_cjs(code, file, raw);
    write_atomic(cache, &code);
    Some(code)
}

/// Fast-path cached CJS read: hit/miss counters, returns the content on a hit.
fn read_cached_cjs(cache: &Path) -> Option<String> {
    if let Ok(c) = std::fs::read_to_string(cache) {
        CACHE_HITS.fetch_add(1, Ordering::Relaxed);
        return Some(c);
    }
    CACHE_MISSES.fetch_add(1, Ordering::Relaxed);
    None
}

/// Post-process esbuild's CJS output (export ordering, finish_mr_cjs rewrites).
fn finalize_esbuild_cjs(code: String, file: &Path, raw: &str) -> String {
    let code = if ts_commonjs_no_interop(file) {
        crate::ts_cjs_interop::static_requires(code)
    } else {
        code
    };
    let code = postprocess_mr_cjs(code);
    // esbuild sorts the exports; vitest's namespace lists them in source order (turbo-test#141)
    let order = crate::transform::transform(file, raw)
        .ok()
        .and_then(|js| crate::esm_cjs::export_order(&js));
    let code = match order {
        Some(order) => source_order_exports(code, &order),
        None => code,
    };
    finish_mr_cjs(code, raw)
}

/// import.meta fill, do-mock await, vi.mock hoisting and shared mock lets on the module-runner CJS.
fn finish_mr_cjs(code: String, raw: &str) -> String {
    let mut code = await_do_mocks_on_import(fill_import_meta(code, None));
    // vitest-style vi.mock hoisting: move consumer requires below the vi.mock setup so the mock
    // is registered (immediately, in this module's scope) before the mocked module loads.
    JEST_IMPORT_BEFORE_MOCK_CONST.with(|c| c.set(jest_import_before_const(raw)));
    JEST_IMPORTS_BEFORE_MOCK_CONST.with(|c| *c.borrow_mut() = jest_imports_before_const(raw));
    code = hoist_mock_setup(&code);
    JEST_IMPORT_BEFORE_MOCK_CONST.with(|c| c.set(false));
    JEST_IMPORTS_BEFORE_MOCK_CONST.with(|c| c.borrow_mut().clear());
    // Module-`let`s that this file's vi.mock() factory closes over (writes from inside the mock,
    // read by the test) must be SHARED between the mock-prepass scope and this module's scope.
    // vitest shares them via one module scope; we can't (the factory runs in the prepass), so
    // route those lets through a shared global. Same rewrite is applied to the prepass factory.
    let shared = shared_mock_lets(raw);
    if !shared.is_empty() {
        code = rewrite_shared_lets(&code, &shared);
    }
    code
}

/// Cache path of `esbuild_transform_cjs`'s output for this source / transform flavour.
fn mr_cjs_cache_path(file: &Path, root: &Path, raw: &str, use_meta: bool, cov: bool) -> PathBuf {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    raw.hash(&mut h);
    file.extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .hash(&mut h);
    // v2: `import.meta` is filled in (fill_import_meta) instead of esbuild's empty object;
    // v3: import() waits for a pending async vi.doMock (await_do_mocks_on_import);
    // v4: import.meta.url is the percent-encoded file URL (turbo-test#87);
    // v5: import.meta is runtime.js __ttImportMeta (env, one object per module; turbo-test#123)
    // v6: `__toESM` is runtime.js's `__ttToESM`, `__toCommonJS` marks the module (turbo-test#122)
    // v7: `export *` re-exports the importer's namespace (turbo-test#133); exports in source
    // order (turbo-test#141)
    // v8: __reExport's __toESMStar calls globalThis.__ttToESM (turbo-test#165)
    // v9: export getters take runtime.js's jest setter (writable namespace exports under jest)
    "mr-cjs-static-policy-v11-dynamic-import".hash(&mut h);
    ts_commonjs_no_interop(file).hash(&mut h);
    // esbuild can't emit decorator metadata. By default we DON'T pay that cost — only when a
    // decorator file actually threw at load (Mongoose @Prop / Sequelize @Column read design:type
    // at class-definition) does the loader retry with `prefer_metadata`, routing it through the
    // project's TypeScript (ts.transpileModule, exact ts-jest parity) so the metadata is emitted.
    // Retry-on-failure keeps the common case on fast esbuild and never regresses files that load
    // fine without metadata. Keyed separately so the two transforms never collide in cache.
    use_meta.hash(&mut h);
    if use_meta {
        "ts-commonjs-dynamic-namespaces-v3".hash(&mut h);
        decorator_tsc_module_kind(file).hash(&mut h);
        root.join("node_modules/typescript/package.json")
            .is_file()
            .hash(&mut h);
    }
    // Coverage emits an inline source map (needed to remap V8 byte ranges → original lines), so
    // the output differs — key it separately. Only perturb the key when coverage is ON, so the
    // normal (no-map) cache keys are byte-identical to before → zero cache churn on default runs.
    if cov {
        "cov-inline-map-v2-original-metadata".hash(&mut h);
    }
    cache_dir().join(format!("mr-{:016x}.cjs", h.finish()))
}

/// Decorator metadata for the CJS loader. TypeScript's own CommonJS output preserves
/// partial exports in Jest backend cycles; ESM/vitest and the oxc fallback keep ESM lowering.
fn esbuild_transform_cjs_meta(file: &Path, root: &Path, raw: &str, cache: &Path) -> Option<String> {
    let cjs = decorator_cjs_via_tsc(file, root, raw)
        .or_else(|| decorator_cjs_via_oxc(file, root, raw))?;
    let code = finish_mr_cjs(postprocess_mr_cjs(cjs), raw);
    write_atomic(cache, &code);
    Some(code)
}

fn decorator_cjs_via_tsc(file: &Path, root: &Path, raw: &str) -> Option<String> {
    let kind = decorator_tsc_module_kind(file);
    let code = tsc_transform_source_with_kind(file, root, kind, raw)?;
    if kind == "commonjs" {
        Some(code)
    } else {
        esbuild_format_cjs(root, &code)
    }
}

pub(crate) fn ts_commonjs_no_interop(file: &Path) -> bool {
    if !matches!(
        file.extension().and_then(|ext| ext.to_str()),
        Some("ts" | "tsx" | "cts")
    ) || !cjs_first_project(file)
    {
        return false;
    }
    nearest_tsconfig(file.parent().unwrap_or(Path::new(".")))
        .is_some_and(|config| crate::ts_cjs_interop::enabled(&config))
}

fn decorator_tsc_module_kind(file: &Path) -> &'static str {
    if cjs_first_project(file) {
        "commonjs"
    } else {
        "esm"
    }
}

fn decorator_cjs_via_oxc(file: &Path, root: &Path, raw: &str) -> Option<String> {
    let esm = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if cjs_source_maps_enabled() {
            crate::transform::transform_decorators_with_metadata_mapped(file, raw)
        } else {
            crate::transform::transform_decorators_with_metadata(file, raw)
        }
    }))
    .ok()?
    .ok()?;
    esbuild_format_cjs(root, &esm)
}

/// Run esbuild's per-file CJS transform for `esbuild_transform_cjs`; its raw stdout.
fn esbuild_cjs_run(
    file: &Path,
    root: &Path,
    esbuild: &Path,
    raw: &str,
    cache: &Path,
    cov: bool,
    tsconfig: Option<PathBuf>,
) -> Option<String> {
    let (input, expanded) = esbuild_cjs_input(file, raw, cache)?;
    let mut cmd = build_esbuild_cjs_cmd(
        &input,
        file,
        root,
        esbuild,
        cov,
        tsconfig.as_ref(),
        expanded,
    );
    let out = cmd.stderr(std::process::Stdio::null()).output();
    if expanded {
        let _ = std::fs::remove_file(&input);
    }
    let out = out.ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8(out.stdout).ok()
}

/// Build the esbuild CJS-transform command (every flag + optional tsconfig).
fn build_esbuild_cjs_cmd(
    input: &Path,
    file: &Path,
    root: &Path,
    esbuild: &Path,
    cov: bool,
    tsconfig: Option<&PathBuf>,
    expanded: bool,
) -> std::process::Command {
    let mut cmd = std::process::Command::new(esbuild);
    cmd.current_dir(root).arg(input);
    if expanded {
        // as the stdin loader was: a .js / unknown-extension module may hold JSX
        let ext = file.extension().and_then(|e| e.to_str()).unwrap_or("js");
        if !matches!(ext, "ts" | "mts" | "cts" | "tsx" | "jsx") {
            cmd.arg(format!("--loader:.{ext}=jsx"));
        }
    }
    cmd.args([
        "--format=cjs",
        "--platform=browser",
        "--jsx=automatic",
        "--log-level=silent",
        "--define:process.env.NODE_ENV=globalThis.process.env.NODE_ENV",
    ]);
    crate::plugin_transforms::apply_react(&mut cmd);
    // Under --coverage: emit an inline source map so coverage.rs can map V8 byte ranges back to
    // the original .ts line. (No --sourcefile: that's stdin-only; with a file arg esbuild names
    // the source itself, which is fine — we attribute to the known file path directly.)
    if cov {
        cmd.args(["--sourcemap=inline", "--sources-content=false"]);
    }
    if let Some(tc) = tsconfig {
        cmd.arg(format!("--tsconfig={}", tc.display()));
    }
    cmd
}

/// Pick the input path for `esbuild_cjs_run`: a temp copy beside `cache` when the source has been
/// rewritten from the original (`expanded = true`), else the file itself.
fn esbuild_cjs_input(file: &Path, raw: &str, cache: &Path) -> Option<(PathBuf, bool)> {
    // A module whose source is not the file's (import.meta.glob expanded, turbo-test#130; the
    // binder appended) is transformed from a copy beside the cache entry, not from stdin: esbuild
    // rejects `--tsconfig` in stdin (transform) mode, so every such module failed the transform
    // in a project with a tsconfig.json (turbo-test#223). Same extension, same loader; the
    // appended binder is on a line of its own, so line numbers (coverage's map) do not move.
    let expanded = std::fs::read_to_string(file).ok().as_deref() != Some(raw);
    if !expanded {
        return Some((file.to_path_buf(), false));
    }
    let ext = file.extension().and_then(|e| e.to_str()).unwrap_or("js");
    // per process + call, so a parallel job transforming the same source never removes it
    let seq = ATOMIC_SEQ.fetch_add(1, Ordering::Relaxed);
    let copy = cache.with_extension(format!("src{}-{seq}.{ext}", std::process::id()));
    std::fs::write(&copy, raw).ok()?;
    Some((copy, true))
}

/// esbuild's `--format=cjs` turns `import.meta` into an empty object (`const import_meta = {};`,
/// one per source module), so `import.meta.url` read as undefined. Give it the module's own
/// import.meta instead, as vitest/Node do: runtime.js `__ttImportMeta(<path>)` (`url` — the
/// percent-encoded file URL the ESM-graph callback gives too — `filename`, `dirname` and vitest's
/// `env`, turbo-test#123). A per-file transform's module is the CJS wrapper's `__filename` at run
/// time (the transform cache is content-keyed, so the same source in two places shares one
/// output). In a dep bundle (`bundle_root`: esbuild's cwd) each module's code follows esbuild's
/// `// <path relative to the cwd>` comment, which names it. Replaced on the same line, so the
/// inline source map (coverage) keeps its line mapping.
fn fill_import_meta(code: String, bundle_root: Option<&Path>) -> String {
    if !code.contains("import_meta") {
        return code;
    }
    let mut out = String::with_capacity(code.len() + 96);
    let mut module: Option<String> = None;
    for line in code.split_inclusive('\n') {
        let body = line.trim_end_matches('\n');
        if let (Some(root), Some(rel)) = (bundle_root, body.strip_prefix("// ")) {
            let abs = root.join(rel);
            if abs.is_file() {
                module = Some(js_string_literal(&abs.to_string_lossy()));
            }
        }
        let decl = body
            .strip_prefix("const ")
            .or_else(|| body.strip_prefix("var "))
            .and_then(|r| r.strip_suffix(" = {};"))
            .filter(|n| {
                n.strip_prefix("import_meta")
                    .is_some_and(|d| d.bytes().all(|b| b.is_ascii_digit()))
            });
        match decl {
            Some(name) => {
                let kw = &body[..body.find(' ').unwrap_or(0)];
                let path = module.as_deref().unwrap_or("__filename");
                out.push_str(&format!("{kw} {name} = globalThis.__ttImportMeta({path});"));
                out.push_str(&line[body.len()..]);
            }
            None => out.push_str(line),
        }
    }
    out
}

/// Static require declarations generated by esbuild or TypeScript. Their binding can be
/// re-fetched after a mock registration; user expressions with nested requires stay untouched.
fn mock_require_declaration(line: &str) -> Option<(&str, &str)> {
    static_require_declaration(line).filter(|(name, rhs)| generated_import_binding(name, rhs))
}

/// A `var` / `const` / `let` declaration binding one identifier to a static require expression
/// (`mock_require_rhs`, after any blank padding).
fn static_require_declaration(line: &str) -> Option<(&str, &str)> {
    let declaration = line
        .strip_prefix("var ")
        .or_else(|| line.strip_prefix("const "))
        .or_else(|| line.strip_prefix("let "))?;
    let (name, rhs) = declaration.split_once(" = ")?;
    (js_identifier(name) && mock_require_rhs(rhs.trim_start())).then_some((name, rhs))
}

fn js_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_alphabetic() || c == '_' || c == '$')
        && chars.all(|c| c.is_alphanumeric() || c == '_' || c == '$')
}

/// A generated import binding: esbuild's `import_x` / TypeScript's `x_1`, or a namespace import
/// esbuild names after its local name (`import * as fs from 'fs'`), bound to an interop wrapper
/// (`var fs = __toESM(require("fs"))`) or to the blank-padded require left where
/// `ts_cjs_interop::static_requires` stripped that wrapper (`var fs =         require("fs") ;`).
/// It must be re-bound to the mock like the others (turbo-test#405).
fn generated_import_binding(name: &str, rhs: &str) -> bool {
    rhs.starts_with("__") || rhs.starts_with(' ') || generated_import_name(name)
}

/// A require declaration `hoist_mock_setup` moves or re-binds: a generated import binding, or a
/// `var x = require("spec")` of a spec this file mocks, whatever its name (the TypeScript CommonJS
/// emit of `import * as fs from 'fs'` without esModuleInterop is `var fs = require("fs")`). jest
/// and vitest hoist their mocks above every import, so such a binding is the mock (#405).
fn hoistable_require(line: &str, mocked: &[String]) -> bool {
    mock_require_declaration(line).is_some()
        || (line.starts_with("var ")
            && static_require_declaration(line).is_some()
            && extract_require_spec(line).is_some_and(|spec| mocked.contains(&spec)))
}

/// esbuild's `import_x` or TypeScript's `x_1` binding name.
fn generated_import_name(name: &str) -> bool {
    name.starts_with("import_")
        || name.rsplit_once('_').is_some_and(|(_, suffix)| {
            !suffix.is_empty() && suffix.bytes().all(|byte| byte.is_ascii_digit())
        })
}

fn mock_require_rhs(rhs: &str) -> bool {
    static IMPORT: std::sync::OnceLock<fancy_regex::Regex> = std::sync::OnceLock::new();
    IMPORT
        .get_or_init(|| {
            let path = r#"(?:"(?:[^"\\\r\n]|\\.)*"|'(?:[^'\\\r\n]|\\.)*')"#;
            let require = format!(r"require\(\s*{path}\s*\)");
            fancy_regex::Regex::new(&format!(
                r"^(?:{require}|__(?:importDefault|importStar)\({require}\)|__toESM\({require}(?:,\s*1)?\))\s*;?\s*$"
            ))
            .expect("static import expression regex")
        })
        .is_match(rhs)
        .unwrap_or(false)
}

/// Keep the same number of lines for tracked source locations. Mutable import temporaries
/// permit the existing post-registration rebind on TypeScript's const/let import declarations.
fn mutable_mock_import(line: &str) -> Option<(&str, &str)> {
    if line.starts_with("const ") || line.starts_with("let ") {
        mock_require_declaration(line)
    } else {
        None
    }
}

fn normalize_mock_require_declarations(code: &str) -> std::borrow::Cow<'_, str> {
    if !code.lines().any(|line| mutable_mock_import(line).is_some()) {
        return std::borrow::Cow::Borrowed(code);
    }
    let mut normalized = String::with_capacity(code.len());
    for line in code.split_inclusive('\n') {
        let body = line.strip_suffix('\n').unwrap_or(line);
        match mutable_mock_import(body) {
            Some((name, rhs)) => {
                normalized.push_str("var ");
                normalized.push_str(name);
                normalized.push_str(" = ");
                normalized.push_str(rhs);
                if line.ends_with('\n') {
                    normalized.push('\n');
                }
            }
            None => normalized.push_str(line),
        }
    }
    std::borrow::Cow::Owned(normalized)
}

/// vitest-style vi.mock hoisting on esbuild CJS output: esbuild emits all `require(...)` at the
/// top, then the body (module decls + vi.mock + tests). A vi.mock must be registered before the
/// mocked module loads, so we move the requires NOT referenced by the mock-setup region (the
/// "consumers" — incl. the modules being mocked) to AFTER that region. The setup's own decls run
/// in-module-scope, so the factory shares the test's bindings (push, mockUseAuthInfo, etc.).
fn hoist_mock_setup(code: &str) -> String {
    hoist_mock_setup_tracked(code).0
}

/// `hoist_mock_setup`, also returning for each output line the input line it came from (`None` for
/// a line it wrote: a mocked require's re-bind). The test file's scope binder then moves up to
/// the hoisted setup (`mock_scope::relocate_binder`, turbo-test#429); no line moves.
fn hoist_mock_setup_tracked(code: &str) -> (String, Vec<Option<usize>>) {
    let (hoisted, origins) = hoist_mock_lines(code);
    match crate::mock_scope::relocate_binder(&hoisted) {
        Some(bound) => (bound, origins),
        None => (hoisted, origins),
    }
}

/// `hoist_mock_setup_tracked`'s hoisting.
fn hoist_mock_lines(code: &str) -> (String, Vec<Option<usize>>) {
    let unchanged = || {
        (
            code.to_string(),
            (0..code.split('\n').count()).map(Some).collect(),
        )
    };
    if !code.contains(".mock(") {
        return unchanged();
    }
    let normalized = normalize_mock_require_declarations(code);
    let lines: Vec<&str> = normalized.lines().collect();
    let mocked = collect_mocked_specs(&lines);
    let is_req = |l: &str| hoistable_require(l, &mocked);
    // contiguous require block: from the first hoistable require, over the hoistable ones and the
    // other static require declarations between them (those stay before the mocks, unbound)
    let Some(req_start) = lines.iter().position(|l| is_req(l)) else {
        return unchanged();
    };
    let in_block = |l: &str| is_req(l) || static_require_declaration(l).is_some();
    let mut req_end = req_start;
    while req_end + 1 < lines.len() && in_block(lines[req_end + 1]) {
        req_end += 1;
    }
    // end of the last top-level `.mock(` statement (balance parens from the call to its close + ;)
    // (`code` contains ".mock(" and that needle has no newline, so some line always matches; the
    // 0 default would hit the `<= req_end` early return below anyway.)
    let last_mock = lines
        .iter()
        .rposition(|l| l.contains(".mock("))
        .unwrap_or(0);
    if last_mock <= req_end {
        return unchanged();
    }
    let region_end = mock_stmt_end(&lines, last_mock);
    let setup = &lines[req_end + 1..=region_end];
    // Split the setup region into: pre-mock decls (factory-referenced vars declared BEFORE the
    // first vi.mock — must stay before, the factory closes over them), the vi.mock statements
    // themselves, and post-mock decls (e.g. `const x = vi.mocked(import_y.z)` interleaved with /
    // after the mocks — must run AFTER the requires are re-bound to the mocks). esbuild emits
    // factory-dep decls before the first mock and capture decls after, so split at the 1st mock.
    let first_mock_rel = setup.iter().position(|l| l.contains(".mock(")).unwrap_or(0);
    let pre_setup: Vec<&str> = setup[..first_mock_rel].to_vec();
    // walk the tail, separating full `.mock(...)` statements from interleaved decls
    let (mock_stmts, post_decls) = split_mock_stmts(&setup[first_mock_rel..]);
    // Jest preserves the file's source order of requires vs declarations when it hoists mocks:
    // `babel-plugin-jest-hoist` moves `jest.mock(...)` to the top but leaves everything else in
    // place. Esbuild's CJS transform reorders every `import` into a `require` at the top of the
    // file, so when turbo-test's `.mock(` hoist runs under jest AND the raw file opens with an
    // import ahead of the top-level `const/let/var` the mock factory closes over, we skip the
    // "move consumer requires below the mocks" workaround so that same shape fails with the
    // TDZ real Jest 30 reports: `Cannot access 'mockX' before initialization` (turbo-test#445).
    let reqs = &lines[req_start..=req_end];
    let region = HoistRegion {
        lines: &lines,
        req_start,
        reqs,
        setup,
        pre_setup: &pre_setup,
        mock_stmts: &mock_stmts,
        post_decls: &post_decls,
        region_end,
    };
    if jest_hoist_mode() {
        return hoist_mock_lines_jest(&region);
    }
    hoist_mock_lines_vitest(&region, &is_req)
}

/// The slices `hoist_mock_lines` passes to either reorder path, grouped so the helpers keep a
/// reasonable arity: the full CJS `lines`, the require block (`reqs`, `req_start`) and the
/// mock-setup region split into its parts (`setup`, `pre_setup`, `mock_stmts`, `post_decls`).
struct HoistRegion<'a, 'b> {
    lines: &'b [&'a str],
    req_start: usize,
    reqs: &'b [&'a str],
    setup: &'b [&'a str],
    pre_setup: &'b [&'a str],
    mock_stmts: &'b [&'a str],
    post_decls: &'b [&'a str],
    region_end: usize,
}

/// `hoist_mock_lines`'s vitest-style reorder: a factory can close over its own module scope, so
/// pre-mock decls move ABOVE the mocks and requires NOT referenced by the setup become consumers
/// (loaded AFTER the mocks register) — the registration is in place before the mocked module's
/// consumer require runs, so a test file's own `vi.mock` placed below the tests still intercepts.
fn hoist_mock_lines_vitest(
    region: &HoistRegion<'_, '_>,
    is_req: &dyn Fn(&str) -> bool,
) -> (String, Vec<Option<usize>>) {
    let HoistRegion {
        lines,
        req_start,
        reqs,
        setup,
        pre_setup,
        mock_stmts,
        post_decls,
        region_end,
    } = *region;
    // A require stays BEFORE the vi.mocks if its value is needed at LOAD time — by a mock factory
    // or by top-level code (e.g. `class X extends React.Component`). A require used only inside
    // test/hook callbacks runs later, so it can be a consumer that loads AFTER the mocks (this is
    // what makes `vi.mock` placed below the tests still intercept). We test references against the
    // setup region with test-callback bodies stripped, plus the factory bodies explicitly.
    let setup_text_full = setup.join("\n");
    let setup_text = format!(
        "{}\n{}",
        strip_test_blocks(&setup_text_full),
        mock_stmts.join("\n")
    );
    let (needed, consumers) = partition_requires(reqs, &setup_text, is_req);
    let hoistable: Vec<&str> = reqs.iter().copied().filter(|l| is_req(l)).collect();
    let rebinds = mocked_require_rebinds(setup, &hoistable);
    let mut out = Vec::with_capacity(lines.len() + rebinds.len());
    out.extend_from_slice(&lines[..req_start]);
    out.extend(needed);
    // factory-dep decls, then the vi.mock calls, then re-bind mocked requires, then the capture
    // decls (vi.mocked) which now read the mock, then consumer requires, then the body.
    out.extend_from_slice(pre_setup);
    out.extend_from_slice(mock_stmts);
    for r in &rebinds {
        out.push(r.as_str());
    }
    out.extend_from_slice(post_decls);
    out.extend(consumers);
    if region_end + 1 < lines.len() {
        out.extend_from_slice(&lines[region_end + 1..]);
    }
    hoist_origins(lines, &out)
}

/// `(output source, origin line indices)` where each origin is the input line a slice is from.
fn hoist_origins<'a>(lines: &[&'a str], out: &[&'a str]) -> (String, Vec<Option<usize>>) {
    let index: HashMap<usize, usize> = lines
        .iter()
        .enumerate()
        .map(|(i, l)| (l.as_ptr() as usize, i))
        .collect();
    let origins = out
        .iter()
        .map(|l| index.get(&(l.as_ptr() as usize)).copied())
        .collect();
    (out.join("\n"), origins)
}

/// Whether a top-level source line that is NOT a blank or comment: `trim_start`ed line.
fn is_meaningful_src_line(t: &str) -> bool {
    !t.is_empty() && !t.starts_with("//") && !t.starts_with("/*") && !t.starts_with('*')
}

/// A trimmed line that opens a top-level `import` statement (bare `import` or `import*`).
fn opens_import(t: &str) -> bool {
    t.starts_with("import ") || t.starts_with("import{") || t.starts_with("import*")
}

/// A trimmed line that opens a top-level `const`/`let`/`var` declaration.
fn opens_declaration(t: &str) -> bool {
    t.starts_with("const ") || t.starts_with("let ") || t.starts_with("var ")
}

/// Whether the raw source opens with a top-level `import` ahead of any top-level
/// `const/let/var` declaration: in that shape `babel-plugin-jest-hoist` moves `jest.mock(...)`
/// above the import, so a factory that closes over a mock-prefixed const reads it in its
/// temporal dead zone when the hoisted require loads (turbo-test#445). A cheap textual check
/// over trimmed lines — comments and blank lines are skipped, string literals that happen to
/// start with `import ` are not top-level statements, AND a `const` inside a block scope (an
/// arrow callback, a class body, a function body) is skipped by tracking balanced brace /
/// paren / bracket depth across lines (turbo-test#454).
pub(crate) fn jest_import_before_const(raw: &str) -> bool {
    // The Jest TDZ shape requires BOTH a top-level `import` AND a later top-level
    // `const/let/var` that a `jest.mock(...)` factory closes over. A file whose top-level
    // declarations are only `import`s (the auto-generated mock prepass under
    // node_modules/.turbo-test-prepass is exactly that shape: imports + a vi.mock call,
    // no mock-prefixed const) carries no TDZ risk and must stay on the vitest-style hoist
    // or its own `var import_vitest = require(...)` would be moved below the vi.mock call.
    let mut seen_import = false;
    let mut depth = 0i32;
    for line in raw
        .lines()
        .map(|l| l.trim_start())
        .filter(|t| is_meaningful_src_line(t))
    {
        if depth == 0 {
            if opens_import(line) {
                seen_import = true;
            } else if opens_declaration(line) {
                return seen_import;
            }
        }
        update_source_depth(line, &mut depth);
    }
    false
}

/// Module specs of top-level `import` statements that appear BEFORE the first top-level
/// `const/let/var` in the raw source. The jest-flavored hoist uses these to restore ts-jest's
/// source order: esbuild moves every ES import to the top of the CJS output, but ts-jest keeps
/// imports in their authored position, so a `jest.mock(...)` whose factory closes over a
/// mock-prefixed const TDZs on an import authored BEFORE the const (turbo-test#445) and runs
/// fine for one authored AFTER (turbo-test#429, flux-apis's partner-legal-policy.service.spec).
/// A textual walk over trimmed lines — a line that opens an import carries its first string
/// literal as the module spec; a multi-line `import { a, b } from '…';` is covered by scanning
/// forward until the terminating `;` for the first string literal that follows.
pub(crate) fn jest_imports_before_const(raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut lines = raw
        .lines()
        .map(|l| l.trim_start())
        .filter(|t| is_meaningful_src_line(t));
    while let Some(line) = lines.next() {
        if depth == 0 {
            if opens_import(line) {
                if let Some(spec) = extract_import_spec(line, &mut lines) {
                    out.push(spec);
                }
                update_source_depth(line, &mut depth);
                continue;
            } else if opens_declaration(line) {
                break;
            }
        }
        update_source_depth(line, &mut depth);
    }
    out
}

/// Adjust `depth` by the balanced brackets `(`, `[`, `{` on this line, with a lightweight
/// string / comment lexer that ignores brackets inside `"…"`, `'…'`, `` `…` ``, line comments
/// and block comments that both open and close on the same line. Multiline template literals
/// and multiline block comments that cross lines may mis-count — the top-level hoist detector
/// uses this to tell a file-scope `const` from one buried inside a callback or class body
/// (turbo-test#454); occasional misclassification is better than the old naive scan.
fn update_source_depth(line: &str, depth: &mut i32) {
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if let Some(end) = comment_or_string_end(bytes, i) {
            i = end;
            continue;
        }
        match bytes[i] {
            b'{' | b'(' | b'[' => *depth += 1,
            b'}' | b')' | b']' => *depth -= 1,
            _ => {}
        }
        i += 1;
    }
}

/// The module spec of an `import` statement opened by `first` — its first string literal, or
/// the first string literal of a continuation line until `;` closes the statement.
fn extract_import_spec<'a>(
    first: &'a str,
    rest: &mut impl Iterator<Item = &'a str>,
) -> Option<String> {
    if let Some(spec) = extract_first_string_literal(first) {
        return Some(spec);
    }
    if first.contains(';') {
        return None;
    }
    for line in rest {
        if let Some(spec) = extract_first_string_literal(line) {
            return Some(spec);
        }
        if line.contains(';') {
            return None;
        }
    }
    None
}

/// Whether to switch `hoist_mock_lines` to its jest branch: a jest-governed file whose raw
/// source opens with a top-level import (set per-file by the callers).
fn jest_hoist_mode() -> bool {
    JEST_PROJECT.with(|c| c.get()) && JEST_IMPORT_BEFORE_MOCK_CONST.with(|c| c.get())
}

/// `hoist_mock_lines` for a jest project: `jest.mock(...)` goes right before the first
/// require, the rest (requires, pre-mock decls, post-mock decls, body) keeps its source order.
/// Matches `babel-plugin-jest-hoist`, which moves `jest.mock` to the top and nothing else.
fn hoist_mock_lines_jest(region: &HoistRegion<'_, '_>) -> (String, Vec<Option<usize>>) {
    let HoistRegion {
        lines,
        req_start,
        reqs,
        pre_setup,
        mock_stmts,
        post_decls,
        region_end,
        ..
    } = *region;
    // Esbuild hoists every ES import to the top of the CJS output; ts-jest keeps imports in
    // their authored position. To match ts-jest's source order (so #429's `./service` import —
    // authored AFTER the mock-prefixed const — runs after the const initialises, while #445's
    // `./decorating` import — authored BEFORE the const — still TDZs), split the require block
    // by spec: a require whose module was imported BEFORE the first top-level declaration in
    // the raw source goes above the pre-mock decls; one that was imported after goes below.
    // Non-hoistable requires (user-written `const x = require('…')` lines esbuild left in
    // place, including ones whose specs are not ES imports) default to BEFORE, matching the
    // esbuild-emitted order.
    let before_specs = JEST_IMPORTS_BEFORE_MOCK_CONST.with(|c| c.borrow().clone());
    let (reqs_before, reqs_after): (Vec<&str>, Vec<&str>) = reqs.iter().copied().partition(|l| {
        extract_require_spec(l).is_none_or(|spec| before_specs.iter().any(|s| s == &spec))
    });
    let mut out: Vec<&str> = Vec::with_capacity(lines.len());
    out.extend_from_slice(&lines[..req_start]);
    out.extend_from_slice(mock_stmts);
    out.extend_from_slice(&reqs_before);
    out.extend_from_slice(pre_setup);
    out.extend_from_slice(&reqs_after);
    out.extend_from_slice(post_decls);
    if region_end + 1 < lines.len() {
        out.extend_from_slice(&lines[region_end + 1..]);
    }
    hoist_origins(lines, &out)
}

/// Track `(` / `)` nesting over `line`: `started` once a `(` is seen.
fn track_parens(line: &str, depth: &mut i32, started: &mut bool) {
    for ch in line.chars() {
        match ch {
            '(' => {
                *depth += 1;
                *started = true;
            }
            ')' => *depth -= 1,
            _ => {}
        }
    }
}

/// The line on which the statement opening at `from` closes its parens (`from` if none open).
fn mock_stmt_end(lines: &[&str], from: usize) -> usize {
    let mut depth = 0i32;
    let mut started = false;
    for (i, l) in lines.iter().enumerate().skip(from) {
        track_parens(l, &mut depth, &mut started);
        if started && depth <= 0 {
            return i;
        }
    }
    from
}

/// Split the mock-setup tail into its full `.mock(...)` statements and the interleaved decls.
fn split_mock_stmts<'a>(tail: &[&'a str]) -> (Vec<&'a str>, Vec<&'a str>) {
    let mut mock_stmts: Vec<&str> = Vec::new();
    let mut post_decls: Vec<&str> = Vec::new();
    let mut k = 0usize;
    while k < tail.len() {
        if tail[k].contains(".mock(") {
            let mut depth = 0i32;
            let mut started = false;
            let start = k;
            while k < tail.len() {
                track_parens(tail[k], &mut depth, &mut started);
                k += 1;
                if started && depth <= 0 {
                    break;
                }
            }
            mock_stmts.extend_from_slice(&tail[start..k]);
        } else {
            post_decls.push(tail[k]);
            k += 1;
        }
    }
    (mock_stmts, post_decls)
}

/// Requires whose binding the setup text references (needed before the mocks) vs consumers. A
/// require `hoistable` rejects is never moved: it stays before the mocks.
fn partition_requires<'a>(
    reqs: &[&'a str],
    setup_text: &str,
    hoistable: &dyn Fn(&str) -> bool,
) -> (Vec<&'a str>, Vec<&'a str>) {
    let mut needed = Vec::new();
    let mut consumers = Vec::new();
    for &l in reqs {
        // var import_NAME = ...
        let name = l.strip_prefix("var ").unwrap_or(l);
        let name: String = name
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '$')
            .collect();
        if !hoistable(l) || (!name.is_empty() && contains_word(setup_text, &name)) {
            needed.push(l);
        } else {
            consumers.push(l);
        }
    }
    (needed, consumers)
}

/// Re-bind lines (`import_X = <rhs>;`) for the requires of specifiers mocked in `setup`.
fn mocked_require_rebinds(setup: &[&str], reqs: &[&str]) -> Vec<String> {
    // Specifiers that are vi.mock()'d in this file. A require of a mocked spec that we kept
    // BEFORE the vi.mock (because a later `const x = vi.mocked(import_y.z)` references it) loaded
    // the REAL module; after registration we must re-bind it to the mock so the test's reference
    // matches what consumers get. (Re-running `require` returns the registered mock from cache.)
    let mocked_specs = collect_mocked_specs(setup);
    if mocked_specs.is_empty() {
        return Vec::new();
    }
    reqs.iter()
        .filter_map(|&l| {
            let spec = extract_require_spec(l)?;
            // `var import_X = <rhs>;` -> `import_X = <rhs>;` (re-fetch -> mock)
            mocked_specs
                .iter()
                .any(|m| m == &spec)
                .then(|| l.replacen("var ", "", 1))
        })
        .collect()
}

fn collect_mocked_specs(setup: &[&str]) -> Vec<String> {
    let mut specs: Vec<String> = Vec::new();
    for &l in setup {
        let Some(p) = l.find(".mock(") else { continue };
        if let Some(spec) = extract_first_string_literal(&l[p + 6..]) {
            specs.push(spec);
        }
    }
    specs
}

/// The value of the first string literal (`"..."`, `'...'` or `` `...` ``) in `s`, escape
/// sequences decoded (an unterminated one runs to the end of `s`).
fn extract_first_string_literal(s: &str) -> Option<String> {
    let at = s.find(['"', '\'', '`'])?;
    Some(js_string_literal_at(&s[at..])?.0)
}

/// The JS string literal `s` starts with (`"..."`, `'...'`, or a template literal, read
/// verbatim apart from its escapes): its value with the escape sequences decoded (`\"`, `\\`,
/// `\n`, `\x41`, `\u0041`, `\u{1F600}`, line continuations; any other escaped character stands for
/// itself), and its length in bytes through the closing quote, None when unterminated. None
/// when `s` does not start with a quote.
fn js_string_literal_at(s: &str) -> Option<(String, Option<usize>)> {
    let quote = s.chars().next().filter(|c| matches!(c, '"' | '\'' | '`'))?;
    let mut out = String::new();
    let mut i = 1;
    while let Some(c) = s[i..].chars().next() {
        i += c.len_utf8();
        if c == quote {
            return Some((out, Some(i)));
        }
        if c != '\\' {
            out.push(c);
            continue;
        }
        let Some(e) = s[i..].chars().next() else {
            break;
        };
        i += e.len_utf8();
        // \xHH, \uHHHH, \u{H...}: the code point (a malformed one stands for its letter)
        let hex = |digits: &str| {
            let valid = !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_hexdigit());
            valid
                .then(|| u32::from_str_radix(digits, 16).ok())
                .flatten()
                .and_then(char::from_u32)
        };
        let escaped = match e {
            'n' => Some('\n'),
            't' => Some('\t'),
            'r' => Some('\r'),
            'b' => Some('\u{8}'),
            'f' => Some('\u{c}'),
            'v' => Some('\u{b}'),
            '0' => Some('\0'),
            'x' => s.get(i..i + 2).and_then(hex).inspect(|_| i += 2),
            'u' if s[i..].starts_with('{') => s[i + 1..].find('}').and_then(|n| {
                let c = hex(&s[i + 1..i + 1 + n]);
                c.inspect(|_| i += n + 2)
            }),
            'u' => s.get(i..i + 4).and_then(hex).inspect(|_| i += 4),
            // a line continuation stands for nothing (\r\n is one line terminator)
            '\r' => {
                i += usize::from(s[i..].starts_with('\n'));
                None
            }
            '\n' | '\u{2028}' | '\u{2029}' => None,
            _ => Some(e),
        };
        match escaped {
            Some(c) => out.push(c),
            None if matches!(e, 'x' | 'u') => out.push(e),
            None => {}
        }
    }
    Some((out, None))
}

/// From `var import_X = require("SPEC");` or `... = __toESM(require("SPEC"), 1);` -> "SPEC".
fn extract_require_spec(line: &str) -> Option<String> {
    let p = line.find("require(")?;
    extract_first_string_literal(&line[p + 8..])
}

/// Module-level `let`/`var` names a vi.mock() factory in this source references (so they must be
/// shared between the factory's prepass scope and the module's own scope).
fn shared_mock_lets(src: &str) -> Vec<String> {
    let mocks = extract_mocks(src);
    if mocks.is_empty() {
        return Vec::new();
    }
    let factories: String = mocks
        .iter()
        .map(|(_, f)| f.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let mut out = Vec::new();
    for line in src.lines() {
        let Some((rest, is_const)) = decl_rest(line.trim_start()) else {
            continue;
        };
        if let Some(name) = shared_let_name(src, &factories, rest, is_const, &out) {
            out.push(name);
        }
    }
    out
}

/// If `t` starts with `let `/`var `/`const `, return (rest, is_const).
fn decl_rest(t: &str) -> Option<(&str, bool)> {
    if let Some(r) = t.strip_prefix("let ") {
        return Some((r, false));
    }
    if let Some(r) = t.strip_prefix("var ") {
        return Some((r, false));
    }
    t.strip_prefix("const ").map(|r| (r, true))
}

/// The declared name of a `let`/`var`/`const` (`rest` after the keyword) when the mock
/// factories share it with the module (and it isn't already in `seen`).
fn shared_let_name(
    src: &str,
    factories: &str,
    rest: &str,
    is_const: bool,
    seen: &[String],
) -> Option<String> {
    let name: String = rest
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '$')
        .collect();
    if name.is_empty() || seen.contains(&name) {
        return None;
    }
    let shareable = if is_const {
        const_name_shareable(&name, rest, factories)
    } else {
        let_name_shareable(&name, src, factories)
    };
    // Skip if the name is used in object-literal shorthand (`{ name }`) — word-replacing
    // it to `globalThis.__ms.name` there is invalid JS (would break the whole file).
    (shareable && !used_in_shorthand(src, &name)).then_some(name)
}

/// `const` can't be reassigned → only an ARRAY accumulator (`= []`) the factory
/// mutates/reads. Arrays (`.push`) are rarely used in object shorthand/keys, so
/// word-replacing them is safe; objects/values are NOT (`{ x }`, `x:` would break).
/// `rest` is the text after `const`. `len>=12`: only long unique names; short ones (or mock
/// fns used in shorthand/strings) risk corrupting other code.
fn const_name_shareable(name: &str, rest: &str, factories: &str) -> bool {
    let is_array =
        rest.contains("= []") || rest.contains("= [\n") || rest.trim_end().ends_with("= [");
    name.len() >= 12 && is_array && contains_word(factories, name)
}

/// `let`/`var`: share when the factory REFERENCES the binding and it's assigned somewhere —
/// either by the factory itself (the capture pattern) or by the test bodies (the factory
/// closes over a mutable `let` that beforeEach/it reassign). `assigns_word(src)` covers both
/// directions (src includes the factory); `contains_word(factories)` keeps it to bindings
/// the factory actually uses.
fn let_name_shareable(name: &str, src: &str, factories: &str) -> bool {
    name.len() >= 6 && contains_word(factories, name) && assigns_word(src, name)
}

/// True if `word` appears as object-literal shorthand (`{ word }`, `{ word, ...}`, `..., word }`):
/// bounded by `{`/`,` before and `}`/`,` after (whitespace allowed), so it can't be safely
/// rewritten to `globalThis.__ms.word`.
fn used_in_shorthand(text: &str, word: &str) -> bool {
    let b = text.as_bytes();
    let mut i = 0;
    while let Some(p) = text[i..].find(word) {
        let at = i + p;
        i = at + 1;
        if !is_whole_word_at(b, at, word.len()) {
            continue;
        }
        let (left, right) = neighbours_past_ws(b, at, at + word.len());
        if is_shorthand_bracket(left, right) {
            return true;
        }
    }
    false
}

/// A word of length `len` at byte offset `at` in `b` is a whole identifier (not glued to any
/// surrounding identifier chars on either side).
fn is_whole_word_at(b: &[u8], at: usize, len: usize) -> bool {
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$';
    if at > 0 && ident(b[at - 1]) {
        return false;
    }
    let end = at + len;
    if end < b.len() && ident(b[end]) {
        return false;
    }
    true
}

/// Object-literal shorthand bracketing: `{ word }`, `{ word, …}`, `{…, word }`.
/// (`,word,` middle is ambiguous with an arg list, so left alone.)
fn is_shorthand_bracket(left: u8, right: u8) -> bool {
    (left == b'{' && (right == b'}' || right == b',')) || (left == b',' && right == b'}')
}

/// The bytes before `at` and from `end` after skipping whitespace (incl newlines); 0 at an edge.
fn neighbours_past_ws(b: &[u8], at: usize, end: usize) -> (u8, u8) {
    let ws = |c: u8| c == b' ' || c == b'\t' || c == b'\n' || c == b'\r';
    let mut l = at;
    while l > 0 && ws(b[l - 1]) {
        l -= 1;
    }
    let mut r = end;
    while r < b.len() && ws(b[r]) {
        r += 1;
    }
    let left = if l > 0 { b[l - 1] } else { 0 };
    let right = if r < b.len() { b[r] } else { 0 };
    (left, right)
}

/// True if `text` assigns `word` (`word =`, not `==`/`===`/`<=`/`>=`/`!=`), as a whole word.
fn assigns_word(text: &str, word: &str) -> bool {
    let b = text.as_bytes();
    let mut i = 0;
    while let Some(p) = text[i..].find(word) {
        let at = i + p;
        i = at + 1;
        if is_word_assignment(b, at, word.len()) {
            return true;
        }
    }
    false
}

/// A bare `word` of length `word_len` found at byte `at` in `b` is being assigned to: it is a
/// whole identifier and is followed by `[ \t]*=` where the `=` is not the `==`/`=>` punctuator.
fn is_word_assignment(b: &[u8], at: usize, word_len: usize) -> bool {
    if !is_whole_word_at(b, at, word_len) {
        return false;
    }
    let mut j = at + word_len;
    while j < b.len() && (b[j] == b' ' || b[j] == b'\t') {
        j += 1;
    }
    j < b.len() && b[j] == b'=' && !matches!(b.get(j + 1), Some(b'=') | Some(b'>'))
}

/// True if `word` appears in `text` bounded by non-identifier chars.
/// Remove the bodies of test/hook callbacks (`it(...)`, `test(...)`, `describe(...)`,
/// `beforeEach/All`, `afterEach/All`, and `.only/.skip/.each` variants) from `text`, leaving
/// only top-level code (imports, declarations, class defs, vi.mock calls). Used to decide which
/// requires must load BEFORE the vi.mocks: a require referenced only inside a test callback runs
/// later (post-mock), so it can be a consumer; one used at top level (e.g. `class X extends
/// React.Component`) must stay before. Paren-balanced, with string/template/comment skipping.
fn strip_test_blocks(text: &str) -> String {
    let b = text.as_bytes();
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$';
    let kws = [
        "beforeEach",
        "beforeAll",
        "afterEach",
        "afterAll",
        "describe",
        "test",
        "it",
        "fit",
        "xit",
        "fdescribe",
        "xdescribe",
    ];
    let mut out = String::with_capacity(text.len());
    let mut i = 0usize;
    while i < b.len() {
        // a comment or a string literal is copied as it is: a keyword in it is no call
        // (turbo-test#224)
        if let Some(end) = comment_or_string_end(b, i) {
            out.push_str(&text[i..end]);
            i = end;
            continue;
        }
        // at an identifier boundary, see if a test keyword starts here
        let boundary = i == 0 || !ident(b[i - 1]);
        let matched = if boundary {
            test_keyword_end(b, i, &kws)
        } else {
            None
        };
        if let Some(j) = matched.and_then(|j| test_call_paren(b, j)) {
            let k = balanced_call_end(b, j);
            // emit the keyword name (so a require used in the callee position stays visible)
            out.push_str(&text[i..j]);
            i = k;
            continue;
        }
        // default: copy this char (advance by full UTF-8 char to keep valid boundaries)
        let ch_len = text[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
        out.push_str(&text[i..i + ch_len]);
        i += ch_len;
    }
    out
}

/// The end of the test keyword in `kws` that starts at `i` as a whole identifier, if any.
fn test_keyword_end(b: &[u8], i: usize, kws: &[&str]) -> Option<usize> {
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$';
    for kw in kws.iter() {
        let kb = kw.as_bytes();
        if b[i..].starts_with(kb) {
            // next char must end the identifier (so `item`/`description` don't match `it`/`describe`)
            let after = i + kb.len();
            if after >= b.len() || !ident(b[after]) {
                return Some(after);
            }
        }
    }
    None
}

/// From just past a test keyword, the index of its call's opening `(` (None when not a call).
fn test_call_paren(b: &[u8], mut j: usize) -> Option<usize> {
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$';
    // skip whitespace + chained `.only` / `.skip` / `.each(...)` / `.concurrent` etc.
    // up to the opening '(' of the call.
    // allow the esbuild `(0, import_vitest.it)(...)` form: skip whitespace, `.`, idents,
    // and a single closing `)` before the call's opening `(`.
    while j < b.len() {
        let c = b[j];
        if c == b'(' {
            return Some(j);
        }
        if c.is_ascii_whitespace() || c == b'.' || c == b')' || ident(c) {
            j += 1;
            continue;
        }
        break; // something else → not a call we recognize
    }
    None
}

/// Balance parens from the `(` at `j`, skipping strings/templates/comments: the span's end.
fn balanced_call_end(b: &[u8], j: usize) -> usize {
    let mut depth = 0i32;
    let mut k = j;
    while k < b.len() {
        match b[k] {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    k += 1;
                    break;
                }
            }
            b'\'' | b'"' | b'`' => k = skip_string_body(b, k),
            b'/' if k + 1 < b.len() && b[k + 1] == b'/' => k = skip_line_comment(b, k),
            b'/' if k + 1 < b.len() && b[k + 1] == b'*' => k = skip_block_comment(b, k),
            _ => {}
        }
        k += 1;
    }
    k
}

/// `balanced_call_end` string-body pass: `b[k]` is the opening quote; walk to the first matching
/// unescaped quote (or the end of `b`) and return its index.
fn skip_string_body(b: &[u8], k: usize) -> usize {
    let q = b[k];
    let mut k = k + 1;
    while k < b.len() {
        if b[k] == b'\\' {
            k += 2;
            continue;
        } else if b[k] == q {
            break;
        }
        k += 1;
    }
    k
}

/// `balanced_call_end` line-comment pass: walk to the next `\n` (or the end of `b`).
fn skip_line_comment(b: &[u8], mut k: usize) -> usize {
    while k < b.len() && b[k] != b'\n' {
        k += 1;
    }
    k
}

/// `balanced_call_end` block-comment pass: walk past the closing `*/` (or to the end of `b`).
fn skip_block_comment(b: &[u8], mut k: usize) -> usize {
    k += 2;
    while k + 1 < b.len() && !(b[k] == b'*' && b[k + 1] == b'/') {
        k += 1;
    }
    k + 1
}

/// The end (exclusive) of the `//` / `/* */` comment or `'` / `"` / `` ` `` string literal that
/// starts at `i` in `b`, through the end of `b` when it is unterminated. None when none starts
/// there. A string's backslash escapes are skipped.
fn comment_or_string_end(b: &[u8], i: usize) -> Option<usize> {
    let find = |from: usize, pat: &[u8]| {
        b[from.min(b.len())..]
            .windows(pat.len())
            .position(|w| w == pat)
            .map_or(b.len(), |p| from + p + pat.len())
    };
    match (b[i], b.get(i + 1)) {
        (b'/', Some(b'/')) => Some(find(i + 2, b"\n")),
        (b'/', Some(b'*')) => Some(find(i + 2, b"*/")),
        (q @ (b'\'' | b'"' | b'`'), _) => {
            let mut k = i + 1;
            while k < b.len() && b[k] != q {
                k += if b[k] == b'\\' { 2 } else { 1 };
            }
            Some((k + 1).min(b.len()))
        }
        _ => None,
    }
}

fn contains_word(text: &str, word: &str) -> bool {
    let b = text.as_bytes();
    let w = word.as_bytes();
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$';
    let mut i = 0;
    while let Some(p) = text[i..].find(word) {
        let at = i + p;
        let before_ok = at == 0 || !ident(b[at - 1]);
        let after = at + w.len();
        let after_ok = after >= b.len() || !ident(b[after]);
        if before_ok && after_ok {
            return true;
        }
        i = at + 1;
    }
    false
}

/// Replace every whole-word occurrence of `word` in `text` with `repl`.
fn replace_word(text: &str, word: &str, repl: &str) -> String {
    let b = text.as_bytes();
    let w = word.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < text.len() {
        if let Some(end) = replace_word_skip_span(text, b, i) {
            out.push_str(&text[i..end]);
            i = end;
            continue;
        }
        if text[i..].starts_with(word) && is_rewritable_word_at(b, i, w.len()) {
            out.push_str(repl);
            i += w.len();
            continue;
        }
        let ch = text[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

/// A comment or string-literal span at `i` (verbatim passthrough region for `replace_word`).
/// Skip string-literal interiors: a shared-let name that also appears as a quoted string
/// (e.g. `searchParams.get(k => k === 'mockRole' ? mockRole : null)`) must NOT have the
/// STRING rewritten — only the identifier. Template `${...}` expressions are skipped too — a
/// missed interpolation would surface as a visible ReferenceError, never silent corruption.
fn replace_word_skip_span(text: &str, b: &[u8], i: usize) -> Option<usize> {
    let c = b[i];
    if let Some(end) = comment_run_end(text, b, i, c) {
        return Some(end);
    }
    if c == b'"' || c == b'\'' || c == b'`' {
        return Some(string_literal_end(text, i));
    }
    None
}

/// If `i` points at a `//` or `/* … */` comment, return the byte just past it. `None` otherwise.
/// Comments are copied as they are: a quote or backtick in one opens no string, and a name in
/// one is not a reference (turbo-test#209).
fn comment_run_end(text: &str, b: &[u8], i: usize, c: u8) -> Option<usize> {
    if c != b'/' || i + 1 >= b.len() || (b[i + 1] != b'/' && b[i + 1] != b'*') {
        return None;
    }
    if b[i + 1] == b'/' {
        return Some(text[i..].find('\n').map_or(text.len(), |n| i + n));
    }
    Some(
        text[i + 2..]
            .find("*/")
            .map_or(text.len(), |n| i + 2 + n + 2),
    )
}

/// End (exclusive) of the string literal opening at `i` (honoring `\` escapes; end of text when
/// unterminated).
fn string_literal_end(text: &str, mut i: usize) -> usize {
    let b = text.as_bytes();
    let c = b[i];
    i += 1;
    while i < text.len() {
        let d = b[i];
        if d == b'\\' && i + 1 < text.len() {
            i += 2;
            continue;
        }
        let ch = text[i..].chars().next().unwrap();
        i += ch.len_utf8();
        if d == c {
            break;
        }
    }
    i
}

/// Whether the word at `i` follows `get ` / `set ` (an accessor's name).
fn is_accessor_name_at(b: &[u8], i: usize) -> bool {
    let j = skip_hspace_back(b, i);
    if j < 3 || j >= i {
        return false; // no whitespace between keyword and name, or too short
    }
    let kw = &b[j - 3..j];
    is_get_or_set_kw(kw) && (j == 3 || !ident_byte(b[j - 4]))
}

fn skip_hspace_back(b: &[u8], mut j: usize) -> usize {
    while j > 0 && matches!(b[j - 1], b' ' | b'\t') {
        j -= 1;
    }
    j
}

fn is_get_or_set_kw(kw: &[u8]) -> bool {
    kw == b"get" || kw == b"set"
}

fn ident_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c == b'$'
}

/// Whether the word of length `wlen` at `i` is a variable reference `replace_word` rewrites.
fn is_rewritable_word_at(b: &[u8], i: usize, wlen: usize) -> bool {
    let before_ok = i == 0 || rewritable_before_ok(b, i);
    let after = i + wlen;
    // skip object-literal keys (`word:`) — replacing them yields `globalThis.__ms.word:`.
    let after_ok = after >= b.len() || (!ident_byte(b[after]) && b[after] != b':');
    before_ok && after_ok
}

/// Left-side eligibility for `is_rewritable_word_at` at `i > 0`: not an identifier,
/// not a property-access `.` (keep `obj.word`), and not the name after `get`/`set`.
fn rewritable_before_ok(b: &[u8], i: usize) -> bool {
    // not preceded by an identifier char, nor a property-access `.` (so `obj.word` stays
    // intact). A spread `...word` (the `.` is part of `...`) IS the variable — rewrite it.
    let prop_dot = b[i - 1] == b'.' && !(i >= 2 && b[i - 2] == b'.');
    // accessor name (`get word()` / `set word()`): the NAME is a property key, not a
    // variable read — rewriting it yields `get globalThis.__ms.word()` (a syntax error).
    // The getter BODY's `return word` is preceded by `return `, so it still rewrites.
    !ident_byte(b[i - 1]) && !prop_dot && !is_accessor_name_at(b, i)
}

/// Route shared mock lets through `globalThis.__ms` so the mock prepass and this module share
/// one binding. Rewrites refs + turns the `let/var` declaration into a global assignment.
fn rewrite_shared_lets(code: &str, names: &[String]) -> String {
    let mut out = code.to_string();
    for name in names {
        let g = format!("globalThis.__ms.{name}");
        out = replace_word(&out, name, &g);
        // fix the (now `let/var/const globalThis.__ms.X`) declaration back into a plain assignment
        out = out.replace(&format!("let {g}"), &g);
        out = out.replace(&format!("var {g}"), &g);
        out = out.replace(&format!("const {g}"), &g);
    }
    format!("globalThis.__ms = globalThis.__ms || {{}};\n{out}")
}

/// Post-process esbuild CJS output for the module runner:
/// - make export getters CONFIGURABLE so `spyOn` can redefine them (mutable live exports);
/// - replace `__toESM` (which COPIES the namespace) with runtime.js's `__ttToESM`, which returns
///   the SAME exports object (adding `default` for CJS interop), or a view of it (a package's
///   CommonJS as Node's namespace, an ES module without `__esModule`), so `import * as ns` +
///   `import {x}` share one object — `vi.spyOn(ns,'x')` is then seen by every importer (vitest
///   semantics) — and `__toCommonJS` with one that marks the module;
/// - `export * from` re-exports that namespace's names (turbo-test#133).
fn postprocess_mr_cjs(code: String) -> String {
    postprocess_esbuild_cjs(
        code,
        "var __toESM = (m) => globalThis.__ttToESM(m);",
        // not `__toESM`: esbuild emits no such helper in a module that only re-exports
        "globalThis.__ttToESM(m)",
    )
    .replacen(ESBUILD_EXPORT_GETTER, NAMESPACE_EXPORT_GETTER, 1)
}

/// esbuild's `__copyProps` export getter, and the same with runtime.js's jest setter: under jest
/// an assignment to a namespace export (`mod.fn = jest.fn()`) redefines it as a writable value,
/// as babel-jest's / ts-jest's `exports.fn` is; vitest's stays a read-only getter.
const ESBUILD_EXPORT_GETTER: &str = "{ get: () => from[key], enumerable:";
const NAMESPACE_EXPORT_GETTER: &str =
    "{ get: () => from[key], ...globalThis.__ttExportSetter?.(to, key), enumerable:";

/// `postprocess_mr_cjs` for a package's bundle: its `__toESM` is runtime.js's `__ttToESMDep`
/// (esbuild passes Node's interop flag for a `.mjs` / `"type": "module"` file), its `export *`
/// re-exports Node's namespace names when the package is one Node runs as ES modules (`node`).
fn postprocess_mr_dep_cjs(code: String, node: bool) -> String {
    package_esm_mark(postprocess_esbuild_cjs(
        code,
        "var __toESM = (m, n) => globalThis.__ttToESMDep(m, n);",
        if node {
            "globalThis.__ttToESMDep(m, 1)"
        } else {
            "m"
        },
    ))
}

/// A package's ES modules are marked `"pkg"` (runtime.js lists their namespace's names sorted,
/// as Node's, which vitest imports a package through; turbo-test#159).
fn package_esm_mark(code: String) -> String {
    code.replacen(
        "Symbol.for(\"turbo-test.esm\"), { value: true })",
        "Symbol.for(\"turbo-test.esm\"), { value: \"pkg\" })",
        1,
    )
}

fn postprocess_esbuild_cjs(mut code: String, to_esm: &str, star: &str) -> String {
    code = code.replace(
        "var __defProp = Object.defineProperty;",
        "var __defProp = (o, k, d) => Object.defineProperty(o, k, Object.assign({ configurable: true }, d));",
    );
    code = code.replace("var __toESM = ", &format!("{to_esm} var __toESM_unused = "));
    // turbo-test's own ES modules are marked, so `__ttToESM` tells them from CommonJS
    code = code.replace(
        "var __toCommonJS = (mod) => __copyProps(__defProp({}, \"__esModule\", { value: true }), mod);",
        "var __toCommonJS = (mod) => __copyProps(__defProp(__defProp({}, \"__esModule\", { value: true }), Symbol.for(\"turbo-test.esm\"), { value: true }), mod);",
    );
    code.replace(
        "var __reExport = (target, mod, secondTarget) => (",
        &format!(
            "var __toESMStar = (m) => {star}; var __reExport = (target, mod, secondTarget) => (mod = __toESMStar(mod), "
        ),
    )
}

/// esbuild's export registration (`__export(x_exports, {\n  b: () => b,\n  a: () => a\n});`,
/// sorted by name) with its entries in `order` (the module's source order); names `order` does
/// not know keep their place after them.
fn source_order_exports(code: String, order: &[String]) -> String {
    let Some(start) = code
        .find("_exports, {\n")
        .map(|i| i + "_exports, {\n".len())
    else {
        return code;
    };
    if !code[..start]
        .lines()
        .last()
        .is_some_and(|l| l.starts_with("__export("))
    {
        return code;
    }
    let Some(len) = code[start..].find("\n});") else {
        return code;
    };
    let block = &code[start..start + len];
    let key = |line: &str| {
        let k = line.trim_start().split(": () =>").next().unwrap_or("");
        serde_json::from_str::<String>(k).unwrap_or_else(|_| k.to_string())
    };
    let rank = |line: &str| {
        let k = key(line);
        order.iter().position(|o| *o == k).unwrap_or(order.len())
    };
    let mut lines: Vec<&str> = block.split('\n').map(|l| l.trim_end_matches(',')).collect();
    lines.sort_by_key(|l| rank(l));
    format!(
        "{}{}{}",
        &code[..start],
        lines.join(",\n"),
        &code[start + len..]
    )
}

/// A package's native bundle (esm_cjs's preamble) with the dependency interop of
/// `postprocess_mr_dep_cjs`: Node's for a package Node runs as ES modules (`node`).
fn dep_interop(code: String, node: bool) -> String {
    let n = if node { "1" } else { "0" };
    package_esm_mark(code)
        .replacen(
            crate::esm_cjs::TO_ESM_HELPER,
            &format!("var __toESM = (mod) => globalThis.__ttToESMDep(mod, {n});\n"),
            1,
        )
        .replacen(
            crate::esm_cjs::STAR_HELPER,
            if node {
                "var __toESMStar = (mod) => globalThis.__ttToESMDep(mod, 1);\n"
            } else {
                "var __toESMStar = (mod) => mod;\n"
            },
            1,
        )
}

/// The module-runner's lowered `import()` (esbuild's and esm_cjs's
/// `Promise.resolve().then(() => __toESM(require(SPEC)))`) waits for a pending async vi.doMock
/// factory of its module, as vitest awaits it (turbo-test#42 item 6):
/// `__ttImportReady(__dirname, SPEC)` (runtime.js) takes the place of `Promise.resolve()` for a
/// literal SPEC or esm_cjs's already-evaluated `__tt_spec`. It is `Promise.resolve()` itself
/// while nothing is pending, so the timing is unchanged. `__dirname` is the CJS wrapper's.
fn await_do_mocks_on_import(code: String) -> String {
    const LOWERED: &str = "Promise.resolve().then(() => __toESM(require(";
    if !code.contains(LOWERED) {
        return code;
    }
    let mut out = String::with_capacity(code.len() + 64);
    let mut rest = code.as_str();
    while let Some(at) = rest.find(LOWERED) {
        out.push_str(&rest[..at]);
        rest = &rest[at + LOWERED.len()..];
        let literal = js_string_literal_at(rest).and_then(|(_, len)| len);
        let spec = match literal {
            Some(len) => Some(&rest[..len]),
            None => rest.starts_with("__tt_spec)").then_some("__tt_spec"),
        };
        match spec {
            Some(spec) => out.push_str(&format!(
                "__ttImportReady(__dirname, {spec}).then(() => __toESM(require("
            )),
            None => out.push_str(LOWERED),
        }
    }
    out.push_str(rest);
    out
}

/// Module-runner: is it enabled? (default on; TURBO_NO_MR disables → legacy bundle path)
fn mr_enabled() -> bool {
    std::env::var("TURBO_NO_MR").is_err()
}

// E12 (shipped v0.2.14): memoize nearest_tsconfig + resolve_spec_as. Default ON — a clean win on
// both suites (ui full −7.4%, payroll full −13.9%, identical pass/fail). Escape hatch TURBO_NO_E12
// mirrors TURBO_NO_CODE_CACHE. (E6 transform-existence memo = neutral, E11 drain-loop hoist =
// slightly slower — both measured no-help at the validated jobs=8 protocol and not shipped.)
fn e12_enabled() -> bool {
    std::env::var("TURBO_NO_E12").is_err()
}

/// Bundle a node_modules entry to CJS (one esbuild call per package entry), with react family
/// externalized so it's shared. Returns the bundled code. Cached by entry+mtime.
fn esbuild_bundle_dep_cjs(abs: &Path) -> Option<String> {
    let root = project_root(abs)?;
    let esbuild = esbuild_bin(&root);
    use std::hash::{Hash, Hasher};
    let mtime = std::fs::metadata(abs)
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let mut h = std::collections::hash_map::DefaultHasher::new();
    abs.hash(&mut h);
    mtime.hash(&mut h);
    // v2: import.meta filled (turbo-test#123); v3: `__toESM` is runtime.js's `__ttToESM`
    // (turbo-test#122)
    // v4: package interop `__ttToESMDep`, `export *` of Node's names (turbo-test#133)
    // v5: package ES modules marked "pkg" (turbo-test#159)
    "mr-dep-v5".hash(&mut h);
    let cache = cache_dir().join(format!("mrdep-{:016x}.cjs", h.finish()));
    if let Ok(c) = std::fs::read_to_string(&cache) {
        CACHE_HITS.fetch_add(1, Ordering::Relaxed);
        return Some(c);
    }
    CACHE_MISSES.fetch_add(1, Ordering::Relaxed);
    let mut cmd = std::process::Command::new(&esbuild);
    cmd.current_dir(&root).arg(abs).args([
        "--bundle",
        "--format=cjs",
        "--platform=browser",
        "--jsx=automatic",
        "--loader:.css=empty",
        "--loader:.scss=empty",
        "--loader:.svg=text",
        "--loader:.png=dataurl",
        "--loader:.jpg=dataurl",
        "--loader:.gif=dataurl",
        "--loader:.webp=dataurl",
        "--log-level=silent",
        "--define:process.env.NODE_ENV=globalThis.process.env.NODE_ENV",
        "--supported:dynamic-import=false",
        // Externalize EVERY bare import (generic — no hardcoded library names): each package
        // bundles only its own (relative) files and require()s its dependencies. So every
        // cross-package module — react, any React context (MUI ThemeContext, emotion cache),
        // any module-level singleton — resolves to ONE shared instance via the require cache.
        // Adding a new dependency needs no runner change; it shares the same way automatically.
        "--packages=external",
    ]);
    crate::plugin_transforms::apply_react(&mut cmd);
    let out = cmd.stderr(std::process::Stdio::null()).output().ok()?;
    if !out.status.success() {
        return None;
    }
    // Same postprocess as per-file transform: configurable export getters + the __toESM
    // identity override. The __toESM override is critical here too — without it, esbuild's
    // `__toESM(require(x), 1)` (node interop for ESM `import default`) sets `.default` to the
    // whole module, so `import styled from '@emotion/styled'` yields the exports object instead
    // of the styled function (breaking flux-ui etc.).
    let code = fill_import_meta(
        postprocess_mr_dep_cjs(String::from_utf8(out.stdout).ok()?, is_esm_module(abs)),
        Some(&root),
    );
    write_atomic(&cache, &code);
    Some(code)
}

/// The esbuild CJS transform for a single file, bypassing the native (oxc) emitter — used as the
/// retry when native output fails to compile in V8. App files go through `esbuild_transform_cjs`
/// (the same call `read_transformed` would make with native disabled); node_modules through the
/// esbuild package bundle. Returns the ready-to-wrap CJS, or `None` if esbuild can't produce it.
fn esbuild_cjs_fallback(abs: &Path, prefer_metadata: bool) -> Option<String> {
    if abs.components().any(|c| c.as_os_str() == "node_modules") {
        esbuild_bundle_dep_cjs(abs)
    } else {
        esbuild_transform_cjs(abs, prefer_metadata)
    }
}

fn read_transformed(abs: &Path, as_cjs: bool, prefer_metadata: bool) -> Option<String> {
    if crate::vue::is_component(abs) {
        return match crate::vue::load(abs, as_cjs) {
            Ok(code) => Some(code),
            Err(error) => {
                eprintln!("{error}");
                None
            }
        };
    }
    // Module-runner: per-module CJS transform (app) / per-package CJS bundle (node_modules)
    // so imports are live + mockable and react is shared. Only on the CJS load path (the test
    // entry, setup files + their require-graph); the legacy ESM path (DOM boot) stays oxc.
    if as_cjs && mr_enabled() {
        if let Some(decided) = read_transformed_mr(abs, prefer_metadata) {
            return decided;
        }
    }
    read_transformed_esm(abs)
}

/// The module-runner CJS transform of `read_transformed`: `Some(result)` when it decides the
/// load (a transform, or None under strict mode), `None` to fall through to the ESM path.
fn read_transformed_mr(abs: &Path, prefer_metadata: bool) -> Option<Option<String>> {
    // App code: transform per-file (live bindings → spyOn/vi.mock work). node_modules:
    // bundle-per-package (fast), but the context-bearing packages (react, @mui/*, @emotion/*)
    // are externalized from every bundle so their shared singletons (ThemeContext, emotion
    // cache, react) resolve to ONE instance via the require cache (no dual-context).
    if abs.components().any(|c| c.as_os_str() == "node_modules") {
        // Native package bundler for deps (P2b, default on); esbuild bundle is the fallback.
        // Dependencies are not instrumented. Keep their singleton registration under coverage:
        // rebundling subpaths independently gives context tokens different identities.
        if crate::esm_cjs::deps_enabled() && !configured_transform_compat() {
            if let Some(code) = native_dep_cjs(abs) {
                return Some(Some(code));
            }
            if crate::esm_cjs::strict() {
                return Some(None);
            }
        }
        esbuild_bundle_dep_cjs(abs).map(Some)
    } else {
        read_transformed_mr_app(abs, prefer_metadata)
    }
}

/// `read_transformed_mr` for an app (non-node_modules) module.
fn read_transformed_mr_app(abs: &Path, prefer_metadata: bool) -> Option<Option<String>> {
    // emitDecoratorMetadata files MUST take the project's TypeScript (tsc) path on the
    // FIRST load, not oxc. oxc has no type checker: for a decorated field typed as an
    // imported INTERFACE (e.g. Sequelize/Mongoose `@Column() declare x: SomeIface`), it
    // emits `Reflect.metadata("design:type", SomeIface)` — referencing the type-only import
    // as a value, so it can't be elided. The interface has no runtime export, so V8 fails
    // ESM instantiation with `does not provide an export named SomeIface`. tsc (no checker
    // either, isolatedModules) emits a guarded read instead, `typeof SomeIface ===
    // "function" ? SomeIface : Object`; after esbuild's ESM->CJS pass that is a property
    // read of the required module, so a missing export gives `Object` (ts-jest parity).
    // This fails at LINK time (before eval), so the eval-throw retry-on-load can't rescue
    // it — hence routing here, up front.
    // node_modules excluded (ship pre-compiled JS); browser/React projects have no
    // emitDecoratorMetadata so this branch never fires for them.
    if mr_app_meta_wanted(abs) {
        if let Some(code) = esbuild_transform_cjs(abs, true) {
            return Some(Some(code));
        }
        // tsc/esbuild unavailable (e.g. a fixture without them) → fall through to oxc; it
        // still loads everything except interface-typed metadata, no worse than before.
    }
    // Native oxc ESM→CJS (P2a) for app files; esbuild fallback on any unhandled form.
    // Coverage stays on esbuild for now: the native single-pass emitter DOES append an inline
    // source map (see esm_cjs::emit), but oxc's codegen map is less dense than esbuild's
    // (fewer per-token mappings), so coverage.rs under-attributes inner functions/lines —
    // not yet parity.
    if native_app_transform_enabled(prefer_metadata) {
        if let Some(decided) = read_transformed_native(abs) {
            return Some(decided);
        }
    }
    esbuild_transform_cjs(abs, prefer_metadata).map(Some)
}

fn cjs_source_maps_enabled() -> bool {
    crate::coverage::enabled() || configured_transform_compat()
}

fn configured_transform_compat() -> bool {
    crate::plugin_transforms::vite_enabled() || crate::plugin_transforms::ts_jest_enabled()
}

/// Explicit React options need the configured esbuild route, not native defaults.
fn native_app_transform_enabled(prefer_metadata: bool) -> bool {
    if configured_transform_compat() {
        return false;
    }
    crate::esm_cjs::enabled() && !crate::coverage::enabled() && !prefer_metadata
}

/// Explicit CommonJS entries and Jest CommonJS TypeScript entries can use the native
/// emitter without esbuild in either Node or DOM environments. Genuine ESM entries keep
/// the graph loader's top-level await and import semantics.
fn mr_entry_transformable(abs: &Path) -> bool {
    if native_commonjs_entry(abs) && native_entry_transformable(abs) {
        return true;
    }
    esbuild_transform_cjs(abs, false).is_some()
}

fn native_commonjs_entry(abs: &Path) -> bool {
    if jest_esm_mocks::commonjs_entry(abs) {
        return true;
    }
    let explicit = matches!(
        abs.extension().and_then(|extension| extension.to_str()),
        Some("cjs" | "cts")
    );
    (explicit || cjs_first_project(abs)) && is_commonjs_file(abs)
}

/// Whether `abs` is CommonJS by Node's rule: `.cjs` / `.cts` are, `.mjs` / `.mts` and files of a
/// `"type": "module"` package are not (ES modules are strict and have no wrapper scope); otherwise
/// a file without static `import` / `export`.
fn is_commonjs_file(abs: &Path) -> bool {
    match abs.extension().and_then(|e| e.to_str()) {
        Some("cjs" | "cts") => true,
        Some("mjs" | "mts") => false,
        _ => nearest_pkg_type(abs) != Some("module") && !has_static_module_syntax(abs),
    }
}

/// `has_static_module_syntax_uncached`, memoized per file and its modification time / size: the
/// strict-wrapper decision asks it for every app module a file loads.
fn has_static_module_syntax(abs: &Path) -> bool {
    type Stamp = (Option<std::time::SystemTime>, u64);
    thread_local! {
        static SYNTAX_MEMO: RefCell<HashMap<PathBuf, (Stamp, bool)>> = RefCell::new(HashMap::new());
    }
    let meta = std::fs::metadata(abs).ok();
    let stamp: Stamp = (
        meta.as_ref().and_then(|m| m.modified().ok()),
        meta.map_or(0, |m| m.len()),
    );
    let hit = SYNTAX_MEMO.with(|m| m.borrow().get(abs).filter(|e| e.0 == stamp).map(|e| e.1));
    hit.unwrap_or_else(|| {
        let v = has_static_module_syntax_uncached(abs);
        SYNTAX_MEMO.with(|m| m.borrow_mut().insert(abs.to_path_buf(), (stamp, v)));
        v
    })
}

fn has_static_module_syntax_uncached(abs: &Path) -> bool {
    let src = std::fs::read_to_string(abs).ok();
    let stype = oxc_span::SourceType::from_path(abs).ok();
    src.zip(stype).is_some_and(|(src, stype)| {
        let alloc = oxc_allocator::Allocator::default();
        let parsed = oxc_parser::Parser::new(&alloc, &src, stype).parse();
        parsed.module_record.has_module_syntax
    })
}

fn native_entry_transformable(abs: &Path) -> bool {
    !configured_transform_compat()
        && crate::esm_cjs::enabled()
        && !crate::coverage::enabled()
        && matches!(read_transformed_native(abs), Some(Some(_)))
}

fn mr_app_meta_wanted(abs: &Path) -> bool {
    mr_app_needs_metadata(abs)
}

/// Does `abs` qualify for the emitDecoratorMetadata path (first-party + opt-in + decorator used).
fn mr_app_needs_metadata(abs: &Path) -> bool {
    !abs.components().any(|c| c.as_os_str() == "node_modules")
        && decorator_metadata_enabled(abs)
        && std::fs::read_to_string(abs)
            .map(|s| file_has_decorator(&s))
            .unwrap_or(false)
}

/// The native oxc ESM→CJS transform of an app module (`Some` when it decides the load).
fn read_transformed_native(abs: &Path) -> Option<Option<String>> {
    if crate::location::is_entry(abs) {
        if let Some(code) = native_transform_cjs_located(abs) {
            return Some(Some(code));
        }
    }
    if let Some(code) = native_transform_cjs(abs) {
        if crate::location::frames_enabled() && !crate::location::is_entry(abs) {
            // failure frames (junit, the human reporters) in this module map back
            // too; its code runs below the CJS wrapper's first line. The map comes
            // from the same transform's lines, built only when a frame needs it.
            crate::location::set_module_map_lazy(abs, native_module_segments, 1);
        }
        return Some(Some(code));
    }
    // strict mode (conformity coverage measurement): do NOT fall back to esbuild on an
    // unhandled form — surface it as a load error so the harness counts it.
    if crate::esm_cjs::strict() {
        return Some(None);
    }
    None
}

/// `read_transformed`'s ESM path: oxc transform (source-mapped for located modules), cached.
fn read_transformed_esm(abs: &Path) -> Option<String> {
    let raw = with_binder(abs, read_app_source(abs)?, false);
    if !crate::transform::needs_transform(abs) {
        if crate::location::is_entry(abs) {
            crate::location::set_identity(abs);
        }
        return Some(raw);
    }
    let legacy_decorators = esm_wants_legacy_decorators(abs, &raw);
    if crate::coverage::enabled() {
        return covered_esm_transform(abs, &raw, legacy_decorators);
    }
    if !legacy_decorators {
        if let Some(code) = transform_mapped_located(abs, &raw) {
            return Some(code);
        }
    }
    transform_esm_cached(abs, &raw, legacy_decorators)
}

fn covered_esm_transform(abs: &Path, original: &str, legacy: bool) -> Option<String> {
    let code = transform_esm_cached(abs, original, legacy)?;
    record_esm_coverage_locations(abs, original, &code);
    Some(code)
}

fn record_esm_coverage_locations(abs: &Path, original: &str, code: &str) {
    if !crate::location::is_entry(abs) && !crate::location::frames_enabled() {
        return;
    }
    let Some(map) = crate::coverage::inline_segments(code) else {
        return;
    };
    if crate::location::is_entry(abs) {
        crate::location::set_map(abs, map, original);
    } else {
        crate::location::set_module_map(abs, map, 0);
    }
}

/// App `.ts`/`.tsx` files load through this path as ESM (load_graph → maybe_transform), NOT the
/// CJS native-emit branch above. So legacy-decorator lowering must also happen HERE, else a
/// NestJS / Sequelize-typescript / Mongoose class emits `export @Decorator class X {}` (oxc's
/// default decorator handling) → "Unexpected token 'export'", and circular decorated models trip
/// "Cannot access 'X' before initialization". Lower legacy decorators when the project enables
/// experimentalDecorators/emitDecoratorMetadata AND this file uses a decorator. node_modules are
/// excluded (they ship pre-compiled JS; their tsconfig isn't ours).
fn esm_wants_legacy_decorators(abs: &Path, raw: &str) -> bool {
    !abs.components().any(|c| c.as_os_str() == "node_modules")
        && decorator_metadata_enabled(abs)
        && file_has_decorator(raw)
}

/// A located module's transform with its source map kept (the entry, or any app module while
/// failure frames are printed); None when not located or the mapped transform fails.
fn transform_mapped_located(abs: &Path, raw: &str) -> Option<String> {
    // The test file under test locations: transform with a source map (no cache).
    if crate::location::is_entry(abs) {
        if let Ok((code, mappings)) = crate::transform::transform_mapped(abs, raw) {
            crate::location::set_map(abs, crate::coverage::mappings_segments(&mappings), raw);
            return Some(code);
        }
    }
    // Another app module while failure frames are printed (junit): keep its map too.
    if crate::location::frames_enabled()
        && !abs.components().any(|c| c.as_os_str() == "node_modules")
    {
        if let Ok((code, mappings)) = crate::transform::transform_mapped(abs, raw) {
            let map = crate::coverage::mappings_segments(&mappings);
            crate::location::set_module_map(abs, map, 0);
            return Some(code);
        }
    }
    None
}

fn legacy_esm_cache_tag() -> u64 {
    let tag = 0x9e37_79b9_7f4a_7c16;
    // tsc emits inline maps only for coverage; a warm plain cache has none.
    if crate::coverage::enabled() {
        tag ^ 0x68d4_c2bf_93a1_750e
    } else {
        tag
    }
}

fn esm_coverage_cache_key(abs: &Path, raw: &str, legacy_decorators: bool) -> u64 {
    let mut key = cache_key(abs, raw);
    if crate::coverage::enabled() {
        key ^= 0x7d13_88b4_4c29_aa03;
    }
    if legacy_decorators {
        key ^= legacy_esm_cache_tag();
    }
    key
}

/// The content-addressed cached oxc / tsc ESM transform of `read_transformed_esm`.
fn transform_esm_cached(abs: &Path, raw: &str, legacy_decorators: bool) -> Option<String> {
    // content-addressed disk cache, shared across runs and workers. Key on the legacy-decorator
    // decision so a config/file change can't serve stale (un-lowered) output. The tag changes
    // with the decorator transform (v2: tsc reads type-only imports through a namespace import),
    // so output cached by an older binary is not served.
    let key = esm_coverage_cache_key(abs, raw, legacy_decorators);
    let path = cache_dir().join(format!("{:016x}.js", key));
    if let Ok(cached) = std::fs::read_to_string(&path) {
        CACHE_HITS.fetch_add(1, Ordering::Relaxed);
        return Some(cached);
    }
    CACHE_MISSES.fetch_add(1, Ordering::Relaxed);
    // emitDecoratorMetadata on the ESM path: prefer the project's TypeScript (tsc_transform_esm),
    // not oxc. oxc has no type checker, so a decorated field typed as an imported INTERFACE
    // (`@Column() declare x: SomeIface`) makes it emit `Reflect.metadata("design:type", SomeIface)`
    // — the type-only import then can't be elided, and since the interface has no runtime export
    // the ESM linker fails: `does not provide an export named SomeIface`. transpileModule has no
    // checker either: it keeps such an import too (its guarded `typeof SomeIface` metadata read
    // still names the binding), which only links because tsc_transform_esm first moves imports
    // used solely as types onto a namespace import (`ns.SomeIface` → undefined → `Object`, as
    // ts-jest gives). It fails at LINK time, so the eval-throw retry-on-load can't rescue it —
    // route here, on first load. oxc remains the fallback when the project ships no typescript
    // (tsc_transform_esm → None).
    if legacy_decorators {
        // Use a TYPESCRIPT-based root (not project_root, which requires esbuild) — tsc_transform_esm
        // only needs `node_modules/typescript`, and many backends (ts-jest projects) ship typescript
        // but NOT esbuild. Without this the routing silently fell back to oxc, which keeps the
        // interface-typed import for its `design:type` reference → ESM link failure.
        if let Some(root) = tsc_root(abs) {
            if let Some(esm) = tsc_transform_esm(abs, &root) {
                let _ = std::fs::write(&path, &esm);
                return Some(esm);
            }
        }
    }
    let out = transform_esm_output(abs, raw, legacy_decorators)
        .map_err(|e| {
            if loader_debug() {
                eprintln!("transform {}: {e}", abs.display());
            }
        })
        .ok()?;
    let _ = std::fs::write(&path, &out);
    Some(out)
}

fn transform_esm_output(abs: &Path, raw: &str, legacy: bool) -> Result<String, String> {
    if !crate::coverage::enabled() {
        return crate::transform::transform_with(abs, raw, legacy);
    }
    if legacy {
        return crate::transform::transform_decorators_with_metadata_mapped(abs, raw);
    }
    crate::transform::transform_mapped(abs, raw).map(|(code, mappings)| {
        use base64::Engine;
        let map = serde_json::json!({"version":3,"sources":[abs],"sourcesContent":[raw],"names":[],"mappings":mappings});
        format!("{code}\n//# sourceMappingURL=data:application/json;base64,{}\n", base64::engine::general_purpose::STANDARD.encode(map.to_string()))
    })
}

// ---- vi.mock hoisting -----------------------------------------------------

/// Extract `vi.mock("spec", factory)` calls from source (string-literal specifier).
/// Returns (specifier, factory_source). Models vitest's hoisting: mocks are registered
/// before the module graph instantiates. Dynamic specifiers/automock: M-later.
fn extract_mocks(src: &str) -> Vec<(String, String)> {
    // Match both `vi.mock(` (vitest) and `jest.mock(` (jest) — same hoisting semantics.
    extract_mock_calls(src, ["vi.mock(", "jest.mock("])
}

/// The literal-specifier `vi.doMock` / `jest.doMock` calls of a file (not hoisted; they apply to
/// later imports), as (spec, factory) like extract_mocks.
fn extract_do_mocks(src: &str) -> Vec<(String, String)> {
    extract_mock_calls(src, ["vi.doMock(", "jest.doMock("])
}

/// `(spec, factory)` of every call to either needle with a string-literal first argument, in
/// source order: from the AST (mock_scope::mock_calls), or for source that does not parse by
/// scanning the text (balanced parentheses).
fn extract_mock_calls(src: &str, needles: [&str; 2]) -> Vec<(String, String)> {
    let callees = needles.map(|n| n.trim_end_matches('('));
    if let Some(calls) = crate::mock_scope::mock_calls(src, &callees) {
        return calls;
    }
    let mut out = Vec::new();
    let bytes = src.as_bytes();
    let mut i = 0;
    while let Some((rel, needle_len)) = next_mock_match(src, i, &needles) {
        let start = i + rel + needle_len;
        match scan_mock_args(src, bytes, start) {
            MockArgs::Entry(spec, factory, after) => {
                out.push((spec, factory));
                i = after;
            }
            MockArgs::Skip(next) => i = next,
            MockArgs::Done => break,
        }
    }
    out
}

fn next_mock_match(src: &str, i: usize, needles: &[&str; 2]) -> Option<(usize, usize)> {
    src.get(i..).and_then(|s| {
        needles
            .iter()
            .filter_map(|n| s.find(n).map(|p| (p, n.len())))
            .min_by_key(|&(p, _)| p)
    })
}

enum MockArgs {
    Entry(String, String, usize),
    Skip(usize),
    Done,
}

/// Parse `(spec[, factory])` starting at `start` (just past `<callee>(`). Returns the record,
/// or `Skip(next)` to advance `i` past a non-literal spec, or `Done` when truncated.
fn scan_mock_args(src: &str, bytes: &[u8], start: usize) -> MockArgs {
    let rest = src.get(start..).unwrap_or("");
    let q = rest.trim_start();
    let lead = rest.len() - q.len();
    if q.is_empty() {
        return MockArgs::Done;
    }
    // (escapes decoded: an escaped quote does not end the specifier, turbo-test#42 item 4)
    let Some((spec, len)) = js_string_literal_at(q) else {
        return MockArgs::Skip(start);
    };
    let Some(len) = len else {
        return MockArgs::Done;
    };
    let j = start + lead + len;
    // the next token after the specifier decides: ',' -> a factory follows, anything else
    // (normally ')') -> no factory.
    let tail = src.get(j..).unwrap_or("");
    let ws = tail.len() - tail.trim_start().len();
    if !tail[ws..].starts_with(',') {
        return MockArgs::Entry(spec, String::new(), j);
    }
    let fstart = j + ws + 1;
    // balance parens from fstart until matching close of vi.mock( (we're inside it, depth starts at 1)
    let (factory_end, after) = balance_factory_parens(bytes, fstart);
    let factory = src
        .get(fstart..factory_end)
        .unwrap_or("")
        .trim()
        .to_string();
    MockArgs::Entry(spec, factory, after)
}

/// Balance parens inside a factory argument: returns (end_of_factory, past_close).
fn balance_factory_parens(bytes: &[u8], fstart: usize) -> (usize, usize) {
    let mut depth = 1i32;
    let mut k = fstart;
    while k < bytes.len() {
        match bytes[k] as char {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            _ => {}
        }
        k += 1;
    }
    (k, k + 1)
}

/// Register a mock from an already-evaluated exports value: expose as a synthetic module
/// (default + named keys) keyed by absolute path; all importers of that path get it.
/// Collect names imported from `abs` across bundle text: `import { a, b as c } from "abs"`
/// and `import D from "abs"` (default). Used to make mock synthetics vitest-lenient.
fn collect_named_imports(text: &str, abs: &str) -> Vec<String> {
    let mut out = Vec::new();
    let needle_variants = [format!("from\"{abs}\""), format!("from \"{abs}\"")];
    for needle in &needle_variants {
        let mut search = 0;
        while let Some(pos) = text.get(search..).and_then(|s| s.find(needle.as_str())) {
            let at = search + pos;
            search = at + needle.len();
            // look back for the `{ ... }` clause of THIS import statement only: a brace before
            // the statement's own `import` keyword belongs to an earlier import (a default-only
            // `import d from "<abs>"` has no clause of its own)
            let head = text.get(..at).unwrap_or("");
            let head = head
                .get(import_keyword_before(head).unwrap_or(0)..)
                .unwrap_or("");
            collect_brace_named_imports(head, &mut out);
        }
    }
    out
}

/// Push every identifier named inside the braces of `head`'s nearest `{ ... }` clause into `out`.
fn collect_brace_named_imports(head: &str, out: &mut Vec<String>) {
    if let Some(close) = head.rfind('}') {
        if let Some(open) = head.get(..close).unwrap_or("").rfind('{') {
            for part in head.get(open + 1..close).unwrap_or("").split(',') {
                let name = part.split_whitespace().last().unwrap_or("").trim();
                if !name.is_empty()
                    && name
                        .chars()
                        .all(|c| c.is_alphanumeric() || c == '_' || c == '$')
                {
                    out.push(name.to_string());
                }
            }
        }
    }
}

/// Byte offset of the last `import` KEYWORD in `head` (not part of a longer identifier such as
/// `importer`).
fn import_keyword_before(head: &str) -> Option<usize> {
    let ident = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
    let mut end = head.len();
    while let Some(at) = head[..end].rfind("import") {
        let before = head[..at].chars().next_back();
        let after = head[at + "import".len()..].chars().next();
        if !before.is_some_and(ident) && !after.is_some_and(ident) {
            return Some(at);
        }
        end = at;
    }
    None
}

fn register_mock_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: &Path,
    exports_val: v8::Local<v8::Value>,
) -> Option<()> {
    let global = scope.get_current_context().global(scope);
    let mut names = object_keys(scope, global, exports_val);
    extend_with_tt_mock_names(scope, global, exports_val, &mut names);
    // Isolate-reuse: if this path was ALREADY loaded (e.g. a setup mock, or a real module a
    // cached importer holds a reference to), a test file re-mocking it must NOT swap in a new
    // exports object — cached CJS importers hold the old object and read its props live, so they
    // would keep seeing the old mock (e.g. the analytics trackEvent the test spies on differs
    // from the one a cached hook calls → "0 calls"). Instead, mutate the existing object in
    // place: copy the new mock's props onto it. Identity is preserved; every importer sees the
    // update. (Fresh mode reloads every module per file, so this only matters on the reuse path;
    // a fresh isolate under the reuse switch registers a new module, as vitest does.)
    if on_reuse_path() && remock_in_place(scope, abs, exports_val, &names) {
        return Some(());
    }
    // union in names requested by importers but missing from the factory (lenient mock)
    REGISTRY.with(|r| {
        if let Some(extra) = r.borrow().extra_exports.get(abs) {
            for n in extra {
                if !names.contains(n) {
                    names.push(n.clone());
                }
            }
        }
    });
    let exports_global = v8::Global::new(scope, exports_val);
    let synth = make_synthetic(scope, &names)?;
    let hash = synth.get_identity_hash().get();
    let synth_global = v8::Global::new(scope, synth);
    REGISTRY.with(|r| {
        let mut reg = r.borrow_mut();
        reg.cjs_exports.insert(abs.to_path_buf(), exports_global);
        reg.cjs_export_names.insert(abs.to_path_buf(), names);
        reg.cjs_synth_by_path
            .insert(abs.to_path_buf(), synth_global);
        reg.path_by_hash.insert(hash, abs.to_path_buf());
        reg.mocks.insert(abs.to_path_buf(), String::new());
    });
    if on_reuse_path() {
        invalidate_importers(abs);
    }
    Some(())
}

/// `register_mock_value`'s reuse-path re-mock of an already-loaded module: copy the new mock's
/// props onto the existing exports object (true when done).
/// names an import may name although the mock lacks them (runtime.js __ttMockNames).
fn extend_with_tt_mock_names<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<v8::Object>,
    exports_val: v8::Local<v8::Value>,
    names: &mut Vec<String>,
) {
    let extra = v8::String::new(scope, "__ttMockNames")
        .and_then(|k| global.get(scope, k.into()))
        .and_then(|f| v8::Local::<v8::Function>::try_from(f).ok())
        .and_then(|f| {
            let undefined = v8::undefined(scope).into();
            f.call(scope, undefined, &[exports_val])
        });
    let Some(extra) = extra.filter(|v| v.is_array()) else {
        return;
    };
    let arr = v8::Local::<v8::Array>::try_from(extra).ok();
    for i in 0..arr.map_or(0, |a| a.length()) {
        if let Some(n) = arr.and_then(|a| a.get_index(scope, i)) {
            let n = n.to_rust_string_lossy(scope);
            if !names.contains(&n) {
                names.push(n);
            }
        }
    }
}

fn remock_in_place<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: &Path,
    exports_val: v8::Local<v8::Value>,
    names: &[String],
) -> bool {
    let Some(existing_g) = REGISTRY.with(|r| r.borrow().cjs_exports.get(abs).cloned()) else {
        return false;
    };
    let existing = v8::Local::new(scope, &existing_g);
    let Some((dst, src)) = existing.to_object(scope).zip(exports_val.to_object(scope)) else {
        return false;
    };
    copy_mock_props(scope, dst, src, names);
    REGISTRY.with(|r| {
        r.borrow_mut()
            .mocks
            .insert(abs.to_path_buf(), String::new())
    });
    invalidate_importers(abs);
    true
}

/// Copy each listed name's value from `src` onto `dst` (a __ttMockNames name the mock lacks is
/// not copied).
fn copy_mock_props(
    scope: &mut v8::PinScope,
    dst: v8::Local<v8::Object>,
    src: v8::Local<v8::Object>,
    names: &[String],
) {
    for n in names {
        let k = v8_str!(scope, n);
        if !src.has(scope, k.into()).unwrap_or(false) {
            continue;
        }
        if let Some(val) = src.get(scope, k.into()) {
            dst.set(scope, k.into(), val);
        }
    }
}

/// Register a synthetic module for `abs` by running a generated, self-contained factory source
/// (`() => (...)`): the asset / JSON stubs load_dep serves. (Test-file mock factories are run by
/// the runtime's vi.mock, which handles factory errors and async factories.)
fn register_mock<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: &Path,
    factory_src: &str,
) -> Option<()> {
    let code = v8::String::new(scope, &format!("({factory_src})"))?;
    let script = v8::Script::compile(scope, code, None)?;
    let f = v8::Local::<v8::Function>::try_from(script.run(scope)?).ok()?;
    let undef = v8::undefined(scope).into();
    let exports_val = f.call(scope, undef, &[])?;
    register_mock_value(scope, abs, exports_val)
}

/// When `abs` is mocked by a factory that threw, the error importing it must throw (runtime.js
/// registered its error stand-in for it; `__ttMockFactoryError` maps that back to the error).
fn mock_factory_error<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: &Path,
) -> Option<v8::Local<'s, v8::Value>> {
    let g = REGISTRY.with(|r| {
        let reg = r.borrow();
        reg.mocks
            .contains_key(abs)
            .then(|| reg.cjs_exports.get(abs).cloned())
            .flatten()
    })?;
    let exports = v8::Local::new(scope, &g);
    let global = scope.get_current_context().global(scope);
    let k = v8::String::new(scope, "__ttMockFactoryError")?;
    let f = v8::Local::<v8::Function>::try_from(global.get(scope, k.into())?).ok()?;
    let undef = v8::undefined(scope).into();
    let err = f.call(scope, undef, &[exports])?;
    (!err.is_undefined()).then_some(err)
}

/// Drain globalThis.__pendingMocks (filled by runtime vi.mock during a module's execution),
/// registering each mock keyed by its specifier resolved relative to `base_dir`. Clears the
/// queue afterward.
/// Await async mock factories (globalThis.__resolvePendingMocks) by pumping microtasks
/// until the returned promise settles, so the queue holds resolved exports before draining.
fn resolve_pending_mocks(scope: &mut v8::PinScope) {
    let global = scope.get_current_context().global(scope);
    let key = v8::String::new(scope, "__resolvePendingMocks").unwrap();
    let Some(f) = global
        .get(scope, key.into())
        .and_then(|v| v8::Local::<v8::Function>::try_from(v).ok())
    else {
        return;
    };
    let recv = v8::undefined(scope).into();
    // Guard the pump: a factory's `await import('<self>')` re-enters load_cjs, whose nested drain
    // would otherwise clear the queue mid-resolve and register the still-pending promise.
    let prev = RESOLVING_MOCKS.with(|f| f.replace(true));
    let Some(ret) = f.call(scope, recv, &[]) else {
        RESOLVING_MOCKS.with(|f| f.set(prev));
        return;
    };
    if let Ok(promise) = v8::Local::<v8::Promise>::try_from(ret) {
        for _ in 0..100000 {
            if promise.state() != v8::PromiseState::Pending {
                break;
            }
            let _ = call_global_bool(scope, global, "__drainNextTicks");
            scope.perform_microtask_checkpoint();
            // also run a due macrotask: async factories that `await import(...)` resolve their
            // dynamic imports across macrotask turns, not just microtasks.
            let _ = call_global_bool(scope, global, "__stepMacro");
            scope.perform_microtask_checkpoint();
        }
    }
    RESOLVING_MOCKS.with(|f| f.set(prev));
}

fn drain_pending_mocks(scope: &mut v8::PinScope, base_dir: &Path, skip_relative: bool) {
    let _ = skip_relative;
    let global = scope.get_current_context().global(scope);
    let key = v8::String::new(scope, "__pendingMocks").unwrap();
    let Some(arr) = global
        .get(scope, key.into())
        .and_then(|v| v8::Local::<v8::Array>::try_from(v).ok())
    else {
        return;
    };
    let spec_key = v8::String::new(scope, "spec").unwrap();
    let exp_key = v8::String::new(scope, "exports").unwrap();
    let mut retained: Vec<v8::Local<v8::Value>> = Vec::new();
    for i in 0..arr.length() {
        drain_one_pending_mock(scope, arr, i, spec_key, exp_key, base_dir, &mut retained);
    }
    // rebuild the queue with only the still-pending entries (cleared if none remain)
    let next = v8::Array::new(scope, retained.len() as i32);
    for (i, item) in retained.into_iter().enumerate() {
        next.set_index(scope, i as u32, item);
    }
    global.set(scope, key.into(), next.into());
}

/// Process one entry of `__pendingMocks`.
///
/// Entries whose factory promise is still unresolved must NOT be registered here and must be
/// kept in the queue for the outer resolve+drain. This guards re-entrancy: an async factory's
/// `await import('<self>')` loads the real module via load_cjs(drain_mocks=true), which drains
/// pending mocks WHILE the factory's own promise is still pending. Registering that raw promise
/// would mark the module mocked with an empty (names=[]) exports, so the real module wins and
/// the test file's named imports never rebind to the factory's spies (the payroll-app
/// `vi.mocked(<named import>)` is undefined / points at the real export bug).
fn drain_one_pending_mock<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    arr: v8::Local<'s, v8::Array>,
    i: u32,
    spec_key: v8::Local<'s, v8::String>,
    exp_key: v8::Local<'s, v8::String>,
    base_dir: &Path,
    retained: &mut Vec<v8::Local<'s, v8::Value>>,
) {
    let Some(item) = arr
        .get_index(scope, i)
        .and_then(|v| v8::Local::<v8::Object>::try_from(v).ok())
    else {
        return;
    };
    let Some(spec) = item
        .get(scope, spec_key.into())
        .map(|v| v.to_rust_string_lossy(scope))
    else {
        return;
    };
    let exports = item
        .get(scope, exp_key.into())
        .unwrap_or_else(|| v8::undefined(scope).into());
    if exports.is_promise() || is_thenable(scope, exports) {
        retained.push(item.into()); // unresolved factory — defer to the outer drain
        return;
    }
    if exports.is_undefined() {
        return; // a factory that returned nothing (a throwing one left its error stand-in)
    }
    if let Some(key) = runtime_mock_key(&spec, base_dir) {
        register_mock_value(scope, &key, exports);
    }
}

/// True if `val` is a non-promise object exposing a callable `then` (a thenable). Promises are
/// detected separately via `is_promise()`; both kinds must be deferred, not registered as mocks.
fn is_thenable(scope: &mut v8::PinScope, val: v8::Local<v8::Value>) -> bool {
    let Ok(obj) = v8::Local::<v8::Object>::try_from(val) else {
        return false;
    };
    let then = v8::String::new(scope, "then");
    then.and_then(|k| obj.get(scope, k.into()))
        .is_some_and(|v| v.is_function())
}

// ---- CommonJS -------------------------------------------------------------

/// V8 bytecode (code) cache for compiled CJS module wrappers. A fresh isolate per test file
/// otherwise re-parses+re-compiles every required module (incl. node_modules barrels) from
/// scratch. V8 can serialize a script's compiled bytecode; we persist it keyed by the exact
/// wrapped source and consume it on later compiles (any isolate, any run/worker). On a version
/// or content mismatch V8 marks the cached data rejected and recompiles — always safe. Generic:
/// helps any suite that loads the same modules across many isolates. ON by default (measured
/// ~1.5-2% faster, identical pass/fail on payroll+ui); disable with TURBO_NO_CODE_CACHE. Disabled
/// under coverage (that path attaches a named origin + inspector and runs its own isolate).
fn code_cache_enabled() -> bool {
    std::env::var("TURBO_NO_CODE_CACHE").is_err() && !crate::coverage::enabled()
}

fn cc_path(wrapped: &str) -> PathBuf {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    wrapped.hash(&mut h);
    // v2: caches are produced after the test file ran (they carry its lazily compiled functions)
    "cc-v2".hash(&mut h);
    cache_dir().join(format!("cc-{:016x}.bin", h.finish()))
}

fn write_atomic_bytes(path: &Path, bytes: &[u8]) {
    let seq = ATOMIC_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = path.with_extension(format!("tmp{}-{}", std::process::id(), seq));
    if std::fs::write(&tmp, bytes).is_ok() {
        let _ = std::fs::rename(&tmp, path);
    }
}

/// A module's wrapped CJS source and its bytecode cache, shared by every isolate in the process
/// (from alphajew420's #106). A fresh isolate per file loads react, the testing library and the
/// app's modules again each time; each load read the transform cache, wrapped the source (a
/// copy), hashed it for its bytecode cache, read that file and copied the text into the V8 heap.
/// A node_modules module's ASCII text is leaked on purpose: V8 uses it as an external one-byte
/// string (no copy, not counted in the isolate's heap) that may outlive the entry; other text is
/// owned ([`shared_module_source`]). One entry per (path, mode): an edited file replaces its
/// entry, and app-module entries are capped (LRU). A source only one load uses is owned and freed
/// with its last user ([`module_source_for`]).
struct ModuleSource {
    wrapped: std::borrow::Cow<'static, str>,
    /// The leaked ASCII text's bytes, for an external string; `None` for owned text.
    one_byte: Option<&'static [u8]>,
    cc_path: PathBuf,
    /// The size of the richest bytecode cache this process read or wrote for it (0: none or
    /// rejected). The bytes themselves stay in the file, read on each consume.
    cc: std::sync::Mutex<usize>,
}

#[cfg(test)]
impl ModuleSource {
    /// The size of the richest bytecode cache seen for it.
    fn cc_len(&self) -> usize {
        *self.cc.lock().unwrap()
    }
}

/// (path, decorator-metadata mode, configured TypeScript CommonJS import policy)
type SourceKey = (PathBuf, bool, bool);

/// What identifies a version of a file: mtime and ctime in ns, size, inode, and for a file
/// modified in the last 2 s (a coarse-mtime filesystem can give an edit the same mtime and size)
/// a hash of its bytes.
type SourceStamp = (u128, u128, u64, u64, u64);

fn source_stamp(abs: &Path) -> Option<SourceStamp> {
    let meta = std::fs::metadata(abs).ok()?;
    let ns = |t: std::io::Result<std::time::SystemTime>| {
        t.ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_nanos())
    };
    let mtime = ns(meta.modified());
    #[cfg(unix)]
    let (ino, ctime) = {
        use std::os::unix::fs::MetadataExt;
        (
            meta.ino(),
            u128::try_from(meta.ctime()).unwrap_or(0) * 1_000_000_000
                + u128::try_from(meta.ctime_nsec()).unwrap_or(0),
        )
    };
    #[cfg(not(unix))]
    let (ino, ctime) = (0, 0);
    let now = ns(Ok(std::time::SystemTime::now()));
    stamp_from(mtime, ctime, meta.len(), ino, now, || {
        std::fs::read(abs).ok()
    })
}

/// A [`SourceStamp`] from a file's metadata, the time now (both in ns) and its bytes, read only
/// for a file modified less than 2 s ago (or with a future mtime); `None` when that read fails.
/// A stamp taken after the window has hash 0: an entry made inside the window then misses once
/// and reloads, and an edit that keeps an older mtime and the size is still caught by ctime and
/// inode, not by the hash.
fn stamp_from(
    mtime: u128,
    ctime: u128,
    len: u64,
    ino: u64,
    now: u128,
    bytes: impl FnOnce() -> Option<Vec<u8>>,
) -> Option<SourceStamp> {
    let hash = if now.saturating_sub(mtime) < 2_000_000_000 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        bytes()?.hash(&mut h);
        h.finish() | 1
    } else {
        0
    };
    Some((mtime, ctime, len, ino, hash))
}

const CJS_WRAPPER_OPEN: &str = "(function (exports, module, require, __filename, __dirname) {\n";
const CJS_WRAPPER_OPEN_STRICT: &str =
    "(function (exports, module, require, __filename, __dirname) {\"use strict\";\n";

/// The CJS wrapper's opening line for `abs`: an app ES module (Node's rule, `is_commonjs_file`)
/// runs strict, as Node / vitest / babel-jest run it — esbuild's and the native emitter's CJS
/// output carry no "use strict" of their own. The directive sits on the wrapper line, so no
/// source line moves. node_modules bundles mix ES and CommonJS sources and stay as they are.
fn cjs_wrapper_open(abs: &Path) -> &'static str {
    let app = !abs.components().any(|c| c.as_os_str() == "node_modules");
    if app && !is_commonjs_file(abs) {
        CJS_WRAPPER_OPEN_STRICT
    } else {
        CJS_WRAPPER_OPEN
    }
}

/// Node strips a leading BOM and treats a file's hashbang as a comment before
/// CommonJS wrapping. Keep its bytes/line count stable for source-map offsets.
fn wrap_cjs_source(abs: &Path, source: &str) -> String {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let open = cjs_wrapper_open(abs);
    match source.strip_prefix("#!") {
        Some(rest) => format!("{open}//{rest}\n}})"),
        None => format!("{open}{source}\n}})"),
    }
}

/// Whether a module's transform depends only on its file, so its wrapped source can be shared:
/// not the test file or a setup file (their factories get a binder, turbo-test#205; the test
/// file's transform also feeds test locations), not an app module whose source map failure
/// frames keep, not under coverage. A module the shared cache skips loads as before, with the
/// transform's per-file side effects.
fn shareable_source(abs: &Path) -> bool {
    if crate::vue::is_component(abs) {
        return false;
    }
    let app = !abs.components().any(|c| c.as_os_str() == "node_modules");
    !crate::coverage::enabled()
        && !TEST_FILE.with(|f| *f.borrow() == abs)
        && !SCOPED_SETUP_FILES.with(|f| f.borrow().iter().any(|s| s == abs))
        && !(app && crate::location::frames_enabled())
}

/// The module's wrapped source: the process's shared copy when [`shareable_source`], else an
/// owned one of its own, freed once its load and pending cache write are done (V8 copies its
/// text, so nothing outlives it).
fn module_source_for(abs: &Path, prefer_metadata: bool) -> Option<Arc<ModuleSource>> {
    if shareable_source(abs) {
        return module_source(abs, prefer_metadata);
    }
    let raw = read_transformed(abs, true, prefer_metadata)?;
    Some(new_module_source(wrap_cjs_source(abs, &raw)))
}

/// An owned source (its text is copied into V8).
fn new_module_source(wrapped: String) -> Arc<ModuleSource> {
    Arc::new(ModuleSource {
        cc_path: cc_path(&wrapped),
        wrapped: wrapped.into(),
        one_byte: None,
        cc: std::sync::Mutex::new(0),
    })
}

/// A shared source. A node_modules module's ASCII text is leaked so V8 can use it as an external
/// one-byte string (no copy, outside the isolate's heap, and V8 may hold it past the entry); any
/// other text is owned and copied into V8, so it is freed with its entry.
fn shared_module_source(wrapped: String, external: bool) -> Arc<ModuleSource> {
    let cc_path = cc_path(&wrapped);
    let (wrapped, one_byte): (std::borrow::Cow<'static, str>, _) = if external && wrapped.is_ascii()
    {
        let text: &'static str = Box::leak(wrapped.into_boxed_str());
        (text.into(), Some(text.as_bytes()))
    } else {
        (wrapped.into(), None)
    };
    Arc::new(ModuleSource {
        wrapped,
        one_byte,
        cc_path,
        cc: std::sync::Mutex::new(0),
    })
}

/// A shared entry: the file version it was made from, its source, when it was last used (a
/// process-wide tick) and whether it is an app module (outside node_modules: capped).
struct SharedSource {
    stamp: SourceStamp,
    source: Arc<ModuleSource>,
    last_use: u64,
    app: bool,
}

/// At most this many shared app-module entries; past it the least recently used goes.
/// node_modules entries are not capped (a suite's dependency set is bounded).
const MAX_SHARED_APP_SOURCES: usize = 2048;

type SourceMap = std::sync::Mutex<HashMap<SourceKey, SharedSource>>;

fn shared_sources() -> &'static SourceMap {
    static SOURCES: std::sync::OnceLock<SourceMap> = std::sync::OnceLock::new();
    SOURCES.get_or_init(Default::default)
}

/// Evict the least recently used app entries until at most `cap` are left.
fn cap_app_sources(map: &mut HashMap<SourceKey, SharedSource>, cap: usize) {
    let mut apps: Vec<(u64, SourceKey)> = map
        .iter()
        .filter(|(_, e)| e.app)
        .map(|(k, e)| (e.last_use, k.clone()))
        .collect();
    if apps.len() <= cap {
        return;
    }
    apps.sort_unstable_by_key(|(t, _)| *t);
    let excess = apps.len() - cap;
    for (_, k) in apps.into_iter().take(excess) {
        map.remove(&k);
    }
}

/// How many shared entries a path has (one per decorator-metadata mode at most).
#[cfg(test)]
fn module_source_entries(abs: &Path) -> usize {
    shared_sources()
        .lock()
        .unwrap()
        .keys()
        .filter(|k| k.0 == abs)
        .count()
}

fn module_source(abs: &Path, prefer_metadata: bool) -> Option<Arc<ModuleSource>> {
    static TICK: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let stamp = source_stamp(abs)?;
    let key: SourceKey = (
        abs.to_path_buf(),
        prefer_metadata,
        ts_commonjs_no_interop(abs),
    );
    let map = shared_sources();
    let hit = |m: &mut HashMap<SourceKey, SharedSource>| {
        let e = m.get_mut(&key).filter(|e| e.stamp == stamp)?;
        e.last_use = TICK.fetch_add(1, Ordering::Relaxed);
        Some(Arc::clone(&e.source))
    };
    if let Some(src) = hit(&mut map.lock().unwrap()) {
        return Some(src);
    }
    // transformed outside the lock (it can run esbuild); a racing thread's copy is dropped
    let raw = read_transformed(abs, true, prefer_metadata)?;
    let wrapped = wrap_cjs_source(abs, &raw);
    let mut map = map.lock().unwrap();
    if let Some(src) = hit(&mut map) {
        return Some(src);
    }
    let app = !abs.components().any(|c| c.as_os_str() == "node_modules");
    let source = shared_module_source(wrapped, !app);
    // an edited file replaces its entry (leaked external text stays: V8 may still use it)
    map.insert(
        key,
        SharedSource {
            stamp,
            source: Arc::clone(&source),
            last_use: TICK.fetch_add(1, Ordering::Relaxed),
            app,
        },
    );
    if app {
        cap_app_sources(&mut map, MAX_SHARED_APP_SOURCES);
    }
    Some(source)
}

/// The module's source as a V8 string: external (no copy) for leaked ASCII text.
fn source_string<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    source: &ModuleSource,
) -> Option<v8::Local<'s, v8::String>> {
    match source.one_byte {
        Some(b) => v8::String::new_external_onebyte_static(scope, b),
        None => v8::String::new(scope, &source.wrapped),
    }
}

/// The module's bytecode cache, read from its file (the slot keeps only the richest size).
fn module_code_cache(module: &ModuleSource) -> Option<Vec<u8>> {
    let bytes = std::fs::read(&module.cc_path)
        .ok()
        .filter(|b| !b.is_empty())?;
    let mut slot = module.cc.lock().unwrap();
    *slot = (*slot).max(bytes.len());
    Some(bytes)
}

/// Persist a new bytecode cache, for the process's other isolates too, unless it holds no more
/// than the current one or (for a cache-hit refresh) the `consumed` one: checked under the slot's
/// lock, so a poorer cache never replaces a richer one.
fn store_code_cache(module: &ModuleSource, bytes: &[u8], consumed: Option<usize>) {
    let mut slot = module.cc.lock().unwrap();
    if bytes.len() <= (*slot).max(consumed.unwrap_or(0)) {
        return;
    }
    write_atomic_bytes(&module.cc_path, bytes);
    *slot = bytes.len();
}

/// Forget a cache V8 rejected (another V8 build or flag set): the slot and its file, so no
/// other isolate consumes it again.
fn reject_code_cache(module: &ModuleSource) {
    let mut slot = module.cc.lock().unwrap();
    *slot = 0;
    let _ = std::fs::remove_file(&module.cc_path);
}

/// Compile the wrapped CJS source, consuming a persisted bytecode cache when present and
/// producing one on a miss. Returns the bound Script. Falls back to a plain compile on any
/// cache miss/reject (V8 recompiles internally and we keep that result).
fn compile_cjs_cached<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    code: v8::Local<v8::String>,
    module: &Arc<ModuleSource>,
    origin: Option<&v8::ScriptOrigin>,
) -> Option<v8::Local<'s, v8::Script>> {
    use v8::script_compiler as sc;
    if let Some(bytes) = module_code_cache(module) {
        let cached = v8::CachedData::new(&bytes);
        let mut source = sc::Source::new_with_cached_data(code, origin, cached);
        let (consume, reason) = (
            sc::CompileOptions::ConsumeCodeCache,
            sc::NoCacheReason::NoReason,
        );
        let compiled = sc::compile(scope, &mut source, consume, reason);
        // `bytes` stays alive through this block (Source borrowed it for the compile).
        // A rejected cache (another V8 build or flag set) still compiles; rewrite it then so
        // later loads hit instead of recompiling from source forever.
        let rejected = source.get_cached_data().is_none_or(|c| c.rejected());
        if let Some(s) = compiled {
            if rejected {
                reject_code_cache(module);
                defer_code_cache(scope, module, s, None);
            } else if refresh_due(&module.cc_path) {
                defer_code_cache(scope, module, s, Some(bytes.len()));
            }
            return Some(s);
        }
    }
    // Miss/reject: compile fresh and persist the bytecode for next time.
    let mut source = sc::Source::new(code, origin);
    let (options, reason) = (
        sc::CompileOptions::NoCompileOptions,
        sc::NoCacheReason::NoReason,
    );
    let script = sc::compile(scope, &mut source, options, reason)?;
    defer_code_cache(scope, module, script, None);
    Some(script)
}

thread_local! {
    /// Scripts whose caches are written once the test file ran ([`flush_code_caches`]), with
    /// their cache paths and the size of the cache they consumed: `None` for a script compiled
    /// without a usable cache (always written), `Some(n)` for a cache-hit refresh (written only
    /// when the run compiled more of it, so the new cache is larger than `n`).
    static PENDING_CODE_CACHES: RefCell<Vec<PendingCodeCache>> = const { RefCell::new(Vec::new()) };
    /// Cache hits per cache path in this worker, for [`refresh_due`]'s backoff.
    static CODE_CACHE_HITS: RefCell<HashMap<PathBuf, u32>> = RefCell::new(HashMap::new());
}

type PendingCodeCache = (
    Arc<ModuleSource>,
    v8::Global<v8::UnboundScript>,
    Option<usize>,
);

/// Whether this cache hit re-checks the cache for functions compiled since it was written: on
/// the 1st, 2nd, 4th, 8th... hit of a path in this worker. A function first called by a later
/// test file is compiled lazily after the cache was made; without a refresh every later run
/// compiles it again. The backoff bounds the serialization cost to log2(hits) per module.
fn refresh_due(path: &Path) -> bool {
    CODE_CACHE_HITS.with(|h| {
        let mut h = h.borrow_mut();
        let n = h.entry(path.to_path_buf()).or_insert(0);
        *n += 1;
        n.is_power_of_two()
    })
}

/// Queue `script`'s cache for [`flush_code_caches`]: `consumed` is the size of the cache it
/// was compiled from for a cache-hit refresh, `None` for a script compiled without a usable one.
fn defer_code_cache(
    scope: &mut v8::PinScope,
    module: &Arc<ModuleSource>,
    script: v8::Local<v8::Script>,
    consumed: Option<usize>,
) {
    let unbound = v8::Global::new(scope, script.get_unbound_script(scope));
    PENDING_CODE_CACHES.with(|p| p.borrow_mut().push((Arc::clone(module), unbound, consumed)));
}

/// Drop the pending caches a previous file left (it failed to load, so it never reached
/// [`flush_code_caches`]). Their scripts may belong to a disposed isolate: touching or dropping
/// those handles panics, so they are forgotten.
fn discard_stale_code_caches() {
    std::mem::forget(PENDING_CODE_CACHES.with(|p| std::mem::take(&mut *p.borrow_mut())));
}

/// Drop the caches a file left pending (it did not reach [`flush_code_caches`]) while its
/// isolate is alive, so none is left for a later file or the thread-local destructor, which
/// runs after the isolate is gone (turbo-test#228 at a worker's end). The guard covers an
/// unwinding run: it forgets what is left instead.
fn drop_pending_code_caches() {
    drop(PENDING_CODE_CACHES.with(|p| std::mem::take(&mut *p.borrow_mut())));
}

struct PendingCodeCacheGuard;

impl Drop for PendingCodeCacheGuard {
    fn drop(&mut self) {
        discard_stale_code_caches();
    }
}

/// Write the caches of the scripts this test file compiled from source, and refresh the cache
/// hits that compiled more functions than their cache held. Produced after the run, a cache also
/// holds every function the file called: V8 compiles functions lazily, and a cache made right
/// after the top-level compile has none of them, so each later isolate would parse and compile
/// them again.
fn flush_code_caches(scope: &mut v8::PinScope) {
    for (module, unbound, consumed) in
        PENDING_CODE_CACHES.with(|p| std::mem::take(&mut *p.borrow_mut()))
    {
        if let Some(cc) = v8::Local::new(scope, &unbound).create_code_cache() {
            store_code_cache(&module, &cc, consumed);
        }
    }
}

fn load_cjs<'s>(scope: &mut v8::PinScope<'s, '_>, abs: &Path, drain_mocks: bool) -> Option<()> {
    load_cjs_inner(scope, abs, drain_mocks, false)
}

// Opt-in bounded diagnostics distinguish repeated failed loads from a large unique graph.
struct CjsLoadProbe {
    path: PathBuf,
    metadata: bool,
    started: std::time::Instant,
}

impl CjsLoadProbe {
    fn start(path: &Path, metadata: bool) -> Option<Self> {
        static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if !*ENABLED
            .get_or_init(|| std::env::var("TURBO_CJS_LOAD_DIAGNOSTIC").as_deref() == Ok("1"))
        {
            return None;
        }
        cjs_load_diagnostic("start", path, metadata, 0);
        Some(Self {
            path: path.to_path_buf(),
            metadata,
            started: std::time::Instant::now(),
        })
    }
}

impl Drop for CjsLoadProbe {
    fn drop(&mut self) {
        cjs_load_diagnostic(
            "return",
            &self.path,
            self.metadata,
            self.started.elapsed().as_millis(),
        );
    }
}

fn cjs_load_diagnostic(event: &str, path: &Path, metadata: bool, millis: u128) {
    static LINES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let sequence = LINES.fetch_add(1, Ordering::Relaxed);
    if sequence >= 4096 {
        return;
    }
    let depth = REQUIRE_STACK.with(|stack| stack.borrow().len());
    eprintln!("[cjs-load] seq={sequence} event={event} metadata={metadata} depth={depth} ms={millis} path={}", path.display());
}

fn load_cjs_inner<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: &Path,
    drain_mocks: bool,
    prefer_metadata: bool,
) -> Option<()> {
    let _probe = CjsLoadProbe::start(abs, prefer_metadata);
    if let Some(done) = loaded_or_lazy(scope, abs) {
        return done;
    }
    let wrapper = compile_cjs_wrapper(scope, abs, prefer_metadata)?;
    let (exports_obj, module_obj, exports_key) = build_cjs_module_object(scope)?;
    let ctx = build_cjs_call_ctx(scope, abs)?;
    let prev_dir = swap_in_tt_dir(scope, ctx.global, ctx.dir_str);
    let (call_ok, body_exc) = run_cjs_body_scope(
        scope,
        abs,
        wrapper,
        module_obj,
        exports_obj,
        ctx.require,
        ctx.filename,
        ctx.dir_str,
    );
    restore_tt_dir(scope, ctx.global, prev_dir);
    let propagated = take_propagated_cjs_error(scope, abs, body_exc.as_ref());
    if !call_ok {
        return handle_cjs_body_throw(
            scope,
            abs,
            drain_mocks,
            prefer_metadata,
            propagated,
            body_exc,
        );
    }
    settle_module_mocks(scope, abs, drain_mocks);
    let final_exports = module_obj.get(scope, exports_key.into())?;
    register_cjs_exports(scope, ctx.global, abs, final_exports)
}

// A child failure cannot be repaired by re-emitting its importing decorator class.
// Keep provenance only for the active importer body, never cache a failed module.
fn take_propagated_cjs_error(
    scope: &mut v8::PinScope,
    abs: &Path,
    error: Option<&v8::Global<v8::Value>>,
) -> bool {
    let child = REGISTRY.with(|r| r.borrow_mut().propagated_cjs_errors.remove(abs));
    match (child, error) {
        (Some(children), Some(error)) => children
            .iter()
            .any(|child| v8::Local::new(scope, child).strict_equals(v8::Local::new(scope, error))),
        _ => false,
    }
}

fn mark_propagated_cjs_error(scope: &mut v8::PinScope, error: v8::Local<v8::Value>) {
    // Equal primitive values do not establish exception provenance.
    if !error.is_object() {
        return;
    }
    let importer = REQUIRE_STACK.with(|stack| stack.borrow().last().cloned());
    if let Some(importer) = importer {
        let error = v8::Global::new(scope, error);
        REGISTRY.with(|r| {
            r.borrow_mut()
                .propagated_cjs_errors
                .entry(importer)
                .or_default()
                .push(error);
        });
    }
}

/// Locals a CJS call needs (global, dir, filename, require).
struct CjsCallCtx<'s> {
    global: v8::Local<'s, v8::Object>,
    dir_str: v8::Local<'s, v8::String>,
    filename: v8::Local<'s, v8::String>,
    require: v8::Local<'s, v8::Value>,
}

fn build_cjs_call_ctx<'s>(scope: &mut v8::PinScope<'s, '_>, abs: &Path) -> Option<CjsCallCtx<'s>> {
    let dir = abs.parent().unwrap();
    let dir_str = v8::String::new(scope, &dir.to_string_lossy())?;
    let global = scope.get_current_context().global(scope);
    let filename = v8::String::new(scope, &abs.to_string_lossy())?;
    let require = cjs_require_for(scope, global, abs, dir_str, filename)?;
    Some(CjsCallCtx {
        global,
        dir_str,
        filename,
        require,
    })
}

/// Expose this module's dir so runtime vi.mock() (hoisted above the requires) can resolve a
/// relative spec + register immediately, before the module's consumer requires run. Returns the
/// previous `__ttDir` value for `restore_tt_dir` to put back.
fn swap_in_tt_dir<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    dir_str: v8::Local<'s, v8::String>,
) -> Option<v8::Local<'s, v8::Value>> {
    v8::String::new(scope, "__ttDir").and_then(|k| {
        let prev = global.get(scope, k.into());
        global.set(scope, k.into(), dir_str.into());
        prev
    })
}

/// Read and compile a CJS module's wrapper function (`(function (exports, module, …) { … })`).
/// Throws vite's transform / compile error on the scope when it fails, mirroring the native
/// load path.
fn compile_cjs_wrapper<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: &Path,
    prefer_metadata: bool,
) -> Option<v8::Local<'s, v8::Function>> {
    let Some(module) = module_source_for(abs, prefer_metadata) else {
        throw_transform_failure(scope, abs);
        return None;
    };
    let code = source_string(scope, &module)?;
    // Backend dependency discovery reads V8 CallSite filenames; coverage and
    // locations also need the real module origin.
    // (compiled script, the compile error when neither the native output nor the esbuild retry
    // compiles: re-thrown below, outside this TryCatch, as the load's cause)
    let (script, compile_exc) = compile_cjs_module(scope, abs, &module, code, prefer_metadata);
    throw_compile_exc(scope, abs, compile_exc);
    let script = v8::Local::new(scope, &script?);
    v8::Local::<v8::Function>::try_from(script.run(scope)?).ok()
}

/// Build the CJS `module` / `module.exports` object pair plus the `"exports"` key.
fn build_cjs_module_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Option<(
    v8::Local<'s, v8::Object>,
    v8::Local<'s, v8::Object>,
    v8::Local<'s, v8::String>,
)> {
    let exports_obj = v8::Object::new(scope);
    let module_obj = v8::Object::new(scope);
    let exports_key = v8::String::new(scope, "exports")?;
    module_obj.set(scope, exports_key.into(), exports_obj.into());
    Some((exports_obj, module_obj, exports_key))
}

/// Run the CJS body inside the loading / require-stack bookkeeping.
#[allow(clippy::too_many_arguments)]
fn run_cjs_body_scope<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: &Path,
    wrapper: v8::Local<'s, v8::Function>,
    module_obj: v8::Local<'s, v8::Object>,
    exports_obj: v8::Local<'s, v8::Object>,
    require: v8::Local<'s, v8::Value>,
    filename: v8::Local<'s, v8::String>,
    dir_str: v8::Local<'s, v8::String>,
) -> (bool, Option<v8::Global<v8::Value>>) {
    // mark in-progress (with its module object) so a circular require() returns live exports
    let module_global = v8::Global::new(scope, module_obj);
    REGISTRY.with(|r| {
        r.borrow_mut()
            .loading
            .insert(abs.to_path_buf(), module_global)
    });
    REQUIRE_STACK.with(|st| st.borrow_mut().push(abs.to_path_buf()));
    // (body result, the body's exception: re-thrown below unless the decorator retry runs)
    let out = call_cjs_body(
        scope,
        abs,
        wrapper,
        &[
            exports_obj.into(),
            module_obj.into(),
            require,
            filename.into(),
            dir_str.into(),
        ],
    );
    REGISTRY.with(|r| r.borrow_mut().loading.remove(abs));
    REQUIRE_STACK.with(|st| st.borrow_mut().pop());
    out
}

/// The module body threw. If it is a decorator file in an `emitDecoratorMetadata` project and we
/// have not already retried, re-transform THIS file via the metadata path (ts.transpileModule)
/// and re-run once — the throw is often a missing-`design:type` error (Mongoose `@Prop` /
/// Sequelize `@Column` read metadata at class-definition). Otherwise re-throw the module's own
/// error so `require()` / the importing module / the entry load fail with it (Node/vitest), not
/// with a generic "failed to load" that has no cause.
fn handle_cjs_body_throw<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: &Path,
    drain_mocks: bool,
    prefer_metadata: bool,
    propagated: bool,
    body_exc: Option<v8::Global<v8::Value>>,
) -> Option<()> {
    if std::env::var("TURBO_CJS_LOAD_DIAGNOSTIC").as_deref() == Ok("1") {
        cjs_load_diagnostic("body-failed", abs, prefer_metadata, 0);
    }
    if !prefer_metadata && !propagated && wants_metadata_retry(abs) {
        return load_cjs_inner(scope, abs, drain_mocks, true);
    }
    if let Some(e) = body_exc {
        let e = v8::Local::new(scope, &e);
        scope.throw_exception(e);
    }
    None
}

/// Compile `load_cjs_inner`'s wrapped module (named origin when coverage / locations need it),
/// retrying once through esbuild when the native output does not compile: the script, else the
/// compile error.
fn compile_cjs_module<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: &Path,
    module: &Arc<ModuleSource>,
    code: v8::Local<v8::String>,
    prefer_metadata: bool,
) -> (
    Option<v8::Global<v8::Script>>,
    Option<v8::Global<v8::Value>>,
) {
    let tc = std::pin::pin!(v8::TryCatch::new(scope));
    let tc = &mut tc.init();
    let origin = cjs_script_origin(tc, abs);
    // A named origin (the entry file, framed app modules) shares the bytecode cache: the
    // cached data does not depend on the script's name, and V8 rejects a mismatch safely.
    let compiled = if code_cache_enabled() {
        compile_cjs_cached(tc, code, module, origin.as_ref())
    } else {
        match &origin {
            Some(o) => v8::Script::compile(tc, code, Some(o)),
            None => v8::Script::compile(tc, code, None),
        }
    };
    match compiled {
        Some(s) => {
            remember_coverage_script(abs, s.script_id(), &module.wrapped, 1, Default::default());
            (Some(v8::Global::new(tc, s)), None)
        }
        None => {
            // The native (oxc) emitter can occasionally produce JS that V8 rejects at compile —
            // a transform edge the esbuild path handles cleanly. Because it fails at COMPILE
            // (not transform) time, the transform-level esbuild fallback in read_transformed was
            // never taken. Retry this one file through esbuild and recompile rather than
            // hard-load-erroring. esbuild is the proven fallback (same output read_transformed
            // uses when native is disabled), so a file that only the native path mangled now
            // loads; a genuinely-broken source still fails (esbuild can't compile it either).
            let native_err = tc.exception().map(|e| v8::Global::new(tc, e));
            let fb = esbuild_fallback_script(tc, abs, module, prefer_metadata);
            if fb.is_none() {
                debug_cjs_compile_failure(tc, abs);
                return (None, native_err);
            }
            (fb, None)
        }
    }
}

/// Name temporary setup/prepass scripts without changing the entry module's location offset.
fn named_script_origin<'s>(
    tc: &mut v8::PinScope<'s, '_>,
    abs: &Path,
) -> Option<v8::ScriptOrigin<'s>> {
    v8::String::new(tc, &abs.to_string_lossy()).map(|name| script_origin(tc, name))
}

/// The actual CommonJS module body runs below the wrapper's first line.
fn cjs_script_origin<'s>(
    tc: &mut v8::PinScope<'s, '_>,
    abs: &Path,
) -> Option<v8::ScriptOrigin<'s>> {
    // Test locations (location.rs) find the test file's frames by this name too.
    let located = crate::location::is_entry(abs);
    if located {
        crate::location::set_offset(abs, 1);
    }
    named_script_origin(tc, abs)
}

/// Compile `abs` through esbuild (the pre-transform CJS source) and return its script, or
/// `None` when esbuild produces the same wrapped text we already tried (output identical) or
/// esbuild itself compiles nothing. Used only as a fallback inside `compile_cjs_module`.
fn esbuild_fallback_script(
    tc: &mut v8::PinnedRef<'_, v8::TryCatch<'_, '_, v8::HandleScope<'_>>>,
    abs: &Path,
    module: &Arc<ModuleSource>,
    prefer_metadata: bool,
) -> Option<v8::Global<v8::Script>> {
    let src = esbuild_cjs_fallback(abs, prefer_metadata)?;
    let wrapped_fb = wrap_cjs_source(abs, &src);
    if wrapped_fb == module.wrapped {
        return None; // native wasn't the source (output identical) — no point retrying
    }
    let code_fb = v8::String::new(tc, &wrapped_fb)?;
    let origin = cjs_script_origin(tc, abs);
    v8::Script::compile(tc, code_fb, origin.as_ref()).map(|s| {
        remember_coverage_script(abs, s.script_id(), &wrapped_fb, 1, Default::default());
        v8::Global::new(tc, s)
    })
}

/// Log the native compile failure's exception text when the loader-debug env is on.
fn debug_cjs_compile_failure(
    tc: &mut v8::PinnedRef<'_, v8::TryCatch<'_, '_, v8::HandleScope<'_>>>,
    abs: &Path,
) {
    if !loader_debug() {
        return;
    }
    let native_exc = tc
        .exception()
        .map(|e| e.to_rust_string_lossy(tc))
        .unwrap_or_default();
    eprintln!("  cjs compile failed: {} :: {native_exc}", abs.display());
}

/// Put back the `__ttDir` a CJS module load replaced.
fn restore_tt_dir<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    prev_dir: Option<v8::Local<'s, v8::Value>>,
) {
    if let (Some(k), Some(prev)) = (v8::String::new(scope, "__ttDir"), prev_dir) {
        global.set(scope, k.into(), prev);
    }
}

/// A module whose read / transform failed: throw vite's error for it, when there is one.
fn throw_transform_failure(scope: &mut v8::PinScope, abs: &Path) {
    if loader_debug() {
        eprintln!("  cjs read/transform failed: {}", abs.display());
    }
    // a TypeScript / JSX module oxc does not transform: vite's error, the module's compile
    // error (turbo-test#113)
    if let Some(e) = vite_error_value(scope, abs) {
        let g = v8::Global::new(scope, e);
        COMPILE_EXC.with(|c| *c.borrow_mut() = Some((g, abs.to_path_buf())));
        scope.throw_exception(e);
    }
}

/// Re-throw (and record) a module's compile error, when there is one.
fn throw_compile_exc(
    scope: &mut v8::PinScope,
    abs: &Path,
    compile_exc: Option<v8::Global<v8::Value>>,
) {
    if let Some(e) = compile_exc {
        COMPILE_EXC.with(|c| *c.borrow_mut() = Some((e.clone(), abs.to_path_buf())));
        let e = v8::Local::new(scope, &e);
        scope.throw_exception(e);
    }
}

/// The `require` runtime.js `__mkRequire` makes for the CJS module `abs`.
fn cjs_require_for<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    abs: &Path,
    dir_str: v8::Local<'s, v8::String>,
    filename: v8::Local<'s, v8::String>,
) -> Option<v8::Local<'s, v8::Value>> {
    let mk_key = v8::String::new(scope, "__mkRequire")?;
    let mk = v8::Local::<v8::Function>::try_from(global.get(scope, mk_key.into())?).ok()?;
    let undef = v8::undefined(scope).into();
    let esm_flag = v8::Boolean::new(scope, is_esm_module(abs));
    // pass this module's path as the require importer, so native_require can record the import
    // edge (imported <- importer) for mock-graph invalidation under isolate-reuse.
    mk.call(
        scope,
        undef,
        &[dir_str.into(), esm_flag.into(), filename.into()],
    )
}

/// Run a CJS module's wrapper: whether the body completed, else its exception.
fn call_cjs_body<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: &Path,
    wrapper: v8::Local<v8::Function>,
    args: &[v8::Local<v8::Value>],
) -> (bool, Option<v8::Global<v8::Value>>) {
    let undef = v8::undefined(scope).into();
    let tc = std::pin::pin!(v8::TryCatch::new(scope));
    let tc = &mut tc.init();
    let r = wrapper.call(tc, undef, args);
    if r.is_none() && tc.has_caught() && loader_debug() {
        let stk = tc
            .stack_trace()
            .map(|s| s.to_rust_string_lossy(tc))
            .unwrap_or_default();
        let exc = tc
            .exception()
            .map(|e| e.to_rust_string_lossy(tc))
            .unwrap_or_default();
        let top = stk.lines().take(4).collect::<Vec<_>>().join(" | ");
        eprintln!("  cjs body threw: {} :: {exc} :: {top}", abs.display());
    }
    let exc = if r.is_none() {
        tc.exception().map(|e| v8::Global::new(tc, e))
    } else {
        None
    };
    (r.is_some(), exc)
}

/// An app decorator file of an emitDecoratorMetadata project (its body may need the metadata).
fn wants_metadata_retry(abs: &Path) -> bool {
    !abs.components().any(|c| c.as_os_str() == "node_modules")
        && decorator_metadata_enabled(abs)
        && std::fs::read_to_string(abs)
            .map(|s| file_has_decorator(&s))
            .unwrap_or(false)
}

/// After a CJS module body ran: drain / discard the vi.mock()s it pushed.
fn settle_module_mocks(scope: &mut v8::PinScope, abs: &Path, drain_mocks: bool) {
    // Apply any vi.mock() this module declared (e.g. a per-test `*.test.setup` helper that
    // mocks/overrides a module). esbuild hoists requires above the body, so by here the only
    // pending mocks are THIS file's — drain them, resolved relative to this file, overriding
    // any earlier (global setup) mock of the same module. (Both real imports and per-file
    // mocks are thus supported: a file-local vi.mock wins for that file's subsequent imports.)
    if RESOLVING_MOCKS.with(|f| f.get()) {
        // Re-entrant load during mock resolution (an async factory's `await import('<self>')`):
        // leave the pending-mock queue alone — the outer resolve+drain owns it.
    } else if drain_mocks {
        let dir_for_mocks = abs.parent().unwrap_or(Path::new("."));
        resolve_pending_mocks(scope);
        drain_pending_mocks(scope, dir_for_mocks, false);
    } else {
        // entry module: its vi.mock()s were already pre-registered by run_entry_mocks (before
        // its imports loaded). Discard the re-pushed pending mocks so we don't double-register
        // with fresh vi.fn()s the already-imported modules aren't bound to.
        let g = scope.get_current_context().global(scope);
        if let Some(k) = v8::String::new(scope, "__pendingMocks") {
            let empty = v8::Array::new(scope, 0);
            g.set(scope, k.into(), empty.into());
        }
    }
}

/// Register a loaded CJS module's final exports (and its synthetic ES module) in the registry.
fn register_cjs_exports<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    abs: &Path,
    final_exports: v8::Local<'s, v8::Value>,
) -> Option<()> {
    mark_external_cjs(scope, global, abs, final_exports);
    let names = object_keys(scope, global, final_exports);
    let exports_global = v8::Global::new(scope, final_exports);
    let synth = make_synthetic(scope, &names)?;
    let hash = synth.get_identity_hash().get();
    let synth_global = v8::Global::new(scope, synth);
    REGISTRY.with(|r| {
        let mut reg = r.borrow_mut();
        reg.real_exports
            .insert(abs.to_path_buf(), exports_global.clone());
        reg.cjs_exports.insert(abs.to_path_buf(), exports_global);
        reg.cjs_export_names.insert(abs.to_path_buf(), names);
        reg.cjs_synth_by_path
            .insert(abs.to_path_buf(), synth_global);
        reg.path_by_hash.insert(hash, abs.to_path_buf());
    });
    Some(())
}

/// A package's CommonJS `module.exports` without `__esModule` goes into runtime.js's
/// `__ttExternalCjs`: importing it gives Node's namespace of it (its default the whole
/// `module.exports`, plus `'module.exports'`), as vitest imports an external through Node; an app
/// CommonJS file's own `default` stays its default, as vitest's inlined-module interop gives it
/// (turbo-test#122, #133).
fn mark_external_cjs<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    abs: &Path,
    exports: v8::Local<'s, v8::Value>,
) -> Option<()> {
    if !is_external_without_esmodule(scope, abs, exports)? {
        return None;
    }
    let mkey = v8::String::new(scope, "__ttMarkExternalCjs")?;
    let mark = v8::Local::<v8::Function>::try_from(global.get(scope, mkey.into())?).ok()?;
    let names = cjs_lexer_names_value(scope, abs);
    let undefined = v8::undefined(scope).into();
    mark.call(scope, undefined, &[exports, names]);
    Some(())
}

/// Whether `abs` is a node_modules module whose `exports` is an object WITHOUT `__esModule`.
/// Returns `Some(false)` on a non-external file or non-object exports; `None` when a required
/// key allocation fails (propagated to the caller).
fn is_external_without_esmodule(
    scope: &mut v8::PinScope,
    abs: &Path,
    exports: v8::Local<v8::Value>,
) -> Option<bool> {
    if !abs.components().any(|c| c.as_os_str() == "node_modules") {
        return Some(false);
    }
    // an object (a primitive `module.exports` has no names to mark)
    let Ok(obj) = v8::Local::<v8::Object>::try_from(exports) else {
        return Some(false);
    };
    let ekey = v8::String::new(scope, "__esModule")?;
    Some(!obj.has(scope, ekey.into()).unwrap_or(true))
}

/// The names Node's cjs-module-lexer finds where they differ from the object's own; `undefined`
/// when the module isn't literal-form.
fn cjs_lexer_names_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: &Path,
) -> v8::Local<'s, v8::Value> {
    let names = std::fs::read_to_string(abs)
        .ok()
        .and_then(|src| crate::esm_cjs::cjs_literal_export_names(&src));
    match names {
        Some(names) => {
            let items: Vec<v8::Local<v8::Value>> = names
                .iter()
                .filter_map(|n| v8::String::new(scope, n).map(Into::into))
                .collect();
            v8::Array::new_with_elements(scope, &items).into()
        }
        None => v8::undefined(scope).into(),
    }
}

fn object_keys(
    scope: &mut v8::PinScope,
    global: v8::Local<v8::Object>,
    obj: v8::Local<v8::Value>,
) -> Vec<String> {
    let keys_key = v8::String::new(scope, "__keys").unwrap();
    let Some(keys_fn) = global
        .get(scope, keys_key.into())
        .and_then(|v| v8::Local::<v8::Function>::try_from(v).ok())
    else {
        return vec![];
    };
    let undef = v8::undefined(scope).into();
    let Some(res) = keys_fn.call(scope, undef, &[obj]) else {
        return vec![];
    };
    let Ok(arr) = v8::Local::<v8::Array>::try_from(res) else {
        return vec![];
    };
    (0..arr.length())
        .filter_map(|i| {
            arr.get_index(scope, i)
                .map(|v| v.to_rust_string_lossy(scope))
        })
        .collect()
}

fn make_synthetic<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    names: &[String],
) -> Option<v8::Local<'s, v8::Module>> {
    let mut export_names = Vec::with_capacity(names.len() + 1);
    export_names.push(v8::String::new(scope, "default")?);
    for n in names {
        if n != "default" {
            export_names.push(v8::String::new(scope, n)?);
        }
    }
    let mod_name = v8::String::new(scope, "<synthetic>")?;
    Some(v8::Module::create_synthetic_module(
        scope,
        mod_name,
        &export_names,
        synth_eval,
    ))
}

// V8 15.8 requires a synthetic module's evaluation steps to return a Promise.
fn resolved_synthetic_eval<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Option<v8::Local<'s, v8::Value>> {
    let resolver = v8::PromiseResolver::new(scope)?;
    let promise = resolver.get_promise(scope);
    resolver.resolve(scope, v8::undefined(scope).into())?;
    Some(promise.into())
}

fn synth_eval<'s>(
    context: v8::Local<'s, v8::Context>,
    module: v8::Local<v8::Module>,
) -> Option<v8::Local<'s, v8::Value>> {
    v8::callback_scope!(unsafe scope, context);
    let hash = module.get_identity_hash().get();
    let entry = REGISTRY.with(|r| {
        let reg = r.borrow();
        let path = reg.path_by_hash.get(&hash)?.clone();
        let exports = reg.cjs_exports.get(&path)?.clone();
        // JSON and asset stubs go through the mock table too, but their default is the value
        let is_mock = reg.mocks.contains_key(&path)
            && !is_asset(&path)
            && path.extension().and_then(|e| e.to_str()) != Some("json");
        let names = reg.cjs_export_names.get(&path).cloned().unwrap_or_default();
        let app_cjs =
            !path.components().any(|c| c.as_os_str() == "node_modules") && !path.starts_with("<");
        Some((exports, names, is_mock, app_cjs))
    });
    // A module whose exports were dropped (a reused isolate's reset) fails its importer's
    // evaluation: evaluation steps that return nothing without an exception abort V8
    // (`Check failed: has_exception()`, turbo-test#79).
    let (exports_g, names, is_mock, app_cjs) = entry.or_else(|| throw_none(scope, UNLOADED))?;
    let exports = v8::Local::new(scope, &exports_g);
    let dkey = v8::String::new(scope, "default")?;
    // A mock's (factory result's / automock's) own `default` key IS its default export (vitest,
    // and the module runner's interop). For CommonJS the whole `module.exports` is, except that
    // vitest's interop (`interopModule`) takes `exports.default` of one marked `__esModule` (tsc /
    // babel output) that has a `default` (turbo-test#122).
    // An app CommonJS file (vitest inlines it) has its own `default` as its default either way.
    let esm_marked = |scope: &mut v8::PinScope<'s, '_>, o: v8::Local<v8::Object>| {
        let k = v8::String::new(scope, "__esModule").unwrap();
        (app_cjs || o.has(scope, k.into()).unwrap_or(false))
            && o.has(scope, dkey.into()).unwrap_or(false)
    };
    let default = v8::Local::<v8::Object>::try_from(exports)
        .ok()
        .filter(|o| {
            if is_mock {
                o.has_own_property(scope, dkey.into()).unwrap_or(false)
            } else {
                esm_marked(scope, *o)
            }
        })
        .and_then(|o| o.get(scope, dkey.into()));
    let default = match default {
        Some(d) => d,
        // a vi.mock factory without `default`: its use throws vitest's error (turbo-test#137)
        None if is_mock => mock_default(scope, exports).unwrap_or(exports),
        None => exports,
    };
    module.set_synthetic_module_export(scope, dkey, default)?;
    if let Ok(obj) = v8::Local::<v8::Object>::try_from(exports) {
        set_synthetic_named_exports(scope, module, obj, &names)?;
    }
    resolved_synthetic_eval(scope)
}

/// Bind every non-default name the CJS object actually carries as a synthetic export. A name
/// the object lacks (requested by an importer, missing from a mock factory) stays undefined
/// without being read: an ES import binding is vitest-lenient at link time, and a strict
/// mock's missing-export throw must not fire while linking.
fn set_synthetic_named_exports<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    module: v8::Local<v8::Module>,
    obj: v8::Local<v8::Object>,
    names: &[String],
) -> Option<()> {
    for n in names {
        if n == "default" {
            continue;
        }
        let k = v8::String::new(scope, n)?;
        if !obj.has(scope, k.into()).unwrap_or(false) {
            continue;
        }
        if let Some(v) = obj.get(scope, k.into()) {
            module.set_synthetic_module_export(scope, k, v)?;
        }
    }
    Some(())
}

/// runtime.js's `__ttMockDefault(exports)`: the default export of a mock whose factory returned
/// no `default` (a stand-in that throws vitest's error when used, turbo-test#137).
fn mock_default<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    exports: v8::Local<'s, v8::Value>,
) -> Option<v8::Local<'s, v8::Value>> {
    let global = scope.get_current_context().global(scope);
    let k = v8::String::new(scope, "__ttMockDefault")?;
    let f = v8::Local::<v8::Function>::try_from(global.get(scope, k.into())?).ok()?;
    let undef = v8::undefined(scope).into();
    f.call(scope, undef, &[exports])
}

// ---- Layer B: lazy module stubs -------------------------------------------
//
// Barrels named in TURBO_LAZY_STUBS (comma-separated bare specifiers, e.g.
// "@mui/icons-material") are NEVER resolved / transformed / evaluated. Each require returns a
// per-isolate Proxy whose every property lazily builds a forwardRef SVG-icon stub component —
// the exact shape @mui/icons-material (and lucide-react etc.) render, mirroring the proven
// setup-optimized.ts mock. Because turbo-test boots a fresh isolate per test file, the real
// icon barrel (~2k re-export modules) would otherwise be re-evaluated for every file that
// touches an icon. The stub replaces that per-file eval with one cheap Proxy. Generic: add a
// specifier to the env list, no code change. Only safe for "display-component" barrels (every
// export is a component) — NOT @mui/material (styled/useTheme/alpha/Box are not components).

/// Configured stub specifiers, parsed once from TURBO_LAZY_STUBS.
fn lazy_stub_specs() -> &'static Vec<String> {
    static SPECS: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    SPECS.get_or_init(|| {
        std::env::var("TURBO_LAZY_STUBS")
            .ok()
            .map(|s| {
                s.split(',')
                    .map(|x| x.trim().to_string())
                    .filter(|x| !x.is_empty())
                    .collect()
            })
            .unwrap_or_default()
    })
}

/// If `spec` is (or is a subpath of) a configured stub barrel, return (cache_key, default_name).
/// For a subpath like "@mui/icons-material/Add" the default export is the `Add` icon; for the
/// package root the default is a generic stub.
fn lazy_stub_match(spec: &str) -> Option<(String, Option<String>)> {
    for e in lazy_stub_specs() {
        if spec == e {
            return Some((spec.to_string(), None));
        }
        if let Some(rest) = spec.strip_prefix(&format!("{e}/")) {
            let base = rest.rsplit('/').next().unwrap_or(rest);
            let base = base.strip_suffix(".js").unwrap_or(base);
            return Some((spec.to_string(), Some(base.to_string())));
        }
    }
    None
}

/// JS source for one stub namespace: a Proxy that lazily mints a forwardRef SVG-icon component
/// per accessed export, caching it. `default_js` is a quoted icon name (subpath default) or "null".
fn lazy_stub_factory_src(default_js: &str) -> String {
    format!(
        r#"(function() {{
  var dir = globalThis.__ttDir || globalThis.__cwd || '.';
  var React = globalThis.__nativeRequire(dir, 'react', false);
  if (React && React.default && typeof React.forwardRef !== 'function') React = React.default;
  var cache = Object.create(null);
  function make(name) {{
    var C = React.forwardRef(function(props, ref) {{
      props = props || {{}};
      var rest = {{}};
      for (var k in props) {{ if (k !== 'data-testid' && k !== 'className' && k !== 'sx') rest[k] = props[k]; }}
      return React.createElement('svg', Object.assign({{
        ref: ref,
        'data-testid': props['data-testid'] || (name + 'Icon'),
        'data-icon': name,
        className: ('MuiSvgIcon-root ' + (props.className || '')).trim(),
        viewBox: '0 0 24 24', width: '1em', height: '1em',
        focusable: 'false', 'aria-hidden': 'true'
      }}, rest));
    }});
    C.displayName = name;
    C.muiName = 'SvgIcon';
    return C;
  }}
  var DEFAULT_NAME = {default_js};
  return new Proxy({{}}, {{
    get: function(t, k) {{
      if (k === '__esModule') return false;
      // not a thenable: `await import(barrel)` resolves its promise WITH this namespace, and an
      // answered `then` made promise resolution call it as a thenable and wait forever
      if (typeof k === 'symbol' || k === 'then') return undefined;
      if (k === '__turboLazyStub') return true;
      if (k === 'default') return cache['__default'] || (cache['__default'] = make(DEFAULT_NAME || 'default'));
      return cache[k] || (cache[k] = make(k));
    }},
    set: function(t, k, v) {{ cache[k] = v; return true; }},
    has: function(t, k) {{ return k !== 'then'; }},
    defineProperty: function() {{ return true; }},
    deleteProperty: function() {{ return true; }},
    getOwnPropertyDescriptor: function() {{ return undefined; }},
    ownKeys: function() {{ return []; }}
  }});
}})()"#,
        default_js = default_js
    )
}

/// Build (or fetch the cached) stub namespace for `cache_key` in the current isolate. Returns
/// None if the factory fails (e.g. react unresolvable) so the caller falls back to a real load.
fn ensure_lazy_stub<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    cache_key: &str,
    default_name: Option<&str>,
) -> Option<v8::Local<'s, v8::Value>> {
    if let Some(g) = REGISTRY.with(|r| r.borrow().lazy_stub_ns.get(cache_key).cloned()) {
        return Some(v8::Local::new(scope, &g));
    }
    let default_js = match default_name {
        Some(n) => format!("{n:?}"),
        None => "null".to_string(),
    };
    let src = lazy_stub_factory_src(&default_js);
    let code = v8::String::new(scope, &src)?;
    let script = v8::Script::compile(scope, code, None)?;
    let val = script.run(scope)?;
    let g = v8::Global::new(scope, val);
    REGISTRY.with(|r| {
        r.borrow_mut()
            .lazy_stub_ns
            .insert(cache_key.to_string(), g.clone())
    });
    Some(v8::Local::new(scope, &g))
}

/// Register a generic stub for a node_modules module that FAILED to load in turbo-test's shimmed
/// env (a heavy Node-only package — e.g. playwright-core's deep deps — that a test imports but
/// doesn't actually exercise). The stub is a Proxy that is callable, constructable, and returns a
/// fresh stub for any property, so importers don't crash. If the test really uses the dep, its
/// assertions fail loudly — but a mere import no longer takes the whole file down.
fn register_node_stub<'s>(scope: &mut v8::PinScope<'s, '_>, abs: &Path) -> Option<()> {
    // NOTE: target is a function (callable + constructable). Do NOT override ownKeys/
    // getOwnPropertyDescriptor — a function's `prototype` is a non-configurable own prop, so a
    // [] ownKeys trap violates the Proxy invariant and makes Object.keys(stub) throw.
    let src = "(function(){var make=function(){return new Proxy(function(){},{\
get:function(t,k){if(k==='__esModule')return true;if(k==='default')return make();if(typeof k==='symbol')return t[k];return make();},\
apply:function(){return make();},construct:function(){return make();},has:function(){return true;},\
set:function(){return true;}});};return make();})()";
    let code = v8::String::new(scope, src)?;
    let script = v8::Script::compile(scope, code, None)?;
    let val = script.run(scope)?;
    register_mock_value(scope, abs, val)
}

thread_local! {
    /// Set per file: true when the entry test file lives under an e2e/ dir. e2e HELPER tests
    /// import heavy Node-only packages (e.g. @playwright/test) that can't fully load in the
    /// shimmed env but aren't actually exercised (mocked request contexts). For ONLY those files
    /// we stub a failed node_modules load instead of throwing. Unit tests under src/ keep strict
    /// behavior — stubbing there would mask bugs AND turn a transient turbo-dom parser failure
    /// into a permanent DOM-less stub (mass "document is not defined").
    static ENTRY_LENIENT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The test file this thread runs (its mock factories see its scope, mock_scope.rs).
    static TEST_FILE: std::cell::RefCell<PathBuf> = const { std::cell::RefCell::new(PathBuf::new()) };
    /// The current test file's setup files, which get the factory-scope binder too (turbo-test#205).
    static SCOPED_SETUP_FILES: std::cell::RefCell<Vec<PathBuf>> = const { std::cell::RefCell::new(Vec::new()) };
    /// Jest `setupFiles` (pre-framework, turbo-test#344): run before test globals are visible.
    static JEST_EARLY_SETUP: std::cell::RefCell<Vec<PathBuf>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The test file's top-level bindings its `vi.mock` factories name (mock_scope.rs); the shared
/// `let`s the module runner already routes through `globalThis.__ms` (`mr`) are left out.
fn factory_bindings(entry: &Path, src: &str, mr: bool) -> Vec<crate::mock_scope::Binding> {
    let mocks = extract_mocks(src);
    if mocks.is_empty() {
        return Vec::new();
    }
    let factories: String = mocks
        .iter()
        .map(|(_, f)| f.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let shared = if mr {
        shared_mock_lets(src)
    } else {
        Vec::new()
    };
    crate::mock_scope::bindings(entry, src, &factories)
        .into_iter()
        .filter(|(n, _)| !shared.contains(n))
        .collect()
}

/// `src` of the file `abs` as it loads: the test file gets the binder statement that hands its
/// factories' bindings to the runtime, as early as no position moves (`mock_scope::place_binder`).
/// An app module's source as vite's transform sees it: `import.meta.glob` calls expanded against
/// the file system (src/import_glob.rs, turbo-test#130, #145), the vitest root (the working
/// directory) the base of `/` patterns, the config's `resolve.alias` (TURBO_ALIAS) its aliases. node_modules are read as they are (vitest externalizes them).
fn read_app_source(file: &Path) -> Option<String> {
    let src = std::fs::read_to_string(file).ok()?;
    if file.components().any(|c| c.as_os_str() == "node_modules") {
        return Some(src);
    }
    let root = std::env::current_dir().ok()?;
    let aliases: Vec<(String, String)> = std::env::var("TURBO_ALIAS")
        .map(|raw| {
            raw.split('\u{1e}')
                .filter_map(|r| r.split_once('\u{1f}'))
                .filter(|(k, v)| !k.is_empty() && !v.is_empty())
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect()
        })
        .unwrap_or_default();
    Some(crate::import_glob::expand(file, &src, &root, &aliases).unwrap_or(src))
}

fn with_binder(abs: &Path, src: String, mr: bool) -> String {
    // the test file and the setup files: each one's factories close over its own bindings
    // (turbo-test#205)
    if !TEST_FILE.with(|f| *f.borrow() == abs)
        && !SCOPED_SETUP_FILES.with(|f| f.borrow().iter().any(|s| s == abs))
    {
        return src;
    }
    let bindings = factory_bindings(abs, &src, mr);
    if bindings.is_empty() {
        return src;
    }
    let binder = crate::mock_scope::binder(&bindings, abs);
    if mr {
        // the CommonJS transforms move it up to the hoisted mock setup in the code that runs
        // (`hoist_mock_setup_tracked`, turbo-test#429); appended on a line of its own, it moves
        // no position of the authored source the code maps back to
        return format!("{src}\n{binder}");
    }
    crate::mock_scope::place_binder(abs, &src, &binder)
}

/// Whether to stub a failed node_modules load for the CURRENT file. e2e entries only;
/// disableable with TURBO_NO_STUB_FAIL.
fn stub_failed_deps() -> bool {
    ENTRY_LENIENT.with(|c| c.get()) && std::env::var("TURBO_NO_STUB_FAIL").is_err()
}

/// Scope resolver configuration to the calling JS context. Never export these
/// mutable process.env values into Rust's process-wide environment across workers.
type RuntimeResolverFlags = (
    crate::pnpm_ancestor::RuntimeFlagGuard,
    crate::vue::RuntimeFlagGuard,
);

fn resolver_property<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    name: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    let key = v8::String::new(scope, name)?;
    object.get(scope, key.into())
}

fn resolver_environment<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Option<Option<v8::Local<'s, v8::Object>>> {
    let global = scope.get_current_context().global(scope);
    let process = resolver_property(scope, global, "process")?;
    let Ok(process) = v8::Local::<v8::Object>::try_from(process) else {
        return Some(None);
    };
    let env = resolver_property(scope, process, "env")?;
    Some(v8::Local::<v8::Object>::try_from(env).ok())
}

fn resolver_env_string<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    env: v8::Local<'s, v8::Object>,
    name: &str,
) -> Option<Option<String>> {
    let value = resolver_property(scope, env, name)?;
    if value.is_undefined() {
        return Some(None);
    }
    value
        .to_string(scope)
        .map(|value| Some(value.to_rust_string_lossy(scope)))
}

fn resolver_runtime_flags(scope: &mut v8::PinScope) -> Option<RuntimeResolverFlags> {
    let (pnpm, vue) = match resolver_environment(scope)? {
        Some(env) => (
            resolver_env_string(scope, env, "TURBO_PNPM_ANCESTOR")?,
            resolver_env_string(scope, env, "TURBO_VUE")?,
        ),
        None => (None, None),
    };
    Some((
        crate::pnpm_ancestor::runtime_flag(pnpm.as_deref()),
        crate::vue::runtime_flag(vue.as_deref()),
    ))
}

fn native_require(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    rv: v8::ReturnValue,
) {
    let Some(_flags) = resolver_runtime_flags(scope) else {
        return;
    };
    native_require_scoped(scope, args, rv);
}

fn native_require_scoped(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let dir = args.get(0).to_rust_string_lossy(scope);
    let spec = args.get(1).to_rust_string_lossy(scope);
    let esm = native_require_esm_flag(scope, &args);
    if require_pre_resolve(scope, &mut rv, &dir, &spec) {
        return;
    }
    let Some(abs) = resolve_spec_as(&spec, Path::new(&dir), esm) else {
        require_unresolved(scope, &mut rv, &args, &dir, &spec);
        return;
    };
    let abs = query_mock_variant(&spec, abs);
    record_import_edge(scope, &args, &abs);
    // mocked? A registered mock is served from its cjs_exports below. Its exports stay while it
    // is registered (invalidate_importers never evicts a mocked module, turbo-test#31 item 2);
    // a mocks entry without them would load the real module rather than serve an empty `{}`.
    // (an entry the test put into require.cache is served like a mock)
    let put = CACHE_PUT.with(|c| c.borrow().contains(&abs));
    if require_bypass_mock_for_external(scope, &mut rv, &dir, &abs, put) {
        return;
    }
    let mocked = REGISTRY.with(|r| {
        let reg = r.borrow();
        (put || reg.mocks.contains_key(&abs)) && reg.cjs_exports.contains_key(&abs)
    });
    if !mocked && require_load_or_selected(scope, &mut rv, &args, &abs, &spec, esm) {
        return;
    }
    // a mock factory that threw: the import fails with its error (vitest)
    if let Some(e) = mock_factory_error(scope, &abs) {
        scope.throw_exception(e);
        return;
    }
    set_cjs_exports(scope, &mut rv, &abs);
}

/// Whether loading has already returned exports or thrown an error to the caller.
fn require_load_or_selected(
    scope: &mut v8::PinScope,
    rv: &mut v8::ReturnValue,
    args: &v8::FunctionCallbackArguments,
    abs: &Path,
    spec: &str,
    esm: bool,
) -> bool {
    if let Some(error) = mock_factory_error(scope, abs) {
        scope.throw_exception(error);
        return true;
    }
    require_selected_legacy(scope, rv, abs, spec, esm)
        || require_special(scope, rv, abs)
        || !require_load_for_kind(scope, rv, args, abs, spec)
}

/// Explicitly selected packages run in Node; failures never fall back to the host loader.
fn require_selected_legacy(
    scope: &mut v8::PinScope,
    rv: &mut v8::ReturnValue,
    abs: &Path,
    spec: &str,
    esm: bool,
) -> bool {
    if !legacy_module_selected(spec) || legacy_mocked(abs) {
        return false;
    }
    let exports = if esm && detect_kind(abs) == Kind::Esm {
        load_legacy_esm(scope, abs)
    } else {
        load_legacy_cjs(scope, abs)
    };
    if let Some(exports) = exports {
        rv.set(exports);
    }
    true
}

fn legacy_module_selected(spec: &str) -> bool {
    crate::legacy_addon_bridge::enabled() && legacy_package_selected(spec)
}

fn legacy_package_selected(spec: &str) -> bool {
    let spec = legacy_bare_specifier(spec);
    if spec.contains('?') {
        return false;
    }
    std::env::var("TURBO_LEGACY_ADDON_PACKAGES")
        .ok()
        .is_some_and(|packages| {
            packages
                .split(',')
                .map(str::trim)
                .any(|entry| legacy_selection_matches(entry, spec))
        })
}

fn legacy_bare_specifier(spec: &str) -> &str {
    use crate::esm_cjs::{NODE_QUERY, NS_QUERY, STAR_QUERY};
    [NODE_QUERY, NS_QUERY, STAR_QUERY]
        .iter()
        .find_map(|suffix| spec.strip_suffix(suffix))
        .unwrap_or(spec)
}

fn legacy_selection_matches(entry: &str, spec: &str) -> bool {
    valid_legacy_selector(entry)
        && (spec == entry
            || spec
                .strip_prefix(entry)
                .is_some_and(|tail| tail.starts_with('/')))
}

fn valid_legacy_selector(entry: &str) -> bool {
    if entry.is_empty() || entry.starts_with('.') || entry.starts_with('/') {
        return false;
    }
    if entry.contains('\\') || entry.contains(':') {
        return false;
    }
    !entry.starts_with('@') || entry.split('/').nth(1).is_some_and(|name| !name.is_empty())
}

fn legacy_mocked(abs: &Path) -> bool {
    REGISTRY.with(|registry| registry.borrow().mocks.contains_key(abs))
        || CACHE_PUT.with(|cache| cache.borrow().contains(abs))
}

fn legacy_load_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    name: &str,
) -> Option<v8::Local<'s, v8::Function>> {
    let global = scope.get_current_context().global(scope);
    let key = v8::String::new(scope, "__ttLegacyAddonBridge")?;
    let bridge = v8::Local::<v8::Object>::try_from(global.get(scope, key.into())?).ok()?;
    let key = v8::String::new(scope, name)?;
    v8::Local::<v8::Function>::try_from(bridge.get(scope, key.into())?).ok()
}

fn legacy_load_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: &Path,
    method: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    let Some(load) = legacy_load_function(scope, method) else {
        throw(scope, "legacy addon bridge is unavailable");
        return None;
    };
    let path = v8::String::new(scope, &abs.to_string_lossy())?;
    let receiver = v8::undefined(scope).into();
    load.call(scope, receiver, &[path.into()])
}

fn load_legacy_cjs<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: &Path,
) -> Option<v8::Local<'s, v8::Value>> {
    if let Some(value) = REGISTRY.with(|registry| registry.borrow().cjs_exports.get(abs).cloned()) {
        return Some(v8::Local::new(scope, &value));
    }
    let exports = legacy_load_value(scope, abs, "load")?;
    let global = scope.get_current_context().global(scope);
    register_cjs_exports(scope, global, abs, exports)?;
    Some(exports)
}

fn load_legacy_esm<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: &Path,
) -> Option<v8::Local<'s, v8::Value>> {
    if let Some(value) = REGISTRY.with(|registry| {
        registry
            .borrow()
            .legacy_esm
            .get(abs)
            .map(|entry| entry.exports.clone())
    }) {
        return Some(v8::Local::new(scope, &value));
    }
    let exports = legacy_load_value(scope, abs, "loadImport")?;
    register_legacy_esm(scope, abs, exports)?;
    Some(exports)
}

fn prepare_selected_legacy(scope: &mut v8::PinScope, abs: &Path, spec: &str) -> Option<()> {
    if !legacy_module_selected(spec) || legacy_mocked(abs) {
        return Some(());
    }
    match detect_kind(abs) {
        Kind::Esm => load_legacy_esm(scope, abs).map(|_| ()),
        Kind::Cjs => load_legacy_cjs(scope, abs).map(|_| ()),
    }
}

fn register_legacy_esm(
    scope: &mut v8::PinScope,
    abs: &Path,
    exports: v8::Local<v8::Value>,
) -> Option<()> {
    let global = scope.get_current_context().global(scope);
    let names = object_keys(scope, global, exports);
    let keys: Option<Vec<_>> = names
        .iter()
        .map(|name| v8::String::new(scope, name))
        .collect();
    let module_name = v8::String::new(scope, &abs.to_string_lossy())?;
    let module = v8::Module::create_synthetic_module(scope, module_name, &keys?, legacy_esm_eval);
    let hash = module.get_identity_hash().get();
    let entry = LegacyEsmModule {
        exports: v8::Global::new(scope, exports),
        module: v8::Global::new(scope, module),
        names,
    };
    REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        registry.legacy_esm.insert(abs.to_path_buf(), entry);
        registry.path_by_hash.insert(hash, abs.to_path_buf());
    });
    Some(())
}

fn legacy_esm_eval<'s>(
    context: v8::Local<'s, v8::Context>,
    module: v8::Local<v8::Module>,
) -> Option<v8::Local<'s, v8::Value>> {
    v8::callback_scope!(unsafe scope, context);
    let (exports, names) = REGISTRY
        .with(|registry| {
            let registry = registry.borrow();
            let path = registry
                .path_by_hash
                .get(&module.get_identity_hash().get())?;
            let entry = registry.legacy_esm.get(path)?;
            Some((entry.exports.clone(), entry.names.clone()))
        })
        .or_else(|| throw_none(scope, "legacy addon module was unloaded"))?;
    let exports = v8::Local::new(scope, &exports);
    let exports = v8::Local::<v8::Object>::try_from(exports).ok()?;
    set_legacy_esm_values(scope, module, exports, &names)?;
    resolved_synthetic_eval(scope)
}

fn set_legacy_esm_values(
    scope: &mut v8::PinScope,
    module: v8::Local<v8::Module>,
    values: v8::Local<v8::Object>,
    names: &[String],
) -> Option<()> {
    for name in names {
        let key = v8::String::new(scope, name)?;
        if values.has_own_property(scope, key.into()) == Some(true) {
            let value = values.get(scope, key.into())?;
            module.set_synthetic_module_export(scope, key, value)?;
        }
    }
    Some(())
}

fn legacy_bindings_changed(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let path = PathBuf::from(args.get(0).to_rust_string_lossy(scope));
    let Some((module, names)) = REGISTRY.with(|registry| {
        registry
            .borrow()
            .legacy_esm
            .get(&path)
            .map(|entry| (entry.module.clone(), entry.names.clone()))
    }) else {
        rv.set_bool(true);
        return;
    };
    let module = v8::Local::new(scope, &module);
    if !matches!(
        module.get_status(),
        v8::ModuleStatus::Evaluating | v8::ModuleStatus::Evaluated
    ) {
        rv.set_bool(true);
        return;
    }
    let Ok(values) = v8::Local::<v8::Object>::try_from(args.get(1)) else {
        throw(scope, "invalid legacy addon module binding update");
        return;
    };
    rv.set_bool(set_legacy_esm_values(scope, module, values, &names).is_some());
}

/// Importer module kind (ESM vs CJS) selects the export conditions for resolution. Defaults to ESM.
fn native_require_esm_flag(scope: &mut v8::PinScope, args: &v8::FunctionCallbackArguments) -> bool {
    let a = args.get(2);
    if a.is_undefined() {
        true
    } else {
        a.boolean_value(scope)
    }
}

/// A package's own `require()` sees no `vi.mock`: vitest loads an external through Node, which
/// never consults the mock registry (turbo-test#135). When the current importer is such a
/// node_modules package and `abs` has a registered mock, this serves the REAL module's exports
/// and returns `true`. `put` entries (the test put the key into `require.cache`) opt out and
/// keep the mock.
fn require_bypass_mock_for_external(
    scope: &mut v8::PinScope,
    rv: &mut v8::ReturnValue,
    dir: &str,
    abs: &Path,
    put: bool,
) -> bool {
    if put
        || !dir.contains("/node_modules/")
        || inlined_dep(Path::new(dir))
        || !REGISTRY.with(|r| r.borrow().mocks.contains_key(abs))
    {
        return false;
    }
    actual_exports(scope, abs)
        .map(|g| rv.set(v8::Local::new(scope, &g)))
        .is_some()
}

/// Load the module at `abs` on the CJS or ESM path (deciding by `mr_enabled()` and `detect_kind`).
/// Returns `false` when the load errored (the exception is already set / returned) and
/// `native_require` must stop; `true` when loading succeeded and the caller should serve its
/// exports.
fn require_load_for_kind(
    scope: &mut v8::PinScope,
    rv: &mut v8::ReturnValue,
    args: &v8::FunctionCallbackArguments,
    abs: &Path,
    spec: &str,
) -> bool {
    if mr_enabled() || detect_kind(abs) == Kind::Cjs {
        return require_load_cjs(scope, args, abs, spec);
    }
    require_load_esm(scope, rv, abs, spec);
    false
}

/// Set `rv` to the registered CJS exports of `key`; whether there were any.
fn set_cjs_exports(scope: &mut v8::PinScope, rv: &mut v8::ReturnValue, key: &Path) -> bool {
    REGISTRY
        .with(|r| r.borrow().cjs_exports.get(key).cloned())
        .map(|g| rv.set(v8::Local::new(scope, &g)))
        .is_some()
}

/// `native_require` pre-resolution fast paths: node builtins / the test API / lazy stubs, and
/// `jest.mock(spec, factory, { virtual: true })` mocks (keyed by the raw spec + importer dir,
/// never resolved). Returns true when one of them served the require.
fn require_pre_resolve(
    scope: &mut v8::PinScope,
    rv: &mut v8::ReturnValue,
    dir: &str,
    spec: &str,
) -> bool {
    require_builtin(scope, rv, dir, spec) || require_virtual(scope, rv, dir, spec)
}

/// `native_require` of a node builtin: its registered mock when one applies (an app module's
/// require; a node_modules package's own require keeps the real builtin, as for any mocked
/// module: turbo-test#135, #405), else the shimmed module object.
fn require_node_builtin(scope: &mut v8::PinScope, rv: &mut v8::ReturnValue, dir: &str, spec: &str) {
    if let Some(mock) = applicable_builtin_mock_key(dir, spec) {
        // a mock factory that threw: the require fails with its error
        if let Some(e) = mock_factory_error(scope, &mock) {
            scope.throw_exception(e);
            return;
        }
        set_cjs_exports(scope, rv, &mock);
        return;
    }
    ensure_node_builtin(scope, spec);
    let key = PathBuf::from(format!("<node:{spec}>"));
    set_cjs_exports(scope, rv, &key);
}

/// CJS builtin factories also cover the alternate node: spelling, including virtual mocks.
fn applicable_builtin_mock_key(dir: &str, spec: &str) -> Option<PathBuf> {
    let regular = builtin_mock_key(spec);
    if builtin_mock_applies(dir, &regular) {
        return Some(regular);
    }
    let virtual_key = virtual_mock_key(dir, spec);
    builtin_mock_applies(dir, &virtual_key).then_some(virtual_key)
}

/// Whether the builtin mock `key` serves a require from `dir`: it is registered (with exports)
/// and the importer is app code or a `server.deps.inline` package.
fn builtin_mock_applies(dir: &str, key: &Path) -> bool {
    let external = dir.contains("/node_modules/") && !inlined_dep(Path::new(dir));
    !external
        && REGISTRY.with(|r| {
            let reg = r.borrow();
            reg.mocks.contains_key(key) && reg.cjs_exports.contains_key(key)
        })
}

/// `native_require` of a `jest.mock(spec, factory, { virtual: true })` mock: served keyed by the
/// raw spec + importer dir, skipping module resolution (true if served).
fn require_virtual(
    scope: &mut v8::PinScope,
    rv: &mut v8::ReturnValue,
    dir: &str,
    spec: &str,
) -> bool {
    let Some(key) = registered_virtual_mock_key(dir, spec) else {
        return false;
    };
    set_cjs_exports(scope, rv, &key);
    true
}

fn registered_virtual_mock_key(dir: &str, spec: &str) -> Option<PathBuf> {
    let key = virtual_mock_key(dir, spec);
    REGISTRY
        .with(|registry| registry.borrow().cjs_exports.contains_key(&key))
        .then_some(key)
}

/// `native_require` of a node builtin, the test API or a lazy-stubbed barrel (true if served).
fn require_builtin(
    scope: &mut v8::PinScope,
    rv: &mut v8::ReturnValue,
    dir: &str,
    spec: &str,
) -> bool {
    // node builtins (fs/path/module/...) -> shimmed module objects (or their mock)
    if is_node_builtin(spec) {
        require_node_builtin(scope, rv, dir, spec);
        return true;
    }
    // vitest / @jest/globals builtin (describe/it/expect/vi/jest from globals) — never load the
    // real package.
    if is_test_api_module(spec) {
        ensure_vitest_builtin(scope);
        set_cjs_exports(scope, rv, &vitest_key());
        return true;
    }
    // Layer B: configured barrel (TURBO_LAZY_STUBS) -> lazy Proxy namespace, never resolved or
    // evaluated. Falls through to the real load if the stub factory fails.
    if let Some((key, def)) = lazy_stub_match(spec) {
        if let Some(ns) = ensure_lazy_stub(scope, &key, def.as_deref()) {
            rv.set(ns);
            return true;
        }
    }
    false
}

/// `native_require` of a specifier that does not resolve: a stub inside node_modules, else
/// vitest's import error / Node's MODULE_NOT_FOUND.
fn require_unresolved(
    scope: &mut v8::PinScope,
    rv: &mut v8::ReturnValue,
    args: &v8::FunctionCallbackArguments,
    dir: &str,
    spec: &str,
) {
    // A node_modules module requiring something unresolvable in this env (a sibling
    // package.json via "..", an optional dep) — return a stub so it doesn't crash. Keyed by a
    // synthetic path so repeats hit the cache.
    if stub_failed_deps() && dir.contains("/node_modules/") {
        let key = PathBuf::from(format!("<unresolved:{dir}:{spec}>"));
        if REGISTRY.with(|r| !r.borrow().cjs_exports.contains_key(&key)) {
            let _ = register_node_stub(scope, &key);
        }
        if set_cjs_exports(scope, rv, &key) {
            return;
        }
    }
    // the module runner's form of a static import: vitest's import error (turbo-test#108)
    let importer = args.get(3);
    let importer_path = (importer.is_string()).then(|| importer.to_rust_string_lossy(scope));
    let imported = importer_path.as_ref().is_some_and(|f| {
        std::fs::read_to_string(f)
            .is_ok_and(|src| crate::parse_error::imports_statically(Path::new(f), &src, spec))
    });
    if let (true, Some(f)) = (imported, &importer_path) {
        let root = std::env::current_dir().unwrap_or_default();
        let (message, code) = import_not_found(spec, f, &root, true);
        throw_with_code(scope, &message, code);
    } else {
        throw_module_not_found(scope, spec, importer);
    }
}

/// Record the import edge (imported <- importer) for mock-graph invalidation under reuse.
fn record_import_edge(scope: &mut v8::PinScope, args: &v8::FunctionCallbackArguments, abs: &Path) {
    if reuse_isolate_enabled() {
        let importer = args.get(3);
        if !importer.is_undefined() {
            let imp = PathBuf::from(importer.to_rust_string_lossy(scope));
            REGISTRY.with(|r| {
                r.borrow_mut()
                    .import_edges
                    .entry(abs.to_path_buf())
                    .or_default()
                    .insert(imp);
            });
        }
    }
}

/// `native_require` of a module mid-load (circular), an asset / JSON stub or a native addon
/// (true if handled).
fn require_special(scope: &mut v8::PinScope, rv: &mut v8::ReturnValue, abs: &Path) -> bool {
    if serve_circular_module(scope, rv, abs) {
        return true;
    }
    // CSS/asset/JSON imports -> stub via load_dep (CSS-module proxy / vite's asset string / parsed
    // JSON value)
    if is_asset_like(abs) {
        load_dep(scope, abs);
        set_cjs_exports(scope, rv, abs);
        return true;
    }
    // native addon (.node) -> load via the Node-API host
    if abs.extension().and_then(|e| e.to_str()) == Some("node") {
        require_addon(scope, rv, abs);
        return true;
    }
    false
}

fn is_asset_like(abs: &Path) -> bool {
    is_asset(abs)
        || crate::vite_asset::is_asset_id(abs)
        || abs.extension().and_then(|e| e.to_str()) == Some("json")
}

/// Circular dependency: module `abs` is mid-execution → return its live (partial) exports.
fn serve_circular_module(scope: &mut v8::PinScope, rv: &mut v8::ReturnValue, abs: &Path) -> bool {
    let Some(modg) = REGISTRY.with(|r| r.borrow().loading.get(abs).cloned()) else {
        return false;
    };
    let mod_obj = v8::Local::new(scope, &modg);
    if let Some(ek) = v8::String::new(scope, "exports") {
        if let Some(exp) = mod_obj.get(scope, ek.into()) {
            rv.set(exp);
        }
    }
    true
}

/// `native_require` of a native addon (.node), via the Node-API host.
fn require_addon(scope: &mut v8::PinScope, rv: &mut v8::ReturnValue, abs: &Path) {
    let cached = REGISTRY.with(|r| r.borrow().cjs_exports.get(abs).cloned());
    let g = match cached {
        Some(g) => g,
        None => match crate::napi_host::load_addon(scope, abs) {
            Ok(g) => {
                REGISTRY.with(|r| {
                    r.borrow_mut()
                        .cjs_exports
                        .insert(abs.to_path_buf(), g.clone())
                });
                g
            }
            Err(e) => {
                // A native addon that won't dlopen in this env (e.g. fsevents on a CI box, or
                // an arch mismatch) — stub it so an optional require() (chokidar's fsevents)
                // doesn't take the file down.
                if stub_failed_deps() && register_node_stub(scope, abs).is_some() {
                    set_cjs_exports(scope, rv, abs);
                    return;
                }
                throw(scope, &format!("native addon {}: {e}", abs.display()));
                return;
            }
        },
    };
    rv.set(v8::Local::new(scope, &g));
}

/// `native_require`'s CJS load (MR: everything loads as CJS so imports are live + mockable).
/// True when its exports (or a stub) are to be served; false when an error was thrown.
fn require_load_cjs(
    scope: &mut v8::PinScope,
    args: &v8::FunctionCallbackArguments,
    abs: &Path,
    spec: &str,
) -> bool {
    let (loaded, cause) = {
        let tc = std::pin::pin!(v8::TryCatch::new(scope));
        let tc = &mut tc.init();
        let ok = load_cjs(tc, abs, true).is_some();
        let cause = if ok {
            None
        } else {
            tc.exception().map(|e| v8::Global::new(tc, e))
        };
        (ok, cause)
    };
    if loaded {
        return true;
    }
    // A node_modules dep that can't load in the shimmed env -> stub it (don't crash the
    // importer). App modules still hard-fail (a real bug there must surface).
    if abs.to_string_lossy().contains("/node_modules/")
        && stub_failed_deps()
        && register_node_stub(scope, abs).is_some()
    {
        // fall through to return the stub
        return true;
    }
    // The module's own error (body throw, compile error) propagates, as in Node; a
    // load that failed without one (unreadable / untransformable) gets a generic error.
    match cause {
        Some(e) => {
            let e = v8::Local::new(scope, &e);
            let e = as_import_compile_error(scope, args, abs, spec, e);
            mark_propagated_cjs_error(scope, e);
            scope.throw_exception(e);
        }
        None => throw(scope, &format!("failed to load {spec}")),
    }
    false
}

/// A module that did not compile, imported statically: vitest's import fails with vite's parse
/// error, where a require() fails as Node's (turbo-test#108). Else `e` unchanged.
fn as_import_compile_error<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments,
    abs: &Path,
    spec: &str,
    mut e: v8::Local<'s, v8::Value>,
) -> v8::Local<'s, v8::Value> {
    let compile = COMPILE_EXC.with(|c| c.borrow().clone());
    if let Some((c, _)) = compile.filter(|(_, m)| *m == abs) {
        let importer = args.get(3);
        let imported = importer.is_string() && {
            let f = importer.to_rust_string_lossy(scope);
            std::fs::read_to_string(&f)
                .is_ok_and(|src| crate::parse_error::imports_statically(Path::new(&f), &src, spec))
        };
        if imported && v8::Local::new(scope, &c).strict_equals(e) {
            e = vite_compile_error(scope, abs, e);
            let g = v8::Global::new(scope, e);
            COMPILE_EXC.with(|c| *c.borrow_mut() = Some((g, abs.to_path_buf())));
        }
    }
    e
}

/// require() of ESM (Node 22+ behavior): load + instantiate + evaluate, return the module
/// namespace as the require() result. Handles CJS->ESM requires (e.g. tslib).
fn require_load_esm(scope: &mut v8::PinScope, rv: &mut v8::ReturnValue, abs: &Path, spec: &str) {
    let Some(module) = load_graph(scope, abs) else {
        if abs.to_string_lossy().contains("/node_modules/")
            && stub_failed_deps()
            && register_node_stub(scope, abs).is_some()
        {
            set_cjs_exports(scope, rv, abs);
            return;
        }
        throw(scope, &format!("failed to load ESM {spec}"));
        return;
    };
    if module.get_status() == v8::ModuleStatus::Uninstantiated
        && module.instantiate_module(scope, resolve_callback) != Some(true)
    {
        throw(scope, &format!("failed to instantiate ESM {spec}"));
        return;
    }
    if module.get_status() == v8::ModuleStatus::Instantiated {
        let _ = module.evaluate(scope);
        scope.perform_microtask_checkpoint();
    }
    rv.set(module.get_module_namespace());
}

/// __ttRegisterMock(dir, spec, exports): register a mock immediately (vi.mock hoisting). The
/// factory ran in the calling module's scope, so `exports` already closes over the right vars.
/// The mock-registry key for `spec` imported from `dir`: its resolved path, plus the `?query`
/// when it has one. vitest keys mocks by module id, so `vi.mock('./x.js?raw', ...)` is a module
/// of its own and must not replace `./x.js`'s mock (turbo-test#39 item 2) — resolution itself
/// strips the query to find the file.
fn mock_key(spec: &str, dir: &Path) -> Option<PathBuf> {
    let abs = resolve_spec(spec, dir)?;
    Some(match spec.split_once('?') {
        Some((_, query)) => PathBuf::from(format!("{}?{query}", abs.display())),
        None => abs,
    })
}

/// The mock-registry key of a node builtin: one for both spellings (`fs` / `node:fs`), so a mock
/// of either serves both, as jest's and vitest's do (turbo-test#405). It is not the builtin's own
/// `<node:..>` key, which keeps the real module for requireActual / importActual.
fn builtin_mock_key(spec: &str) -> PathBuf {
    PathBuf::from(format!(
        "<mock:node:{}>",
        spec.strip_prefix("node:").unwrap_or(spec)
    ))
}

/// The mock-registry key the runtime's mock calls (register, resolve, unmock, the async drain
/// and the entry prepass) use: a builtin's `builtin_mock_key`, else `mock_key`.
fn runtime_mock_key(spec: &str, dir: &Path) -> Option<PathBuf> {
    if is_node_builtin(spec) {
        return Some(builtin_mock_key(spec));
    }
    mock_key(spec, dir)
}

/// The registry key an import of `spec` (resolved to `abs`) uses: the query-suffixed key when a
/// mock is registered under it (see mock_key), else the module's own path.
fn query_mock_variant(spec: &str, abs: PathBuf) -> PathBuf {
    let Some((_, query)) = spec.split_once('?') else {
        return abs;
    };
    let key = PathBuf::from(format!("{}?{query}", abs.display()));
    // vite's `?raw` / `?url` / asset-with-query ids are modules of their own (turbo-test#148)
    if REGISTRY.with(|r| r.borrow().mocks.contains_key(&key))
        || crate::vite_asset::is_asset_id(&key)
    {
        key
    } else {
        abs
    }
}

fn native_register_mock(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    rv: v8::ReturnValue,
) {
    let Some(_flags) = resolver_runtime_flags(scope) else {
        return;
    };
    native_register_mock_scoped(scope, args, rv);
}

fn native_register_mock_scoped(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    _rv: v8::ReturnValue,
) {
    let dir = args.get(0).to_rust_string_lossy(scope);
    let spec = args.get(1).to_rust_string_lossy(scope);
    let exports = args.get(2);
    if exports.is_undefined() {
        return;
    }
    if let Some(key) = runtime_mock_key(&spec, Path::new(&dir)) {
        register_mock_value(scope, &key, exports);
    }
}

/// `jest.mock(spec, factory, { virtual: true })`: register the factory's exports without
/// resolving the spec. `require(spec)` looks the mock up here before resolving, so the spec never
/// needs to point at a real file. The key is jest-resolve's `getModulePath`: a spec starting with
/// `.` is the path it names from `dir` (lexically, extension as written), any other (absolute or
/// bare) is itself, so every module reaching that path gets the mock (turbo-test#405).
fn virtual_mock_key(dir: &str, spec: &str) -> PathBuf {
    let spec = if is_node_builtin(spec) {
        spec.strip_prefix("node:").unwrap_or(spec)
    } else {
        spec
    };
    let path = if spec.starts_with('.') {
        normalize_path(&Path::new(dir).join(spec))
            .to_string_lossy()
            .into_owned()
    } else {
        spec.to_string()
    };
    PathBuf::from(format!("<virtual:{path}>"))
}

fn native_register_virtual_mock(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    _rv: v8::ReturnValue,
) {
    let dir = args.get(0).to_rust_string_lossy(scope);
    let spec = args.get(1).to_rust_string_lossy(scope);
    let exports = args.get(2);
    let key = virtual_mock_key(&dir, &spec);
    register_mock_value(scope, &key, exports);
}

/// Whether `dir` lies in a package the config's `server.deps.inline` names (TURBO_DEPS_INLINE,
/// `*` = all): vitest runs such a package through its module runner, so its own imports see
/// vi.mock like app code's (turbo-test#216). The owner is the package after the LAST
/// `node_modules` (a scoped name takes two components).
fn inlined_dep(dir: &Path) -> bool {
    let Ok(list) = std::env::var("TURBO_DEPS_INLINE") else {
        return false;
    };
    let s = dir.to_string_lossy();
    let Some(i) = s.rfind("/node_modules/") else {
        return false;
    };
    let mut parts = s[i + "/node_modules/".len()..].split('/');
    let first = parts.next().unwrap_or_default();
    let owner = match (first.starts_with('@'), parts.next()) {
        (true, Some(name)) => format!("{first}/{name}"),
        _ => first.to_string(),
    };
    list.split('\u{1f}').any(|n| n == "*" || n == owner)
}

/// The REAL exports of `abs`, never a registered mock: vi.importActual / importOriginal, and a
/// package's own require() of a mocked module (turbo-test#135).
fn actual_exports(scope: &mut v8::PinScope, abs: &Path) -> Option<v8::Global<v8::Value>> {
    // importActual/importOriginal returns the REAL module, NOT a registered mock (else a factory
    // doing `mockImplementation(actual.fn)` points the spy at itself → infinite recursion).
    // Prefer the genuine exports cached when the real module was loaded (no re-run → no dual
    // instances of singletons like react-query). If never really loaded, load it once with the
    // mock records temporarily removed, then restore them.
    if let Some(g) = REGISTRY.with(|r| r.borrow().real_exports.get(abs).cloned()) {
        return Some(g);
    }
    let saved = REGISTRY.with(|r| {
        let mut reg = r.borrow_mut();
        if reg.mocks.contains_key(abs) {
            let m = reg.mocks.remove(abs);
            let e = reg.cjs_exports.remove(abs);
            let s = reg.cjs_synth_by_path.remove(abs);
            let n = reg.cjs_export_names.remove(abs);
            Some((m, e, s, n))
        } else {
            None
        }
    });
    let _ = load_cjs(scope, abs, true);
    let real = REGISTRY.with(|r| {
        r.borrow()
            .real_exports
            .get(abs)
            .cloned()
            .or_else(|| r.borrow().cjs_exports.get(abs).cloned())
    });
    if let Some((m, e, s, n)) = saved {
        REGISTRY.with(|r| {
            let mut reg = r.borrow_mut();
            if let Some(m) = m {
                reg.mocks.insert(abs.to_path_buf(), m);
            }
            if let Some(e) = e {
                reg.cjs_exports.insert(abs.to_path_buf(), e);
            }
            if let Some(s) = s {
                reg.cjs_synth_by_path.insert(abs.to_path_buf(), s);
            }
            if let Some(n) = n {
                reg.cjs_export_names.insert(abs.to_path_buf(), n);
            }
        });
    }
    real
}

/// __ttImportActual(dir, spec): load the REAL module (for vi.importActual / importOriginal in
/// partial mocks like `{ ...await vi.importActual('@tanstack/react-query'), useQueryClient }`)
/// and return its exports object so the factory can spread the real named exports.
fn native_import_actual(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    rv: v8::ReturnValue,
) {
    let Some(_flags) = resolver_runtime_flags(scope) else {
        return;
    };
    native_import_actual_scoped(scope, args, rv);
}

fn native_import_actual_scoped(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let dir = args.get(0).to_rust_string_lossy(scope);
    let spec = args.get(1).to_rust_string_lossy(scope);
    if is_node_builtin(&spec) {
        ensure_node_builtin(scope, &spec);
        let key = PathBuf::from(format!("<node:{spec}>"));
        if let Some(g) = REGISTRY.with(|r| r.borrow().cjs_exports.get(&key).cloned()) {
            rv.set(v8::Local::new(scope, &g));
        }
        return;
    }
    let Some(abs) = resolve_spec(&spec, Path::new(&dir)) else {
        throw_module_not_found(scope, &spec, args.get(0));
        return;
    };
    if let Some(g) = actual_exports(scope, &abs) {
        rv.set(v8::Local::new(scope, &g));
    }
}

/// __ttResolveSpec(dir, spec): the mock-registry key of `spec` from `dir` (its absolute path,
/// `?query` kept; undefined when it does not resolve). runtime.js keys the entry prepass's
/// once-only factories by it.
fn native_resolve_spec(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    rv: v8::ReturnValue,
) {
    let Some(_flags) = resolver_runtime_flags(scope) else {
        return;
    };
    native_resolve_spec_scoped(scope, args, rv);
}

fn native_resolve_spec_scoped(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let dir = args.get(0).to_rust_string_lossy(scope);
    let spec = args.get(1).to_rust_string_lossy(scope);
    if let Some(abs) = runtime_mock_key(&spec, Path::new(&dir)) {
        if let Some(v) = v8::String::new(scope, &abs.to_string_lossy()) {
            rv.set(v.into());
        }
    }
}

/// __ttUnmock(dir, spec): vi.unmock()/doUnmock() — remove a registered mock + its loaded module
/// so the next import loads the REAL module.
fn native_unmock(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    rv: v8::ReturnValue,
) {
    let Some(_flags) = resolver_runtime_flags(scope) else {
        return;
    };
    native_unmock_scoped(scope, args, rv);
}

fn remove_cached_mock(registry: &mut Registry, path: &Path) {
    registry.mocks.remove(path);
    registry.cjs_exports.remove(path);
    registry.real_exports.remove(path);
    registry.real_esm.remove(path);
    registry.cjs_lazy.remove(path);
    registry.cjs_synth_by_path.remove(path);
    registry.cjs_export_names.remove(path);
    registry.esm_by_path.remove(path);
}

fn native_unmock_scoped(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    _rv: v8::ReturnValue,
) {
    let dir = args.get(0).to_rust_string_lossy(scope);
    let spec = args.get(1).to_rust_string_lossy(scope);
    let virtual_key = virtual_mock_key(&dir, &spec);
    let keys = runtime_mock_key(&spec, Path::new(&dir))
        .into_iter()
        .chain(std::iter::once(virtual_key));
    REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        for key in keys {
            remove_cached_mock(&mut registry, &key);
        }
    });
}

fn is_virtual_mock_path(path: &Path) -> bool {
    path.to_string_lossy().starts_with("<virtual:")
}

fn isolated_registry_path(path: &Path, registry: &Registry, virtual_scope: bool) -> bool {
    if is_virtual_mock_path(path) {
        return virtual_scope;
    }
    (is_app_path(path) || (virtual_scope && !path.to_string_lossy().starts_with('<')))
        && !registry.mocks.contains_key(path)
}

// Jest also isolates native ESM records that never entered the CommonJS cache.
fn take_jest_esm_modules(registry: &mut Registry) -> HashMap<PathBuf, v8::Global<v8::Module>> {
    let paths: Vec<_> = registry
        .esm_by_path
        .keys()
        .filter(|path| isolated_registry_path(path, registry, true))
        .cloned()
        .collect();
    paths
        .into_iter()
        .filter_map(|path| {
            registry
                .esm_by_path
                .remove(&path)
                .map(|module| (path, module))
        })
        .collect()
}

/// __ttResetModules(): vi.resetModules() — drop loaded APP modules so the next import re-runs
/// them (with any vi.doMock now in effect). Keeps node_modules (react/singletons) and the mock
/// registry, so re-imports re-apply mocks + reuse the one shared react instance.
fn native_reset_modules(
    _scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    _rv: v8::ReturnValue,
) {
    let virtual_scope = args.get(0).is_true();
    REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        let paths: Vec<PathBuf> = registry
            .cjs_synth_by_path
            .keys()
            .chain(registry.cjs_exports.keys())
            .filter(|path| isolated_registry_path(path, &registry, virtual_scope))
            .cloned()
            .collect();
        for path in paths {
            remove_cached_mock(&mut registry, &path);
        }
        if virtual_scope {
            take_jest_esm_modules(&mut registry);
        }
    });
}

/// Snapshot of the app-level registry entries for isolateModules save/restore (#336).
struct RegistrySnapshot {
    virtual_scope: bool,
    virtual_mocks: HashMap<PathBuf, String>,
    cjs_exports: HashMap<PathBuf, v8::Global<v8::Value>>,
    cjs_lazy: HashMap<PathBuf, v8::Global<v8::Function>>,
    real_esm: HashMap<PathBuf, v8::Global<v8::Module>>,
    real_exports: HashMap<PathBuf, v8::Global<v8::Value>>,
    cjs_synth_by_path: HashMap<PathBuf, v8::Global<v8::Module>>,
    cjs_export_names: HashMap<PathBuf, Vec<String>>,
    esm_by_path: HashMap<PathBuf, v8::Global<v8::Module>>,
}

thread_local! {
    /// The CJS modules executing on this thread, outermost first: Node's require stack.
    static REQUIRE_STACK: RefCell<Vec<PathBuf>> = const { RefCell::new(Vec::new()) };
    /// The paths whose require.cache entry the test put there: require() serves them as is.
    static CACHE_PUT: RefCell<std::collections::HashSet<PathBuf>> = RefCell::default();
    /// Stack of saved registry snapshots for isolateModules(Async) (#336).
    static REGISTRY_STACK: RefCell<Vec<RegistrySnapshot>> = const { RefCell::new(Vec::new()) };
}

fn is_app_path(p: &std::path::Path) -> bool {
    let text = p.to_string_lossy();
    !text.contains("node_modules") && !text.starts_with('<')
}

fn copy_virtual_module_snapshot(registry: &Registry, snapshot: &mut RegistrySnapshot, path: &Path) {
    if let Some(value) = registry.cjs_exports.get(path).cloned() {
        snapshot.cjs_exports.insert(path.to_path_buf(), value);
    }
    if let Some(value) = registry.real_exports.get(path).cloned() {
        snapshot.real_exports.insert(path.to_path_buf(), value);
    }
    if let Some(value) = registry.cjs_synth_by_path.get(path).cloned() {
        snapshot.cjs_synth_by_path.insert(path.to_path_buf(), value);
    }
    if let Some(value) = registry.cjs_export_names.get(path).cloned() {
        snapshot.cjs_export_names.insert(path.to_path_buf(), value);
    }
    if let Some(value) = registry.esm_by_path.get(path).cloned() {
        snapshot.esm_by_path.insert(path.to_path_buf(), value);
    }
}

fn snapshot_virtual_modules(registry: &Registry, snapshot: &mut RegistrySnapshot) {
    if !snapshot.virtual_scope {
        return;
    }
    for (path, tag) in registry
        .mocks
        .iter()
        .filter(|(path, _)| is_virtual_mock_path(path))
    {
        snapshot.virtual_mocks.insert(path.clone(), tag.clone());
        copy_virtual_module_snapshot(registry, snapshot, path);
    }
}

fn snapshot_jest_esm_modules(registry: &mut Registry, snapshot: &mut RegistrySnapshot) {
    if snapshot.virtual_scope {
        snapshot.esm_by_path.extend(take_jest_esm_modules(registry));
    }
}

fn transfer_registry_entry<T>(
    from: &mut HashMap<PathBuf, T>,
    to: &mut HashMap<PathBuf, T>,
    path: &Path,
) {
    if let Some(value) = from.remove(path) {
        to.insert(path.to_path_buf(), value);
    }
}
fn take_module_snapshot(registry: &mut Registry, snapshot: &mut RegistrySnapshot, path: &Path) {
    transfer_registry_entry(&mut registry.cjs_exports, &mut snapshot.cjs_exports, path);
    transfer_registry_entry(&mut registry.real_exports, &mut snapshot.real_exports, path);
    transfer_registry_entry(
        &mut registry.cjs_synth_by_path,
        &mut snapshot.cjs_synth_by_path,
        path,
    );
    transfer_registry_entry(
        &mut registry.cjs_export_names,
        &mut snapshot.cjs_export_names,
        path,
    );
    transfer_registry_entry(&mut registry.esm_by_path, &mut snapshot.esm_by_path, path);
    transfer_registry_entry(&mut registry.cjs_lazy, &mut snapshot.cjs_lazy, path);
    transfer_registry_entry(&mut registry.real_esm, &mut snapshot.real_esm, path);
}

/// __ttSaveModules(): snapshot and remove app-level registry entries (save before isolation).
fn native_save_modules(
    _scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    _rv: v8::ReturnValue,
) {
    REGISTRY.with(|r| {
        let mut reg = r.borrow_mut();
        let app: Vec<PathBuf> = reg
            .cjs_synth_by_path
            .keys()
            .chain(reg.cjs_exports.keys())
            .filter(|p| {
                !is_virtual_mock_path(p) && isolated_registry_path(p, &reg, args.get(0).is_true())
            })
            .cloned()
            .collect();
        let mut snap = RegistrySnapshot {
            virtual_scope: args.get(0).is_true(),
            virtual_mocks: HashMap::new(),
            cjs_lazy: HashMap::new(),
            real_esm: HashMap::new(),
            cjs_exports: HashMap::new(),
            real_exports: HashMap::new(),
            cjs_synth_by_path: HashMap::new(),
            cjs_export_names: HashMap::new(),
            esm_by_path: HashMap::new(),
        };
        snapshot_virtual_modules(&reg, &mut snap);
        for p in &app {
            take_module_snapshot(&mut reg, &mut snap, p);
        }
        snapshot_jest_esm_modules(&mut reg, &mut snap);
        REGISTRY_STACK.with(|s| s.borrow_mut().push(snap));
    });
}

/// __ttRestoreModules(): drop callback-loaded app modules, then restore the saved snapshot.
fn native_restore_modules(
    _scope: &mut v8::PinScope,
    _args: v8::FunctionCallbackArguments,
    _rv: v8::ReturnValue,
) {
    let snap = REGISTRY_STACK.with(|s| s.borrow_mut().pop());
    let Some(snap) = snap else { return };
    REGISTRY.with(|r| {
        let mut reg = r.borrow_mut();
        // Drop app modules loaded during the isolated callback.
        let app: Vec<PathBuf> = reg
            .cjs_synth_by_path
            .keys()
            .chain(reg.cjs_exports.keys())
            .filter(|path| isolated_registry_path(path, &reg, snap.virtual_scope))
            .cloned()
            .collect();
        for path in app {
            remove_cached_mock(&mut reg, &path);
        }
        if snap.virtual_scope {
            take_jest_esm_modules(&mut reg);
        }
        // Restore the saved entries.
        reg.mocks.extend(snap.virtual_mocks);
        reg.cjs_lazy.extend(snap.cjs_lazy);
        reg.real_esm.extend(snap.real_esm);
        reg.cjs_exports.extend(snap.cjs_exports);
        reg.real_exports.extend(snap.real_exports);
        reg.cjs_synth_by_path.extend(snap.cjs_synth_by_path);
        reg.cjs_export_names.extend(snap.cjs_export_names);
        reg.esm_by_path.extend(snap.esm_by_path);
    });
}

/// Throw Node's MODULE_NOT_FOUND error for `spec` required by `importer` (runtime.js
/// `__ttModuleNotFound` builds it: the message names the require stack).
fn throw_module_not_found(scope: &mut v8::PinScope, spec: &str, importer: v8::Local<v8::Value>) {
    let global = scope.get_current_context().global(scope);
    let key = v8::String::new(scope, "__ttModuleNotFound").unwrap();
    let spec = v8::String::new(scope, spec).unwrap();
    let make = global.get(scope, key.into()).unwrap();
    let make = v8::Local::<v8::Function>::try_from(make).unwrap();
    let recv = v8::undefined(scope).into();
    if let Some(err) = make.call(scope, recv, &[spec.into(), importer]) {
        scope.throw_exception(err);
    }
}

/// __ttRequireStack() -> the paths of the CJS modules executing, innermost first.
fn native_require_stack(
    scope: &mut v8::PinScope,
    _args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let paths: Vec<v8::Local<v8::Value>> = REQUIRE_STACK.with(|st| {
        st.borrow()
            .iter()
            .rev()
            .map(|p| v8::String::new(scope, &p.to_string_lossy()).unwrap().into())
            .collect()
    });
    rv.set(v8::Array::new_with_elements(scope, &paths).into());
}

/// __ttRequireResolve(dir, spec, esm) -> require.resolve(spec) from `dir`: the resolved path
/// (a builtin or a test API module is its own name), undefined when nothing resolves.
fn native_require_resolve(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    rv: v8::ReturnValue,
) {
    let Some(_flags) = resolver_runtime_flags(scope) else {
        return;
    };
    native_require_resolve_scoped(scope, args, rv);
}

fn native_require_resolve_scoped(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let dir = args.get(0).to_rust_string_lossy(scope);
    let spec = args.get(1).to_rust_string_lossy(scope);
    let esm = args.get(2).boolean_value(scope);
    let resolved = if is_node_builtin(&spec) {
        Some(spec.clone())
    } else {
        resolve_spec_as(&spec, Path::new(&dir), esm)
            .map(|p| p.to_string_lossy().into_owned())
            .or_else(|| is_test_api_module(&spec).then(|| spec.clone()))
    };
    if let Some(r) = resolved {
        rv.set(v8::String::new(scope, &r).unwrap().into());
    }
}

/// require.cache, as Node's Module._cache: the loaded modules by path. `__ttCache(op, path,
/// value)`: "keys" -> the paths of the modules loaded from files; "get" -> a module's exports
/// (undefined when it is not loaded); "delete" -> drop it, so the next require() loads it
/// again (a mock stays registered); "set" -> require() of the path gives `value`.
fn native_require_cache(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let op = args.get(0).to_rust_string_lossy(scope);
    let path = PathBuf::from(args.get(1).to_rust_string_lossy(scope));
    match op.as_str() {
        "keys" => {
            let keys: Vec<PathBuf> = REGISTRY.with(|r| {
                let reg = r.borrow();
                let mut keys: Vec<PathBuf> = reg
                    .cjs_exports
                    .keys()
                    .filter(|p| p.is_absolute())
                    .cloned()
                    .collect();
                keys.sort();
                keys
            });
            let keys: Vec<v8::Local<v8::Value>> = keys
                .iter()
                .map(|p| v8::String::new(scope, &p.to_string_lossy()).unwrap().into())
                .collect();
            rv.set(v8::Array::new_with_elements(scope, &keys).into());
        }
        "get" => {
            if let Some(g) = REGISTRY.with(|r| r.borrow().cjs_exports.get(&path).cloned()) {
                rv.set(v8::Local::new(scope, &g));
            }
        }
        "delete" => REGISTRY.with(|r| {
            CACHE_PUT.with(|c| c.borrow_mut().remove(&path));
            let mut reg = r.borrow_mut();
            reg.cjs_exports.remove(&path);
            reg.real_exports.remove(&path);
            reg.cjs_synth_by_path.remove(&path);
            reg.cjs_export_names.remove(&path);
            reg.esm_by_path.remove(&path);
        }),
        _ => {
            let value = v8::Global::new(scope, args.get(2));
            REGISTRY.with(|r| r.borrow_mut().cjs_exports.insert(path.clone(), value));
            CACHE_PUT.with(|c| c.borrow_mut().insert(path));
        }
    }
}

const UNLOADED: &str = "turbo-test: an imported module was unloaded before it was evaluated";

/// `throw` for an `Option`-returning V8 callback: throws `msg`, then None.
fn throw_none<T>(scope: &mut v8::PinScope, msg: &str) -> Option<T> {
    throw(scope, msg);
    None
}

fn throw(scope: &mut v8::PinScope, msg: &str) {
    let m = v8::String::new(scope, msg).unwrap();
    let exc = v8::Exception::error(scope, m);
    scope.throw_exception(exc);
}

/// Throw an `Error` with `msg` and a `code` property.
fn throw_with_code(scope: &mut v8::PinScope, msg: &str, code: &str) -> Option<()> {
    let m = v8::String::new(scope, msg)?;
    let k = v8::String::new(scope, "code")?;
    let c = v8::String::new(scope, code)?;
    let exc = v8::Exception::error(scope, m);
    exc.cast::<v8::Object>().set(scope, k.into(), c.into());
    scope.throw_exception(exc);
    Some(())
}

/// The error a module `abs` that V8 did not compile (`exc`) fails with: vite's for a module that
/// does not parse or transform (vite_error_value; turbo-test#108, #113), else V8's.
fn vite_compile_error<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: &Path,
    exc: v8::Local<'s, v8::Value>,
) -> v8::Local<'s, v8::Value> {
    vite_error_value(scope, abs).unwrap_or(exc)
}

/// vite's error for the module `abs` when it does not parse (JavaScript) or transform
/// (TypeScript / JSX), crate::parse_error, as vitest's module runner throws it: an Error with
/// vite's name and message whose `__vitest_rollup_error__` holds what vite's plugin container
/// adds (plugin, id, loc, frame — vitest's reporters print them). None for a module oxc takes
/// and for a dependency in node_modules (vitest leaves those to Node).
fn vite_error_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: &Path,
) -> Option<v8::Local<'s, v8::Value>> {
    if abs.components().any(|c| c.as_os_str() == "node_modules") {
        return None;
    }
    let vite = resolve_vite_error(abs)?;
    let message = v8::String::new(scope, &vite.message)?;
    let e = v8::Exception::error(scope, message);
    let o = e.cast::<v8::Object>();
    if vite.name != "Error" {
        let name = v8::String::new(scope, vite.name)?;
        set_prop(scope, o, "name", name.into());
    }
    let details = build_vite_rollup_details(scope, &vite)?;
    set_prop(scope, o, "__vitest_rollup_error__", details.into());
    Some(e)
}

/// Run vite's parse-error extractor against `abs`, resolving relative specifiers in its dir.
fn resolve_vite_error(abs: &Path) -> Option<crate::parse_error::ViteError> {
    let root = std::env::current_dir().unwrap_or_default();
    let src = std::fs::read_to_string(abs).ok()?;
    let dir = abs.parent()?;
    let resolve = |spec: &str| resolve_spec(spec, dir).filter(|p| p.is_file());
    crate::parse_error::vite_error(abs, &src, &root, &resolve)
}

/// Set `o[k] = v`, skipping silently when the key fails to allocate. The `vite_error_value`
/// helpers reuse this instead of unwrapping the key allocation at every assignment.
fn set_prop<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    o: v8::Local<'s, v8::Object>,
    k: &str,
    v: v8::Local<'s, v8::Value>,
) {
    if let Some(k) = v8::String::new(scope, k) {
        o.set(scope, k.into(), v);
    }
}

/// Build the `__vitest_rollup_error__` details object vite's plugin container attaches to the
/// error: `plugin` (when set), `id`, `loc: {line, column}` (when set), and `frame` (when set).
fn build_vite_rollup_details<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    vite: &crate::parse_error::ViteError,
) -> Option<v8::Local<'s, v8::Object>> {
    let details = v8::Object::new(scope);
    if let Some(plugin) = vite.plugin {
        let v = v8::String::new(scope, plugin)?;
        set_prop(scope, details, "plugin", v.into());
    }
    let id = v8::String::new(scope, &vite.id)?;
    set_prop(scope, details, "id", id.into());
    if let Some((line, column)) = vite.loc {
        let loc = v8::Object::new(scope);
        let line = v8::Number::new(scope, line as f64);
        set_prop(scope, loc, "line", line.into());
        let column = v8::Number::new(scope, column as f64);
        set_prop(scope, loc, "column", column.into());
        set_prop(scope, details, "loc", loc.into());
    }
    if let Some(frame) = &vite.frame {
        let v = v8::String::new(scope, frame)?;
        set_prop(scope, details, "frame", v.into());
    }
    Some(details)
}

/// TURBO_CJS_DEBUG: print the loaders' diagnostics (failed reads, transforms, compiles, module
/// bodies that threw) to stderr; TURBO_NATIVE_CJS_STRICT (the native emitter's conformity
/// measurement) prints them too. Otherwise stderr carries none of them (vitest prints none,
/// turbo-test#113).
fn loader_debug() -> bool {
    std::env::var("TURBO_CJS_DEBUG").is_ok() || crate::esm_cjs::strict()
}

// ---- ESM graph ------------------------------------------------------------

/// An app module importing the default of a mock whose `vi.mock` factory returned none: its
/// source with every read of that binding guarded (mock_read.rs), so each throws vitest's error
/// as on vitest's own module runner (turbo-test#151). `None` for every other module. A package
/// is left alone: vitest loads it through Node, which never sees a mock (turbo-test#135).
fn guard_mock_default_reads(scope: &mut v8::PinScope, abs: &Path, src: &str) -> Option<String> {
    if guard_default_reads_skip(abs, src) {
        return None;
    }
    let mocks = mock_exports_entries();
    if mocks.is_empty() {
        return None;
    }
    let guarded = collect_guarded_paths(scope, mocks)?;
    if guarded.is_empty() {
        return None;
    }
    let dir = abs.parent()?;
    crate::mock_read::guard_default_reads(src, &|spec| {
        mock_key(spec, dir).is_some_and(|p| guarded.contains(&p))
    })
}

fn guard_default_reads_skip(abs: &Path, src: &str) -> bool {
    let external = abs.components().any(|c| c.as_os_str() == "node_modules")
        && !abs.parent().is_some_and(inlined_dep);
    external || !src.contains("import")
}

fn mock_exports_entries() -> Vec<(PathBuf, v8::Global<v8::Value>)> {
    REGISTRY.with(|r| {
        let reg = r.borrow();
        reg.mocks
            .keys()
            .filter_map(|p| Some((p.clone(), reg.cjs_exports.get(p)?.clone())))
            .collect()
    })
}

fn collect_guarded_paths(
    scope: &mut v8::PinScope,
    mocks: Vec<(PathBuf, v8::Global<v8::Value>)>,
) -> Option<std::collections::HashSet<PathBuf>> {
    let global = scope.get_current_context().global(scope);
    let k = v8::String::new(scope, "__ttMockGuarded")?;
    let f = v8::Local::<v8::Function>::try_from(global.get(scope, k.into())?).ok()?;
    let undef: v8::Local<v8::Value> = v8::undefined(scope).into();
    Some(
        mocks
            .into_iter()
            .filter(|(_, g)| {
                let exports = v8::Local::new(scope, g);
                f.call(scope, undef, &[exports])
                    .is_some_and(|v| v.boolean_value(scope))
            })
            .map(|(p, _)| p)
            .collect(),
    )
}

/// An app module's source rewritten so `vi.spyOn` on its namespace reaches its importers (the
/// column shifts recorded for locations); a node_modules module's unchanged.
fn spyable_app_module(abs: &Path, raw: String) -> String {
    if abs.components().any(|c| c.as_os_str() == "node_modules") {
        return raw;
    }
    match crate::esm_spy::spyable(abs, &raw) {
        Some((code, shifts)) => {
            crate::location::set_shifts(abs, shifts);
            code
        }
        None => {
            crate::location::set_shifts(abs, Vec::new());
            raw
        }
    }
}

fn graph_transformed_source(scope: &mut v8::PinScope, abs: &Path) -> Option<String> {
    let Some(raw) = read_transformed(abs, false, false) else {
        // a TypeScript / JSX module oxc does not transform: vite's error (turbo-test#113)
        if let Some(e) = vite_error_value(scope, abs) {
            scope.throw_exception(e);
        }
        return None;
    };
    Some(raw)
}

fn load_graph<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: &Path,
) -> Option<v8::Local<'s, v8::Module>> {
    // A prior prepass may have used a CJS wrapper; the real ESM module has no prefix line.
    crate::location::set_offset(abs, 0);
    if let Some(g) = REGISTRY.with(|r| r.borrow().esm_by_path.get(abs).cloned()) {
        return Some(v8::Local::new(scope, &g));
    }
    let raw = graph_transformed_source(scope, abs)?;
    // A generated bundle in the cache dir has no node_modules beside it; resolve its externalized
    // bare imports relative to the recorded source dir (set by esbuild_bundle_full).
    let dir = REGISTRY
        .with(|r| r.borrow().bundle_src_dir.get(abs).cloned())
        .or_else(|| abs.parent().map(|p| p.to_path_buf()))
        .unwrap();
    let (raw, coverage) = graph_source_with_coverage(scope, abs, &dir, raw);
    let code = v8::String::new(scope, &raw)?;
    let name = v8::String::new(scope, &abs.to_string_lossy())?;
    let origin = module_origin(scope, name);
    let mut source = v8::script_compiler::Source::new(code, Some(&origin));
    let module = compile_graph_module(scope, abs, &mut source)?;
    remember_graph_coverage(abs, module, coverage);

    let hash = module.get_identity_hash().get();
    let global = v8::Global::new(scope, module);
    REGISTRY.with(|r| {
        let mut reg = r.borrow_mut();
        reg.esm_by_path.insert(abs.to_path_buf(), global);
        reg.path_by_hash.insert(hash, abs.to_path_buf());
    });

    load_module_requests(scope, abs, &dir, module)?;
    Some(module)
}

fn remember_graph_coverage(
    abs: &Path,
    module: v8::Local<v8::Module>,
    coverage: Option<(String, crate::coverage::source::Trace)>,
) {
    if let Some((base, trace)) = coverage {
        remember_coverage_script(
            abs,
            module.script_id().expect("source module script ID"),
            &base,
            0,
            trace,
        );
    }
}

fn graph_source_with_coverage(
    scope: &mut v8::PinScope,
    abs: &Path,
    dir: &Path,
    raw: String,
) -> (String, Option<(String, crate::coverage::source::Trace)>) {
    if !crate::coverage::enabled() || !is_app_source_path(abs) {
        return (graph_source_rewrites(scope, abs, dir, raw), None);
    }
    let base = raw.clone();
    let (code, trace) =
        crate::coverage::source::capture(|| graph_source_rewrites(scope, abs, dir, raw));
    (code, Some((base, trace)))
}

fn remember_coverage_script(
    abs: &Path,
    id: i32,
    code: &str,
    prefix: usize,
    trace: crate::coverage::source::Trace,
) {
    if !crate::coverage::enabled() || !is_app_source_path(abs) {
        return;
    }
    if prefix == 0 && !code.contains("//# sourceMappingURL=data:application/json") {
        return;
    }
    let original = std::fs::read_to_string(abs).unwrap_or_default();
    let script = Arc::new(crate::coverage::CompiledScript::new(
        abs, code, &original, prefix, trace,
    ));
    REGISTRY.with(|registry| {
        registry
            .borrow_mut()
            .coverage_scripts
            .insert((abs.to_path_buf(), id), script)
    });
}

/// Run `load_graph`'s source rewrites on an app module's raw text: the mock-default-reads guard
/// (turbo-test#151), the `vi.spyOn` namespace rewrite (turbo-test#131/#146), the CJS graph
/// interop rewrite, and the ESM `__dirname` / `__filename` injection. Each pass leaves the source
/// unchanged when it does not apply.
fn graph_source_rewrites(scope: &mut v8::PinScope, abs: &Path, dir: &Path, raw: String) -> String {
    if jest_esm_mocks::native_mode() {
        return inject_dirname_esm(abs, &raw).unwrap_or(raw);
    }
    // reads of a no-default mock's default throw (turbo-test#151); first, so the spy rewrite
    // below reads the guarded value through the overrides
    let raw = guard_mock_default_reads(scope, abs, &raw).unwrap_or(raw);
    // vi.spyOn on an app module's namespace reaches its importers (turbo-test#131, #146); test
    // locations / failure frames map V8's columns back through the in-line edits
    let raw = spyable_app_module(abs, raw);
    let raw = graph_interop(abs, dir, &raw).unwrap_or(raw);
    // CJS gets __dirname/__filename via the wrapper params; a real ES module has neither in scope.
    inject_dirname_esm(abs, &raw).unwrap_or(raw)
}

/// Compile the prepared source under a `TryCatch` and, on V8 failure, re-throw either vite's
/// error (turbo-test#113) or V8's own compile exception.
fn compile_graph_module<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: &Path,
    source: &mut v8::script_compiler::Source,
) -> Option<v8::Local<'s, v8::Module>> {
    let compiled = {
        let tc = std::pin::pin!(v8::TryCatch::new(scope));
        let tc = &mut tc.init();
        match v8::script_compiler::compile_module(tc, source) {
            Some(m) => Ok(v8::Global::new(tc, m)),
            None => Err(tc.exception().map(|e| v8::Global::new(tc, e))),
        }
    };
    match compiled {
        Ok(m) => Some(v8::Local::new(scope, &m)),
        Err(exc) => {
            if let Some(exc) = exc {
                let exc = v8::Local::new(scope, &exc);
                let exc = vite_compile_error(scope, abs, exc);
                scope.throw_exception(exc);
            }
            None
        }
    }
}

/// Walk the module's static imports and load each one (or its builtin shim). A static import that
/// does not resolve throws vitest's error (turbo-test#108).
fn load_module_requests(
    scope: &mut v8::PinScope,
    abs: &Path,
    dir: &Path,
    module: v8::Local<v8::Module>,
) -> Option<()> {
    let requests = module.get_module_requests();
    for i in 0..requests.length() {
        let req =
            v8::Local::<v8::ModuleRequest>::try_from(requests.get(scope, i).unwrap()).unwrap();
        let spec = req.get_specifier().to_rust_string_lossy(scope);
        load_module_request(scope, abs, dir, &spec)?;
    }
    Some(())
}

fn load_module_request(scope: &mut v8::PinScope, abs: &Path, dir: &Path, spec: &str) -> Option<()> {
    if jest_esm_mocks::registered(scope, dir, spec).is_some() {
        return Some(());
    }
    if is_test_api_module(spec) {
        ensure_vitest_builtin(scope)?;
        return Some(());
    }
    if is_node_builtin(spec) {
        ensure_node_builtin(scope, spec)?;
        return Some(());
    }
    let Some(dep) = resolve_spec(spec, dir) else {
        let root = std::env::current_dir().unwrap_or_default();
        let (message, code) = import_not_found(spec, &abs.to_string_lossy(), &root, true);
        throw_with_code(scope, &message, code);
        return None;
    };
    load_requested_dependency(scope, &dep, spec)
}

fn load_requested_dependency(scope: &mut v8::PinScope, dep: &Path, spec: &str) -> Option<()> {
    prepare_selected_legacy(scope, dep, spec)?;
    if jest_esm_mocks::native_mode() && matches!(detect_kind(dep), Kind::Esm) {
        return load_graph(scope, dep).map(|_| ());
    }
    load_dep(scope, dep)
}

/// `esm_cjs::graph_interop_rewrite` of a graph module's source: its requests of a CommonJS module
/// (not a builtin, asset or JSON) read vitest's interop namespace, or Node's in a package's ES
/// module Node runs as one (turbo-test#133).
fn graph_interop(abs: &Path, dir: &Path, src: &str) -> Option<String> {
    let in_package = abs.components().any(|c| c.as_os_str() == "node_modules");
    let node = in_package && is_esm_module(abs);
    let target = |spec: &str| {
        use crate::esm_cjs::Target;
        if is_test_api_module(spec) || is_node_builtin(spec) || lazy_stub_match(spec).is_some() {
            return Target::Other;
        }
        match resolve_spec(spec, dir) {
            Some(p) if is_asset(&p) || p.extension().and_then(|e| e.to_str()) == Some("json") => {
                Target::Other
            }
            Some(p) if detect_kind(&p) == Kind::Cjs => Target::Cjs,
            Some(p) if !p.components().any(|c| c.as_os_str() == "node_modules") => Target::AppEsm,
            _ => Target::Other,
        }
    };
    crate::esm_cjs::graph_interop_rewrite(src, &target, node)
}

/// An app ES module's namespace as vitest lists it: its names in source order, tagged `Module`
/// (runtime.js `__ttOrderedNs`, turbo-test#141).
fn ordered_namespace<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: &Path,
    ns: v8::Local<'s, v8::Value>,
) -> Option<v8::Local<'s, v8::Value>> {
    let order = read_transformed(abs, false, false)
        .and_then(|src| crate::esm_cjs::export_order(&src))
        .unwrap_or_default();
    let items: Vec<v8::Local<v8::Value>> = order
        .iter()
        .filter_map(|n| v8::String::new(scope, n).map(Into::into))
        .collect();
    let order = v8::Array::new_with_elements(scope, &items);
    let global = scope.get_current_context().global(scope);
    let key = v8::String::new(scope, "__ttOrderedNs")?;
    let f = v8::Local::<v8::Function>::try_from(global.get(scope, key.into())?).ok()?;
    let undefined = v8::undefined(scope).into();
    f.call(scope, undefined, &[ns, order.into()])
}

/// The `?__tt_*` request kind of `spec`.
fn variant_of(spec: &str) -> Option<Variant> {
    use crate::esm_cjs::{NODE_QUERY, NS_QUERY, STAR_QUERY};
    if spec.ends_with(NS_QUERY) {
        Some(Variant::Ns)
    } else if spec.ends_with(STAR_QUERY) {
        Some(Variant::Star)
    } else if spec.ends_with(NODE_QUERY) {
        Some(Variant::Node)
    } else {
        None
    }
}

/// runtime.js's view of the CommonJS exports `exports` for `kind`: vitest's interop namespace
/// (`__ttToESM`), or Node's (`__ttToESMDep(m, 1)`).
fn variant_view<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    exports: v8::Local<'s, v8::Value>,
    kind: Variant,
) -> Option<v8::Local<'s, v8::Value>> {
    let global = scope.get_current_context().global(scope);
    let (name, args): (&str, Vec<v8::Local<v8::Value>>) = if kind == Variant::Node {
        (
            "__ttToESMDep",
            vec![exports, v8::Boolean::new(scope, true).into()],
        )
    } else {
        ("__ttToESM", vec![exports])
    };
    let key = v8::String::new(scope, name)?;
    let f = v8::Local::<v8::Function>::try_from(global.get(scope, key.into())?).ok()?;
    let undefined = v8::undefined(scope).into();
    f.call(scope, undefined, &args)
}

/// A synthetic module of the CommonJS module `abs` (loaded: its exports registered) for a
/// `kind` request; `None` when `abs` has no CommonJS exports.
fn variant_module<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: &Path,
    kind: Variant,
) -> Option<v8::Local<'s, v8::Module>> {
    let exports = variant_exports_local(scope, abs, kind)?;
    let names = variant_names(scope, exports, kind)?;
    let mut export_names = Vec::with_capacity(names.len());
    for n in &names {
        export_names.push(v8::String::new(scope, n)?);
    }
    let mod_name = v8::String::new(scope, "<synthetic>")?;
    let module = v8::Module::create_synthetic_module(scope, mod_name, &export_names, variant_eval);
    let hash = module.get_identity_hash().get();
    REGISTRY.with(|r| {
        r.borrow_mut()
            .variant_by_hash
            .insert(hash, (abs.to_path_buf(), kind, names))
    });
    Some(module)
}

/// Fetch `abs`'s exports local for a variant module: the CJS value, or `undefined` for an ES
/// module whose namespace we build from its declared names (`kind == Ns`).
fn variant_exports_local<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: &Path,
    kind: Variant,
) -> Option<v8::Local<'s, v8::Value>> {
    let (exports, esm) = REGISTRY.with(|r| {
        let reg = r.borrow();
        // an ES module (not mocked): its namespace, read once it is evaluated
        match reg.esm_by_path.get(abs) {
            Some(_) if kind == Variant::Ns && !reg.mocks.contains_key(abs) => (None, true),
            _ => (reg.cjs_exports.get(abs).cloned(), false),
        }
    });
    // (no CommonJS exports and no ES module: not loaded yet, None)
    match exports {
        Some(e) => Some(v8::Local::new(scope, &e)),
        None => esm.then(|| v8::undefined(scope).into()),
    }
}

/// Declared names of a variant module, by kind.
fn variant_names<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    exports: v8::Local<'s, v8::Value>,
    kind: Variant,
) -> Option<Vec<String>> {
    if kind == Variant::Ns {
        return Some(vec!["default".to_string()]);
    }
    let view = variant_view(scope, exports, kind)?;
    let global = scope.get_current_context().global(scope);
    let mut names = object_keys(scope, global, view);
    // Node's CommonJS view always keeps its default export (#193).
    if kind == Variant::Star {
        names.retain(|name| name != "default");
    }
    Some(names)
}

fn variant_eval<'s>(
    context: v8::Local<'s, v8::Context>,
    module: v8::Local<v8::Module>,
) -> Option<v8::Local<'s, v8::Value>> {
    v8::callback_scope!(unsafe scope, context);
    let hash = module.get_identity_hash().get();
    let entry = REGISTRY.with(|r| {
        let reg = r.borrow();
        let (path, kind, names) = reg.variant_by_hash.get(&hash)?.clone();
        if kind == Variant::Ns && !reg.mocks.contains_key(&path) {
            if let Some(m) = reg.esm_by_path.get(&path) {
                return Some((Err((m.clone(), path)), kind, names));
            }
        }
        let exports = reg.cjs_exports.get(&path)?.clone();
        Some((Ok(exports), kind, names))
    });
    // a module whose exports were dropped (a reused isolate's reset) fails its importer, as in
    // synth_eval
    let (exports, kind, names) = entry.or_else(|| throw_none(scope, UNLOADED))?;
    let view = variant_eval_view(scope, exports, kind)?;
    if kind == Variant::Ns {
        let k = v8::String::new(scope, "default")?;
        module.set_synthetic_module_export(scope, k, view)?;
        return resolved_synthetic_eval(scope);
    }
    copy_variant_named_exports(scope, module, view, &names);
    resolved_synthetic_eval(scope)
}

/// Build the `view` that `variant_eval`'s named-export copy reads from: either CJS exports as
/// seen through vitest's / Node's interop (`variant_view`), or an ES module's namespace in source
/// order (`ordered_namespace`).
fn variant_eval_view<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    exports: Result<v8::Global<v8::Value>, (v8::Global<v8::Module>, PathBuf)>,
    kind: Variant,
) -> Option<v8::Local<'s, v8::Value>> {
    match exports {
        Ok(exports) => {
            let exports = v8::Local::new(scope, &exports);
            variant_view(scope, exports, kind)
        }
        Err((module, path)) => {
            let module = v8::Local::new(scope, &module);
            let ns = module.get_module_namespace();
            ordered_namespace(scope, &path, ns)
        }
    }
}

/// Copy each name in `names` from the `view` object to the synthetic module's own exports. A
/// name the view lacks stays undefined without being read (see `synth_eval`).
fn copy_variant_named_exports<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    module: v8::Local<v8::Module>,
    view: v8::Local<'s, v8::Value>,
    names: &[String],
) {
    if let Ok(obj) = v8::Local::<v8::Object>::try_from(view) {
        for n in names {
            let k = v8_str!(scope, n);
            if obj.has(scope, k.into()).unwrap_or(false) {
                if let Some(v) = obj.get(scope, k.into()) {
                    let _ = module.set_synthetic_module_export(scope, k, v);
                }
            }
        }
    }
}

thread_local! {
    /// The last compile error a CommonJS load threw (the module runner's form of an import) and
    /// the module it is of.
    static COMPILE_EXC: RefCell<Option<(v8::Global<v8::Value>, PathBuf)>> =
        const { RefCell::new(None) };
}

/// Load a file's entry module graph under a TryCatch: the error is the exception the load
/// threw — a module of the graph that failed to compile gives V8's `SyntaxError: …`, as vitest
/// reports it, where V8 printed an uncaught compile error to stdout (turbo-test#99) — else
/// `graph load failed` (a specifier that does not resolve).
fn load_entry_graph<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: &Path,
) -> Result<v8::Local<'s, v8::Module>, String> {
    let module = {
        let tc = std::pin::pin!(v8::TryCatch::new(scope));
        let tc = &mut tc.init();
        match load_graph(tc, abs) {
            Some(m) => v8::Global::new(tc, m),
            None => {
                let exc = tc.exception();
                note_load_error(tc, exc);
                // the module the exception was thrown in (for a compile error, the one that
                // did not compile)
                let module = tc
                    .message()
                    .and_then(|m| m.get_script_resource_name(tc))
                    .map(|n| PathBuf::from(n.to_rust_string_lossy(tc)));
                LOAD_ERROR.with(|e| {
                    if let Some(info) = e.borrow_mut().as_mut() {
                        info.source = module;
                    }
                });
                return Err(caught_message(tc, "graph load failed")
                    .unwrap_or_else(|| "graph load failed".to_string()));
            }
        }
    };
    Ok(v8::Local::new(scope, &module))
}

/// Copy each runtime global into the `vitest` / `@jest/globals` shim object `obj`.
/// chai's assert / chai / should are kept on hidden globals (turbo-test#160).
fn populate_vitest_builtin_object(
    scope: &mut v8::PinScope,
    global: v8::Local<v8::Object>,
    obj: v8::Local<v8::Object>,
) -> Option<()> {
    for (n, g) in [
        ("describe", "describe"),
        ("it", "it"),
        ("test", "test"),
        ("expect", "expect"),
        ("expectTypeOf", "expectTypeOf"),
        ("assertType", "assertType"),
        ("vi", "vi"),
        ("jest", "jest"),
        ("beforeEach", "beforeEach"),
        ("afterEach", "afterEach"),
        ("beforeAll", "beforeAll"),
        ("afterAll", "afterAll"),
        ("onTestFinished", "onTestFinished"),
        ("onTestFailed", "onTestFailed"),
        ("createExpect", "__ttCreateExpect"),
        ("recordArtifact", "__ttRecordArtifact"),
        ("aroundEach", "__ttAroundEach"),
        ("aroundAll", "__ttAroundAll"),
        ("inject", "__ttInject"),
        ("assert", "__ttVitestAssert"),
        ("chai", "__ttVitestChai"),
        ("should", "__ttVitestShould"),
    ] {
        let k = v8::String::new(scope, n)?;
        let gk = v8::String::new(scope, g)?;
        if let Some(v) = global.get(scope, gk.into()) {
            if !v.is_undefined() {
                obj.set(scope, k.into(), v);
            }
        }
    }
    Some(())
}

/// Registry key for the built-in test-API module shim (named import surface).
/// One shim backs both `vitest` and `@jest/globals` — the exported names are a superset
/// (describe/it/test/expect/vi/jest/hooks/assert), all sourced from our runtime globals.
fn vitest_key() -> PathBuf {
    PathBuf::from("<builtin:vitest>")
}

/// Is `spec` a bare test-framework module we satisfy from globals rather than node_modules?
/// Covers vitest (`import … from 'vitest'`) and jest (`import { jest } from '@jest/globals'`).
fn is_test_api_module(spec: &str) -> bool {
    spec == "vitest" || spec == "@jest/globals"
}

/// Expose our runtime globals as a `vitest` module so real suites that do
/// `import { describe, it, expect, vi } from 'vitest'` resolve. Idempotent.
/// (Real @vitest/* is baked into the snapshot at M3; this is the M1 bridge.)
fn ensure_vitest_builtin<'s>(scope: &mut v8::PinScope<'s, '_>) -> Option<()> {
    let key = vitest_key();
    if REGISTRY.with(|r| r.borrow().cjs_synth_by_path.contains_key(&key)) {
        return Some(());
    }
    let global = scope.get_current_context().global(scope);
    let obj = v8::Object::new(scope);
    populate_vitest_builtin_object(scope, global, obj)?;
    let exports_val: v8::Local<v8::Value> = obj.into();
    let names = object_keys(scope, global, exports_val);
    let exports_global = v8::Global::new(scope, exports_val);
    let synth = make_synthetic(scope, &names)?;
    let hash = synth.get_identity_hash().get();
    let synth_global = v8::Global::new(scope, synth);
    REGISTRY.with(|r| {
        let mut reg = r.borrow_mut();
        reg.cjs_exports.insert(key.clone(), exports_global);
        reg.cjs_export_names.insert(key.clone(), names);
        reg.cjs_synth_by_path.insert(key.clone(), synth_global);
        reg.path_by_hash.insert(hash, key);
    });
    Some(())
}

/// Load a dependency by path, honoring mocks and kind.
fn load_dep<'s>(scope: &mut v8::PinScope<'s, '_>, dep: &Path) -> Option<()> {
    // a registered mock (its synthetic module is what importers link against; see native_require
    // for why a mocked path always has one)
    let mocked = REGISTRY.with(|r| {
        let reg = r.borrow();
        reg.mocks.contains_key(dep) && reg.cjs_synth_by_path.contains_key(dep)
    });
    if mocked {
        return Some(());
    }
    if REGISTRY.with(|registry| registry.borrow().legacy_esm.contains_key(dep)) {
        return Some(());
    }
    if let Some(res) = load_asset_stub(scope, dep) {
        return res;
    }
    match detect_kind(dep) {
        Kind::Esm => load_graph(scope, dep).map(|_| ()),
        Kind::Cjs => load_cjs(scope, dep, true),
    }
}

/// vite asset / stylesheet / JSON stubs. `None` when `dep` has no special-case loader.
///
/// Assets are registered via register_mock, i.e. recorded in `mocks`, so an
/// already-loaded one is served by the mocked branch above; reaching here means it is not
/// loaded yet. JSON is a real cached CommonJS value, separate from user mocks.
fn load_asset_stub(scope: &mut v8::PinScope, dep: &Path) -> Option<Option<()>> {
    // vite's asset imports (turbo-test#148): `default` is the `?raw` text / the URL / the inline
    // svg; any other name reads as itself, as the asset stub below
    let root = std::env::current_dir().unwrap_or_default();
    if let Some(v) = crate::vite_asset::value(dep, &root) {
        return Some((|| {
            let v = serde_json::to_string(&v).ok()?;
            register_mock(
                scope,
                dep,
                &format!("() => new Proxy({{ default: {v} }}, {{ get: (t, p) => p in t ? t[p] : typeof p === 'string' ? p : undefined }})"),
            )
        })());
    }
    // CSS/asset imports -> stub (CSS-module proxy: any class name -> its own string).
    // (every other asset type is one of vite's, served above)
    if matches!(
        dep.extension().and_then(|e| e.to_str()),
        Some("css" | "scss" | "sass" | "less" | "styl")
    ) {
        // Stylesheets: the proxy is also its own `default` and is not `__esModule`, so the
        // module-runner's CJS interop (`__toESM(require(..)).default`) reaches it too and
        // `import s from './s.module.css'` gives `s.foo === 'foo'` on both paths.
        return Some(register_mock(
            scope,
            dep,
            "() => { const s = new Proxy({}, { get: (t, p) => p === 'default' ? s : typeof p === 'string' && p !== '__esModule' ? p : undefined }); return s; }",
        ));
    }
    // JSON imports -> module with default = parsed value + named keys
    if dep.extension().and_then(|e| e.to_str()) == Some("json") {
        return Some(load_json_value(scope, dep));
    }
    None
}

fn load_json_value(scope: &mut v8::PinScope, dep: &Path) -> Option<()> {
    if REGISTRY.with(|registry| registry.borrow().cjs_exports.contains_key(dep)) {
        return Some(());
    }
    let text = std::fs::read_to_string(dep).ok()?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    let source = v8::String::new(scope, text)?;
    let global = scope.get_current_context().global(scope);
    let value = parse_runtime_json(scope, global, source)?;
    register_cjs_exports(scope, global, dep, value)
}
fn parse_runtime_json<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    source: v8::Local<'s, v8::String>,
) -> Option<v8::Local<'s, v8::Value>> {
    let key = v8::String::new(scope, "__ttJSONParse")?;
    let parse = v8::Local::<v8::Function>::try_from(global.get(scope, key.into())?).ok()?;
    let undefined = v8::undefined(scope);
    parse.call(scope, undefined.into(), &[source.into()])
}

fn resolve_callback<'s>(
    context: v8::Local<'s, v8::Context>,
    specifier: v8::Local<'s, v8::String>,
    _attrs: v8::Local<'s, v8::FixedArray>,
    referrer: v8::Local<'s, v8::Module>,
) -> Option<v8::Local<'s, v8::Module>> {
    v8::callback_scope!(unsafe scope, context);
    let _flags = resolver_runtime_flags(scope)?;
    let spec = specifier.to_rust_string_lossy(scope);
    if let Some(module) = jest_esm_mocks::resolve(scope, referrer, &spec) {
        return Some(module);
    }
    let lookup = resolve_spec_lookup(scope, referrer, &spec);
    let abs = query_mock_variant(&spec, lookup?);
    // a mock factory that threw: linking the importer fails with its error (vitest)
    if let Some(e) = mock_factory_error(scope, &abs) {
        scope.throw_exception(e);
        return None;
    }
    if let Some(m) = resolve_prepared_module(scope, referrer, &spec, &abs) {
        return Some(m);
    }
    load_resolved_dependency(scope, &abs, &spec)
}

fn load_resolved_dependency<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: &Path,
    spec: &str,
) -> Option<v8::Local<'s, v8::Module>> {
    prepare_selected_legacy(scope, abs, spec)?;
    if let Some(module) = loaded_module(scope, abs) {
        return Some(module);
    }
    if mr_enabled() && esbuild_transform_cjs(abs, false).is_some() {
        load_cjs(scope, abs, true);
    } else {
        load_dep(scope, abs);
    }
    loaded_module(scope, abs)
}

/// Look for an already-prepared module for this import: a real-ESM reroute, a CJS variant view,
/// or the registered module itself. `None` to fall through to on-demand loading.
fn resolve_prepared_module<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    referrer: v8::Local<'s, v8::Module>,
    spec: &str,
    abs: &Path,
) -> Option<v8::Local<'s, v8::Module>> {
    // an external package's own ES import of a mocked ES module: the real one (turbo-test#218)
    if let Some(m) = real_esm_for(scope, referrer, abs) {
        return Some(m);
    }
    // a CommonJS module's namespace view (graph_interop)
    if let Some(kind) = variant_of(spec) {
        if let Some(m) = variant_module(scope, abs, kind) {
            return Some(m);
        }
    }
    loaded_module(scope, abs)
}

/// The registry key for a `resolve_callback` specifier: vitest / node builtins resolve to
/// their `<...>` key (also ensuring the builtin is installed), any other spec is resolved from
/// the referrer's source dir (or its recorded bundle source dir, for a generated bundle).
fn resolve_spec_lookup<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    referrer: v8::Local<'s, v8::Module>,
    spec: &str,
) -> Option<PathBuf> {
    if is_test_api_module(spec) {
        ensure_vitest_builtin(scope);
        return Some(vitest_key());
    }
    if is_node_builtin(spec) {
        ensure_node_builtin(scope, spec);
        return Some(PathBuf::from(format!("<node:{spec}>")));
    }
    let ref_hash = referrer.get_identity_hash().get();
    REGISTRY.with(|r| {
        let reg = r.borrow();
        let from = reg.path_by_hash.get(&ref_hash)?;
        // A generated bundle lives in the cache dir (no node_modules beside it); resolve its
        // externalized bare imports relative to the recorded source dir instead.
        let base = reg
            .bundle_src_dir
            .get(from)
            .cloned()
            .or_else(|| from.parent().map(|p| p.to_path_buf()))?;
        resolve_spec(spec, &base)
    })
}

/// The already-registered ESM or CJS synthetic module for `abs`, if the registry has one.
fn loaded_module<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: &Path,
) -> Option<v8::Local<'s, v8::Module>> {
    let g = REGISTRY.with(|r| {
        let reg = r.borrow();
        if !reg.mocks.contains_key(abs) {
            if let Some(entry) = reg.legacy_esm.get(abs) {
                return Some(entry.module.clone());
            }
        }
        reg.esm_by_path
            .get(abs)
            .or_else(|| reg.cjs_synth_by_path.get(abs))
            .cloned()
    })?;
    Some(v8::Local::new(scope, &g))
}

/// The REAL module an external package's static `import` of a vi.mock'ed ES module links
/// against: vitest leaves a package outside `server.deps.inline` to Node, which never sees a
/// mock (turbo-test#135 for require(), #218 for import). Loaded once with the mock records set
/// aside, kept in `real_esm` so the mock stays what app code (and an inlined package) gets.
/// `None` for app / inlined importers, unmocked targets, and CommonJS / asset / JSON targets.
fn real_esm_for<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    referrer: v8::Local<'s, v8::Module>,
    abs: &Path,
) -> Option<v8::Local<'s, v8::Module>> {
    if !real_esm_eligible(referrer, abs) {
        return None;
    }
    if let Some(g) = REGISTRY.with(|r| r.borrow().real_esm.get(abs).cloned()) {
        return Some(v8::Local::new(scope, &g));
    }
    let saved = take_mock_entries(abs);
    let loaded = load_graph(scope, abs);
    restore_mock_entries(abs, saved, loaded.is_some());
    REGISTRY.with(|r| {
        r.borrow()
            .real_esm
            .get(abs)
            .map(|g| v8::Local::new(scope, g))
    })
}

/// Eligibility for `real_esm_for`: an external package (`node_modules/`, not inlined) importing a
/// mocked ES module (not an asset or JSON).
fn real_esm_eligible(referrer: v8::Local<v8::Module>, abs: &Path) -> bool {
    let hash = referrer.get_identity_hash().get();
    REGISTRY
        .with(|r| r.borrow().path_by_hash.get(&hash).cloned())
        .and_then(|from| from.parent().map(Path::to_path_buf))
        .filter(|dir| dir.to_string_lossy().contains("/node_modules/") && !inlined_dep(dir))
        .is_some_and(|_| {
            REGISTRY.with(|r| r.borrow().mocks.contains_key(abs))
                && !is_asset(abs)
                && abs.extension().and_then(|e| e.to_str()) != Some("json")
                && matches!(detect_kind(abs), Kind::Esm)
        })
}

type MockEntries = (
    Option<String>,
    Option<v8::Global<v8::Value>>,
    Option<v8::Global<v8::Module>>,
    Option<Vec<String>>,
    Option<v8::Global<v8::Module>>,
);

fn take_mock_entries(abs: &Path) -> MockEntries {
    REGISTRY.with(|r| {
        let mut reg = r.borrow_mut();
        (
            reg.mocks.remove(abs),
            reg.cjs_exports.remove(abs),
            reg.cjs_synth_by_path.remove(abs),
            reg.cjs_export_names.remove(abs),
            reg.esm_by_path.remove(abs),
        )
    })
}

fn restore_mock_entries(abs: &Path, saved: MockEntries, loaded: bool) {
    REGISTRY.with(|r| {
        let mut reg = r.borrow_mut();
        let real = reg.esm_by_path.remove(abs);
        let (m, e, s, n, esm) = saved;
        let p = abs.to_path_buf();
        if let Some(m) = m {
            reg.mocks.insert(p.clone(), m);
        }
        if let Some(e) = e {
            reg.cjs_exports.insert(p.clone(), e);
        }
        if let Some(s) = s {
            reg.cjs_synth_by_path.insert(p.clone(), s);
        }
        if let Some(n) = n {
            reg.cjs_export_names.insert(p.clone(), n);
        }
        if let Some(esm) = esm {
            reg.esm_by_path.insert(p.clone(), esm);
        }
        if let Some(real) = real.filter(|_| loaded) {
            reg.real_esm.insert(p, real);
        }
    });
}

// ---- host callbacks: import.meta + dynamic import() -----------------------

extern "C" fn import_meta_callback(
    context: v8::Local<v8::Context>,
    module: v8::Local<v8::Module>,
    meta: v8::Local<v8::Object>,
) {
    v8::callback_scope!(unsafe scope, context);
    v8::scope!(let scope, scope);
    let hash = module.get_identity_hash().get();
    let path = REGISTRY.with(|r| r.borrow().path_by_hash.get(&hash).cloned());
    // vitest's members (filename / dirname / url / env / resolve / glob / main, the test file's
    // `vitest`), as the CJS paths' __ttImportMeta: runtime.js fills V8's object (turbo-test#123,
    // #130)
    let global = context.global(scope);
    let name = v8::String::new(scope, "__ttFillImportMeta").unwrap();
    let fill = global
        .get(scope, name.into())
        .and_then(|f| v8::Local::<v8::Function>::try_from(f).ok());
    // every module is registered by path when it is compiled (load_esm), before its code can
    // reach import.meta, and runtime.js defines __ttFillImportMeta
    if let (Some(p), Some(fill)) = (path, fill) {
        let file = v8::String::new(scope, &p.to_string_lossy()).unwrap();
        let undefined = v8::undefined(scope).into();
        fill.call(scope, undefined, &[meta.into(), file.into()]);
    }
}

fn dynamic_import_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    host_defined_options: v8::Local<'s, v8::Data>,
    resource_name: v8::Local<'s, v8::Value>,
    specifier: v8::Local<'s, v8::String>,
    _import_attributes: v8::Local<'s, v8::FixedArray>,
) -> Option<v8::Local<'s, v8::Promise>> {
    if let Some(id) = crate::vm_compat::import_loader_id(scope, host_defined_options) {
        return vm_dynamic_import(scope, id, resource_name, specifier, _import_attributes);
    }
    let _flags = resolver_runtime_flags(scope)?;
    // vitest awaits a vi.doMock's async factory before an import() of its module resolves
    // (turbo-test#42 item 6): while one is pending (runtime.js __ttImportWait), the import runs
    // once it is registered
    let promise = if JEST_PROJECT.with(|flag| flag.get()) {
        jest_esm_mocks::import_or_real(scope, resource_name, specifier)?
    } else {
        dynamic_import_after_mock(scope, resource_name, specifier)?
    };
    track_import(scope, promise);
    Some(promise)
}

fn vm_dynamic_import<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    id: i32,
    resource: v8::Local<'s, v8::Value>,
    specifier: v8::Local<'s, v8::String>,
    attributes: v8::Local<'s, v8::FixedArray>,
) -> Option<v8::Local<'s, v8::Promise>> {
    let bridge = crate::vm_compat::import_bridge(scope)?;
    let context = bridge.get_creation_context(scope)?;
    let scope = &mut v8::ContextScope::new(scope, context);
    if id == 1 {
        return dynamic_import(scope, resource, specifier);
    }
    let id = v8::Integer::new(scope, id);
    let attributes = vm_import_attributes(scope, attributes)?;
    let undefined = v8::undefined(scope);
    bridge
        .call(
            scope,
            undefined.into(),
            &[id.into(), specifier.into(), attributes.into()],
        )?
        .try_into()
        .ok()
}

fn vm_import_attributes<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    attributes: v8::Local<'s, v8::FixedArray>,
) -> Option<v8::Local<'s, v8::Object>> {
    let object = v8::Object::new(scope);
    let null = v8::null(scope);
    object.set_prototype(scope, null.into())?;
    for index in (0..attributes.length()).step_by(2) {
        let key = vm_import_attribute(scope, attributes, index)?;
        let value = vm_import_attribute(scope, attributes, index + 1)?;
        object.create_data_property(scope, key.try_into().ok()?, value)?;
    }
    Some(object)
}

fn vm_import_attribute<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    attributes: v8::Local<'s, v8::FixedArray>,
    index: usize,
) -> Option<v8::Local<'s, v8::Value>> {
    v8::Local::<v8::Value>::try_from(attributes.get(scope, index)?).ok()
}

fn dynamic_import_after_mock<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resource_name: v8::Local<'s, v8::Value>,
    specifier: v8::Local<'s, v8::String>,
) -> Option<v8::Local<'s, v8::Promise>> {
    match do_mock_wait(scope, resource_name, specifier) {
        Some(wait) => {
            let data = v8::Array::new_with_elements(scope, &[resource_name, specifier.into()]);
            let then = v8::Function::builder(import_after_do_mock)
                .data(data.into())
                .build(scope)?;
            wait.then(scope, then)
        }
        None => dynamic_import(scope, resource_name, specifier),
    }
}

/// Hand an import()'s promise to runtime.js `__ttTrackImport` (vi.dynamicImportSettled waits
/// for the pending ones, turbo-test#79 item 2).
fn track_import(scope: &mut v8::PinScope, promise: v8::Local<v8::Promise>) {
    let global = scope.get_current_context().global(scope);
    let track = v8::String::new(scope, "__ttTrackImport")
        .and_then(|k| global.get(scope, k.into()))
        .and_then(|f| v8::Local::<v8::Function>::try_from(f).ok());
    if let Some(track) = track {
        let undefined = v8::undefined(scope).into();
        track.call(scope, undefined, &[promise.into()]);
    }
}

/// The pending async vi.doMock registration an import() of `specifier` from the module
/// `resource_name` waits for (runtime.js __ttImportWait), if any.
fn do_mock_wait<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resource_name: v8::Local<'s, v8::Value>,
    specifier: v8::Local<'s, v8::String>,
) -> Option<v8::Local<'s, v8::Promise>> {
    let global = scope.get_current_context().global(scope);
    let key = v8::String::new(scope, "__ttImportWait")?;
    let wait: v8::Local<v8::Function> = global.get(scope, key.into())?.try_into().ok()?;
    let referrer = resource_name.to_rust_string_lossy(scope);
    let dir = Path::new(&referrer)
        .parent()?
        .to_string_lossy()
        .into_owned();
    let dir = v8::String::new(scope, &dir)?;
    let undefined = v8::undefined(scope).into();
    let pending = wait.call(scope, undefined, &[dir.into(), specifier.into()])?;
    pending.try_into().ok()
}

/// The deferred import() of dynamic_import_callback: `[resource_name, specifier]` is its data.
fn import_after_do_mock(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let data = v8::Local::<v8::Array>::try_from(args.data()).ok();
    let parts = data.and_then(|d| Some((d.get_index(scope, 0)?, d.get_index(scope, 1)?)));
    let parts = parts.and_then(|(r, s)| Some((r, v8::Local::<v8::String>::try_from(s).ok()?)));
    if let Some(promise) = parts.and_then(|(r, s)| dynamic_import(scope, r, s)) {
        rv.set(promise.into());
    }
}

/// The message and code of vitest's error for an import() of `spec` from `importer` that does
/// not resolve (`root`: the project root): a relative specifier is named as vite resolved it,
/// URL-resolved against the importer's root-relative path; an absolute one as written; a bare
/// one is a missing package; an unknown `node:` one is not a built-in.
fn import_not_found(
    spec: &str,
    importer: &str,
    root: &Path,
    as_written: bool,
) -> (String, &'static str) {
    if spec.starts_with("node:") {
        return (
            format!("No such built-in module: {spec}"),
            "ERR_UNKNOWN_BUILTIN_MODULE",
        );
    }
    let id = import_not_found_id(spec, importer, root, as_written);
    let name = match id {
        Some(id) => format!("Cannot find module '{id}' imported from {importer}"),
        None => format!("Cannot find package '{spec}' imported from {importer}"),
    };
    (name, "ERR_MODULE_NOT_FOUND")
}

/// The id vite names in `import_not_found`'s message: `spec` for an absolute or static import,
/// the URL-resolved path for a dot-relative dynamic import, `None` for a bare specifier.
fn import_not_found_id(
    spec: &str,
    importer: &str,
    root: &Path,
    as_written: bool,
) -> Option<String> {
    if spec.starts_with('/') || (as_written && (spec.starts_with("./") || spec.starts_with("../")))
    {
        return Some(spec.to_string());
    }
    if spec.starts_with("./") || spec.starts_with("../") {
        return Some(format!("/{}", resolve_not_found_id(spec, importer, root)));
    }
    None
}

/// Resolved id path as vite names it for a dot-relative `spec` imported from `importer`,
/// relative to the project root.
fn resolve_not_found_id(spec: &str, importer: &str, root: &Path) -> String {
    let importer = Path::new(importer);
    let dir = importer.strip_prefix(root).unwrap_or(importer).parent();
    let mut id: Vec<String> = dir
        .into_iter()
        .flat_map(|d| d.components())
        .filter(|c| matches!(c, std::path::Component::Normal(_)))
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    for segment in spec.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                id.pop();
            }
            s => id.push(s.to_string()),
        }
    }
    id.join("/")
}

/// The namespace an import() of `abs` settles with: a mock's exports, vitest's interop
/// namespace of a CommonJS module, an app ES module's names in source order, else `ns`.
fn import_namespace<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: &Path,
    is_builtin: bool,
    ns: v8::Local<'s, v8::Value>,
) -> Option<v8::Local<'s, v8::Value>> {
    let cjs = cjs_exports_for_ns(abs, is_builtin);
    let app_esm = is_app_esm(abs, is_builtin);
    let mocked = dynamic_mock_exports(scope, abs);
    Some(match cjs {
        _ if mocked.is_some() => mocked?,
        Some(g) => {
            let exports = v8::Local::new(scope, &g);
            variant_view(scope, exports, Variant::Ns)?
        }
        // an app ES module: its names in source order (turbo-test#141)
        None if app_esm => ordered_namespace(scope, abs, ns)?,
        None => ns,
    })
}

/// a CommonJS module (not mocked, a builtin, an asset or JSON): vitest's interop namespace of it,
/// as `import * as` reads it (turbo-test#133).
fn cjs_exports_for_ns(abs: &Path, is_builtin: bool) -> Option<v8::Global<v8::Value>> {
    if is_builtin || is_asset(abs) || abs.extension().and_then(|e| e.to_str()) == Some("json") {
        return None;
    }
    REGISTRY.with(|r| {
        let reg = r.borrow();
        if reg.mocks.contains_key(abs) || reg.esm_by_path.contains_key(abs) {
            return None;
        }
        reg.cjs_exports.get(abs).cloned()
    })
}

fn is_app_esm(abs: &Path, is_builtin: bool) -> bool {
    !is_builtin
        && !abs.components().any(|c| c.as_os_str() == "node_modules")
        && REGISTRY.with(|r| {
            let reg = r.borrow();
            !reg.mocks.contains_key(abs) && reg.esm_by_path.contains_key(abs)
        })
}

/// Dynamic imports expose the factory's exports object, including its missing-export guards.
/// A native module namespace would add its own tag and break equality with the factory shape.
fn dynamic_mock_exports<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: &Path,
) -> Option<v8::Local<'s, v8::Value>> {
    REGISTRY
        .with(|r| {
            let reg = r.borrow();
            reg.mocks
                .contains_key(abs)
                .then(|| reg.cjs_exports.get(abs).cloned())
                .flatten()
        })
        .map(|g| v8::Local::new(scope, &g))
}

fn legacy_esm_loaded(abs: &Path) -> bool {
    let loaded = REGISTRY.with(|registry| registry.borrow().legacy_esm.contains_key(abs));
    loaded && !legacy_mocked(abs)
}

/// import()'s load of a non-builtin target (CJS under the module runner, else the ESM graph).
fn import_load_target(scope: &mut v8::PinScope, abs: &Path) -> Option<()> {
    if jest_esm_mocks::native_mode() && matches!(detect_kind(abs), Kind::Esm) {
        load_graph(scope, abs).map(|_| ())
    } else {
        import_load_regular(scope, abs)
    }
}

fn import_load_regular(scope: &mut v8::PinScope, abs: &Path) -> Option<()> {
    // Module-runner: load app modules via the CJS transform path (live bindings, mocks,
    // re-runs after vi.resetModules). Falls back to the ESM graph loader otherwise.
    if legacy_esm_loaded(abs) {
        return Some(());
    }
    if mr_enabled() && esbuild_transform_cjs(abs, false).is_some() {
        load_cjs(scope, abs, true)?;
    } else {
        load_dep(scope, abs)?;
    }
    // a mock factory that threw: the import rejects with its error (vitest)
    if let Some(e) = mock_factory_error(scope, abs) {
        scope.throw_exception(e);
        return None;
    }
    Some(())
}

/// The module record import() of `abs` uses: a mocked module's synthetic wins over a real ES
/// module record of the same path (one imported before a vi.doMock): import() returns the mock.
fn import_module_record(abs: &Path) -> Option<v8::Global<v8::Module>> {
    REGISTRY.with(|r| {
        let reg = r.borrow();
        let mocked = reg.mocks.contains_key(abs);
        let synth = reg.cjs_synth_by_path.get(abs);
        if mocked && synth.is_some() {
            synth.cloned()
        } else {
            reg.legacy_esm
                .get(abs)
                .map(|entry| entry.module.clone())
                .or_else(|| reg.esm_by_path.get(abs).or(synth).cloned())
        }
    })
}

struct ImportResolution(bool);
impl ImportResolution {
    fn enter() -> Self {
        Self(CJS_FIRST_RESOLUTION.with(|mode| mode.replace(false)))
    }
}
impl Drop for ImportResolution {
    fn drop(&mut self) {
        CJS_FIRST_RESOLUTION.with(|mode| mode.set(self.0));
    }
}

/// import() of `specifier` from the module `resource_name`: a promise for its namespace.
fn dynamic_import<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resource_name: v8::Local<'s, v8::Value>,
    specifier: v8::Local<'s, v8::String>,
) -> Option<v8::Local<'s, v8::Promise>> {
    let _flags = resolver_runtime_flags(scope)?;
    let resolver = v8::PromiseResolver::new(scope)?;
    let promise = resolver.get_promise(scope);

    let referrer = resource_name.to_rust_string_lossy(scope);
    // Setup bundles live in the cache; dynamic imports need the same source directory
    // as their static imports, including on a warm bundle-cache hit (#410).
    let from_dir = REGISTRY
        .with(|r| r.borrow().bundle_src_dir.get(Path::new(&referrer)).cloned())
        .or_else(|| Path::new(&referrer).parent().map(|p| p.to_path_buf()));
    let spec = specifier.to_rust_string_lossy(scope);

    // Layer B: configured barrel -> lazy Proxy namespace (await import('@mui/icons-material')).
    if let Some((key, def)) = lazy_stub_match(&spec) {
        if let Some(ns) = ensure_lazy_stub(scope, &key, def.as_deref()) {
            resolver.resolve(scope, ns);
            return Some(promise);
        }
    }
    let _import_resolution = ImportResolution::enter();
    let (abs, is_builtin) = dynamic_import_target(scope, &spec, from_dir.as_deref());
    let Some(abs) = abs else {
        reject_not_found(scope, &resolver, &spec, &referrer)?;
        return Some(promise);
    };

    // load + instantiate + evaluate the target, then resolve with its namespace. A load that
    // throws (the module body, a compile error) rejects with that error, caught here so it is
    // not left pending on the host callback.
    let tc = std::pin::pin!(v8::TryCatch::new(scope));
    let scope = &mut tc.init();
    settle_dynamic_import(scope, &resolver, &abs, is_builtin, &spec)?;
    Some(promise)
}

/// Resolve or reject the import()'s promise with the namespace of `abs` (or its load error).
fn settle_dynamic_import(
    scope: &mut v8::PinnedRef<'_, v8::TryCatch<'_, '_, v8::HandleScope<'_>>>,
    resolver: &v8::PromiseResolver,
    abs: &Path,
    is_builtin: bool,
    spec: &str,
) -> Option<()> {
    let ns = prepare_selected_legacy(scope, abs, spec)
        .and_then(|_| dynamic_import_namespace(scope, abs, is_builtin));
    match ns {
        Some(ns) => {
            resolver.resolve(scope, ns);
        }
        None => {
            let exc = match scope.exception() {
                Some(e) => e,
                None => {
                    let err = v8::String::new(scope, &format!("dynamic import failed: {spec}"))?;
                    v8::Exception::error(scope, err)
                }
            };
            resolver.reject(scope, exc);
        }
    }
    Some(())
}

/// Load, instantiate, and evaluate `abs`, returning the import's resolved namespace.
fn dynamic_import_namespace<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: &Path,
    is_builtin: bool,
) -> Option<v8::Local<'s, v8::Value>> {
    if !is_builtin {
        import_load_target(scope, abs)?;
    }
    let module = prepare_import_module(scope, abs)?;
    // evaluate() returns the module's evaluation promise (also for one already evaluated or
    // still evaluating its top-level await): the import settles with it (turbo-test#82)
    let evaluation = module.evaluate(scope)?;
    let ns = module.get_module_namespace();
    let ns = import_namespace(scope, abs, is_builtin, ns)?;
    chain_evaluation(scope, evaluation, ns)
}

/// Chain the module's evaluation promise onto `ns`. A legacy non-Promise result still settles
/// directly with `ns`.
fn chain_evaluation<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    evaluation: v8::Local<'s, v8::Value>,
    ns: v8::Local<'s, v8::Value>,
) -> Option<v8::Local<'s, v8::Value>> {
    match v8::Local::<v8::Promise>::try_from(evaluation) {
        Ok(promise) => {
            let namespace = v8::Function::builder(return_data).data(ns).build(scope)?;
            promise.then(scope, namespace).map(Into::into)
        }
        Err(_) => Some(ns),
    }
}

/// Pick the module record `import()` of `abs` uses (a mock's synthetic over a real ES module of
/// the same path) and instantiate it if needed.
fn prepare_import_module<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: &Path,
) -> Option<v8::Local<'s, v8::Module>> {
    // A mocked module's synthetic wins over a real ES module record of the same path (one
    // imported before a vi.doMock): import() returns the mock (vitest).
    let module = import_module_record(abs)?;
    let module = v8::Local::new(scope, &module);
    if module.get_status() == v8::ModuleStatus::Uninstantiated {
        module.instantiate_module(scope, resolve_callback)?;
    }
    Some(module)
}

/// Resolve a `dynamic_import` specifier to a registry key plus whether it's a builtin (which
/// also ensures the builtin is installed). Dynamic imports of builtins such as turbo-dom's
/// `await import('node:module')` or vitest's API go through here.
fn dynamic_import_target<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    spec: &str,
    from_dir: Option<&Path>,
) -> (Option<PathBuf>, bool) {
    if is_test_api_module(spec) {
        ensure_vitest_builtin(scope);
        return (Some(vitest_key()), true);
    }
    if is_node_builtin(spec) {
        ensure_node_builtin(scope, spec);
        return (Some(PathBuf::from(format!("<node:{spec}>"))), true);
    }
    if let Some(key) =
        from_dir.and_then(|dir| registered_virtual_mock_key(&dir.to_string_lossy(), spec))
    {
        return (Some(key), false);
    }
    let abs = from_dir.and_then(|d| resolve_spec(spec, d));
    (abs.map(|a| query_mock_variant(spec, a)), false)
}

/// Reject `resolver` with the Node-style `ERR_MODULE_NOT_FOUND` for a missing dynamic import.
fn reject_not_found<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: &v8::Local<'s, v8::PromiseResolver>,
    spec: &str,
    referrer: &str,
) -> Option<()> {
    let root = std::env::current_dir().unwrap_or_default();
    let (message, code) = import_not_found(spec, referrer, &root, false);
    let message = v8::String::new(scope, &message)?;
    let exc = v8::Exception::error(scope, message);
    let key = v8::String::new(scope, "code")?;
    let code = v8::String::new(scope, code)?;
    exc.cast::<v8::Object>().set(scope, key.into(), code.into());
    resolver.reject(scope, exc);
    Some(())
}

/// A function returning its data value (the namespace a dynamic import settles with).
fn return_data(
    _scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    rv.set(args.data());
}

// ---- bootstrap + public API ----------------------------------------------

fn bind_fn(
    scope: &mut v8::PinScope,
    target: v8::Local<v8::Object>,
    name: &str,
    f: impl v8::MapFnTo<v8::FunctionCallback>,
) {
    let tmpl = v8::FunctionTemplate::new(scope, f);
    let func = tmpl.get_function(scope).unwrap();
    let key = v8::String::new(scope, name).unwrap();
    target.set(scope, key.into(), func.into());
}

/// Pristine VM context index zero is reserved only in the runner-owned Node snapshot.
pub(crate) fn vm_context_snapshot_available() -> bool {
    framework_snapshot().references.is_none()
}

/// Build the framework snapshot once: a context with RUNTIME_JS evaluated, set as the
/// default context, serialized. Native callbacks (log/__nativeRequire) are NOT in the
/// snapshot — V8 can't serialize native function pointers — so they are re-bound per
/// context after deserialization (`install_natives`).
pub(crate) fn framework_snapshot() -> &'static FrameworkSnapshot {
    static SNAP: std::sync::OnceLock<FrameworkSnapshot> = std::sync::OnceLock::new();
    SNAP.get_or_init(|| {
        let chai = chai_script();
        // the blob is keyed on the flags it was built under
        let flags = run_v8_flags();
        if window_snapshot_enabled() {
            if let Some(snap) = window_snapshot(&chai, &flags) {
                turbo_dom_browser_env::browser_env::set_snapshot_install(true);
                return snap;
            }
        }
        let path = saved_blob_path("framework", blob_key_from("framework", 0, &chai, &flags));
        if let Some(data) = read_saved_blob(&path) {
            return FrameworkSnapshot {
                data,
                references: None,
            };
        }
        let mut creator = v8::Isolate::snapshot_creator(None, None);
        {
            v8::scope!(let scope, &mut creator);
            crate::vm_compat::register_pristine_context(scope);
            let context = v8::Context::new(scope, Default::default());
            let scope = &mut v8::ContextScope::new(scope, context);
            framework_prelude(scope);
            scope.set_default_context(context);
        }
        // E5: bake the framework's compiled bytecode into the snapshot (Keep) instead of dropping
        // it (Clear). Every per-file fresh isolate deserializes this snapshot; with Keep it gets
        // RUNTIME_JS already compiled (no per-isolate reparse/recompile of the framework layer).
        // Costs a larger blob (one-time, shared). env-gated for A/B. Microbench-valid (per-file
        // compile work, not concurrency).
        let handling = if std::env::var("TURBO_SNAP_KEEP").is_ok() {
            v8::FunctionCodeHandling::Keep
        } else {
            v8::FunctionCodeHandling::Clear
        };
        let data = creator.create_blob(handling).expect("framework snapshot");
        save_blob(&path, &data);
        FrameworkSnapshot {
            data: Box::leak(data.to_vec().into_boxed_slice()),
            references: None,
        }
    })
}

/// The window startup blob (turbo-dom#249): the one a previous process saved for this build,
/// reference table and inputs, else a new one, saved for the next process. A rebuilt blob is not
/// byte-identical, and V8 rejects bytecode caches made against another blob, so keeping the
/// blob is what lets every run reuse the on-disk module caches.
fn window_snapshot(chai: &str, flags: &str) -> Option<FrameworkSnapshot> {
    let (references, fingerprint) = turbo_dom_browser_env::browser_env::snapshot_references();
    let path = saved_blob_path("window", blob_key_from("window", fingerprint, chai, flags));
    if let Some(data) = read_saved_blob(&path) {
        return Some(FrameworkSnapshot {
            data,
            references: Some(references),
        });
    }
    let blob = turbo_dom_browser_env::browser_env::snapshot_blob_with(window_framework_prelude)?;
    // saved only when built with the recorded table (the key's fingerprint)
    let same = blob.references.len() == references.len()
        && blob
            .references
            .iter()
            .zip(references)
            .all(|(a, b)| unsafe { a.pointer == b.pointer });
    if same {
        save_blob(&path, blob.data);
    }
    Some(FrameworkSnapshot {
        data: blob.data,
        references: Some(blob.references),
    })
}

// snapshot_blob_with calls this once for its plain default context and once for
// its window context, before the DOM engine bootstrap. Only the latter gets DOM fallbacks.
fn window_framework_prelude(scope: &mut v8::PinScope) {
    thread_local! { static PHASE: std::cell::Cell<u8> = const { std::cell::Cell::new(0) }; }
    framework_prelude(scope);
    let phase = PHASE.with(|phase| {
        let previous = phase.get();
        phase.set(previous + 1);
        previous
    });
    if phase == 1 {
        crate::runtime_profile::install_dom(scope);
    }
}

/// Where a startup blob of `kind` with `key` is kept: the build's cache dir (its name carries
/// the build id, so another binary never reads it).
fn saved_blob_path(kind: &str, key: u64) -> PathBuf {
    cache_dir().join(format!("snapshot-{kind}-{key:016x}.bin"))
}

/// The key of a saved startup blob: what it was built from beyond the build itself (its kind,
/// the reference table's fingerprint, chai's text and the V8 flags).
fn blob_key_from(kind: &str, fingerprint: u64, chai: &str, flags: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    ("runtime-profiles-v1", kind, fingerprint, chai, flags).hash(&mut h);
    h.finish()
}

const SAVED_BLOB_MAGIC: &[u8; 8] = b"TTSNAP01";

/// Save a startup blob: magic, length, content hash, bytes (written atomically).
fn save_blob(path: &Path, data: &[u8]) {
    let mut out = Vec::with_capacity(data.len() + 24);
    out.extend_from_slice(SAVED_BLOB_MAGIC);
    out.extend_from_slice(&(data.len() as u64).to_le_bytes());
    out.extend_from_slice(&blob_hash(data).to_le_bytes());
    out.extend_from_slice(data);
    write_atomic_bytes(path, &out);
}

/// A saved startup blob, leaked for the process, when it is intact (magic, length and hash
/// match): V8 aborts on a damaged blob, so anything else reads as absent.
fn read_saved_blob(path: &Path) -> Option<&'static [u8]> {
    let bytes = std::fs::read(path).ok()?;
    let (header, data) = bytes.split_at_checked(24)?;
    let len = u64::from_le_bytes(header[8..16].try_into().ok()?);
    let hash = u64::from_le_bytes(header[16..24].try_into().ok()?);
    let intact =
        &header[..8] == SAVED_BLOB_MAGIC && data.len() as u64 == len && blob_hash(data) == hash;
    intact.then(|| &*Box::leak(data.to_vec().into_boxed_slice()))
}

fn blob_hash(data: &[u8]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    data.hash(&mut h);
    h.finish()
}

/// The worker isolates' startup blob ([`framework_snapshot`]): the framework layer, and with
/// the window snapshot (`references` set) the window context at
/// `turbo_dom_browser_env::browser_env::SNAPSHOT_WINDOW_CONTEXT` too.
pub(crate) struct FrameworkSnapshot {
    data: &'static [u8],
    references: Option<&'static [v8::ExternalReference]>,
}

// SAFETY: the references are addresses of `extern "C"` functions (turbo-dom's table), immutable
// and valid process-wide; the data is an immutable leaked byte slice.
unsafe impl Send for FrameworkSnapshot {}
unsafe impl Sync for FrameworkSnapshot {}

impl FrameworkSnapshot {
    /// Isolate parameters that deserialize this blob.
    pub(crate) fn create_params(&self) -> v8::CreateParams {
        let params = v8::Isolate::create_params().snapshot_blob(v8::StartupData::from(self.data));
        match self.references {
            Some(references) => params.external_references(std::borrow::Cow::Borrowed(references)),
            None => params,
        }
    }

    /// A new context of an isolate made from this blob: the window context for a DOM file
    /// when the blob has one, else the framework's default context.
    pub(crate) fn new_context<'s>(
        &self,
        scope: &mut v8::PinScope<'s, '_, ()>,
        dom: bool,
    ) -> v8::Local<'s, v8::Context> {
        // Microtasks run only where the host drains them, as Node's do: after each callback the
        // host makes into JS, its nextTicks first, then its promise jobs (drain_microtasks).
        // V8's automatic checkpoint ran the promise jobs first, as the call returned.
        scope.set_microtasks_policy(v8::MicrotasksPolicy::Explicit);
        if dom && self.references.is_some() {
            let index = turbo_dom_browser_env::browser_env::SNAPSHOT_WINDOW_CONTEXT;
            // invariant: a blob with references is a snapshot_blob_with one, which holds it
            return v8::Context::from_snapshot(scope, index, Default::default())
                .expect("the window blob holds the window context");
        }
        v8::Context::new(scope, Default::default())
    }
}

/// Whether worker isolates come from the window snapshot (turbo-dom#249): `TURBO_SNAPSHOT=0`
/// turns it off (the framework-only blob; each DOM file then runs the engine install).
fn window_snapshot_enabled() -> bool {
    WINDOW_SNAPSHOT_WANTED.load(std::sync::atomic::Ordering::Relaxed)
        && window_snapshot_allowed(
            std::env::var("TURBO_SNAPSHOT").ok().as_deref(),
            std::env::var("TURBO_V8_FLAGS").ok().as_deref(),
        )
}

/// `TURBO_SNAPSHOT=0` keeps the framework-only blob, and so do custom V8 flags
/// (`TURBO_V8_FLAGS`, non-empty): code deserialized from the window blob can conflict with
/// them (`--interpreted-frames-native-stack` aborts V8).
fn window_snapshot_allowed(turbo_snapshot: Option<&str>, v8_flags: Option<&str>) -> bool {
    turbo_snapshot != Some("0") && v8_flags.is_none_or(str::is_empty)
}

/// Cleared by [`plan_window_snapshot`] for a run too small to repay the window snapshot.
static WINDOW_SNAPSHOT_WANTED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(true);

/// DOM files from which the window snapshot pays for itself: its one-time build (~170 ms on a
/// quiet M5) against the engine install it saves each DOM file (~20-30 ms).
const WINDOW_SNAPSHOT_MIN_DOM_FILES: usize = 8;

/// Whether a run with `dom_files` DOM-environment files builds the window snapshot.
fn window_snapshot_wanted(dom_files: usize) -> bool {
    dom_files >= WINDOW_SNAPSHOT_MIN_DOM_FILES
}

/// Before [`init_v8`]: build the window snapshot only when the run has enough DOM files to repay
/// it (a single-file or node-only run keeps the framework-only blob and its fast start).
pub fn plan_window_snapshot(files: &[PathBuf]) {
    let dom_files = files
        .iter()
        .filter(|f| needs_dom(f))
        .take(WINDOW_SNAPSHOT_MIN_DOM_FILES)
        .count();
    // A window snapshot reserves context zero, which the Node vm shim needs as a pristine realm.
    // Mixed suites therefore use the framework snapshot for all workers; DOM-only suites retain
    // the faster window snapshot.
    let mixed = window_snapshot_wanted(dom_files) && files.iter().any(|file| !needs_dom(file));
    WINDOW_SNAPSHOT_WANTED.store(
        window_snapshot_wanted(dom_files) && !mixed,
        std::sync::atomic::Ordering::Relaxed,
    );
}

/// The framework layer every worker context starts with: the host platform facts, chai and
/// RUNTIME_JS, evaluated in the snapshot context.
/// glibcVersionRuntime baked into the snapshot: empty (falsy) on musl, a glibc version otherwise.
#[cfg(target_env = "musl")]
const GLIBC_RUNTIME: &str = "";
#[cfg(not(target_env = "musl"))]
const GLIBC_RUNTIME: &str = "2.39";

fn framework_prelude(scope: &mut v8::PinScope) {
    // Bake the REAL host platform/arch (compile-time target) into the snapshot so
    // turbo-dom's index.js loader requires the matching prebuilt .node. Without this
    // the runtime reported 'darwin'/'arm64' everywhere and non-mac hosts loaded the
    // macOS .node -> dlopen fails -> "document is not defined".
    let node_platform = node_platform(std::env::consts::OS);
    let node_arch = node_arch(std::env::consts::ARCH);
    let os_type = node_os_type(std::env::consts::OS);
    // isMusl() reads glibcVersionRuntime: truthy => gnu, falsy => musl.
    let glibc_runtime = GLIBC_RUNTIME;
    let prelude = format!(
        "globalThis.__ttPlatform={node_platform:?};globalThis.__ttArch={node_arch:?};globalThis.__ttOsType={os_type:?};globalThis.__ttGlibc={glibc_runtime:?};"
    );
    let pcode = v8::String::new(scope, &prelude).unwrap();
    v8::Script::compile(scope, pcode, None)
        .unwrap()
        .run(scope)
        .unwrap();
    // chai (turbo-test#160): vitest's expect(x) is a chai Assertion; runtime.js loads it
    // through the globalThis.__ttLoadChai this defines
    let chai = chai_script();
    {
        let tc = std::pin::pin!(v8::TryCatch::new(scope));
        let tc = &mut tc.init();
        let ccode = v8::String::new(tc, &chai).unwrap();
        v8::Script::compile(tc, ccode, None)
            .and_then(|s| s.run(tc))
            .unwrap_or_else(|| chai_missing("chai failed to load"));
    }
    let runtime = crate::runtime_sources::shared_runtime_source();
    let code = v8::String::new(scope, &runtime).unwrap();
    let s = v8::Script::compile(scope, code, None).unwrap();
    s.run(scope).unwrap();
}

/// Where chai's ES-module build is: `TURBO_CHAI` (cli.js sets it to the `chai` this npm package
/// depends on); in this crate's unit tests, the repo's `node_modules/chai` (`npm ci`).
fn chai_path() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("TURBO_CHAI") {
        return Some(PathBuf::from(p));
    }
    if cfg!(test) {
        return Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("node_modules/chai/index.js"));
    }
    None
}

/// No chai, no expect: say so and stop (never a silent fallback).
fn chai_missing(why: &str) -> ! {
    let msg = format!(
        "turbo-test: {why}\nturbo-test needs the `chai` package it depends on (vitest's expect is chai): \
         run it through its npm launcher (cli.js), which passes TURBO_CHAI, or set TURBO_CHAI to chai's index.js."
    );
    eprintln!("{msg}");
    std::process::exit(1);
}

/// chai's `index.js` (an ES module) lowered to CommonJS by the native ESM→CJS emitter, wrapped
/// into `globalThis.__ttLoadChai(EventTarget, Event)`, which runtime.js calls with private host
/// classes (chai's plugin events need them, apart from the DOM environment's: turbo-test#203) and
/// which returns chai's exports.
fn chai_script() -> String {
    let Some(path) = chai_path() else {
        chai_missing("TURBO_CHAI is not set");
    };
    let src = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| chai_missing(&format!("cannot read chai at {}: {e}", path.display())));
    let cjs = crate::esm_cjs::emit_with(&path, &src, false).unwrap_or_else(|| {
        chai_missing(&format!(
            "cannot lower chai at {} to CommonJS",
            path.display()
        ))
    });
    format!(
        "globalThis.__ttLoadChai = (EventTarget, Event) => {{ const module = {{ exports: {{}} }}; (function (module, exports) {{\n{cjs}\n}})(module, module.exports); return module.exports; }};"
    )
}

/// Node's `process.platform` for a Rust `std::env::consts::OS`.
fn node_platform(os: &str) -> &str {
    match os {
        "macos" => "darwin",
        "windows" => "win32",
        other => other, // "linux", "freebsd", ...
    }
}

/// Node's `process.arch` for a Rust `std::env::consts::ARCH`.
fn node_arch(arch: &str) -> &str {
    match arch {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        other => other,
    }
}

/// Node's `os.type()` for a Rust `std::env::consts::OS`.
fn node_os_type(os: &str) -> &str {
    match os {
        "macos" => "Darwin",
        "windows" => "Windows_NT",
        "linux" => "Linux",
        other => other,
    }
}

/// Where the test `console.*` forwarding (`[js] [log] …` lines, runtime.js `__emit` → native
/// `log`) goes: stderr when set. The CLI sets it when a machine artifact (json/junit/tap) owns
/// stdout, so test output can't corrupt the parsed artifact; human reporters keep it on stdout.
pub static CONSOLE_TO_STDERR: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// native `log(...parts)`: one `[js] <parts joined by spaces>` line (see [`CONSOLE_TO_STDERR`]).
fn native_log(scope: &mut v8::PinScope, args: v8::FunctionCallbackArguments, _rv: v8::ReturnValue) {
    let mut parts = Vec::new();
    for i in 0..args.length() {
        parts.push(args.get(i).to_rust_string_lossy(scope));
    }
    if CONSOLE_TO_STDERR.load(Ordering::Relaxed) {
        eprintln!("[js] {}", parts.join(" "));
    } else {
        println!("[js] {}", parts.join(" "));
    }
}

/// native `__ttWrite(fd, text)`: `process.stdout.write` / `process.stderr.write` (runtime.js) —
/// the text as is, to stdout for fd 1 (stderr while [`CONSOLE_TO_STDERR`] is set, as console
/// output) and to stderr otherwise (turbo-test#70).
fn native_write(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    _rv: v8::ReturnValue,
) {
    use std::io::Write;
    let fd = args.get(0).int32_value(scope).unwrap_or(1);
    let text = args.get(1).to_rust_string_lossy(scope);
    if fd == 1 && !CONSOLE_TO_STDERR.load(Ordering::Relaxed) {
        let mut out = std::io::stdout().lock();
        let _ = out.write_all(text.as_bytes());
        let _ = out.flush();
    } else {
        let _ = std::io::stderr().lock().write_all(text.as_bytes());
    }
}

// Tinybench runs inside V8, so its Node engine floor does not constrain npm consumers.
const TINYBENCH_SOURCE: &str = include_str!("../vendor/tinybench-6.2.3/index.js");
fn benchmark_factory_source() -> &'static str {
    static SOURCE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    SOURCE.get_or_init(|| {
        let cjs = crate::esm_cjs::emit_with(
            Path::new("<turbo-test:tinybench>.js"), TINYBENCH_SOURCE, false,
        ).expect("pinned Tinybench module lowers to CommonJS");
        format!("(function(EventTarget,globalThis){{const module={{exports:{{}}}};const exports=module.exports;\n{cjs}\nreturn module.exports;}})")
    })
}
fn benchmark_host<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event: v8::Local<'s, v8::Value>,
) -> Option<v8::Local<'s, v8::Object>> {
    let global = scope.get_current_context().global(scope);
    let host = v8::Object::new(scope);
    host.set_prototype(scope, global.into())?;
    let key = v8::String::new(scope, "Event")?;
    host.create_data_property(scope, key.into(), event)?;
    Some(host)
}
fn compile_benchmark_engine<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    source: &str,
    target: v8::Local<'s, v8::Value>,
    event: v8::Local<'s, v8::Value>,
) -> Option<v8::Local<'s, v8::Value>> {
    let global = scope.get_current_context().global(scope);
    let host = benchmark_host(scope, event)?;
    let code = v8::String::new(scope, source)?;
    let name = v8::String::new(scope, "<turbo-test:tinybench>")?;
    let origin = script_origin(scope, name);
    let factory = v8::Script::compile(scope, code, Some(&origin))?.run(scope)?;
    let factory =
        v8::Local::<v8::Function>::try_from(factory).expect("benchmark factory expression");
    factory.call(scope, global.into(), &[target, host.into()])
}

fn native_load_benchmark_engine(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let global = scope.get_current_context().global(scope);
    let key = v8::String::new(scope, "__ttBenchmarkEngine").expect("short engine cache key");
    if let Some(engine) = global
        .get(scope, key.into())
        .filter(|value| value.is_object())
    {
        rv.set(engine);
        return;
    }
    let target = v8::Local::new(scope, args.get(0));
    let event = v8::Local::new(scope, args.get(1));
    if let Some(engine) = compile_benchmark_engine(scope, benchmark_factory_source(), target, event)
    {
        global.define_own_property(scope, key.into(), engine, v8::PropertyAttribute::DONT_ENUM);
        rv.set(engine);
    }
}

/// native `__ttCallSite()`: the original `[line, column]` of the innermost stack frame in the test
/// file (location.rs), or `undefined` — where the runtime's `test(...)` was called from.
fn native_call_site(
    scope: &mut v8::PinScope,
    _args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let site = v8::StackTrace::current_stack_trace(scope, 64).and_then(|trace| {
        (0..trace.get_frame_count()).find_map(|i| {
            let frame = trace.get_frame(scope, i)?;
            let name = frame
                .get_script_name(scope)
                .map(|n| n.to_rust_string_lossy(scope))
                .unwrap_or_default();
            crate::location::resolve(&name, frame.get_line_number(), frame.get_column())
        })
    });
    if let Some((line, col)) = site {
        let items = [
            v8::Integer::new(scope, line as i32).into(),
            v8::Integer::new(scope, col as i32).into(),
        ];
        rv.set(v8::Array::new_with_elements(scope, &items).into());
    }
}

/// Re-bind native callbacks into a fresh (snapshot-derived) context.
/// os.tmpdir() as Node's: TMPDIR, else TMP, else TEMP, else /tmp, without a trailing slash.
fn node_tmpdir(var: impl Fn(&str) -> Option<String>) -> String {
    let dir = ["TMPDIR", "TMP", "TEMP"]
        .iter()
        .find_map(|k| var(k).filter(|v| !v.is_empty()))
        .unwrap_or_else(|| "/tmp".to_string());
    match dir.strip_suffix('/') {
        Some(trimmed) if !trimmed.is_empty() => trimmed.to_string(),
        _ => dir,
    }
}

/// turbo-test#316: `__ttRegBundled(absolute_path, init)`, called by a package bundle for each
/// sub-module as it is defined: when a `require('pkg/subpath')` already loaded that file, the
/// bundle uses that instance (`init` becomes `() => its exports`); otherwise `init` is registered
/// to run on the module's first require — from the bundle or outside — so both share it.
fn native_reg_bundled(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let abs = PathBuf::from(&*args.get(0).to_rust_string_lossy(scope));
    let init = args.get(1);
    let loaded = REGISTRY.with(|r| real_loaded_exports(&r.borrow(), &abs));
    let returned = match loaded {
        Some(exports) => {
            let exports = v8::Local::new(scope, &exports);
            v8::Function::builder(return_data)
                .data(exports)
                .build(scope)
                .map(Into::into)
        }
        None => Some(shared_lazy_init(scope, abs, init).unwrap_or(init)),
    };
    if let Some(v) = returned {
        rv.set(v);
    }
}

/// The init a bundle uses for a sub-module not loaded yet: the one another bundle of the package
/// already registered for the file (one instance per file, as in Node — else a provider and its
/// consumers from different entries hold different copies of a context module); `None` when
/// there is none, after registering this bundle's own `init` — also when the path is mocked: a
/// mocked require never reaches it, the original (importOriginal / requireActual) does.
fn shared_lazy_init<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: PathBuf,
    init: v8::Local<v8::Value>,
) -> Option<v8::Local<'s, v8::Value>> {
    if let Some(registered) = REGISTRY.with(|r| r.borrow().cjs_lazy.get(&abs).cloned()) {
        return Some(v8::Local::new(scope, &registered).into());
    }
    if let Ok(f) = v8::Local::<v8::Function>::try_from(init) {
        let f = v8::Global::new(scope, f);
        REGISTRY.with(|r| r.borrow_mut().cjs_lazy.insert(abs, f));
    }
    None
}

/// The REAL instance of `abs` already loaded, for a bundle to share: never a mock (the test's,
/// not the package's own internal require — vitest leaves node_modules to Node); for a mocked
/// path, the real exports its original was loaded with, if it was.
fn real_loaded_exports(reg: &Registry, abs: &Path) -> Option<v8::Global<v8::Value>> {
    if reg.mocks.contains_key(abs) {
        return reg.real_exports.get(abs).cloned();
    }
    reg.cjs_synth_by_path
        .contains_key(abs)
        .then(|| reg.cjs_exports.get(abs).cloned())
        .flatten()
}

/// `load_cjs`'s short cuts: an already loaded module, or a bundled one's lazy init.
fn loaded_or_lazy(scope: &mut v8::PinScope, abs: &Path) -> Option<Option<()>> {
    if REGISTRY.with(|r| r.borrow().cjs_synth_by_path.contains_key(abs)) {
        return Some(Some(()));
    }
    load_lazy_bundled(scope, abs)
}

/// A bundled sub-module's first require: run the bundle's init (`native_reg_bundled`) and
/// register its exports. `None` when `abs` has no pending init.
fn load_lazy_bundled(scope: &mut v8::PinScope, abs: &Path) -> Option<Option<()>> {
    let pending = REGISTRY.with(|r| r.borrow_mut().cjs_lazy.remove(abs))?;
    let factory = v8::Local::new(scope, &pending);
    let undefined = v8::undefined(scope).into();
    let exports = factory.call(scope, undefined, &[]);
    if exports.is_none() {
        // it threw: not cached (Node drops a failed module), the next require runs it again
        REGISTRY.with(|r| r.borrow_mut().cjs_lazy.insert(abs.to_path_buf(), pending));
    }
    let global = scope.get_current_context().global(scope);
    Some(exports.and_then(|e| register_cjs_exports(scope, global, abs, e)))
}

fn install_legacy_bridge(scope: &mut v8::PinScope, global: v8::Local<v8::Object>) {
    if crate::legacy_addon_bridge::enabled() {
        bind_fn(
            scope,
            global,
            "__ttLegacyAddonRequest",
            crate::legacy_addon_bridge::native_request,
        );
        bind_fn(
            scope,
            global,
            "__ttLegacyIsNativeError",
            crate::legacy_addon_bridge::native_is_error,
        );
        bind_fn(
            scope,
            global,
            "__ttLegacyBindingsChanged",
            legacy_bindings_changed,
        );
        run_js(scope, &crate::legacy_addon_source::guest_source());
    }
}

#[cfg(feature = "dom-raster")]
fn install_dom_raster(scope: &mut v8::PinScope, global: v8::Local<v8::Object>) {
    if std::env::var("TURBO_DOM_RASTER").as_deref() == Ok("1") {
        bind_fn(
            scope,
            global,
            "__ttRasterFreeze",
            crate::dom_raster::native_freeze,
        );
        bind_fn(
            scope,
            global,
            "__ttRasterPaint",
            crate::dom_raster::native_paint,
        );
    }
}

fn install_natives(scope: &mut v8::PinScope, global: v8::Local<v8::Object>) {
    crate::fast_bytes::install(scope, global);
    install_unhandled_frame_natives(scope, global);
    crate::unhandled::install(scope, global);
    bind_fn(scope, global, "__ttIsPromise", fs_is_promise);
    bind_fn(scope, global, "__ttJestEsmKey", jest_esm_mocks::native_key);
    bind_fn(
        scope,
        global,
        "__ttJestEsmCache",
        jest_esm_mocks::native_cache,
    );
    bind_fn(
        scope,
        global,
        "__ttJestEsmDependencies",
        jest_esm_mocks::native_dependencies,
    );
    bind_fn(
        scope,
        global,
        "__ttJestEsmLoad",
        jest_esm_mocks::native_load,
    );
    bind_fn(
        scope,
        global,
        "__ttJestEsmNamespace",
        jest_esm_mocks::native_namespace,
    );
    #[cfg(feature = "dom-raster")]
    install_dom_raster(scope, global);
    install_legacy_bridge(scope, global);
    bind_fn(
        scope,
        global,
        "__ttPortCreate",
        crate::message_port::native_create,
    );
    bind_fn(scope, global, "__ttPortId", crate::message_port::native_id);
    bind_fn(
        scope,
        global,
        "__ttPortDetached",
        crate::message_port::native_detached,
    );
    bind_fn(
        scope,
        global,
        "__ttPortDetach",
        crate::message_port::native_detach,
    );
    bind_fn(scope, global, "log", native_log);
    bind_fn(scope, global, "__ttWrite", native_write);
    bind_fn(scope, global, "__ttCallSite", native_call_site);
    bind_fn(
        scope,
        global,
        "__ttLoadBenchmarkEngine",
        native_load_benchmark_engine,
    );
    bind_fn(scope, global, "__nativeRequire", native_require);
    bind_fn(scope, global, "__ttRegBundled", native_reg_bundled);
    bind_fn(scope, global, "__ttRegisterMock", native_register_mock);
    bind_fn(
        scope,
        global,
        "__ttRegisterVirtualMock",
        native_register_virtual_mock,
    );
    bind_fn(scope, global, "__ttImportActual", native_import_actual);
    bind_fn(scope, global, "__ttResetModules", native_reset_modules);
    bind_fn(scope, global, "__ttSaveModules", native_save_modules);
    bind_fn(scope, global, "__ttRestoreModules", native_restore_modules);
    bind_fn(scope, global, "__ttUnmock", native_unmock);
    bind_fn(scope, global, "__ttResolveSpec", native_resolve_spec);
    bind_fn(scope, global, "__ttRequireResolve", native_require_resolve);
    bind_fn(scope, global, "__ttRequireStack", native_require_stack);
    bind_fn(scope, global, "__ttCache", native_require_cache);
    bind_fn(scope, global, "__ttRunMicrotasks", run_microtasks);
    bind_fn(scope, global, "__fs_existsSync", fs_exists_sync);
    bind_fn(scope, global, "__ttFsWatch", crate::fs_watch::native_watch);
    bind_fn(scope, global, "__ttFsGlobMatch", fs_glob_match);
    bind_fn(scope, global, "__fs_readdir", fs_readdir);
    bind_fn(scope, global, "__fs_stat", fs_stat);
    bind_fn(scope, global, "__fs_realpath", fs_realpath);
    bind_fn(scope, global, "__fs_readlink", fs_readlink);
    bind_fn(scope, global, "__fs_readFile", fs_read_file);
    bind_fn(scope, global, "__fs_writeFile", fs_write_file);
    bind_fn(scope, global, "__fs_mkdir", fs_mkdir);
    bind_fn(scope, global, "__fs_mkdtemp", fs_mkdtemp);
    bind_fn(scope, global, "__fs_copyFile", fs_copy_file);
    bind_fn(scope, global, "__fs_remove", fs_remove);
    bind_fn(scope, global, "__fs_symlinkSync", fs_symlink_sync);
    // fs access / chmod / rename / open and FileHandle descriptors (turbo-test#420)
    #[cfg(unix)]
    {
        bind_fn(
            scope,
            global,
            "__fs_access",
            crate::fs_handles::native_access,
        );
        bind_fn(scope, global, "__fs_chmod", crate::fs_handles::native_chmod);
        bind_fn(
            scope,
            global,
            "__fs_rename",
            crate::fs_handles::native_rename,
        );
        bind_fn(
            scope,
            global,
            "__fs_openFlags",
            crate::fs_handles::native_open_flags,
        );
        bind_fn(scope, global, "__fs_open", crate::fs_handles::native_open);
        bind_fn(scope, global, "__fs_read", crate::fs_handles::native_read);
        bind_fn(scope, global, "__fs_write", crate::fs_handles::native_write);
        bind_fn(scope, global, "__fs_fdOp", crate::fs_handles::native_fd_op);
    }
    // process.uptime / memoryUsage / cpuUsage / resourceUsage / umask (turbo-test#419)
    crate::process_usage::mark_start();
    bind_fn(
        scope,
        global,
        "__ttUptime",
        crate::process_usage::native_uptime,
    );
    bind_fn(
        scope,
        global,
        "__ttHeapUsage",
        crate::process_usage::native_heap_usage,
    );
    bind_fn(
        scope,
        global,
        "__ttResidentSetSize",
        crate::process_usage::native_resident_set_size,
    );
    #[cfg(unix)]
    {
        bind_fn(
            scope,
            global,
            "__ttCpuUsage",
            crate::process_usage::native_cpu_usage,
        );
        bind_fn(
            scope,
            global,
            "__ttResourceUsage",
            crate::process_usage::native_resource_usage,
        );
        bind_fn(
            scope,
            global,
            "__ttUmask",
            crate::process_usage::native_umask,
        );
    }
    // process.cwd(): the process's working directory, as vitest's workers report it; os.tmpdir()
    // and os.homedir() as Node computes them
    let cwd = std::env::current_dir().map(|d| d.to_string_lossy().into_owned());
    for (name, value) in [
        ("__ttProcessCwd", cwd.ok()),
        (
            "__ttNodeExecutable",
            crate::process_compat::node_executable(),
        ),
        ("__ttTmpdir", Some(node_tmpdir(|k| std::env::var(k).ok()))),
        ("__ttHomedir", std::env::var("HOME").ok()),
    ] {
        if let Some(value) = value {
            let key = v8::String::new(scope, name).unwrap();
            let value = v8::String::new(scope, &value).unwrap();
            global.set(scope, key.into(), value.into());
        }
    }
    bind_fn(scope, global, "__ttSha1", crate::crypto_compat::native_sha1);
    bind_fn(
        scope,
        global,
        "__ttCryptoHashes",
        crate::crypto_compat::native_crypto_hashes,
    );
    bind_fn(
        scope,
        global,
        "__ttSha256",
        crate::crypto_compat::native_sha256,
    );
    bind_fn(
        scope,
        global,
        "__ttRandomBytes",
        crate::aes_compat::native_random_bytes,
    );
    bind_fn(scope, global, "__ttIsIP", crate::node_compat::native_is_ip);
    bind_fn(scope, global, "__ttGzip", crate::node_compat::native_gzip);
    bind_fn(
        scope,
        global,
        "__ttZlibOpen",
        crate::zlib_stream::native_zlib_open,
    );
    bind_fn(
        scope,
        global,
        "__ttZlibWrite",
        crate::zlib_stream::native_zlib_write,
    );
    bind_fn(
        scope,
        global,
        "__ttZlibClose",
        crate::zlib_stream::native_zlib_close,
    );
    bind_fn(
        scope,
        global,
        "__ttV8Serialize",
        crate::node_compat::native_serialize,
    );
    bind_fn(
        scope,
        global,
        "__ttV8Deserialize",
        crate::node_compat::native_deserialize,
    );
    bind_fn(
        scope,
        global,
        "__ttStructuredClone",
        crate::structured_clone::native_structured_clone,
    );
    bind_fn(
        scope,
        global,
        "__ttTextEncoding",
        crate::text_decoder::native_text_encoding,
    );
    bind_fn(
        scope,
        global,
        "__ttTextDecoderId",
        crate::text_decoder::native_text_decoder_id,
    );
    bind_fn(
        scope,
        global,
        "__ttTextDecode",
        crate::text_decoder::native_text_decode,
    );
    bind_fn(
        scope,
        global,
        "__ttIdnaToAscii",
        crate::idna::native_idna_to_ascii,
    );
    install_runtime_flags(scope);
    let prelude = runtime_prelude();
    if !prelude.is_empty() {
        if let Some(code) = v8::String::new(scope, &prelude) {
            if let Some(s) = v8::Script::compile(scope, code, None) {
                s.run(scope);
            }
        }
    }
    install_host_env(scope, global);
    run_js(scope, &process_ids_js(std::process::id(), host_parent_id()));
    // the clock origins are per run, not the cached snapshot's creation time (#447, #448)
    run_js(scope, "globalThis.__ttRunStart();");
    if crate::runtime_profile::is_node() {
        install_backend_natives(scope, global);
        crate::runtime_profile::install_backend(scope);
    } else {
        bind_fn(scope, global, "__ttActivateBackend", activate_backend);
    }
}

// A DOM context's first use of a backend capability (tty, zlib, child_process, crypto
// ciphers, ...) installs the backend natives and payload into it, as vitest's jsdom has all of
// Node. A reused context then counts as Node, so the next DOM file gets a fresh isolate.
fn activate_backend(
    scope: &mut v8::PinScope,
    _args: v8::FunctionCallbackArguments,
    _rv: v8::ReturnValue,
) {
    if crate::runtime_profile::is_node() {
        return;
    }
    crate::runtime_profile::activate_node();
    mark_reuse_backend();
    let global = scope.get_current_context().global(scope);
    install_backend_natives(scope, global);
    crate::runtime_profile::install_backend(scope);
}

fn reset_backend_transports() {
    crate::http_compat::reset();
    crate::async_process::reset();
    crate::tcp_compat::reset();
}

fn install_unhandled_frame_natives(scope: &mut v8::PinScope, global: v8::Local<v8::Object>) {
    let empty = v8::undefined(scope);
    scope.set_continuation_preserved_embedder_data(empty.into());
    bind_fn(
        scope,
        global,
        "__ttUnhandledFrameGet",
        crate::async_context::native_get_frame,
    );
    bind_fn(
        scope,
        global,
        "__ttUnhandledFrameSet",
        crate::async_context::native_set_frame,
    );
}

fn install_backend_natives(scope: &mut v8::PinScope, global: v8::Local<v8::Object>) {
    reset_backend_transports();
    bind_fn(
        scope,
        global,
        "__ttAsyncFrameGet",
        crate::async_context::native_get_frame,
    );
    bind_fn(
        scope,
        global,
        "__ttAsyncFrameSet",
        crate::async_context::native_set_frame,
    );
    bind_fn(
        scope,
        global,
        "__ttSpawnSync",
        crate::process_compat::native_spawn_sync,
    );
    bind_fn(scope, global, "__ttHttp", crate::http_compat::native_http);
    bind_fn(
        scope,
        global,
        "__ttAsyncProcess",
        crate::async_process::native_async_process,
    );
    bind_fn(scope, global, "__ttTcp", crate::tcp_compat::native_tcp);
    bind_fn(
        scope,
        global,
        "__ttDecryptPkcs8",
        crate::encrypted_pkcs8::native_decrypt_pkcs8,
    );
    bind_fn(
        scope,
        global,
        "__ttEncryptPkcs8",
        crate::encrypted_pkcs8::native_encrypt_pkcs8,
    );
    bind_fn(
        scope,
        global,
        "__ttBlockList",
        crate::blocklist::native_blocklist,
    );
    bind_fn(
        scope,
        global,
        "__ttVmCreate",
        crate::vm_compat::native_create_context,
    );
    bind_fn(
        scope,
        global,
        "__ttVmRun",
        crate::vm_compat::native_run_context,
    );
    bind_fn(
        scope,
        global,
        "__ttVmCompile",
        crate::vm_compat::native_compile_script,
    );
    bind_fn(
        scope,
        global,
        "__ttVmFunction",
        crate::vm_compat::native_compile_function,
    );
    bind_fn(
        scope,
        global,
        "__ttVmCall",
        crate::vm_compat::native_call_function,
    );
    bind_fn(
        scope,
        global,
        "__ttVmNamespace",
        crate::vm_compat::native_namespace,
    );
    bind_fn(scope, global, "__ttEc", crate::key_compat::native_ec);
    bind_fn(
        scope,
        global,
        "__ttDrainAsyncHookTasks",
        crate::async_hooks::native_drain_hook_tasks,
    );
    bind_fn(
        scope,
        global,
        "__ttSetPromiseHooks",
        crate::async_hooks::native_set_promise_hooks,
    );
    bind_fn(scope, global, "__ttRsa", crate::rsa_compat::native_rsa);
    bind_fn(scope, global, "__ttX509", crate::x509_compat::native_x509);
    bind_fn(
        scope,
        global,
        "__ttAesGcm",
        crate::aes_compat::native_aes_gcm,
    );
}

/// Stack / CI / snapshot-update / name-pattern globals for the runtime, from the CLI's env.
fn install_runtime_flags(scope: &mut v8::PinScope) {
    // `--node-features 22|24|26` / `TURBO_NODE_FEATURES` / config `test.nodeFeatures`
    // (turbo-test#453): which Node version's behaviour baseline-vs-opt-in gates read. 22 (LTS,
    // what the four Flux apps run on) is the baseline and default. Installed here (not at
    // snapshot time) so the flag is live per run — a cached snapshot ships no stale value.
    let node_features = match std::env::var("TURBO_NODE_FEATURES").as_deref() {
        Ok("22") => 22,
        Ok("24") => 24,
        Ok("26") => 26,
        _ => 22,
    };
    compile_and_run(
        scope,
        &format!("globalThis.__ttNodeFeatures={node_features};"),
    );
    if std::env::var("TURBO_STACK").is_ok() {
        compile_and_run(scope, "globalThis.__TT_STACK=true");
    }
    // `-u/--update` → write/overwrite obsolete-or-missing snapshots instead of failing the
    // comparison (vitest's --update semantics). Plumbed via TURBO_UPDATE_SNAPSHOTS env (set by
    // the CLI) → globalThis.__TT_UPDATE_SNAPSHOTS, read by toMatchSnapshot in the runtime.
    // On CI (vitest: std-env's isCI) a missing snapshot is not written: it fails (turbo-test#73).
    if crate::ci::is_ci_env() {
        run_js(scope, "globalThis.__TT_CI=true;");
    }
    if std::env::var("TURBO_UPDATE_SNAPSHOTS").is_ok() {
        compile_and_run(scope, "globalThis.__TT_UPDATE_SNAPSHOTS=true");
    }
    // `-t/--testNamePattern` → expose the regex source to the runtime, which compiles it once and
    // skips non-matching tests. JSON-encode so any regex metacharacter survives the JS literal.
    if let Ok(pat) = std::env::var("TURBO_TEST_NAME_PATTERN") {
        let js = format!("globalThis.__TT_NAME_PATTERN={};", json_string(&pat));
        compile_and_run(scope, &js);
    }
}

/// Compile `src` and run it; silently drop a compile-time or runtime failure (the installer
/// paths are best-effort — a knob that fails to install leaves the runtime at its default).
fn compile_and_run(scope: &mut v8::PinScope, src: &str) {
    if let Some(code) = v8::String::new(scope, src) {
        if let Some(s) = v8::Script::compile(scope, code, None) {
            s.run(scope);
        }
    }
}

/// The runtime's execution-control prelude script (empty when no knob is set).
fn runtime_prelude() -> String {
    // Execution-control knobs from the CLI, plumbed to the runtime the same way as the name
    // pattern: env (set by cli.rs) → global the runtime reads. All optional.
    //   --testTimeout → __TT_DEFAULT_TIMEOUT (ms), --hookTimeout → __TT_HOOK_TIMEOUT (ms),
    //   --maxConcurrency → __TT_MAX_CONCURRENCY, --sequence.concurrent → __TT_SEQUENCE_CONCURRENT,
    //   --retry → __TT_DEFAULT_RETRY,
    //   --silent → __TT_SILENT, --no-allowOnly → __TT_FORBID_ONLY,
    //   --passWithNoTests → __TT_PASS_WITH_NO_TESTS.
    let mut prelude = String::new();
    // the numeric knobs (ignored unless a whole number). testTimeout / hookTimeout also accept
    // `Infinity` (turbo-test#273; vitest's withTimeout rule).
    for (var, global) in [
        ("TURBO_TEST_TIMEOUT", "__TT_DEFAULT_TIMEOUT"),
        ("TURBO_HOOK_TIMEOUT", "__TT_HOOK_TIMEOUT"),
        ("TURBO_MAX_CONCURRENCY", "__TT_MAX_CONCURRENCY"),
        ("TURBO_TEST_RETRY", "__TT_DEFAULT_RETRY"),
    ] {
        let Ok(v) = std::env::var(var) else { continue };
        if let Ok(n) = v.parse::<u64>() {
            prelude.push_str(&format!("globalThis.{global}={n};"));
        } else if v == "Infinity" && matches!(global, "__TT_DEFAULT_TIMEOUT" | "__TT_HOOK_TIMEOUT")
        {
            prelude.push_str(&format!("globalThis.{global}=Infinity;"));
        }
    }
    append_boolean_flags(&mut prelude);
    append_tag_globals(&mut prelude);
    append_fetch_mock_flag(&mut prelude);
    append_serializer_compat_flag(&mut prelude);
    crate::plugin_matchers::append_capture_flag(&mut prelude);
    prelude
}

/// Vitest's test tags (cli.rs / launcher.rs set the env): `__TT_TAGS` (the config's tag
/// definitions), `__TT_TAGS_FILTER` (the filter expressions) and `__TT_STRICT_TAGS=false`.
fn append_tag_globals(prelude: &mut String) {
    if let Ok(defs) = std::env::var(crate::cli::TAGS_ENV) {
        prelude.push_str(&format!(
            "globalThis.__TT_TAGS=JSON.parse({});",
            json_string(&defs)
        ));
    }
    if let Ok(filter) = std::env::var(crate::cli::TAGS_FILTER_ENV) {
        let expressions: Vec<&str> = filter.split('\u{1f}').collect();
        prelude.push_str(&format!(
            "globalThis.__TT_TAGS_FILTER={};",
            serde_json::json!(expressions)
        ));
    }
    if std::env::var(crate::cli::STRICT_TAGS_ENV).as_deref() == Ok("0") {
        prelude.push_str("globalThis.__TT_STRICT_TAGS=false;");
    }
}

fn append_serializer_compat_flag(prelude: &mut String) {
    let value = std::env::var("TURBO_SERIALIZER_COMPAT").unwrap_or_default();
    let encoded = serde_json::Value::String(value);
    prelude.push_str(&format!("globalThis.__TT_SERIALIZER_COMPAT={encoded};"));
}

/// Host mode stays fixed even when guest code stubs process or edits its environment.
fn append_fetch_mock_flag(prelude: &mut String) {
    let enabled = matches!(
        std::env::var("TURBO_FETCH_MOCK").as_deref(),
        Ok("1" | "true")
    );
    prelude.push_str(&format!("globalThis.__TT_FETCH_MOCK={enabled};"));
}

/// Emit `globalThis.__TT_X=true;` for every boolean knob the runtime reads from env/config.
fn append_boolean_flags(prelude: &mut String) {
    const ENV_FLAGS: &[(&str, &str)] = &[
        ("TURBO_SEQUENCE_CONCURRENT", "__TT_SEQUENCE_CONCURRENT"),
        ("TURBO_TEST_SILENT", "__TT_SILENT"),
        ("TURBO_TEST_FORBID_ONLY", "__TT_FORBID_ONLY"),
        // --reporter junit → each test's console output goes to the report (turbo-test#81)
        ("TURBO_CAPTURE_LOGS", "__TT_CAPTURE_LOGS"),
        // vitest's human reporters with colours on (turbo-test#94) → console values and diffs
        // are coloured as vitest's worker colours them
        ("TURBO_COLORS", "__TT_COLORS"),
        // --passWithNoTests (launcher) → a file with no tests at all passes instead of failing
        ("TURBO_PASS_WITH_NO_TESTS", "__TT_PASS_WITH_NO_TESTS"),
    ];
    for (var, global) in ENV_FLAGS {
        if std::env::var(var).is_ok() {
            prelude.push_str(&format!("globalThis.{global}=true;"));
        }
    }
    // --includeTaskLocation / test.includeTaskLocation → record each test's call site
    if crate::location::enabled() {
        prelude.push_str("globalThis.__TT_TASK_LOCATION=true;");
    }
}

/// process.env as vitest's (turbo-test#143, #156): the environment turbo-test was started with, in
/// its order (a non-UTF-8 name / value lossily decoded), then vitest's own variables. The host's
/// NODE_ENV wins (vitest only defaults it to 'test'); runtime.js's TEST / VITEST / BASE_URL / MODE
/// / VITEST_MODE / SSR / ... replace the host's; PROD is '1' (DEV '') under NODE_ENV=production;
/// FORCE_TTY is 'true' when stdout is a terminal. The object is filled in place: `node:process`'s
/// `env` and `import.meta.env` read this same object.
fn install_host_env(scope: &mut v8::PinScope, global: v8::Local<v8::Object>) {
    let host = v8::Object::new(scope);
    for (k, v) in std::env::vars_os() {
        // (a variable is far below V8's string limit: the environment is ARG_MAX-bounded)
        if let (Some(k), Some(v)) = (
            v8::String::new(scope, &k.to_string_lossy()),
            v8::String::new(scope, &v.to_string_lossy()),
        ) {
            host.set(scope, k.into(), v.into());
        }
    }
    let key = v8::String::new(scope, "__ttHostEnv").unwrap();
    global.set(scope, key.into(), host.into());
    use std::io::IsTerminal;
    if std::io::stdout().is_terminal() {
        run_js(scope, "globalThis.process.env.FORCE_TTY = 'true';");
    }
    run_js(
        scope,
        "(() => { const e = globalThis.process.env, h = globalThis.__ttHostEnv; __consoleHostTerm = h.TERM; delete globalThis.__ttHostEnv; \
         const own = { ...e }; for (const k of Object.keys(e)) delete e[k]; Object.assign(e, h); \
         if (h.NODE_ENV !== undefined) delete own.NODE_ENV; Object.assign(e, own); \
         e.PROD = e.NODE_ENV === 'production' ? '1' : ''; e.DEV = e.PROD ? '' : '1'; })();",
    );
}

/// process.pid / process.ppid as Node defines them: this host process's ids (per run, so not in
/// the snapshot), pid an own read-only data property and ppid an own writable one. Without a
/// parent id (non-unix hosts) ppid stays undefined rather than a made-up value.
fn process_ids_js(pid: u32, ppid: Option<u32>) -> String {
    let ppid = ppid.map_or(String::new(), |ppid| {
        format!(", ppid: {{ value: {ppid}, writable: true, enumerable: true, configurable: true }}")
    });
    format!(
        "Object.defineProperties(globalThis.process, {{ \
         pid: {{ value: {pid}, writable: false, enumerable: true, configurable: true }}{ppid} }});"
    )
}

#[cfg(unix)]
fn host_parent_id() -> Option<u32> {
    Some(std::os::unix::process::parent_id())
}

#[cfg(not(unix))]
fn host_parent_id() -> Option<u32> {
    None
}

/// Minimal JSON string encoder for embedding a Rust string as a JS string literal.
fn json_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// native fs.existsSync(path) -> bool
/// Node's `runMicrotasks` binding: a host pump's callback scope runs one event's promise jobs
/// before the next event (`__hostCallback` in runtime.js). A no-op inside a running checkpoint.
fn run_microtasks(
    scope: &mut v8::PinScope,
    _args: v8::FunctionCallbackArguments,
    _rv: v8::ReturnValue,
) {
    scope.perform_microtask_checkpoint();
}

fn fs_glob_match(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let pattern = args.get(0).to_rust_string_lossy(scope);
    let path = args.get(1).to_rust_string_lossy(scope);
    let options = glob::MatchOptions {
        case_sensitive: true,
        require_literal_separator: true,
        require_literal_leading_dot: true,
    };
    let matches = crate::coverage::expand_braces(&pattern)
        .iter()
        .any(|pattern| {
            glob::Pattern::new(pattern).is_ok_and(|pattern| pattern.matches_with(&path, options))
        });
    rv.set(v8::Boolean::new(scope, matches).into());
}

fn fs_is_promise(
    _scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    rv.set_bool(args.get(0).is_promise());
}

fn fs_exists_sync(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let p = args.get(0).to_rust_string_lossy(scope);
    rv.set_bool(Path::new(&p).exists());
}

/// The Node error code and description of an OS error (`EEXIST`, "file already exists"), as
/// libuv names them; None for an error that is not one of these.
pub(crate) fn errno_name(e: &std::io::Error) -> Option<(&'static str, &'static str)> {
    const NAMES: [(i32, &str, &str); 10] = [
        (2, "ENOENT", "no such file or directory"),
        (13, "EACCES", "permission denied"),
        (17, "EEXIST", "file already exists"),
        (20, "ENOTDIR", "not a directory"),
        (1, "EPERM", "operation not permitted"),
        (21, "EISDIR", "illegal operation on a directory"),
        (libc::ENOSYS, "ENOSYS", "function not implemented"),
        (libc::ENOTSUP, "ENOTSUP", "operation not supported"),
        (libc::ENAMETOOLONG, "ENAMETOOLONG", "name too long"),
        (libc::EBADF, "EBADF", "bad file descriptor"),
    ];
    // ENOTEMPTY's number differs by OS (66 on macOS, 39 on Linux)
    if e.kind() == std::io::ErrorKind::DirectoryNotEmpty {
        return Some(("ENOTEMPTY", "directory not empty"));
    }
    let errno = e.raw_os_error()?;
    NAMES
        .iter()
        .find(|(n, _, _)| *n == errno)
        .map(|&(_, c, d)| (c, d))
}

fn fs_temp_suffix() -> std::io::Result<String> {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let mut suffix = String::with_capacity(6);
    while suffix.len() < 6 {
        let mut bytes = [0u8; 16];
        getrandom::getrandom(&mut bytes).map_err(|e| std::io::Error::other(e.to_string()))?;
        for byte in bytes.into_iter().filter(|byte| *byte < 248) {
            suffix.push(ALPHABET[usize::from(byte) % 62] as char);
            if suffix.len() == 6 {
                break;
            }
        }
    }
    Ok(suffix)
}

fn fs_private_directory(path: &str) -> std::io::Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(path)
}

fn fs_temp_directory(prefix: &str) -> Result<String, (std::io::Error, String)> {
    fs_temp_directory_with(prefix, fs_temp_suffix)
}

fn fs_temp_directory_with(
    prefix: &str,
    mut suffix: impl FnMut() -> std::io::Result<String>,
) -> Result<String, (std::io::Error, String)> {
    for _ in 0..128 {
        let suffix = suffix().map_err(|e| (e, prefix.to_owned()))?;
        let path = format!("{prefix}{suffix}");
        match fs_private_directory(&path) {
            Ok(()) => return Ok(path),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err((e, path)),
        }
    }
    Err((
        std::io::Error::from(std::io::ErrorKind::AlreadyExists),
        prefix.to_owned(),
    ))
}

fn fs_mkdtemp(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let prefix = args.get(0).to_rust_string_lossy(scope);
    match fs_temp_directory(&prefix) {
        Ok(path) => rv.set(v8::String::new(scope, &path).unwrap().into()),
        Err((error, path)) => {
            let path = if args.get(1).boolean_value(scope) {
                format!("{prefix}XXXXXX")
            } else {
                path
            };
            throw_fs_error(scope, &error, "mkdtemp", &path);
        }
    }
}

#[cfg(unix)]
fn fs_same_file(source: &std::fs::File, destination: &std::fs::File) -> std::io::Result<bool> {
    use std::os::unix::fs::MetadataExt;
    let src = source.metadata()?;
    let dest = destination.metadata()?;
    Ok(src.dev() == dest.dev() && src.ino() == dest.ino())
}

#[cfg(not(unix))]
fn fs_same_file(_source: &std::fs::File, _destination: &std::fs::File) -> std::io::Result<bool> {
    // The default Windows copy uses the platform copy operation instead of this streaming path.
    Ok(false)
}

fn fs_copy_source(path: &str) -> std::io::Result<std::fs::File> {
    let file = std::fs::File::open(path)?;
    if file.metadata()?.is_dir() {
        #[cfg(target_os = "macos")]
        let errno = libc::ENOTSUP;
        #[cfg(not(target_os = "macos"))]
        let errno = libc::EISDIR;
        return Err(std::io::Error::from_raw_os_error(errno));
    }
    Ok(file)
}

fn fs_copy_output(destination: &str, flags: i32) -> std::io::Result<std::fs::File> {
    std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .create_new(flags & 1 != 0)
        .open(destination)
}

fn fs_copy_stream(mut input: std::fs::File, mut output: std::fs::File) -> std::io::Result<()> {
    if fs_same_file(&input, &output)? {
        return Ok(());
    }
    output.set_len(0)?;
    std::io::copy(&mut input, &mut output)?;
    output.set_permissions(input.metadata()?.permissions())
}

#[cfg(windows)]
fn fs_copy_windows(source: &str, destination: &str) -> std::io::Result<()> {
    if crate::canon::canonicalize(source)?
        == crate::canon::canonicalize(destination).unwrap_or_default()
    {
        return Ok(());
    }
    std::fs::copy(source, destination).map(|_| ())
}

fn fs_copy_bytes(source: &str, destination: &str, flags: i32) -> std::io::Result<()> {
    let input = fs_copy_source(source)?;
    if flags & 4 != 0 {
        return Err(std::io::Error::from_raw_os_error(libc::ENOSYS));
    }
    #[cfg(windows)]
    if flags & 1 == 0 {
        return fs_copy_windows(source, destination);
    }
    let output = fs_copy_output(destination, flags)?;
    fs_copy_stream(input, output)
}

/// Node's error for a two-path call (`copyfile`, `rename`): `CODE: description, syscall 'src' ->
/// 'dest'` with `path` and `dest`.
pub(crate) fn throw_fs_dest_error(
    scope: &mut v8::PinScope,
    error: &std::io::Error,
    syscall: &str,
    source: &str,
    destination: &str,
) {
    let (code, description) = errno_name(error).unwrap_or(("EIO", "i/o error"));
    let message = format!("{code}: {description}, {syscall} '{source}' -> '{destination}'");
    let message = v8::String::new(scope, &message).unwrap();
    let exception = v8::Exception::error(scope, message);
    let object = exception.cast::<v8::Object>();
    for (key, value) in [
        ("code", code),
        ("syscall", syscall),
        ("path", source),
        ("dest", destination),
    ] {
        let key = v8::String::new(scope, key).unwrap();
        let value = v8::String::new(scope, value).unwrap();
        object.set(scope, key.into(), value.into());
    }
    let key = v8::String::new(scope, "errno").unwrap();
    let value = v8::Integer::new(scope, -error.raw_os_error().unwrap_or(5));
    object.set(scope, key.into(), value.into());
    scope.throw_exception(exception);
}

fn fs_copy_file(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    _rv: v8::ReturnValue,
) {
    let source = args.get(0).to_rust_string_lossy(scope);
    let destination = args.get(1).to_rust_string_lossy(scope);
    let flags = args.get(2).int32_value(scope).unwrap_or(0);
    if let Err(error) = fs_copy_bytes(&source, &destination, flags) {
        throw_fs_dest_error(scope, &error, "copyfile", &source, &destination);
    }
}

/// native fs.symlinkSync(target, path): a symbolic link at `path` to `target`; a failure throws
/// Node's error (`EEXIST: file already exists, symlink 'target' -> 'path'`, its `code`).
fn fs_symlink_sync(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    _rv: v8::ReturnValue,
) {
    let target = args.get(0).to_rust_string_lossy(scope);
    let path = args.get(1).to_rust_string_lossy(scope);
    #[cfg(unix)]
    let res = std::os::unix::fs::symlink(&target, &path);
    #[cfg(not(unix))]
    let res = std::os::windows::fs::symlink_file(&target, &path);
    if let Err(e) = res {
        let (code, desc) = errno_name(&e).unwrap_or(("EIO", "i/o error"));
        let msg = format!("{code}: {desc}, symlink '{target}' -> '{path}'");
        let msg = v8::String::new(scope, &msg).unwrap();
        let err = v8::Exception::error(scope, msg);
        if let Ok(obj) = v8::Local::<v8::Object>::try_from(err) {
            for (k, v) in [
                ("code", code),
                ("syscall", "symlink"),
                ("path", &target),
                ("dest", &path),
            ] {
                let k = v8::String::new(scope, k).unwrap();
                let v = v8::String::new(scope, v).unwrap();
                obj.set(scope, k.into(), v.into());
            }
        }
        scope.throw_exception(err);
    }
}

/// Throw Node's error for a failed fs call: `ENOENT: no such file or directory, scandir '<path>'`
/// with its `errno` (negative), `code`, `syscall` and `path`.
pub(crate) fn throw_fs_error(
    scope: &mut v8::PinScope,
    e: &std::io::Error,
    syscall: &str,
    path: &str,
) {
    throw_fs_error_at(scope, e, syscall, Some(path));
}

/// throw_fs_error for a call Node reports without a path (`EISDIR: …, read`).
pub(crate) fn throw_fs_error_at(
    scope: &mut v8::PinScope,
    e: &std::io::Error,
    syscall: &str,
    path: Option<&str>,
) {
    let (code, desc) = errno_name(e).unwrap_or(("EIO", "i/o error"));
    let msg = match path {
        Some(path) => format!("{code}: {desc}, {syscall} '{path}'"),
        None => format!("{code}: {desc}, {syscall}"),
    };
    let msg = v8::String::new(scope, &msg).unwrap();
    let err = v8::Exception::error(scope, msg);
    let obj = err.cast::<v8::Object>();
    let errno = v8::Integer::new(scope, -e.raw_os_error().unwrap_or(5));
    let key = v8::String::new(scope, "errno").unwrap();
    obj.set(scope, key.into(), errno.into());
    let fields = [
        ("code", Some(code)),
        ("syscall", Some(syscall)),
        ("path", path),
    ];
    for (k, v) in fields.iter().filter_map(|(k, v)| Some((*k, (*v)?))) {
        let k = v8::String::new(scope, k).unwrap();
        let v = v8::String::new(scope, v).unwrap();
        obj.set(scope, k.into(), v.into());
    }
    scope.throw_exception(err);
}

fn fs_readlink(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let path = args.get(0).to_rust_string_lossy(scope);
    match std::fs::read_link(&path) {
        Ok(target) => {
            let value = v8_str!(scope, &target.to_string_lossy());
            rv.set(value.into());
        }
        Err(error) => throw_fs_error(scope, &error, "readlink", &path),
    }
}

fn fs_realpath(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let path = args.get(0).to_rust_string_lossy(scope);
    match crate::canon::canonicalize(&path) {
        Ok(real) => {
            let value = v8_str!(scope, &real.to_string_lossy());
            rv.set(value.into());
        }
        Err(error) => throw_fs_error(scope, &error, "realpath", &path),
    }
}

/// native fs.readFile(path, text): the file's contents (a string, else a Uint8Array); Node's
/// `open` error, or `read` (no path) for a directory.
fn fs_read_file(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    use std::io::Read;
    let p = args.get(0).to_rust_string_lossy(scope);
    let mut file = match std::fs::File::open(&p) {
        Ok(f) => f,
        Err(e) => return throw_fs_error(scope, &e, "open", &p),
    };
    let mut bytes = Vec::new();
    if let Err(e) = file.read_to_end(&mut bytes) {
        return throw_fs_error_at(scope, &e, "read", None);
    }
    if args.get(1).boolean_value(scope) {
        let text = v8::String::new(scope, &String::from_utf8_lossy(&bytes)).unwrap();
        return rv.set(text.into());
    }
    let len = bytes.len();
    let store = v8::ArrayBuffer::new_backing_store_from_vec(bytes).make_shared();
    let buffer = v8::ArrayBuffer::with_backing_store(scope, &store);
    rv.set(v8::Uint8Array::new(scope, buffer, 0, len).unwrap().into());
}

/// native fs.writeFile(path, data, append): write (or append) a string or a byte view; Node's
/// `open` error (parents are not created).
fn fs_write_file(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    _rv: v8::ReturnValue,
) {
    use std::io::Write;
    let p = args.get(0).to_rust_string_lossy(scope);
    let data = args.get(1);
    let bytes = match v8::Local::<v8::ArrayBufferView>::try_from(data) {
        Ok(view) => {
            let mut buf = vec![0; view.byte_length()];
            view.copy_contents(&mut buf);
            buf
        }
        Err(_) => data.to_rust_string_lossy(scope).into_bytes(),
    };
    let append = args.get(2).boolean_value(scope);
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .append(append)
        .truncate(!append)
        .open(&p);
    // (a failing write itself — a full disk — is reported as the open)
    if let Err(e) = file.and_then(|mut f| f.write_all(&bytes)) {
        throw_fs_error(scope, &e, "open", &p);
    }
}

/// native fs.mkdir(path, recursive): Node's `mkdir` error; recursive returns the first
/// directory it created, as given (`w/q` for `w/q/r/s`), or undefined.
fn fs_mkdir(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let p = args.get(0).to_rust_string_lossy(scope);
    if !args.get(1).boolean_value(scope) {
        if let Err(e) = std::fs::create_dir(&p) {
            throw_fs_error(scope, &e, "mkdir", &p);
        }
        return;
    }
    let first = Path::new(&p)
        .ancestors()
        .take_while(|a| !a.as_os_str().is_empty() && !a.exists())
        .last()
        .map(|a| a.to_string_lossy().into_owned());
    if let Err(e) = std::fs::create_dir_all(&p) {
        return throw_fs_error(scope, &e, "mkdir", &p);
    }
    if let Some(first) = first {
        rv.set(v8::String::new(scope, &first).unwrap().into());
    }
}

/// native fs.rmdir / unlink / rm-tree(path, op): remove a directory (`rmdir`), a file
/// (`unlink`) or a whole tree (`rm`), with Node's error for that syscall.
fn fs_remove(scope: &mut v8::PinScope, args: v8::FunctionCallbackArguments, _rv: v8::ReturnValue) {
    let p = args.get(0).to_rust_string_lossy(scope);
    let op = args.get(1).to_rust_string_lossy(scope);
    let res = match op.as_str() {
        "rmdir" => std::fs::remove_dir(&p),
        "unlink" => std::fs::remove_file(&p),
        _ => std::fs::remove_dir_all(&p),
    };
    if let Err(e) = res {
        throw_fs_error(scope, &e, &op, &p);
    }
}

/// The `S_IFMT` bits of a file type (Node's Dirent / Stats kinds; 0 when unknown).
fn file_type_bits(t: std::fs::FileType) -> u32 {
    #[cfg(unix)]
    use std::os::unix::fs::FileTypeExt;
    #[cfg(unix)]
    let special = [
        (t.is_block_device(), 0o060000),
        (t.is_char_device(), 0o020000),
        (t.is_fifo(), 0o010000),
        (t.is_socket(), 0o140000),
    ];
    #[cfg(not(unix))]
    let special = [];
    let kinds = [
        (t.is_symlink(), 0o120000),
        (t.is_dir(), 0o040000),
        (t.is_file(), 0o100000),
    ];
    special
        .iter()
        .chain(&kinds)
        .find(|k| k.0)
        .map_or(0, |k| k.1)
}

/// native fs.readdir(path) -> [name, S_IFMT bits][] in Node's (byte) order; a failure throws
/// Node's `scandir` error (runtime.js builds names or Dirents from it).
fn fs_readdir(
    scope: &mut v8::PinScope,
    args: v8::FunctionCallbackArguments,
    mut rv: v8::ReturnValue,
) {
    let p = args.get(0).to_rust_string_lossy(scope);
    let entries = match std::fs::read_dir(&p) {
        Ok(entries) => entries,
        Err(e) => return throw_fs_error(scope, &e, "scandir", &p),
    };
    let mut list: Vec<(String, u32)> = entries
        .flatten()
        .map(|e| {
            let bits = e.file_type().map(file_type_bits).unwrap_or(0);
            (e.file_name().to_string_lossy().into_owned(), bits)
        })
        .collect();
    list.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    let items: Vec<v8::Local<v8::Value>> = list
        .iter()
        .map(|(name, bits)| {
            let name = v8::String::new(scope, name).unwrap().into();
            let bits = v8::Integer::new_from_unsigned(scope, *bits).into();
            v8::Array::new_with_elements(scope, &[name, bits]).into()
        })
        .collect();
    rv.set(v8::Array::new_with_elements(scope, &items).into());
}

/// native fs.stat(path, lstat) -> Node's Stats fields in order (dev, mode, nlink, uid, gid, rdev,
/// blksize, ino, size, blocks, atimeMs, mtimeMs, ctimeMs, birthtimeMs); a failure throws Node's
/// `stat` / `lstat` error.
fn fs_stat(scope: &mut v8::PinScope, args: v8::FunctionCallbackArguments, mut rv: v8::ReturnValue) {
    let p = args.get(0).to_rust_string_lossy(scope);
    let lstat = args.get(1).boolean_value(scope);
    let res = if lstat {
        std::fs::symlink_metadata(&p)
    } else {
        std::fs::metadata(&p)
    };
    let m = match res {
        Ok(m) => m,
        Err(e) => return throw_fs_error(scope, &e, if lstat { "lstat" } else { "stat" }, &p),
    };
    let fields = stat_fields(&m);
    let items: Vec<v8::Local<v8::Value>> = fields
        .iter()
        .map(|v| v8::Number::new(scope, *v).into())
        .collect();
    rv.set(v8::Array::new_with_elements(scope, &items).into());
}

/// Node's Stats fields of `m`, in fs_stat's order (also fstat's, turbo-test#420).
pub(crate) fn stat_fields(m: &std::fs::Metadata) -> [f64; 14] {
    let ms = |t: std::io::Result<std::time::SystemTime>| {
        t.ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0.0, |d| d.as_secs_f64() * 1000.0)
    };
    #[cfg(unix)]
    let fields: [f64; 14] = {
        use std::os::unix::fs::MetadataExt;
        let ctime = m.ctime() as f64 * 1000.0 + m.ctime_nsec() as f64 / 1e6;
        [
            m.dev() as f64,
            m.mode() as f64,
            m.nlink() as f64,
            m.uid() as f64,
            m.gid() as f64,
            m.rdev() as f64,
            m.blksize() as f64,
            m.ino() as f64,
            m.size() as f64,
            m.blocks() as f64,
            ms(m.accessed()),
            ms(m.modified()),
            ctime,
            ms(m.created()),
        ]
    };
    #[cfg(not(unix))]
    let fields: [f64; 14] = {
        let mode = if m.is_dir() { 0o040755 } else { 0o100644 };
        let modified = ms(m.modified());
        [
            0.0,
            mode as f64,
            1.0,
            0.0,
            0.0,
            0.0,
            4096.0,
            0.0,
            m.len() as f64,
            0.0,
            ms(m.accessed()),
            modified,
            modified,
            ms(m.created()),
        ]
    };
    fields
}

/// Node builtin module names we shim; each has an entry in runtime.js `__nodeBuiltins` (a unit
/// test checks that), served to `import` and `require` alike by `ensure_node_builtin`.
#[rustfmt::skip]
const NODE_BUILTINS: &[&str] = &[
    "fs", "fs/promises", "path", "module", "os", "child_process", "url", "util", "util/types", "events",
    "console", "stream/consumers", "stream", "stream/promises", "assert", "assert/strict", "perf_hooks", "crypto", "buffer", "querystring",
    "string_decoder", "timers", "timers/promises", "http", "http2", "https", "net", "tls", "zlib",
    "dns", "dns/promises", "tty", "constants", "dgram", "readline", "v8", "diagnostics_channel",
    "process", "async_hooks", "worker_threads", "vm", "inspector",
];

fn is_node_builtin(spec: &str) -> bool {
    NODE_BUILTINS.contains(&spec.strip_prefix("node:").unwrap_or(spec))
}

/// Register a node builtin as a synthetic module sourced from globalThis.__nodeBuiltins[name].
fn ensure_node_builtin<'s>(scope: &mut v8::PinScope<'s, '_>, spec: &str) -> Option<()> {
    let key = PathBuf::from(format!("<node:{spec}>"));
    if REGISTRY.with(|r| r.borrow().cjs_synth_by_path.contains_key(&key)) {
        return Some(());
    }
    let global = scope.get_current_context().global(scope);
    let exports_val = read_node_builtin_exports(scope, global, spec)?;
    let names = object_keys(scope, global, exports_val);
    let exports_global = v8::Global::new(scope, exports_val);
    let synth = make_synthetic(scope, &names)?;
    let hash = synth.get_identity_hash().get();
    let synth_global = v8::Global::new(scope, synth);
    REGISTRY.with(|r| {
        let mut reg = r.borrow_mut();
        reg.cjs_exports.insert(key.clone(), exports_global);
        reg.cjs_export_names.insert(key.clone(), names);
        reg.cjs_synth_by_path.insert(key.clone(), synth_global);
        reg.path_by_hash.insert(hash, key);
    });
    Some(())
}

/// Read `globalThis.__nodeBuiltins[spec]`, stripping an optional `node:` prefix.
/// Every NODE_BUILTINS name has a shim; a missing one is a bug, not an empty module.
fn read_node_builtin_exports<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    spec: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    let bk = v8::String::new(scope, "__nodeBuiltins")?;
    let builtins = v8::Local::<v8::Object>::try_from(global.get(scope, bk.into())?).ok()?;
    let lookup_name = spec.strip_prefix("node:").unwrap_or(spec);
    let nk = v8::String::new(scope, lookup_name)?;
    builtins.get(scope, nk.into()).filter(|v| !v.is_undefined())
}

#[derive(Debug, Default)]
pub struct TestReport {
    pub passed: u32,
    pub failed: u32,
    pub failures: Vec<String>,
    /// Per-test list (full `describe > it` name, status, duration ms) — drives the
    /// per-testcase reporters (junit/tap/verbose). Empty only if the file failed to load.
    pub tests: Vec<TestCase>,
    /// One state per `describe` block: "pass" | "fail" | "skip" | "todo".
    pub suites: Vec<String>,
    /// The file's snapshot counts (`None`: it used no snapshot and has no snapshot file).
    pub snapshot: Option<SnapshotResult>,
    /// Per-file environment setup time (isolate+context-from-snapshot+natives), µs.
    pub setup_us: f64,
    /// The suites whose hooks failed, in vitest's suite order.
    pub suite_errors: Vec<SuiteError>,
    /// The describes without tasks (TAP tasks of their own, turbo-test#170): `index of the next
    /// test`, mode (`run` / `skip` / `todo`), then the describe path, joined by U+001F.
    pub empty_suites: Vec<String>,
    /// The file's console output while captured: (stream, task name path, content).
    pub logs: Vec<(String, String, String)>,
    /// ms the drive loop's clock jumped while the tests ran (turbo-test#95).
    pub waited_ms: f64,
    /// The messages of the file task's own errors (its top-level hooks'), in order: vitest's JSON
    /// `message` is the first (turbo-test#426).
    pub file_errors: Vec<String>,
    pub unhandled_errors: Vec<String>,
}

/// A test file's snapshot outcome, as @vitest/snapshot's `SnapshotResult` (turbo-test#73).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SnapshotResult {
    pub added: u32,
    pub matched: u32,
    pub unmatched: u32,
    pub updated: u32,
    /// Obsolete snapshots (0 when the emptied file was deleted) and their keys.
    pub unchecked: u32,
    pub unchecked_keys: Vec<String>,
    /// The snapshot file was emptied (and, under -u, deleted).
    pub file_deleted: bool,
}

#[derive(Debug, Clone, Default)]
pub struct TestCase {
    /// The `describe > test` label (junit/tap/verbose).
    pub name: String,
    /// The test's own title and its enclosing `describe` names (vitest's `title` /
    /// `ancestorTitles`).
    pub title: String,
    pub ancestors: Vec<String>,
    /// "passed" | "failed" | "skipped" | "todo" | "pending" (a `.only` test inside describe.skip /
    /// describe.todo, which vitest never runs: turbo-test#77).
    pub status: String,
    pub duration_ms: f64,
    /// Real start time (epoch ms) of a test that ran; 0 otherwise.
    pub start_ms: f64,
    /// Failure message (empty unless status == "failed").
    pub message: String,
    /// The failure's error `stack` (else its `message`, else none: JSON `null`), as vitest's JSON
    /// `failureMessages` (turbo-test#97).
    pub failure_messages: Vec<Option<String>>,
    /// Where the test was registered (`includeTaskLocation`): 1-based line and column.
    pub location: Option<(u32, u32)>,
    /// A failed test that never ran (a forbidden `.only`, turbo-test#76): no `duration`.
    pub not_run: bool,
    /// A passing `it.fails` test: vitest's `expected fail` in the summary footer (turbo-test#78).
    pub expected_fail: bool,
    /// How many times it was retried (vitest's `retryCount`, `(retry x1)`).
    pub retry_count: u32,
    /// The last repeat it ran (vitest's `repeatCount`, `(repeat x2)` for `{ repeats: 2 }`).
    pub repeat_count: u32,
    /// Its console output (`stdout` / `stderr`, content) while logs are captured (junit).
    pub logs: Vec<(String, String)>,
    /// The error it failed with (junit's `<failure>`, turbo-test#81).
    pub errors: Vec<crate::failure::ErrorInfo>,
    /// The note of a test skipped at run time (`ctx.skip(note)`, turbo-test#96); empty for none.
    pub note: String,
    /// Its `ctx.annotate()` calls, in order (turbo-test#96).
    pub annotations: Vec<Annotation>,
    /// Its tags (the file's, its describes' and its own): vitest's JSON `tags`.
    pub tags: Vec<String>,
}

/// A test annotation (`ctx.annotate(message, type)`): where it was made in the test file
/// (1-based line and column, 0 when unknown).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Annotation {
    pub kind: String,
    pub message: String,
    pub line: u32,
    pub col: u32,
}

/// A `describe` whose `beforeAll` / `afterAll` failed: a failed suite, reported by junit as a
/// test case of its own (turbo-test#81).
#[derive(Debug, Clone, Default)]
pub struct SuiteError {
    pub name: String,
    pub duration_ms: f64,
    pub errors: Vec<crate::failure::ErrorInfo>,
}

impl TestReport {
    /// Nothing failed — no failed test and no file-level failure entry. A file whose tests were
    /// all skipped / filtered out is ok (it counts as a passed file).
    pub fn ok(&self) -> bool {
        self.failed == 0 && self.failures.is_empty()
    }
}

/// Parse a `Profiler.takePreciseCoverage` result and attribute V8's per-range hit counts to
/// original source lines. Only project source files are reported — node_modules and test/spec
/// files are skipped (test files get hoist-reordered so their maps are unreliable, and they don't
/// belong in a coverage report anyway).
fn coverage_accumulate(json: &str) {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else {
        return;
    };
    let Some(scripts) = v
        .get("result")
        .and_then(|r| r.get("result"))
        .and_then(|x| x.as_array())
    else {
        return;
    };
    for s in scripts {
        let Some(abs) = coverage_script_path(s) else {
            continue;
        };
        if accumulate_compiled_script(abs, s) {
            continue;
        }
        // Static map data (line table + source map) is built ONCE per file and reused across every
        // test file that covers it — rebuild the exact wrapper V8 compiled only on first encounter.
        if !crate::coverage::has_meta(abs) {
            if let Some(raw) = read_transformed(abs, true, false) {
                let wrapped = wrap_cjs_source(abs, &raw);
                let orig = std::fs::read_to_string(abs).unwrap_or_default();
                crate::coverage::register_meta(abs, &wrapped, &orig);
            } else {
                continue;
            }
        }
        let (ranges, funcs) = coverage_script_ranges(s);
        if ranges.is_empty() {
            continue;
        }
        crate::coverage::map_script(abs, &ranges, &funcs);
        crate::coverage::map_branches(abs, &ranges);
        crate::coverage::map_statements(abs, &ranges);
    }
}

fn accumulate_compiled_script(abs: &Path, script: &serde_json::Value) -> bool {
    let Some(id) = script
        .get("scriptId")
        .and_then(|id| id.as_str())
        .and_then(|id| id.parse::<i32>().ok())
    else {
        return false;
    };
    let compiled = REGISTRY.with(|registry| {
        registry
            .borrow()
            .coverage_scripts
            .get(&(abs.to_path_buf(), id))
            .cloned()
    });
    let Some(compiled) = compiled else {
        return false;
    };
    let (ranges, funcs) = coverage_script_ranges(script);
    compiled.accumulate(abs, &ranges, &funcs);
    true
}

/// A precise-coverage script's file when it is an app source (absolute, existing, outside
/// node_modules, not a test / spec file).
fn coverage_script_path(s: &serde_json::Value) -> Option<&Path> {
    let url = s.get("url").and_then(|u| u.as_str())?;
    if url.is_empty() {
        return None;
    }
    let abs = Path::new(url);
    if !is_app_source_path(abs) {
        return None;
    }
    Some(abs)
}

/// A real, non-test app source path (absolute, existing, outside node_modules).
fn is_app_source_path(abs: &Path) -> bool {
    if !abs.is_absolute() || !abs.exists() {
        return false;
    }
    if abs.components().any(|c| c.as_os_str() == "node_modules") {
        return false;
    }
    let name = abs.file_name().and_then(|n| n.to_str()).unwrap_or("");
    !(name.contains(".test.") || name.contains(".spec."))
}

/// V8 precise-coverage byte ranges: `(start, end, count)`.
type CoverageRanges = Vec<(usize, usize, i64)>;
/// Covered functions: `(name, body start, call count)`.
type CoverageFuncs = Vec<(String, usize, i64)>;

/// The byte ranges `(start, end, count)` and named functions `(name, start, count)` of one
/// precise-coverage script.
fn coverage_script_ranges(s: &serde_json::Value) -> (CoverageRanges, CoverageFuncs) {
    let mut ranges: Vec<(usize, usize, i64)> = Vec::new();
    // (name, outer-range start offset, call count) — the FIRST range of each function is its
    // body span; its count is the invocation count → function coverage.
    let mut funcs: Vec<(String, usize, i64)> = Vec::new();
    if let Some(fns) = s.get("functions").and_then(|f| f.as_array()) {
        for f in fns {
            collect_function_ranges(f, &mut ranges, &mut funcs);
        }
    }
    (ranges, funcs)
}

fn collect_function_ranges(
    f: &serde_json::Value,
    ranges: &mut Vec<(usize, usize, i64)>,
    funcs: &mut Vec<(String, usize, i64)>,
) {
    let name = f
        .get("functionName")
        .and_then(|n| n.as_str())
        .unwrap_or("")
        .to_string();
    if let Some(rs) = f.get("ranges").and_then(|r| r.as_array()) {
        for (i, r) in rs.iter().enumerate() {
            if let Some((s0, e0, c0)) = parse_range(r) {
                if i == 0 && !name.is_empty() {
                    // a top-level wrapper-ish function with no name + huge span is the module body
                    // itself — skip from function metrics, keep its ranges.
                    funcs.push((name.clone(), s0, c0));
                }
                ranges.push((s0, e0, c0));
            }
        }
    }
}

fn parse_range(r: &serde_json::Value) -> Option<(usize, usize, i64)> {
    let s0 = r.get("startOffset").and_then(|x| x.as_u64())?;
    let e0 = r.get("endOffset").and_then(|x| x.as_u64())?;
    let c0 = r.get("count").and_then(|x| x.as_i64())?;
    Some((s0 as usize, e0 as usize, c0))
}

/// The caught exception's text (`fallback` when V8 has none to give), or None if nothing was
/// caught.
fn caught_message(
    tc: &mut v8::PinnedRef<'_, v8::TryCatch<'_, '_, v8::HandleScope<'_>>>,
    fallback: &str,
) -> Option<String> {
    if !tc.has_caught() {
        return None;
    }
    Some(
        tc.exception()
            .map(|e| e.to_rust_string_lossy(tc))
            .unwrap_or_else(|| fallback.to_string()),
    )
}

/// Load-error text for an entry module whose `instantiate_module` did not succeed.
fn instantiate_error(caught: Option<String>) -> String {
    format!(
        "instantiate: {}",
        caught.unwrap_or_else(|| "instantiate failed".to_string())
    )
}

/// Load-error text (if any) for an entry module after `evaluate` + a microtask checkpoint:
/// a caught exception, an errored module (its exception, fetched lazily), or any other
/// not-evaluated outcome.
fn evaluate_error(
    caught: Option<String>,
    evaluated: bool,
    status: v8::ModuleStatus,
    exception: impl FnOnce() -> String,
) -> Option<String> {
    if let Some(e) = caught {
        return Some(format!("evaluate threw: {e}"));
    }
    if evaluated && status == v8::ModuleStatus::Evaluated {
        return None;
    }
    if status == v8::ModuleStatus::Errored {
        Some(format!("module errored: {}", exception()))
    } else {
        Some(format!("evaluate failed: status={status:?}"))
    }
}

/// Run a single test file end-to-end and return its pass/fail report.
/// Whether a mock's target may be externalized from an esbuild bundle (setup mocks; entry mocks
/// under TURBO_NO_MR) so the mock registry intercepts it. Not for (a) partial mocks (spread the
/// real module via importOriginal/importActual) and (b) factories that build React elements —
/// those must use the TEST's react instance, but a prepass/setup bundle has its own react
/// (dual-react render fail). Both stay un-externalized so the real module bundles with the
/// test's react. JSX is an arrow body starting with `<` (optionally parenthesized); an arrow
/// returning a parenthesized object literal (`() => ({ ... })`, the common factory form) is
/// not React.
fn mock_externalizable(factory: &str) -> bool {
    let is_partial = factory.contains("importOriginal") || factory.contains("importActual");
    let jsx_arrow = factory.match_indices("=>").any(|(at, _)| {
        let body = factory[at + 2..].trim_start();
        body.strip_prefix('(')
            .unwrap_or(body)
            .trim_start()
            .starts_with('<')
    });
    let builds_react = factory.contains("react/jsx")
        || factory.contains("createElement")
        || factory.contains("React.")
        || jsx_arrow;
    !is_partial && !builds_react
}

pub fn run_test_file(entry: &Path) -> Result<TestReport, String> {
    crate::fs_watch::reset();
    LOAD_ERROR.with(|e| e.borrow_mut().take());
    struct FileGuard;
    impl Drop for FileGuard {
        fn drop(&mut self) {
            crate::fs_watch::reset();
        }
    }
    let _file_guard = FileGuard;

    let entry_abs = crate::canon::canonicalize(entry).map_err(|e| format!("{e}"))?;
    prepare_entry_thread_locals(&entry_abs);

    // Setup-file mock specifiers are kept OUT of the esbuild bundle so the module boundary
    // survives and the (reliably-drained) mock registry intercepts them. Entry-file mocks are
    // NOT externalized: their factories can fail to register (JSX/importOriginal), and a
    // dangling external would fail the whole file — safer to leave them bundled.
    let (setup_files, externals, mock_targets, load_target) = build_entry_plan_pieces(&entry_abs);
    capture_test_inputs(&entry_abs, &setup_files);
    let plan = EntryPlan {
        setup_files: &setup_files,
        externals: &externals,
        mock_targets: &mock_targets,
        load_target: &load_target,
    };
    // Zero-config speed path: reuse this worker's isolate+context across files (vitest
    // isolate:false semantics) so node_modules barrels evaluate once, not per file. Enabled by
    // the project's vitest config (`isolate: false`) or TURBO_REUSE_ISOLATE; off with TURBO_NO_REUSE.
    // FORCE_FRESH (the fresh-retry) overrides reuse for this one file. Coverage always runs the
    // fresh path (one isolate per file) — that's where the inspector collector is wired, and it
    // keeps the byte-offset → source mapping unambiguous.
    if !FORCE_FRESH.with(|f| f.get()) && reuse_decision(&entry_abs) && !crate::coverage::enabled() {
        return run_test_file_reused(&entry_abs, &plan);
    }

    run_test_file_isolated(&entry_abs, &plan)
}

fn capture_test_inputs(entry: &Path, setup_files: &[PathBuf]) {
    if !crate::run_history::enabled() {
        return;
    }
    let mut inputs = setup_files.to_vec();
    inputs.extend(dependency_setup_files(entry));
    inputs.push(entry.to_path_buf());
    let mut memo = std::collections::HashMap::new();
    for file in inputs {
        crate::run_history::capture(&file);
        for dep in crate::graph::transitive_imports(&file, &mut memo) {
            crate::run_history::capture(&dep);
        }
    }
    if let (Some(dir), Some(name)) = (entry.parent(), entry.file_name()) {
        let mut snapshot = name.to_os_string();
        snapshot.push(".snap");
        crate::run_history::capture(&dir.join("__snapshots__").join(snapshot));
    }
}

/// Collect the inputs `run_test_file` hands to `EntryPlan`: setup files, externals, mock targets,
/// and the module-loader's entry target (the bundle or the entry file).
///
/// Setup-file mock specifiers are kept OUT of the esbuild bundle so the module boundary
/// survives and the (reliably-drained) mock registry intercepts them. Entry-file mocks are
/// NOT externalized: their factories can fail to register (JSX/importOriginal), and a
/// dangling external would fail the whole file — safer to leave them bundled.
///
/// TURBO_NO_MR (legacy bundle path): the ENTRY file's own mock targets are externalized the
/// same way (turbo-test#31 item 15). The same exclusions as for setup mocks apply (see
/// mock_externalizable): React-building and partial (importOriginal/importActual) factories
/// stay bundled, a documented limitation of this escape hatch; the default module-runner
/// mocks every module per-module. (Module-runner mode loads no bundle, so nothing is
/// externalized there.)
fn build_entry_plan_pieces(
    entry_abs: &Path,
) -> (
    Vec<PathBuf>,
    Vec<String>,
    std::collections::HashMap<String, PathBuf>,
    PathBuf,
) {
    let setup_files = vitest_setup_files(entry_abs);
    SCOPED_SETUP_FILES.with(|f| *f.borrow_mut() = setup_files.clone());
    let (mut externals, mut mock_targets) = setup_mock_externals(&setup_files);
    if !mr_enabled() {
        add_entry_mock_externals(entry_abs, &mut externals, &mut mock_targets);
    }

    // Bundle deps with esbuild (Vite-style) so the whole dep tree loads as one clean ESM;
    // fall back to the native per-module loader if esbuild is unavailable or fails.
    // Module-runner mode skips the bundle entirely: the entry + its require-graph load
    // per-module as CJS (live bindings, shared react, in-realm mocks).
    let load_target = if mr_enabled() {
        entry_abs.to_path_buf()
    } else {
        esbuild_bundle_full(entry_abs, &externals, &mock_targets, None)
            .unwrap_or_else(|| entry_abs.to_path_buf())
    };

    // Make mock synthetics lenient: collect the names the bundle imports from each mock so
    // the synthetic exposes them (missing-from-factory ones export undefined, like vitest).
    if !mr_enabled() {
        register_lenient_mock_names(&load_target, &mock_targets);
    }
    (setup_files, externals, mock_targets, load_target)
}

/// Thread-local plumbing `run_test_file` sets before loading an entry: location state, the
/// current test file, the lenient-load flag, and the CJS-first resolution switch.
fn prepare_entry_thread_locals(entry_abs: &Path) {
    crate::location::begin(
        entry_abs,
        &std::fs::read_to_string(entry_abs).unwrap_or_default(),
    );
    TEST_FILE.with(|f| *f.borrow_mut() = entry_abs.to_path_buf());
    // e2e helper tests may import heavy Node-only deps they don't exercise — allow stubbing a
    // failed node_modules load for these files only (see stub_failed_deps).
    ENTRY_LENIENT.with(|c| c.set(entry_abs.components().any(|p| p.as_os_str() == "e2e")));
    // CommonJS-first resolution for jest/node backends (sequelize/tslib/lexical get their working
    // require-condition build). Decided once per file from the project; vitest/React → ESM-first.
    CJS_FIRST_RESOLUTION.with(|c| c.set(cjs_first_project(entry_abs)));
    JEST_PROJECT.with(|c| c.set(jest_project(entry_abs)));
    // turbo-test#345: jest `moduleDirectories` and `customExportConditions` — read from the
    // nearest jest config and stash in thread-locals for the resolver.
    set_custom_resolve_options(entry_abs);
}

/// Read jest `moduleDirectories` and `customExportConditions` from the nearest jest config and
/// store them in thread-locals so `base_resolve_options()` picks them up (turbo-test#345).
pub(crate) fn set_custom_resolve_options(entry: &Path) {
    if let Some(config) = nearest_jest_config(entry.parent().unwrap_or(entry)) {
        apply_resolve_config(&config.dir, &config.text);
        return;
    }
    CUSTOM_MODULE_DIRS.with(|m| m.borrow_mut().clear());
    CUSTOM_EXPORT_CONDITIONS.with(|c| c.borrow_mut().clear());
    MODULE_NAME_MAPPER.with(|m| m.borrow_mut().clear());
    RESOLVE_CONFIG_ID.with(|c| c.set(0));
}

fn apply_resolve_config(dir: &Path, text: &str) {
    CUSTOM_MODULE_DIRS.with(|m| *m.borrow_mut() = config_string_list(text, "moduleDirectories"));
    CUSTOM_EXPORT_CONDITIONS
        .with(|c| *c.borrow_mut() = config_string_list(text, "customExportConditions"));
    let root = config_string_value(text, "rootDir")
        .map(|value| normalize_path(&dir.join(value)))
        .unwrap_or_else(|| dir.to_path_buf());
    let evaluated = crate::plugin_transforms::mapper_text(dir);
    let (mapper_text, mapper_root) = evaluated
        .as_ref()
        .map(|(text, root)| (text.as_str(), root.as_path()))
        .unwrap_or((text, root.as_path()));
    MODULE_NAME_MAPPER
        .with(|m| *m.borrow_mut() = parse_module_name_mapper(mapper_text, mapper_root, dir));
    RESOLVE_CONFIG_ID.with(|id| id.set(resolve_config_id(dir, text)));
}

/// A fingerprint of the jest config the resolver options (`moduleNameMapper`,
/// `moduleDirectories`, `customExportConditions`) come from, for the resolve memo's key: its
/// directory too, which `<rootDir>` and relative values are taken from.
fn resolve_config_id(dir: &Path, text: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    dir.hash(&mut h);
    text.hash(&mut h);
    if crate::plugin_transforms::ts_jest_enabled() {
        std::env::var_os("TURBO_EVALUATED_MAPPER").hash(&mut h);
    }
    h.finish() | 1
}

/// Setup-file mock specifiers to externalize from the bundle, and each one's mock target by
/// basename.
fn setup_mock_externals(
    setup_files: &[PathBuf],
) -> (Vec<String>, std::collections::HashMap<String, PathBuf>) {
    let mut externals: Vec<String> = Vec::new();
    let mut mock_targets: std::collections::HashMap<String, PathBuf> =
        std::collections::HashMap::new();
    for sf in setup_files {
        let sf_dir = sf.parent().unwrap_or(Path::new("."));
        let sf_src = std::fs::read_to_string(sf).unwrap_or_default();
        for (s, factory) in extract_mocks(&sf_src) {
            // a glob (e.g. '*?url') is not a module; a `?query` id is one of its own (mock_key
            // keeps the query, so the rewritten import reaches that mock, not the plain
            // module's: turbo-test#42 item 5), externalized only when its file exists
            if s.contains('*') || !mock_externalizable(&factory) {
                continue;
            }
            match mock_key(&s, sf_dir) {
                Some(abs) => {
                    mock_targets.entry(spec_basename(&s)).or_insert(abs);
                }
                None if s.contains('?') => continue,
                None => {}
            }
            if !externals.contains(&s) {
                externals.push(s);
            }
        }
    }
    (externals, mock_targets)
}

/// TURBO_NO_MR: externalize the entry file's own (externalizable) mock targets too.
fn add_entry_mock_externals(
    entry_abs: &Path,
    externals: &mut Vec<String>,
    mock_targets: &mut std::collections::HashMap<String, PathBuf>,
) {
    let entry_dir = entry_abs.parent().unwrap_or(Path::new("."));
    let entry_src = std::fs::read_to_string(entry_abs).unwrap_or_default();
    // vi.doMock targets too: a later `import()` of one must reach the registry, not a copy
    // esbuild bundled into the entry (turbo-test#39 item 1)
    let calls = extract_mocks(&entry_src)
        .into_iter()
        .chain(extract_do_mocks(&entry_src));
    for (s, factory) in calls {
        // a glob is not a module; a `?query` id is one of its own (mock_key keeps the query,
        // so the rewritten import reaches that mock, not the plain module's)
        if s.contains('*') || !mock_externalizable(&factory) {
            continue;
        }
        let Some(abs) = mock_key(&s, entry_dir) else {
            continue;
        };
        mock_targets.entry(spec_basename(&s)).or_insert(abs);
        if !externals.contains(&s) {
            externals.push(s);
        }
    }
}

/// Make mock synthetics lenient: collect the names the bundle imports from each mock so the
/// synthetic exposes them (missing-from-factory ones export undefined, like vitest).
fn register_lenient_mock_names(
    load_target: &Path,
    mock_targets: &std::collections::HashMap<String, PathBuf>,
) {
    if let Ok(btext) = std::fs::read_to_string(load_target) {
        for abs in mock_targets.values() {
            let names = collect_named_imports(&btext, &abs.to_string_lossy());
            if !names.is_empty() {
                REGISTRY.with(|r| {
                    r.borrow_mut()
                        .extra_exports
                        .entry(abs.clone())
                        .or_default()
                        .extend(names)
                });
            }
        }
    }
}

/// __cwd: the test's project root (nearest package.json outside node_modules), the runner's
/// internal base (process.cwd() is the process's working directory, #54).
fn set_project_cwd(scope: &mut v8::PinScope, entry_abs: &Path) {
    let mut root = entry_abs.parent();
    let mut found: Option<&Path> = None;
    while let Some(d) = root {
        if d.join("package.json").is_file() && !d.to_string_lossy().contains("node_modules") {
            found = Some(d);
            break;
        }
        root = d.parent();
    }
    if let Some(r) = found {
        let js = format!("globalThis.__cwd = {:?};", r.to_string_lossy());
        if let Some(code) = v8::String::new(scope, &js) {
            if let Some(s) = v8::Script::compile(scope, code, None) {
                s.run(scope);
            }
        }
    }
}

/// Apply the config's runtime settings for this file (fakeTimers, zeroDelayTimers, mock / stub
/// switches); a literal that does not evaluate is left out.
fn apply_runtime_config(scope: &mut v8::PinScope, entry_abs: &Path) {
    if let Some(cfg) = vitest_runtime_config(entry_abs) {
        run_js(
            scope,
            &format!("try {{ globalThis.__ttApplyConfig(({cfg})); }} catch (e) {{}}"),
        );
    }
}

fn jest_inject_globals_false(entry: &Path) -> bool {
    nearest_jest_config(entry.parent().unwrap_or(entry))
        .is_some_and(|config| config_is_false(&config.text, "injectGlobals"))
}

fn remove_framework_globals(scope: &mut v8::PinScope) {
    ensure_vitest_builtin(scope);
    let global = scope.get_current_context().global(scope);
    let undef = v8::undefined(scope);
    for name in [
        "jest",
        "expect",
        "test",
        "it",
        "describe",
        "beforeAll",
        "afterAll",
        "beforeEach",
        "afterEach",
    ] {
        if let Some(k) = v8::String::new(scope, name) {
            global.set(scope, k.into(), undef.into());
        }
    }
}

/// Reset the vi.hoisted index (keep the cache the prepass filled) so the entry's
/// `const x = vi.hoisted(...)` calls reuse the SAME objects the mock factories closed over, by
/// re-hitting the cache in source order.
fn reset_hoisted_idx(scope: &mut v8::PinScope) {
    let g = scope.get_current_context().global(scope);
    if let Some(k) = v8::String::new(scope, "__hoistedIdx") {
        let zero = v8::Integer::new(scope, 0);
        g.set(scope, k.into(), zero.into());
    }
}

/// The file's `@module-tag` docblock tags (vitest's test tags) for its collection: set before
/// the module runs, for every file (so isolate reuse never keeps the last file's).
fn set_file_tags(scope: &mut v8::PinScope, entry_abs: &Path) {
    let tags = std::fs::read_to_string(entry_abs)
        .map(|src| crate::tags_config::module_tags(&src))
        .unwrap_or_default();
    compile_and_run(
        scope,
        &format!("globalThis.__ttFileTags={};", serde_json::json!(tags)),
    );
}

/// Load + run the test module (its mocks already registered), then drive its tests.
fn load_and_drive_entry(
    scope: &mut v8::PinScope,
    global: v8::Local<v8::Object>,
    entry_abs: &Path,
    load_target: &Path,
) -> Result<TestReport, String> {
    set_file_tags(scope, entry_abs);
    // Module-runner: load the entry as CJS (native oxc or esbuild --format=cjs transform);
    // its body (describe/it + inline vi.mock) runs in-realm via the CJS wrapper, with the
    // require-graph loaded per-module (live bindings, shared react). No ESM bundle.
    // Succeeds when the entry can be CJS-transformed: the native oxc path (no esbuild needed)
    // or the esbuild path. Standalone ESM fixtures that neither handles fall through to the
    // legacy ESM graph loader.
    if mr_enabled() && mr_entry_transformable(entry_abs) {
        return load_and_drive_cjs_entry(scope, global, entry_abs);
    }
    let module = load_entry_graph(scope, load_target)?;
    {
        let tc = std::pin::pin!(v8::TryCatch::new(scope));
        let tc = &mut tc.init();
        let ok = module.instantiate_module(tc, resolve_callback);
        if ok != Some(true) {
            let exc = tc.exception();
            note_load_error(tc, exc);
            return Err(instantiate_error(caught_message(tc, "unknown")));
        }
    }
    let ev_err: Option<String> = {
        let tc = std::pin::pin!(v8::TryCatch::new(scope));
        let tc = &mut tc.init();
        let ev = module.evaluate(tc);
        tc.perform_microtask_checkpoint();
        let caught = caught_message(tc, "unknown");
        let exc = match module.get_status() {
            v8::ModuleStatus::Errored => Some(module.get_exception()),
            _ => tc.exception(),
        };
        note_load_error(tc, exc);
        evaluate_error(caught, ev.is_some(), module.get_status(), || {
            module.get_exception().to_rust_string_lossy(tc)
        })
    };
    if let Some(e) = ev_err {
        return Err(e);
    }
    // 3. drive the collected tests: __tt.run() -> Promise<summary>
    drive_tests(scope, global, entry_abs)
}

/// The module-runner entry: load it as CJS, then drive its tests.
fn load_and_drive_cjs_entry(
    scope: &mut v8::PinScope,
    global: v8::Local<v8::Object>,
    entry_abs: &Path,
) -> Result<TestReport, String> {
    let err = {
        let tc = std::pin::pin!(v8::TryCatch::new(scope));
        let tc = &mut tc.init();
        if load_cjs(tc, entry_abs, false).is_none() {
            let exc = tc.exception();
            note_load_error(tc, exc);
            Some(
                caught_message(tc, "entry load failed")
                    .unwrap_or_else(|| "entry load failed".into()),
            )
        } else {
            tc.perform_microtask_checkpoint();
            None
        }
    };
    if let Some(e) = err {
        return Err(e);
    }
    // Persist __ttDir = the entry file's dir for the test-run phase (loads cleared it).
    // So vi.doMock/vi.unmock/vi.importActual fired from inside a test callback resolve
    // relative + `@/`-aliased specs against the test file, like at hoist time.
    persist_entry_dir(scope, entry_abs);
    drive_tests(scope, global, entry_abs)
}

/// Set `globalThis.__ttDir` to the entry file's directory so vi.doMock/vi.unmock/vi.importActual
/// inside test callbacks resolve relative specs against the test file.
fn persist_entry_dir(scope: &mut v8::PinScope, entry_abs: &Path) {
    if let Some(d) = entry_abs.parent() {
        let js = format!("globalThis.__ttDir = {:?};", d.to_string_lossy());
        run_js(scope, &js);
    }
}

// Read when the file ends: a DOM file may have activated the backend on first use.
struct FreshBackendCleanup;
impl Drop for FreshBackendCleanup {
    fn drop(&mut self) {
        if crate::runtime_profile::is_node() {
            reset_backend_transports();
        }
    }
}

/// Fresh path: run one file in its own isolate booted from the framework snapshot.
fn run_test_file_isolated(entry_abs: &Path, plan: &EntryPlan) -> Result<TestReport, String> {
    let _profile = runtime_profile(entry_abs).enter();
    // All Global handles live in the thread-local REGISTRY; they MUST be dropped while
    // this isolate is still alive. So every exit path runs through clear_registry()
    // before the isolate is torn down.
    // Per-file isolation via snapshot: a fresh isolate booted from the framework
    // snapshot; Context::new yields the baked default context (framework already
    // present). We time setup (isolate+context+natives) — the M3/M0 guardrail.
    let setup_start = std::time::Instant::now();
    let isolate = &mut v8::Isolate::new(isolate_params());
    let _backend_cleanup = FreshBackendCleanup;
    let _native_dom = turbo_dom_browser_env::browser_env::activate_isolate(isolate);
    isolate.set_host_initialize_import_meta_object_callback(import_meta_callback);
    isolate.set_host_import_module_dynamically_callback(dynamic_import_callback);
    crate::heap_guard::install(isolate);
    crate::error_stack::install(isolate);
    crate::heap_guard::arm();
    // Coverage: attach an inspector to this isolate BEFORE entering scopes (needs &mut isolate).
    let mut collector =
        crate::coverage::enabled().then(|| crate::coverage::Collector::new(isolate));

    v8::scope!(let scope, isolate);
    let dom = needs_dom(entry_abs);
    let context = framework_snapshot().new_context(scope, dom);
    let scope = &mut v8::ContextScope::new(scope, context);
    let global = context.global(scope);
    install_natives(scope, global);
    // Begin precise coverage now — captures module-load + test-execution counts.
    if let Some(c) = collector.as_mut() {
        c.start(context);
    }
    set_project_cwd(scope, entry_abs);
    let setup_us = setup_start.elapsed().as_secs_f64() * 1_000_000.0;

    discard_stale_code_caches();
    let _pending_guard = PendingCodeCacheGuard;
    set_file_env(scope, entry_abs);
    let result = run_fresh_file(scope, global, dom, entry_abs, plan);
    drop_pending_code_caches();

    // A file that ran into the isolate's heap limit was terminated by the heap guard: report
    // that, not whatever the half-unwound run happened to say.
    let result = if crate::heap_guard::tripped() {
        Err(crate::heap_guard::oom_error(
            scope.get_heap_statistics().heap_size_limit(),
        ))
    } else {
        result
    };
    if crate::heap_guard::log_enabled() {
        log_heap(scope, entry_abs, false);
    }

    // Coverage: read out V8's precise counts for everything this file executed, then map the
    // byte ranges back to original source lines. Done before teardown (isolate still alive).
    if let Some(c) = collector.as_mut() {
        if let Some(json) = c.take() {
            coverage_accumulate(&json);
        }
        c.stop(context);
    }
    drop(collector); // drop the inspector while the isolate + scope are still alive

    // drop all Globals while the isolate is still alive
    clear_registry();
    turbo_dom_browser_env::browser_env::reset_isolate(scope);
    result.map(|mut r| {
        r.setup_us = setup_us;
        r
    })
}

/// The fresh path's per-file work: DOM, config, setup files, serializers, entry mocks, then
/// the entry itself.
fn run_fresh_file(
    scope: &mut v8::PinScope,
    global: v8::Local<v8::Object>,
    dom: bool,
    entry_abs: &Path,
    plan: &EntryPlan,
) -> Result<TestReport, String> {
    // 0. DOM environment (turbo-dom) — only for files that need it, so pure-logic
    //    tests keep their clean globals (mirrors vitest per-file environment).
    if dom {
        setup_dom(scope, entry_abs);
    }
    // 0a–0c. runtime config, setup files, serializers.
    prepare_fresh_env(scope, entry_abs, plan)?;
    // 1. entry-file vi.mock(): hoisted + registered before instantiation, via a
    //    transformed pre-pass (handles JSX/factory transforms), drained to the
    //    path-keyed mock registry. Its specifiers were externalized from the bundle.
    run_entry_mocks(scope, entry_abs)?;
    reset_hoisted_idx(scope);
    // 2. load + run the test module.
    load_and_drive_entry(scope, global, entry_abs, plan.load_target)
}

/// Steps 0a–0c of `run_fresh_file`: runtime config, globals, jest early setup, vitest/jest setup
/// files and snapshot serializers — everything that runs before the entry's own mocks.
fn prepare_fresh_env(
    scope: &mut v8::PinScope,
    entry_abs: &Path,
    plan: &EntryPlan,
) -> Result<(), String> {
    // 0a. the config's test.fakeTimers (what vi.useFakeTimers() uses, turbo-test#180) and
    //     mock / stub switches (turbo-test#183), for the setup files too (a literal that
    //     does not evaluate is left out, as vitest would fail earlier)
    apply_runtime_config(scope, entry_abs);
    crate::plugin_matchers::install(scope)?;
    crate::plugin_canvas_axe::install(scope)?;
    if jest_inject_globals_false(entry_abs) {
        remove_framework_globals(scope);
    }
    // 0a½. jest `setupFiles` (pre-framework, turbo-test#344): run with framework globals hidden.
    run_jest_early_setup(scope, plan)?;
    // 0b–0c: project setup files, then snapshot serializers.
    run_setup_and_serializers(scope, entry_abs, plan)
}

/// Steps 0b–0c: run each project setup file (vitest `setupFiles` / jest `setupFilesAfterEnv`)
/// to register jest-dom matchers and global mocks, then load snapshot serializers.
fn run_setup_and_serializers(
    scope: &mut v8::PinScope,
    entry_abs: &Path,
    plan: &EntryPlan,
) -> Result<(), String> {
    for sf in plan.setup_files {
        run_setup_file(scope, sf, plan.externals, plan.mock_targets)?;
    }
    let serializers = vitest_snapshot_serializers(entry_abs);
    if !serializers.is_empty() {
        load_snapshot_serializers(scope, &serializers)?;
    }
    Ok(())
}

/// What a test file runs with besides its entry: setup files, the bundle's externalized mock
/// specifiers and their targets, and the module to load (the entry or its bundle).
struct EntryPlan<'a> {
    setup_files: &'a [PathBuf],
    externals: &'a [String],
    mock_targets: &'a std::collections::HashMap<String, PathBuf>,
    load_target: &'a Path,
}

/// Reuse path: install the natives on a worker's first file, else reset the previous file's
/// app modules, mocks and per-file framework state.
fn prepare_reused_context(
    scope: &mut v8::PinScope,
    global: v8::Local<v8::Object>,
    first_file: bool,
) {
    run_js(scope, "globalThis.__ttReuseWorker=true;");
    if first_file {
        install_natives(scope, global);
    } else {
        // drop app modules + test-file mocks (keep node_modules evals + setup mocks), then
        // wipe per-file framework state (tests/spies/timers/mocks/hoist/stubs/DOM document).
        let stale = unevaluated_modules(scope);
        reset_app_registry(&stale);
        // undo any prior file's re-mock of a setup path (analytics etc.)
        restore_setup_mocks(scope);
        if let Some(code) = v8::String::new(
            scope,
            "globalThis.__ttResetForNextFile && globalThis.__ttResetForNextFile();",
        ) {
            if let Some(s) = v8::Script::compile(scope, code, None) {
                s.run(scope);
            }
        }
        if crate::legacy_addon_bridge::enabled() {
            let _ = call_global_bool(scope, global, "__ttLegacyAddonResume");
        }
    }
}

/// Reuse path: run the worker's setup files once (first file) and snapshot the hook / config
/// baseline and the setup-registered mocks.
fn run_setup_files_once(scope: &mut v8::PinScope, plan: &EntryPlan) {
    let setup_err = run_jest_early_setup(scope, plan).err().or_else(|| {
        plan.setup_files
            .iter()
            .find_map(|sf| run_setup_file(scope, sf, plan.externals, plan.mock_targets).err())
    });
    REUSE_SETUP_ERROR.with(|e| *e.borrow_mut() = setup_err);
    SETUP_MOCKS.with(|s| {
        *s.borrow_mut() = REGISTRY.with(|r| r.borrow().mocks.keys().cloned().collect());
    });
    if let Some(code) = v8::String::new(
        scope,
        "globalThis.__ttCaptureHookBaseline && globalThis.__ttCaptureHookBaseline(); \
         globalThis.__ttCaptureConfigBaseline && globalThis.__ttCaptureConfigBaseline(); \
         globalThis.__ttCaptureVirtualMockBaseline && globalThis.__ttCaptureVirtualMockBaseline(); \
         globalThis.__ttCaptureJestEsmMockBaseline && globalThis.__ttCaptureJestEsmMockBaseline();",
    ) {
        if let Some(s) = v8::Script::compile(scope, code, None) {
            s.run(scope);
        }
    }
    snapshot_setup_mocks(scope);
}

fn prepare_reused_environment(scope: &mut v8::PinScope, entry_abs: &Path) -> Result<(), String> {
    // DOM: install once per worker and keep it across its files, as vitest `isolate: false`
    // keeps one environment (turbo-test#150); a fresh-isolate run or a recycle reinstalls.
    if needs_dom(entry_abs) && !DOM_INSTALLED.with(|d| d.get()) {
        setup_dom(scope, entry_abs);
        DOM_INSTALLED.with(|d| d.set(true));
    }
    // the kept DOM's per-file settings follow this file's environment
    if DOM_INSTALLED.with(|d| d.get()) {
        set_environment_modes(scope, entry_abs);
    }
    crate::plugin_matchers::install(scope)?;
    crate::plugin_canvas_axe::install(scope)?;
    Ok(())
}

/// The reuse path's per-file work: DOM (once per worker), setup files (once), entry mocks, then
/// the entry itself.
fn run_reused_file(
    scope: &mut v8::PinScope,
    global: v8::Local<v8::Object>,
    entry_abs: &Path,
    first_file: bool,
    plan: &EntryPlan,
) -> Result<TestReport, String> {
    prepare_reused_environment(scope, entry_abs)?;
    // Setup files run ONCE per worker (vitest isolate:false semantics): their hooks,
    // matchers and mocks persist across files. After the first run we snapshot the hook
    // baseline (restored each file) and the setup-registered mock paths (kept on reset).
    if first_file {
        run_setup_files_once(scope, plan);
    }
    // a setup file that threw (on this worker's first file) fails every file after it too
    if let Some(e) = REUSE_SETUP_ERROR.with(|e| e.borrow().clone()) {
        return Err(e);
    }
    run_entry_mocks(scope, entry_abs)?;
    reset_hoisted_idx(scope);
    load_and_drive_entry(scope, global, entry_abs, plan.load_target)
}

/// Heap guard after a reused file: (tripped the limit, the limit, replace the isolate).
/// A file that hit the limit was terminated mid-run: report the OOM and throw the isolate away.
/// Otherwise a reused isolate only ever gets bigger (every file's module graph and DOM stays
/// reachable by design, like vitest's `isolate: false`), so once its live heap passes the
/// threshold after a full GC it is replaced and the next file boots a new one (re-running the
/// setup files), instead of growing until V8 aborts the process.
fn reuse_heap_check(scope: &mut v8::PinScope, entry_abs: &Path) -> (bool, usize, bool) {
    let limit = scope.get_heap_statistics().heap_size_limit();
    let tripped = crate::heap_guard::tripped();
    let threshold = crate::heap_guard::recycle_threshold(limit);
    let mut recycle = tripped;
    if !tripped
        && (crate::heap_guard::log_enabled()
            || scope.get_heap_statistics().used_heap_size() > threshold / 2)
    {
        scope.low_memory_notification();
        recycle = scope.get_heap_statistics().used_heap_size() > threshold;
        if crate::heap_guard::log_enabled() {
            log_heap(scope, entry_abs, recycle);
        }
    }
    (tripped, limit, recycle)
}

/// Create params for a worker isolate: the framework snapshot, plus an explicit heap limit when
/// `TURBO_MAX_HEAP_MB` is set.
fn isolate_params() -> v8::CreateParams {
    let params = framework_snapshot().create_params();
    match crate::heap_guard::max_heap_bytes() {
        Some(max) => params.heap_limits(0, max),
        None => params,
    }
}

/// `TURBO_HEAP_LOG`: the isolate's heap after a full GC, one stderr line per file.
fn log_heap(scope: &mut v8::PinScope, entry: &Path, recycled: bool) {
    scope.low_memory_notification();
    let st = scope.get_heap_statistics();
    let modules = REGISTRY.with(|r| {
        let r = r.borrow();
        r.cjs_exports.len() + r.esm_by_path.len()
    });
    eprintln!(
        "[heap] {:?} used={}MB total={}MB limit={}MB modules={} recycled={} {}",
        std::thread::current().id(),
        crate::heap_guard::mb(st.used_heap_size()),
        crate::heap_guard::mb(st.total_heap_size()),
        crate::heap_guard::mb(st.heap_size_limit()),
        modules,
        recycled,
        entry.display()
    );
}

thread_local! {
    static REUSE_PROFILE: std::cell::Cell<Option<crate::runtime_profile::RuntimeProfile>> = const { std::cell::Cell::new(None) };
}
thread_local! {
    // a reused DOM context activated the backend: neither profile may reuse it
    static REUSE_MIXED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
fn mark_reuse_backend() {
    REUSE_MIXED.with(|mixed| mixed.set(true));
}
fn select_reuse_profile(profile: crate::runtime_profile::RuntimeProfile) {
    let previous = REUSE_PROFILE.with(|previous| previous.get());
    if REUSE_MIXED.with(|mixed| mixed.replace(false))
        || previous.is_some_and(|previous| previous != profile)
    {
        end_worker_reuse();
    }
    REUSE_PROFILE.with(|previous| previous.set(Some(profile)));
}

/// Reuse path: run one file on this worker's persistent isolate+context. node_modules modules
/// stay evaluated across files; per-file framework + app state is reset between files.
fn run_test_file_reused(entry_abs: &Path, plan: &EntryPlan) -> Result<TestReport, String> {
    let profile = runtime_profile(entry_abs);
    select_reuse_profile(profile);
    let _profile = profile.enter();
    let setup_start = std::time::Instant::now();
    // init the persistent isolate once per worker
    REUSE_ISO.with(|iso_cell| {
        if iso_cell.borrow().is_none() {
            let mut isolate = v8::Isolate::new(isolate_params());
            isolate.set_host_initialize_import_meta_object_callback(import_meta_callback);
            isolate.set_host_import_module_dynamically_callback(dynamic_import_callback);
            crate::heap_guard::install(&mut isolate);
            crate::error_stack::install(&mut isolate);
            *iso_cell.borrow_mut() = Some(isolate);
        }
    });

    crate::heap_guard::arm();
    // (result, replace this worker's isolate before the next file)
    let (outcome, recycle) = REUSE_ISO.with(|iso_cell| {
        let mut iso_b = iso_cell.borrow_mut();
        let isolate = iso_b.as_mut().unwrap();
        let _native_dom = turbo_dom_browser_env::browser_env::activate_isolate(isolate);
        v8::scope!(let scope, isolate);

        // get-or-create the persistent context (framework snapshot already baked in)
        let (context, first_file) = REUSE_CTX.with(|c| {
            let mut cb = c.borrow_mut();
            if let Some(g) = cb.as_ref() {
                (v8::Local::new(scope, g), false)
            } else {
                let ctx = framework_snapshot().new_context(scope, needs_dom(entry_abs));
                *cb = Some(v8::Global::new(scope, ctx));
                (ctx, true)
            }
        });
        let scope = &mut v8::ContextScope::new(scope, context);
        let global = context.global(scope);

        prepare_reused_context(scope, global, first_file);
        // the config's runtime settings for this file (zeroDelayTimers, fakeTimers, mock / stub
        // switches), as the fresh path applies them; the reset above restored the defaults
        apply_runtime_config(scope, entry_abs);
        if jest_inject_globals_false(entry_abs) {
            remove_framework_globals(scope);
        }
        // __cwd: the test's project root (nearest package.json outside node_modules).
        set_project_cwd(scope, entry_abs);
        let setup_us = setup_start.elapsed().as_secs_f64() * 1_000_000.0;

        discard_stale_code_caches();
        let _pending_guard = PendingCodeCacheGuard;
        set_file_env(scope, entry_abs);
        let result = run_reused_file(scope, global, entry_abs, first_file, plan);
        drop_pending_code_caches();

        // Heap guard. A file that hit the limit was terminated mid-run: report the OOM and throw
        // the isolate away. Otherwise a reused isolate only ever gets bigger (every file's module
        // graph and DOM stays reachable by design, like vitest's `isolate: false`), so once its
        // live heap passes the threshold after a full GC it is replaced and the next file boots a
        // new one (re-running the setup files), instead of growing until V8 aborts the process.
        let (tripped, limit, recycle) = reuse_heap_check(scope, entry_abs);
        let result = if tripped {
            Err(crate::heap_guard::oom_error(limit))
        } else {
            result
        };
        // NOTE: no clear_registry() here — node_modules Globals stay alive for the next file;
        // app + mock entries are pruned at the top of the next file (reset_app_registry).
        (
            result.map(|mut r| {
                r.setup_us = setup_us;
                r
            }),
            recycle,
        )
    });
    if recycle {
        let cleanup = finish_worker();
        return outcome.and_then(|report| cleanup.map(|()| report));
    }
    outcome
}

/// Await worker fixture cleanup before dropping the persistent context.
pub fn finish_worker() -> Result<(), String> {
    let result = finish_worker_fixtures();
    end_worker_reuse();
    result
}
fn finish_worker_fixtures() -> Result<(), String> {
    REUSE_ISO.with(|cell| {
        let mut slot = cell.borrow_mut();
        let Some(isolate) = slot.as_mut() else {
            return Ok(());
        };
        let _native_dom = turbo_dom_browser_env::browser_env::activate_isolate(isolate);
        v8::scope!(let scope,isolate);
        let context = REUSE_CTX.with(|cell| {
            cell.borrow()
                .as_ref()
                .map(|value| v8::Local::new(scope, value))
        });
        let Some(context) = context else {
            return Ok(());
        };
        let scope = &mut v8::ContextScope::new(scope, context);
        await_worker_fixtures(scope)
    })
}
fn await_worker_fixtures(scope: &mut v8::PinScope) -> Result<(), String> {
    let tc = std::pin::pin!(v8::TryCatch::new(scope));
    let tc = &mut tc.init();
    let code = v8::String::new(tc, "globalThis.__ttFinishWorkerFixtures()")
        .ok_or("worker cleanup source")?;
    let result = v8::Script::compile(tc, code, None).and_then(|script| script.run(tc));
    let global = tc.get_current_context().global(tc);
    let result = result.ok_or_else(|| {
        caught_message(tc, "Worker fixture teardown failed")
            .unwrap_or_else(|| "Worker fixture cleanup did not return".into())
    })?;
    let promise = v8::Local::<v8::Promise>::try_from(result)
        .map_err(|_| "Worker fixture cleanup must return a promise".to_string())?;
    run_event_loop(tc, global, promise, 100_000)?;
    caught_message(tc, "Worker fixture teardown failed").map_or(Ok(()), Err)
}

/// End-of-worker cleanup for the reuse path: drop registry Globals + the context while the
/// isolate is still alive, then drop the isolate. Avoids a shutdown assert from handles
/// outliving the isolate. No-op when reuse was never used.
pub fn end_worker_reuse() {
    let previous = REUSE_PROFILE.with(|previous| previous.take());
    let mixed = REUSE_MIXED.with(|mixed| mixed.replace(false));
    if mixed || previous == Some(crate::runtime_profile::RuntimeProfile::Node) {
        reset_backend_transports();
    }
    if REUSE_ISO.with(|i| i.borrow().is_none()) {
        return;
    }
    clear_registry();
    // Globals: drop them while the isolate is still alive (a recycled isolate is followed by more
    // files on this thread, so a handle outliving its isolate would not stay harmless).
    SETUP_MOCK_SNAPSHOT.with(|s| s.borrow_mut().clear());
    // The worker's document (kept across its files, turbo-test#150) goes with its isolate.
    REUSE_ISO.with(|cell| {
        if let Some(isolate) = cell.borrow().as_ref() {
            turbo_dom_browser_env::browser_env::reset_isolate(isolate);
        }
    });
    REUSE_CTX.with(|c| {
        let _ = c.borrow_mut().take();
    });
    REUSE_ISO.with(|i| {
        let _ = i.borrow_mut().take();
    });
    DOM_INSTALLED.with(|d| d.set(false));
    SETUP_MOCKS.with(|s| s.borrow_mut().clear());
    REUSE_SETUP_ERROR.with(|e| e.borrow_mut().take());
}

/// Whether isolate-reuse was selected for this run (env or vitest config). False until the first
/// non-forced file resolves the decision.
pub fn is_reuse_enabled() -> bool {
    reuse_isolate_enabled()
}

/// Authoritative fresh-isolate retry: run `entry` on a FRESH per-file isolate even under reuse.
/// A file whose run under reuse is not final (`cli::reuse_result_is_final`, turbo-test#126: a
/// test failing with something other than an assertion, a load error, a panic, an out-of-memory
/// abort) may have hit the reused isolate's own state; re-running it in a clean isolate is the
/// source of truth. The worker's reuse REGISTRY
/// is swapped out for the duration so the fresh isolate's Globals don't clobber the persistent
/// reuse module cache (the saved registry's Globals stay valid — the persistent isolate lives on).
pub fn run_test_file_fresh(entry: &Path) -> Result<TestReport, String> {
    run_fresh_with(entry, run_test_file)
}

/// `run_test_file_fresh` with the per-file runner injected (unit tests drive the panic path).
fn run_fresh_with(
    entry: &Path,
    run: impl FnOnce(&Path) -> Result<TestReport, String>,
) -> Result<TestReport, String> {
    let saved = REGISTRY.with(|r| std::mem::take(&mut *r.borrow_mut()));
    let saved_dom = DOM_INSTALLED.with(|installed| installed.get());
    FORCE_FRESH.with(|f| f.set(true));
    // Panic-safe: a V8/loader panic must NOT lose the saved reuse registry or strand FORCE_FRESH.
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(entry)));
    FORCE_FRESH.with(|f| f.set(false));
    // The native guard restored the cached isolate's own document.
    DOM_INSTALLED.with(|installed| installed.set(saved_dom));
    // On success the fresh path already cleared its registry; on panic it may hold handles to the
    // now-dead fresh isolate. Either way, swap the saved reuse registry back in and FORGET the
    // fresh one (don't drop — its isolate is gone, dropping would assert).
    REGISTRY.with(|r| {
        let fresh_reg = std::mem::replace(&mut *r.borrow_mut(), saved);
        std::mem::forget(fresh_reg);
    });
    match result {
        Ok(r) => r,
        Err(_) => Err("panicked (fresh retry)".to_string()),
    }
}

/// One isolate and context for a run's jest globalSetup and globalTeardown: jest runs both in one
/// context, so teardown reads what setup left on `globalThis` (a server / container handle).
/// Dropped (registry first) once the run is over.
pub struct JestGlobalRealm {
    context: v8::Global<v8::Context>,
    isolate: v8::OwnedIsolate,
}

impl Default for JestGlobalRealm {
    fn default() -> Self {
        let _profile = crate::runtime_profile::RuntimeProfile::Node.enter();
        let mut isolate = v8::Isolate::new(isolate_params());
        isolate.set_host_initialize_import_meta_object_callback(import_meta_callback);
        isolate.set_host_import_module_dynamically_callback(dynamic_import_callback);
        crate::error_stack::install(&mut isolate);
        let context = {
            let isolate = &mut isolate;
            v8::scope!(let scope, isolate);
            let context = framework_snapshot().new_context(scope, false);
            let scope = &mut v8::ContextScope::new(scope, context);
            let global = context.global(scope);
            install_natives(scope, global);
            v8::Global::new(scope, context)
        };
        Self { context, isolate }
    }
}

impl JestGlobalRealm {
    /// Run a globalSetup / globalTeardown script: loaded as CJS; an exported function is called
    /// with jest's `(globalConfig, projectConfig)` (their `rootDir`). The `process.env` changes
    /// it makes are applied to this process's environment, which the test workers inherit (jest
    /// runs globalSetup in the parent before forking them).
    pub fn run(&mut self, path: &Path, root_dir: &Path) -> Result<(), String> {
        let _profile = crate::runtime_profile::RuntimeProfile::Node.enter();
        let abs = crate::canon::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        let isolate = &mut self.isolate;
        let _native_dom = turbo_dom_browser_env::browser_env::activate_isolate(isolate);
        v8::scope!(let scope, isolate);
        let context = v8::Local::new(scope, &self.context);
        let scope = &mut v8::ContextScope::new(scope, context);
        set_project_cwd(scope, &abs);
        CJS_FIRST_RESOLUTION.with(|c| c.set(true));
        set_custom_resolve_options(&abs);
        let env_before = process_env_keys(scope);
        let result = load_global_script(scope, &abs)
            .and_then(|()| call_global_script_export(scope, &abs, root_dir));
        export_process_env(scope, &env_before);
        result
    }
    /// Vitest keeps setup exports and returned teardown functions in the parent realm.
    pub fn run_vitest(&mut self, path: Option<&Path>, root_dir: &Path) -> Result<(), String> {
        let _profile = crate::runtime_profile::RuntimeProfile::Node.enter();
        let isolate = &mut self.isolate;
        let _native_dom = turbo_dom_browser_env::browser_env::activate_isolate(isolate);
        v8::scope!(let scope, isolate);
        let context = v8::Local::new(scope, &self.context);
        let scope = &mut v8::ContextScope::new(scope, context);
        let env_before = process_env_keys(scope);
        let result = invoke_vitest_global(scope, path, root_dir);
        export_process_env(scope, &env_before);
        result
    }
}

/// The realm's module registry (one require cache for setup and teardown, as Node's) lives in
/// this thread's registry — test files run on worker threads — until the realm is dropped; its
/// handles go before the isolate does.
impl Drop for JestGlobalRealm {
    fn drop(&mut self) {
        clear_registry();
    }
}

fn load_global_script(scope: &mut v8::PinScope, abs: &Path) -> Result<(), String> {
    let tc = std::pin::pin!(v8::TryCatch::new(scope));
    let tc = &mut tc.init();
    if load_cjs(tc, abs, false).is_none() {
        let msg = caught_message(tc, "globalSetup/globalTeardown load failed");
        return Err(msg.unwrap_or_else(|| "load failed".into()));
    }
    tc.perform_microtask_checkpoint();
    Ok(())
}

fn load_vitest_global(
    scope: &mut v8::PinScope,
    path: Option<&Path>,
) -> Result<Option<PathBuf>, String> {
    let abs =
        path.map(|path| crate::canon::canonicalize(path).unwrap_or_else(|_| path.to_path_buf()));
    if let Some(abs) = &abs {
        set_project_cwd(scope, abs);
        CJS_FIRST_RESOLUTION.with(|value| value.set(true));
        set_custom_resolve_options(abs);
        load_global_script(scope, abs)?;
    }
    Ok(abs)
}

fn vitest_global_exports<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: Option<PathBuf>,
) -> v8::Local<'s, v8::Value> {
    let exports = abs
        .and_then(|abs| REGISTRY.with(|registry| registry.borrow().cjs_exports.get(&abs).cloned()));
    exports
        .map(|exports| v8::Local::new(scope, exports))
        .unwrap_or_else(|| v8::undefined(scope).into())
}

fn vitest_global_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
) -> Result<v8::Local<'s, v8::Function>, String> {
    let key = v8::String::new(scope, "__ttVitestGlobalInvoke").ok_or("global setup key")?;
    global
        .get(scope, key.into())
        .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())
        .ok_or_else(|| "global setup function missing".into())
}

fn invoke_vitest_global(
    scope: &mut v8::PinScope,
    path: Option<&Path>,
    root: &Path,
) -> Result<(), String> {
    let abs = load_vitest_global(scope, path)?;
    let tc = std::pin::pin!(v8::TryCatch::new(scope));
    let tc = &mut tc.init();
    let global = tc.get_current_context().global(tc);
    let function = vitest_global_function(tc, global)?;
    let exports = vitest_global_exports(tc, abs);
    let root = v8::String::new(tc, &root.to_string_lossy()).ok_or("global setup root")?;
    let teardown = v8::Boolean::new(tc, path.is_none());
    let ret = function.call(tc, global.into(), &[exports, root.into(), teardown.into()]);
    tc.perform_microtask_checkpoint();
    let ret = ret.ok_or_else(|| {
        caught_message(tc, "Vitest globalSetup failed")
            .unwrap_or_else(|| "Vitest global setup did not return".into())
    })?;
    let promise = v8::Local::<v8::Promise>::try_from(ret)
        .map_err(|_| "Vitest global setup must return a promise".to_string())?;
    run_event_loop(tc, global, promise, 100_000)?;
    caught_message(tc, "Vitest globalSetup failed").map_or(Ok(()), Err)
}

fn process_env_keys(scope: &mut v8::PinScope) -> Vec<String> {
    eval_string(scope, "JSON.stringify(Object.keys(globalThis.process.env))")
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

/// Apply the isolate's `process.env` to this process as Node stores it: every value coerced to a
/// string, and keys in `before` that are gone now removed. A name or value the OS cannot hold
/// (empty, `=` or NUL) is skipped.
fn export_process_env(scope: &mut v8::PinScope, before: &[String]) {
    let js =
        "JSON.stringify(Object.entries(globalThis.process.env).map(([k, v]) => [k, String(v)]))";
    let entries: Vec<(String, String)> = eval_string(scope, js)
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default();
    let valid = |k: &str| !k.is_empty() && !k.contains(['=', '\0']);
    for (k, v) in entries
        .iter()
        .filter(|(k, v)| valid(k) && !v.contains('\0'))
    {
        if std::env::var(k).ok().as_deref() != Some(v.as_str()) {
            std::env::set_var(k, v);
        }
    }
    for gone in before
        .iter()
        .filter(|k| valid(k) && !entries.iter().any(|(e, _)| e == *k))
    {
        std::env::remove_var(gone);
    }
}

fn global_script_callable<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    abs: &Path,
) -> Option<v8::Local<'s, v8::Function>> {
    let key = abs.to_path_buf();
    let exports_g = REGISTRY.with(|r| r.borrow().cjs_exports.get(&key).cloned())?;
    let exports = v8::Local::new(scope, &exports_g);
    if exports.is_function() {
        return v8::Local::<v8::Function>::try_from(exports).ok();
    }
    let obj = exports.to_object(scope)?;
    let default_key = v8::String::new(scope, "default")?;
    let val = obj
        .get(scope, default_key.into())
        .filter(|v| v.is_function())?;
    v8::Local::<v8::Function>::try_from(val).ok()
}

/// jest's `(globalConfig, projectConfig)` for a global script: each carries the project's
/// `rootDir`.
fn jest_global_config_args<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    root_dir: &Path,
) -> Vec<v8::Local<'s, v8::Value>> {
    let mut metadata = GLOBAL_SELECTION
        .get()
        .cloned()
        .unwrap_or_else(|| serde_json::json!({}));
    metadata["maxWorkers"] = GLOBAL_WORKERS
        .load(std::sync::atomic::Ordering::Relaxed)
        .into();
    let root = serde_json::to_string(&root_dir.to_string_lossy()).expect("path serializes");
    let js = format!(
        "({})({root}, {metadata})",
        include_str!("node_jest_global_config.js")
    );
    v8::String::new(scope, &js)
        .and_then(|code| v8::Script::compile(scope, code, None))
        .and_then(|s| s.run(scope))
        .and_then(|v| v8::Local::<v8::Array>::try_from(v).ok())
        .map(|a| {
            (0..a.length())
                .filter_map(|i| a.get_index(scope, i))
                .collect()
        })
        .unwrap_or_default()
}

fn call_global_script_export(
    scope: &mut v8::PinScope,
    abs: &Path,
    root_dir: &Path,
) -> Result<(), String> {
    let Some(func) = global_script_callable(scope, abs) else {
        return Err(format!("{} must export a function", abs.display()));
    };
    let tc = std::pin::pin!(v8::TryCatch::new(scope));
    let tc = &mut tc.init();
    let undef = v8::undefined(tc).into();
    let args = jest_global_config_args(tc, root_dir);
    let ret = func.call(tc, undef, &args);
    tc.perform_microtask_checkpoint();
    if let Some(promise) = ret.filter(|v| v.is_promise()) {
        let promise = v8::Local::<v8::Promise>::try_from(promise).unwrap();
        let g = tc.get_current_context().global(tc);
        run_event_loop(tc, g, promise, 100_000)?;
    }
    if tc.has_caught() {
        let msg = caught_message(tc, "globalSetup/globalTeardown failed");
        return Err(msg.unwrap_or_else(|| "failed".into()));
    }
    Ok(())
}

fn drive_tests(
    scope: &mut v8::PinScope,
    global: v8::Local<v8::Object>,
    entry_abs: &Path,
) -> Result<TestReport, String> {
    let report = drive_tests_bounded(scope, global, entry_abs, 2_000_000);
    // a run the heap guard stopped (its isolate is terminated) or that errored writes no cache
    if report.is_err() || crate::heap_guard::tripped() {
        drop_pending_code_caches();
    } else {
        flush_code_caches(scope);
    }
    report
}

/// vitest's `task.file.name` (turbo-test#96): the test file relative to the run's root (both
/// canonical), as the reports name it; its canonical path for a file outside the root.
pub fn task_file_name(entry: &Path, root: &Path) -> String {
    let canon = |p: &Path| crate::canon::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let entry = canon(entry);
    match entry.strip_prefix(canon(root)) {
        Ok(rel) => rel.to_string_lossy().into_owned(),
        Err(_) => entry.to_string_lossy().into_owned(),
    }
}

/// Expose the test file's absolute path to the runtime so toMatchSnapshot() can locate the
/// `__snapshots__/<basename>.snap` sibling (mirrors vitest's per-file snapshot resolution).
fn set_test_file_globals(scope: &mut v8::PinScope, entry_abs: &Path) {
    {
        let root = std::env::var_os("TURBO_ROOT")
            .map(PathBuf::from)
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_default();
        let js = format!(
            "globalThis.__ttFile = {:?}; globalThis.__ttFileName = {}; globalThis.__ttMetaOfTestFile?.();",
            entry_abs.to_string_lossy(),
            json_string(&task_file_name(entry_abs, &root))
        );
        if let Some(code) = v8::String::new(scope, &js) {
            if let Some(s) = v8::Script::compile(scope, code, None) {
                s.run(scope);
            }
        }
    }
}

/// Drive the event loop with Node ordering until run()'s promise settles: drain
/// process.nextTick + Promise microtasks to a fixpoint, then run ONE macrotask (timer), and
/// repeat. Between every macrotask the micro/nextTick queues fully drain. Err unless fulfilled.
fn run_event_loop(
    scope: &mut v8::PinScope,
    global: v8::Local<v8::Object>,
    promise: v8::Local<v8::Promise>,
    max_turns: u32,
) -> Result<(), String> {
    let mut guard = 0u32;
    loop {
        guard += 1;
        if guard > max_turns {
            return Err("event loop did not settle (possible infinite timers)".into());
        }
        drain_microtasks(scope, global);
        // The task and its microtasks are done: settle the DOM ownership work a long run of
        // mutating calls on a large tree deferred, so what the task detached is collectable
        // before the next one (turbo-dom#112).
        if turbo_dom_browser_env::browser_env::enabled() {
            turbo_dom_browser_env::browser_env::flush_ownership(scope);
        }
        if promise.state() != v8::PromiseState::Pending {
            break;
        }
        if step_macrotask(scope, global, promise) {
            continue;
        }
        break;
    }
    finalize_promise_state(scope, promise)
}

/// Drain `process.nextTick` plus Promise microtasks to a fixpoint. Each pass runs a batch of
/// nextTicks (through the runtime hook), then one microtask checkpoint; the loop ends when a
/// pass neither ran a nextTick nor left one pending.
fn drain_microtasks(scope: &mut v8::PinScope, global: v8::Local<v8::Object>) {
    loop {
        let ran = call_global_bool(scope, global, "__drainNextTicks");
        scope.perform_microtask_checkpoint();
        let pending = call_global_bool(scope, global, "__hasNextTicks");
        if !ran && !pending {
            crate::unhandled::checkpoint(scope);
            return;
        }
    }
}

/// Run one macrotask: a pending native-addon callback for this thread first (while addon work is
/// in flight it keeps the loop alive, as libuv's handles do, waiting up to the next timer's
/// delay), then the runtime's `__stepMacro`. Returns `true` when something ran and the outer
/// loop should spin again, `false` when nothing was pending.
fn step_macrotask(
    scope: &mut v8::PinScope,
    global: v8::Local<v8::Object>,
    promise: v8::Local<v8::Promise>,
) -> bool {
    if crate::napi_host::run_native_task(scope) {
        return true;
    }
    if crate::napi_host::keeps_loop_alive(scope) {
        let delay = call_global_number(scope, global, "__ttNextMacroDelay");
        let timeout = (delay >= 0.0).then(|| std::time::Duration::from_secs_f64(delay / 1000.0));
        if crate::napi_host::wait_native_task(scope, timeout) {
            return true;
        }
    }
    let (child_progress, tcp_progress) = pace_backend_io(scope, global);
    let progressed = child_progress || tcp_progress;
    finish_io_turn(scope, global, promise, progressed)
}

fn pace_backend_io(scope: &mut v8::PinScope, global: v8::Local<v8::Object>) -> (bool, bool) {
    pace_fs_watch_io(scope, global);
    if !crate::runtime_profile::is_node() {
        return (false, false);
    }
    pace_http_io(scope, global);
    (
        pace_async_process_io(scope, global),
        pace_tcp_io(scope, global),
    )
}

// Every active provider gets a poll phase, then timers get a bounded turn. Drain the
// callbacks first: an IO completion may finish the run, making its next deadline stale.
fn finish_io_turn(
    scope: &mut v8::PinScope,
    global: v8::Local<v8::Object>,
    promise: v8::Local<v8::Promise>,
    progressed: bool,
) -> bool {
    if progressed {
        drain_microtasks(scope, global);
        if promise.state() != v8::PromiseState::Pending {
            return true;
        }
    }
    call_global_bool(scope, global, "__stepMacro") || progressed
}

// OS watch events arrive asynchronously, including in DOM tests. Only live watchers
// pace timers; ordinary tests retain accelerated timer turns without a host sleep.
fn pace_fs_watch_io(scope: &mut v8::PinScope, global: v8::Local<v8::Object>) {
    if !crate::fs_watch::has_pending_io() {
        return;
    }
    let delay = call_global_number(scope, global, "__ttNextMacroDelay");
    let millis = if delay.is_finite() && delay > 0.0 {
        delay.min(10.0)
    } else {
        0.0
    };
    std::thread::sleep(std::time::Duration::from_secs_f64(millis / 1000.0));
}

/// Pace real HTTP handles against kernel readiness before the virtual timer step. This
/// prevents a listening test's timeout from elapsing before another process can connect.
fn pace_http_io(scope: &mut v8::PinScope, global: v8::Local<v8::Object>) {
    if !crate::http_compat::has_pending_io() {
        return;
    }
    let delay = call_global_number(scope, global, "__ttNextMacroDelay");
    let millis = if delay.is_finite() && delay > 0.0 {
        delay.min(10.0)
    } else {
        0.0
    };
    crate::http_compat::wait_for_io(std::time::Duration::from_secs_f64(millis / 1000.0));
}

/// Child pipes keep virtual time paced only while this context owns active children; an
/// unref'd child without other work scheduled stops the poll so the loop can exit (Node's
/// `subprocess.unref()` semantics, turbo-test#446).
fn pace_async_process_io(scope: &mut v8::PinScope, global: v8::Local<v8::Object>) -> bool {
    if !crate::async_process::has_pending_io() {
        return false;
    }
    if !call_global_bool(scope, global, "__ttAsyncProcessPreparePoll") {
        return false;
    }
    let delay = call_global_number(scope, global, "__ttNextMacroDelay");
    let millis = if delay.is_finite() && delay > 0.0 {
        delay.min(10.0)
    } else {
        0.0
    };
    crate::async_process::wait_for_io(std::time::Duration::from_secs_f64(millis / 1000.0));
    call_global_bool(scope, global, "__ttAsyncProcessPump")
}

/// Poll only live TCP handles; idle browser tests never enter the transport or timer hooks.
fn pace_tcp_io(scope: &mut v8::PinScope, global: v8::Local<v8::Object>) -> bool {
    if !crate::tcp_compat::has_pending_io() {
        return false;
    }
    if !call_global_bool(scope, global, "__ttTcpPreparePoll") {
        return false;
    }
    let delay = call_global_number(scope, global, "__ttNextMacroDelay");
    let millis = if delay.is_finite() && delay > 0.0 {
        delay.min(10.0)
    } else {
        1.0
    };
    crate::tcp_compat::wait_for_io(std::time::Duration::from_secs_f64(millis / 1000.0));
    call_global_bool(scope, global, "__ttTcpPump")
}

/// Convert the final promise state into the `run_event_loop` result: `Ok(())` on fulfilled, a
/// `rejected: …` / `still pending` message otherwise.
fn finalize_promise_state(
    scope: &mut v8::PinScope,
    promise: v8::Local<v8::Promise>,
) -> Result<(), String> {
    if promise.state() == v8::PromiseState::Fulfilled {
        return Ok(());
    }
    let reason = if promise.state() == v8::PromiseState::Rejected {
        format!(
            "rejected: {}",
            promise.result(scope).to_rust_string_lossy(scope)
        )
    } else {
        "still pending".to_string()
    };
    Err(format!("test run promise did not fulfill ({reason})"))
}

/// Per-test records (runtime.js `__testRecord`) of the run summary, for the per-testcase
/// reporters.
fn test_cases_of(scope: &mut v8::PinScope, summary: v8::Local<v8::Object>) -> Vec<TestCase> {
    let mut tests = Vec::new();
    let tkey = v8::String::new(scope, "tests").unwrap();
    if let Some(arr) = summary
        .get(scope, tkey.into())
        .and_then(|v| v8::Local::<v8::Array>::try_from(v).ok())
    {
        for i in 0..arr.length() {
            if let Some(o) = arr
                .get_index(scope, i)
                .and_then(|v| v8::Local::<v8::Object>::try_from(v).ok())
            {
                tests.push(test_case_of(scope, o));
            }
        }
    }
    tests
}

/// One runtime.js test record as a `TestCase`.
fn test_case_of<'s>(scope: &mut v8::PinScope<'s, '_>, o: v8::Local<'s, v8::Object>) -> TestCase {
    let text = |scope: &mut v8::PinScope, key: &str| -> String {
        let k = v8::String::new(scope, key).unwrap();
        o.get(scope, k.into())
            .filter(|v| !v.is_undefined() && !v.is_null())
            .map(|v| v.to_rust_string_lossy(scope))
            .unwrap_or_default()
    };
    let num = |scope: &mut v8::PinScope, key: &str| -> f64 {
        let k = v8::String::new(scope, key).unwrap();
        o.get(scope, k.into())
            .filter(|v| !v.is_undefined())
            .and_then(|v| v.number_value(scope))
            .unwrap_or(0.0)
    };
    let flag = |scope: &mut v8::PinScope, key: &str| -> bool {
        let k = v8::String::new(scope, key).unwrap();
        o.get(scope, k.into()).is_some_and(|v| v.is_true())
    };
    TestCase {
        name: text(scope, "name"),
        title: text(scope, "title"),
        ancestors: string_array(scope, o, "ancestors"),
        status: text(scope, "status"),
        duration_ms: num(scope, "duration_ms"),
        start_ms: num(scope, "start_ms"),
        message: text(scope, "message"),
        failure_messages: js_array(scope, o, "failure_messages")
            .into_iter()
            .map(|v| (!v.is_null()).then(|| v.to_rust_string_lossy(scope)))
            .collect(),
        location: location_of(scope, o),
        not_run: flag(scope, "not_run"),
        expected_fail: flag(scope, "expected_fail"),
        retry_count: num(scope, "retry_count") as u32,
        repeat_count: num(scope, "repeat_count") as u32,
        logs: pairs_of(scope, o, "logs"),
        errors: errors_of(scope, o),
        note: text(scope, "note"),
        tags: string_array(scope, o, "tags"),
        annotations: string_tuples(scope, o, "annotations")
            .into_iter()
            .map(|a| {
                let at = |i: usize| a.get(i).cloned().unwrap_or_default();
                Annotation {
                    kind: at(0),
                    message: at(1),
                    line: at(2).parse().unwrap_or(0),
                    col: at(3).parse().unwrap_or(0),
                }
            })
            .collect(),
    }
}

/// Drain already-ready finalizer work, without keeping unreferenced addon work alive on its own.
pub(crate) fn finish_native_finalizers(
    scope: &mut v8::PinScope,
    global: v8::Local<v8::Object>,
    max_turns: u32,
) -> Result<(), String> {
    if !crate::napi_host::has_pending_finalizers(scope) {
        return Ok(());
    }
    for _ in 0..max_turns {
        if !crate::napi_host::run_native_task(scope) {
            return Ok(());
        }
        drain_microtasks(scope, global);
    }
    Err("native finalizer callbacks did not settle".into())
}

/// `drive_tests` with the event-loop turn budget injected (unit tests use a tiny one).
fn drive_tests_bounded(
    scope: &mut v8::PinScope,
    global: v8::Local<v8::Object>,
    entry_abs: &Path,
    max_turns: u32,
) -> Result<TestReport, String> {
    set_test_file_globals(scope, entry_abs);
    let promise = invoke_tt_run_promise(scope)?;
    // run() returns a Promise<summary>. Drive the event loop with Node ordering:
    // drain process.nextTick + Promise microtasks to a fixpoint, then run ONE macrotask
    // (timer), and repeat. Between every macrotask the micro/nextTick queues fully drain.
    run_event_loop(scope, global, promise, max_turns)?;
    let summary = v8::Local::<v8::Object>::try_from(promise.result(scope))
        .map_err(|_| "summary not object")?;

    let get_num = |scope: &mut v8::PinScope, key: &str| -> u32 {
        let k = v8::String::new(scope, key).unwrap();
        summary
            .get(scope, k.into())
            .and_then(|v| v.number_value(scope))
            .unwrap_or(0.0) as u32
    };
    finish_native_finalizers(scope, global, max_turns)?;
    crate::unhandled::finish(scope, summary);
    let passed = get_num(scope, "passed");
    let failed = get_num(scope, "failed");

    let failures = string_array(scope, summary, "failures");
    let suites = string_array(scope, summary, "suites");
    let tests = test_cases_of(scope, summary);
    let snapshot = snapshot_of(scope, summary);
    let suite_errors = suite_errors_of(scope, summary);
    let empty_suites = string_array(scope, summary, "empty_suites");
    let logs = string_tuples(scope, summary, "logs")
        .into_iter()
        .map(|mut l| {
            l.resize(3, String::new());
            (l.remove(0), l.remove(0), l.remove(0))
        })
        .collect();
    let waited_ms = f64::from(get_num(scope, "waited_ms"));
    let file_errors = string_array(scope, summary, "file_errors");
    let unhandled_errors = string_array(scope, summary, "unhandled_errors");
    Ok(TestReport {
        passed,
        failed,
        failures,
        tests,
        suites,
        snapshot,
        setup_us: 0.0,
        suite_errors,
        empty_suites,
        logs,
        waited_ms,
        file_errors,
        unhandled_errors,
    })
}

/// Call `globalThis.__tt.run()` and return the resulting Promise.
fn invoke_tt_run_promise<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Result<v8::Local<'s, v8::Promise>, String> {
    let global = scope.get_current_context().global(scope);
    let tt_key = v8::String::new(scope, "__tt").unwrap();
    let tt = v8::Local::<v8::Object>::try_from(global.get(scope, tt_key.into()).ok_or("no __tt")?)
        .map_err(|_| "__tt not object")?;
    let run_key = v8::String::new(scope, "run").unwrap();
    let run = v8::Local::<v8::Function>::try_from(tt.get(scope, run_key.into()).ok_or("no run")?)
        .map_err(|_| "run not fn")?;
    let result = run.call(scope, tt.into(), &[]).ok_or("run() threw")?;
    v8::Local::<v8::Promise>::try_from(result).map_err(|_| "run() not promise".to_string())
}

/// The items of the array `obj[key]` (none when it is not an array).
fn js_array<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    obj: v8::Local<'s, v8::Object>,
    key: &str,
) -> Vec<v8::Local<'s, v8::Value>> {
    let k = v8::String::new(scope, key).unwrap();
    let arr = obj
        .get(scope, k.into())
        .and_then(|v| v8::Local::<v8::Array>::try_from(v).ok());
    arr.map(|a| {
        (0..a.length())
            .filter_map(|i| a.get_index(scope, i))
            .collect()
    })
    .unwrap_or_default()
}

/// The string items of the arrays in `obj[key]` (a test's `logs` pairs).
fn string_tuples<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    obj: v8::Local<'s, v8::Object>,
    key: &str,
) -> Vec<Vec<String>> {
    let mut out = Vec::new();
    for v in js_array(scope, obj, key) {
        if let Ok(item) = v8::Local::<v8::Array>::try_from(v) {
            let fields = (0..item.length())
                .map(|i| {
                    item.get_index(scope, i)
                        .map(|v| v.to_rust_string_lossy(scope))
                        .unwrap_or_default()
                })
                .collect();
            out.push(fields);
        }
    }
    out
}

/// `[a, b]` string pairs of the array `obj[key]` (a test's `logs`).
fn pairs_of<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    obj: v8::Local<'s, v8::Object>,
    key: &str,
) -> Vec<(String, String)> {
    string_tuples(scope, obj, key)
        .into_iter()
        .map(|mut p| {
            p.resize(2, String::new());
            (p.remove(0), p.remove(0))
        })
        .collect()
}

/// The `errors` of a test record or a suite error (runtime.js `__errorInfo` objects).
fn errors_of<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    obj: v8::Local<'s, v8::Object>,
) -> Vec<crate::failure::ErrorInfo> {
    let mut out = Vec::new();
    for v in js_array(scope, obj, "errors") {
        if let Ok(o) = v8::Local::<v8::Object>::try_from(v) {
            out.push(error_info_of(scope, o));
        }
    }
    out
}

/// An `__errorInfo` object as an [`ErrorInfo`](crate::failure::ErrorInfo): its stack's frames
/// in the test file are mapped back to the original source (location.rs).
fn error_info_of<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    o: v8::Local<'s, v8::Object>,
) -> crate::failure::ErrorInfo {
    let text = |key: &str| {
        let k = v8::String::new(scope, key).unwrap();
        o.get(scope, k.into())
            .filter(|v| !v.is_undefined() && !v.is_null())
            .map(|v| v.to_rust_string_lossy(scope))
            .unwrap_or_default()
    };
    let (name, message, diff, stack) = (text("name"), text("message"), text("diff"), text("stack"));
    let flag = |scope: &mut v8::PinScope<'s, '_>, key: &str| {
        let k = v8::String::new(scope, key).unwrap();
        o.get(scope, k.into()).is_some_and(|v| v.is_true())
    };
    let (no_name, no_message) = (flag(scope, "no_name"), flag(scope, "no_message"));
    let optional = |scope: &mut v8::PinScope<'s, '_>, key: &str| {
        let k = v8::String::new(scope, key).unwrap();
        o.get(scope, k.into())
            .filter(|v| v.is_string())
            .map(|v| v.to_rust_string_lossy(scope))
    };
    let (inspected, properties) = (optional(scope, "inspected"), optional(scope, "properties"));
    let (actual, expected) = (optional(scope, "actual"), optional(scope, "expected"));
    let show_diff = flag(scope, "show_diff");
    let frames = crate::failure::parse_stack(&stack)
        .into_iter()
        .map(|mut f| {
            let script = f.file.to_string_lossy().into_owned();
            if let Some((line, col)) =
                crate::location::resolve_frame(&script, f.line as usize, f.col as usize)
            {
                (f.line, f.col) = (line, col);
            }
            f
        })
        .collect();
    let k = v8::String::new(scope, "cause").unwrap();
    let cause = o
        .get(scope, k.into())
        .and_then(|v| v8::Local::<v8::Object>::try_from(v).ok())
        .map(|c| Box::new(error_info_of(scope, c)));
    let k = v8::String::new(scope, "rollup").unwrap();
    let rollup = o
        .get(scope, k.into())
        .and_then(|v| v8::Local::<v8::Object>::try_from(v).ok())
        .map(|r| {
            let text = |key: &str| {
                let k = v8::String::new(scope, key).unwrap();
                r.get(scope, k.into())
                    .map(|v| v.to_rust_string_lossy(scope))
                    .unwrap_or_default()
            };
            crate::failure::RollupDetails {
                plugin: text("plugin"),
                id: text("id"),
                loc: text("loc"),
                frame: text("frame"),
            }
        });
    crate::failure::ErrorInfo {
        name,
        message,
        no_name,
        no_message,
        inspected,
        properties,
        diff,
        frames,
        cause,
        source: None,
        rollup,
        show_diff,
        actual,
        expected,
    }
}

/// The run summary's `suite_errors` (runtime.js `runSuite`; unfilled slots are suites that did
/// not fail).
fn suite_errors_of<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    summary: v8::Local<'s, v8::Object>,
) -> Vec<SuiteError> {
    let mut out = Vec::new();
    for v in js_array(scope, summary, "suite_errors") {
        if let Ok(o) = v8::Local::<v8::Object>::try_from(v) {
            let k = v8::String::new(scope, "name").unwrap();
            let name = o
                .get(scope, k.into())
                .map(|v| v.to_rust_string_lossy(scope))
                .unwrap_or_default();
            let k = v8::String::new(scope, "duration_ms").unwrap();
            let duration_ms = o
                .get(scope, k.into())
                .and_then(|v| v.number_value(scope))
                .unwrap_or(0.0);
            out.push(SuiteError {
                name,
                duration_ms,
                errors: errors_of(scope, o),
            });
        }
    }
    out
}

thread_local! {
    /// The error the running file failed to load with (its entry, instantiation or evaluation),
    /// for junit's synthetic test case (turbo-test#81).
    static LOAD_ERROR: RefCell<Option<crate::failure::ErrorInfo>> = const { RefCell::new(None) };
}

/// Record the exception `exc` a file's load failed with (runtime.js `__ttErrorInfo` gives its
/// name, message, diff and stack).
fn note_load_error(scope: &mut v8::PinScope, exc: Option<v8::Local<v8::Value>>) {
    let Some(exc) = exc else {
        return;
    };
    let global = scope.get_current_context().global(scope);
    let info = v8::String::new(scope, "__ttErrorInfo")
        .and_then(|k| global.get(scope, k.into()))
        .and_then(|f| v8::Local::<v8::Function>::try_from(f).ok())
        .and_then(|f| {
            let undefined = v8::undefined(scope).into();
            f.call(scope, undefined, &[exc])
        })
        .and_then(|v| v8::Local::<v8::Object>::try_from(v).ok());
    if let Some(info) = info {
        let mut info = error_info_of(scope, info);
        // A module that failed to compile has no frame to show: vitest fails the import before
        // the importer runs (its stack is the loader's own), where the module runner's require()
        // of the module leaves the importer's frame (turbo-test#99).
        let compile = COMPILE_EXC.with(|c| c.borrow_mut().take());
        if let Some((c, module)) = compile {
            if v8::Local::new(scope, &c).strict_equals(exc) {
                info.frames.clear();
                info.source = Some(module);
            }
        }
        LOAD_ERROR.with(|e| *e.borrow_mut() = Some(info));
    }
}

/// The error the last file run on this thread failed to load with, if any.
pub fn take_load_error() -> Option<crate::failure::ErrorInfo> {
    LOAD_ERROR.with(|e| e.borrow_mut().take())
}

/// The run summary's `snapshot` counts (runtime.js `__snapFinish`), when the file has any.
fn snapshot_of<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    summary: v8::Local<'s, v8::Object>,
) -> Option<SnapshotResult> {
    let k = v8::String::new(scope, "snapshot").unwrap();
    let o = summary
        .get(scope, k.into())
        .and_then(|v| v8::Local::<v8::Object>::try_from(v).ok())?;
    let num = |key: &str| {
        let k = v8::String::new(scope, key).unwrap();
        o.get(scope, k.into())
            .and_then(|v| v.uint32_value(scope))
            .unwrap_or(0)
    };
    let (added, matched, unmatched, updated, unchecked) = (
        num("added"),
        num("matched"),
        num("unmatched"),
        num("updated"),
        num("unchecked"),
    );
    let k = v8::String::new(scope, "file_deleted").unwrap();
    let file_deleted = o
        .get(scope, k.into())
        .is_some_and(|v| v.boolean_value(scope));
    Some(SnapshotResult {
        added,
        matched,
        unmatched,
        updated,
        unchecked,
        unchecked_keys: string_array(scope, o, "unchecked_keys"),
        file_deleted,
    })
}

/// A test record's `location` (`[line, column]`), when it has one.
fn location_of<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    obj: v8::Local<'s, v8::Object>,
) -> Option<(u32, u32)> {
    let k = v8::String::new(scope, "location").unwrap();
    let arr = obj
        .get(scope, k.into())
        .and_then(|v| v8::Local::<v8::Array>::try_from(v).ok())?;
    let at = |i: u32| {
        arr.get_index(scope, i)
            .and_then(|v| v.uint32_value(scope))
            .unwrap_or(0)
    };
    Some((at(0), at(1)))
}

/// The array `obj[key]` as strings (empty when it is not an array).
fn string_array<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    obj: v8::Local<'s, v8::Object>,
    key: &str,
) -> Vec<String> {
    let k = v8::String::new(scope, key).unwrap();
    obj.get(scope, k.into())
        .and_then(|v| v8::Local::<v8::Array>::try_from(v).ok())
        .map(|arr| {
            (0..arr.length())
                .filter_map(|i| arr.get_index(scope, i))
                .map(|v| v.to_rust_string_lossy(scope))
                .collect()
        })
        .unwrap_or_default()
}

/// Call a no-arg global JS function and coerce its result to bool.
/// Call the global function `name` with no arguments: its number result (-1 when it is
/// missing, throws or returns no number).
fn call_global_number(scope: &mut v8::PinScope, global: v8::Local<v8::Object>, name: &str) -> f64 {
    let key = v8::String::new(scope, name).unwrap();
    let recv = v8::undefined(scope).into();
    global
        .get(scope, key.into())
        .and_then(|v| v8::Local::<v8::Function>::try_from(v).ok())
        .and_then(|f| f.call(scope, recv, &[]))
        .and_then(|v| v.number_value(scope))
        .unwrap_or(-1.0)
}

fn call_global_bool(scope: &mut v8::PinScope, global: v8::Local<v8::Object>, name: &str) -> bool {
    let key = v8::String::new(scope, name).unwrap();
    let Some(f) = global
        .get(scope, key.into())
        .and_then(|v| v8::Local::<v8::Function>::try_from(v).ok())
    else {
        return false;
    };
    let recv = v8::undefined(scope).into();
    match f.call(scope, recv, &[]) {
        Some(v) => v.boolean_value(scope),
        None => false,
    }
}

/// Panic recovery: after a caught panic the isolate is gone but its Global handles still
/// sit in the thread-local registry; dropping them would panic again ("disposed Isolate").
/// Replace the registry with a fresh one and LEAK the old handles (small, process-scoped).
pub fn forget_registry() {
    REGISTRY.with(|r| {
        let old = std::mem::take(&mut *r.borrow_mut());
        std::mem::forget(old);
    });
    // A panic may have left the reused isolate/context in a bad state — drop them so the next
    // file in this worker reinitializes from a fresh snapshot (correctness over cache reuse).
    REUSE_CTX.with(|c| {
        if let Some(g) = c.borrow_mut().take() {
            std::mem::forget(g);
        }
    });
    REUSE_ISO.with(|i| {
        if let Some(iso) = i.borrow_mut().take() {
            std::mem::forget(iso);
        }
    });
    DOM_INSTALLED.with(|d| d.set(false));
    SETUP_MOCKS.with(|s| s.borrow_mut().clear());
    SETUP_MOCK_SNAPSHOT.with(|s| s.borrow_mut().clear());
    REUSE_SETUP_ERROR.with(|e| e.borrow_mut().take());
}

fn clear_registry() {
    REGISTRY.with(|r| {
        let mut reg = r.borrow_mut();
        reg.esm_by_path.clear();
        reg.cjs_synth_by_path.clear();
        reg.cjs_exports.clear();
        reg.cjs_lazy.clear();
        reg.real_exports.clear();
        reg.real_esm.clear();
        reg.cjs_export_names.clear();
        reg.path_by_hash.clear();
        reg.variant_by_hash.clear();
        reg.mocks.clear();
        reg.extra_exports.clear();
        reg.loading.clear();
        reg.propagated_cjs_errors.clear();
        reg.lazy_stub_ns.clear();
        reg.import_edges.clear();
    });
}

static BACKGROUND_JIT_WANTED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

fn background_jit_policy(jobs: usize, cores: usize, override_value: Option<&str>) -> bool {
    match override_value {
        Some(value) => value == "1",
        None => jobs > 0 && cores >= 8 && jobs <= cores / 2,
    }
}

/// Reserve background compilation for runs that leave CPU headroom. Full-core worker pools
/// keep compilation on the owning worker to avoid competing for already occupied cores.
pub fn plan_worker_parallelism(jobs: usize) {
    GLOBAL_WORKERS.store(jobs, std::sync::atomic::Ordering::Relaxed);
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let override_value = std::env::var("TURBO_BACKGROUND_JIT").ok();
    BACKGROUND_JIT_WANTED.store(
        background_jit_policy(jobs, cores, override_value.as_deref()),
        std::sync::atomic::Ordering::Relaxed,
    );
}

/// The V8 flags a run applies: `TURBO_V8_FLAGS` when set (empty: none), else the defaults.
/// GC stays on the owning worker; spare cores can compile optimized code in the background.
/// `--min-semi-space-size=32`: a 32 MB young generation from the start, so a test file's mostly
/// short-lived objects (React trees, DOM nodes, matcher diffs) take fewer scavenges: 3-8% less
/// wall and 5-7% less CPU on the four reference projects (ui-design-components 8%, payroll 5%),
/// identical results, peak memory within about 0.3 GB.
/// `--max-semi-space-size=128`: raise the young-generation CEILING (not the start size) from
/// V8's default so a heavy test's working set stays scavengeable without promoting into the
/// old generation. ui-design-components measured a ~15% wall-time improvement on this change
/// alone; payroll was ambiguous (within noise). Peak RSS unchanged on quieter projects (the
/// young gen only grows when it needs to).
/// Explicit heap limits let V8 size the young generation within the requested heap.
fn v8_flags(env: Option<&str>, heap_limited: bool, background_jit: bool) -> String {
    if let Some(flags) = env {
        return flags.to_string();
    }
    // Bound ordinary inlining work; keep V8's separate small-function budget unchanged.
    let threading = if background_jit {
        "--single-threaded-gc --concurrent-maglev-max-threads=1 --concurrent-turbofan-max-threads=1 --concurrent-recompilation-queue-length=2 --max-inlined-bytecode-size-cumulative=460"
    } else {
        "--single-threaded"
    };
    if heap_limited {
        threading.to_string()
    } else {
        format!("{threading} --min-semi-space-size=32 --max-semi-space-size=128")
    }
}

/// This run's V8 flags ([`v8_flags`] of `TURBO_V8_FLAGS`).
fn run_v8_flags() -> String {
    v8_flags(
        std::env::var("TURBO_V8_FLAGS").ok().as_deref(),
        crate::heap_guard::max_heap_bytes().is_some(),
        BACKGROUND_JIT_WANTED.load(std::sync::atomic::Ordering::Relaxed),
    )
}

/// Initialize V8 once for the process.
pub fn init_v8() {
    use std::sync::Once;
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        // V8 flags for an isolate per worker ([`v8_flags`]): overridable via TURBO_V8_FLAGS
        // (an empty value runs none) so the set is A/B-testable without a rebuild.
        let flags = run_v8_flags();
        if !flags.trim().is_empty() {
            v8::V8::set_flags_from_string(&flags);
        }
        let platform = v8::new_default_platform(0, false).make_shared();
        v8::V8::initialize_platform(platform);
        v8::V8::initialize();
        // Build the framework snapshot once up front (not lazily on the first file),
        // so per-file setup timing reflects steady state, not the one-time build.
        let _ = framework_snapshot();
    });
}

#[cfg(test)]
mod env_pragma_tests {
    use super::file_env_pragma;

    #[test]
    fn parses_node_pragma() {
        assert_eq!(
            file_env_pragma("// @vitest-environment node\nimport x;").as_deref(),
            Some("node")
        );
    }

    #[test]
    fn parses_colon_and_jsdom() {
        assert_eq!(
            file_env_pragma("/* @vitest-environment: jsdom */").as_deref(),
            Some("jsdom")
        );
        assert_eq!(
            file_env_pragma("// @vitest-environment   happy-dom").as_deref(),
            Some("happy-dom")
        );
    }

    #[test]
    fn case_insensitive_value() {
        assert_eq!(
            file_env_pragma("// @vitest-environment Node").as_deref(),
            Some("node")
        );
    }

    #[test]
    fn none_when_absent() {
        assert_eq!(file_env_pragma("import { it } from 'vitest';"), None);
    }
}

// Unit tests for the runner's helpers, split by source region (kept in their own files so
// they are rustfmt-clean without reformatting this file).
#[cfg(all(test, unix))]
#[path = "runner_tests_a.rs"]
mod tests_a;
#[cfg(all(test, unix))]
#[path = "runner_tests_b.rs"]
mod tests_b;
#[cfg(all(test, unix))]
#[path = "runner_tests_jest.rs"]
mod tests_jest;

#[cfg(test)]
#[path = "legacy_addon_selection_tests.rs"]
mod legacy_selection_tests;
