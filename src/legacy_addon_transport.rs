//! Experimental transport for an explicitly enabled legacy-addon bridge.
//!
//! A dedicated Node process owns its own V8; values cross a bounded JSON protocol and never
//! contain V8 handles. This is not a security sandbox: the child runs with the user's rights.
use serde_json::{json, Value};
use std::io::{self, BufRead, BufReader, Write};
#[cfg(unix)]
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
#[cfg(unix)]
use std::os::unix::net::UnixStream;
#[cfg(unix)]
use std::os::unix::process::CommandExt;
#[cfg(unix)]
use std::path::Path;
use std::process::Child;
#[cfg(unix)]
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[path = "legacy_addon_channel.rs"]
mod channel;
#[cfg(any(windows, test))]
#[path = "legacy_addon_transport_tcp.rs"]
mod tcp;
use channel::Channel;
#[path = "legacy_addon_source_file.rs"]
mod source_file;
use source_file::SourceFile;
const MAX_FRAME: usize = 1024 * 1024;

pub struct LegacyAddonTransport {
    child: Option<Child>,
    reader: BufReader<Channel>,
    writer: Channel,
    pending: Vec<u8>,
    source: Option<SourceFile>,
    next_id: u64,
    timeout: Duration,
}

impl LegacyAddonTransport {
    pub fn start(node: &str, timeout: Duration) -> Result<Self, String> {
        Self::start_impl(node, timeout, &crate::legacy_addon_source::worker_source())
    }

    #[cfg(test)]
    pub fn start_with_source(node: &str, timeout: Duration, source: &str) -> Result<Self, String> {
        Self::start_impl(node, timeout, source)
    }

    fn start_impl(node: &str, timeout: Duration, source: &str) -> Result<Self, String> {
        if timeout.is_zero() {
            return Err("legacy addon worker timeout must be nonzero".into());
        }
        Instant::now()
            .checked_add(timeout)
            .ok_or("legacy addon timeout too large")?;
        let mut transport = create_transport(node, source, timeout)?;
        transport.handshake()?;
        Ok(transport)
    }

    fn handshake(&mut self) -> Result<(), String> {
        let response: Value = serde_json::from_str(&self.request_raw(json!({"op":"ping"}))?)
            .map_err(|error| format!("legacy addon worker sent invalid JSON: {error}"))?;
        if response.get("ok") != Some(&Value::Bool(true))
            || response.get("value") != Some(&json!("pong"))
        {
            return Err("legacy addon worker handshake failed".into());
        }
        Ok(())
    }

    #[cfg(test)]
    pub fn request(&mut self, request: Value) -> Result<Value, String> {
        serde_json::from_str(&self.request_raw(request)?).map_err(|error| error.to_string())
    }

    pub fn request_raw(&mut self, mut request: Value) -> Result<String, String> {
        if self.child.is_none() {
            return Err("legacy addon worker is closed".into());
        }
        let result = self.request_inner(&mut request);
        if result.is_err() {
            self.close();
        }
        result
    }

    fn request_inner(&mut self, request: &mut Value) -> Result<String, String> {
        let deadline = self.request_deadline()?;
        let id = self.begin_request(request.take())?;
        let response = self.read_text_until(deadline)?;
        validate_response_text(&response, id)?;
        Ok(response)
    }

    pub(crate) fn request_deadline(&self) -> Result<Instant, String> {
        Instant::now()
            .checked_add(self.timeout)
            .ok_or_else(|| "legacy addon timeout too large".into())
    }

    pub(crate) fn begin_request(&mut self, mut request: Value) -> Result<u64, String> {
        let result = self.begin_inner(&mut request);
        self.finish(result)
    }

    fn begin_inner(&mut self, request: &mut Value) -> Result<u64, String> {
        self.ensure_open()?;
        let id = self.next_id;
        self.next_id = id
            .checked_add(1)
            .filter(|id| *id <= 9_007_199_254_740_991)
            .ok_or("legacy addon request id exhausted")?;
        let data = encode_request(request, id)?;
        let deadline = self.request_deadline()?;
        write_request(&mut self.writer, &data, deadline)?;
        Ok(id)
    }

