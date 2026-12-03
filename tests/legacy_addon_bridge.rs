#![cfg(unix)]
mod common;

use common::{json_report, turbo_test, Project};

#[test]
fn experimental_transport_is_opt_in_and_isolated_per_file() {
    let p = Project::new("legacy-bridge");
    p.with_esbuild();
    let pid_path = serde_json::to_string(&p.path("worker-pids").to_string_lossy()).unwrap();
    let fixture = p.file("counter.cjs", &format!("require('fs').appendFileSync({pid_path}, process.pid + '\\n'); console.log('addon log'); let count = 0; module.exports = {{ next() {{ return ++count; }} }};\n"));
    let path = serde_json::to_string(&fixture.to_string_lossy()).unwrap();
    let test = format!(
        r#"
test('worker has isolated module state', () => {{
  const send = request => JSON.parse(globalThis.__ttLegacyAddonRequest(JSON.stringify(request)));
  expect(() => globalThis.__ttLegacyAddonRequest('bad json')).toThrow(/invalid bridge request/);
  expect(() => globalThis.__ttLegacyAddonRequest(42)).toThrow(/JSON string/);
  const root = send({{op:'load', path:{path}}}).value.ref;
  expect(send({{op:'invalid'}}).error.code).toBe('ERR_BRIDGE_REQUEST');
  expect(send({{op:'call', ref:root, key:'next', args:[]}}).value).toBe(1);
  expect(send({{op:'call', ref:root, key:'next', args:[]}}).value).toBe(2);
}});
"#
    );
    p.file("a.test.js", &test);
    p.file(
        "b.test.js",
        &format!("// @vitest-environment jsdom\n{test}"),
    );
    let run = turbo_test(
        &p.dir,
        &["--reporter", "json"],
        &[("TURBO_LEGACY_ADDON_BRIDGE", "1"), ("TURBO_JOBS", "2")],
    );
    let report = json_report(&run);
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(report["numPassedTests"], 2, "{}", run.all());
    let pids = std::fs::read_to_string(p.path("worker-pids")).unwrap();
    let pids: Vec<i32> = pids.lines().map(|pid| pid.parse().unwrap()).collect();
    assert_eq!(pids.len(), 2);
    assert_ne!(pids[0], pids[1]);
    for pid in pids {
        assert_eq!(
            unsafe { libc::kill(pid, 0) },
            -1,
            "worker {pid} still exists"
        );
    }
}

#[test]
fn experimental_transport_is_absent_by_default() {
    let p = Project::new("legacy-bridge-disabled");
    p.with_esbuild();
    p.file(
        "disabled.test.js",
        "test('disabled', () => { expect(globalThis.__ttLegacyAddonRequest).toBeUndefined(); expect(globalThis.__ttLegacyAddonBridge).toBeUndefined(); });",
    );
    let run = turbo_test(
        &p.dir,
        &["--reporter", "json"],
        &[("TURBO_LEGACY_ADDON_BRIDGE", "0")],
    );
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(json_report(&run)["numPassedTests"], 1, "{}", run.all());
}
