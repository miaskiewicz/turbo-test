//! Real-package adapters are explicit and preserve installed-package precedence.
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

const FLAGS: &[(&str, &str)] = &[
    ("TURBO_DATE_MOCK", "1"),
    ("TURBO_STORAGE_MOCK", "1"),
    ("TURBO_FETCH_MOCK", "1"),
];

#[test]
fn pinned_missing_package_adapters_run_real_oracle_cases() {
    let p = Project::new("plugin-mocks-enabled");
    p.file(
        "shared.test.cjs",
        include_str!("../fixtures/plugin-mocks/shared.test.cjs"),
    );
    p.file(
        "fetch.test.mjs",
        include_str!("../fixtures/plugin-mocks/fetch.vitest.test.mjs"),
    );
    let run = turbo_test(
        &p.dir,
        &[
            "--compat",
            "vitest",
            "--environment",
            "node",
            "--reporter",
            "json",
            "--jobs",
            "1",
        ],
        FLAGS,
    );
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(json_report(&run)["numPassedTests"], 6, "{}", run.all());
}

#[test]
fn adapters_stay_off_without_explicit_flag() {
    let p = Project::new("plugin-mocks-disabled");
    p.file("off.test.cjs", r#"
const names = ['jest-date-mock','jest-localstorage-mock','jest-fetch-mock','vitest-fetch-mock','@fetch-mock/vitest'];
test('no adapter resolves with disabled flags',()=>{
 for(const name of names) expect(()=>require(name)).toThrow();
 expect(Date.__OriginalDate__).toBeUndefined();
 expect(globalThis.fetchMock).toBeUndefined();
});
"#);
    let run = turbo_test(
        &p.dir,
        &["--environment", "node", "--reporter", "json"],
        &[
            ("TURBO_DATE_MOCK", "0"),
            ("TURBO_STORAGE_MOCK", "false"),
            ("TURBO_FETCH_MOCK", "0"),
        ],
    );
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(json_report(&run)["numPassedTests"], 1, "{}", run.all());
}

#[test]
fn installed_packages_win_with_flags_enabled() {
    let p = Project::new("plugin-mocks-installed");
    for name in [
        "jest-date-mock",
        "jest-localstorage-mock",
        "jest-fetch-mock",
        "vitest-fetch-mock",
        "@fetch-mock/vitest",
    ] {
        p.file(
            &format!("node_modules/{name}/package.json"),
            r#"{"main":"index.cjs"}"#,
        );
        p.file(
            &format!("node_modules/{name}/index.cjs"),
            "module.exports={installed:true};",
        );
    }
    p.file("installed.test.cjs", r#"
test('explicit opt-in never shadows installed versions',()=>{
 for(const name of ['jest-date-mock','jest-localstorage-mock','jest-fetch-mock','vitest-fetch-mock','@fetch-mock/vitest']) expect(require(name)).toEqual({installed:true});
 expect(Date.__OriginalDate__).toBeUndefined();
});
"#);
    let run = turbo_test(
        &p.dir,
        &["--environment", "node", "--reporter", "json"],
        FLAGS,
    );
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(json_report(&run)["numPassedTests"], 1, "{}", run.all());
}

#[test]
fn file_reset_rebuilds_adapter_clock_and_storage_state() {
    let p = Project::new("plugin-mocks-isolation");
    for name in ["a", "b"] {
        p.file(
            &format!("{name}.test.cjs"),
            r#"
const clock = require('jest-date-mock'); require('jest-localstorage-mock');
test('file starts with clean adapter state',()=>{
 expect(Date.now()).toBeGreaterThan(1000000000);
 expect(localStorage.length).toBe(0);
 clock.advanceTo(17);localStorage.setItem('leak','no');
});
"#,
        );
    }
    let mut flags = FLAGS.to_vec();
    flags.push(("TURBO_REUSE_ISOLATE", "1"));
    let run = turbo_test(
        &p.dir,
        &["--environment", "node", "--reporter", "json", "--jobs", "1"],
        &flags,
    );
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(json_report(&run)["numPassedTests"], 2, "{}", run.all());
}
