// Socket I/O is only emitted for programs importing std::http.
use std::net::TcpStream;
use std::time::{Duration, Instant};

fn request_time() -> Duration {
    static TIME: std::sync::OnceLock<Duration> = std::sync::OnceLock::new();
    *TIME.get_or_init(|| match std::env::var("KRYGO_HTTP_TIMEOUT_MS") {
        Ok(s) => Duration::from_millis(
            s.parse()
                .ok()
                .filter(|v| (1..=300_000).contains(v))
                .unwrap_or_else(|| fail("KRYGO_HTTP_TIMEOUT_MS must be 1..300000")),
        ),
        Err(_) => Duration::from_secs(10),
    })
}
impl Transport {
    fn scheme(&self) -> &'static str {
        match self {
            Self::Off => "http",
            #[cfg(feature = "krygo_tls")]
            Self::Tls(_) => "https",
        }
    }
    fn wrap(&self, stream: TcpStream, try_immediate: bool) -> Result<Connection, String> {
        let io = Deadline {
            start: Instant::now(),
            // A queued request and a small final reply often need no wait.
            // Only plain, single-use sockets can take this shortcut.
            immediate: try_immediate
                && matches!(self, Self::Off)
                && stream.set_nonblocking(true).is_ok(),
            socket: stream,
        };
        match self {
            Self::Off => Ok(Connection::Plain(io)),
            #[cfg(feature = "krygo_tls")]
            Self::Tls(config) => {
                let conn =
                    rustls::ServerConnection::new(config.clone()).map_err(|e| e.to_string())?;
                Ok(Connection::Secure(Box::new(rustls::StreamOwned::new(
                    conn, io,
                ))))
            }
        }
    }
}

// The budget covers the complete handshake and request, even when the
// transport needs multiple socket operations for one application read.
struct Deadline {
    socket: TcpStream,
    start: Instant,
    immediate: bool,
}
impl Deadline {
    fn remaining(&self) -> io::Result<Duration> {
        let left = request_time().saturating_sub(self.start.elapsed());
        if left.is_zero() {
            Err(io::ErrorKind::TimedOut.into())
        } else {
            Ok(left)
        }
    }

    fn transfer(
        &mut self,
        set_timeout: fn(&TcpStream, Option<Duration>) -> io::Result<()>,
        mut op: impl FnMut(&mut TcpStream) -> io::Result<usize>,
    ) -> io::Result<usize> {
        let mut left = self.remaining()?;
        if self.immediate {
            match op(&mut self.socket) {
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    // A fragment is missing or the send queue is full. Fall
                    // back once, without restarting the request/reply clock.
                    self.socket.set_nonblocking(false)?;
                    self.immediate = false;
                    left = self.remaining()?;
                }
                result => return result,
            }
        }
        set_timeout(&self.socket, Some(left))?;
        op(&mut self.socket)
    }
}
impl io::Read for Deadline {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.transfer(TcpStream::set_read_timeout, |socket| socket.read(buf))
    }
}
impl io::Write for Deadline {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.transfer(TcpStream::set_write_timeout, |socket| socket.write(buf))
    }
    fn flush(&mut self) -> io::Result<()> {
        self.socket.flush()
    }
}

enum Connection {
    Plain(Deadline),
    #[cfg(feature = "krygo_tls")]
    Secure(Box<rustls::StreamOwned<rustls::ServerConnection, Deadline>>),
}
impl Connection {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self {
            Self::Plain(stream) => stream.read(buf),
            #[cfg(feature = "krygo_tls")]
            Self::Secure(stream) => stream.read(buf),
        }
    }
    // Framing errors can leave queued bytes. Dropping a socket with unread
    // input can reset it and discard the error reply. Half-close, then discard
    // at most 16 KiB already available. Never wait for a rejected request.
    #[cold]
    fn finish_rejection(mut socket: TcpStream) -> io::Result<()> {
        socket.shutdown(std::net::Shutdown::Write)?;
        socket.set_nonblocking(true)?;
        let mut scratch = [0u8; 4096];
        for _ in 0..4 {
            if !matches!(socket.read(&mut scratch), Ok(n) if n > 0) {
                break;
            }
        }
        Ok(())
    }
    fn restart(&mut self) {
        match self {
            Self::Plain(s) => s.start = Instant::now(),
            #[cfg(feature = "krygo_tls")]
            Self::Secure(s) => s.sock.start = Instant::now(),
        }
    }
    fn part(&mut self, data: &[u8]) -> io::Result<()> {
        match self {
            Self::Plain(s) => s.write_all(data),
            #[cfg(feature = "krygo_tls")]
            Self::Secure(s) => {
                s.write_all(data)?;
                s.flush()
            }
        }
    }
    // Final writes consume the socket and close the connection.
    // TLS additionally requires an explicit close notification and flush.
    fn send(self, buf: &[u8], rejected: bool) -> io::Result<()> {
        match self {
            Self::Plain(mut stream) => {
                stream.start = Instant::now();
                stream.write_all(buf)?;
                if rejected {
                    return Self::finish_rejection(stream.socket);
                }
                // The complete plain response is queued and send owns
                // the socket. Close it once, without a second Winsock
                // call for a half-close immediately before drop.
                Ok(())
            }
            #[cfg(feature = "krygo_tls")]
            Self::Secure(mut stream) => {
                stream.sock.start = Instant::now();
                stream.write_all(buf)?;
                stream.conn.send_close_notify();
                stream.flush()?;
                stream.sock.socket.shutdown(std::net::Shutdown::Write)
            }
        }
    }
}
