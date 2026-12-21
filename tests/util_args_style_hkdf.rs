//! util.parseArgs, util.styleText and crypto.hkdfSync/hkdf behave as Node's do. Node 22 is the
//! baseline (parseArgs 18.3, styleText 20.12/21.7, hkdfSync 15.0); styleText hex colours exist
//! only from Node 24.16 and stay behind `--node-features 24` (turbo-test#453).
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

fn run_files(
    name: &str,
    framework: &str,
    environment: &str,
    features: &str,
    files: &[&str],
) -> u64 {
    let p = Project::new(name);
    p.with_esbuild();
    p.file("package.json", r#"{"name":"util-args-style-hkdf"}"#);
    p.file(
        if framework == "jest" {
            "jest.config.js"
        } else {
            "vitest.config.cjs"
        },
        "module.exports={};",
    );
    for file in files {
        let body = match *file {
            "parse-args" => include_str!("data/util-node/parse-args.cjs"),
            "style-text" => include_str!("data/util-node/style-text.cjs"),
            _ => include_str!("data/util-node/hkdf.cjs"),
        };
        p.file(&format!("{file}.test.cjs"), body);
    }
    let args = [
        "--jobs",
        "1",
        "--reporter",
        "json",
        "--environment",
        environment,
        "--node-features",
        features,
    ];
    let run = turbo_test(&p.dir, &args, &[]);
    let report = json_report(&run);
    assert_eq!(
        report["numFailedTests"],
        0,
        "{framework}/{environment}/{features}: {}",
        run.all()
    );
    report["numPassedTests"].as_u64().unwrap()
}

#[test]
fn parse_args_and_style_text_work_in_both_frameworks_and_environments() {
    for framework in ["jest", "vitest"] {
        for environment in ["node", "jsdom"] {
            let name = format!("util-args-{framework}-{environment}");
            let passed = run_files(
                &name,
                framework,
                environment,
                "22",
                &["parse-args", "style-text"],
            );
            assert_eq!(passed, 8, "{framework}/{environment}");
        }
    }
}

#[test]
fn style_text_hex_colours_are_enabled_by_node_features_24() {
    let passed = run_files("util-style-24", "vitest", "node", "24", &["style-text"]);
    assert_eq!(passed, 5);
}

#[test]
fn hkdf_matches_node_in_both_frameworks() {
    for framework in ["jest", "vitest"] {
        let passed = run_files(
            &format!("util-hkdf-{framework}"),
            framework,
            "node",
            "22",
            &["hkdf"],
        );
        assert_eq!(passed, 4, "{framework}");
    }
}
