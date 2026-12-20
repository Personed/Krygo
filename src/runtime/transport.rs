// Native TLS is an opt-in build. Neither a missing key nor an invalid
// handshake can switch a TLS build to plaintext.
use std::net::TcpStream;
use std::time::{Duration, Instant};

const REQUEST_TIME: Duration = Duration::from_secs(10);
enum Transport {
    Off,
    #[cfg(feature = "krygo_tls")]
    Tls(std::sync::Arc<rustls::ServerConfig>),
}
impl Transport {
    fn configure(cert: Option<PathBuf>, key: Option<PathBuf>, replay: bool) -> Self {
        if replay {
            return Self::Off;
        }
        #[cfg(not(feature = "krygo_tls"))]
        {
            if cert.is_some() || key.is_some() {
                fail("TLS requires krygo build --tls")
            }
            Self::Off
        }
        #[cfg(feature = "krygo_tls")]
        {
            use rustls::pki_types::{pem::PemObject, CertificateDer, PrivateKeyDer};
            let (Some(cert), Some(key)) = (cert, key) else {
                fail("TLS requires --tls-cert CHAIN.pem and --tls-key KEY.pem")
            };
            let chain = CertificateDer::pem_file_iter(cert)
                .unwrap_or_else(|_| fail("cannot read TLS certificate chain"))
                .collect::<Result<Vec<_>, _>>()
                .unwrap_or_else(|_| fail("invalid certificate PEM"));
            let key = PrivateKeyDer::from_pem_file(key)
                .unwrap_or_else(|_| fail("cannot read TLS private key PEM"));
            let mut cfg =
                rustls::ServerConfig::builder_with_protocol_versions(&[&rustls::version::TLS13])
                    .with_no_client_auth()
                    .with_single_cert(chain, key)
                    .unwrap_or_else(|_| fail("invalid TLS certificate or mismatched key"));
            cfg.alpn_protocols = vec![b"http/1.1".to_vec()];
            Self::Tls(std::sync::Arc::new(cfg))
        }
    }
    fn scheme(&self) -> &'static str {
        match self {
            Self::Off => "http",
            #[cfg(feature = "krygo_tls")]
            Self::Tls(_) => "https",
        }
    }
    fn wrap(&self, stream: TcpStream) -> Result<Connection, String> {
        // Send short writes promptly on Windows, including the final TLS
        // alert. This is a latency hint. Keep the original I/O deadlines.
        #[cfg(windows)]
        let _ = stream.set_nodelay(true);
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
    fn send(&mut self, buf: &[u8]) -> io::Result<()> {
        let socket = match self {
            Self::Plain(stream) => {
                stream.start = Instant::now();
                stream.write_all(buf)?;
                &stream.socket
            }
            #[cfg(feature = "krygo_tls")]
            Self::Secure(stream) => {
                stream.sock.start = Instant::now();
                stream.write_all(buf)?;
                stream.conn.send_close_notify();
                stream.flush()?;
                &stream.sock.socket
            }
        };
        socket.shutdown(std::net::Shutdown::Write)
    }
}
