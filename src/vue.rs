//! Opt-in Vue SFC loading through the project's real Vue 3 compiler, before JS lowering.
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const COMPILER: &str = include_str!("../scripts/vue-transform.cjs");
thread_local! {
    static RUNTIME_FLAG: Cell<Option<Option<bool>>> = const { Cell::new(None) };
    static COMPILED: RefCell<HashMap<(PathBuf, u64), String>> = RefCell::new(HashMap::new());
}

pub fn is_component(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "vue")
}

fn manifest(from: &Path) -> Option<PathBuf> {
    #[cfg(test)]
    MANIFEST_READS.with(|reads| reads.set(reads.get() + 1));
    from.ancestors()
        .map(|directory| directory.join("package.json"))
        .find(|path| path.is_file())
}

pub(crate) struct RuntimeFlagGuard {
    previous: Option<Option<bool>>,
}

impl Drop for RuntimeFlagGuard {
    fn drop(&mut self) {
        RUNTIME_FLAG.with(|flag| flag.set(self.previous));
    }
}

pub(crate) fn runtime_flag(value: Option<&str>) -> RuntimeFlagGuard {
    let mode = match value {
        Some("1") => Some(true),
        Some("0") => Some(false),
        _ => None,
    };
    RuntimeFlagGuard {
        previous: RUNTIME_FLAG.with(|flag| flag.replace(Some(mode))),
    }
}

fn effective_flag() -> Option<bool> {
    RUNTIME_FLAG.with(|flag| flag.get()).unwrap_or_else(|| {
        match std::env::var("TURBO_VUE").ok().as_deref() {
            Some("1") => Some(true),
            Some("0") => Some(false),
            _ => None,
        }
    })
}

pub fn enabled(from: &Path) -> bool {
    let _ = from;
    effective_flag().unwrap_or(false)
}

pub fn runtime_esm(specifier: &str, from: &Path) -> bool {
    matches!(
        specifier,
        "vue" | "@vue/shared" | "@vue/reactivity" | "@vue/runtime-core" | "@vue/runtime-dom"
    ) && enabled(from)
}

/// Choose only a genuine Vue package's bundled runtime, after project mappings resolve.
pub fn runtime_path(specifier: &str, resolved: &Path) -> Option<PathBuf> {
    let package = runtime_package(specifier, resolved)?;
    let name = if specifier == "vue" {
        "vue"
    } else {
        specifier.strip_prefix("@vue/")?
    };
    let path = package
        .parent()?
        .join(format!("dist/{name}.esm-bundler.js"));
    crate::canon::canonicalize(path)
        .ok()
        .filter(|path| path.is_file())
}

fn runtime_package(specifier: &str, resolved: &Path) -> Option<PathBuf> {
    let package = manifest(resolved.parent()?)?;
    let metadata: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&package).ok()?).ok()?;
    (metadata["name"].as_str()? == specifier).then_some(package)
}

fn stamp(path: &Path, source: &str) -> u64 {
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    source.hash(&mut hash);
    COMPILER.hash(&mut hash);
    for directory in path.ancestors() {
        for name in [
            "node_modules/vue/package.json",
            "node_modules/@vue/compiler-sfc/package.json",
        ] {
            std::fs::read(directory.join(name)).ok().hash(&mut hash);
        }
    }
    hash.finish()
}

fn request(child: &mut std::process::Child, input: &[u8]) -> Result<(), String> {
    let Some(mut stdin) = child.stdin.take() else {
        return Err("compiler stdin unavailable".into());
    };
    stdin.write_all(input).map_err(|error| error.to_string())
}

fn request_or_terminate(child: &mut std::process::Child, input: &[u8]) -> Result<(), String> {
    if let Err(error) = request(child, input) {
        let _ = child.kill();
        let _ = child.wait();
        return Err(error);
    }
    Ok(())
}

fn compiler_input(
    path: &Path,
    source: &str,
    compatibility: bool,
    coverage: bool,
    as_cjs: bool,
) -> Result<String, String> {
    let filename = path.to_str().ok_or("Vue SFC paths must be valid UTF-8")?;
    Ok(serde_json::json!({"filename": filename, "source": source, "compat": compatibility, "coverage": coverage, "asCjs": as_cjs}).to_string())
}

fn invoke_payload(input: &str) -> Result<serde_json::Value, String> {
    let node = std::env::var_os("TURBO_NODE_EXECUTABLE").unwrap_or_else(|| "node".into());
    let mut child = Command::new(node)
        .args(["--eval", COMPILER])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("cannot start Node Vue compiler: {error}"))?;
    request_or_terminate(&mut child, input.as_bytes())?;
    let output = child
        .wait_with_output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
    }
    serde_json::from_slice(&output.stdout).map_err(|error| error.to_string())
}

