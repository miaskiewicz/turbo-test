use super::*;

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static SEQUENCE: AtomicU64 = AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "turbo-canvas-axe-unit-{}-{}",
            std::process::id(),
            SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&root).unwrap();
        Self(root)
    }
    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
    fn file(&self, name: &str, content: &[u8]) -> PathBuf {
        let path = self.path(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, content).unwrap();
        path
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn flags_accept_only_documented_values_and_never_treat_unknown_values_as_enabled() {
    for value in [None, Some("0"), Some("false")] {
        assert_eq!(parse_flag("FLAG", value), Ok(false));
    }
    for value in ["1", "true"] {
        assert_eq!(parse_flag("FLAG", Some(value)), Ok(true));
    }
    assert_eq!(
        parse_flag("FLAG", Some("on")),
        Err("FLAG expects 0, 1, false or true".to_owned())
    );
    let missing = format!("__TT_CANVAS_AXE_UNSET_{}", std::process::id());
    assert_eq!(enabled(&missing), Ok(false));
}

#[test]
fn resolver_handles_disabled_invalid_unrelated_and_missing_engine_contracts() {
    let fixture = Fixture::new();
    let cache = fixture.path("cache");
    assert!(resolve_with_switch(Ok(false), "jest-axe", &fixture.0, &cache).is_none());
    assert!(resolve_with_switch(Err("invalid".into()), "jest-axe", &fixture.0, &cache).is_none());
    assert!(resolve_with_switch(Ok(true), "other-package", &fixture.0, &cache).is_none());
    assert!(engine(&fixture.0).is_none());
    let missing = resolve_with_switch(Ok(true), "jest-axe", &fixture.0, &cache).unwrap();
    let script = std::fs::read_to_string(missing).unwrap();
    assert!(script.contains("requires a real installed axe-core"));
    let matchers =
        resolve_with_switch(Ok(true), "vitest-axe/matchers", &fixture.0, &cache).unwrap();
    assert_eq!(
        std::fs::read_to_string(matchers).unwrap(),
        "module.exports={toHaveNoViolations:globalThis.__ttAxeMatcher};"
    );
    // Public entry stays disabled in the default unit-test environment.
    assert!(resolve("other-package", &fixture.0, &cache).is_none());
}

#[test]
fn installed_engine_entry_and_bytes_define_project_specific_adapter_cache_identity() {
    let fixture = Fixture::new();
    let from = fixture.path("nested/project/tests");
    std::fs::create_dir_all(&from).unwrap();
    let entry = fixture.file(
        "node_modules/axe-core/axe.js",
        b"/* dependency identity fixture; never executed as an engine */",
    );
    assert_eq!(engine(&from), Some(entry.clone()));
    let cache = fixture.path("cache");
    let jest = resolve_with_switch(Ok(true), "jest-axe", &from, &cache).unwrap();
    let vitest = resolve_with_switch(Ok(true), "vitest-axe", &from, &cache).unwrap();
    let jest_source = std::fs::read_to_string(&jest).unwrap();
    assert!(jest_source.contains("const jestMode = true"));
    assert!(jest_source.contains(&serde_json::to_string(&entry).unwrap()));
    assert!(
        std::fs::read_to_string(vitest)
            .unwrap()
            .contains("const jestMode = false")
    );
    assert_eq!(adapter("jest-axe", &from, &cache), Some(jest.clone()));
    std::fs::write(&entry, b"/* changed engine bytes */").unwrap();
    assert_ne!(adapter("jest-axe", &from, &cache), Some(jest));
    assert!(render_adapter("jest-axe", &fixture.path("gone.js"), &cache).is_none());
}

#[cfg(unix)]
#[test]
fn non_unicode_dependency_paths_fail_cleanly_instead_of_generating_invalid_js() {
    use std::os::unix::ffi::OsStringExt;
    let fixture = Fixture::new();
    let bad = fixture.0.join(std::ffi::OsString::from_vec(vec![0xff]));
    assert!(render_adapter("jest-axe", &bad, &fixture.path("cache")).is_none());
}

#[test]
fn cache_publication_reuses_valid_files_repairs_bad_bytes_and_never_leaves_partial_files() {
    let fixture = Fixture::new();
    let cache = fixture.path("cache");
    let first = write(&cache, "contract", b"complete source").unwrap();
    assert_eq!(std::fs::read(&first).unwrap(), b"complete source");
    assert_eq!(
        write(&cache, "contract", b"complete source"),
        Some(first.clone())
    );
    std::fs::write(&first, b"damaged source").unwrap();
    assert_eq!(
        write(&cache, "contract", b"complete source"),
        Some(first.clone())
    );
    assert_eq!(std::fs::read(first).unwrap(), b"complete source");
    let blocked = fixture.file("blocked-cache", b"regular file");
    assert!(write(&blocked, "cannot-write", b"source").is_none());
    let directory = fixture.path("directory-as-temporary");
    std::fs::create_dir(&directory).unwrap();
    assert!(publish(&fixture.path("file"), &directory, b"source").is_none());
    let destination_directory = fixture.path("existing-destination-directory");
    std::fs::create_dir(&destination_directory).unwrap();
    let temporary = fixture.path("temporary-source");
    assert!(publish(&destination_directory, &temporary, b"source").is_none());
    assert!(!temporary.exists());
    assert!(destination_directory.is_dir());
    assert_ne!(
        temporary_path(&fixture.path("unique")),
        temporary_path(&fixture.path("unique"))
    );
}

#[test]
fn installer_propagates_flags_and_js_failures_and_recovers_for_the_next_setup() {
    crate::runner::init_v8();
    let isolate = &mut v8::Isolate::new(crate::runner::framework_snapshot().create_params());
    v8::scope!(let scope, isolate);
    let context = v8::Context::new(scope, Default::default());
    let scope = &mut v8::ContextScope::new(scope, context);
    assert!(install(scope).is_ok());
    assert!(install_with_options(scope, Ok(false), Ok(false)).is_ok());
    assert_eq!(
        install_with_options(scope, Err("bad canvas".into()), Ok(false)),
        Err("bad canvas".into())
    );
    assert_eq!(
        install_with_options(scope, Ok(false), Err("bad axe".into())),
        Err("bad axe".into())
    );
    // The unit realm has no browser canvas host. Installing the real wrapper must report it.
    run_script(
        scope,
        "delete globalThis.HTMLCanvasElement; delete globalThis.__ttInstallCanvasMock;",
    )
    .unwrap();
    assert!(
        install_with_options(scope, Ok(true), Ok(false))
            .unwrap_err()
            .contains("requires a DOM environment")
    );
    // A configured embedder hook is invoked exactly according to its switches.
    run_script(scope, "globalThis.canvasInstallCount=0;globalThis.axeInstallCount=0;globalThis.__ttInstallCanvasMock=()=>{canvasInstallCount++};globalThis.__ttInstallAxeMatcher=()=>{axeInstallCount++};").unwrap();
    install_with_options(scope, Ok(true), Ok(false)).unwrap();
    install_with_options(scope, Ok(false), Ok(true)).unwrap();
    install_with_options(scope, Ok(true), Ok(true)).unwrap();
    run_script(
        scope,
        "if(canvasInstallCount!==2||axeInstallCount!==2)throw Error('wrong installation count')",
    )
    .unwrap();
    assert!(
        run_script(scope, "if (")
            .unwrap_err()
            .contains("SyntaxError")
    );
    assert!(
        run_script(scope, "throw new Error('unit setup failure')")
            .unwrap_err()
            .contains("unit setup failure")
    );
    run_script(scope, "globalThis.setupRecovered=true").unwrap();
    assert_eq!(install_error(None), "optional canvas/axe setup: ");
    assert_eq!(
        install_error(Some("diagnostic".into())),
        "optional canvas/axe setup: diagnostic"
    );
}
