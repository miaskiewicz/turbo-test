//! Native package bundler (P2b) — the Rust replacement for `esbuild --bundle --format=cjs
//! --packages=external` on a node_modules entry (`runner.rs::esbuild_bundle_dep_cjs`).
//!
//! Why bundle at all (vs the per-file path used for app code): a package's OWN relative files form
//! a graph with circular imports + init ordering that per-file `require` can't reproduce (the P2b
//! naive attempt broke MUI/emotion). esbuild solves it by bundling each package with lazy init
//! wrappers. We do the same:
//!
//!   - collect the package's transitive RELATIVE import graph (bare imports stay external → one
//!     shared instance via the require cache, exactly like `--packages=external`);
//!   - transform each module ESM→CJS via `esm_cjs::transform_to_parts`, rewriting relative
//!     imports/`require`s to `require_<id>()` calls into the other bundled modules;
//!   - wrap each module in `__commonJS((exports, module, <helpers>) => { ... })` — lazy, run-once
//!     (the helpers are parameters so the module's own `var __export` cannot shadow them,
//!     turbo-test#230). Because each
//!     module sets `module.exports = __toCommonJS(__tt_exports)` EARLY (live getters), a re-entrant
//!     `require_<id>()` during a cycle sees the partially-filled live exports object. This is
//!     esbuild's circular-safety mechanism, reusing our proven per-file emit verbatim inside the
//!     closure.
//!   - non-JS asset imports (`.css`, `.svg`, …) are stubbed (esbuild's `--loader:.css=empty` etc.).
//!
//! Returns `None` (→ caller falls back to the esbuild bundle) on any resolve/parse failure or an
//! oversized graph.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use oxc_allocator::Allocator;
use oxc_ast::ast::*;
use oxc_ast_visit::{walk, Visit};
use oxc_parser::Parser;
use oxc_span::SourceType;

use crate::esm_cjs::{self, LowerCtx, SourceRef};

/// Hard cap on bundled modules — a runaway graph bails to esbuild rather than ballooning.
const MAX_MODULES: usize = 4000;

const ASSET_EMPTY: [&str; 5] = ["css", "scss", "sass", "less", "styl"];
const ASSET_STRING: [&str; 6] = ["svg", "png", "jpg", "jpeg", "gif", "webp"];

fn is_relative(spec: &str) -> bool {
    // bare `.` / `..` (a directory re-export, e.g. NestJS `dist/utils/x.js` doing `require("..")`
    // to reach its own package's `dist/index.js`) are relative too. Without this they were treated
    // as bare externals, left as a runtime `require("..")`, and resolved against the bundle's
    // recorded src dir (the package root) → "cannot resolve ..". Inlining them keeps the per-file
    // directory context so the relative resolve is correct.
    spec.starts_with("./") || spec.starts_with("../") || spec == "." || spec == ".."
}

fn asset_stub(path: &Path) -> Option<&'static str> {
    let ext = path.extension().and_then(|e| e.to_str())?;
    if ASSET_EMPTY.contains(&ext) {
        Some("module.exports = {};")
    } else if ASSET_STRING.contains(&ext) {
        Some("module.exports = \"\";")
    } else {
        None
    }
}

/// Resolver for relative specifiers within a package (extension + index resolution). Bare imports
/// are never passed here (they stay external).
fn make_resolver() -> oxc_resolver::Resolver {
    let strs = |xs: &[&str]| xs.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    oxc_resolver::Resolver::new(oxc_resolver::ResolveOptions {
        extensions: strs(&[
            ".js", ".mjs", ".cjs", ".jsx", ".ts", ".tsx", ".json", ".node",
        ]),
        main_fields: strs(&["module", "browser", "main"]),
        condition_names: strs(&[
            "development",
            "import",
            "module",
            "browser",
            "default",
            "require",
        ]),
        ..Default::default()
    })
}

/// Resolve a relative specifier from `importer`'s directory to an absolute file path.
fn resolve_rel(resolver: &oxc_resolver::Resolver, importer: &Path, spec: &str) -> Option<PathBuf> {
    let dir = importer.parent()?;
    resolver.resolve(dir, spec).ok().map(|r| r.full_path())
}

/// Collect static relative specifiers from a module's (TS-stripped) JS: import/export-from/`export
/// *` sources + `require("…")` literals. Dynamic `import()` is intentionally excluded (not walked:
/// left to a runtime require, unless its target is bundled via a static edge anyway).
struct SpecCollector {
    specs: Vec<String>,
}

