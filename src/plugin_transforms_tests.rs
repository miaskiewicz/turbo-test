use super::*;

fn options(text: &str) -> serde_json::Map<String, serde_json::Value> {
    serde_json::from_str::<serde_json::Value>(text)
        .unwrap()
        .as_object()
        .unwrap()
        .clone()
}

#[test]
fn jsx_modes_reject_unknown_and_conflicting_options() {
    assert_eq!(
        react_args_for(&options(
            r#"{"jsxRuntime":"classic","jsxFactory":"h","jsxFragment":"Fragment"}"#
        ))
        .unwrap(),
        [
            "--jsx=transform",
            "--jsx-factory=h",
            "--jsx-fragment=Fragment"
        ]
    );
    assert_eq!(
        react_args_for(&options(r#"{"jsxImportSource":"preact"}"#)).unwrap(),
        ["--jsx=automatic", "--jsx-import-source=preact"]
    );
    for input in [
        r#"{"babel":{}}"#,
        r#"{"jsxRuntime":"other"}"#,
        r#"{"jsxFactory":"h"}"#,
        r#"{"jsxRuntime":"classic","jsxImportSource":"react"}"#,
        r#"{"jsxImportSource":""}"#,
        r#"{"jsxRuntime":"classic","jsxFactory":"a b"}"#,
        r#"{"jsxImportSource":"a b"}"#,
    ] {
        assert!(react_args_for(&options(input)).is_err(), "{input}");
    }
}

#[test]
fn mapper_protocol_errors_are_not_silent_fallbacks() {
    assert!(validate_mapper_output("config log\n{}").is_err());
    assert!(validate_mapper_output("{}").is_err());
    assert!(validate_mapper_output(r#"{"moduleNameMapper":{}}"#).is_ok());
    assert!(validate_mapper_output(r#"{"moduleNameMapper":{"[":"x"}}"#).is_err());
    assert!(
        validate_mapper_output(r#"{"moduleNameMapper":{"^@/(.*)$":"<rootDir>/src/$1"}}"#).is_ok()
    );
}

#[test]
fn jsx_defaults_types_and_each_mode_argument_are_checked() {
    assert_eq!(react_args_for(&options("{}")).unwrap(), ["--jsx=automatic"]);
    assert_eq!(
        react_args_for(&options(r#"{"jsxRuntime":"classic"}"#)).unwrap(),
        ["--jsx=transform"]
    );
    for input in [
        r#"{"jsxRuntime":null}"#,
        r#"{"jsxFragment":"Fragment"}"#,
        r#"{"jsxRuntime":"classic","jsxFragment":"a-b"}"#,
        r#"{"jsxImportSource":"react\u0000"}"#,
    ] {
        assert!(react_args_for(&options(input)).is_err(), "{input}");
    }
    assert_eq!(
        react_args_for(&options(r#"{"jsxRuntime":"classic","jsxFactory":"UI.h"}"#)).unwrap(),
        ["--jsx=transform", "--jsx-factory=UI.h"]
    );
    assert_eq!(
        react_args_for(&options(
            r#"{"jsxRuntime":"classic","jsxFragment":"UI.Fragment"}"#
        ))
        .unwrap(),
        ["--jsx=transform", "--jsx-fragment=UI.Fragment"]
    );
}

fn fixture() -> std::path::PathBuf {
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root =
        std::env::temp_dir().join(format!("tt-transform-unit-{}-{suffix}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    root
}

#[test]
fn config_discovery_handles_priority_parent_missing_and_package_errors() {
    let root = fixture();
    let child = root.join("child");
    std::fs::create_dir(&child).unwrap();
    assert!(jest_config(&child).is_none());
    let package = root.join("package.json");
    std::fs::write(&package, "not-json").unwrap();
    assert!(jest_config(&child).is_none());
    std::fs::write(&package, "{}").unwrap();
    assert!(jest_config(&child).is_none());
    std::fs::write(&package, r#"{"jest":{}}"#).unwrap();
    assert_eq!(jest_config(&child), Some(package));
    let names = [
        "jest.config.js",
        "jest.config.cjs",
        "jest.config.mjs",
        "jest.config.ts",
        "jest.config.json",
    ];
    for name in names {
        std::fs::write(root.join(name), "{}").unwrap();
    }
    for name in names {
        assert_eq!(jest_config(&child), Some(root.join(name)));
        std::fs::remove_file(root.join(name)).unwrap();
    }
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn environment_functions_run_in_a_separate_unit_test_process() {
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "plugin_transforms::tests::isolated_environment_cases",
            "--nocapture",
        ])
        .env("TT_TRANSFORM_ENV_UNIT", "1")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn set(key: &str, value: &str) {
    std::env::set_var(key, value);
}
fn clear() {
    for key in [
        "TURBO_TS_JEST_COMPAT",
        "TURBO_VITE_COMPAT",
        "TURBO_REACT_OPTIONS",
        "TURBO_EVALUATED_MAPPER",
        "TURBO_TSCONFIG_PROJECT",
        "TURBO_NODE_EXECUTABLE",
        "TURBO_COMPAT_COMPILER",
    ] {
        std::env::remove_var(key);
    }
}

#[test]
fn isolated_environment_cases() {
    if std::env::var("TT_TRANSFORM_ENV_UNIT").as_deref() != Ok("1") {
        return;
    }
    clear();
    flag_and_react_environment_cases();
    mapper_environment_cases();
    project_and_cache_environment_cases();
    process_environment_cases();
}

fn flag_and_react_environment_cases() {
    assert!(!ts_jest_enabled());
    assert!(!vite_enabled());
    assert!(react_args().unwrap().is_empty());
    assert!(react_options().unwrap().is_empty());
    set("TURBO_REACT_OPTIONS", "not json");
    assert!(react_args().unwrap().is_empty());
    set("TURBO_VITE_COMPAT", "1");
    assert!(vite_enabled());
    assert!(react_args().is_err());
    let mut command = std::process::Command::new("unused");
    apply_react(&mut command);
    assert!(command.get_args().next().is_none());
    set("TURBO_REACT_OPTIONS", "[]");
    assert!(react_options().is_err());
    set("TURBO_REACT_OPTIONS", r#"{"jsxImportSource":"preact"}"#);
    apply_react(&mut command);
    assert_eq!(
        command.get_args().collect::<Vec<_>>(),
        ["--jsx=automatic", "--jsx-import-source=preact"]
    );
    clear();
    let mut command = std::process::Command::new("unused");
    apply_react(&mut command);
    assert!(command.get_args().next().is_none());
}

fn mapper_environment_cases() {
    let dir = Path::new("/config");
    assert!(mapper_text(dir).is_none());
    assert!(selected_metadata().is_none());
    set("TURBO_TS_JEST_COMPAT", "1");
    assert!(ts_jest_enabled());
    assert!(mapper_text(dir).is_none());
    assert!(selected_metadata().is_none());
    for text in [
        "not-json",
        "{}",
        r#"{"configDir":"/other"}"#,
        r#"{"configDir":"/config"}"#,
    ] {
        set("TURBO_EVALUATED_MAPPER", text);
        assert!(mapper_text(dir).is_none(), "{text}");
        assert!(selected_metadata().is_none(), "{text}");
    }
    for (text, expected) in [
        (r#"{"emitDecoratorMetadata":true}"#, Some(true)),
        (r#"{"emitDecoratorMetadata":false}"#, Some(false)),
        (r#"{"emitDecoratorMetadata":1}"#, None),
    ] {
        set("TURBO_EVALUATED_MAPPER", text);
        assert_eq!(selected_metadata(), expected);
    }
    let text = r#"{"configDir":"/config","rootDir":"/root","moduleNameMapper":{"^z/.+$":"first","^z/(.*)$":"second"}}"#;
    set("TURBO_EVALUATED_MAPPER", text);
    assert_eq!(mapper_text(dir), Some((text.into(), "/root".into())));
    clear();
}

fn project_and_cache_environment_cases() {
    let root = fixture();
    let project = root.join("project.json");
    std::fs::write(&project, "{}").unwrap();
    assert!(selected_tsconfig().is_none());
    assert!(validate_vite(&root).unwrap().is_none());
    assert_eq!(cache_scope(root.clone()), root);
    set("TURBO_VITE_COMPAT", "1");
    assert!(selected_tsconfig().is_none());
    assert!(validate_vite(&root).unwrap().is_none());
    let vite = cache_scope(root.clone());
    assert_ne!(vite, root);
    set("TURBO_TSCONFIG_PROJECT", "missing.json");
    assert!(validate_vite(&root).is_err());
    set("TURBO_TSCONFIG_PROJECT", "project.json");
    assert_eq!(selected_tsconfig(), Some("project.json".into()));
    assert_eq!(
        validate_vite(&root).unwrap(),
        Some(project.to_string_lossy().into_owned())
    );
    assert_ne!(cache_scope(root.clone()), vite);
    std::env::remove_var("TURBO_TSCONFIG_PROJECT");
    set("TURBO_TS_JEST_COMPAT", "1");
    assert!(selected_tsconfig().is_none());
    for text in ["not-json", "{}", r#"{"project":null}"#] {
        set("TURBO_EVALUATED_MAPPER", text);
        assert!(selected_tsconfig().is_none());
    }
    let evaluated = serde_json::json!({"project":project}).to_string();
    set("TURBO_EVALUATED_MAPPER", &evaluated);
    assert_eq!(selected_tsconfig(), Some(project.clone()));
    let combined = cache_scope(root.clone());
    assert_ne!(combined, vite);
    set("TURBO_COMPAT_COMPILER", "not-json");
    assert!(selected_metadata().is_none());
    set(
        "TURBO_COMPAT_COMPILER",
        r#"{"emitDecoratorMetadata":true,"identity":"first"}"#,
    );
    assert_eq!(selected_metadata(), Some(true));
    let configured = cache_scope(root.clone());
    assert_ne!(configured, combined);
    set(
        "TURBO_COMPAT_COMPILER",
        r#"{"emitDecoratorMetadata":false,"identity":"second"}"#,
    );
    assert_eq!(selected_metadata(), Some(false));
    assert_ne!(cache_scope(root.clone()), configured);
    std::env::remove_var("TURBO_COMPAT_COMPILER");

    std::env::remove_var("TURBO_VITE_COMPAT");
    assert_eq!(selected_tsconfig(), Some(project));
    let ts_only = cache_scope(root.clone());
    assert_ne!(ts_only, combined);
    assert_eq!(cache_scope(root.clone()), ts_only);
    clear();
    std::fs::remove_dir_all(root).unwrap();
}

fn process_environment_cases() {
    let root = fixture();
    let config = root.join("jest.config.cjs");
    std::fs::write(
        &config,
        "module.exports={moduleNameMapper:{'^x$':process.cwd()}};",
    )
    .unwrap();
    let mapper: serde_json::Value =
        serde_json::from_str(&evaluated_mapper(&root, None).unwrap()).unwrap();
    assert_eq!(
        mapper["moduleNameMapper"]["^x$"],
        std::env::current_dir().unwrap().to_str().unwrap()
    );
    assert_eq!(mapper["rootDir"], root.to_str().unwrap());
    let reporter = reporter_metadata(&root, Some(&config)).unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&reporter).unwrap()["hasReporters"],
        false
    );
    std::fs::write(&config, "throw new Error('expected config failure');").unwrap();
    assert!(evaluated_mapper(&root, Some(&config))
        .unwrap_err()
        .contains("expected config failure"));
    set("TURBO_NODE_EXECUTABLE", "/no-such-turbo-node-executable");
    assert!(evaluated_mapper(&root, None).is_err());
    #[cfg(unix)]
    fake_process_outputs(&root);
    clear();
    #[cfg(unix)]
    compiler_project_process(&root);
    #[cfg(unix)]
    missing_current_directory(&root);
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
fn missing_current_directory(root: &Path) {
    let previous = std::env::current_dir().unwrap();
    let removed = root.join("removed-working-directory");
    std::fs::create_dir(&removed).unwrap();
    std::env::set_current_dir(&removed).unwrap();
    std::fs::remove_dir(&removed).unwrap();
    assert!(evaluated_mapper(root, None).is_err());
    std::env::set_current_dir(previous).unwrap();
}

#[cfg(unix)]
fn fake_process_outputs(root: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let executable = root.join("node-test-protocol");
    std::fs::write(&executable, "#!/bin/sh\nprintf '\\377'\n").unwrap();
    std::fs::set_permissions(&executable, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::env::set_var("TURBO_NODE_EXECUTABLE", &executable);
    assert!(evaluated_mapper(root, None).unwrap_err().contains("utf-8"));
    std::fs::write(&executable, "#!/bin/sh\nprintf 'not-json'\n").unwrap();
    assert!(evaluated_mapper(root, None)
        .unwrap_err()
        .contains("not JSON"));
    std::fs::write(&executable, "#!/bin/sh\nprintf '{}'\n").unwrap();
    assert!(evaluated_mapper(root, None)
        .unwrap_err()
        .contains("Missing evaluated moduleNameMapper"));
}

#[cfg(unix)]
fn compiler_project_process(root: &Path) {
    let modules = root.join("node_modules");
    std::fs::create_dir(&modules).unwrap();
    std::os::unix::fs::symlink(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("node_modules/typescript"),
        modules.join("typescript"),
    )
    .unwrap();
    std::fs::write(root.join("input.ts"), "export const value = 1;").unwrap();
    let project = root.join("project.json");
    std::fs::write(
        &project,
        r#"{"compilerOptions":{"experimentalDecorators":true,"emitDecoratorMetadata":true}}"#,
    )
    .unwrap();
    let result: serde_json::Value =
        serde_json::from_str(&project_metadata(&project).unwrap()).unwrap();
    assert_eq!(result["emitDecoratorMetadata"], true);
    assert_eq!(result["identity"].as_str().unwrap().len(), 64);
    assert!(project_metadata(Path::new("")).is_err());
}
