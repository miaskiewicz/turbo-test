#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

fn project() -> Project {
    let p = Project::new("legacy-selected");
    p.with_esbuild();
    p.file(
        "node_modules/example-legacy/package.json",
        r#"{"name":"example-legacy","main":"index.cjs"}"#,
    );
    p.file(
        "node_modules/example-legacy/index.cjs",
        r#"
module.exports = {
  where: typeof globalThis.__nativeRequire === 'function' ? 'runner' : 'worker',
  add(a, b) { return a + b; }
};
"#,
    );
    p.file(
        "selected.test.js",
        r#"
test('explicit selection', () => {
 const a = require('example-legacy');
 const b = require('example-legacy');
 const c = require('module').createRequire(__filename)('example-legacy');
 expect(a).toBe(b);
 expect(a).toBe(c);
 expect(a.where).toBe(process.env.EXPECT_LEGACY_LOCATION);
 expect(a.add(2, 3)).toBe(5);
});
"#,
    );
    p
}

#[test]
fn selects_only_listed_packages_and_keeps_default_path() {
    let p = project();
    for (enabled, selected, expected) in [
        ("1", "example-legacy", "worker"),
        ("1", "other, example-legacy ", "worker"),
        ("0", "example-legacy", "runner"),
        ("1", "another-package", "runner"),
        ("1", "example-legacy-extra", "runner"),
        ("1", "", "runner"),
    ] {
        let run = turbo_test(
            &p.dir,
            &["--reporter", "json"],
            &[
                ("TURBO_LEGACY_ADDON_BRIDGE", enabled),
                ("TURBO_LEGACY_ADDON_PACKAGES", selected),
                ("EXPECT_LEGACY_LOCATION", expected),
            ],
        );
        assert_eq!(run.code, Some(0), "{}", run.all());
        assert_eq!(json_report(&run)["numPassedTests"], 1, "{}", run.all());
    }
}

#[test]
fn explicit_mock_takes_priority_over_worker_selection() {
    let p = project();
    p.file(
        "selected.test.js",
        r#"
vi.mock('example-legacy', () => ({ where: 'mock', add: () => 99 }));
test('mock wins', () => {
 const a = require('example-legacy');
 expect(a.where).toBe('mock');
 expect(a.add()).toBe(99);
});
"#,
    );
    let run = turbo_test(
        &p.dir,
        &["--reporter", "json"],
        &[
            ("TURBO_LEGACY_ADDON_BRIDGE", "1"),
            ("TURBO_LEGACY_ADDON_PACKAGES", "example-legacy"),
        ],
    );
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(json_report(&run)["numPassedTests"], 1, "{}", run.all());
}

#[test]
fn selected_package_failure_is_not_silently_retried_in_runner() {
    let p = project();
    p.file(
        "node_modules/example-legacy/index.cjs",
        "throw new Error('intentional worker load failure');",
    );
    p.file(
        "selected.test.js",
        r#"
test('load failure surfaces each time', () => {
 expect(() => require('example-legacy')).toThrow('intentional worker load failure');
 expect(() => require('example-legacy')).toThrow('intentional worker load failure');
});
"#,
    );
    let run = turbo_test(
        &p.dir,
        &["--reporter", "json"],
        &[
            ("TURBO_LEGACY_ADDON_BRIDGE", "1"),
            ("TURBO_LEGACY_ADDON_PACKAGES", "example-legacy"),
        ],
    );
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(json_report(&run)["numPassedTests"], 1, "{}", run.all());
}

#[test]
fn selected_package_loads_in_dom_environment() {
    let p = project();
    p.file(
        "selected.test.js",
        r#"
// @vitest-environment jsdom
test('selected in DOM', () => {
  expect(document.createElement('p').nodeName).toBe('P');
  expect(require('example-legacy').where).toBe('worker');
  expect(require('module').createRequire(__filename)('example-legacy').add(1, 2)).toBe(3);
});
"#,
    );
    let run = turbo_test(
        &p.dir,
        &["--reporter", "json"],
        &[
            ("TURBO_LEGACY_ADDON_BRIDGE", "1"),
            ("TURBO_LEGACY_ADDON_PACKAGES", "example-legacy"),
        ],
    );
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(json_report(&run)["numPassedTests"], 1, "{}", run.all());
}
