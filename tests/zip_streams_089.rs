//! Deferred compression work must retain Node's cancellation callback semantics.
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};
use std::process::Command;

#[test]
fn deferred_zlib_work_does_not_report_closed_binding_after_destroy() {
    let p = Project::new("zlib-destroy-race-089");
    p.file(
        "jest.config.cjs",
        "module.exports = { testEnvironment: 'node' };",
    );
    let fixture = p.file(
        "lifecycle.test.cjs",
        include_str!("data/compat-089/zlib-destroy-race.cjs"),
    );
    let oracle = Command::new("node")
        .arg("--test")
        .arg(&fixture)
        .output()
        .unwrap();
    assert!(
        oracle.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&oracle.stdout),
        String::from_utf8_lossy(&oracle.stderr)
    );
    let run = turbo_test(&p.dir, &["--jobs", "1", "--reporter", "json"], &[]);
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(json_report(&run)["numPassedTests"], 2, "{}", run.all());
}
