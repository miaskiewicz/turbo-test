//! Jest mock-state semantics must not replace Vitest's deliberately different contract.
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

#[test]
fn jest_mock_function_semantics_match_oracle_in_node_and_dom() {
    for environment in ["node", "jsdom"] {
        let p = Project::new(&format!("jest-mock-review-{environment}"));
        p.with_esbuild();
        p.file("package.json", "{}");
        p.file(
            "jest.config.cjs",
            "module.exports = { testEnvironment: 'node' };",
        );
        p.file(
            "mock-functions.test.cjs",
            include_str!("data/jest_mock_review/mock-functions.test.cjs"),
        );
        let run = turbo_test(
            &p.dir,
            &["--environment", environment, "--reporter", "json"],
            &[],
        );
        let report = json_report(&run);
        assert_eq!(report["numPassedTests"], 23, "{environment}: {}", run.all());
        assert_eq!(report["numFailedTests"], 0, "{environment}: {}", run.all());
    }
}

#[test]
fn vitest_mock_contract_remains_distinct_in_node_and_dom() {
    for environment in ["node", "jsdom"] {
        let p = Project::new(&format!("vitest-mock-review-{environment}"));
        p.with_esbuild();
        p.file("package.json", "{}");
        p.file(
            "vitest.config.cjs",
            "module.exports = { test: { environment: 'node' } };",
        );
        p.file(
            "vitest-controls.test.cjs",
            include_str!("data/jest_mock_review/vitest-controls.test.cjs"),
        );
        let run = turbo_test(
            &p.dir,
            &["--environment", environment, "--reporter", "json"],
            &[],
        );
        let report = json_report(&run);
        assert_eq!(report["numPassedTests"], 7, "{environment}: {}", run.all());
        assert_eq!(report["numFailedTests"], 0, "{environment}: {}", run.all());
    }
}
