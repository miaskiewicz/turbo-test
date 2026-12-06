//! Vitest's explicit run-error opt-out never hides test or Jest task failures.
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

fn check(environment: &str, jest: bool, enabled: bool, flags: &[&str], failing: bool, code: i32) {
    let p = Project::new("unhandled-optout-089");
    p.file(
        if jest { "jest.config.cjs" } else { "vitest.config.cjs" },
        &format!("module.exports = {{test: {{dangerouslyIgnoreUnhandledErrors: {enabled}}}, dangerouslyIgnoreUnhandledErrors: {enabled}}};"),
    );
    let package = common::repo_root().join("node_modules/@tanstack/query-core");
    let package = serde_json::to_string(&package.to_string_lossy()).unwrap();
    p.file("cancel.test.cjs", &format!(r#"
const {{QueryClient}} = require({package});
test('abandoned fetch still emits its run diagnostic', async () => {{
 const client = new QueryClient();
 const query = client.getQueryCache().build(client, {{queryKey:['probe'],queryFn:()=>new Promise(()=>{{}})}});
 void query.fetch();
 await query.cancel({{revert:true}});
 client.getQueryCache().remove(query);
 expect(true).toBe({});
}});
"#, !failing));
    let mut args = vec![
        "--environment",
        environment,
        "--jobs",
        "1",
        "--reporter",
        "json",
    ];
    args.extend_from_slice(flags);
    let run = turbo_test(&p.dir, &args, &[]);
    assert_eq!(run.code, Some(code), "{}", run.all());
    let report = json_report(&run);
    let failed = failing || jest;
    assert_eq!(
        report["numPassedTests"],
        u32::from(!failed),
        "{}",
        run.all()
    );
    assert_eq!(report["numFailedTests"], u32::from(failed), "{}", run.all());
    assert!(run.all().contains("CancelledError"), "{}", run.all());
}

#[test]
fn vitest_run_error_opt_out_config_cli_and_negative_forms_match() {
    for environment in ["node", "jsdom"] {
        for (enabled, flags, code) in [
            (false, vec![], 1),
            (true, vec![], 0),
            (false, vec!["--dangerouslyIgnoreUnhandledErrors"], 0),
            (false, vec!["--dangerouslyIgnoreUnhandledErrors=true"], 0),
            (true, vec!["--dangerouslyIgnoreUnhandledErrors=false"], 1),
            (true, vec!["--no-dangerouslyIgnoreUnhandledErrors"], 1),
        ] {
            check(environment, false, enabled, &flags, false, code);
        }
    }
}

#[test]
fn opt_out_preserves_assertion_and_jest_task_failures() {
    for environment in ["node", "jsdom"] {
        check(environment, false, true, &[], true, 1);
        check(
            environment,
            true,
            true,
            &["--dangerouslyIgnoreUnhandledErrors"],
            false,
            1,
        );
    }
}