    pub(crate) fn send_frame(&mut self, frame: Value) -> Result<(), String> {
        let result = self.send_inner(frame);
        self.finish(result)
    }

    fn send_inner(&mut self, frame: Value) -> Result<(), String> {
        self.ensure_open()?;
        let data = encode_frame(&frame)?;
        let deadline = self.request_deadline()?;
        write_request(&mut self.writer, &data, deadline)
    }

    pub(crate) fn read_frame_until(&mut self, deadline: Instant) -> Result<Value, String> {
        let result = self.read_frame_inner(deadline);
        self.finish(result)
    }

    fn read_frame_inner(&mut self, deadline: Instant) -> Result<Value, String> {
        loop {
            if let Some(frame) = self.poll_frame(remaining(deadline)?)? {
                return Ok(frame);
            }
        }
    }

    pub(crate) fn poll_frame(&mut self, wait: Duration) -> Result<Option<Value>, String> {
        let result = self
            .poll_text(wait)
            .and_then(|text| text.map(|text| parse_frame(&text)).transpose());
        self.finish(result)
    }

    fn read_text_until(&mut self, deadline: Instant) -> Result<String, String> {
        loop {
            if let Some(frame) = self.poll_text(remaining(deadline)?)? {
                return Ok(frame);
            }
        }
    }

    fn poll_text(&mut self, wait: Duration) -> Result<Option<String>, String> {
        self.ensure_open()?;
        let deadline = Instant::now()
            .checked_add(wait.max(Duration::from_micros(1)))
            .ok_or("legacy addon timeout too large")?;
        loop {
            let Ok(left) = remaining(deadline) else {
                return Ok(None);
            };
            self.reader
                .get_ref()
                .set_read_timeout(Some(left))
                .map_err(io_error)?;
            match read_chunk(&mut self.reader, &mut self.pending) {
                Ok(true) => {
                    return String::from_utf8(std::mem::take(&mut self.pending))
                        .map(Some)
                        .map_err(|error| format!("legacy addon worker sent invalid JSON: {error}"))
                }
                Ok(false) => (),
                Err(error) if temporary_timeout(&error) => return Ok(None),
                Err(error) => return Err(io_error(error)),
            }
        }
    }

    fn ensure_open(&self) -> Result<(), String> {
        self.child
            .as_ref()
            .map(|_| ())
            .ok_or_else(|| "legacy addon worker is closed".into())
    }

    fn finish<T>(&mut self, result: Result<T, String>) -> Result<T, String> {
        if result.is_err() {
            self.close();
        }
        result
    }

    fn close(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        self.source.take();
    }

    #[cfg(test)]
    pub fn pid(&self) -> u32 {
        self.child.as_ref().unwrap().id()
    }
}

impl Drop for LegacyAddonTransport {
    fn drop(&mut self) {
        self.close();
    }
}

fn io_error(error: io::Error) -> String {
    format!("legacy addon worker I/O: {error}")
}

#[cfg(unix)]
fn create_transport(
    node: &str,
    source: &str,
    timeout: Duration,
) -> Result<LegacyAddonTransport, String> {
    let source = SourceFile::new(source)?;
    let (parent, remote) = UnixStream::pair().map_err(io_error)?;
    let writer = parent.try_clone().map_err(io_error)?;
    let fd = duplicate_fd(remote.as_raw_fd()).map_err(io_error)?;
    let child = spawn_node(node, source.path(), fd.as_raw_fd()).map_err(io_error)?;
    drop(remote);
    drop(fd);
    Ok(LegacyAddonTransport {
        child: Some(child),
        reader: BufReader::new(Channel::Unix(parent)),
        writer: Channel::Unix(writer),
        pending: Vec::new(),
        source: Some(source),
        next_id: 1,
        timeout,
    })
}

fn encode_request(request: &mut Value, id: u64) -> Result<Vec<u8>, String> {
    let object = request
        .as_object_mut()
        .ok_or("legacy addon request must be an object")?;
    if object.contains_key("id") {
        return Err("legacy addon request must not contain id".into());
    }
    object.insert("id".into(), json!(id));
    encode_frame(request)
}

