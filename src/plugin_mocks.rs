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

pub(crate) fn resolve(spec: &str) -> Option<PathBuf> {
    let (flag, source) = source(spec)?;
    if !matches!(std::env::var(flag).as_deref(), Ok("1" | "true")) {
        return None;
    }
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    source.hash(&mut hash);
    spec.hash(&mut hash);
    let dir = std::env::var_os("TURBO_CACHE_DIR")
        .map_or_else(std::env::temp_dir, PathBuf::from)
        .join("turbo-test-plugin-mocks");
    std::fs::create_dir_all(&dir).ok()?;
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
    path.canonicalize().ok()
}
