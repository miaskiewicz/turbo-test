//! File streams use real descriptors and close before pipeline completion.
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};
use std::process::Command;

#[test]
fn file_streams_match_node_bytes_ranges_and_descriptor_lifecycle() {
    let p = Project::new("fs-streams-089");
    p.file(
        "jest.config.cjs",
        "module.exports = { testEnvironment: 'node' };",
    );
    let fixture = p.file(
        "fs.test.cjs",
        include_str!("data/compat-089/fs-streams.cjs"),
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
    assert_eq!(json_report(&run)["numPassedTests"], 6, "{}", run.all());
}
