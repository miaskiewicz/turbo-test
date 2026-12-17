//! Explicit installed-package fallback for pinned mock integrations.
use std::hash::{Hash, Hasher};
use std::path::PathBuf;

pub(crate) fn resolve(spec: &str) -> Option<PathBuf> {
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
    let dir = std::env::temp_dir().join(format!("turbo-plugin-deep-ws-{:016x}", hash.finish()));
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join(format!("{name}.mjs"));
    if std::fs::read_to_string(&path).ok().as_deref() != Some(source) {
        std::fs::write(&path, source).ok()?;
    }
    Some(path)
}
