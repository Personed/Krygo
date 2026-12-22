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
    fn wrap(&self, io: Deadline) -> Result<Connection, String> {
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

struct RequestListener {
    socket: TcpListener,
    // Check the provider once per listener. None means the first accept
    // still has to confirm both inherited options.
    #[cfg(windows)]
    inherited: Option<bool>,
}
impl RequestListener {
    fn new(socket: TcpListener, plain_once: bool) -> Self {
        #[cfg(windows)]
        if plain_once {
            // Winsock accept inherits the listener's socket options. The
            // standard library exposes these two setters on TcpStream.
            // Move the same handle back to TcpListener before accepting.
            use std::os::windows::io::OwnedSocket;
            let options = TcpStream::from(OwnedSocket::from(socket));
            let timeout = Some(request_time());
            let prepared = options.set_read_timeout(timeout).is_ok()
                && options.set_write_timeout(timeout).is_ok();
            return Self {
                socket: TcpListener::from(OwnedSocket::from(options)),
                inherited: if prepared { None } else { Some(false) },
            };
        }
        Self {
            socket,
            #[cfg(windows)]
            inherited: Some(false),
        }
    }
    fn accept(&mut self, try_immediate: bool) -> io::Result<Deadline> {
        let socket = loop {
            match self.socket.accept() {
                // The request clock only starts after accept. An idle
                // listener must survive even if its provider times out.
                #[cfg(windows)]
                Err(e) if e.kind() == io::ErrorKind::TimedOut => continue,
                result => break result?.0,
            }
        };
        Ok(Deadline {
            start: Instant::now(),
            #[cfg(windows)]
            stop_reading: None,
            #[cfg(windows)]
            inherited: *self.inherited.get_or_insert_with(|| {
                let budget = Some(request_time());
                socket.read_timeout().ok() == Some(budget)
                    && socket.write_timeout().ok() == Some(budget)
            }),
            immediate: try_immediate && socket.set_nonblocking(true).is_ok(),
            socket,
        })
    }
}

// The budget covers the complete handshake and request, even when the
// transport needs multiple socket operations for one application read.
struct Deadline {
    socket: TcpStream,
    start: Instant,
    immediate: bool,
    #[cfg(windows)]
    inherited: bool,
    #[cfg(windows)]
    stop_reading: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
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
        // Winsock timeouts round up to whole milliseconds. Skip setsockopt
        // only while the remaining budget still rounds to the inherited
        // value. Later fragments and partial writes use the original clock.
        #[cfg(windows)]
        if self.inherited && left > request_time() - Duration::from_millis(1) {
            return op(&mut self.socket);
        }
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
        // On Winsock a shutdown on a duplicated handle does not reliably
        // interrupt an outstanding synchronous recv. A timed park can cost
        // a full scheduler tick even when data arrives almost immediately.
        // Keep the same absolute deadline across fragments. During a burst
        // sleep uses a high-resolution timer on supported Windows versions.
        #[cfg(windows)]
        if let Some(stop) = &self.stop_reading {
            self.socket.set_nonblocking(true)?;
            self.immediate = true;
            let mut waiting = None;
            loop {
                if stop.load(std::sync::atomic::Ordering::Acquire) {
                    return Err(io::ErrorKind::ConnectionAborted.into());
                }
                let left = self.remaining()?;
                match self.socket.read(buf) {
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                        let stalled = waiting.get_or_insert_with(Instant::now).elapsed();
                        if request_time() - left < Duration::from_micros(250) {
                            std::thread::yield_now();
                        } else if stalled < Duration::from_millis(10) {
                            std::thread::sleep(left.min(Duration::from_micros(100)));
                        } else {
                            // Long stalls still allow an immediate unpark on drain.
                            std::thread::park_timeout(left.min(Duration::from_millis(1)));
                        }
                    }
                    result => return result,
                }
            }
        }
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
                // Signal end of output before closesocket on Winsock, as
                // in 1.1. Never wait here for the peer to close its side.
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

    fn socket(&self) -> &TcpStream {
        match self {
            Self::Plain(io) => &io.socket,
            #[cfg(feature = "krygo_tls")]
            Self::Secure(io) => &io.sock.socket,
        }
    }

    fn immediate_plain(&mut self) -> Option<&mut Deadline> {
        match self {
            Self::Plain(io) if io.immediate || io.socket.set_nonblocking(true).is_ok() => {
                io.immediate = true;
                Some(io)
            }
            _ => None,
        }
    }

    // A TLS record can carry more plaintext than receive_frame requested.
    // Read from rustls' buffer only. TCP cannot see these decrypted bytes.
    fn buffered(&mut self, _carry: &mut Vec<u8>) -> bool {
        #[cfg(feature = "krygo_tls")]
        if let Self::Secure(io) = self {
            let mut bytes = [0; 4096];
            if let Ok(n) = io.conn.reader().read(&mut bytes) {
                _carry.extend_from_slice(&bytes[..n]);
                return n > 0;
            }
        }
        false
    }
}
