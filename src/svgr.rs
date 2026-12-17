//! Explicit real SVG-to-React compilation through the project's SVGR packages.
use std::ffi::OsStr;
use std::hash::{Hash, Hasher};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const COMPILER: &str = include_str!("../scripts/svgr-transform.cjs");

pub(crate) fn enabled() -> bool {
    std::env::var("TURBO_SVGR").as_deref() == Ok("1")
}

fn input(path: &Path, react: Option<&Path>) -> Result<String, String> {
    let filename = path.to_str().ok_or("SVG paths must be valid UTF-8")?;
    let react = react
        .map(|path| path.to_str().ok_or("React paths must be valid UTF-8"))
        .transpose()?;
    crate::run_history::capture_resolution_input(path);
    let source = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
    Ok(serde_json::json!({
        "filename": filename,
        "react": react,
        "source": source,
        "options": std::env::var("TURBO_SVGR_OPTIONS").unwrap_or_default(),
    })
    .to_string())
}

fn write_request(child: &mut std::process::Child, input: &[u8]) -> Result<(), String> {
    child
        .stdin
        .take()
        .ok_or("SVGR compiler stdin unavailable")?
        .write_all(input)
        .map_err(|error| error.to_string())
}

fn send(child: &mut std::process::Child, input: &[u8]) -> Result<(), String> {
    let result = write_request(child, input);
    if result.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    result
}

fn invoke(node: &OsStr, input: &[u8]) -> Result<Output, String> {
    let mut child = Command::new(node)
        .args(["--eval", COMPILER])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("cannot start Node SVGR compiler: {error}"))?;
    send(&mut child, input)?;
    parse_io_result(child.wait_with_output())
}

fn parse_io_result(output: std::io::Result<Output>) -> Result<Output, String> {
    output.map_err(|error| error.to_string())
}

fn parse_output(output: Output) -> Result<String, String> {
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
    }
    let value: serde_json::Value =
        serde_json::from_slice(&output.stdout).map_err(|error| error.to_string())?;
    capture_inputs(&value);
    value["code"]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| "SVGR compiler returned no code".into())
}

fn compile_with_node(path: &Path, react: Option<&Path>, node: &OsStr) -> Result<String, String> {
    let input = input(path, react)?;
    parse_output(invoke(node, input.as_bytes())?)
}

fn compile(path: &Path, react: Option<&Path>) -> Result<String, String> {
    let node = std::env::var_os("TURBO_NODE_EXECUTABLE").unwrap_or_else(|| "node".into());
    compile_with_node(path, react, &node)
}

fn capture_inputs(value: &serde_json::Value) {
    let Some(inputs) = value["inputs"].as_array() else {
        return;
    };
    for input in inputs.iter().filter_map(serde_json::Value::as_str) {
        crate::run_history::capture_resolution_input(Path::new(input));
    }
}

fn error_module(path: &Path, error: &str) -> String {
    let message = format!("SVGR transform failed for {}: {error}", path.display());
    format!(
        "throw new Error({});",
        serde_json::to_string(&message).unwrap()
    )
}

fn cache_source(path: &Path, cache: &Path, source: &str) -> Option<PathBuf> {
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    path.hash(&mut hash);
    source.hash(&mut hash);
    let output = cache.join(format!("__turbo_svgr_{:016x}.mjs", hash.finish()));
    crate::runner::write_atomic(&output, source);
    crate::canon::canonicalize(output).ok()
}

/// Errors remain executable load errors; the legacy stub never masks a failed real transform.
pub(crate) fn resolve(path: &Path, cache: &Path, react: Option<&Path>) -> Option<PathBuf> {
    let source = compile(path, react).unwrap_or_else(|error| error_module(path, &error));
    cache_source(path, cache, &source)
}

#[cfg(all(test, unix))]
#[path = "svgr_tests.rs"]
mod tests;
