use super::*;

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let index = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("plugin-mocks-unit-{}-{index}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn source_names_and_flags_are_explicit() {
    for (name, flag) in [
        ("jest-date-mock", "TURBO_DATE_MOCK"),
        ("jest-localstorage-mock", "TURBO_STORAGE_MOCK"),
        ("jest-fetch-mock", "TURBO_FETCH_MOCK"),
        ("vitest-fetch-mock", "TURBO_FETCH_MOCK"),
        ("@fetch-mock/vitest", "TURBO_FETCH_MOCK"),
    ] {
        let (actual, text) = source(name).unwrap();
        assert_eq!(actual, flag);
        assert!(!text.is_empty());
    }
    for name in [
        "missing-plugin",
        "jest-fetch-mock/factory",
        "jest-date-mock/lib/date",
    ] {
        assert!(source(name).is_none());
        assert!(resolve(name).is_none());
    }
    for value in [Some("1"), Some("true")] {
        assert!(enabled(value));
    }
    for value in [
        None,
        Some("0"),
        Some("false"),
        Some("TRUE"),
        Some(""),
        Some("yes"),
    ] {
        assert!(!enabled(value));
    }
}

#[test]
fn cache_roots_honor_explicit_paths_and_temporary_default() {
    let root = Scratch::new();
    assert_eq!(
        cache_root(Some(root.0.clone().into_os_string())),
        root.0.join("turbo-test-plugin-mocks")
    );
    assert_eq!(
        cache_root(None),
        std::env::temp_dir().join("turbo-test-plugin-mocks")
    );
}

#[test]
fn cache_hit_reuses_verified_bytes_and_repairs_corruption() {
    let root = Scratch::new();
    let path = cached_source("jest-date-mock", "module.exports = 17;", &root.0).unwrap();
    assert_eq!(path.extension().unwrap(), "cjs");
    assert!(path.is_absolute());
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "module.exports = 17;"
    );
    let stamp = std::fs::metadata(&path).unwrap().modified().unwrap();
    assert_eq!(
        cached_source("jest-date-mock", "module.exports = 17;", &root.0).unwrap(),
        path
    );
    assert_eq!(std::fs::metadata(&path).unwrap().modified().unwrap(), stamp);
    std::fs::write(&path, [0xff, 0xfe]).unwrap();
    assert_eq!(
        cached_source("jest-date-mock", "module.exports = 17;", &root.0).unwrap(),
        path
    );
    assert_eq!(
        std::fs::read_to_string(path).unwrap(),
        "module.exports = 17;"
    );
}

#[test]
fn source_identity_and_esm_format_have_distinct_paths() {
    let root = Scratch::new();
    let first = cached_source("vitest-fetch-mock", "export default 1;", &root.0).unwrap();
    let changed = cached_source("vitest-fetch-mock", "export default 2;", &root.0).unwrap();
    let other = cached_source("@fetch-mock/vitest", "export default 1;", &root.0).unwrap();
    assert_ne!(first, changed);
    assert_ne!(first, other);
    assert_eq!(first.extension().unwrap(), "mjs");
    assert_eq!(std::fs::read_to_string(first).unwrap(), "export default 1;");
}

#[test]
fn non_directory_cache_root_cannot_resolve() {
    let root = Scratch::new();
    let file = root.0.join("not-a-directory");
    std::fs::write(&file, "keep").unwrap();
    assert!(cached_source("jest-date-mock", "module.exports = 1;", &file).is_none());
    assert_eq!(std::fs::read_to_string(file).unwrap(), "keep");
}

#[test]
fn directory_at_cache_file_path_fails_closed() {
    let root = Scratch::new();
    let path = cached_source("jest-date-mock", "module.exports = 1;", &root.0).unwrap();
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    assert!(cached_source("jest-date-mock", "module.exports = 1;", &root.0).is_none());
    assert!(path.is_dir());
}

#[test]
fn resolver_reads_child_process_host_environment() {
    if let Ok(mode) = std::env::var("TT_PLUGIN_MOCKS_UNIT_CHILD") {
        let result = resolve("jest-date-mock");
        if mode == "enabled" {
            let path = result.unwrap();
            assert_eq!(
                std::fs::read_to_string(path).unwrap(),
                source("jest-date-mock").unwrap().1
            );
        } else {
            assert!(result.is_none());
        }
        return;
    }
    let root = Scratch::new();
    for (mode, value) in [("enabled", "true"), ("disabled", "0")] {
        let run = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "plugin_mocks::tests::resolver_reads_child_process_host_environment",
                "--nocapture",
            ])
            .env("TT_PLUGIN_MOCKS_UNIT_CHILD", mode)
            .env("TURBO_DATE_MOCK", value)
            .env("TURBO_CACHE_DIR", &root.0)
            .output()
            .unwrap();
        assert!(
            run.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        );
    }
}
