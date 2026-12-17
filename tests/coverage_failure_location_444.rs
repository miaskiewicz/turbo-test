//! Under `--coverage` a failing assertion's reported line:column must match the position the
//! same spec reports without `--coverage` (turbo-test#444). Pre-existing: the esbuild path (used
//! for every file under coverage) emitted an inline source map but never fed it to the failure
//! frame mapping, so a failure pointed at the esbuild output's line/column instead of the .ts
//! source's (e.g. 5:36 instead of 4:17).
#![cfg(unix)]
mod common;
use common::{turbo_test, Project};

/// A spec with no mocks whose assertion fails on a known line/column.
const TS: &str = "\
import { expect, test } from 'vitest';
test('fails', () => {
  const value = 123;
  expect(value).toBe(456);
});
";

/// Grab the first `pkg.test.ts:<line>:<col>` frame location from the full run output.
fn frame_line(r: &common::Run) -> String {
    let out = format!("{}\n{}", r.stdout, r.stderr);
    let needle = "pkg.test.ts:";
    let start = out
        .match_indices(needle)
        .find(|(i, _)| out[i + needle.len()..].starts_with(|c: char| c.is_ascii_digit()))
        .unwrap_or_else(|| panic!("no frame line in:\n{out}"))
        .0;
    let rest = &out[start..];
    let end = rest
        .find(|c: char| !matches!(c, 'p'..='z' | 'a'..='o' | '.' | ':' | '0'..='9'))
        .unwrap_or(rest.len());
    rest[..end].to_string()
}

#[test]
fn coverage_reports_same_failure_position_as_without_coverage() {
    let p = Project::new("cov-fail-444");
    p.with_esbuild();
    p.file("pkg.test.ts", TS);

    let env = &[("TURBO_LEGACY_REPORTER", "0"), ("NO_COLOR", "1")];
    let plain = turbo_test(&p.dir, &[], env);
    let covered = turbo_test(&p.dir, &["--coverage"], env);
    assert_eq!(plain.code, Some(1), "{}", plain.all());
    assert_eq!(covered.code, Some(1), "{}", covered.all());

    let plain_at = frame_line(&plain);
    let covered_at = frame_line(&covered);
    assert_eq!(
        plain_at,
        "pkg.test.ts:4:17",
        "no-coverage oracle: {}",
        plain.all()
    );
    assert_eq!(
        covered_at,
        plain_at,
        "coverage frame drifted from the no-coverage source position:\n{}",
        covered.all()
    );
}

