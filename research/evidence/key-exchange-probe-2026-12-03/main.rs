//! Probe: which TLS 1.3 key exchange group do two libp2p QUIC endpoints negotiate when their
//! TLS configuration comes from libp2p-tls 0.7.0 exactly as libp2p-quic 0.14.0 `Config::new`
//! builds it? Prints the group seen by each side.

use std::sync::Arc;

use libp2p_identity::Keypair;
use rustls::{
    client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier},
    crypto::CryptoProvider,
    pki_types::{CertificateDer, ServerName, UnixTime},
    server::danger::{ClientCertVerified, ClientCertVerifier},
    DigitallySignedStruct, DistinguishedName, NamedGroup, SignatureScheme,
};

fn group_str(g: Option<NamedGroup>) -> String {
    match g {
        Some(g) => format!("{:?} (0x{:04X})", g, u16::from(g)),
        None => "none".into(),
    }
}

// ---------- Part 1: real QUIC over UDP loopback (quinn + libp2p-tls configs) ----------

async fn quic_over_udp() -> Result<(), Box<dyn std::error::Error>> {
    let server_kp = Keypair::generate_ed25519();
    let client_kp = Keypair::generate_ed25519();
    let server_peer = server_kp.public().to_peer_id();
    let client_peer = client_kp.public().to_peer_id();

    // Exactly the libp2p-quic 0.14.0 Config::new construction.
    let server_crypto = quinn::crypto::rustls::QuicServerConfig::try_from(
        libp2p_tls::make_server_config(&server_kp)?,
    )?;
    let client_crypto = quinn::crypto::rustls::QuicClientConfig::try_from(
        libp2p_tls::make_client_config(&client_kp, None)?,
    )?;

    let server_ep = quinn::Endpoint::server(
        quinn::ServerConfig::with_crypto(Arc::new(server_crypto)),
        "127.0.0.1:0".parse()?,
    )?;
    let server_addr = server_ep.local_addr()?;
    let mut client_ep = quinn::Endpoint::client("127.0.0.1:0".parse()?)?;
    client_ep.set_default_client_config(quinn::ClientConfig::new(Arc::new(client_crypto)));

    let server_task = tokio::spawn(async move {
        let incoming = server_ep.accept().await.expect("incoming");
        let conn = incoming.await.expect("server handshake");
        let hd = conn
            .handshake_data()
            .unwrap()
            .downcast::<quinn::crypto::rustls::HandshakeData>()
            .unwrap();
        let certs = conn
            .peer_identity()
            .unwrap()
            .downcast::<Vec<CertificateDer<'static>>>()
            .unwrap();
        let peer = libp2p_tls::certificate::parse(&certs[0]).unwrap().peer_id();
        let out = (hd.negotiated_key_exchange_group, hd.protocol.clone(), peer);
        // keep the connection open until the client has read its side
        let _ = conn.closed().await;
        out
    });

    let conn = client_ep.connect(server_addr, "l")?.await?;
    let hd = conn
        .handshake_data()
        .unwrap()
        .downcast::<quinn::crypto::rustls::HandshakeData>()
        .unwrap();
    let certs = conn
        .peer_identity()
        .unwrap()
        .downcast::<Vec<CertificateDer<'static>>>()
        .unwrap();
    let seen_server = libp2p_tls::certificate::parse(&certs[0])?.peer_id();
    conn.close(0u32.into(), b"done");
    let (s_group, s_alpn, seen_client) = server_task.await?;

    println!("[udp] transport: QUIC v1 over UDP loopback, quinn 0.11.9, carried quinn-proto 0.11.19");
    println!("[udp] client negotiated group: {}", group_str(Some(hd.negotiated_key_exchange_group)));
    println!("[udp] server negotiated group: {}", group_str(Some(s_group)));
    println!(
        "[udp] ALPN client={:?} server={:?}",
        hd.protocol.as_deref().map(String::from_utf8_lossy),
        s_alpn.as_deref().map(String::from_utf8_lossy)
    );
    println!("[udp] client saw server PeerId match: {}", seen_server == server_peer);
    println!("[udp] server saw client PeerId match: {}", seen_client == client_peer);
    client_ep.wait_idle().await;
    Ok(())
}

