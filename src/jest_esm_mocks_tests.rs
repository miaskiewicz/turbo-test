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

#[test]
fn dependency_scan_keeps_value_reexports_and_handles_missing_sources() {
    let root = project("node", None);
    let source = root.join("exports.mjs");
    std::fs::write(&source, "import './side.mjs'; export * from './all.mjs'; export {x} from './named.mjs'; export const local = 1;").unwrap();
    assert_eq!(
        direct_dependencies(&source),
        ["./side.mjs", "./all.mjs", "./named.mjs"]
    );
    assert!(direct_dependencies(&root.join("missing.mjs")).is_empty());
    assert!(direct_dependencies(&root.join("missing.cjs")).is_empty());
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn namespace_link_failure_retains_the_original_resolver_error() {
    init_v8();
    let params = framework_snapshot().create_params();
    let isolate = &mut v8::Isolate::new(params);
    v8::scope!(let scope, isolate);
    let context = v8::Context::new(scope, Default::default());
    let scope = &mut v8::ContextScope::new(scope, context);
    let root = project("node", None);
    let entry = root.join("entry.mjs");
    let code = v8::String::new(
        scope,
        "import './missing-dependency.mjs'; export const answer = 42;",
    )
    .unwrap();
    let name = v8::String::new(scope, entry.to_str().unwrap()).unwrap();
    let origin = module_origin(scope, name);
    let mut source = v8::script_compiler::Source::new(code, Some(&origin));
    let module = compile_graph_module(scope, &entry, &mut source).unwrap();
    REGISTRY.with(|registry| {
        registry
            .borrow_mut()
            .path_by_hash
            .insert(module.get_identity_hash().get(), entry)
    });
    let setup = v8::String::new(scope, "process.env = new Proxy({}, {get(){throw new Error('resolver environment unavailable');}});").unwrap();
    v8::Script::compile(scope, setup, None)
        .unwrap()
        .run(scope)
        .unwrap();
    {
        let tc = std::pin::pin!(v8::TryCatch::new(scope));
        let tc = &mut tc.init();
        assert!(evaluate_namespace(tc, module).is_none());
        assert!(tc.has_caught());
        assert!(tc
            .exception()
            .unwrap()
            .to_rust_string_lossy(tc)
            .contains("resolver environment unavailable"));
    }
    REGISTRY.with(|registry| registry.borrow_mut().path_by_hash.clear());
    std::fs::remove_dir_all(root).unwrap();
}
