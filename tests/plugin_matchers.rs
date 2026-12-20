//! Opt-in pinned upstream matchers, with the normal defaults kept intact.
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

const FLAGS: [(&str, &str); 3] = [
    ("TURBO_JEST_DOM", "1"),
    ("TURBO_JEST_EXTENDED", "true"),
    ("TURBO_EMOTION", "1"),
];

fn project(name: &str) -> Project {
    let p = Project::new(name);
    p.file(
        "package.json",
        r#"{"name":"matcher-test","type":"commonjs"}"#,
    );
    p.file(
        "vitest.config.cjs",
        "module.exports = {test:{environment:'turbo-dom'}};",
    );
    p
}

fn checks(p: &Project) {
    p.file(
        "checks.cjs",
        include_str!("data/plugin_matchers/checks.cjs"),
    );
    p.file("one.test.cjs", "require('./checks.cjs')();");
}

fn passes(p: &Project, args: &[&str], flags: &[(&str, &str)], count: u64) {
    let run = turbo_test(&p.dir, args, flags);
    let report = json_report(&run);
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(report["numPassedTests"], count, "{}", run.all());
    assert_eq!(report["numFailedTests"], 0, "{}", run.all());
}

#[test]
fn enabled_matchers_use_real_pass_fail_async_and_asymmetric_contracts() {
    let p = project("plugin-matchers-enabled");
    checks(&p);
    passes(&p, &["--reporter", "json", "--compat", "vitest"], &FLAGS, 9);
    passes(&p, &["--reporter", "json", "--compat", "jest"], &FLAGS, 9);
}

#[test]
fn defaults_keep_existing_matchers_without_new_plugin_matchers() {
    let p = project("plugin-matchers-disabled");
    p.file(
        "off.test.cjs",
        r#"
        test('old defaults', () => {
            expect(3).toSatisfy(value => value > 0);
            expect(3).toBeOneOf([2, 3]);
            expect(() => expect(4).toBeEven()).toThrow();
            expect(() => expect(document.body).toBeInTheDocument()).toThrow();
            expect(() => expect(document.body).toHaveStyleRule('color', 'red')).toThrow();
        });
    "#,
    );
    passes(&p, &["--reporter", "json"], &[], 1);
    let flags = FLAGS.map(|(name, _)| (name, "0"));
    passes(&p, &["--reporter", "json"], &flags, 1);
}

#[test]
fn malformed_opt_in_is_a_clear_load_error() {
    let p = project("plugin-matchers-invalid");
    p.file(
        "invalid.test.cjs",
        "test('not reached', () => expect(true).toBe(true));",
    );
    let run = turbo_test(
        &p.dir,
        &["--reporter", "json"],
        &[("TURBO_JEST_DOM", "yes")],
    );
    assert_ne!(run.code, Some(0), "{}", run.all());
    assert!(run.all().contains("TURBO_JEST_DOM"), "{}", run.all());
    assert!(
        run.all().contains("expected 0, 1, false or true"),
        "{}",
        run.all()
    );
}

#[test]
fn matchers_survive_reuse_and_new_processes_keep_defaults() {
    let p = project("plugin-matchers-reuse");
    checks(&p);
    p.file("two.test.cjs", "require('./checks.cjs')();");
    passes(
        &p,
        &["--reporter", "json", "--no-isolate", "--jobs", "1"],
        &FLAGS,
        18,
    );
    let off = project("plugin-matchers-off-after-enabled");
    off.file(
        "off.test.cjs",
        "test('off again', () => expect(() => expect(4).toBeEven()).toThrow());",
    );
    passes(&off, &["--reporter", "json"], &[], 1);
}

#[test]
fn emotion_snapshot_matches_real_jest_and_vitest_oracle() {
    let p = project("plugin-matchers-emotion-snapshot");
    let source = include_str!("data/plugin_matchers/snapshots.test.cjs");
    let body = source.split_once("\ntest(").unwrap().1;
    p.file("snapshots.test.cjs", &format!("test({body}"));
    p.file(
        "__snapshots__/snapshots.test.cjs.snap",
        include_str!("data/plugin_matchers/__snapshots__/snapshots.test.cjs.snap"),
    );
    passes(
        &p,
        &["--reporter", "json"],
        &[("TURBO_EMOTION_SNAPSHOTS", "1")],
        1,
    );
    let path = "__snapshots__/snapshots.test.cjs.snap";
    let oracle = std::fs::read_to_string(p.path(path)).unwrap();
    p.file(path, &oracle.replace("hello &lt;world&gt;", "wrong text"));
    let mismatch = turbo_test(
        &p.dir,
        &["--reporter", "json"],
        &[("TURBO_EMOTION_SNAPSHOTS", "1")],
    );
    assert_ne!(mismatch.code, Some(0), "{}", mismatch.all());
    assert_eq!(json_report(&mismatch)["numFailedTests"], 1);
    passes(
        &p,
        &["--reporter", "json", "--update"],
        &[("TURBO_EMOTION_SNAPSHOTS", "1")],
        1,
    );
    let updated = std::fs::read_to_string(p.path(path)).unwrap();
    assert!(updated.contains("hello &lt;world&gt;"));
    assert_eq!(updated.matches(".emotion-0 {").count(), 1);
}

#[test]
fn hidden_jest_globals_still_receive_matchers() {
    let p = project("plugin-matchers-inject-globals-false");
    std::fs::remove_file(p.path("vitest.config.cjs")).unwrap();
    p.file(
        "jest.config.cjs",
        "module.exports = {testEnvironment:'jsdom',injectGlobals:false};",
    );
    p.file(
        "hidden.test.cjs",
        r#"
        const {test, expect} = require('@jest/globals');
        test('private framework expect', () => {
            expect(globalThis.expect).toBeUndefined();
            expect(4).toBeEven();
            expect({value:4}).toEqual({value:expect.toBeEven()});
            expect(document.body).toBeInTheDocument();
        });
    "#,
    );
    passes(&p, &["--reporter", "json", "--compat", "jest"], &FLAGS, 1);
    passes(
        &p,
        &[
            "--reporter",
            "json",
            "--compat",
            "jest",
            "--no-isolate",
            "--jobs",
            "1",
        ],
        &FLAGS,
        1,
    );
}
