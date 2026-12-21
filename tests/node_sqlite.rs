//! `node:sqlite` (Node 22 LTS API) end to end: the real binary runs a CJS fixture that also
//! passes under `node --test`, and an ESM one. Booleans and ArrayBuffer parameters bind from
//! Node 24.21 (`--node-features 24`), `undefined` from Node 26.10 (`--node-features 26`,
//! turbo-test#453); `sqlite` without the `node:` scheme is not a builtin.
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

fn project(name: &str) -> Project {
    let p = Project::new(name);
    p.with_esbuild();
    p.file("package.json", &format!(r#"{{"name":"{name}"}}"#));
    p.file("jest.config.js", "module.exports={testEnvironment:'node'};");
    p
}

fn passed(run: &common::Run, count: u64) {
    let report = json_report(run);
    assert_eq!(report["numPassedTests"], count, "{}", run.all());
    assert_eq!(report["numFailedTests"], 0, "{}", run.all());
}

#[test]
fn a_cjs_file_uses_the_whole_api() {
    let p = project("sqlite-cjs");
    p.file(
        "sqlite.test.cjs",
        include_str!("data/node-sqlite/sqlite.cjs"),
    );
    let run = turbo_test(&p.dir, &["--reporter", "json"], &[]);
    passed(&run, 14);
}

#[test]
fn an_esm_file_imports_default_named_and_namespace() {
    let p = project("sqlite-esm");
    p.file(
        "sqlite.test.mjs",
        include_str!("data/node-sqlite/sqlite.mjs"),
    );
    let run = turbo_test(&p.dir, &["--reporter", "json"], &[]);
    passed(&run, 2);
}

#[test]
fn a_dom_environment_file_activates_the_backend_on_first_use() {
    let p = Project::new("sqlite-dom");
    p.with_esbuild();
    p.file("package.json", r#"{"name":"sqlite-dom"}"#);
    p.file(
        "vitest.config.mjs",
        "export default { test: { environment: 'jsdom' } };\n",
    );
    p.file(
        "dom.test.cjs",
        "test('sqlite under jsdom', () => { expect(document.createElement('p').tagName).toBe('P'); const { DatabaseSync } = require('node:sqlite'); expect(new DatabaseSync(':memory:').prepare('SELECT 6 * 7 AS n').get().n).toBe(42); });\n",
    );
    let run = turbo_test(&p.dir, &["--reporter", "json"], &[]);
    passed(&run, 1);
}

#[test]
fn node_22_refuses_what_newer_node_binds() {
    let p = project("sqlite-bind-22");
    p.file(
        "bind.test.cjs",
        include_str!("data/node-sqlite/bind-node22.cjs"),
    );
    let run = turbo_test(&p.dir, &["--reporter", "json"], &[]);
    passed(&run, 1);
}

#[test]
fn node_features_24_binds_booleans_and_array_buffers() {
    let p = project("sqlite-bind-24");
    p.file(
        "bind.test.cjs",
        include_str!("data/node-sqlite/bind-node24.cjs"),
    );
    let run = turbo_test(
        &p.dir,
        &["--reporter", "json", "--node-features", "24"],
        &[],
    );
    passed(&run, 1);
}

#[test]
fn node_features_26_also_binds_undefined() {
    let p = project("sqlite-bind-26");
    p.file(
        "bind.test.cjs",
        include_str!("data/node-sqlite/bind-node26.cjs"),
    );
    let run = turbo_test(
        &p.dir,
        &["--reporter", "json", "--node-features", "26"],
        &[],
    );
    passed(&run, 1);
}

#[test]
fn loading_the_module_emits_node_s_experimental_warning_once() {
    let p = Project::new("sqlite-warning");
    p.with_esbuild();
    p.file("package.json", r#"{"name":"sqlite-warning"}"#);
    p.file(
        "warning.test.cjs",
        include_str!("data/node-sqlite/warning.cjs"),
    );
    let run = turbo_test(&p.dir, &["--reporter", "json"], &[]);
    passed(&run, 1);
}

#[test]
fn a_reused_isolate_closes_the_databases_a_file_left_open() {
    let p = project("sqlite-reuse");
    let body = include_str!("data/node-sqlite/left-open.cjs");
    p.file("a.test.cjs", body);
    p.file("b.test.cjs", body);
    let run = turbo_test(
        &p.dir,
        &["--reporter", "json", "--jobs", "1"],
        &[("TURBO_REUSE_ISOLATE", "1")],
    );
    passed(&run, 2);
}
