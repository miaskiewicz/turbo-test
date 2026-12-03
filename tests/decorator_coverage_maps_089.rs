//! The no-TypeScript decorator fallback must not credit unexecuted source branches.
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

const SOURCE: &str = "function tag(target: Function) {}\n\
Reflect.metadata = (key, value) => (target) => { target[key] = value; };\n\
@tag\n\
export class Service {\n\
  constructor(public value: number) {}\n\
  branch(yes: boolean) {\n\
    if (yes) {\n\
      return this.value;\n\
    } else {\n\
      return -100;\n\
    }\n\
  }\n\
  never() {\n\
    return 'never';\n\
  }\n\
}\n\
export function parameterType() { return Service['design:paramtypes']?.[0]; }\n";

fn project(jest: bool) -> Project {
    let p = Project::new("metadata-fallback-map-089");
    p.with_esbuild();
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
    p.file("service.test.ts", "import {Service,parameterType} from './service'; test('metadata and one branch',()=>{expect(parameterType()).toBe(Number);expect(new Service(42).branch(true)).toBe(42);});");
    assert!(!p.path("node_modules/typescript").exists());
    p
}

#[test]
fn no_typescript_metadata_map_preserves_uncovered_else_and_method() {
    for jest in [true, false] {
        let p = project(jest);
        let run = turbo_test(
            &p.dir,
            &[
                "--coverage",
                "--coverage-include",
                "service.ts",
                "--coverage-reporter",
                "json-summary,lcov",
                "--reporter",
                "json",
            ],
            &[],
        );
        assert_eq!(run.code, Some(0), "jest={jest}: {}", run.all());
        assert_eq!(json_report(&run)["numPassedTests"], 1, "{}", run.all());
        let lcov = std::fs::read_to_string(p.path("coverage/lcov.info")).unwrap();
        assert!(
            lcov.contains("BRDA:7,0,1,0\n"),
            "unexecuted else was credited: {lcov}"
        );
        assert!(
            lcov.contains("FNDA:0,never\n"),
            "unexecuted method was credited: {lcov}"
        );
        let largest_line = lcov
            .lines()
            .filter_map(|line| line.strip_prefix("DA:"))
            .map(|entry| entry.split(',').next().unwrap().parse::<usize>().unwrap())
            .max()
            .unwrap();
        assert!(
            largest_line <= SOURCE.lines().count(),
            "lowered JS lines leaked into TS report: {lcov}"
        );
    }
}

#[test]
fn typescript_namespace_rewrite_preserves_same_line_branch_columns() {
    for jest in [true, false] {
        let p = project(jest);
        p.with_typescript();
        p.file("types.ts", "export interface Shape { value: number }");
        p.file("service.ts", "import { Shape } from './types'; Reflect.metadata = (key, value) => (target) => { target[key] = value; }; function tag(target: Function) {}\n@tag\nexport class Service { constructor(public value: Shape) {} branch(yes: boolean) { if (yes) { return this.value.value; } else { return -100; } } } export function parameterType() { return Service['design:paramtypes']?.[0]; }\n");
        p.file("service.test.ts", "import {Service,parameterType} from './service'; test('one branch',()=>{expect(parameterType()).toBe(Object);expect(new Service({value:42}).branch(true)).toBe(42);});");
        let run = turbo_test(
            &p.dir,
            &[
                "--coverage",
                "--coverage-include",
                "service.ts",
                "--coverage-reporter",
                "json-summary,lcov",
                "--reporter",
                "json",
            ],
            &[],
        );
        assert_eq!(run.code, Some(0), "jest={jest}: {}", run.all());
        let lcov = std::fs::read_to_string(p.path("coverage/lcov.info")).unwrap();
        assert!(
            lcov.contains("BRDA:3,0,0,1\n"),
            "executed branch lost its original column: {lcov}"
        );
        assert!(
            lcov.contains("BRDA:3,0,1,0\n"),
            "unexecuted branch was credited: {lcov}"
        );
    }
}
