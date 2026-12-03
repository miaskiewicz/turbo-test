//! Engine errors preserve Jest task ownership and Vitest's run-level error accounting.
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

fn project(jest: bool, _environment: &str) -> Project {
    let p = Project::new("unhandled-rejections");
    p.file("package.json", "{}");
    let config = if jest {
        "jest.config.cjs"
    } else {
        "vitest.config.cjs"
    };
    p.file(
        config,
        "module.exports = { testEnvironment: 'node', test: { environment: 'node' } };",
    );
    p.file("rejected.mjs", "export const value = 1; await Promise.resolve(); throw new Error('handled module sentinel');");
    p
}

fn check(jest: bool, environment: &str, body: &str, passed: u32, failed: u32, code: i32) {
    let p = project(jest, environment);
    p.file("errors.test.cjs", body);
    let run = turbo_test(
        &p.dir,
        &["--environment", environment, "--reporter", "json"],
        &[],
    );
    let report = json_report(&run);
    assert_eq!(
        run.code,
        Some(code),
        "jest={jest}, {environment}: {}",
        run.all()
    );
    assert_eq!(report["numPassedTests"], passed, "{}", run.all());
    assert_eq!(report["numFailedTests"], failed, "{}", run.all());
    if !jest {
        assert_eq!(report["success"], true, "{}", run.all());
    }
}

#[test]
fn bare_promises_vm_promises_and_uncaught_callbacks_fail_in_the_correct_channel() {
    let source = r#"
const vm = require('node:vm');
const wait = () => new Promise(resolve => setTimeout(resolve,25));
test('bare rejection',async()=>{Promise.reject(new Error('bare sentinel'));await wait()});
test('primitive rejection',async()=>{Promise.reject(42);await wait()});
test('undefined rejection',async()=>{Promise.reject();await wait()});
test('null rejection',async()=>{Promise.reject(null);await wait()});
test('zero rejection',async()=>{Promise.reject(0);await wait()});
test('false rejection',async()=>{Promise.reject(false);await wait()});
test('ignored public cancellation is not suppressed by error name',async()=>{let cancel;const pending=new Promise((_,reject)=>{cancel=reject});pending.catch(()=>{});void(async()=>await pending)();cancel(Object.assign(new Error('CancelledError'),{revert:true}));await wait()});
test('VM rejection',async()=>{vm.runInNewContext("Promise.reject(new Error('vm sentinel'))");await wait()});
test('uncaught timer',async()=>{setTimeout(()=>{throw new Error('timer sentinel')},0);await wait()});
test('uncaught nextTick',async()=>{process.nextTick(()=>{throw new Error('tick sentinel')});await wait()});
"#;
    for environment in ["node", "jsdom"] {
        check(true, environment, source, 0, 10, 1);
        check(false, environment, source, 10, 0, 1);
    }
}

#[test]
fn handled_rejections_remain_clean_without_an_added_promise_observer() {
    let source = r#"
test('sync catch',async()=>{Promise.reject(42).catch(()=>{});await new Promise(r=>setTimeout(r,5))});
test('microtask catch',async()=>{const p=Promise.reject(42);queueMicrotask(()=>p.catch(()=>{}));await new Promise(r=>setTimeout(r,5))});
test('nextTick catch',async()=>{const p=Promise.reject(42);process.nextTick(()=>p.catch(()=>{}));await new Promise(r=>setTimeout(r,5))});
test('nextTick catch after a synchronous body',()=>{const p=Promise.reject(42);process.nextTick(()=>p.catch(()=>{}))});
test('await rejects',async()=>{await expect(Promise.reject(new Error('handled'))).rejects.toThrow('handled')});
test('allSettled',async()=>{expect((await Promise.allSettled([Promise.reject(42)]))[0].reason).toBe(42)});
test('expected public cancellation is observed early and asserted after action',async()=>{let cancel;const pending=new Promise((_,reject)=>{cancel=reject});pending.catch(()=>{});const outcome=(async()=>await pending)().then(value=>({status:'fulfilled',value}),reason=>({status:'rejected',reason}));cancel(Object.assign(new Error('CancelledError'),{revert:true}));expect(await outcome).toMatchObject({status:'rejected',reason:{message:'CancelledError',revert:true}})});
test('handled ESM evaluation',async()=>{await expect(import('./rejected.mjs')).rejects.toThrow('handled module sentinel')});
"#;
    for environment in ["node", "jsdom"] {
        check(true, environment, source, 8, 0, 0);
        check(false, environment, source, 8, 0, 0);
    }
}

#[test]
fn late_handler_clears_jest_task_error_but_not_vitest_run_error() {
    let source = "test('late catch',async()=>{const p=Promise.reject(new Error('late sentinel'));setTimeout(()=>p.catch(()=>{}),5);await new Promise(r=>setTimeout(r,25))});";
    for environment in ["node", "jsdom"] {
        check(true, environment, source, 1, 0, 0);
        check(false, environment, source, 1, 0, 1);
    }
}

#[test]
fn reused_files_do_not_inherit_the_previous_files_unhandled_state() {
    for jest in [false, true] {
        let p = project(jest, "node");
        p.file("a.test.cjs", "test('first file rejection',async()=>{Promise.reject(new Error('first-file sentinel'));await new Promise(r=>setTimeout(r,5))});");
        p.file("b.test.cjs", "test('next file stays clean',async()=>{await expect(Promise.reject(42)).rejects.toBe(42);await new Promise(r=>setTimeout(r,5))});");
        let run = turbo_test(
            &p.dir,
            &[
                "--environment",
                "node",
                "--reporter",
                "json",
                "--jobs",
                "1",
                "--no-isolate",
                "a.test.cjs",
                "b.test.cjs",
            ],
            &[],
        );
        let report = json_report(&run);
        assert_eq!(run.code, Some(1), "{}", run.all());
        let second = report["testResults"]
            .as_array()
            .unwrap()
            .iter()
            .find(|file| file["name"].as_str().unwrap().ends_with("b.test.cjs"))
            .unwrap();
        assert_eq!(
            second["assertionResults"][0]["status"],
            "passed",
            "{}",
            run.all()
        );
    }
}
