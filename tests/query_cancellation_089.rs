//! Real query cancellation keeps Jest task ownership and Vitest run-error accounting.
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

fn check(jest: bool, environment: &str, observed: bool) {
    let p = Project::new("query-cancellation-accounting-089");
    p.file(
        if jest {
            "jest.config.cjs"
        } else {
            "vitest.config.cjs"
        },
        "module.exports = {};",
    );
    let package = common::repo_root().join("node_modules/@tanstack/query-core");
    let package = serde_json::to_string(&package.to_string_lossy()).unwrap();
    p.file("cancellation.test.cjs", &format!(r#"
const {{ QueryClient, isCancelledError }} = require({package});
test('query cancellation is observed only when the caller handles it', async () => {{
 const client = new QueryClient({{ defaultOptions: {{ queries: {{ retry: false, gcTime: Infinity }} }} }});
 const pending = client.fetchQuery({{ queryKey: ['probe'], queryFn: () => new Promise(() => {{}}) }});
 const outcome = {observed} ? pending.then(() => null, error => error) : null;
 await client.cancelQueries();
 if ({observed}) {{
  const cancellation = await outcome;
  expect(isCancelledError(cancellation)).toBe(true);
  expect(cancellation.revert).toBe(true);
 }}
 expect(client.getQueryState(['probe']).fetchStatus).toBe('idle');
 client.clear();
}});
"#));
    let run = turbo_test(
        &p.dir,
        &["--environment", environment, "--reporter", "json"],
        &[],
    );
    let (passed, failed) = if jest && !observed { (0, 1) } else { (1, 0) };
    assert_eq!(
        run.code,
        Some(i32::from(!observed)),
        "jest={jest}, env={environment}, observed={observed}: {}",
        run.all()
    );
    let report = json_report(&run);
    assert_eq!(report["numPassedTests"], passed, "{}", run.all());
    assert_eq!(report["numFailedTests"], failed, "{}", run.all());
    if !observed {
        assert!(run.all().contains("CancelledError"), "{}", run.all());
    }
}

#[test]
fn real_query_cancellation_preserves_jest_node_and_dom_task_errors() {
    for environment in ["node", "jsdom"] {
        for observed in [true, false] {
            check(true, environment, observed);
        }
    }
}

#[test]
fn real_query_cancellation_preserves_vitest_dom_run_errors() {
    for observed in [true, false] {
        check(false, "jsdom", observed);
    }
}
