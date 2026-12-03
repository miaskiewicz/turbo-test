//! Request copying used by SDK URL-rewrite hooks, shared with real Node.
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

#[test]
fn request_init_copy_and_fetch_body_match_node_in_both_frameworks() {
    for framework in ["jest", "vitest"] {
        let p = Project::new(&format!("request-body-{framework}"));
        p.with_esbuild();
        p.file("package.json", "{}");
        let config = if framework == "jest" {
            "jest.config.cjs"
        } else {
            "vitest.config.cjs"
        };
        p.file(config, "module.exports = {};");
        p.file(
            "request.test.cjs",
            include_str!("data/compat-084/fetch-request.cjs"),
        );
        let run = turbo_test(
            &p.dir,
            &["--jobs", "1", "--reporter", "json", "--environment", "node"],
            &[],
        );
        let report = json_report(&run);
        assert_eq!(report["numPassedTests"], 2, "{framework}: {}", run.all());
        assert_eq!(report["numFailedTests"], 0, "{framework}: {}", run.all());
    }
}
