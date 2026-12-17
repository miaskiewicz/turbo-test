use super::*;
use std::io::Read;
use std::os::unix::ffi::OsStringExt;
use std::os::unix::process::ExitStatusExt;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "svgr-unit-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn output(status: i32, stdout: &[u8], stderr: &[u8]) -> Output {
    Output {
        status: std::process::ExitStatus::from_raw(status << 8),
        stdout: stdout.into(),
        stderr: stderr.into(),
    }
}
fn child(script: &str, pipe: bool) -> std::process::Child {
    Command::new("/bin/sh")
        .args(["-c", script])
        .stdin(if pipe { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap()
}

#[test]
fn compiler_request_preserves_source_and_explicit_react_path() {
    let fixture = Fixture::new();
    let path = fixture.0.join("héllo.svg");
    std::fs::write(&path, "<svg><text>A &amp; B</text></svg>").unwrap();
    let request: serde_json::Value =
        serde_json::from_str(&input(&path, Some(Path::new("/real/react.js"))).unwrap()).unwrap();
    assert_eq!(request["source"], "<svg><text>A &amp; B</text></svg>");
    assert_eq!(request["filename"], path.to_str().unwrap());
    assert_eq!(request["react"], "/real/react.js");
    let request: serde_json::Value = serde_json::from_str(&input(&path, None).unwrap()).unwrap();
    assert!(request["react"].is_null());
    assert!(request["options"].is_string());
}

#[test]
fn invalid_source_paths_and_source_encoding_are_errors_not_panics() {
    let fixture = Fixture::new();
    assert!(input(&fixture.0.join("missing.svg"), None).is_err());
    let invalid = fixture.0.join("invalid.svg");
    std::fs::write(&invalid, [0xff]).unwrap();
    assert!(input(&invalid, None).is_err());
    let invalid_name = PathBuf::from(std::ffi::OsString::from_vec(vec![0xff]));
    assert_eq!(
        input(&invalid_name, None).unwrap_err(),
        "SVG paths must be valid UTF-8"
    );
    std::fs::write(&invalid, "<svg/>").unwrap();
    assert_eq!(
        input(&invalid, Some(&invalid_name)).unwrap_err(),
        "React paths must be valid UTF-8"
    );
}

#[test]
fn compiler_protocol_rejects_failure_malformed_json_and_missing_code() {
    assert_eq!(
        parse_output(output(1, b"ignored", b" bad SVG \n")).unwrap_err(),
        "bad SVG"
    );
    assert!(parse_output(output(0, b"{", b"")).is_err());
    assert_eq!(
        parse_output(output(0, b"{}", b"")).unwrap_err(),
        "SVGR compiler returned no code"
    );
    assert_eq!(
        parse_output(output(0, br#"{"code":7}"#, b"")).unwrap_err(),
        "SVGR compiler returned no code"
    );
    assert_eq!(
        parse_output(output(
            0,
            br#"{"code":"export default 1;","inputs":[7,"/missing/input.js"]}"#,
            b""
        ))
        .unwrap(),
        "export default 1;"
    );
    assert_eq!(
        parse_output(output(0, br#"{"code":"","inputs":false}"#, b"")).unwrap(),
        ""
    );
}

#[test]
fn compiler_input_bytes_close_the_pipe_and_reap_missing_or_broken_pipe_children() {
    let mut success = child("exec /bin/cat", true);
    send(&mut success, "<svg>héllo</svg>".as_bytes()).unwrap();
    let result = success.wait_with_output().unwrap();
    assert!(result.status.success());
    assert_eq!(result.stdout, "<svg>héllo</svg>".as_bytes());
    let mut missing = child("exec /bin/sleep 60", false);
    assert_eq!(
        send(&mut missing, b"request").unwrap_err(),
        "SVGR compiler stdin unavailable"
    );
    assert_eq!(
        missing.try_wait().unwrap().unwrap().signal(),
        Some(libc::SIGKILL)
    );
    let mut broken = child("exec 0<&-; printf ready; exec /bin/sleep 60", true);
    let mut ready = [0; 5];
    broken
        .stdout
        .take()
        .unwrap()
        .read_exact(&mut ready)
        .unwrap();
    assert_eq!(&ready, b"ready");
    assert_eq!(
        send(&mut broken, &vec![b'x'; 1_048_576]).unwrap_err(),
        std::io::Error::from_raw_os_error(libc::EPIPE).to_string()
    );
    assert_eq!(
        broken.try_wait().unwrap().unwrap().signal(),
        Some(libc::SIGKILL)
    );
}

#[test]
fn missing_node_and_bad_protocol_requests_fail_clearly() {
    let error = invoke(OsStr::new("/missing/turbo-svgr-node"), b"{}").unwrap_err();
    assert!(error.starts_with("cannot start Node SVGR compiler:"));
    let node = std::env::var_os("TURBO_NODE_EXECUTABLE").unwrap_or_else(|| "node".into());
    let error = parse_output(invoke(&node, b"{").unwrap()).unwrap_err();
    assert!(error.contains("SVGR compile failed:"), "{error}");
}

#[test]
fn error_modules_quote_user_paths_and_messages_without_code_injection() {
    let code = error_module(Path::new("bad'\".svg"), "bad\nSVG\";globalThis.evil=true;");
    assert!(code.starts_with("throw new Error(\"SVGR transform failed for "));
    assert!(code.contains("bad\\nSVG\\\";globalThis.evil=true;"));
    let json = code
        .strip_prefix("throw new Error(")
        .unwrap()
        .strip_suffix(");")
        .unwrap();
    let message: String = serde_json::from_str(json).unwrap();
    assert_eq!(
        message,
        "SVGR transform failed for bad'\".svg: bad\nSVG\";globalThis.evil=true;"
    );
}

#[test]
fn content_cache_is_stable_source_sensitive_and_reports_unwritable_paths() {
    let fixture = Fixture::new();
    let source = Path::new("/project/icon.svg");
    let first = cache_source(source, &fixture.0, "export default 1;").unwrap();
    assert_eq!(
        std::fs::read_to_string(&first).unwrap(),
        "export default 1;"
    );
    assert_eq!(
        cache_source(source, &fixture.0, "export default 1;").unwrap(),
        first
    );
    assert_ne!(
        cache_source(source, &fixture.0, "export default 2;").unwrap(),
        first
    );
    assert_ne!(
        cache_source(
            Path::new("/other/icon.svg"),
            &fixture.0,
            "export default 1;"
        )
        .unwrap(),
        first
    );
    assert!(cache_source(source, &fixture.0.join("not-created"), "source").is_none());
}

#[test]
fn real_compiler_output_and_file_resolution_preserve_errors() {
    let fixture = Fixture::new();
    let original = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/svgr_503/icon.svg");
    let source = compile(&original, None).unwrap();
    assert!(source.contains("createElement"));
    assert!(source.contains("#123456"));
    let generated = resolve(&original, &fixture.0, None).unwrap();
    assert_eq!(std::fs::read_to_string(generated).unwrap(), source);
    let failed = resolve(&fixture.0.join("missing.svg"), &fixture.0, None).unwrap();
    assert!(std::fs::read_to_string(failed)
        .unwrap()
        .contains("SVGR transform failed"));
    let missing = fixture.0.join("no-output-directory");
    assert!(resolve(&original, &missing, None).is_none());
}

#[test]
fn compiler_request_failure_propagates_through_invoke_and_compile() {
    // The real child closes its request reader without consuming a pipe-sized source.
    let error = invoke(OsStr::new("/usr/bin/false"), &vec![b'x'; 1_048_576]).unwrap_err();
    assert_eq!(
        error,
        std::io::Error::from_raw_os_error(libc::EPIPE).to_string()
    );
    let fixture = Fixture::new();
    let path = fixture.0.join("valid.svg");
    std::fs::write(&path, "<svg/>").unwrap();
    let error = compile_with_node(&path, None, OsStr::new("/missing/svgr-node")).unwrap_err();
    assert!(error.starts_with("cannot start Node SVGR compiler:"));
    assert!(compile_with_node(&fixture.0.join("missing.svg"), None, OsStr::new("node")).is_err());
}

#[test]
fn wait_result_errors_keep_the_operating_system_diagnostic() {
    let error = std::io::Error::new(
        std::io::ErrorKind::PermissionDenied,
        "cannot collect compiler output",
    );
    assert_eq!(
        parse_io_result(Err(error)).unwrap_err(),
        "cannot collect compiler output"
    );
    let result = parse_io_result(Ok(output(0, b"source", b"warnings"))).unwrap();
    assert!(result.status.success());
    assert_eq!(result.stdout, b"source");
    assert_eq!(result.stderr, b"warnings");
}

#[test]
fn flag_requires_exact_one_in_an_isolated_process() {
    const EXPECTED: &str = "TURBO_SVGR_UNIT_EXPECTED";
    if let Ok(expected) = std::env::var(EXPECTED) {
        assert_eq!(enabled(), expected == "on");
        return;
    }
    for (flag, expected) in [
        (None, "off"),
        (Some("0"), "off"),
        (Some("1"), "on"),
        (Some("true"), "off"),
        (Some("yes"), "off"),
    ] {
        let mut command = Command::new(std::env::current_exe().unwrap());
        command
            .args([
                "--exact",
                "svgr::tests::flag_requires_exact_one_in_an_isolated_process",
            ])
            .env_remove("TURBO_SVGR")
            .env(EXPECTED, expected);
        if let Some(flag) = flag {
            command.env("TURBO_SVGR", flag);
        }
        let result = command.output().unwrap();
        assert!(
            result.status.success(),
            "flag {flag:?}: {}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }
}
