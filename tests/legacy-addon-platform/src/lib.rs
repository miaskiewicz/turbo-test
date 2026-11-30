#![cfg(test)]
//! The shared production transport can be tested without building the host V8 SDK.
#[path = "../../../src/legacy_addon_source.rs"]
mod legacy_addon_source;
#[path = "../../../src/legacy_addon_transport.rs"]
mod legacy_addon_transport;

#[test]
fn embedded_guest_source_parses_as_javascript() {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let mut child = Command::new("node")
        .args(["--check", "--input-type=commonjs", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start Node syntax check");
    let mut stdin = child.stdin.take().expect("piped source input");
    stdin
        .write_all(legacy_addon_source::guest_source().as_bytes())
        .expect("send embedded guest source");
    drop(stdin);
    let output = child.wait_with_output().expect("finish Node syntax check");
    assert!(
        output.status.success(),
        "embedded guest source did not parse: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}