fn compiler_code(result: &serde_json::Value) -> Result<String, String> {
    result["code"]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| "Vue compiler returned no code".into())
}

fn invoke(path: &Path, source: &str, compatibility: bool) -> Result<String, String> {
    compiler_code(&invoke_payload(&compiler_input(
        path,
        source,
        compatibility,
        false,
        false,
    )?)?)
}

fn coverage_input(
    path: &Path,
    source: std::io::Result<String>,
    as_cjs: bool,
) -> Result<String, String> {
    let source = source.map_err(|error| error.to_string())?;
    compiler_input(path, &source, true, true, as_cjs)
}

fn coverage_javascript(path: &Path, as_cjs: bool) -> Result<String, String> {
    let input = coverage_input(path, std::fs::read_to_string(path), as_cjs)?;
    let result = invoke_payload(&input)?;
    let code = compiler_code(&result)?;
    crate::coverage::vue::register(path, &result["coverage"])?;
    Ok(code)
}

pub(crate) fn coverage_enabled() -> bool {
    coverage_mode() == Ok(true)
}

pub(crate) fn coverage_mode() -> Result<bool, String> {
    coverage_mode_for(
        enabled(Path::new(".")),
        std::env::var("TURBO_VUE_COMPAT").ok().as_deref(),
    )
}

fn coverage_mode_for(vue: bool, value: Option<&str>) -> Result<bool, String> {
    if !vue {
        return Ok(false);
    }
    compatibility_flag(value)
}

fn compatibility_flag(value: Option<&str>) -> Result<bool, String> {
    match value {
        None | Some("") | Some("0") => Ok(false),
        Some("1") => Ok(true),
        Some(value) => Err(format!(
            "Unsupported TURBO_VUE_COMPAT value: {value:?}; expected 0 or 1"
        )),
    }
}

fn compiled(path: &Path, source: &str) -> Result<String, String> {
    let value = std::env::var("TURBO_VUE_COMPAT").ok();
    compiled_with_flag(path, source, value.as_deref())
}

fn compiled_with_flag(path: &Path, source: &str, value: Option<&str>) -> Result<String, String> {
    compiled_mode(path, source, compatibility_flag(value)?)
}

fn compiled_mode(path: &Path, source: &str, compatibility: bool) -> Result<String, String> {
    // External blocks and preprocessors may read files outside the SFC.
    if compatibility {
        return invoke(path, source, true);
    }
    let key = (path.to_path_buf(), stamp(path, source));
    if let Some(code) = COMPILED.with(|cache| cache.borrow().get(&key).cloned()) {
        return Ok(code);
    }
    let code = invoke(path, source, false)?;
    cache_compiled(key, &code);
    Ok(code)
}

fn cache_compiled(key: (PathBuf, u64), code: &str) {
    COMPILED.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.len() >= 256 {
            cache.clear();
        }
        cache.insert(key, code.to_owned());
    });
}

fn javascript(path: &Path) -> Result<String, String> {
    let source = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
    let generated = compiled(path, &source)?;
    // Vue's compiler preserves TS syntax: use the existing real oxc parser/transformer.
    crate::transform::transform(&path.with_extension("vue.ts"), &generated)
}

fn coverage_load(path: &Path, as_cjs: bool) -> Result<String, String> {
    if !compatibility_flag(std::env::var("TURBO_VUE_COMPAT").ok().as_deref())? {
        return Err("Vue SFC coverage source mapping is not supported yet".into());
    }
    coverage_javascript(path, as_cjs).map_err(|error| {
        format!(
            "Vue SFC coverage compile failed: {}: {error}",
            path.display()
        )
    })
}

/// A real SFC result for either loader graph; errors stay explicit rather than parsing HTML as JS.
pub fn load(path: &Path, as_cjs: bool) -> Result<String, String> {
    if !enabled(path) {
        return Err(format!(
            "Vue SFC support requires explicit TURBO_VUE=1: {}",
            path.display()
        ));
    }
    if crate::coverage::enabled() {
        return coverage_load(path, as_cjs);
    }
    let code = javascript(path)
        .map_err(|error| format!("Vue SFC compile failed: {}: {error}", path.display()))?;
    if !as_cjs {
        return Ok(code);
    }
    crate::esm_cjs::emit_with(&path.with_extension("vue.js"), &code, false)
        .ok_or_else(|| format!("Vue SFC JavaScript lowering failed: {}", path.display()))
}

#[cfg(test)]
thread_local! { static MANIFEST_READS: Cell<usize> = const { Cell::new(0) }; }
#[cfg(test)]
#[path = "vue_plugin_memo_tests.rs"]
mod plugin_memo_tests;

#[cfg(all(test, unix))]
#[path = "vue_compiler_tests.rs"]
mod compiler_tests;
