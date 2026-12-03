#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};
#[test]
fn teardown_assertions_use_each_frameworks_counting_boundary() {
    for framework in ["jest", "vitest"] {
        for environment in ["node", "jsdom"] {
            let p = Project::new(&format!("teardown-assertions-{framework}-{environment}"));
            p.file("package.json", "{}");
            p.file(&format!("{framework}.config.cjs"), "module.exports={};");
            p.file(
                "assertions.test.cjs",
                r#"afterEach(()=>{expect(true).toBe(true)});
test('cleanup satisfies expected count',()=>{expect.assertions(1)});
test('cleanup exceeds expected count',()=>{expect.assertions(0)});
test('cleanup satisfies required assertion',()=>{expect.hasAssertions()});
"#,
            );
            let run = turbo_test(
                &p.dir,
                &[
                    "--compat",
                    framework,
                    "--environment",
                    environment,
                    "--jobs",
                    "1",
                    "--reporter",
                    "json",
                ],
                &[],
            );
            assert_eq!(
                run.code,
                Some(1),
                "{framework}/{environment}: {}",
                run.all()
            );
            let report = json_report(&run);
            let cases = report["testResults"][0]["assertionResults"]
                .as_array()
                .unwrap();
            let expected = if framework == "jest" {
                ["passed", "failed", "passed"]
            } else {
                ["failed", "passed", "failed"]
            };
            assert_eq!(cases.len(), expected.len());
            for (case, status) in cases.iter().zip(expected) {
                assert_eq!(
                    case["status"],
                    status,
                    "{framework}/{environment}: {}",
                    run.all()
                );
            }
        }
    }
}
