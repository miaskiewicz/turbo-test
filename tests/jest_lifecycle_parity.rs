//! Differential controls against Jest 30.5.2: teardown order/continuation and CJS setup.
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

#[test]
fn jest_teardown_is_fifo_and_continues_after_failures() {
    for env in ["node", "jsdom"] {
        let p = Project::new(&format!("jest-teardown-parity-{env}"));
        p.with_esbuild();
        p.file("package.json", "{}");
        p.file(
            "jest.config.cjs",
            &format!("module.exports={{testEnvironment:'{env}'}}"),
        );
        p.file("a.test.js", r#"
const log = [];
afterAll(() => expect(log).toEqual(['body', 'inner1', 'inner2', 'outer1', 'outer2', 'all1', 'all2']));
afterEach(() => { log.push('outer1'); });
afterEach(() => { log.push('outer2'); });
describe('inner', () => {
  afterEach(() => { log.push('inner1'); throw Error('each failure'); });
  afterEach(() => { log.push('inner2'); });
  afterAll(() => { log.push('all1'); throw Error('all failure'); });
  afterAll(() => { log.push('all2'); });
  test('body', () => { log.push('body'); });
});
"#);
        let run = turbo_test(&p.dir, &["--reporter", "json", "--jobs", "1"], &[]);
        let report = json_report(&run);
        assert!(run.code != Some(0), "{}", run.all());
        assert_eq!(report["numFailedTests"], 1, "{}", run.all());
        let text = report["testResults"][0].to_string();
        assert!(text.contains("each failure"), "{}", run.all());
        assert!(text.contains("all failure"), "{}", run.all());
        assert!(!text.contains("to deeply equal"), "{}", run.all());
    }
}

#[test]
fn jest_commonjs_setup_without_esbuild_has_wrapper_and_imported_globals() {
    for env in ["node", "jsdom"] {
        let p = Project::new(&format!("jest-cjs-setup-native-{env}"));
        p.file("package.json", "{}");
        p.file("jest.config.cjs", &format!("module.exports={{testEnvironment:'{env}',injectGlobals:false,setupFiles:['<rootDir>/early.js'],setupFilesAfterEnv:['<rootDir>/late.js']}}"));
        p.file("early.js", "globalThis.earlyTypes=[typeof test,typeof expect,typeof jest]; var privateEarly=1; module.exports={};");
        p.file(
            "late.js",
            r#"
const { beforeEach, expect } = require('@jest/globals');
const { basename } = require('node:path');
expect(basename(__filename)).toBe('late.js');
expect(typeof __dirname).toBe('string');
expect(typeof module.exports).toBe('object');
expect(exports).toBe(module.exports);
var privateLate = 1;
beforeEach(() => { globalThis.hooked = true; });
"#,
        );
        p.file(
            "a.test.cjs",
            r#"
const { test, expect } = require('@jest/globals');
test('setup imports and scope', () => {
  expect(earlyTypes).toEqual(['undefined','undefined','undefined']);
  expect(typeof globalThis.test).toBe('undefined');
  expect(typeof globalThis.privateEarly).toBe('undefined');
  expect(typeof globalThis.privateLate).toBe('undefined');
  expect(hooked).toBe(true);
});
"#,
        );
        let run = turbo_test(&p.dir, &["--reporter", "json", "--jobs", "1"], &[]);
        assert!(run.code == Some(0), "{}", run.all());
        assert_eq!(json_report(&run)["numPassedTests"], 1, "{}", run.all());
    }
}

#[test]
fn jest_teardown_keeps_each_error_in_failure_messages() {
    let p = Project::new("jest-teardown-all-errors");
    p.with_esbuild();
    p.file("package.json", "{}");
    p.file("jest.config.cjs", "module.exports={testEnvironment:'node'}");
    p.file(
        "a.test.js",
        r#"
afterEach(() => { throw Error('after first'); });
afterEach(() => { throw Error('after second'); });
afterAll(() => { throw Error('all first'); });
afterAll(() => { throw Error('all second'); });
test('body', () => {});
"#,
    );
    let run = turbo_test(&p.dir, &["--reporter", "json", "--jobs", "1"], &[]);
    let report = json_report(&run);
    let failures = report["testResults"][0]["assertionResults"][0]["failureMessages"]
        .as_array()
        .unwrap();
    assert_eq!(failures.len(), 2, "{}", run.all());
    assert!(
        failures[0].as_str().unwrap().contains("after first"),
        "{}",
        run.all()
    );
    assert!(
        failures[1].as_str().unwrap().contains("after second"),
        "{}",
        run.all()
    );
    let text = report["testResults"][0].to_string();
    assert!(
        text.contains("all first") && text.contains("all second"),
        "{}",
        run.all()
    );
    assert_ne!(run.code, Some(0), "{}", run.all());
}

#[test]
fn jest_config_mock_resets_precede_user_before_each() {
    for (flag, source) in [
        (
            "resetMocks",
            r#"
const f = jest.fn(() => 9);
beforeEach(() => { expect(f()).toBeUndefined(); f.mockReturnValue(3); });
test('first', () => { expect(f()).toBe(3); });
test('second', () => { expect(f()).toBe(3); });
"#,
        ),
        (
            "restoreMocks",
            r#"
const obj = { f: () => 1 };
jest.spyOn(obj, 'f').mockReturnValue(9);
beforeEach(() => { expect(obj.f()).toBe(1); });
test('first', () => { jest.spyOn(obj, 'f').mockReturnValue(2); expect(obj.f()).toBe(2); });
test('second', () => { expect(obj.f()).toBe(1); });
"#,
        ),
    ] {
        let p = Project::new(&format!("jest-config-before-each-{flag}"));
        p.with_esbuild();
        p.file("package.json", "{}");
        p.file(
            "jest.config.cjs",
            &format!("module.exports={{testEnvironment:'node',{flag}:true}}"),
        );
        p.file("a.test.js", source);
        let run = turbo_test(&p.dir, &["--reporter", "json", "--jobs", "1"], &[]);
        assert_eq!(run.code, Some(0), "{}", run.all());
        assert_eq!(json_report(&run)["numPassedTests"], 2, "{}", run.all());
    }
}

#[test]
fn vitest_teardown_keeps_stack_order_in_node_and_dom() {
    for environment in ["node", "jsdom"] {
        let p = Project::new("vitest-teardown-stack-control");
        p.file("package.json", "{}");
        p.file("vitest.config.cjs", "module.exports={test:{globals:true}}");
        p.file(
            "stack.test.js",
            r#"
const log=[];
afterAll(()=>expect(log).toEqual(['body','inner2','inner1','outer2','outer1','all2','all1']));
afterEach(()=>{log.push('outer1')});afterEach(()=>{log.push('outer2')});
describe('inner',()=>{
 afterEach(()=>{log.push('inner1')});afterEach(()=>{log.push('inner2')});
 afterAll(()=>{log.push('all1')});afterAll(()=>{log.push('all2')});
 test('body',()=>{log.push('body')});
});
"#,
        );
        let run = turbo_test(
            &p.dir,
            &["--environment", environment, "--reporter", "json"],
            &[],
        );
        assert_eq!(run.code, Some(0), "{}", run.all());
        assert_eq!(json_report(&run)["numPassedTests"], 1, "{}", run.all());
    }
}

#[test]
fn native_esm_setup_retains_top_level_await_for_both_frameworks() {
    for environment in ["node", "jsdom"] {
        for jest in [false, true] {
            let p = Project::new("esm-setup-await-control");
            p.file("package.json", "{}");
            let (api, file, source) = if jest {
                p.file("jest.config.cjs", "module.exports={injectGlobals:false,setupFilesAfterEnv:['<rootDir>/late.mjs']}");
                ("@jest/globals","a.test.cjs","const {test,expect}=require('@jest/globals');test('ready',()=>expect(globalThis.setupReady).toBe(true));")
            } else {
                p.file(
                    "vitest.config.cjs",
                    "module.exports={test:{setupFiles:['./late.mjs']}}",
                );
                ("vitest","a.test.js","import {test,expect} from 'vitest';test('ready',()=>expect(globalThis.setupReady).toBe(true));")
            };
            p.file("late.mjs",&format!("import {{beforeEach}} from '{api}';await Promise.resolve();beforeEach(()=>{{globalThis.setupReady=true}});"));
            p.file(file, source);
            let run = turbo_test(
                &p.dir,
                &["--environment", environment, "--reporter", "json"],
                &[],
            );
            assert_eq!(
                run.code,
                Some(0),
                "jest={jest}, env={environment}: {}",
                run.all()
            );
            assert_eq!(json_report(&run)["numPassedTests"], 1, "{}", run.all());
        }
    }
}
