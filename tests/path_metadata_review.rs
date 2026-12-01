//! Public path aliases must not leak implementation-helper names into Jest mocks.
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

#[test]
fn path_public_and_jest_generated_names_match_node_in_node_and_dom() {
    for environment in ["node", "jsdom"] {
        let p = Project::new(&format!("path-metadata-review-{environment}"));
        p.with_esbuild();
        p.file("package.json", "{}");
        p.file(
            "jest.config.cjs",
            "module.exports = { testEnvironment: 'node' };",
        );
        p.file(
            "named.cjs",
            include_str!("data/path_metadata_review/named.cjs"),
        );
        p.file(
            "path-names.test.cjs",
            include_str!("data/path_metadata_review/path-names.test.cjs"),
        );
        let run = turbo_test(
            &p.dir,
            &["--environment", environment, "--reporter", "json"],
            &[],
        );
        let report = json_report(&run);
        assert_eq!(report["numPassedTests"], 3, "{environment}: {}", run.all());
        assert_eq!(report["numFailedTests"], 0, "{environment}: {}", run.all());
    }
}

#[test]
fn vitest_generated_names_keep_its_unsanitized_contract_in_node_and_dom() {
    for environment in ["node", "jsdom"] {
        let p = Project::new(&format!("vitest-path-names-{environment}"));
        p.with_esbuild();
        p.file("package.json", "{}");
        p.file(
            "vitest.config.cjs",
            "module.exports = { test: { environment: 'node' } };",
        );
        p.file(
            "vitest-controls.test.cjs",
            include_str!("data/path_metadata_review/vitest-controls.test.cjs"),
        );
        let run = turbo_test(
            &p.dir,
            &["--environment", environment, "--reporter", "json"],
            &[],
        );
        let report = json_report(&run);
        assert_eq!(report["numPassedTests"], 1, "{environment}: {}", run.all());
        assert_eq!(report["numFailedTests"], 0, "{environment}: {}", run.all());
    }
}
