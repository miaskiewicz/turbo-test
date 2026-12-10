//! Node HTTPS uses rustls and the existing incremental HTTP decoder.
//! DNS and the TLS handshake stay off the isolate thread. Plain HTTP does no TLS work.
use super::{fail, io_error, Result};
use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};
use serde_json::Value;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpStream, ToSocketAddrs};
use std::ops::Deref;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc, Arc, Mutex,
};
use std::time::{Duration, Instant};

type TlsStream = StreamOwned<ClientConnection, TcpStream>;
pub(super) enum Socket {
    Plain(TcpStream),
    Secure(Box<TlsStream>),
}
impl From<TcpStream> for Socket {
    fn from(value: TcpStream) -> Self {
        Self::Plain(value)
    }
}
impl Deref for Socket {
    type Target = TcpStream;
    fn deref(&self) -> &TcpStream {
        match self {
            Self::Plain(tcp) => tcp,
            Self::Secure(tls) => &tls.sock,
        }
    }
}
impl Read for Socket {
    fn read(&mut self, bytes: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Self::Plain(tcp) => tcp.read(bytes),
            Self::Secure(tls) => tls.read(bytes),
        }
    }
}
impl Write for Socket {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        match self {
            Self::Plain(tcp) => tcp.write(bytes),
            Self::Secure(tls) => tls.write(bytes),
        }
    }
    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            Self::Plain(tcp) => tcp.flush(),
            Self::Secure(tls) => tls.flush(),
        }
    }
}
#[derive(Default)]
struct Control {
    cancelled: AtomicBool,
    socket: Mutex<Option<TcpStream>>,
}
impl Control {
    fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
        if let Some(socket) = self
            .socket
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
        {
            let _ = socket.shutdown(Shutdown::Both);
        }
    }
    fn check(&self) -> Result<()> {
        if self.cancelled.load(Ordering::Acquire) {
            Err(fail("ECONNRESET", "HTTPS request was cancelled"))
        } else {
            Ok(())
        }
    }
}
pub(super) struct Pending {
    receiver: mpsc::Receiver<Result<Socket>>,
    control: Option<Arc<Control>>,
    pub output: Vec<u8>,
    pub finish: bool,
    pub pending_ack: bool,
    pub head: bool,
    pub no_delay: bool,
}
impl Pending {
    pub fn new(args: &Value) -> Result<Self> {
        let control = Arc::new(Control::default());
        let worker_control = Arc::clone(&control);
        let args = args.clone();
        let head = args["head"].as_bool().unwrap_or(false);
        let (sender, receiver) = mpsc::channel();
        std::thread::Builder::new()
            .name("turbo-test-https".into())
            .spawn(move || {
                let _ = sender.send(connect(&args, &worker_control));
            })
            .map_err(io_error)?;
        Ok(Self {
            receiver,
            control: Some(control),
            output: Vec::new(),
            finish: false,
            pending_ack: false,
            head,
            no_delay: true,
        })
    }
    pub fn poll(&mut self) -> Option<Result<Socket>> {
        match self.receiver.try_recv() {
            Ok(result) => {
                self.control.take();
                Some(result)
            }
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => Some(Err(fail(
                "ERR_TLS_HANDSHAKE_FAILED",
                "HTTPS handshake worker exited",
            ))),
        }
    }
}
impl Drop for Pending {
    fn drop(&mut self) {
        if let Some(control) = &self.control {
            control.cancel();
        }
    }
}

