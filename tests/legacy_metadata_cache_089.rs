//! Native ESM maps cover authored branches despite cache order and loader rewrites.
#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

const SOURCE: &str = "export const first = 7; export function unicodeBranch(yes: boolean) { const icon = '😀'; if (yes) { return icon; } else { return 'never'; } }\n\
import * as legacy from './legacy.cjs'; import { Shape } from './types';\n\
Reflect.metadata=(key,value)=>(target)=>{target[key]=value;};\n\
function tag(target: Function) {}\n\
@tag\n\
export class Service {\n\
 constructor(public value: number) {}\n\
 branch(yes: boolean) { if (yes) { return this.value; } else { return -100; } }\n\
 never() { return 'unused'; }\n\
}\n\
export function parameterType() {return Service['design:paramtypes']?.[0];}\n\
export const directory = __dirname; export const filename = __filename; export const answer = legacy.answer; export function shapeValue(value: Shape) { return value.value; }\n";
const TEST: &str = "import {Service,parameterType,first,unicodeBranch,directory,filename,answer,shapeValue} from './service'; test('metadata and one arm',()=>{expect(parameterType()).toBe(Number);expect(new Service(42).branch(true)).toBe(42);expect(first).toBe(7);expect(unicodeBranch(true)).toBe('😀');expect(directory.startsWith('/')).toBe(true);expect(filename.endsWith('/service.ts')).toBe(true);expect(answer).toBe(42);expect(shapeValue({value:23})).toBe(23);});";

