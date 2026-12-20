//! Cross-feature startup and resolver contracts for explicit plugin compatibility.
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project, Run};

fn project(name: &str) -> Project {
    let p = Project::new(name);
    p.file(
        "package.json",
        &format!(r#"{{"name":"{name}","type":"module"}}"#),
    );
    p.with_esbuild();
    p
}

fn passed(run: &Run, count: u32) {
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(json_report(run)["numPassedTests"], count, "{}", run.all());
    assert_eq!(json_report(run)["numFailedTests"], 0, "{}", run.all());
}

const DEEP: &str = r#"
import {test, expect} from 'vitest';
import {mockDeep} from 'vitest-mock-extended';
test('deep fallback is real and argument-specific', async () => {
  const mock = mockDeep();
  mock.service.load.calledWith('key').mockResolvedValue('value');
  expect(await mock.service.load('key')).toBe('value');
  expect(mock.service.load('other')).toBeUndefined();
});
"#;

#[test]
fn missing_package_flag_does_not_leak_through_a_shared_cache() {
    let p = project("plugin-crosscut-cache");
    p.file("deep.test.mjs", DEEP);
    let args = [
        "--compat",
        "vitest",
        "--environment",
        "node",
        "--reporter",
        "json",
    ];
    for value in ["0", "false", "invalid"] {
        let run = turbo_test(&p.dir, &args, &[("TURBO_MOCK_EXTENDED", value)]);
        assert_eq!(run.code, Some(1), "{value}: {}", run.all());
    }
    for value in ["1", "true"] {
        let run = turbo_test(&p.dir, &args, &[("TURBO_MOCK_EXTENDED", value)]);
        passed(&run, 1);
    }
    let run = turbo_test(&p.dir, &args, &[]);
    assert_eq!(run.code, Some(1), "off after on: {}", run.all());
}

#[test]
fn installed_package_wins_with_the_fallback_flag_on_and_off() {
    let p = project("plugin-crosscut-installed");
    p.file(
        "node_modules/vitest-mock-extended/package.json",
        r#"{"name":"vitest-mock-extended","version":"0.0.0-test","main":"index.cjs"}"#,
    );
    p.file(
        "node_modules/vitest-mock-extended/index.cjs",
        "exports.mockDeep = () => ({marker: 'installed-package'});",
    );
    p.file(
        "installed.test.mjs",
        r#"
import {test, expect} from 'vitest';
import {mockDeep} from 'vitest-mock-extended';
test('installed module keeps its own exports', () => {
  expect(mockDeep().marker).toBe('installed-package');
});
"#,
    );
    let args = [
        "--compat",
        "vitest",
        "--environment",
        "node",
        "--reporter",
        "json",
    ];
    passed(&turbo_test(&p.dir, &args, &[]), 1);
    passed(
        &turbo_test(&p.dir, &args, &[("TURBO_MOCK_EXTENDED", "1")]),
        1,
    );
}

const MATCHER_FLAGS: &[(&str, &str)] = &[
    ("TURBO_JEST_DOM", "1"),
    ("TURBO_JEST_EXTENDED", "1"),
    ("TURBO_CANVAS_MOCK", "1"),
];

#[test]
fn combined_installers_work_with_hidden_jest_globals_and_early_setup() {
    let p = project("plugin-crosscut-hidden-globals");
    p.file(
        "jest.config.cjs",
        r#"module.exports = {
 testEnvironment: 'turbo-dom', injectGlobals: false,
 setupFiles: ['./early.cjs'], setupFilesAfterEnv: ['./after.cjs']
};"#,
    );
    p.file(
        "early.cjs",
        r#"
if (typeof globalThis.expect !== 'undefined') throw new Error('early expect leaked');
if (typeof globalThis.test !== 'undefined') throw new Error('early test leaked');
globalThis.__crosscutEarlyHidden = true;
"#,
    );
    p.file(
        "after.cjs",
        r#"
const {expect} = require('@jest/globals');
expect(globalThis.__crosscutEarlyHidden).toBe(true);
expect(document.body).toBeInTheDocument();
expect(4).toBeEven();
"#,
    );
    p.file(
        "hidden.test.cjs",
        r#"
const {test, expect} = require('@jest/globals');
test('private framework refs survive hidden globals', () => {
 expect(globalThis.expect).toBeUndefined();
 expect(globalThis.test).toBeUndefined();
 expect(document.body).toBeInTheDocument();
 expect(6).toBeEven();
 const canvas = document.createElement('canvas');
 const ctx = canvas.getContext('2d');
 ctx.fillRect(1, 2, 3, 4);
 expect(ctx.fillRect).toHaveBeenCalledWith(1, 2, 3, 4);
 expect(ctx.__getEvents().some(event => event.type === 'fillRect')).toBe(true);
 expect(ctx.measureText('abc').width).toBeGreaterThan(0);
});
"#,
    );
    let run = turbo_test(
        &p.dir,
        &["--compat", "jest", "--jobs", "1", "--reporter", "json"],
        MATCHER_FLAGS,
    );
    passed(&run, 1);
}