impl<'a> Visit<'a> for SpecCollector {
    fn visit_import_declaration(&mut self, it: &ImportDeclaration<'a>) {
        self.specs.push(it.source.value.to_string());
        walk::walk_import_declaration(self, it);
    }
    fn visit_export_named_declaration(&mut self, it: &ExportNamedDeclaration<'a>) {
        if let Some(src) = &it.source {
            self.specs.push(src.value.to_string());
        }
        walk::walk_export_named_declaration(self, it);
    }
    fn visit_export_all_declaration(&mut self, it: &ExportAllDeclaration<'a>) {
        self.specs.push(it.source.value.to_string());
        walk::walk_export_all_declaration(self, it);
    }
    fn visit_call_expression(&mut self, it: &CallExpression<'a>) {
        if it.arguments.len() == 1 {
            if let Expression::Identifier(callee) = &it.callee {
                if callee.name == "require" {
                    if let Some(Argument::StringLiteral(s)) = it.arguments.first() {
                        self.specs.push(s.value.to_string());
                    }
                }
            }
        }
        walk::walk_call_expression(self, it);
    }
}

fn collect_relative_specs(js: &str) -> Vec<String> {
    let alloc = Allocator::default();
    let parsed = Parser::new(&alloc, js, SourceType::mjs()).parse();
    let mut c = SpecCollector { specs: Vec::new() };
    c.visit_program(&parsed.program);
    c.specs.into_iter().filter(|s| is_relative(s)).collect()
}