fn endpoint(args: &Value) -> Result<(&str, u16)> {
    let host = args["host"]
        .as_str()
        .ok_or_else(|| fail("ERR_INVALID_ARG_TYPE", "Missing HTTPS hostname"))?;
    let port = args["port"]
        .as_u64()
        .filter(|port| *port <= 65535)
        .ok_or_else(|| fail("ERR_SOCKET_BAD_PORT", "Invalid HTTPS port"))?;
    Ok((host, port as u16))
}
fn remember_socket(control: &Control, tcp: &TcpStream) -> Result<()> {
    *control.socket.lock().unwrap_or_else(|e| e.into_inner()) =
        Some(tcp.try_clone().map_err(io_error)?);
    control.check()
}
fn session(args: &Value, host: &str) -> Result<ClientConnection> {
    let name = args["servername"]
        .as_str()
        .filter(|name| !name.is_empty())
        .unwrap_or(host)
        .trim_matches(['[', ']'])
        .to_owned();
    let name = rustls::pki_types::ServerName::try_from(name)
        .map_err(|_| fail("ERR_TLS_INVALID_SERVER_NAME", "Invalid TLS server name"))?;
    ClientConnection::new(config(args)?, name)
        .map_err(|e| fail("ERR_TLS_HANDSHAKE_FAILED", &e.to_string()))
}
fn ready_socket(tls: &mut TlsStream) -> Result<()> {
    tls.sock.set_read_timeout(None).map_err(io_error)?;
    tls.sock.set_write_timeout(None).map_err(io_error)?;
    tls.sock.set_nonblocking(true).map_err(io_error)
}
fn connect(args: &Value, control: &Control) -> Result<Socket> {
    let (host, port) = endpoint(args)?;
    let tcp = connect_tcp(host, port, control)?;
    remember_socket(control, &tcp)?;
    let mut tls = StreamOwned::new(session(args, host)?, tcp);
    handshake(&mut tls, control)?;
    ready_socket(&mut tls)?;
    Ok(Socket::Secure(Box::new(tls)))
}
fn connect_tcp(host: &str, port: u16, control: &Control) -> Result<TcpStream> {
    let addresses = (host.trim_matches(['[', ']']), port)
        .to_socket_addrs()
        .map_err(|e| fail("ENOTFOUND", &e.to_string()))?;
    let mut failure = fail("ENOTFOUND", "HTTPS hostname has no addresses");
    for address in addresses {
        control.check()?;
        match TcpStream::connect_timeout(&address, Duration::from_secs(5)) {
            Ok(tcp) => {
                tcp.set_nodelay(true).map_err(io_error)?;
                return Ok(tcp);
            }
            Err(error) => failure = io_error(error),
        }
    }
    Err(failure)
}
fn handshake_timeouts(tls: &mut TlsStream) -> Result<()> {
    tls.sock
        .set_read_timeout(Some(Duration::from_millis(100)))
        .map_err(io_error)?;
    tls.sock
        .set_write_timeout(Some(Duration::from_millis(100)))
        .map_err(io_error)
}
fn handshake(tls: &mut TlsStream, control: &Control) -> Result<()> {
    handshake_timeouts(tls)?;
    let deadline = Instant::now() + Duration::from_secs(10);
    while tls.conn.is_handshaking() {
        control.check()?;
        if Instant::now() >= deadline {
            return Err(fail("ETIMEDOUT", "TLS handshake timed out"));
        }
        if let Err(error) = tls.conn.complete_io(&mut tls.sock) {
            handshake_error(error)?;
        }
    }
    Ok(())
}
fn handshake_error(error: std::io::Error) -> Result<()> {
    if matches!(
        error.kind(),
        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
    ) {
        return Ok(());
    }
    let code = match error
        .get_ref()
        .and_then(|cause| cause.downcast_ref::<rustls::Error>())
    {
        Some(rustls::Error::InvalidCertificate(certificate)) => certificate_code(certificate),
        _ => "ERR_TLS_HANDSHAKE_FAILED",
    };
    Err(fail(code, &error.to_string()))
}
fn certificate_code(error: &rustls::CertificateError) -> &'static str {
    use rustls::CertificateError::*;
    match error {
        UnknownIssuer => "UNABLE_TO_VERIFY_LEAF_SIGNATURE",
        NotValidForName | NotValidForNameContext { .. } => "ERR_TLS_CERT_ALTNAME_INVALID",
        _ => certificate_time_code(error),
    }
}
fn certificate_time_code(error: &rustls::CertificateError) -> &'static str {
    use rustls::CertificateError::*;
    match error {
        Expired | ExpiredContext { .. } => "CERT_HAS_EXPIRED",
        NotValidYet | NotValidYetContext { .. } => "CERT_NOT_YET_VALID",
        _ => "ERR_TLS_HANDSHAKE_FAILED",
    }
}
fn add_pem(roots: &mut RootCertStore, pem: &[u8]) -> Result<()> {
    let certificates = rustls_pemfile::certs(&mut &*pem)
        .collect::<std::io::Result<Vec<_>>>()
        .map_err(io_error)?;
    if certificates.is_empty() {
        return Err(fail(
            "ERR_TLS_INVALID_CA",
            "CA contains no PEM certificates",
        ));
    }
    for certificate in certificates {
        roots
            .add(certificate)
            .map_err(|e| fail("ERR_TLS_INVALID_CA", &e.to_string()))?;
    }
    Ok(())
}
fn custom_trust(ca: &Value) -> Result<RootCertStore> {
    let mut roots = RootCertStore::empty();
    let certificates = ca.as_array().ok_or_else(|| {
        fail(
            "ERR_INVALID_ARG_TYPE",
            "HTTPS CA must be a list of PEM strings",
        )
    })?;
    for pem in certificates {
        let pem = pem
            .as_str()
            .ok_or_else(|| fail("ERR_INVALID_ARG_TYPE", "Invalid CA PEM"))?;
        add_pem(&mut roots, pem.as_bytes())?;
    }
    Ok(roots)
}
fn trust(args: &Value) -> Result<RootCertStore> {
    if let Some(ca) = args.get("ca") {
        return custom_trust(ca);
    }
    let mut roots = RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    if let Some(file) = args["extraCa"].as_str() {
        add_pem(&mut roots, &std::fs::read(file).map_err(io_error)?)?;
    }
    Ok(roots)
}
fn config(args: &Value) -> Result<Arc<ClientConfig>> {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let mut config = ClientConfig::builder_with_provider(Arc::clone(&provider))
        .with_safe_default_protocol_versions()
        .map_err(|e| fail("ERR_TLS_CONFIG", &e.to_string()))?
        .with_root_certificates(trust(args)?)
        .with_no_client_auth();
    config.alpn_protocols = vec![b"http/1.1".to_vec()];
    config.enable_sni = args["servername"] != "";
    if args["rejectUnauthorized"] == false {
        config
            .dangerous()
            .set_certificate_verifier(Arc::new(NoCertificateVerification(provider)));
    }
    Ok(Arc::new(config))
}
#[derive(Debug)]
struct NoCertificateVerification(Arc<rustls::crypto::CryptoProvider>);
impl rustls::client::danger::ServerCertVerifier for NoCertificateVerification {
    fn verify_server_cert(
        &self,
        _: &rustls::pki_types::CertificateDer<'_>,
        _: &[rustls::pki_types::CertificateDer<'_>],
        _: &rustls::pki_types::ServerName<'_>,
        _: &[u8],
        _: rustls::pki_types::UnixTime,
    ) -> std::result::Result<rustls::client::danger::ServerCertVerified, rustls::Error> {
        Ok(rustls::client::danger::ServerCertVerified::assertion())
    }
    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &rustls::pki_types::CertificateDer<'_>,
        dss: &rustls::DigitallySignedStruct,
    ) -> std::result::Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls12_signature(
            message,
            cert,
            dss,
            &self.0.signature_verification_algorithms,
        )
    }
    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &rustls::pki_types::CertificateDer<'_>,
        dss: &rustls::DigitallySignedStruct,
    ) -> std::result::Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(
            message,
            cert,
            dss,
            &self.0.signature_verification_algorithms,
        )
    }
    fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> {
        self.0.signature_verification_algorithms.supported_schemes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn endpoint_validation_does_not_invent_invalid_port_errors() {
        assert_eq!(
            endpoint(&json!({"host":"localhost","port":0})).unwrap(),
            ("localhost", 0)
        );
        assert_eq!(
            endpoint(&json!({"port":443})).unwrap_err().code,
            "ERR_INVALID_ARG_TYPE"
        );
        assert_eq!(
            endpoint(&json!({"host":"localhost","port":65536}))
                .unwrap_err()
                .code,
            "ERR_SOCKET_BAD_PORT"
        );
    }
    #[test]
    fn trust_replaces_default_roots_and_rejects_malformed_pem() {
        assert!(!trust(&json!({})).unwrap().is_empty());
        assert!(trust(&json!({"ca":[]})).unwrap().is_empty());
        assert_eq!(
            trust(&json!({"ca":[include_str!("../tests/data/https-089/ca.pem")]}))
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            trust(&json!({"ca":"not-a-list"})).unwrap_err().code,
            "ERR_INVALID_ARG_TYPE"
        );
        assert_eq!(
            trust(&json!({"ca":[42]})).unwrap_err().code,
            "ERR_INVALID_ARG_TYPE"
        );
        assert_eq!(
            trust(&json!({"ca":["not-a-cert"]})).unwrap_err().code,
            "ERR_TLS_INVALID_CA"
        );
    }
    #[test]
    fn certificate_errors_keep_node_codes_without_parsing_display_messages() {
        use rustls::CertificateError::*;
        let cases = [
            (UnknownIssuer, "UNABLE_TO_VERIFY_LEAF_SIGNATURE"),
            (NotValidForName, "ERR_TLS_CERT_ALTNAME_INVALID"),
            (Expired, "CERT_HAS_EXPIRED"),
            (NotValidYet, "CERT_NOT_YET_VALID"),
            (BadEncoding, "ERR_TLS_HANDSHAKE_FAILED"),
        ];
        for (error, code) in cases {
            let error = std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                rustls::Error::InvalidCertificate(error),
            );
            assert_eq!(handshake_error(error).unwrap_err().code, code);
        }
        assert!(handshake_error(std::io::ErrorKind::TimedOut.into()).is_ok());
        assert!(handshake_error(std::io::ErrorKind::WouldBlock.into()).is_ok());
    }
    #[test]
    fn cancelled_control_cannot_start_a_new_connection() {
        let control = Control::default();
        control.cancel();
        assert_eq!(control.check().unwrap_err().code, "ECONNRESET");
        assert_eq!(
            connect_tcp("localhost", 0, &control).unwrap_err().code,
            "ECONNRESET"
        );
    }
}

#[cfg(test)]
#[path = "http_tls_safety_tests.rs"]
mod safety_tests;
