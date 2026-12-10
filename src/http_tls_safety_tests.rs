use super::*;
use std::net::TcpListener;

#[test]
fn lost_handshake_worker_reports_failure_and_drop_closes_its_socket() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (mut peer, _) = listener.accept().unwrap();
    peer.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    let control = Arc::new(Control::default());
    remember_socket(&control, &client).unwrap();
    let (sender, receiver) = mpsc::channel();
    let mut pending = Pending {
        receiver,
        control: Some(Arc::clone(&control)),
        output: Vec::new(),
        finish: false,
        pending_ack: false,
        head: false,
        no_delay: true,
    };
    assert!(pending.poll().is_none());
    drop(sender);
    let error = pending.poll().unwrap().err().unwrap();
    assert_eq!(error.code, "ERR_TLS_HANDSHAKE_FAILED");
    assert_eq!(error.message, "HTTPS handshake worker exited");
    control.check().unwrap();
    drop(pending);
    assert_eq!(control.check().unwrap_err().code, "ECONNRESET");
    // The original client is still alive: cancellation must shut down all clones.
    assert_eq!(peer.read(&mut [0]).unwrap(), 0);
    drop(client);
}

#[test]
fn refused_tcp_and_noncertificate_handshake_errors_keep_their_codes() {
    let expected = io_error(TcpStream::connect(("127.0.0.1", 0)).unwrap_err());
    let error = connect_tcp("127.0.0.1", 0, &Control::default()).unwrap_err();
    assert_eq!(error.code, expected.code);
    let error = handshake_error(std::io::Error::other("peer broke the TLS exchange")).unwrap_err();
    assert_eq!(error.code, "ERR_TLS_HANDSHAKE_FAILED");
    assert_eq!(error.message, "peer broke the TLS exchange");
}
