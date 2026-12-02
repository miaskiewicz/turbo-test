#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};
#[test]
fn crypto_hashes_and_callbacks_work_in_both_frameworks_and_environments() {
    for framework in ["jest", "vitest"] {
        for environment in ["node", "jsdom"] {
            let p = Project::new(&format!("crypto-hashes-{framework}-{environment}"));
            p.with_esbuild();
            p.file("package.json", r#"{"name":"crypto-hashes-084"}"#);
            let config = if framework == "jest" {
                "jest.config.js"
            } else {
                "vitest.config.cjs"
            };
            p.file(config, "module.exports={};");
            p.file(
                "hashes.test.cjs",
                include_str!("data/quick-crypto/hashes.cjs"),
            );
            p.file("md5.test.cjs", include_str!("data/quick-crypto/md5.cjs"));
            p.file(
                "entropy.test.cjs",
                include_str!("data/quick-crypto/random-entropy.cjs"),
            );
            p.file(
                "work-limit.test.cjs",
                include_str!("data/quick-crypto/work-limit.cjs"),
            );
            p.file(
                "callbacks.test.cjs",
                include_str!("data/quick-crypto/callbacks.cjs"),
            );
            p.file(
                "first-promisify.test.cjs",
                include_str!("data/quick-crypto/first-promisify.cjs"),
            );
            p.file(
                "promisify-call-shadow.test.cjs",
                include_str!("data/quick-crypto/promisify-call-shadow.cjs"),
            );
            let jobs = include_str!("data/quick-crypto/callback-real-jobs.cjs");
            let jobs = if framework == "vitest" {
                jobs.replace("jest.useFakeTimers({doNotFake:[]})", "vi.useFakeTimers({toFake:['nextTick','queueMicrotask','setTimeout','setInterval','setImmediate']})")
                    .replace("jest.useRealTimers()", "vi.useRealTimers()")
            } else {
                jobs.to_owned()
            };
            p.file("callback-real-jobs.test.cjs", &jobs);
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
                17,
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
