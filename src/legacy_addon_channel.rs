//! The protocol stream is separate from the addon's inherited output streams.
use std::io::{self, Read, Write};
#[cfg(any(windows, test))]
use std::net::TcpStream;
#[cfg(unix)]
use std::os::unix::net::UnixStream;
use std::time::Duration;

pub(super) enum Channel {
    #[cfg(unix)]
    Unix(UnixStream),
    #[cfg(any(windows, test))]
    Tcp(TcpStream),
}

impl Channel {
    pub(super) fn set_read_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
        match self {
            #[cfg(unix)]
            Self::Unix(stream) => stream.set_read_timeout(timeout),
            #[cfg(any(windows, test))]
            Self::Tcp(stream) => stream.set_read_timeout(timeout),
        }
    }
    pub(super) fn set_write_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
        match self {
            #[cfg(unix)]
            Self::Unix(stream) => stream.set_write_timeout(timeout),
            #[cfg(any(windows, test))]
            Self::Tcp(stream) => stream.set_write_timeout(timeout),
        }
    }
}
impl Read for Channel {
    fn read(&mut self, data: &mut [u8]) -> io::Result<usize> {
        match self {
            #[cfg(unix)]
            Self::Unix(stream) => stream.read(data),
            #[cfg(any(windows, test))]
            Self::Tcp(stream) => stream.read(data),
        }
    }
}
impl Write for Channel {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        match self {
            #[cfg(unix)]
            Self::Unix(stream) => stream.write(data),
            #[cfg(any(windows, test))]
            Self::Tcp(stream) => stream.write(data),
        }
    }
    fn flush(&mut self) -> io::Result<()> {
        match self {
            #[cfg(unix)]
            Self::Unix(stream) => stream.flush(),
            #[cfg(any(windows, test))]
            Self::Tcp(stream) => stream.flush(),
        }
    }
}
