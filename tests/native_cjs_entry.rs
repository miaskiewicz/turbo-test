//! Jest node projects load a CommonJS test file through the module runner's CJS path, with the
//! native oxc emitter when the project has no esbuild (turbo-test#316). That path must keep Node's
//! CommonJS and ES module semantics: wrapper parameters a module re-declares, imports named like
//! them, and ES modules by package `type` that have no `import` / `export`.
#![cfg(unix)]

mod common;
use common::{json_report, turbo_test, Project};

fn jest_node(name: &str, esbuild: bool, pkg: &str) -> Project {
    let p = Project::new(&format!("{name}-{esbuild}"));
    if esbuild {
        p.with_esbuild();
    }
    p.file("package.json", pkg);
    p.file(
        "jest.config.cjs",
        "module.exports = { testEnvironment: 'node' };\n",
    );
    p
}

fn assert_passes(p: &Project, files: &[&str], tests: u64) {
    let mut args = vec!["--reporter", "json"];
    args.extend_from_slice(files);
    let r = turbo_test(&p.dir, &args, &[]);
    let j = json_report(&r);
    assert_eq!(
        (j["numPassedTests"].as_u64(), j["numFailedTests"].as_u64()),
        (Some(tests), Some(0)),
        "{}",
        r.all()
    );
}

#[test]
fn modules_redeclaring_wrapper_params_keep_node_semantics() {
    for esbuild in [false, true] {
        let p = jest_node("ncjs-wrapper", esbuild, r#"{ "name": "ncjs" }"#);
        // the UMD idiom: `var exports` re-declares the parameter and keeps its value
        p.file("umd.js", "var exports = exports || {};\nexports.a = 1;\n");
        p.file(
            "dir.js",
            "var __dirname;\nmodule.exports = typeof __dirname;\n",
        );
        p.file("m6.mjs", "export default () => 'imported';\n");
        p.file(
            "imp.mjs",
            "import require from './m6.mjs';\nexport const r = require();\n",
        );
        p.file(
            "own.mjs",
            "export const require = (s) => 'own ' + s;\nclass exports {}\nfunction module() { return 'fn'; }\n\
             const _require = 'taken';\nexport { module, exports as ex, _require };\n",
        );
        p.file(
            "a.test.js",
            r#"var __filename;
test('var exports keeps the wrapper object', () => expect(require('./umd').a).toBe(1));
test('var __dirname / __filename keep their values', () => {
  expect(require('./dir')).toBe('string');
  expect(typeof __filename).toBe('string');
});
test('an import named require', () => expect(require('./imp.mjs').r).toBe('imported'));
test('exported bindings named like wrapper params are the module\'s own', () => {
  const m = require('./own.mjs');
  expect(m.require('x')).toBe('own x');
  expect(m.module()).toBe('fn');
  expect(typeof m.ex).toBe('function');
  expect(m._require).toBe('taken');
});
"#,
        );
        assert_passes(&p, &["a.test.js"], 4);
    }
}

/// ES modules are strict (Node, vitest, babel-jest / ts-jest): through esbuild's or the native
/// emitter's CJS output too, which carry no "use strict" of their own. A CommonJS file is not.
#[test]
fn es_modules_run_strict_on_every_load_path() {
    for esbuild in [false, true] {
        let p = jest_node(
            "ncjs-strict",
            esbuild,
            r#"{ "name": "ncjs", "type": "module" }"#,
        );
        p.file(
            "s.test.js",
            r#"const self = this;
test('an ES module by package type is strict', () => {
  expect(() => { undeclaredGlobal = 1; }).toThrow(ReferenceError);
  expect(self).toBe(undefined);
});
"#,
        );
        p.file(
            "dep.mjs",
            "export const sloppyWrite = () => { undeclaredInDep = 1; };\n",
        );
        p.file(
            "legacy.cjs",
            "exports.sloppyWrite = () => { undeclaredInCjs = 1; return globalThis.undeclaredInCjs; };\n",
        );
        p.file(
            "c.test.cjs",
            r#"test('an imported ES module is strict, a CommonJS file is not', () => {
  expect(() => require('./dep.mjs').sloppyWrite()).toThrow(ReferenceError);
  expect(require('./legacy.cjs').sloppyWrite()).toBe(1);
});
"#,
        );
        assert_passes(&p, &["s.test.js", "c.test.cjs"], 2);
    }
}