fn project(typescript: bool) -> Project {
    let p = Project::new("native-esm-metadata-cache-089");
    p.with_esbuild();
    if typescript {
        p.with_typescript();
    }
    p.file("package.json", r#"{"type":"module"}"#);
    p.file(
        "vitest.config.cjs",
        "module.exports={test:{environment:'node'}};",
    );
    p.file("tsconfig.json", r#"{"compilerOptions":{"module":"ESNext","experimentalDecorators":true,"emitDecoratorMetadata":true,"target":"ES2021"}}"#);
    p.file("service.ts", SOURCE);
    p.file("legacy.cjs", "exports.answer = 42;\n");
    p.file("types.ts", "export interface Shape { value: number }\n");
    p.file("service.test.ts", TEST);
    p
}

fn assert_coverage(lcov: &str) {
    for line in [1, 8] {
        assert!(
            lcov.contains(&format!("BRDA:{line},")),
            "missing decision line{line}: {lcov}"
        );
        let arms: Vec<_> = lcov
            .lines()
            .filter(|entry| entry.starts_with(&format!("BRDA:{line},")))
            .collect();
        assert_eq!(arms.len(), 2, "line{line}: {lcov}");
        assert!(arms[0].ends_with(",0,1"), "true arm must run once: {lcov}");
        assert!(
            arms[1].ends_with(",1,0"),
            "unexecuted else must stay zero: {lcov}"
        );
    }
    assert!(
        lcov.contains("FNDA:0,never\n"),
        "unused method credited: {lcov}"
    );
    assert!(
        lcov.lines()
            .any(|entry| entry.starts_with("DA:1,") && entry != "DA:1,0"),
        "authored first line lost: {lcov}"
    );
    let largest_line = lcov
        .lines()
        .filter_map(|line| line.strip_prefix("DA:"))
        .map(|entry| entry.split(',').next().unwrap().parse::<usize>().unwrap())
        .max()
        .unwrap();
    assert!(
        largest_line <= SOURCE.lines().count(),
        "lowered JS lines leaked into TS: {lcov}"
    );
}

fn check_orders(typescript: bool) {
    let p = project(typescript);
    let plain_cache = p.path("plain-first");
    let cov_cache = p.path("coverage-first");
    let mut baseline = None;
    for (index, cache, coverage) in [
        (0, &cov_cache, true),
        (1, &plain_cache, false),
        (2, &plain_cache, true),
        (3, &plain_cache, true),
        (4, &cov_cache, false),
        (5, &cov_cache, true),
    ] {
        let cache = cache.to_str().unwrap();
        let report = format!("report-{index}");
        let mut args = vec!["--reporter", "json"];
        if coverage {
            args.extend([
                "--coverage",
                "--coverage-include",
                "service.ts",
                "--coverage-reporter",
                "json-summary,lcov",
                "--coverage-dir",
                &report,
            ]);
        }
        let run = turbo_test(
            &p.dir,
            &args,
            &[
                ("TURBO_NO_MR", "1"),
                ("TURBO_NO_BUNDLE", "1"),
                ("TURBO_CACHE_DIR", cache),
            ],
        );
        assert_eq!(
            run.code,
            Some(0),
            "ts={typescript} index={index}: {}",
            run.all()
        );
        assert_eq!(json_report(&run)["numPassedTests"], 1, "{}", run.all());
        if coverage {
            let lcov = std::fs::read_to_string(p.path(&format!("{report}/lcov.info"))).unwrap();
            assert_coverage(&lcov);
            if let Some(expected) = &baseline {
                assert_eq!(&lcov, expected, "cache order changed counts: index={index}");
            } else {
                baseline = Some(lcov);
            }
        }
    }
    let run = turbo_test(
        &p.dir,
        &[
            "--coverage",
            "--coverage-include",
            "service.ts",
            "--coverage-reporter",
            "json-summary,lcov",
            "--coverage-dir",
            "default-report",
            "--reporter",
            "json",
        ],
        &[],
    );
    assert_eq!(
        run.code,
        Some(0),
        "default CJS must retain metadata coverage: {}",
        run.all()
    );
    assert_eq!(json_report(&run)["numPassedTests"], 1, "{}", run.all());
    assert_coverage(&std::fs::read_to_string(p.path("default-report/lcov.info")).unwrap());
}

#[test]
fn typescript_native_esm_metadata_coverage_survives_both_cache_orders_and_rewrites() {
    check_orders(true);
}

#[test]
fn oxc_native_esm_metadata_coverage_survives_both_cache_orders_and_rewrites() {
    check_orders(false);
}

#[test]
fn native_esm_mock_default_read_guard_preserves_unexecuted_else() {
    let p = Project::new("native-esm-metadata-mock-map-089");
    p.with_esbuild().with_typescript();
    p.file("package.json", r#"{"type":"module"}"#);
    p.file(
        "vitest.config.cjs",
        "module.exports={test:{environment:'node'}};",
    );
    p.file("tsconfig.json", r#"{"compilerOptions":{"module":"ESNext","experimentalDecorators":true,"emitDecoratorMetadata":true,"target":"ES2021"}}"#);
    p.file(
        "dep.ts",
        "export default {value: -1}; export const named = -2;\n",
    );
    p.file("guarded.ts", "import missing, {named} from './dep';\nReflect.metadata=(key,value)=>(target)=>{target[key]=value;};\nfunction tag(target: Function) {}\n@tag\nexport class Service {}\nexport function guarded(yes: boolean) { if (yes) { return named; } else { return missing.value; } }\nexport function never() { return 'unused'; }\n");
    p.file("guarded.test.ts", "vi.mock('./dep',()=>({named:42})); import * as subject from './guarded'; test('one guarded arm',()=>{ const spy=vi.spyOn(subject,'guarded'); expect(subject.guarded(true)).toBe(42); expect(spy).toHaveBeenCalledOnce(); });");
    let run = turbo_test(
        &p.dir,
        &[
            "--coverage",
            "--coverage-include",
            "guarded.ts",
            "--coverage-reporter",
            "json-summary,lcov",
            "--reporter",
            "json",
        ],
        &[("TURBO_NO_MR", "1"), ("TURBO_NO_BUNDLE", "1")],
    );
    assert_eq!(run.code, Some(0), "{}", run.all());
    assert_eq!(json_report(&run)["numPassedTests"], 1, "{}", run.all());
    let lcov = std::fs::read_to_string(p.path("coverage/lcov.info")).unwrap();
    assert!(
        lcov.contains("BRDA:6,0,0,1\n"),
        "executed mock arm lost: {lcov}"
    );
    assert!(
        lcov.contains("BRDA:6,0,1,0\n"),
        "missing-default guard credited unrun else: {lcov}"
    );
    assert!(
        lcov.contains("FNDA:0,never\n"),
        "unused function credited: {lcov}"
    );
}
