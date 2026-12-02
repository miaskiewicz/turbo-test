use super::*;

fn source(body: &str) -> String {
    format!(
        r#"
const net = require('node:net');
const [host,port] = process.env.TURBO_LEGACY_BRIDGE_ENDPOINT.split(':');
const socket = net.connect({{host,port:Number(port)}}, () => {{
 socket.setNoDelay(true);
 socket.write(JSON.stringify({{bridgeToken:process.env.TURBO_LEGACY_BRIDGE_TOKEN}})+'\n');
 {body}
}});
socket.on('error',()=>process.exit(1));
"#
    )
}
fn tcp(source: &str) -> LegacyAddonTransport {
    tcp::create("node", source, Duration::from_secs(3)).unwrap()
}
fn production_tcp(source: &str) -> LegacyAddonTransport {
    // Match the real bridge budget: production also starts a Node I/O worker thread.
    tcp::create("node", source, Duration::from_secs(10)).unwrap()
}
fn pong_source() -> String {
    source(
        r#"let pending=''; socket.on('data',data=>{ pending+=data; let index; while((index=pending.indexOf('\n'))>=0) { const frame=JSON.parse(pending.slice(0,index)); pending=pending.slice(index+1); socket.write(JSON.stringify({id:frame.id,ok:true,value:'pong'})+'\n'); } });"#,
    )
}

#[test]
fn tcp_authentication_and_sequential_requests_are_portable() {
    let mut transport = tcp(&pong_source());
    assert_eq!(
        transport.request(json!({"op":"ping"})).unwrap()["value"],
        "pong"
    );
    assert_eq!(
        transport.request(json!({"op":"ping"})).unwrap()["value"],
        "pong"
    );
}

#[test]
fn tcp_rejects_wrong_authentication_and_reaps_startup_failures() {
    let wrong = source("socket.write('{}\\n');")
        .replace("process.env.TURBO_LEGACY_BRIDGE_TOKEN", "'wrong'");
    let error = tcp::create("node", &wrong, Duration::from_secs(2))
        .err()
        .unwrap();
    assert!(error.contains("authentication"), "{error}");
    for child in ["process.exit(7)", "setInterval(()=>{},100)"] {
        assert!(tcp::create("node", child, Duration::from_millis(150)).is_err());
    }
}

#[test]
fn tcp_poll_retains_fragmented_frames_across_timeouts() {
    let worker =
        source("socket.write('{\"event\":'); setTimeout(()=>socket.write('\"ready\"}\\n'),100);");
    let mut transport = tcp(&worker);
    assert!(transport
        .poll_frame(Duration::from_millis(10))
        .unwrap()
        .is_none());
    let frame = transport
        .read_frame_until(transport.request_deadline().unwrap())
        .unwrap();
    assert_eq!(frame, json!({"event":"ready"}));
}

#[test]
fn tcp_framing_keeps_events_and_request_responses_separate() {
    let worker = source(
        r#"socket.on('data',data=>{ const request=JSON.parse(data.toString()); socket.write(JSON.stringify({event:'callback',call:7})+'\n'+JSON.stringify({id:request.id,ok:true,value:42})+'\n'); });"#,
    );
    let mut transport = tcp(&worker);
    let id = transport.begin_request(json!({"op":"call"})).unwrap();
    let deadline = transport.request_deadline().unwrap();
    assert_eq!(
        transport.read_frame_until(deadline).unwrap()["event"],
        "callback"
    );
    assert_eq!(
        transport.read_frame_until(deadline).unwrap(),
        json!({"id":id,"ok":true,"value":42})
    );
}

#[test]
fn tcp_rejects_oversized_and_invalid_frames() {
    for (body, expected) in [
        (
            "socket.write('x'.repeat(1024*1024+2));",
            "exceeds frame limit",
        ),
        ("socket.write('oops\\n');", "invalid JSON"),
        ("socket.write('[]\\n');", "invalid frame"),
    ] {
        let mut transport = tcp(&source(body));
        let error = transport
            .read_frame_until(transport.request_deadline().unwrap())
            .unwrap_err();
        assert!(error.contains(expected), "{error}");
        assert!(transport.request(json!({"op":"ping"})).is_err());
    }
}

