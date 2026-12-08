//! The same executable probes run first in real Jest on Node, then in turbo-test.
#![cfg(unix)]
mod common;
use common::{repo_root, run_exe, Project};

#[test]
fn jest_node_environment_matches_real_jest() {
    let project = Project::new("jest-node-audit");
    let root = repo_root();
    let run = run_exe(
        "python3",
        &root,
        &[
            "scripts/agent/jest-node-audit.py",
            "--work",
            project.dir.to_str().unwrap(),
            "--binary",
            env!("CARGO_BIN_EXE_turbo-test"),
        ],
        &[],
    );
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert!(
        run.stdout.contains("Jest: 112 reference probes passed"),
        "{}",
        run.all()
    );
    assert!(
        run.stdout.contains("Turbo: 112 passed; 0 failed"),
        "{}",
        run.all()
    );
}