// ---------- Part 2: in-memory rustls QUIC handshakes (all scenarios) ----------

#[derive(Debug)]
struct P2pVerifier;

fn p2p_verify_cert(end: &CertificateDer<'_>, inter: &[CertificateDer<'_>]) -> Result<(), rustls::Error> {
    if !inter.is_empty() {
        return Err(rustls::Error::General("one cert".into()));
    }
    libp2p_tls::certificate::parse(end).map_err(|e| rustls::Error::General(format!("{e:?}")))?;
    Ok(())
}

fn p2p_verify_sig(cert: &CertificateDer<'_>, dss: &DigitallySignedStruct, msg: &[u8]) -> Result<HandshakeSignatureValid, rustls::Error> {
    libp2p_tls::certificate::parse(cert)
        .map_err(|e| rustls::Error::General(format!("{e:?}")))?
        .verify_signature(dss.scheme, msg, dss.signature())
        .map_err(|e| rustls::Error::General(format!("{e:?}")))?;
    Ok(HandshakeSignatureValid::assertion())
}

fn schemes() -> Vec<SignatureScheme> {
    vec![SignatureScheme::ECDSA_NISTP256_SHA256, SignatureScheme::ED25519]
}

impl ServerCertVerifier for P2pVerifier {
    fn verify_server_cert(&self, e: &CertificateDer<'_>, i: &[CertificateDer<'_>], _: &ServerName<'_>, _: &[u8], _: UnixTime) -> Result<ServerCertVerified, rustls::Error> {
        p2p_verify_cert(e, i)?;
        Ok(ServerCertVerified::assertion())
    }
    fn verify_tls12_signature(&self, _: &[u8], _: &CertificateDer<'_>, _: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> {
        Err(rustls::Error::General("tls12".into()))
    }
    fn verify_tls13_signature(&self, m: &[u8], c: &CertificateDer<'_>, d: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> {
        p2p_verify_sig(c, d, m)
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        schemes()
    }
}

impl ClientCertVerifier for P2pVerifier {
    fn root_hint_subjects(&self) -> &[DistinguishedName] {
        &[]
    }
    fn verify_client_cert(&self, e: &CertificateDer<'_>, i: &[CertificateDer<'_>], _: UnixTime) -> Result<ClientCertVerified, rustls::Error> {
        p2p_verify_cert(e, i)?;
        Ok(ClientCertVerified::assertion())
    }
    fn verify_tls12_signature(&self, _: &[u8], _: &CertificateDer<'_>, _: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> {
        Err(rustls::Error::General("tls12".into()))
    }
    fn verify_tls13_signature(&self, m: &[u8], c: &CertificateDer<'_>, d: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> {
        p2p_verify_sig(c, d, m)
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        schemes()
    }
}

/// Same as libp2p-tls's private `AlwaysResolvesCert` (no rustls key/cert consistency parse).
#[derive(Debug)]
struct Resolver(Arc<rustls::sign::CertifiedKey>);
impl Resolver {
    fn new(cert: CertificateDer<'static>, key: &rustls::pki_types::PrivateKeyDer<'_>) -> Self {
        Self(Arc::new(rustls::sign::CertifiedKey::new(
            vec![cert],
            rustls::crypto::aws_lc_rs::sign::any_ecdsa_type(key).unwrap(),
        )))
    }
}
impl rustls::client::ResolvesClientCert for Resolver {
    fn resolve(&self, _: &[&[u8]], _: &[SignatureScheme]) -> Option<Arc<rustls::sign::CertifiedKey>> {
        Some(self.0.clone())
    }
    fn has_certs(&self) -> bool {
        true
    }
}
impl rustls::server::ResolvesServerCert for Resolver {
    fn resolve(&self, _: rustls::server::ClientHello<'_>) -> Option<Arc<rustls::sign::CertifiedKey>> {
        Some(self.0.clone())
    }
}