const COMBINED: &str = r#"
import {test, expect} from 'vitest';
import {mockDeep} from 'vitest-mock-extended';
import {advanceTo, clear} from 'jest-date-mock';
import 'jest-localstorage-mock';

test('multiple flags keep independent APIs', async () => {
 expect(document.body).toBeInTheDocument();
 expect(8).toBeEven();
 const mock = mockDeep();
 mock.service.run.calledWith('key').mockResolvedValue(17);
 expect(await mock.service.run('key')).toBe(17);
 advanceTo(1234);
 expect(Date.now()).toBe(1234);
 clear();
 expect(Date.now()).toBeGreaterThan(1234);
 localStorage.setItem('crosscut', 'stored');
 expect(localStorage.setItem).toHaveBeenCalledWith('crosscut', 'stored');
 expect(localStorage.getItem('crosscut')).toBe('stored');
 localStorage.clear();
 const ctx = document.createElement('canvas').getContext('2d');
 ctx.fillRect(0, 0, 2, 2);
 expect(ctx.fillRect).toHaveBeenCalledWith(0, 0, 2, 2);
 expect(ctx.__getEvents().some(event => event.type === 'fillRect')).toBe(true);
 expect(ctx.measureText('abc').width).toBeGreaterThan(0);
});
"#;

#[test]
fn multiple_fallbacks_and_installers_coexist() {
    let p = project("plugin-crosscut-multiple");
    p.file("combined.test.mjs", COMBINED);
    let mut flags = MATCHER_FLAGS.to_vec();
    flags.extend([
        ("TURBO_MOCK_EXTENDED", "1"),
        ("TURBO_DATE_MOCK", "1"),
        ("TURBO_STORAGE_MOCK", "1"),
    ]);
    let run = turbo_test(
        &p.dir,
        &[
            "--compat",
            "vitest",
            "--environment",
            "turbo-dom",
            "--reporter",
            "json",
        ],
        &flags,
    );
    passed(&run, 1);
}

#[test]
fn reuse_keeps_one_installer_without_changing_shared_dom_contracts() {
    let p = project("plugin-crosscut-reuse");
    p.file(
        "vitest.config.mjs",
        "export default {test:{environment:'turbo-dom',isolate:false}};",
    );
    let source = r#"
import {test, expect} from 'vitest';
import fs from 'node:fs';
test('reused plugin startup is stable', () => {
 const previous = globalThis.__crosscutGetContext;
 const current = HTMLCanvasElement.prototype.getContext;
 if (previous) expect(current).toBe(previous);
 globalThis.__crosscutGetContext = current;
 expect(document.body).toBeInTheDocument();
 expect(10).toBeEven();
 const ctx = document.createElement('canvas').getContext('2d');
 ctx.fillRect(0, 0, 1, 1);
 expect(ctx.fillRect).toHaveBeenCalledWith(0, 0, 1, 1);
 fs.appendFileSync('reuse-counts.txt', previous ? '2\n' : '1\n');
});
"#;
    p.file("a.test.mjs", source);
    p.file("b.test.mjs", source);
    let run = turbo_test(
        &p.dir,
        &["--compat", "vitest", "--jobs", "1", "--reporter", "json"],
        MATCHER_FLAGS,
    );
    passed(&run, 2);
    let mut counts = std::fs::read_to_string(p.path("reuse-counts.txt"))
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect::<Vec<_>>();
    counts.sort();
    assert_eq!(counts, ["1", "2"], "{}", run.all());
}