#[test]
fn native_esm_coverage_preserves_failure_position_on_cold_and_warm_cache() {
    let p = Project::new("cov-native-esm-fail-444");
    p.with_esbuild();
    p.file("package.json", r#"{"type":"module"}"#);
    p.file(
        "vitest.config.cjs",
        "module.exports={test:{environment:'node'}};",
    );
    let typed = TS
        .replace("const value = 123", "const value: number = 123")
        .replace("expect(value)", "expect(value as number)");
    p.file("pkg.test.ts", &typed);
    let env = &[
        ("TURBO_LEGACY_REPORTER", "0"),
        ("NO_COLOR", "1"),
        ("TURBO_NO_MR", "1"),
        ("TURBO_NO_BUNDLE", "1"),
    ];
    let plain = turbo_test(&p.dir, &[], env);
    assert_eq!(plain.code, Some(1), "{}", plain.all());
    assert_eq!(frame_line(&plain), "pkg.test.ts:4:27", "{}", plain.all());
    for _ in 0..2 {
        let covered = turbo_test(&p.dir, &["--coverage"], env);
        assert_eq!(covered.code, Some(1), "{}", covered.all());
        assert_eq!(
            frame_line(&covered),
            frame_line(&plain),
            "native ESM covered failure frame drifted: {}",
            covered.all()
        );
    }
}

#[test]
fn opted_in_transforms_keep_authored_failure_frames_on_cold_warm_and_coverage_runs() {
    let p = Project::new("compat-source-frames-492");
    p.with_esbuild().with_typescript();
    p.file("package.json", "{}");
    p.file(
        "jest.config.cjs",
        "module.exports={testEnvironment:'node'};",
    );
    p.file(
        "tsconfig.json",
        r#"{"compilerOptions":{"target":"ES2021"}}"#,
    );
    p.file("pkg.test.ts", TS);
    for flag in ["TURBO_TS_JEST_COMPAT", "TURBO_VITE_COMPAT"] {
        let env = [
            ("TURBO_LEGACY_REPORTER", "0"),
            ("NO_COLOR", "1"),
            (flag, "1"),
        ];
        for arguments in [&[][..], &[][..], &["--coverage"][..], &["--coverage"][..]] {
            let result = turbo_test(&p.dir, arguments, &env);
            assert_eq!(result.code, Some(1), "{flag}: {}", result.all());
            assert_eq!(
                frame_line(&result),
                "pkg.test.ts:4:17",
                "{flag}: {}",
                result.all()
            );
        }
    }
}

#[test]
fn opted_in_transforms_map_imported_module_failure_frames_too() {
    let p = Project::new("compat-module-frames-492");
    p.with_esbuild().with_typescript();
    p.file("package.json", "{}");
    p.file(
        "jest.config.cjs",
        "module.exports={testEnvironment:'node'};",
    );
    p.file(
        "tsconfig.json",
        r#"{"compilerOptions":{"target":"ES2021"}}"#,
    );
    p.file("helper.ts", "export function fail() {\n  const value: number = 123;\n  throw new Error('module failure ' + value);\n}\n");
    p.file(
        "pkg.test.ts",
        "import {fail} from './helper';\ntest('helper failure',()=>fail());\n",
    );
    for flag in ["TURBO_TS_JEST_COMPAT", "TURBO_VITE_COMPAT"] {
        let env = [
            ("TURBO_LEGACY_REPORTER", "0"),
            ("NO_COLOR", "1"),
            (flag, "1"),
        ];
        for arguments in [&[][..], &[][..], &["--coverage"][..]] {
            let result = turbo_test(&p.dir, arguments, &env);
            assert_eq!(result.code, Some(1), "{flag}: {}", result.all());
            assert!(
                result.all().contains("helper.ts:3:9"),
                "{flag}: {}",
                result.all()
            );
        }
    }
}

#[test]
fn opted_in_metadata_lowering_keeps_imported_throw_position() {
    let p = Project::new("compat-metadata-frames-492");
    p.with_esbuild().with_typescript();
    p.file("package.json", "{}");
    p.file(
        "jest.config.cjs",
        "module.exports={testEnvironment:'node'};",
    );
    p.file("tsconfig.json", r#"{"compilerOptions":{"target":"ES2021","module":"CommonJS","experimentalDecorators":true,"emitDecoratorMetadata":true}}"#);
    p.file("helper.ts", "Reflect.metadata=(key,value)=>(target)=>{target[key]=value;};\nfunction tag(target: Function) {}\n@tag\nexport class Service {\n  fail() {\n    throw new Error('decorator failure');\n  }\n}\n");
    p.file(
        "pkg.test.ts",
        "import {Service} from './helper';\ntest('decorator failure',()=>new Service().fail());\n",
    );
    for flag in ["TURBO_TS_JEST_COMPAT", "TURBO_VITE_COMPAT"] {
        let env = [
            ("TURBO_LEGACY_REPORTER", "0"),
            ("NO_COLOR", "1"),
            (flag, "1"),
        ];
        for arguments in [&[][..], &[][..], &["--coverage"][..]] {
            let result = turbo_test(&p.dir, arguments, &env);
            assert_eq!(result.code, Some(1), "{flag}: {}", result.all());
            assert!(
                result.all().contains("helper.ts:6:11"),
                "{flag}: {}",
                result.all()
            );
        }
    }
}
