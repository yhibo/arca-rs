//! Loopback HTTPS only. All keys, certificates and trust roots are ephemeral.
use std::{
    io::{self, BufRead, BufReader, Read, Write},
    sync::Arc,
    time::Duration,
};

use pkcs8::{
    EncodePrivateKey,
    der::{Encode, asn1::Ia5String},
};
use rsa::{PrivateKey, pkcs1v15::SigningKey};
use rustls::{
    CertificateError, RootCertStore, ServerConfig, ServerConnection, StreamOwned,
    pki_types::{CertificateDer, PrivatePkcs8KeyDer},
};
use sha2::Sha256;
use x509_cert::{
    builder::{
        Builder, CertificateBuilder,
        profile::cabf::{
            Root,
            tls::{CertificateType, Subscriber},
        },
    },
    ext::pkix::{SubjectAltName, name::GeneralName},
    name::Name,
    spki::SubjectPublicKeyInfoOwned,
    time::Validity,
};

const RSA_BITS: usize = 2048;
const DNS: &str = "signed-fixture.invalid";
const TIMEOUT: Duration = Duration::from_secs(30);

fn local_server_material() -> (CertificateDer<'static>, Arc<ServerConfig>) {
    let issuer: Name = "CN=Fixture,O=Tests,C=AR".parse().unwrap();
    let validity = Validity::from_now(time::Duration::hours(1).unsigned_abs()).unwrap();
    let ca = PrivateKey::new(&mut getrandom::SysRng, RSA_BITS).unwrap();
    let ca_pub = SubjectPublicKeyInfoOwned::from_key(&ca.to_public_key()).unwrap();
    let signer = SigningKey::<Sha256>::new(ca);
    let root = CertificateBuilder::new(
        Root::new(false, issuer.clone()).unwrap(),
        1u32.into(),
        validity,
        ca_pub,
    )
    .unwrap()
    .build(&signer)
    .unwrap();
    let subject: Name = "C=AR".parse().unwrap();
    let names = vec![GeneralName::DnsName(
        Ia5String::new(DNS.as_bytes()).unwrap(),
    )];
    let profile = Subscriber {
        certificate_type: CertificateType::domain_validated(subject, names.clone()).unwrap(),
        issuer,
        client_auth: false,
    };
    let rsa = PrivateKey::new(&mut getrandom::SysRng, RSA_BITS).unwrap();
    let key = PrivatePkcs8KeyDer::from(rsa.to_pkcs8_der().unwrap().as_bytes().to_vec());
    let leaf_pub = SubjectPublicKeyInfoOwned::from_key(&rsa.to_public_key()).unwrap();
    let mut builder = CertificateBuilder::new(profile, 2u32.into(), validity, leaf_pub).unwrap();
    builder.add_extension(&SubjectAltName(names)).unwrap();
    let leaf = builder.build(&signer).unwrap();

    // Keep the server independent of the client's selected provider.
    let provider = rustls_pq_rustcrypto::provider_with(rustls_pq_rustcrypto::Standby::OFF);
    let config = ServerConfig::builder_with_provider(provider.into())
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(
            vec![CertificateDer::from(leaf.to_der().unwrap())],
            key.into(),
        )
        .unwrap();
    (
        CertificateDer::from(root.to_der().unwrap()),
        Arc::new(config),
    )
}

fn serve(stream: std::net::TcpStream, server: Arc<ServerConfig>) -> io::Result<()> {
    const MAX_HEADERS: u64 = 4096;
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;
    let mut tls = StreamOwned::new(ServerConnection::new(server).unwrap(), stream);
    let mut reader = BufReader::new((&mut tls).take(MAX_HEADERS));
    let mut line = String::new();
    reader.read_line(&mut line)?;
    if line != "GET /check HTTP/1.1\r\n" {
        return Err(io::ErrorKind::InvalidData.into());
    }
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        if line == "\r\n" {
            break;
        }
    }
    tls.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nOK")?;
    tls.flush()
}

async fn connect(
    builder: reqwest::ClientBuilder,
    host: &'static str,
    server: &Arc<ServerConfig>,
) -> Result<(), reqwest::Error> {
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
        .await
        .unwrap();
    let addr = listener.local_addr().unwrap();
    let client = builder
        .resolve(host, addr)
        .timeout(TIMEOUT)
        .build()
        .unwrap();
    let request = client.get(format!("https://{host}:{}/check", addr.port()));
    let server = Arc::clone(server);
    let accept = async move {
        let (stream, _) = listener.accept().await.unwrap();
        let stream = stream.into_std().unwrap();
        tokio::task::spawn_blocking(move || serve(stream, server))
            .await
            .unwrap()
    };
    let (response, served) =
        tokio::time::timeout(TIMEOUT, async { tokio::join!(request.send(), accept) })
            .await
            .expect("loopback handshake deadline");
    assert_eq!(served.is_ok(), response.is_ok());
    let response = response?;
    assert_eq!(response.status(), 200);
    assert_eq!(response.bytes().await?.as_ref(), b"OK");
    Ok(())
}

// Require a certificate error. A refused connection or timeout cannot pass these tests.
fn rejection(error: &reqwest::Error) -> &CertificateError {
    assert!(error.is_connect() && !error.is_timeout());
    let mut source: &(dyn std::error::Error + 'static) = error;
    loop {
        if let Some(rustls::Error::InvalidCertificate(cause)) = source.downcast_ref() {
            return cause;
        }
        source = if let Some(io) = source.downcast_ref::<io::Error>() {
            io.get_ref().expect("nested TLS error")
        } else {
            source.source().expect("missing certificate error")
        };
    }
}

#[tokio::test]
async fn verifies_issuer_and_hostname_over_loopback_https() {
    let (anchor, server) = local_server_material();
    let untrusted = connect(super::transport_builder().unwrap(), DNS, &server)
        .await
        .unwrap_err();
    assert!(matches!(
        rejection(&untrusted),
        CertificateError::UnknownIssuer
    ));

    let mut roots = RootCertStore::empty();
    roots.add(anchor).unwrap();
    let trusted = super::transport_with_roots(roots.clone()).unwrap();
    connect(trusted, DNS, &server).await.unwrap();

    let other = super::transport_with_roots(roots).unwrap();
    let mismatch = connect(other, "other.invalid", &server).await.unwrap_err();
    assert!(matches!(
        rejection(&mismatch),
        CertificateError::NotValidForName | CertificateError::NotValidForNameContext { .. }
    ));
}
