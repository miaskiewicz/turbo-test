//! Jest callable metadata and assignable mock state differ from Vitest's state contract.
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

#[test]
fn jest_mock_metadata_and_receiver_contract_in_node_and_dom() {
    for environment in ["node", "jsdom"] {
        let p = Project::new(&format!("jest-metadata-review-{environment}"));
        p.with_esbuild();
        p.file("package.json", "{}");
        p.file(
            "jest.config.cjs",
            "module.exports = { testEnvironment: 'node' };",
        );
        p.file(
            "metadata.test.cjs",
            include_str!("data/jest_metadata_review/metadata.test.cjs"),
        );
        let run = turbo_test(
            &p.dir,
            &["--environment", environment, "--reporter", "json"],
            &[],
        );
        let report = json_report(&run);
        assert_eq!(report["numPassedTests"], 17, "{environment}: {}", run.all());
        assert_eq!(report["numFailedTests"], 0, "{environment}: {}", run.all());
    }
}

#[test]
fn vitest_metadata_state_and_receiver_controls_in_node_and_dom() {
    for environment in ["node", "jsdom"] {
        let p = Project::new(&format!("vitest-metadata-review-{environment}"));
        p.with_esbuild();
        p.file("package.json", "{}");
        p.file(
            "vitest.config.cjs",
            "module.exports = { test: { environment: 'node' } };",
        );
        p.file(
            "vitest-controls.test.cjs",
            include_str!("data/jest_metadata_review/vitest-controls.test.cjs"),
        );
        let run = turbo_test(
            &p.dir,
            &["--environment", environment, "--reporter", "json"],
            &[],
        );
        let report = json_report(&run);
        assert_eq!(report["numPassedTests"], 6, "{environment}: {}", run.all());
        assert_eq!(report["numFailedTests"], 0, "{environment}: {}", run.all());
    }
}
