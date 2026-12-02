use super::LegacyAddonTransport;
use serde_json::{json, Value};
use std::time::Duration;

fn start() -> LegacyAddonTransport {
    LegacyAddonTransport::start("node", Duration::from_secs(5)).unwrap()
}

#[test]
fn validated_response_can_be_returned_without_reserializing() {
    let mut worker = start();
    let raw = worker.request_raw(json!({"op":"ping"})).unwrap();
    assert_eq!(raw.trim(), r#"{"id":2,"ok":true,"value":"pong"}"#);
}
fn fixture() -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("turbo-legacy-transport-{}.cjs", std::process::id()));
    std::fs::write(
        &path,
        "console.log('addon output'); module.exports = { add(a,b) { return a+b; } };",
    )
    .unwrap();
    path
}
fn load(worker: &mut LegacyAddonTransport) -> Value {
    worker
        .request(json!({"op":"load", "path":fixture()}))
        .unwrap()
}
#[test]
fn startup_and_sequential_requests_are_isolated() {
    let mut worker = start();
    let loaded = load(&mut worker);
    let reference = loaded["value"]["ref"].as_u64().unwrap();
    assert_eq!(
        worker
            .request(json!({"op":"call","ref":reference,"key":"add","args":[2,3]}))
            .unwrap()["value"],
        5
    );
    assert_eq!(
        worker
            .request(json!({"op":"get","ref":999999,"key":"x"}))
            .unwrap()["error"]["code"],
        "ERR_BRIDGE_REF"
    );
}
#[test]
fn missing_executable_is_reported() {
    assert!(LegacyAddonTransport::start(
        "/nonexistent/turbo-test-node",
        Duration::from_millis(200)
    )
    .is_err());
}
#[test]
fn malformed_response_and_wrong_id_fail_closed() {
    let bad_json = "require('fs').writeSync(3,'oops\\n')";
    let wrong_id = "require('fs').writeSync(3,'{\\\"id\\\":999,\\\"ok\\\":true}\\n')";
    let error = LegacyAddonTransport::start_with_source("node", Duration::from_secs(2), bad_json)
        .err()
        .unwrap();
    assert!(error.contains("invalid JSON"), "{error}");
    let error = LegacyAddonTransport::start_with_source("node", Duration::from_secs(2), wrong_id)
        .err()
        .unwrap();
    assert!(error.contains("unexpected request id"), "{error}");
    let bad_utf8 = "require('fs').writeSync(3,Buffer.from([255,10]))";
    let error = LegacyAddonTransport::start_with_source("node", Duration::from_secs(2), bad_utf8)
        .err()
        .unwrap();
    assert!(error.contains("invalid JSON"), "{error}");
}
#[test]
fn crashing_or_stalled_worker_is_reaped() {
    for source in ["process.exit(7)", "while (true) {}"] {
        let err =
            LegacyAddonTransport::start_with_source("node", Duration::from_millis(150), source)
                .err()
                .unwrap();
        assert!(!err.is_empty());
    }
}
#[test]
fn oversized_request_is_rejected_and_worker_disposed() {
    let mut worker = start();
    assert!(worker
        .request(json!({"op":"load","path":"x".repeat(1024*1024+1)}))
        .is_err());
    assert!(worker.request(json!({"op":"ping"})).is_err());
}
#[test]
fn drop_reaps_worker() {
    let worker = start();
    let pid = worker.pid();
    drop(worker);
    let result = unsafe { libc::kill(pid as i32, 0) };
    assert_eq!(result, -1);
    assert_eq!(
        std::io::Error::last_os_error().raw_os_error(),
        Some(libc::ESRCH)
    );
}
#[test]
fn concurrent_workers_do_not_share_references() {
    let threads: Vec<_> = (0..2)
        .map(|_| {
            std::thread::spawn(|| {
                let mut worker = start();
                let object = load(&mut worker);
                worker
                    .request(json!({"op":"release", "ref":object["value"]["ref"]}))
                    .unwrap();
                object["ok"].as_bool().unwrap()
            })
        })
        .collect();
    for thread in threads {
        assert!(thread.join().unwrap());
    }
}

#[test]
fn slowly_dripping_response_cannot_extend_deadline() {
    let began = std::time::Instant::now();
    let source = "const f=require('fs'); setInterval(()=>f.writeSync(3,'x'),20)";
    assert!(
        LegacyAddonTransport::start_with_source("node", Duration::from_millis(200), source)
            .is_err()
    );
    assert!(began.elapsed() < Duration::from_secs(5));
}

#[test]
fn timeout_during_request_reaps_worker() {
    let source = r#"const f=require('fs'); let n=0; require('fs').createReadStream(null,{fd:4}).on('data', b=>{ n++; if(n===1) f.writeSync(3,'{\"id\":1,\"ok\":true,\"value\":\"pong\"}\n'); else while(true) {} });"#;
    let mut worker =
        LegacyAddonTransport::start_with_source("node", Duration::from_secs(5), source).unwrap();
    worker.timeout = Duration::from_millis(200);
    let pid = worker.pid();
    assert!(worker.request(json!({"op":"ping"})).is_err());
    assert_eq!(unsafe { libc::kill(pid as i32, 0) }, -1);
    assert_eq!(
        std::io::Error::last_os_error().raw_os_error(),
        Some(libc::ESRCH)
    );
}

#[test]
fn oversized_worker_response_is_rejected() {
    let source = "require('fs').writeSync(3, 'x'.repeat(1024*1024+2))";
    let error = LegacyAddonTransport::start_with_source("node", Duration::from_secs(2), source)
        .err()
        .unwrap();
    assert!(error.contains("response exceeds frame limit"), "{error}");
}

#[test]
fn invalid_request_envelopes_fail_closed_before_sending() {
    assert!(LegacyAddonTransport::start("node", Duration::ZERO)
        .err()
        .unwrap()
        .contains("must be nonzero"));
    let mut worker = start();
    let error = worker.request(json!({"id":99,"op":"ping"})).unwrap_err();
    assert!(error.contains("must not contain id"), "{error}");
    assert!(worker
        .request(json!({"op":"ping"}))
        .unwrap_err()
        .contains("closed"));
    assert!(super::encode_frame(&json!([]))
        .unwrap_err()
        .contains("must be an object"));
    assert!(super::validate_response(&json!({"id":7,"ok":null}), 7)
        .unwrap_err()
        .contains("invalid response"));
}

#[test]
fn duplicating_an_invalid_protocol_descriptor_reports_the_os_error() {
    let error = super::duplicate_fd(-1).unwrap_err();
    assert_eq!(error.raw_os_error(), Some(libc::EBADF));
}

#[test]
fn unix_channel_flush_keeps_protocol_bytes_intact() {
    use std::io::{Read, Write};
    let (writer, mut reader) = std::os::unix::net::UnixStream::pair().unwrap();
    let mut channel = super::Channel::Unix(writer);
    channel.write_all(b"frame\n").unwrap();
    channel.flush().unwrap();
    let mut data = [0; 6];
    reader.read_exact(&mut data).unwrap();
    assert_eq!(&data, b"frame\n");
}