enum Module {
    /// stub body for an asset module.
    Stub(&'static str),
    Js {
        /// the (TS-stripped) JS.
        js: String,
        /// relative-import specifier → resolved absolute path (→ bundled-module id in pass 2).
        edges: HashMap<String, PathBuf>,
    },
}

/// A module's JavaScript (transformed when it needs it).
fn module_js(p: &Path) -> Option<String> {
    let raw = std::fs::read_to_string(p).ok()?;
    if p.extension().is_some_and(|ext| ext == "json") {
        let raw = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
        let _: serde_json::Value = serde_json::from_str(raw).ok()?;
        return Some(format!(
            "module.exports = globalThis.__ttJSONParse({});",
            serde_json::to_string(&raw).ok()?
        ));
    }
    if crate::transform::needs_transform(p) {
        crate::transform::transform(p, &raw).ok()
    } else {
        Some(raw)
    }
}

/// A walked module's text for its `__commonJS` wrapper and the lexical helpers it takes; `path`
/// is its file, `id_of` every walked module's id.
fn module_text(
    module: &Module,
    path: &Path,
    id_of: &HashMap<PathBuf, usize>,
) -> Option<(String, Vec<&'static str>)> {
    let (js, edges) = match module {
        Module::Stub(stub) => return Some((stub.to_string(), Vec::new())),
        Module::Js { js, edges } => (js, edges),
    };
    // relative spec → bundled module (require_<id>()); everything else external.
    let resolve = |spec: &str| -> SourceRef {
        if let Some(abs) = edges.get(spec) {
            if let Some(&tid) = id_of.get(abs) {
                return SourceRef::BundledCjs {
                    id: format!("m{tid}"),
                };
            }
        }
        SourceRef::External
    };
    let ctx = LowerCtx {
        ts_commonjs_no_interop: false,
        exports_obj: "__tt_exports".to_string(),
        resolve: Some(&resolve),
        // the bundle runs in the entry's wrapper: each module names its own path
        module_path: Some(path.to_string_lossy().into_owned()),
    };
    let parts = esm_cjs::transform_to_parts(js, &ctx)?;
    let lexical = parts.lexical_helpers.clone();
    let text = if parts.has_module_syntax {
        esm_cjs::assemble_module(
            &parts.requires,
            &parts.re_exports,
            &parts.exports,
            &parts.body_code,
        )
    } else {
        parts.body_code
    };
    Some((text, lexical))
}

/// Bundle a node_modules package starting at `entry`. `None` → fall back to the esbuild bundle.
pub fn bundle(entry: &Path) -> Option<String> {
    bundle_capped(entry, MAX_MODULES)
}

/// `bundle` with the module cap injected (`MAX_MODULES` in production).
fn bundle_capped(entry: &Path, max_modules: usize) -> Option<String> {
    let entry = crate::canon::canonicalize(entry).ok()?;
    let resolver = make_resolver();

    let mut order: Vec<PathBuf> = Vec::new();
    let mut id_of: HashMap<PathBuf, usize> = HashMap::new();
    let mut modules: Vec<Module> = Vec::new();

    // BFS the relative import graph. Store each module's JS + its spec→path edges; ids resolve in
    // pass 2 (targets may not be assigned an id until later in the walk).
    let mut queue: Vec<PathBuf> = vec![entry.clone()];
    while let Some(p) = queue.pop() {
        if id_of.contains_key(&p) {
            continue;
        }
        if order.len() >= max_modules {
            return None;
        }
        visit_module(
            &resolver,
            p,
            &mut order,
            &mut id_of,
            &mut modules,
            &mut queue,
        )?;
    }

    assemble_bundle(&modules, &order, &id_of)
}

/// Pass 2: transform + wrap each module, then emit the entry-module call.
fn assemble_bundle(
    modules: &[Module],
    order: &[PathBuf],
    id_of: &HashMap<PathBuf, usize>,
) -> Option<String> {
    let mut out = String::from(esm_cjs::PREAMBLE);
    for (idx, module) in modules.iter().enumerate() {
        let (module_text, lexical) = module_text(module, &order[idx], id_of)?;
        let params = helper_params(&lexical);
        let init = format!("__commonJS((exports, module, {params}) => {{\n{module_text}\n}})");
        out.push_str(&format!(
            "var require_m{idx} = {};\n",
            registered(idx, &order[idx], init)
        ));
    }
    // the entry is the first module walked, so its id is always 0.
    out.push_str("module.exports = require_m0();\n");
    Some(out)
}

/// turbo-test#316: a sub-module's lazy init goes through `__ttRegBundled(path, init)` (native),
/// which hands back the instance a `require('pkg/subpath')` already loaded, else registers `init`
/// under the file's path (run on its first require, from here or outside) — one instance either
/// way. The entry (id 0) is the package's own load.
fn registered(idx: usize, path: &Path, init: String) -> String {
    if idx == 0 {
        return init;
    }
    let escaped = path
        .to_string_lossy()
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    format!("__ttRegBundled(\"{escaped}\", {init})")
}

/// Record one module (stub or JS) into the walk; push each unseen edge onto the queue.
fn visit_module(
    resolver: &oxc_resolver::Resolver,
    p: PathBuf,
    order: &mut Vec<PathBuf>,
    id_of: &mut HashMap<PathBuf, usize>,
    modules: &mut Vec<Module>,
    queue: &mut Vec<PathBuf>,
) -> Option<()> {
    id_of.insert(p.clone(), order.len());
    order.push(p.clone());

    if let Some(stub) = asset_stub(&p) {
        modules.push(Module::Stub(stub));
        return Some(());
    }

    let js = module_js(&p)?;
    let edges = collect_edges(resolver, &p, &js, id_of, queue);
    modules.push(Module::Js { js, edges });
    Some(())
}

/// Resolve each relative spec in `js` against `from`; queue newly seen targets.
fn collect_edges(
    resolver: &oxc_resolver::Resolver,
    from: &Path,
    js: &str,
    id_of: &HashMap<PathBuf, usize>,
    queue: &mut Vec<PathBuf>,
) -> HashMap<String, PathBuf> {
    let mut edges = HashMap::new();
    for spec in collect_relative_specs(js) {
        if let Some(abs) = resolve_rel(resolver, from, &spec) {
            if !id_of.contains_key(&abs) {
                queue.push(abs.clone());
            }
            edges.insert(spec, abs);
        }
        // an unresolvable relative spec stays `External` (runtime require) — rare; harness gates.
    }
    edges
}

/// A module closure's helper parameters, after `exports, module`: each of
/// [`esm_cjs::BUNDLE_HELPERS`] by its own name (so the module's `var` of that name cannot shadow
/// it, turbo-test#230), or a placeholder where the module declares the name lexically itself.
fn helper_params(lexical: &[&str]) -> String {
    esm_cjs::BUNDLE_HELPERS
        .iter()
        .enumerate()
        .map(|(i, name)| {
            if lexical.contains(name) {
                format!("__tt_helper{i}")
            } else {
                (*name).to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(all(test, unix))]
#[path = "bundler_tests.rs"]
mod tests;
