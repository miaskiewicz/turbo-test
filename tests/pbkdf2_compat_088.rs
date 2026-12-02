//! Native PBKDF2 and WebCrypto SCRAM regressions (#471), shared with real Node.
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

#[test]
fn pbkdf2_matches_node_and_preserves_bounds_across_framework_profiles() {
    for framework in ["jest", "vitest"] {
        for environment in ["node", "jsdom"] {
            let p = Project::new(&format!("pbkdf2-{framework}-{environment}"));
            p.with_esbuild();
            p.file("package.json", "{}");
            let config = if framework == "jest" {
                "jest.config.js"
            } else {
                "vitest.config.cjs"
            };
            p.file(config, "module.exports = {};");
            p.file(
                "pbkdf2.test.cjs",
                include_str!("data/quick-crypto/pbkdf2.cjs"),
            );
            let run = turbo_test(
                &p.dir,
                &[
                    "--jobs",
                    "1",
                    "--reporter",
                    "json",
                    "--environment",
                    environment,
                ],
                &[],
            );
            let report = json_report(&run);
            assert_eq!(
                report["numPassedTests"],
                13,
                "{framework}/{environment}: {}",
                run.all()
            );
            assert_eq!(
                report["numFailedTests"],
                0,
                "{framework}/{environment}: {}",
                run.all()
            );
        }
    }
}
