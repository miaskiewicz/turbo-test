//! Inline legacy decorators retain runtime metadata in Node Jest and Vitest projects.
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

const SOURCE: &str = "Reflect.metadata = (key, value) => (target) => { target[key] = value; }; function tag(target: Function) {} @tag export class Service { constructor(public value: number) {} } export function parameterType() { return Service['design:paramtypes']?.[0]; }\n";

#[test]
fn same_line_class_decorator_emits_metadata_with_and_without_coverage() {
    for jest in [true, false] {
        let p = Project::new("inline-decorator-089");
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
        p.file("service.ts", SOURCE);
        p.file("service.test.ts", "import {Service,parameterType} from './service'; test('inline metadata',()=>{expect(parameterType()).toBe(Number);expect(new Service(42).value).toBe(42);});");
        for coverage in [false, true] {
            check(&p, coverage);
        }
    }
}
fn check(p: &Project, coverage: bool) {
    let mut args = vec!["--reporter", "json"];
    if coverage {
        args.extend([
            "--coverage",
            "--coverage-include",
            "service.ts",
            "--coverage-reporter",
            "json-summary",
        ]);
    }
    let run = turbo_test(&p.dir, &args, &[]);
    assert_eq!(run.code, Some(0), "coverage={coverage}: {}", run.all());
    assert_eq!(json_report(&run)["numPassedTests"], 1, "{}", run.all());
}
