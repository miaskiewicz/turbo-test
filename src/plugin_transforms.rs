//! Explicit transform compatibility switches. Defaults never inspect plugin packages.
use std::path::Path;

const CONFIG_HELPER: &str = include_str!("../scripts/compat/ts-jest-config.cjs");

pub(crate) fn ts_jest_enabled() -> bool {
    std::env::var("TURBO_TS_JEST_COMPAT").as_deref() == Ok("1")
}

pub(crate) fn jest_config(start: &Path) -> Option<std::path::PathBuf> {
    for dir in start.ancestors() {
        for name in [
            "jest.config.js",
            "jest.config.cjs",
            "jest.config.mjs",
            "jest.config.ts",
            "jest.config.json",
        ] {
            let path = dir.join(name);
            if path.is_file() {
                return Some(path);
            }
        }
        let path = dir.join("package.json");
        let package = std::fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok());
        if package.is_some_and(|value| value.get("jest").is_some()) {
            return Some(path);
        }
    }
    None
}

pub(crate) fn evaluated_mapper(dir: &Path, forced: Option<&Path>) -> Result<String, String> {
    let text = evaluate_config(dir, forced, "--turbo-ts-jest-config")?;
    validate_mapper_output(&text)?;
    Ok(text)
}

pub(crate) fn reporter_metadata(dir: &Path, forced: Option<&Path>) -> Result<String, String> {
    evaluate_config(dir, forced, "--turbo-reporter-config")
}

fn evaluate_config(dir: &Path, forced: Option<&Path>, mode: &str) -> Result<String, String> {
    let node = std::env::var_os("TURBO_NODE_EXECUTABLE").unwrap_or_else(|| "node".into());
    let mut command = std::process::Command::new(node);
    command.args(["-e", CONFIG_HELPER, "--", mode]);
    command.arg(dir).current_dir(dir);
    command.env(
        "__TT_CONFIG_INVOKE_CWD",
        std::env::current_dir().map_err(|error| error.to_string())?,
    );
    if let Some(path) = forced {
        command.arg(path);
    }
    let output = command.output().map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    let text = String::from_utf8(output.stdout).map_err(|error| error.to_string())?;
    serde_json::from_str::<serde_json::Value>(&text)
        .map_err(|error| format!("Plugin config output is not JSON: {error}"))?;
    Ok(text)
}

fn validate_mapper_output(text: &str) -> Result<(), String> {
    let value: serde_json::Value = serde_json::from_str(text)
        .map_err(|error| format!("TURBO_TS_JEST_COMPAT config output is not JSON: {error}"))?;
    let mapper = value["moduleNameMapper"]
        .as_object()
        .ok_or("Missing evaluated moduleNameMapper")?;
    for pattern in mapper.keys() {
        fancy_regex::Regex::new(pattern)
            .map_err(|error| format!("Unsupported moduleNameMapper pattern {pattern}: {error}"))?;
    }
    Ok(())
}

pub(crate) fn mapper_text(dir: &Path) -> Option<(String, std::path::PathBuf)> {
    if !ts_jest_enabled() {
        return None;
    }
    let text = std::env::var("TURBO_EVALUATED_MAPPER").ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    if Path::new(value["configDir"].as_str()?) != dir {
        return None;
    }
    Some((text, value["rootDir"].as_str()?.into()))
}

pub(crate) fn vite_enabled() -> bool {
    std::env::var("TURBO_VITE_COMPAT").as_deref() == Ok("1")
}

fn react_options() -> Result<serde_json::Map<String, serde_json::Value>, String> {
    let raw = std::env::var("TURBO_REACT_OPTIONS").unwrap_or_else(|_| "{}".into());
    serde_json::from_str::<serde_json::Value>(&raw)
        .map_err(|error| format!("TURBO_REACT_OPTIONS: {error}"))?
        .as_object()
        .cloned()
        .ok_or_else(|| "TURBO_REACT_OPTIONS must be an object".into())
}

pub(crate) fn react_args() -> Result<Vec<String>, String> {
    if !vite_enabled() {
        return Ok(Vec::new());
    }
    react_args_for(&react_options()?)
}

fn react_args_for(
    options: &serde_json::Map<String, serde_json::Value>,
) -> Result<Vec<String>, String> {
    for (name, value) in options {
        if !["jsxRuntime", "jsxImportSource", "jsxFactory", "jsxFragment"].contains(&name.as_str())
            || !value.is_string()
        {
            return Err(format!("Unsupported React option {name}; use string jsxRuntime, jsxImportSource, jsxFactory or jsxFragment"));
        }
    }
    if options
        .values()
        .any(|value| value.as_str().is_some_and(|text| text.trim().is_empty()))
    {
        return Err("React option strings must not be empty".into());
    }
    validate_react_values(options)?;
    let runtime = options
        .get("jsxRuntime")
        .and_then(|v| v.as_str())
        .unwrap_or("automatic");
    match runtime {
        "automatic" => automatic_args(options),
        "classic" => classic_args(options),
        _ => Err("jsxRuntime must be automatic or classic".into()),
    }
}

