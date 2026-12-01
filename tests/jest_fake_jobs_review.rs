//! Strict fake-job semantics match Jest 30.5.2 / Sinon 15.4 and Vitest 5.1.
mod common;
use common::{json_report, turbo_test, Project};

fn check(name: &str, mode: &str, source: &str, count: u64) {
    for environment in ["node", "jsdom"] {
        let p = Project::new(&format!("fake-jobs-{name}-{environment}"));
        p.with_esbuild();
        p.file("package.json", r#"{"name":"fake-jobs-review"}"#);
        if mode == "jest" {
            p.file("jest.config.cjs", "module.exports = {};\n");
        } else {
            p.file("vitest.config.mjs", "export default {};\n");
        }
        p.file("jobs.test.js", source);
        let r = turbo_test(
            &p.dir,
            &[
                "--environment",
                environment,
                "--jobs",
                "1",
                "--reporter",
                "json",
            ],
            &[],
        );
        let report = json_report(&r);
        assert_eq!(report["numPassedTests"], count, "{}", r.all());
        assert_eq!(report["numFailedTests"], 0, "{}", r.all());
    }
}

#[test]
fn jest_modern_and_legacy_fake_jobs_preserve_order_errors_and_restore() {
    check(
        "jest",
        "jest",
        include_str!("data/jest_fake_jobs_review/jobs.test.js"),
        28,
    );
}

#[test]
fn vitest_fake_jobs_require_explicit_selection() {
    check(
        "vitest",
        "vitest",
        include_str!("data/jest_fake_jobs_review/vitest.test.js"),
        4,
    );
}

#[test]
fn builtin_io_keeps_real_delivery_while_callback_user_jobs_stay_fake() {
    check(
        "io",
        "jest",
        include_str!("data/jest_fake_jobs_review/io.test.js"),
        2,
    );
}
