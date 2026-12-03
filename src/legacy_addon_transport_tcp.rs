//! Authenticated loopback channel for platforms without inherited Unix descriptors.
use super::{channel::Channel, io_error, remaining, LegacyAddonTransport, SourceFile};
use serde_json::json;
use std::io::{self, BufReader};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

struct StartingChild {
    child: Option<Child>,
    source: Option<SourceFile>,
}
impl Drop for StartingChild {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

struct Endpoint {
    listener: TcpListener,
    token: String,
    address: String,
}

pub(super) fn create(
    node: &str,
    source: &str,
    timeout: Duration,
) -> Result<LegacyAddonTransport, String> {
    let deadline = Instant::now()
        .checked_add(timeout)
        .ok_or("legacy addon timeout too large")?;
    let endpoint = listen()?;
    let mut child = spawn(node, source, &endpoint)?;
    let stream = accept(&endpoint.listener, child.child.as_mut().unwrap(), deadline)?;
    let mut transport = connected(stream, &mut child, timeout)?;
    authenticate(&mut transport, &endpoint.token, deadline)?;
    Ok(transport)
}

fn listen() -> Result<Endpoint, String> {
    let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).map_err(io_error)?;
    listener.set_nonblocking(true).map_err(io_error)?;
    let address = listener.local_addr().map_err(io_error)?.to_string();
    Ok(Endpoint {
        listener,
        token: token()?,
        address,
    })
}

fn spawn(node: &str, source: &str, endpoint: &Endpoint) -> Result<StartingChild, String> {
    let source = SourceFile::new(source)?;
    let child = Command::new(node)
        .arg(source.path())
        .env("TURBO_LEGACY_BRIDGE_ENDPOINT", &endpoint.address)
        .env("TURBO_LEGACY_BRIDGE_TOKEN", &endpoint.token)
        .stdin(Stdio::null())
        .stdout(Stdio::from(io::stderr()))
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(io_error)?;
    Ok(StartingChild {
        child: Some(child),
        source: Some(source),
    })
}

fn connected(
    stream: TcpStream,
    child: &mut StartingChild,
    timeout: Duration,
) -> Result<LegacyAddonTransport, String> {
    stream.set_nodelay(true).map_err(io_error)?;
    let writer = stream.try_clone().map_err(io_error)?;
    Ok(LegacyAddonTransport {
        child: child.child.take(),
        reader: BufReader::new(Channel::Tcp(stream)),
        writer: Channel::Tcp(writer),
        pending: Vec::new(),
        source: child.source.take(),
        next_id: 1,
        timeout,
    })
}

fn authenticate(
    transport: &mut LegacyAddonTransport,
    token: &str,
    deadline: Instant,
) -> Result<(), String> {
    if transport.read_frame_until(deadline)? != json!({"bridgeToken":token}) {
        return Err("legacy addon worker authentication failed".into());
    }
    Ok(())
}

fn token() -> Result<String, String> {
    let mut bytes = [0u8; 32];
    getrandom::getrandom(&mut bytes)
        .map_err(|error| format!("legacy addon worker random token: {error}"))?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

fn accept(
    listener: &TcpListener,
    child: &mut Child,
    deadline: Instant,
) -> Result<TcpStream, String> {
    loop {
        let left = remaining(deadline)?;
        if let Some(status) = child.try_wait().map_err(io_error)? {
            return Err(format!(
                "legacy addon worker exited before connecting: {status}"
            ));
        }
        match listener.accept() {
            Ok((stream, _)) => return Ok(stream),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                std::thread::sleep(left.min(Duration::from_millis(1)));
            }
            Err(error) => return Err(io_error(error)),
        }
    }
}
