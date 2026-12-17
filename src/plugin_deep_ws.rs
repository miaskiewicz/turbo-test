//! Explicit installed-package fallback for pinned mock integrations.
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

pub(crate) fn resolve(spec: &str, cache: &Path) -> Option<PathBuf> {
    let (flag, name, source) = match spec {
        "vitest-mock-extended" => (
            "TURBO_MOCK_EXTENDED",
            "deep",
            include_str!("../vendor/plugin-deep-ws/deep.mjs"),
        ),
        "vitest-websocket-mock" => (
            "TURBO_WEBSOCKET_MOCK",
            "websocket",
            include_str!("../vendor/plugin-deep-ws/websocket.mjs"),
        ),
        _ => return None,
    };
    if !matches!(std::env::var(flag).as_deref(), Ok("1" | "true")) {
        return None;
    }
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    source.hash(&mut hash);
    let dir = cache.join(format!("plugin-deep-ws-{:016x}", hash.finish()));
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join(format!("{name}.mjs"));
    if std::fs::read_to_string(&path).ok().as_deref() != Some(source) {
        crate::runner::write_atomic(&path, source);
    }
    let actual = std::fs::read_to_string(&path).ok()?;
    (actual == source)
        .then(|| path.canonicalize().ok())
        .flatten()
}