#[test]
fn production_worker_uses_the_portable_tcp_bootstrap() {
    let mut transport = production_tcp(&crate::legacy_addon_source::worker_source());
    transport.handshake().unwrap();
    assert_eq!(
        transport.request(json!({"op":"ping"})).unwrap()["value"],
        "pong"
    );
}

#[test]
fn tcp_callback_replies_are_frames_without_request_ids() {
    let worker = source(
        r#"socket.on('data',data=>{ const request=JSON.parse(data.toString()); socket.write(JSON.stringify({event:'ack',call:request.call})+'\n'); });"#,
    );
    let mut transport = tcp(&worker);
    transport
        .send_frame(json!({"event":"callbackResult","call":17,"ok":true,"value":42}))
        .unwrap();
    let frame = transport
        .read_frame_until(transport.request_deadline().unwrap())
        .unwrap();
    assert_eq!(frame, json!({"event":"ack","call":17}));
}

#[test]
fn large_worker_source_avoids_windows_command_line_limit_and_is_removed() {
    let source = format!("/*{}*/\n{}", "x".repeat(80_000), pong_source());
    let mut transport = tcp(&source);
    let path = transport.source.as_ref().unwrap().path().to_path_buf();
    assert!(path.exists());
    assert_eq!(
        transport.request(json!({"op":"ping"})).unwrap()["value"],
        "pong"
    );
    drop(transport);
    assert!(!path.exists());
    assert!(!path.parent().unwrap().exists());
}

#[test]
fn source_lifetime_cleans_up_startup_and_protocol_failures() {
    let mut transport = tcp(&pong_source());
    let path = transport.source.as_ref().unwrap().path().to_path_buf();
    assert!(transport
        .send_frame(json!({"data":"x".repeat(MAX_FRAME+1)}))
        .is_err());
    assert!(!path.exists());
    assert!(!path.parent().unwrap().exists());
}

#[test]
fn portable_missing_node_reports_spawn_failure() {
    let missing = std::env::temp_dir().join("turbo-test-missing-node-470-does-not-exist");
    let error = LegacyAddonTransport::start(missing.to_str().unwrap(), Duration::from_secs(2))
        .err()
        .expect("a missing Node executable must fail");
    assert!(error.contains("I/O"), "{error}");
}

#[test]
fn production_workers_can_run_concurrently_without_shared_channels() {
    let mut first = LegacyAddonTransport::start("node", Duration::from_secs(10)).unwrap();
    let mut second = LegacyAddonTransport::start("node", Duration::from_secs(10)).unwrap();
    assert_ne!(first.pid(), second.pid());
    assert_eq!(
        first.request(json!({"op":"ping"})).unwrap()["value"],
        "pong"
    );
    drop(first);
    assert_eq!(
        second.request(json!({"op":"ping"})).unwrap()["value"],
        "pong"
    );
}

#[test]
fn portable_handshake_rejects_an_unsupported_worker_protocol() {
    let old_protocol = pong_source().replace("value:'pong'", "value:'old-protocol'");
    let mut transport = tcp(&old_protocol);
    let path = transport.source.as_ref().unwrap().path().to_path_buf();
    let error = transport.handshake().unwrap_err();
    assert!(error.contains("handshake failed"), "{error}");
    drop(transport);
    assert!(!path.exists());
}

#[test]
fn tcp_channel_flush_keeps_protocol_bytes_intact() {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
    let writer = std::net::TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (mut reader, _) = listener.accept().unwrap();
    let mut channel = Channel::Tcp(writer);
    channel.write_all(b"frame\n").unwrap();
    channel.flush().unwrap();
    let mut data = [0; 6];
    reader.read_exact(&mut data).unwrap();
    assert_eq!(&data, b"frame\n");
}

#[test]
fn production_worker_startup_can_outlast_the_short_protocol_fixture_budget() {
    let source = format!(
        "Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,3200);\n{}",
        crate::legacy_addon_source::worker_source()
    );
    let mut transport = production_tcp(&source);
    transport.handshake().unwrap();
    assert_eq!(
        transport.request(json!({"op":"ping"})).unwrap()["value"],
        "pong"
    );
}
