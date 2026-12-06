//! Pipeline must attach before an already-flowing source emits its next chunk.
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};
use std::process::Command;

#[test]
fn flowing_pipeline_keeps_every_chunk_in_jest_and_vitest_environments() {
    for framework in ["jest", "vitest"] {
        for environment in ["node", "jsdom"] {
            check_flowing_pipeline(framework, environment);
        }
    }
}

fn check_flowing_pipeline(framework: &str, environment: &str) {
    let p = Project::new(&format!("flowing-pipeline-089-{framework}-{environment}"));
    let config = match framework {
        "jest" => format!("module.exports = {{ testEnvironment: '{environment}' }};"),
        _ => format!(
            "module.exports = {{ test: {{ environment: '{environment}', globals: true }} }};"
        ),
    };
    p.file(&format!("{framework}.config.cjs"), &config);
    let fixture = p.file(
        "flow.test.cjs",
        include_str!("data/compat-089/pipeline-flow.cjs"),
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
