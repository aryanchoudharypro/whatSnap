//! The backend link on Linux: a Unix socket in the runtime directory,
//! named after the pipe name the Windows code uses.

use std::{
	io::{self, Read, Write},
	os::unix::net::{UnixListener, UnixStream},
	path::PathBuf,
	time::{Duration, Instant},
};

fn socket_path(name: &str) -> PathBuf {
	let bare = name.rsplit(['\\', '/']).next().unwrap_or(name);
	let bare = bare.strip_prefix("\\.\\pipe\\").unwrap_or(bare);
	let dir = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
	dir.join(format!("{bare}.sock"))
}

/// What the backend's `-pipe` argument takes: the socket path.
pub(crate) fn server_address(name: &str) -> String {
	socket_path(name).to_string_lossy().into_owned()
}

pub(crate) struct PipeStream {
	stream: UnixStream,
}

impl PipeStream {
	pub(crate) fn connect(name: &str) -> io::Result<Self> {
		Self::connect_with_timeout(name, Duration::from_secs(2), false)
	}

	pub(crate) fn connect_backend(name: &str) -> io::Result<Self> {
		Self::connect_with_timeout(name, Duration::from_secs(10), true)
	}

	fn connect_with_timeout(name: &str, timeout: Duration, wait_missing: bool) -> io::Result<Self> {
		let path = socket_path(name);
		let deadline = Instant::now() + timeout;
		let mut backoff = Duration::from_millis(25);
		loop {
			match UnixStream::connect(&path) {
				Ok(stream) => return Ok(Self { stream }),
				Err(e) => {
					let missing = e.kind() == io::ErrorKind::NotFound || e.kind() == io::ErrorKind::ConnectionRefused;
					if !wait_missing && !missing {
						return Err(e);
					}
					let remaining = deadline.saturating_duration_since(Instant::now());
					if remaining.is_zero() {
						return Err(e);
					}
					std::thread::sleep(backoff.min(remaining));
					backoff = (backoff * 2).min(Duration::from_millis(250));
				}
			}
		}
	}

	pub(crate) fn try_clone(&self) -> io::Result<Self> {
		Ok(Self { stream: self.stream.try_clone()? })
	}

	pub(crate) fn server_pid(&self) -> Option<u32> {
		use std::os::fd::AsRawFd;
		let mut cred: libc::ucred = unsafe { std::mem::zeroed() };
		let mut len = size_of::<libc::ucred>() as libc::socklen_t;
		let ok = unsafe {
			libc::getsockopt(
				self.stream.as_raw_fd(),
				libc::SOL_SOCKET,
				libc::SO_PEERCRED,
				(&mut cred as *mut libc::ucred).cast(),
				&mut len,
			)
		};
		(ok == 0 && cred.pid > 0).then_some(cred.pid as u32)
	}
}

impl Read for PipeStream {
	fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
		self.stream.read(buf)
	}
}

impl Write for PipeStream {
	fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
		self.stream.write(buf)
	}

	fn flush(&mut self) -> io::Result<()> {
		self.stream.flush()
	}
}

/// The server end of the socket. Each accept hands back one connection;
/// the listener itself stays open for the next one.
pub(crate) struct PipeListener {
	listener: UnixListener,
}

impl PipeListener {
	pub(crate) fn bind(name: &str) -> io::Result<Self> {
		let path = socket_path(name);
		if let Some(parent) = path.parent() {
			std::fs::create_dir_all(parent)?;
		}
		let _ = std::fs::remove_file(&path);
		Ok(Self { listener: UnixListener::bind(path)? })
	}

	pub(crate) fn accept(&mut self) -> io::Result<PipeStream> {
		let (stream, _) = self.listener.accept()?;
		Ok(PipeStream { stream })
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn backend_connect_waits_for_pipe_creation() {
		let name = format!("whatsnap-pipe-test-{}", crate::util::random_hex());
		let server_name = name.clone();
		let server = std::thread::spawn(move || {
			std::thread::sleep(Duration::from_millis(100));
			let mut listener = PipeListener::bind(&server_name).unwrap();
			let mut stream = listener.accept().unwrap();
			stream.write_all(b"ready").unwrap();
		});
		let mut stream = PipeStream::connect_with_timeout(&name, Duration::from_secs(3), true).unwrap();
		let mut message = [0; 5];
		stream.read_exact(&mut message).unwrap();
		assert_eq!(&message, b"ready");
		server.join().unwrap();
	}

	#[test]
	fn missing_pipe_retry_has_a_deadline() {
		let name = format!("whatsnap-pipe-test-{}", crate::util::random_hex());
		let start = Instant::now();
		let result = PipeStream::connect_with_timeout(&name, Duration::from_millis(60), true);
		assert!(result.is_err());
		assert!(start.elapsed() >= Duration::from_millis(60));
		assert!(start.elapsed() < Duration::from_secs(2));
	}
}
