//! Explicit installed-package fallback for pinned mock integrations.
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

pub(crate) fn resolve(spec: &str, cache: &Path) -> Option<PathBuf> {
    resolve_with(spec, cache, |flag| std::env::var(flag).ok())
}

fn resolve_with(
    spec: &str,
    cache: &Path,
    flag_value: impl FnOnce(&str) -> Option<String>,
) -> Option<PathBuf> {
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
    if !matches!(flag_value(flag).as_deref(), Some("1" | "true")) {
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
        .then(|| crate::canon::canonicalize(&path).ok())
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    struct TestCache(PathBuf);
    impl TestCache {
        fn new() -> Self {
            static SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            let id = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("deep-ws-unit-{}-{id}", std::process::id()));
            std::fs::create_dir_all(&path).unwrap();
            Self(path)
        }
        fn path(&self) -> &Path {
            &self.0
        }
    }
    impl Drop for TestCache {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn flags_only_enable_supported_bundles_explicitly() {
        let cache = TestCache::new();
        for value in [
            None,
            Some("0"),
            Some("false"),
            Some("TRUE"),
            Some("invalid"),
        ] {
            assert!(resolve_with("vitest-mock-extended", cache.path(), |_| value
                .map(String::from))
            .is_none());
        }
        assert!(resolve_with("unrelated", cache.path(), |_| panic!(
            "unknown package reads no flag"
        ))
        .is_none());
        assert!(
            resolve_with("vitest-mock-extended/internal", cache.path(), |_| panic!(
                "subpath reads no flag"
            ))
            .is_none()
        );
        for (spec, flag) in [
            ("vitest-mock-extended", "TURBO_MOCK_EXTENDED"),
            ("vitest-websocket-mock", "TURBO_WEBSOCKET_MOCK"),
        ] {
            for value in ["1", "true"] {
                let file = resolve_with(spec, cache.path(), |actual| {
                    assert_eq!(actual, flag);
                    Some(value.into())
                })
                .unwrap();
                assert!(file.is_absolute());
                assert!(std::fs::read_to_string(file).unwrap().contains("vitest"));
            }
        }
    }

    #[test]
    fn cache_restores_corruption_and_reuses_valid_payload() {
        let cache = TestCache::new();
        let first =
            resolve_with("vitest-mock-extended", cache.path(), |_| Some("1".into())).unwrap();
        let expected = std::fs::read(&first).unwrap();
        let repeated =
            resolve_with("vitest-mock-extended", cache.path(), |_| Some("1".into())).unwrap();
        assert_eq!(first, repeated);
        std::fs::write(&first, "corrupt module").unwrap();
        assert_eq!(
            resolve_with("vitest-mock-extended", cache.path(), |_| Some(
                "true".into()
            ))
            .unwrap(),
            first
        );
        assert_eq!(std::fs::read(&first).unwrap(), expected);
        std::fs::remove_file(&first).unwrap();
        std::fs::create_dir(&first).unwrap();
        assert!(resolve_with("vitest-mock-extended", cache.path(), |_| Some("1".into())).is_none());
    }

    #[test]
    fn invalid_cache_parent_fails_without_fake_module() {
        let cache = TestCache::new();
        let file = cache.path().join("file");
        std::fs::write(&file, "not a directory").unwrap();
        assert!(resolve_with("vitest-mock-extended", &file, |_| Some("1".into())).is_none());
    }
}
