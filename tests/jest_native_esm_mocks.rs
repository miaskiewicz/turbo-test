#![cfg(unix)]
mod common;
use common::{json_report, turbo_test, Project};

#[test]
fn native_esm_factories_have_an_independent_lazy_namespace_registry() {
    for environment in ["node", "jsdom"] {
        let p = Project::new(&format!("jest-native-esm-{environment}"));
        p.file("package.json", r#"{"private":true}"#);
        p.file(
            "jest.config.cjs",
            "module.exports={testEnvironment:'node',transform:{}};",
        );
        p.file(
            "native-esm.test.cjs",
            include_str!("data/jest_native_esm/native-esm.test.cjs"),
        );
        p.file(
            "target.cjs",
            include_str!("data/jest_native_esm/target.cjs"),
        );
        p.file("tla.mjs", include_str!("data/jest_native_esm/tla.mjs"));
        p.file(
            "subject.mjs",
            include_str!("data/jest_native_esm/subject.mjs"),
        );
        p.file(
            "unrelated.mjs",
            include_str!("data/jest_native_esm/unrelated.mjs"),
        );
        p.file(
            "require-wrapper.cjs",
            include_str!("data/jest_native_esm/require-wrapper.cjs"),
        );
        p.file(
            "require-subject.mjs",
            include_str!("data/jest_native_esm/require-subject.mjs"),
        );
        p.file(
            "cycle-a.mjs",
            include_str!("data/jest_native_esm/cycle-a.mjs"),
        );
        p.file(
            "cycle-b.mjs",
            include_str!("data/jest_native_esm/cycle-b.mjs"),
        );
        let result = turbo_test(
            &p.dir,
            &[
                "--environment",
                environment,
                "--jobs",
                "1",
                "--reporter",
                "json",
            ],
            &[],
        );
        assert_eq!(result.code, Some(0), "{environment}: {}", result.all());
        let report = json_report(&result);
        assert_eq!(
            report["numPassedTests"],
            16,
            "{environment}: {}",
            result.all()
        );
        assert_eq!(
            report["numFailedTests"],
            0,
            "{environment}: {}",
            result.all()
        );
    }
}

#[test]
fn implicit_ts_commonjs_imports_use_cjs_mocks_in_node_and_dom() {
    for environment in ["node", "jsdom"] {
        let p = Project::new(&format!("jest-default-ts-module-{environment}"));
        p.file("package.json", r#"{"private":true}"#);
        p.file(
            "jest.config.cjs",
            &format!("module.exports={{testEnvironment:'{environment}'}};"),
        );
        p.file(
            "default-module.test.ts",
            include_str!("data/jest_native_esm/default-module.test.ts"),
        );
        let result = turbo_test(
            &p.dir,
            &[
                "--environment",
                environment,
                "--jobs",
                "1",
                "--reporter",
                "json",
            ],
            &[],
        );
        assert_eq!(result.code, Some(0), "{environment}: {}", result.all());
        let report = json_report(&result);
        assert_eq!(
            report["numPassedTests"],
            2,
            "{environment}: {}",
            result.all()
        );
        assert_eq!(
            report["numFailedTests"],
            0,
            "{environment}: {}",
            result.all()
        );
    }
}

#[test]
fn explicit_ts_import_star_preserves_marked_identity_and_default_contract() {
    for environment in ["node", "jsdom"] {
        let p = Project::new(&format!("jest-import-star-{environment}"));
        p.file("package.json", r#"{"private":true}"#);
        p.file(
            "tsconfig.json",
            r#"{"compilerOptions":{"module":"CommonJS","esModuleInterop":true}}"#,
        );
        p.file(
            "jest.config.cjs",
            &format!("module.exports={{testEnvironment:'{environment}'}};"),
        );
        p.file(
            "import-star.test.ts",
            include_str!("data/jest_native_esm/import-star.test.ts"),
        );
        let result = turbo_test(
            &p.dir,
            &[
                "--environment",
                environment,
                "--jobs",
                "1",
                "--reporter",
                "json",
            ],
            &[],
        );
        assert_eq!(result.code, Some(0), "{environment}: {}", result.all());
        let report = json_report(&result);
        assert_eq!(
            report["numPassedTests"],
            4,
            "{environment}: {}",
            result.all()
        );
        assert_eq!(
            report["numFailedTests"],
            0,
            "{environment}: {}",
            result.all()
        );
    }
}
