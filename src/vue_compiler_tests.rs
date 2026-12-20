use super::*;
use std::io::Read;
use std::os::unix::process::ExitStatusExt;
use std::process::Child;

struct CompilerChild(Child);
impl Drop for CompilerChild {
    fn drop(&mut self) {
        if matches!(self.0.try_wait(), Ok(None)) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

fn compiler_child(script: &str, piped: bool) -> CompilerChild {
    let child = Command::new("/bin/sh")
        .args(["-c", script])
        .env_clear()
        .stdin(if piped { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    CompilerChild(child)
}

fn assert_already_reaped(child: &Child) {
    let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
    let status = unsafe {
        libc::waitid(
            libc::P_PID,
            child.id() as libc::id_t,
            &mut info,
            libc::WEXITED | libc::WNOHANG | libc::WNOWAIT,
        )
    };
    assert_eq!(status, -1);
    assert_eq!(
        std::io::Error::last_os_error().raw_os_error(),
        Some(libc::ECHILD)
    );
}

#[test]
fn missing_compiler_input_pipe_terminates_and_reaps_the_owned_child() {
    let mut child = compiler_child("exec /bin/sleep 60", false);
    let error = request_or_terminate(&mut child.0, b"compile input").unwrap_err();
    assert_eq!(error, "compiler stdin unavailable");
    assert_already_reaped(&child.0);
    assert_eq!(child.0.wait().unwrap().signal(), Some(libc::SIGKILL));
}

#[test]
fn broken_compiler_input_pipe_preserves_error_and_reaps_the_owned_child() {
    let mut child = compiler_child("exec 0<&-; printf ready; exec /bin/sleep 60", true);
    let mut ready = [0; 5];
    child
        .0
        .stdout
        .take()
        .unwrap()
        .read_exact(&mut ready)
        .unwrap();
    assert_eq!(&ready, b"ready");
    // Exceed pipe capacity so inherited read aliases cannot accept the entire request.
    let source = vec![b'x'; 1_048_576];
    let error = request_or_terminate(&mut child.0, &source).unwrap_err();
    assert_eq!(
        error,
        std::io::Error::from_raw_os_error(libc::EPIPE).to_string()
    );
    assert_already_reaped(&child.0);
    assert_eq!(child.0.wait().unwrap().signal(), Some(libc::SIGKILL));
}

#[test]
fn compiler_input_request_writes_exact_bytes_and_closes_its_pipe() {
    let mut child = compiler_child("exec /bin/cat", true);
    let source = "<template>héllo</template>".as_bytes();
    request_or_terminate(&mut child.0, source).unwrap();
    let mut output = Vec::new();
    child
        .0
        .stdout
        .take()
        .unwrap()
        .read_to_end(&mut output)
        .unwrap();
    assert_eq!(output, source);
    assert!(child.0.wait().unwrap().success());
}

#[test]
fn compiled_cache_reclaims_old_results_at_its_limit_and_keeps_the_new_result() {
    COMPILED.with(|cache| cache.borrow_mut().clear());
    for index in 0..256_u64 {
        cache_compiled(
            (PathBuf::from(format!("cached-{index}.vue")), index),
            "export default 1;",
        );
    }
    COMPILED.with(|cache| assert_eq!(cache.borrow().len(), 256));
    let fresh = (PathBuf::from("fresh.vue"), 999);
    cache_compiled(fresh.clone(), "export default 42;");
    COMPILED.with(|cache| {
        let cache = cache.borrow();
        assert_eq!(cache.len(), 1);
        assert_eq!(
            cache.get(&fresh).map(String::as_str),
            Some("export default 42;")
        );
    });
    COMPILED.with(|cache| cache.borrow_mut().clear());
}

#[test]
fn compatibility_mode_is_explicit_and_rejects_unknown_values() {
    assert_eq!(compatibility_flag(None), Ok(false));
    assert_eq!(compatibility_flag(Some("")), Ok(false));
    assert_eq!(compatibility_flag(Some("0")), Ok(false));
    assert_eq!(compatibility_flag(Some("1")), Ok(true));
    assert_eq!(
        compatibility_flag(Some("yes")),
        Err("Unsupported TURBO_VUE_COMPAT value: \"yes\"; expected 0 or 1".to_owned())
    );
}

struct VueFixture(PathBuf);
impl VueFixture {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "turbo-vue-unit-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("package.json"), "{}").unwrap();
        std::os::unix::fs::symlink(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("node_modules"),
            dir.join("node_modules"),
        )
        .unwrap();
        Self(dir)
    }
}
impl Drop for VueFixture {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn compatibility_bypasses_memo_and_reads_changed_external_template_content() {
    let fixture = VueFixture::new();
    let component = fixture.0.join("External.vue");
    let external = fixture.0.join("part.html");
    let source = "<template src=\"./part.html\"></template>";
    COMPILED.with(|cache| cache.borrow_mut().clear());
    std::fs::write(&external, "<p>first external</p>").unwrap();
    let first = compiled_with_flag(&component, source, Some("1")).unwrap();
    assert!(first.contains("first external"), "{first}");
    std::fs::write(&external, "<p>changed external</p>").unwrap();
    let second = compiled_with_flag(&component, source, Some("1")).unwrap();
    assert!(second.contains("changed external"), "{second}");
    assert!(!second.contains("first external"));
    COMPILED.with(|cache| assert!(cache.borrow().is_empty()));
    let off = compiled_with_flag(&component, source, Some("0")).unwrap_err();
    assert!(
        off.contains("External or preprocessed Vue templates are not supported"),
        "{off}"
    );
    std::fs::remove_file(external).unwrap();
    let missing = compiled_with_flag(&component, source, Some("1")).unwrap_err();
    assert!(missing.contains("ENOENT"), "{missing}");
}

#[test]
fn default_compile_memo_keeps_valid_output_and_invalid_flags_do_not_start_compiler() {
    let fixture = VueFixture::new();
    let component = fixture.0.join("Default.vue");
    let source = "<template><p>memo remains valid</p></template>";
    COMPILED.with(|cache| cache.borrow_mut().clear());
    let first = compiled_with_flag(&component, source, None).unwrap();
    assert!(first.contains("memo remains valid"), "{first}");
    let cached = compiled_with_flag(&component, source, Some("0")).unwrap();
    assert_eq!(cached, first);
    COMPILED.with(|cache| assert_eq!(cache.borrow().len(), 1));
    let invalid = compiled_with_flag(&component, source, Some("invalid")).unwrap_err();
    assert!(
        invalid.contains("Unsupported TURBO_VUE_COMPAT"),
        "{invalid}"
    );
}

#[test]
fn mapped_coverage_mode_requires_explicit_vue_and_valid_compatibility() {
    assert_eq!(super::coverage_mode_for(false, Some("1")), Ok(false));
    assert_eq!(super::coverage_mode_for(false, Some("invalid")), Ok(false));
    for value in [None, Some(""), Some("0")] {
        assert_eq!(super::coverage_mode_for(true, value), Ok(false));
    }
    assert_eq!(super::coverage_mode_for(true, Some("1")), Ok(true));
    assert!(super::coverage_mode_for(true, Some("invalid")).is_err());
}

#[test]
fn coverage_source_read_failures_preserve_filesystem_and_utf8_errors() {
    let fixture = VueFixture::new();
    let missing = fixture.0.join("missing-component.vue");
    let expected = std::fs::read_to_string(&missing).unwrap_err().to_string();
    assert_eq!(coverage_javascript(&missing, false).unwrap_err(), expected);

    let corrupt = fixture.0.join("corrupt-component.vue");
    std::fs::write(&corrupt, [0xff, 0xfe]).unwrap();
    let expected = std::fs::read_to_string(&corrupt).unwrap_err().to_string();
    assert_eq!(coverage_javascript(&corrupt, true).unwrap_err(), expected);
    assert_eq!(std::fs::read(corrupt).unwrap(), [0xff, 0xfe]);
}

#[test]
fn invalid_unicode_component_paths_fail_before_compiler_request_serialization() {
    use std::os::unix::ffi::OsStringExt;
    let fixture = VueFixture::new();
    let path = fixture
        .0
        .join(std::ffi::OsString::from_vec(b"invalid-\xff.vue".to_vec()));
    let source = "<template><p>valid source at invalid path</p></template>";
    let source_file = fixture.0.join("valid-source.vue");
    std::fs::write(&source_file, source).unwrap();
    assert_eq!(
        invoke(&path, source, true).unwrap_err(),
        "Vue SFC paths must be valid UTF-8"
    );
    // APFS rejects invalid byte names; validate the real read-to-request boundary instead.
    let input = std::fs::read_to_string(&source_file);
    assert_eq!(
        coverage_input(&path, input, false).unwrap_err(),
        "Vue SFC paths must be valid UTF-8"
    );
    assert_eq!(std::fs::read_to_string(source_file).unwrap(), source);
}

fn assert_compiler_protocol_failure(mode: &str, component: &Path) {
    match mode {
        "json" => {
            let expected = serde_json::from_slice::<serde_json::Value>(b"not-json\n")
                .unwrap_err()
                .to_string();
            assert_eq!(invoke_payload("{}").unwrap_err(), expected);
        }
        "code" => assert_eq!(
            coverage_javascript(component, false).unwrap_err(),
            "Vue compiler returned no code"
        ),
        "metadata" => assert_eq!(
            coverage_javascript(component, true).unwrap_err(),
            "Vue coverage map requires string source"
        ),
        unexpected => panic!("unknown compiler protocol scenario: {unexpected}"),
    }
}

fn protocol_compiler(dir: &Path, mode: &str, payload: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let path = dir.join(format!("protocol-{mode}.sh"));
    let script = format!(
        "#!/bin/sh\n[ \"$1\" = '--eval' ] || exit 17\n/bin/cat >/dev/null\n/bin/cat <<'TT_VUE_PROTOCOL'\n{payload}\nTT_VUE_PROTOCOL\n"
    );
    std::fs::write(&path, script).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

#[test]
fn coverage_compiler_rejects_successful_malformed_protocols() {
    const CHILD: &str = "TT_VUE_PROTOCOL_UNIT_CHILD";
    const DIRECTORY: &str = "TT_VUE_PROTOCOL_UNIT_DIRECTORY";
    if let Ok(mode) = std::env::var(CHILD) {
        let component = PathBuf::from(std::env::var_os(DIRECTORY).unwrap()).join("Protocol.vue");
        assert_compiler_protocol_failure(&mode, &component);
        return;
    }
    let fixture = VueFixture::new();
    let component = fixture.0.join("Protocol.vue");
    std::fs::write(
        &component,
        "<template><p>real component source</p></template>",
    )
    .unwrap();
    for (mode, payload) in [
        ("json", "not-json"),
        ("code", "{}"),
        ("metadata", r#"{"code":"export default {};","coverage":{}}"#),
    ] {
        let compiler = protocol_compiler(&fixture.0, mode, payload);
        let output = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "vue::compiler_tests::coverage_compiler_rejects_successful_malformed_protocols",
                "--nocapture",
            ])
            .env(CHILD, mode)
            .env(DIRECTORY, &fixture.0)
            .env("TURBO_NODE_EXECUTABLE", compiler)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{mode}: {}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            String::from_utf8_lossy(&output.stdout).contains("1 passed; 0 failed"),
            "the exact protocol test must run: {}",
            String::from_utf8_lossy(&output.stdout)
        );
    }
    assert_eq!(
        std::fs::read_to_string(component).unwrap(),
        "<template><p>real component source</p></template>"
    );
}

fn assert_vue_host_default_scenario(mode: &str, component: &Path) {
    match mode {
        "ordinary" => {
            let esm = load(component, false).unwrap();
            assert!(esm.contains("choose"), "{esm}");
            assert!(esm.contains("ordinary template"), "{esm}");
            assert!(esm.contains("__sfc__.render"), "{esm}");
            assert!(!esm.contains("value: boolean"), "{esm}");
            let commonjs = load(component, true).unwrap();
            assert!(commonjs.contains("choose"), "{commonjs}");
            assert!(commonjs.contains("require("), "{commonjs}");
        }
        "legacy" => assert_eq!(
            coverage_load(component, false).unwrap_err(),
            "Vue SFC coverage source mapping is not supported yet"
        ),
        unexpected => panic!("unknown Vue host-default scenario: {unexpected}"),
    }
}

#[test]
fn ordinary_vue_loader_and_legacy_coverage_rejection_keep_host_flag_defaults() {
    const CHILD: &str = "TT_VUE_HOST_DEFAULT_UNIT_CHILD";
    const DIRECTORY: &str = "TT_VUE_HOST_DEFAULT_UNIT_DIRECTORY";
    if let Ok(mode) = std::env::var(CHILD) {
        let component = PathBuf::from(std::env::var_os(DIRECTORY).unwrap()).join("Ordinary.vue");
        assert_vue_host_default_scenario(&mode, &component);
        return;
    }
    let fixture = VueFixture::new();
    let component = fixture.0.join("Ordinary.vue");
    let source = "<script lang=\"ts\">export function choose(value: boolean) { return value ? 'yes' : 'no'; } export default {};</script><template><p>ordinary template</p></template>";
    std::fs::write(&component, source).unwrap();
    for (mode, flag) in [("ordinary", None), ("legacy", None), ("legacy", Some("0"))] {
        let mut command = Command::new(std::env::current_exe().unwrap());
        command
            .args([
                "--exact",
                "vue::compiler_tests::ordinary_vue_loader_and_legacy_coverage_rejection_keep_host_flag_defaults",
                "--nocapture",
            ])
            .env(CHILD, mode)
            .env(DIRECTORY, &fixture.0)
            .env("TURBO_VUE", "1")
            .env_remove("TURBO_VUE_COMPAT")
            .env_remove("TURBO_NODE_EXECUTABLE");
        if let Some(flag) = flag {
            command.env("TURBO_VUE_COMPAT", flag);
        }
        if mode == "legacy" {
            // Legacy rejection must precede compilation, even with real Vue installed.
            command.env("TURBO_NODE_EXECUTABLE", fixture.0.join("missing-node"));
        }
        let output = command.output().unwrap();
        assert!(
            output.status.success(),
            "{mode}/{flag:?}: {}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            String::from_utf8_lossy(&output.stdout).contains("1 passed; 0 failed"),
            "the exact Vue default test must run: {}",
            String::from_utf8_lossy(&output.stdout)
        );
    }
    assert_eq!(std::fs::read_to_string(component).unwrap(), source);
}
