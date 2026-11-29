//! Experimental transport for an explicitly enabled legacy-addon bridge.
//!
//! A dedicated Node process owns its own V8; values cross a bounded JSON protocol and never
//! contain V8 handles. This is not a security sandbox: the child runs with the user's rights.
#![cfg(unix)]
use serde_json::{json, Value};
use std::io::{self, BufRead, BufReader, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const WORKER: &str = include_str!("legacy_addon_worker.cjs");
const MAX_FRAME: usize = 1024 * 1024;

pub struct LegacyAddonTransport {
    child: Option<Child>,
    reader: BufReader<UnixStream>,
    writer: UnixStream,
    next_id: u64,
    timeout: Duration,
}

impl LegacyAddonTransport {
    pub fn start(node: &str, timeout: Duration) -> Result<Self, String> {
        Self::start_impl(node, timeout, WORKER)
    }

    #[cfg(test)]
    pub fn start_with_source(node: &str, timeout: Duration, source: &str) -> Result<Self, String> {
        Self::start_impl(node, timeout, source)
    }

    fn start_impl(node: &str, timeout: Duration, source: &str) -> Result<Self, String> {
        if timeout.is_zero() {
            return Err("legacy addon worker timeout must be nonzero".into());
        }
        let mut transport = create_transport(node, source, timeout)?;
        let response: Value = serde_json::from_str(&transport.request_raw(json!({"op": "ping"}))?)
            .map_err(|error| format!("legacy addon worker sent invalid JSON: {error}"))?;
        if response.get("ok") != Some(&Value::Bool(true))
            || response.get("value") != Some(&json!("pong"))
        {
            return Err("legacy addon worker handshake failed".into());
        }
        Ok(transport)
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
        let id = self.next_id;
        self.next_id = id
            .checked_add(1)
            .ok_or("legacy addon request id exhausted")?;
        let data = encode_request(request, id)?;
        let deadline = Instant::now()
            .checked_add(self.timeout)
            .ok_or("legacy addon timeout too large")?;
        write_request(&mut self.writer, &data, deadline)?;
        let response = read_response(&mut self.reader, deadline)?;
        validate_response_text(&response, id)?;
        Ok(response)
    }

    fn close(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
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

fn create_transport(
    node: &str,
    source: &str,
    timeout: Duration,
) -> Result<LegacyAddonTransport, String> {
    let (parent, remote) = UnixStream::pair().map_err(io_error)?;
    let writer = parent.try_clone().map_err(io_error)?;
    let fd = duplicate_fd(remote.as_raw_fd()).map_err(io_error)?;
    let child = spawn_node(node, source, fd.as_raw_fd()).map_err(io_error)?;
    drop(remote);
    drop(fd);
    Ok(LegacyAddonTransport {
        child: Some(child),
        reader: BufReader::new(parent),
        writer,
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
    let mut data = serde_json::to_vec(request).map_err(|e| e.to_string())?;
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

fn write_request(writer: &mut UnixStream, data: &[u8], deadline: Instant) -> Result<(), String> {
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

fn read_response(reader: &mut BufReader<UnixStream>, deadline: Instant) -> Result<String, String> {
    let mut data = Vec::new();
    loop {
        reader
            .get_ref()
            .set_read_timeout(Some(remaining(deadline)?))
            .map_err(io_error)?;
        if read_chunk(reader, &mut data)? {
            break;
        }
    }
    String::from_utf8(data)
        .map_err(|error| format!("legacy addon worker sent invalid JSON: {error}"))
}

fn read_chunk(reader: &mut BufReader<UnixStream>, data: &mut Vec<u8>) -> Result<bool, String> {
    let chunk = reader.fill_buf().map_err(io_error)?;
    if chunk.is_empty() {
        return Err("legacy addon worker closed or sent an incomplete response".into());
    }
    let take = chunk
        .iter()
        .position(|b| *b == b'\n')
        .map_or(chunk.len(), |i| i + 1);
    if data.len() + take > MAX_FRAME + 1 {
        return Err("legacy addon response exceeds frame limit".into());
    }
    let done = chunk[take - 1] == b'\n';
    data.extend_from_slice(&chunk[..take]);
    reader.consume(take);
    Ok(done)
}

fn duplicate_fd(fd: i32) -> io::Result<OwnedFd> {
    // fd 3 and 4 are reserved for the child protocol; duplicate above them before fork so
    // dup2 cannot overwrite a source descriptor even when the caller has closed stdio.
    let copy = unsafe { libc::fcntl(fd, libc::F_DUPFD_CLOEXEC, 5) };
    if copy < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(unsafe { OwnedFd::from_raw_fd(copy) })
}

fn spawn_node(node: &str, source: &str, fd: i32) -> io::Result<Child> {
    let mut command = Command::new(node);
    command.arg("-e").arg(source).stdin(Stdio::null());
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

#[cfg(test)]
#[path = "legacy_addon_transport_tests.rs"]
mod tests;
