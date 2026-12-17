//! Explicit missing-package adapters. Real installed modules always take precedence.
use std::hash::{Hash, Hasher};
use std::path::PathBuf;

fn source(spec: &str) -> Option<(&'static str, &'static str)> {
    match spec {
        "jest-date-mock" => Some((
            "TURBO_DATE_MOCK",
            include_str!("../vendor/plugin-mocks/jest-date-mock.cjs"),
        )),
        "jest-localstorage-mock" => Some((
            "TURBO_STORAGE_MOCK",
            include_str!("../vendor/plugin-mocks/jest-localstorage-mock.cjs"),
        )),
        "jest-fetch-mock" => Some((
            "TURBO_FETCH_MOCK",
            include_str!("../vendor/plugin-mocks/jest-fetch-mock.cjs"),
        )),
        "vitest-fetch-mock" => Some((
            "TURBO_FETCH_MOCK",
            include_str!("../vendor/plugin-mocks/vitest-fetch-mock.mjs"),
        )),
        "@fetch-mock/vitest" => Some((
            "TURBO_FETCH_MOCK",
            include_str!("../vendor/plugin-mocks/fetch-mock-vitest.mjs"),
        )),
        _ => None,
    }
}

fn enabled(value: Option<&str>) -> bool {
    matches!(value, Some("1" | "true"))
}

fn cache_root(root: Option<std::ffi::OsString>) -> PathBuf {
    root.map_or_else(std::env::temp_dir, PathBuf::from)
        .join("turbo-test-plugin-mocks")
}

fn cached_source(spec: &str, source: &str, dir: &std::path::Path) -> Option<PathBuf> {
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    source.hash(&mut hash);
    spec.hash(&mut hash);
    std::fs::create_dir_all(dir).ok()?;
    let ext = if spec.contains("vitest") {
        "mjs"
    } else {
        "cjs"
    };
    let path = dir.join(format!("{:016x}.{ext}", hash.finish()));
    if std::fs::read_to_string(&path).ok().as_deref() != Some(source) {
        crate::runner::write_atomic(&path, source);
    }
    if std::fs::read_to_string(&path).ok().as_deref() != Some(source) {
        return None;
    }
    crate::canon::canonicalize(&path).ok()
}

pub(crate) fn resolve(spec: &str) -> Option<PathBuf> {
    let (flag, source) = source(spec)?;
    if !enabled(std::env::var(flag).ok().as_deref()) {
        return None;
    }
    cached_source(
        spec,
        source,
        &cache_root(std::env::var_os("TURBO_CACHE_DIR")),
    )
}

#[cfg(test)]
#[path = "plugin_mocks_tests.rs"]
mod tests;