fn encode_frame(frame: &Value) -> Result<Vec<u8>, String> {
    if !frame.is_object() {
        return Err("legacy addon frame must be an object".into());
    }
    let mut data = serde_json::to_vec(frame).map_err(|e| e.to_string())?;
    if data.len() > MAX_FRAME {
        return Err("legacy addon request exceeds frame limit".into());
    }
    data.push(b'\n');
    Ok(data)
}

fn validate_response(response: &Value, id: u64) -> Result<(), String> {
    if response.get("id").and_then(Value::as_u64) != Some(id) {
        return Err("legacy addon worker returned an unexpected request id".into());
    }
    if !response.get("ok").is_some_and(Value::is_boolean) {
        return Err("legacy addon worker returned an invalid response".into());
    }
    Ok(())
}

fn validate_response_text(response: &str, id: u64) -> Result<(), String> {
    let parsed = serde_json::from_str(response)
        .map_err(|error| format!("legacy addon worker sent invalid JSON: {error}"))?;
    validate_response(&parsed, id)
}

fn remaining(deadline: Instant) -> Result<Duration, String> {
    deadline
        .checked_duration_since(Instant::now())
        .filter(|d| !d.is_zero())
        .ok_or_else(|| "legacy addon worker request timed out".into())
}

fn write_request(writer: &mut Channel, data: &[u8], deadline: Instant) -> Result<(), String> {
    let mut offset = 0;
    while offset < data.len() {
        writer
            .set_write_timeout(Some(remaining(deadline)?))
            .map_err(io_error)?;
        let written = writer.write(&data[offset..]).map_err(io_error)?;
        if written == 0 {
            return Err("legacy addon worker closed while writing".into());
        }
        offset += written;
    }
    Ok(())
}

fn parse_frame(text: &str) -> Result<Value, String> {
    let frame: Value = serde_json::from_str(text)
        .map_err(|error| format!("legacy addon worker sent invalid JSON: {error}"))?;
    if !frame.is_object() {
        return Err("legacy addon worker returned an invalid frame".into());
    }
    Ok(frame)
}

fn temporary_timeout(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
    )
}

fn read_chunk(reader: &mut BufReader<Channel>, data: &mut Vec<u8>) -> io::Result<bool> {
    let chunk = reader.fill_buf()?;
    if chunk.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "legacy addon worker closed or sent an incomplete response",
        ));
    }
    let take = chunk
        .iter()
        .position(|b| *b == b'\n')
        .map_or(chunk.len(), |i| i + 1);
    if data.len() + take > MAX_FRAME + 1 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "legacy addon response exceeds frame limit",
        ));
    }
    let done = chunk[take - 1] == b'\n';
    data.extend_from_slice(&chunk[..take]);
    reader.consume(take);
    Ok(done)
}

#[cfg(windows)]
fn create_transport(
    node: &str,
    source: &str,
    timeout: Duration,
) -> Result<LegacyAddonTransport, String> {
    tcp::create(node, source, timeout)
}

#[cfg(unix)]
fn duplicate_fd(fd: i32) -> io::Result<OwnedFd> {
    // fd 3 and 4 are reserved for the child protocol; duplicate above them before fork so
    // dup2 cannot overwrite a source descriptor even when the caller has closed stdio.
    let copy = unsafe { libc::fcntl(fd, libc::F_DUPFD_CLOEXEC, 5) };
    if copy < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(unsafe { OwnedFd::from_raw_fd(copy) })
}

#[cfg(unix)]
fn spawn_node(node: &str, source: &Path, fd: i32) -> io::Result<Child> {
    let mut command = Command::new(node);
    command
        .arg(source)
        .stdin(Stdio::null())
        .env_remove("TURBO_LEGACY_BRIDGE_ENDPOINT")
        .env_remove("TURBO_LEGACY_BRIDGE_TOKEN");
    unsafe {
        command.pre_exec(move || {
            if libc::dup2(fd, 3) < 0 || libc::dup2(fd, 4) < 0 || libc::dup2(2, 1) < 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
    command.spawn()
}

#[cfg(all(test, unix))]
#[path = "legacy_addon_transport_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "legacy_addon_transport_tcp_tests.rs"]
mod tcp_tests;