#[test]
fn a_vitest_test_file_with_imports_is_strict_through_esbuild() {
    let p = Project::new("ncjs-vitest-strict");
    p.with_esbuild();
    p.file("package.json", r#"{ "name": "ncjs-vitest" }"#);
    p.file("vitest.config.ts", "export default { test: {} };\n");
    p.file(
        "lib.ts",
        "export const write = () => { (undeclaredLib as any) = 1; };\n",
    );
    p.file(
        "a.test.ts",
        r#"import { write } from './lib';
test('test file and app module are strict', () => {
  expect(() => { (undeclaredTest as any) = 1; }).toThrow(ReferenceError);
  expect(write).toThrow(ReferenceError);
});
"#,
    );
    assert_passes(&p, &["a.test.ts"], 1);
}

/// `import * as mod; mod.fn = jest.fn()` — common in jest suites — works as under babel-jest /
/// ts-jest (whose exports are writable): the namespace and every importer read the new value,
/// the module's own references keep the original. Vitest's namespaces stay read-only (a
/// TypeError, as vitest throws).
#[test]
fn namespace_export_assignment_follows_the_test_runner() {
    for jest in [true, false] {
        let p = Project::new(&format!("ncjs-ns-assign-{jest}"));
        p.with_esbuild();
        p.file("package.json", r#"{ "name": "ncjs-ns" }"#);
        if jest {
            p.file(
                "jest.config.js",
                "module.exports = { testEnvironment: 'node' };\n",
            );
        } else {
            p.file("vitest.config.js", "export default { test: {} };\n");
        }
        p.file(
            "mod.ts",
            "export const fn = () => 'real';\nexport const callFn = () => fn();\n",
        );
        p.file(
            "via.ts",
            "import { fn } from './mod';\nexport const viaImport = () => fn();\n",
        );
        let body = if jest {
            "mod.fn = jest.fn(() => 'mocked');\n  expect(mod.fn()).toBe('mocked');\n  expect(viaImport()).toBe('mocked');\n  expect(mod.callFn()).toBe('real');"
        } else {
            "expect(() => { (mod as any).fn = () => 'x'; }).toThrow(TypeError);\n  expect(mod.fn()).toBe('real');"
        };
        p.file(
            "a.test.ts",
            &format!(
                "import * as mod from './mod';\nimport {{ viaImport }} from './via';\ntest('ns', () => {{\n  {body}\n}});\n"
            ),
        );
        assert_passes(&p, &["a.test.ts"], 1);
    }
}

#[test]
fn explicit_commonjs_vitest_entries_work_without_node_modules_or_esbuild() {
    for extension in ["cjs", "cts"] {
        let p = Project::new(&format!("native-vitest-commonjs-{extension}"));
        p.file("package.json", r#"{"type":"module"}"#);
        p.file(
            "vitest.config.mjs",
            "export default {test:{environment:'node',globals:true}};",
        );
        p.file("answer.cjs", "module.exports = 42;");
        let entry = format!("nested/entry.test.{extension}");
        p.file(
            &entry,
            r#"
const path = require('node:path');
test('CommonJS entry keeps its require and wrapper bindings', () => {
 expect(require('../answer.cjs')).toBe(42);
 expect(path.basename(__filename)).toMatch(/^entry\.test\.c[jt]s$/);
 expect(path.basename(__dirname)).toBe('nested');
 expect(typeof module.exports).toBe('object');
});
"#,
        );
        assert!(!p.path("node_modules").exists());
        assert_passes(&p, &[&entry], 1);
    }
}

#[test]
fn no_esbuild_vitest_es_modules_keep_top_level_await() {
    for extension in ["js", "mjs"] {
        let p = Project::new(&format!("native-vitest-esm-tla-{extension}"));
        p.file("package.json", r#"{"type":"module"}"#);
        p.file(
            "vitest.config.mjs",
            "export default {test:{environment:'node',globals:true}};",
        );
        let entry = format!("entry.test.{extension}");
        p.file(&entry, "const answer = await Promise.resolve(42); test('ESM top-level await', () => expect(answer).toBe(42));");
        assert_passes(&p, &[&entry], 1);
    }
}
