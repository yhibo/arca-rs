use super::*;
use crate::Fault;
use openssl::{hash::MessageDigest, rsa::Rsa, symm::Cipher, x509::X509Name};
use std::sync::{
    OnceLock,
    atomic::{AtomicUsize, Ordering},
};
use tokio::sync::oneshot;

fn material() -> &'static (X509, PKey<Private>) {
    static PAIR: OnceLock<(X509, PKey<Private>)> = OnceLock::new();
    PAIR.get_or_init(|| {
        let key = PKey::from_rsa(Rsa::generate(2048).unwrap()).unwrap();
        let mut name = X509Name::builder().unwrap();
        name.append_entry_by_text("CN", "synthetic-signing-identity")
            .unwrap();
        let name = name.build();
        let mut cert = X509::builder().unwrap();
        cert.set_version(2).unwrap();
        cert.set_subject_name(&name).unwrap();
        cert.set_issuer_name(&name).unwrap();
        cert.set_pubkey(&key).unwrap();
        cert.set_not_before(&Asn1Time::days_from_now(0).unwrap())
            .unwrap();
        cert.set_not_after(&Asn1Time::days_from_now(1).unwrap())
            .unwrap();
        cert.sign(&key, MessageDigest::sha256()).unwrap();
        (cert.build(), key)
    })
}

pub(crate) fn test_credentials() -> Credentials {
    let (certificate, key) = material();
    let key_pem = Zeroizing::new(key.private_key_to_pem_pkcs8().unwrap());
    Credentials::from_pem(
        Environment::Homologation,
        &certificate.to_pem().unwrap(),
        &key_pem,
    )
    .unwrap()
}

fn response_at(now: OffsetDateTime, ttl: time::Duration) -> String {
    let generation = (now - time::Duration::minutes(1)).format(&Rfc3339).unwrap();
    let expiration = (now + ttl).format(&Rfc3339).unwrap();
    format!(
        r#"<s:Envelope xmlns:s="{SOAP}"><s:Body><loginCmsResponse xmlns="{NS}">
      <loginCmsReturn><![CDATA[<?xml version="1.0" encoding="UTF-8"?>
        <loginTicketResponse version="1.0"><header>
          <source>cn=wsaahomo</source><destination>cn=test</destination>
          <uniqueId>1</uniqueId><generationTime>{generation}</generationTime>
          <expirationTime>{expiration}</expirationTime>
        </header>
        <credentials><token>sample-token</token><sign>sample-sign</sign></credentials>
        </loginTicketResponse>]]></loginCmsReturn></loginCmsResponse></s:Body></s:Envelope>"#
    )
}

pub(crate) fn test_response() -> String {
    response_at(OffsetDateTime::now_utc(), time::Duration::hours(1))
}