/// A non-node peer: same libp2p certificate and checks, but a chosen list of groups.
fn provider_with_groups(groups: &[NamedGroup]) -> Arc<CryptoProvider> {
    let mut p = rustls::crypto::aws_lc_rs::default_provider();
    let all = rustls::crypto::aws_lc_rs::ALL_KX_GROUPS;
    p.kx_groups = groups
        .iter()
        .map(|g| *all.iter().find(|k| k.name() == *g).expect("group available"))
        .collect();
    Arc::new(p)
}

fn custom_client(groups: &[NamedGroup]) -> Arc<rustls::ClientConfig> {
    let kp = Keypair::generate_ed25519();
    let (cert, key) = libp2p_tls::certificate::generate(&kp).unwrap();
    let mut c = rustls::ClientConfig::builder_with_provider(provider_with_groups(groups))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(P2pVerifier))
        .with_client_cert_resolver(Arc::new(Resolver::new(cert, &key)));
    c.alpn_protocols = vec![b"libp2p".to_vec()];
    c.resumption = rustls::client::Resumption::disabled();
    Arc::new(c)
}

fn custom_server(groups: &[NamedGroup]) -> Arc<rustls::ServerConfig> {
    let kp = Keypair::generate_ed25519();
    let (cert, key) = libp2p_tls::certificate::generate(&kp).unwrap();
    let mut s = rustls::ServerConfig::builder_with_provider(provider_with_groups(groups))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .with_client_cert_verifier(Arc::new(P2pVerifier))
        .with_cert_resolver(Arc::new(Resolver::new(cert, &key)));
    s.alpn_protocols = vec![b"libp2p".to_vec()];
    Arc::new(s)
}

fn node_client() -> Arc<rustls::ClientConfig> {
    let mut c = libp2p_tls::make_client_config(&Keypair::generate_ed25519(), None).unwrap();
    // A fresh full handshake every time (no cached session).
    c.resumption = rustls::client::Resumption::disabled();
    Arc::new(c)
}

fn node_server() -> Arc<rustls::ServerConfig> {
    Arc::new(libp2p_tls::make_server_config(&Keypair::generate_ed25519()).unwrap())
}

struct Outcome {
    client_group: Option<NamedGroup>,
    server_group: Option<NamedGroup>,
    suite: String,
    version: String,
    kind: String,
    client_flights: usize,
    client_hello_len: usize,
    server_first_flight_len: usize,
    error: Option<String>,
}

fn handshake(client: Arc<rustls::ClientConfig>, server: Arc<rustls::ServerConfig>) -> Outcome {
    use rustls::quic::{ClientConnection, ServerConnection, Version};
    let params = vec![0u8; 4];
    let mut c = ClientConnection::new(client, Version::V1, ServerName::try_from("l").unwrap(), params.clone()).unwrap();
    let mut s = ServerConnection::new(server, Version::V1, params).unwrap();
    let mut client_flights = 0;
    let mut client_hello_len = 0;
    let mut server_first_flight_len = 0;
    let mut error = None;
    // Move handshake bytes one encryption level at a time, as QUIC does.
    for _ in 0..16 {
        let mut sent = 0;
        loop {
            let mut buf = Vec::new();
            let kc = c.write_hs(&mut buf);
            if !buf.is_empty() {
                sent += buf.len();
                if let Err(e) = s.read_hs(&buf) {
                    error = Some(format!("server: {e:?}"));
                }
            }
            if kc.is_none() || error.is_some() {
                break;
            }
        }
        if sent > 0 {
            client_flights += 1;
            if client_hello_len == 0 {
                client_hello_len = sent;
            }
        }
        if error.is_some() {
            break;
        }
        let mut ssent = 0;
        loop {
            let mut buf = Vec::new();
            let kc = s.write_hs(&mut buf);
            if !buf.is_empty() {
                ssent += buf.len();
                if let Err(e) = c.read_hs(&buf) {
                    error = Some(format!("client: {e:?}"));
                }
            }
            if kc.is_none() || error.is_some() {
                break;
            }
        }
        if ssent > 0 && server_first_flight_len == 0 {
            server_first_flight_len = ssent;
        }
        if error.is_some() {
            break;
        }
        if sent == 0 && ssent == 0 && !c.is_handshaking() && !s.is_handshaking() {
            break;
        }
    }
    Outcome {
        client_group: c.negotiated_key_exchange_group().map(|g| g.name()),
        server_group: s.negotiated_key_exchange_group().map(|g| g.name()),
        suite: c.negotiated_cipher_suite().map(|s| format!("{:?}", s.suite())).unwrap_or("none".into()),
        version: c.protocol_version().map(|v| format!("{v:?}")).unwrap_or("none".into()),
        kind: format!("{:?}/{:?}", c.handshake_kind(), s.handshake_kind()),
        client_flights,
        client_hello_len,
        server_first_flight_len,
        error,
    }
}

