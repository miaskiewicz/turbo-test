//! Jest factory exports preserve identity; import interop must not mutate their objects.
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

#[test]
fn jest_factory_objects_preserve_identity_in_node_and_dom() {
    for environment in ["node", "jsdom"] {
        let p = Project::new(&format!("jest-factory-review-{environment}"));
        p.with_esbuild();
        p.file("package.json", "{}");
        p.file(
            "jest.config.cjs",
            include_str!("data/jest_factory_review/jest.config.cjs"),
        );
        p.file(
            "factory.test.cjs",
            include_str!("data/jest_factory_review/factory.test.cjs"),
        );
        for name in [
            "plain",
            "frozen",
            "sealed",
            "receiver",
            "accessor",
            "undefined-default",
            "function",
            "marked",
        ] {
            p.file(&format!("{name}.cjs"), "module.exports = {real:true};");
        }
        let run = turbo_test(
            &p.dir,
            &["--environment", environment, "--reporter", "json"],
            &[],
        );
        let report = json_report(&run);
        assert_eq!(report["numPassedTests"], 8, "{environment}: {}", run.all());
        assert_eq!(report["numFailedTests"], 0, "{environment}: {}", run.all());
    }
}
