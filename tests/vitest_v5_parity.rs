//! Real Vitest 5 on Node is the oracle for both native environment profiles.
#![cfg(unix)]
mod common;
use common::{repo_root, run_exe, Project};

fn audit(script: &str, benchmark: bool) {
    let project = Project::new("vitest-v5-parity");
    let report = project.dir.join("report.json");
    let mut args = vec![
        script,
        "--work",
        project.dir.to_str().unwrap(),
        "--binary",
        env!("CARGO_BIN_EXE_turbo-test"),
        "--report",
        report.to_str().unwrap(),
    ];
    if benchmark {
        args.push("--benchmark");
    }
    let run = run_exe("python3", &repo_root(), &args, &[]);
    assert_eq!(run.code, Some(0), "{}", run.all());
    let report: serde_json::Value =
        serde_json::from_slice(&std::fs::read(report).unwrap()).unwrap();
    assert_eq!(report["vitest"], "5.1.2");
}
#[test]
fn public_apis_match_vitest_five() {
    audit("scripts/agent/vitest-parity-audit.py", false);
}
#[test]
fn lifecycle_and_config_match_vitest_five() {
    audit("scripts/agent/vitest-flow-audit.py", false);
}
#[test]
fn real_benchmarks_match_vitest_five() {
    audit("scripts/agent/vitest-parity-audit.py", true);
}

#[test]
fn worker_fixture_cleanup_failure_fails_ci() {
    for profile in ["node", "jsdom"] {
        let project = Project::new("worker-fixture-cleanup");
        project.file("package.json", r#"{"type":"module"}"#);
        project.file(
            "vitest.config.mjs",
            &format!("export default {{test:{{isolate:false,environment:'{profile}'}}}};"),
        );
        project.file("shared.js", "import {test} from 'vitest';export const t=test.extend({resource:[async({},use)=>{await use(42);await new Promise(resolve=>setTimeout(resolve,1));throw Error('worker cleanup sentinel');},{scope:'worker'}]});");
        project.file(
            "a.test.js",
            "import {t} from './shared.js';t('first',({resource})=>expect(resource).toBe(42));",
        );
        project.file(
            "b.test.js",
            "import {t} from './shared.js';t('second',({resource})=>expect(resource).toBe(42));",
        );
        let run = common::turbo_test(
            &project.dir,
            &["--compat", "vitest", "--jobs", "1", "--reporter", "json"],
            &[],
        );
        assert_eq!(run.code, Some(1), "{}", run.all());
        assert!(
            run.all().contains("worker cleanup sentinel"),
            "{}",
            run.all()
        );
        let report: serde_json::Value = serde_json::from_str(&run.stdout).unwrap();
        assert_eq!(report["numPassedTests"], 2, "{}", run.all());
        assert_eq!(report["numFailedTests"], 0, "{}", run.all());
        assert_eq!(report["success"], false, "{}", run.all());
    }
}

#[test]
fn fixture_use_is_a_single_lifetime_boundary() {
    let project = Project::new("fixture-double-use");
    project.file("package.json", r#"{"type":"module"}"#);
    project.file("test.test.js","const t=test.extend({value:async({},use)=>{await use(42);await use(43);}});t('body',({value})=>expect(value).toBe(42));");
    let run = common::turbo_test(
        &project.dir,
        &[
            "--compat",
            "vitest",
            "--environment",
            "node",
            "--reporter",
            "json",
        ],
        &[],
    );
    assert_eq!(run.code, Some(1), "{}", run.all());
    assert!(
        run.all().contains("use() called more than once"),
        "{}",
        run.all()
    );
}
