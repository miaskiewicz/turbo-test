//! Batched Node-mode pristine VM context regressions (#332).
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

#[test]
fn vm_new_context_bindings_isolation_errors_and_timeout() {
    let p = Project::new("vm-context-084");
    p.with_esbuild();
    p.file("package.json", r#"{"name":"vm-context-084"}"#);
    p.file(
        "jest.config.js",
        "module.exports = { testEnvironment: 'node' };\n",
    );
    p.file("vm.test.cjs", include_str!("data/compat-084/vm.cjs"));
    let run = turbo_test(&p.dir, &["--reporter", "json"], &[]);
    let report = json_report(&run);
    assert_eq!(report["numPassedTests"], 8, "{}", run.all());
    assert_eq!(report["numFailedTests"], 0, "{}", run.all());
}

#[test]
fn vm_immutable_global_shadows_report_a_capability_error() {
    let p = Project::new("vm-immutable-limits-084");
    p.with_esbuild();
    p.file("package.json", r#"{"name":"vm-immutable-limits-084"}"#);
    p.file(
        "jest.config.js",
        "module.exports = { testEnvironment: 'node' };\n",
    );
    p.file(
        "vm-limits.test.cjs",
        r#"
import assert from 'node:assert/strict';
import vm from 'node:vm';
test('unsupported immutable shadows fail explicitly rather than producing wrong bindings', () => {
  for (const sandbox of [{ Infinity: 7 }, { NaN: 7 }, { undefined: undefined }]) {
    assert.throws(() => vm.runInNewContext('1', sandbox), { code: 'ERR_VM_UNSUPPORTED_GLOBAL' });
  }
  assert.equal(vm.runInNewContext('6 * 7'), 42);
});
"#,
    );
    let run = turbo_test(&p.dir, &["--reporter", "json"], &[]);
    let report = json_report(&run);
    assert_eq!(report["numPassedTests"], 1, "{}", run.all());
    assert_eq!(report["numFailedTests"], 0, "{}", run.all());
}

#[test]
fn vm_promises_support_caller_realm_promise_methods() {
    let p = Project::new("vm-cross-realm-promises-084");
    p.file("package.json", r#"{"name":"vm-cross-realm-promises-084"}"#);
    p.file(
        "vm-promise.test.js",
        r#"
import assert from 'node:assert/strict';
import vm from 'node:vm';
test('Promise methods work across pristine VM realms without sharing globals', async () => {
  const sandbox = vm.createContext({});
  const foreign = vm.runInContext('Promise.resolve(42)', sandbox);
  assert.equal(foreign instanceof Promise, false);
  assert.equal(await Promise.prototype.then.call(foreign, value => value + 1), 43);
  assert.equal(await Promise.prototype.finally.call(foreign, () => {}), 42);
  const rejected = vm.runInNewContext('Promise.reject(new Error("vm rejection"))');
  assert.equal(await Promise.prototype.catch.call(rejected, error => error.message), 'vm rejection');
  assert.equal(vm.runInContext('typeof process', sandbox), 'undefined');
  assert.equal(vm.runInContext('typeof __ttLegacyAddonBridge', sandbox), 'undefined');
});
"#,
    );
    let run = turbo_test(
        &p.dir,
        &["--environment", "node", "--reporter", "json"],
        &[],
    );
    let report = json_report(&run);
    assert_eq!(report["numPassedTests"], 1, "{}", run.all());
    assert_eq!(report["numFailedTests"], 0, "{}", run.all());
}
