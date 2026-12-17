//! Opt-in native canvas recording and genuine axe-core integration.
use std::path::{Path, PathBuf};

fn enabled(name: &str) -> Result<bool, String> {
    parse_flag(name, std::env::var(name).ok().as_deref())
}

fn parse_flag(name: &str, value: Option<&str>) -> Result<bool, String> {
    match value {
        None | Some("0" | "false") => Ok(false),
        Some("1" | "true") => Ok(true),
        Some(_) => Err(format!("{name} expects 0, 1, false or true")),
    }
}

/// Runs before project setup; the functions retain private framework references.
pub(crate) fn install(scope: &mut v8::PinScope) -> Result<(), String> {
    install_with_options(scope, enabled("TURBO_CANVAS_MOCK"), enabled("TURBO_AXE"))
}

fn install_with_options(
    scope: &mut v8::PinScope,
    canvas: Result<bool, String>,
    axe: Result<bool, String>,
) -> Result<(), String> {
    let canvas = canvas?;
    let axe = axe?;
    if !canvas && !axe {
        return Ok(());
    }
    let script = format!(
        "if (!globalThis.__ttInstallCanvasMock) {{ {} }}\nif ({canvas}) __ttInstallCanvasMock(); if ({axe}) __ttInstallAxeMatcher();",
        include_str!("plugin_canvas_axe.js")
    );
    run_script(scope, &script)
}

fn run_script(scope: &mut v8::PinScope, script: &str) -> Result<(), String> {
    let caught = std::pin::pin!(v8::TryCatch::new(scope));
    let caught = &mut caught.init();
    let code = v8::String::new(caught, script).unwrap();
    let result = v8::Script::compile(caught, code, None).and_then(|script| script.run(caught));
    if result.is_some() {
        return Ok(());
    }
    let message = caught
        .exception()
        .map(|error| error.to_rust_string_lossy(caught));
    Err(install_error(message))
}

fn install_error(message: Option<String>) -> String {
    format!("optional canvas/axe setup: {}", message.unwrap_or_default())
}

fn engine(from: &Path) -> Option<PathBuf> {
    from.ancestors()
        .map(|dir| dir.join("node_modules/axe-core/axe.js"))
        .find(|path| path.is_file())
}

/// Call only after ordinary module resolution failed; installed plugins keep priority.
pub(crate) fn resolve(spec: &str, from: &Path, cache: &Path) -> Option<PathBuf> {
    resolve_with_switch(enabled("TURBO_AXE"), spec, from, cache)
}

fn resolve_with_switch(
    switch: Result<bool, String>,
    spec: &str,
    from: &Path,
    cache: &Path,
) -> Option<PathBuf> {
    if !switch.ok()? {
        return None;
    }
    match spec {
        "jest-axe" | "vitest-axe" => adapter(spec, from, cache),
        "vitest-axe/matchers" => write(
            cache,
            "matchers",
            b"module.exports={toHaveNoViolations:globalThis.__ttAxeMatcher};",
        ),
        _ => None,
    }
}

fn adapter(spec: &str, from: &Path, cache: &Path) -> Option<PathBuf> {
    let Some(engine) = engine(from) else {
        return write(cache, "missing-engine", b"throw new Error('TURBO_AXE requires a real installed axe-core package; install axe-core or the real jest-axe/vitest-axe plugin');");
    };
    render_adapter(spec, &engine, cache)
}

fn render_adapter(spec: &str, engine: &Path, cache: &Path) -> Option<PathBuf> {
    let source = include_str!("plugin_axe_adapter.js")
        .replace("__TT_AXE_CORE__", &serde_json::to_string(&engine).ok()?)
        .replace(
            "__TT_AXE_JEST__",
            if spec == "jest-axe" { "true" } else { "false" },
        );
    let dependency = std::fs::read(&engine).ok()?;
    let mut identity = source.as_bytes().to_vec();
    identity.extend(dependency);
    let name = format!("{}-{}", spec, fingerprint(&identity));
    write(cache, &name, source.as_bytes())
}

fn fingerprint(bytes: &[u8]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    bytes.hash(&mut hash);
    hash.finish()
}

fn write(cache: &Path, name: &str, source: &[u8]) -> Option<PathBuf> {
    std::fs::create_dir_all(cache).ok()?;
    let file = cache.join(format!("__turbo_axe_{name}-{}.cjs", fingerprint(source)));
    if std::fs::read(&file).is_ok_and(|bytes| bytes == source) {
        return Some(file);
    }
    let temporary = temporary_path(&file);
    publish(&file, &temporary, source)
}

fn publish(file: &Path, temporary: &Path, source: &[u8]) -> Option<PathBuf> {
    std::fs::write(temporary, source).ok()?;
    if std::fs::rename(temporary, file).is_err() {
        let _ = std::fs::remove_file(temporary);
        return None;
    }
    Some(file.to_path_buf())
}

fn temporary_path(file: &Path) -> PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    file.with_extension(format!(
        "tmp-{}-{}",
        std::process::id(),
        SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ))
}

#[cfg(test)]
#[path = "plugin_canvas_axe_tests.rs"]
mod tests;
