//! Unix stream descriptors use the same byte I/O and poll loop as TCP.
use std::io;
use std::net::{TcpListener, TcpStream};

#[cfg(unix)]
mod platform {
    use super::*;
    use std::os::fd::{AsRawFd, FromRawFd, IntoRawFd};
    use std::os::unix::net::UnixListener;

    pub fn is_unix(socket: &impl AsRawFd) -> bool {
        let mut address: libc::sockaddr_storage = unsafe { std::mem::zeroed() };
        let mut len = std::mem::size_of_val(&address) as libc::socklen_t;
        let result = unsafe {
            libc::getsockname(
                socket.as_raw_fd(),
                (&mut address as *mut libc::sockaddr_storage).cast(),
                &mut len,
            )
        };
        result == 0 && address.ss_family as i32 == libc::AF_UNIX
    }
    pub fn connect(path: &str) -> io::Result<TcpStream> {
        let address = address(path)?;
        let fd = unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_STREAM, 0) };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        // Transfer ownership at once; every error below closes the descriptor.
        let socket = unsafe { TcpStream::from_raw_fd(fd) };
        configure(&socket)?;
        let len =
            (std::mem::offset_of!(libc::sockaddr_un, sun_path) + path.len() + 1) as libc::socklen_t;
        let result =
            unsafe { libc::connect(fd, (&address as *const libc::sockaddr_un).cast(), len) };
        if result < 0 {
            let error = io::Error::last_os_error();
            if error.raw_os_error() != Some(libc::EINPROGRESS) {
                return Err(error);
            }
        }
        Ok(socket)
    }
    fn address(path: &str) -> io::Result<libc::sockaddr_un> {
        let mut address: libc::sockaddr_un = unsafe { std::mem::zeroed() };
        if path.is_empty() || path.as_bytes().contains(&0) || path.len() >= address.sun_path.len() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Invalid Unix socket path",
            ));
        }
        address.sun_family = libc::AF_UNIX as _;
        for (target, byte) in address.sun_path.iter_mut().zip(path.bytes()) {
            *target = byte as _;
        }
        #[cfg(any(target_os = "macos", target_os = "ios"))]
        {
            address.sun_len =
                (std::mem::offset_of!(libc::sockaddr_un, sun_path) + path.len() + 1) as _;
        }
        Ok(address)
    }
    pub fn peer_ready(socket: &TcpStream) -> io::Result<()> {
        let mut address: libc::sockaddr_storage = unsafe { std::mem::zeroed() };
        let mut len = std::mem::size_of_val(&address) as libc::socklen_t;
        let result = unsafe {
            libc::getpeername(
                socket.as_raw_fd(),
                (&mut address as *mut libc::sockaddr_storage).cast(),
                &mut len,
            )
        };
        if result < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
    fn configure(socket: &TcpStream) -> io::Result<()> {
        socket.set_nonblocking(true)?;
        if unsafe { libc::fcntl(socket.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC) } < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
    pub fn bind(path: &str) -> io::Result<TcpListener> {
        let socket = UnixListener::bind(path)?;
        socket.set_nonblocking(true)?;
        // TcpListener is an owning stream-listener descriptor; accept uses raw I/O below.
        Ok(unsafe { TcpListener::from_raw_fd(socket.into_raw_fd()) })
    }
    pub fn accept(listener: &TcpListener) -> io::Result<TcpStream> {
        if !is_unix(listener) {
            return listener.accept().map(|(socket, _)| socket);
        }
        let fd = unsafe {
            libc::accept(
                listener.as_raw_fd(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        let socket = unsafe { TcpStream::from_raw_fd(fd) };
        configure(&socket)?;
        Ok(socket)
    }
}
#[cfg(unix)]
pub(crate) use platform::*;

#[cfg(not(unix))]
pub(crate) fn is_unix<T>(_: &T) -> bool {
    false
}
#[cfg(not(unix))]
pub(crate) fn connect(_: &str) -> io::Result<TcpStream> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "Unix sockets require Unix",
    ))
}
#[cfg(not(unix))]
pub(crate) fn bind(_: &str) -> io::Result<TcpListener> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "Unix sockets require Unix",
    ))
}
#[cfg(not(unix))]
pub(crate) fn peer_ready(socket: &TcpStream) -> io::Result<()> {
    socket.peer_addr().map(|_| ())
}
#[cfg(not(unix))]
pub(crate) fn accept(listener: &TcpListener) -> io::Result<TcpStream> {
    listener.accept().map(|(socket, _)| socket)
}

pub(crate) fn set_nodelay(socket: &TcpStream, enabled: bool) -> io::Result<()> {
    if is_unix(socket) {
        return Ok(());
    }
    socket.set_nodelay(enabled)
}