fn report(name: &str, o: Outcome) {
    println!(
        "[mem] {name:<46} client={} server={} suite={} version={} kind={} client_flights={} client_hello_bytes={} server_first_flight_bytes={}{}",
        group_str(o.client_group),
        group_str(o.server_group),
        o.suite,
        o.version,
        o.kind,
        o.client_flights,
        o.client_hello_len,
        o.server_first_flight_len,
        o.error.map(|e| format!(" ERROR={e}")).unwrap_or_default()
    );
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // What the node offers, in order.
    let c = libp2p_tls::make_client_config(&Keypair::generate_ed25519(), None)?;
    let groups: Vec<String> = c.crypto_provider().kx_groups.iter().map(|g| group_str(Some(g.name()))).collect();
    let suites: Vec<String> = c.crypto_provider().cipher_suites.iter().map(|s| format!("{:?}", s.suite())).collect();
    println!("[cfg] node client kx_groups (offer order): {}", groups.join(", "));
    println!("[cfg] node client cipher suites: {}", suites.join(", "));
    let s = libp2p_tls::make_server_config(&Keypair::generate_ed25519())?;
    let sgroups: Vec<String> = s.crypto_provider().kx_groups.iter().map(|g| group_str(Some(g.name()))).collect();
    println!("[cfg] node server kx_groups: {}", sgroups.join(", "));
    println!("[cfg] SSLKEYLOGFILE set: {}", std::env::var_os("SSLKEYLOGFILE").is_some());

    let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build()?;
    for _ in 0..3 {
        rt.block_on(quic_over_udp())?;
    }

    use NamedGroup::*;
    report("node client -> node server", handshake(node_client(), node_server()));
    report("classical client [X25519,P256,P384] -> node", handshake(custom_client(&[X25519, secp256r1, secp384r1]), node_server()));
    report("classical client [P256] -> node", handshake(custom_client(&[secp256r1]), node_server()));
    report("classical client [P384,P256] -> node", handshake(custom_client(&[secp384r1, secp256r1]), node_server()));
    report("node client -> classical server [X25519,P256,P384]", handshake(node_client(), custom_server(&[X25519, secp256r1, secp384r1])));
    report("node client -> classical server [P256]", handshake(node_client(), custom_server(&[secp256r1])));
    report("node client -> server [P384,P256,X25519,hybrid]", handshake(node_client(), custom_server(&[secp384r1, secp256r1, X25519, X25519MLKEM768])));
    report("client [P384,...,hybrid] -> node server", handshake(custom_client(&[secp384r1, secp256r1, X25519, X25519MLKEM768]), node_server()));
    report("pure MLKEM768 client -> node server", handshake(custom_client(&[MLKEM768]), node_server()));
    // One node client config reused across peers, default resumption store (as libp2p-quic does,
    // with server name "l" for every peer).
    let shared = Arc::new(libp2p_tls::make_client_config(&Keypair::generate_ed25519(), None)?);
    report("shared node client #1 -> node server A", handshake(shared.clone(), node_server()));
    report("shared node client #2 -> classical server", handshake(shared.clone(), custom_server(&[X25519, secp256r1, secp384r1])));
    report("shared node client #3 -> node server B", handshake(shared.clone(), node_server()));
    report("shared node client #4 -> node server C", handshake(shared.clone(), node_server()));
    let node_srv = node_server();
    report("shared node client #5 -> node server D", handshake(shared.clone(), node_srv.clone()));
    report("shared node client #6 -> node server D again", handshake(shared.clone(), node_srv.clone()));
    Ok(())
}
