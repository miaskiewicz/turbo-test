use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};

fn project(environment: &str, config: Option<&str>) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let root = std::env::temp_dir().join(format!(
        "turbo-jest-esm-context-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("package.json"), r#"{"private":true}"#).unwrap();
    std::fs::write(
        root.join("jest.config.cjs"),
        format!("module.exports={{testEnvironment:'{environment}'}};"),
    )
    .unwrap();
    if let Some(config) = config {
        std::fs::write(root.join("tsconfig.json"), config).unwrap();
    }
    root
}

#[test]
fn implicit_typescript_commonjs_does_not_depend_on_jest_dom_environment() {
    for environment in ["node", "jsdom"] {
        for config in [None, Some("{}")] {
            let root = project(environment, config);
            for extension in ["ts", "tsx", "cts"] {
                assert!(
                    commonjs_typescript(&root.join(format!("test.{extension}"))),
                    "{environment}/{extension}"
                );
            }
            for extension in ["js", "cjs", "mjs", "mts"] {
                assert!(
                    !commonjs_typescript(&root.join(format!("test.{extension}"))),
                    "{environment}/{extension}"
                );
            }
            std::fs::remove_dir_all(root).unwrap();
        }
    }
}

#[test]
fn explicit_module_option_remains_authoritative_for_native_import_context() {
    for module in ["CommonJS", "ESNext", "Node16", "NodeNext"] {
        let config = format!(r#"{{"compilerOptions":{{"module":"{module}"}}}}"#);
        let root = project("jsdom", Some(&config));
        assert_eq!(
            commonjs_typescript(&root.join("test.ts")),
            module == "CommonJS",
            "{module}"
        );
        std::fs::remove_dir_all(root).unwrap();
    }
}

#[test]
fn typescript_dynamic_import_honors_explicit_no_interop_only() {
    for (module, interop, expected) in [
        ("CommonJS", "false", "__ttJestCjsRawImport"),
        ("CommonJS", "true", "__ttJestCjsImport"),
        ("ESNext", "false", "__ttJestEsmImport"),
    ] {
        let config =
            format!(r#"{{"compilerOptions":{{"module":"{module}","esModuleInterop":{interop}}}}}"#);
        let root = project("node", Some(&config));
        assert_eq!(import_method(&root.join("test.ts")), expected);
        assert_eq!(import_method(&root.join("test.cjs")), "__ttJestEsmImport");
        std::fs::remove_dir_all(root).unwrap();
    }
    let root = project("node", None);
    assert_eq!(import_method(&root.join("test.ts")), "__ttJestCjsImport");
    std::fs::remove_dir_all(root).unwrap();
}
