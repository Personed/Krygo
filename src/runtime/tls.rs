// Native TLS is an opt-in build. Neither a missing key nor an invalid
// handshake can switch a TLS build to plaintext.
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
}
