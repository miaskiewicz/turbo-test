//! Independent regressions for stream and coverage compatibility in 0.8.9.
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

#[test]
fn async_iterator_destroy_and_transform_error_are_node_compatible() {
    let p = Project::new("iterator-089");
    p.file(
        "jest.config.cjs",
        "module.exports = { testEnvironment: 'node' };",
    );
    p.file(
        "iterator.test.cjs",
        include_str!("data/compat-089/iterator-destroy.cjs"),
    );
    p.file(
        "zlib.test.cjs",
        include_str!("data/compat-089/zlib-error.cjs"),
    );
    let run = turbo_test(&p.dir, &["--reporter", "json"], &[]);
    let report = json_report(&run);
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(report["numPassedTests"], 3, "{}", run.all());
}

#[test]
fn decorator_metadata_is_preserved_when_collecting_coverage() {
    for jest in [true, false] {
        metadata_coverage_framework(jest);
    }
}

fn metadata_coverage_framework(jest: bool) {
    let p = Project::new("metadata-coverage-089");
    p.with_esbuild().with_typescript();
    p.file("package.json", "{}");
    p.file(
        if jest {
            "jest.config.cjs"
        } else {
            "vitest.config.cjs"
        },
        if jest {
            "module.exports = { testEnvironment: 'node' };"
        } else {
            "module.exports = { test: { environment: 'node' } };"
        },
    );
    p.file("tsconfig.json", r#"{"compilerOptions":{"module":"CommonJS","experimentalDecorators":true,"emitDecoratorMetadata":true,"target":"ES2021"}}"#);
    p.file("dependency.ts", "export class Dependency { value = 42; }");
    p.file(
        "service.ts",
        r#"
import { Dependency } from './dependency';
Reflect.metadata = (key, value) => (target) => { target[key] = value; };
function injectable(target) {}
@injectable
export class Service {
  constructor(public dependency: Dependency) {}
  result(positive: boolean) { return positive ? this.dependency.value : -1; }
}
export function parameterType() { return Service['design:paramtypes']?.[0]; }
"#,
    );
    p.file(
        "metadata.test.ts",
        r#"
import { Dependency } from './dependency';
import { Service, parameterType } from './service';
test('constructor type identity survives coverage', () => {
 expect(parameterType()).toBe(Dependency);
 expect(new Service(new Dependency()).result(true)).toBe(42);
});
"#,
    );
    for coverage in [false, true] {
        let mut args = vec!["--reporter", "json"];
        if coverage {
            args.extend([
                "--coverage",
                "--coverage-include",
                "service.ts",
                "--coverage-reporter",
                "json-summary,lcov",
            ]);
        }
        let run = turbo_test(&p.dir, &args, &[]);
        assert_eq!(run.code, Some(0), "coverage={coverage}: {}", run.all());
        assert_eq!(json_report(&run)["numPassedTests"], 1, "{}", run.all());
        if coverage {
            let summary: serde_json::Value = serde_json::from_str(
                &std::fs::read_to_string(p.dir.join("coverage/coverage-summary.json")).unwrap(),
            )
            .unwrap();
            for metric in ["lines", "functions", "branches", "statements"] {
                assert!(
                    summary["total"][metric]["total"].as_u64().unwrap() > 0,
                    "{summary}"
                );
            }
        }
    }
}

#[test]
fn real_query_cancellation_distinguishes_observed_and_dropped_promises() {
    let package = common::repo_root().join("node_modules/@tanstack/query-core");
    let package = serde_json::to_string(&package.to_string_lossy()).unwrap();
    for observed in [true, false] {
        let p = Project::new("query-cancellation-089");
        p.file(
            "vitest.config.cjs",
            "module.exports = { test: { environment: 'node' } };",
        );
        p.file("cancel.test.cjs", &format!(r#"
const {{ QueryClient, isCancelledError }} = require({package});
test('query cancellation keeps native promise semantics', async () => {{
 const client = new QueryClient({{ defaultOptions: {{ queries: {{ retry: false, gcTime: Infinity }} }} }});
 const pending = client.fetchQuery({{ queryKey: ['probe'], queryFn: () => new Promise(() => {{}}) }});
 const outcome = {observed} ? pending.then(() => null, error => error) : null;
 await client.cancelQueries();
 if ({observed}) expect(isCancelledError(await outcome)).toBe(true);
 expect(client.getQueryState(['probe']).fetchStatus).toBe('idle');
 client.clear();
}});
"#));
        let run = turbo_test(&p.dir, &["--reporter", "json"], &[]);
        assert_eq!(
            run.code,
            Some(if observed { 0 } else { 1 }),
            "observed={observed}: {}",
            run.all()
        );
        let report = json_report(&run);
        assert_eq!(report["numPassedTests"], 1, "{}", run.all());
        if !observed {
            assert!(run.all().contains("CancelledError"), "{}", run.all());
        }
    }
}

#[test]
fn coverage_keeps_package_subpath_context_identity() {
    let p = Project::new("coverage-singleton-089");
    p.with_esbuild();
    p.file(
        "jest.config.cjs",
        "module.exports = { testEnvironment: 'node' };",
    );
    p.file(
        "node_modules/context-fixture/package.json",
        r#"{"name":"context-fixture","main":"index.js"}"#,
    );
    p.file(
        "node_modules/context-fixture/index.js",
        "exports.context = require('./context.js').context;",
    );
    p.file(
        "node_modules/context-fixture/context.js",
        "exports.context = { id: 1 };",
    );
    p.file(
        "app.js",
        "exports.get = () => require('context-fixture').context;",
    );
    p.file("identity.test.cjs", "test('subpath identity',()=>{expect(require('./app').get()).toBe(require('context-fixture/context.js').context)});");
    let run = turbo_test(
        &p.dir,
        &[
            "--coverage",
            "--coverage-include",
            "app.js",
            "--coverage-reporter",
            "json-summary",
            "--reporter",
            "json",
        ],
        &[],
    );
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(json_report(&run)["numPassedTests"], 1, "{}", run.all());
}
