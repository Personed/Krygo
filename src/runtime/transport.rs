// Socket I/O is only emitted for programs importing std::http.
use std::net::TcpStream;
use std::time::{Duration, Instant};

const REQUEST_TIME: Duration = Duration::from_secs(10);
impl Transport {
    fn scheme(&self) -> &'static str {
        match self {
            Self::Off => "http",
            #[cfg(feature = "krygo_tls")]
            Self::Tls(_) => "https",
        }
    }
    fn wrap(&self, stream: TcpStream) -> Result<Connection, String> {
        let io = Deadline {
            socket: stream,
            start: Instant::now(),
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
}
impl Deadline {
    fn remaining(&self) -> io::Result<Duration> {
        let left = REQUEST_TIME.saturating_sub(self.start.elapsed());
        if left.is_zero() {
            Err(io::ErrorKind::TimedOut.into())
        } else {
            Ok(left)
        }
    }
}
impl io::Read for Deadline {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.socket.set_read_timeout(Some(self.remaining()?))?;
        self.socket.read(buf)
    }
}
impl io::Write for Deadline {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.socket.set_write_timeout(Some(self.remaining()?))?;
        self.socket.write(buf)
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
    // Each connection serves exactly one frame. Consume the stream so
    // the ordinary response closes it immediately after the last write.
    // TLS additionally requires an explicit close notification and flush.
    fn send(self, buf: &[u8], rejected: bool) -> io::Result<()> {
        match self {
            Self::Plain(mut stream) => {
                stream.start = Instant::now();
                stream.write_all(buf)?;
                if rejected {
                    return Self::finish_rejection(stream.socket);
                }
                // On Windows signal the end of the response before the
                // final socket close, as on the secure transport.
                #[cfg(windows)]
                stream.socket.shutdown(std::net::Shutdown::Write)?;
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