fn validate_react_values(
    options: &serde_json::Map<String, serde_json::Value>,
) -> Result<(), String> {
    let identifier =
        fancy_regex::Regex::new(r"^[A-Za-z_$][A-Za-z0-9_$]*(\.[A-Za-z_$][A-Za-z0-9_$]*)*$")
            .unwrap();
    for key in ["jsxFactory", "jsxFragment"] {
        if let Some(value) = options.get(key) {
            if !identifier
                .is_match(value.as_str().unwrap())
                .unwrap_or(false)
            {
                return Err(format!("{key} must be an identifier or dotted identifier"));
            }
        }
    }
    if options
        .get("jsxImportSource")
        .and_then(|value| value.as_str())
        .is_some_and(|text| {
            text.chars()
                .any(|character| character.is_whitespace() || character == '\0')
        })
    {
        return Err("jsxImportSource must not contain whitespace or NUL".into());
    }
    Ok(())
}

fn automatic_args(
    options: &serde_json::Map<String, serde_json::Value>,
) -> Result<Vec<String>, String> {
    if options.contains_key("jsxFactory") || options.contains_key("jsxFragment") {
        return Err("jsxFactory and jsxFragment require jsxRuntime classic".into());
    }
    let mut args = vec!["--jsx=automatic".into()];
    if let Some(value) = options.get("jsxImportSource") {
        args.push(format!("--jsx-import-source={}", value.as_str().unwrap()));
    }
    Ok(args)
}

fn classic_args(
    options: &serde_json::Map<String, serde_json::Value>,
) -> Result<Vec<String>, String> {
    if options.contains_key("jsxImportSource") {
        return Err("jsxImportSource requires jsxRuntime automatic".into());
    }
    let mut args = vec!["--jsx=transform".into()];
    for (name, flag) in [
        ("jsxFactory", "jsx-factory"),
        ("jsxFragment", "jsx-fragment"),
    ] {
        if let Some(value) = options.get(name) {
            args.push(format!("--{flag}={}", value.as_str().unwrap()));
        }
    }
    Ok(args)
}

pub(crate) fn selected_tsconfig() -> Option<std::path::PathBuf> {
    if vite_enabled() {
        if let Some(path) = std::env::var_os("TURBO_TSCONFIG_PROJECT") {
            return Some(path.into());
        }
    }
    if !ts_jest_enabled() {
        return None;
    }
    let value: serde_json::Value =
        serde_json::from_str(&std::env::var("TURBO_EVALUATED_MAPPER").ok()?).ok()?;
    value["project"].as_str().map(Into::into)
}

pub(crate) fn validate_vite(cwd: &Path) -> Result<Option<String>, String> {
    react_args()?;
    let Some(project) = selected_tsconfig() else {
        return Ok(None);
    };
    let path = cwd.join(project);
    if !path.is_file() {
        return Err(format!(
            "TURBO_TSCONFIG_PROJECT is not a file: {}",
            path.display()
        ));
    }
    Ok(Some(path.to_string_lossy().into_owned()))
}

pub(crate) fn apply_react(command: &mut std::process::Command) {
    // The launcher validates these options before running any test.
    if let Ok(args) = react_args() {
        command.args(args);
    }
}

pub(crate) fn cache_scope(path: std::path::PathBuf) -> std::path::PathBuf {
    use std::hash::{Hash, Hasher};
    if !vite_enabled() && !ts_jest_enabled() {
        return path;
    }
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    if ts_jest_enabled() {
        std::env::var_os("TURBO_EVALUATED_MAPPER").hash(&mut hash);
    }
    std::env::var_os("TURBO_REACT_OPTIONS").hash(&mut hash);
    std::env::var_os("TURBO_TSCONFIG_PROJECT").hash(&mut hash);
    path.join(format!("vite-compat-{:016x}", hash.finish()))
}

#[cfg(test)]
mod tests {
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
        assert!(validate_mapper_output(r#"{"moduleNameMapper":{"[":"x"}}"#).is_err());
        assert!(
            validate_mapper_output(r#"{"moduleNameMapper":{"^@/(.*)$":"<rootDir>/src/$1"}}"#)
                .is_ok()
        );
    }
}
