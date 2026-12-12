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

#[test]
fn encrypted_keys_do_not_prompt_or_expose_input() {
    let (cert, key) = material();
    let cert = cert.to_pem().unwrap();
    let secret = b"synthetic-passphrase";
    let pem = key
        .private_key_to_pem_pkcs8_passphrase(Cipher::aes_256_cbc(), secret)
        .unwrap();
    let plain = Zeroizing::new(key.private_key_to_pem_pkcs8().unwrap());
    let empty_password = key
        .private_key_to_pem_pkcs8_passphrase(Cipher::aes_256_cbc(), b"")
        .unwrap();
    let env = Environment::Homologation;
    assert!(Credentials::from_pem(env, &cert, &plain).is_ok());
    for invalid in [
        Credentials::from_pem(env, &cert, &pem),
        Credentials::from_encrypted_pem(env, &cert, &plain, secret),
        Credentials::from_encrypted_pem(env, &cert, &empty_password, b""),
        Credentials::from_encrypted_pem(env, &cert, &pem, b"wrong"),
        Credentials::from_encrypted_pem(env, &cert, &pem, b"synthetic-passphrase\0junk"),
        Credentials::from_encrypted_pem(env, &cert, &pem, &[0x61; 8192]),
    ] {
        let err = invalid.unwrap_err();
        assert_eq!(err, AuthError::InvalidPrivateKey);
        assert!(!format!("{err:?} {err}").contains("synthetic"));
    }
    let identity = Credentials::from_encrypted_pem(env, &cert, &pem, secret).unwrap();
    assert_eq!(identity.environment(), env);
    assert!(identity.expires_at() > SystemTime::now());
    assert!(!format!("{identity:?}").contains("synthetic"));
}

#[test]
fn key_pair_and_validity_are_checked_before_signing() {
    let env = Environment::Homologation;
    let (cert, _) = material();
    let wrong = Rsa::generate(2048).unwrap().private_key_to_pem().unwrap();
    assert_eq!(
        Credentials::from_pem(env, &cert.to_pem().unwrap(), &wrong).unwrap_err(),
        AuthError::KeyMismatch
    );
    assert_eq!(
        Credentials::from_pem(env, b"malformed", &wrong).unwrap_err(),
        AuthError::InvalidCertificate
    );
    let weak = Rsa::generate(1024).unwrap().private_key_to_pem().unwrap();
    assert_eq!(
        Credentials::from_pem(env, &cert.to_pem().unwrap(), &weak).unwrap_err(),
        AuthError::UnsupportedKey
    );
    let creds = test_credentials();
    assert_eq!(
        creds.validate_time(creds.not_before - Duration::from_secs(1)),
        Err(AuthError::NotYetValid)
    );
    assert_eq!(
        creds.validate_time(creds.expires_at()),
        Err(AuthError::Expired)
    );
}

#[test]
fn soap_request_contains_verifiable_attached_cms() {
    use openssl::x509::store::X509StoreBuilder;
    let creds = test_credentials();
    let before = OffsetDateTime::now_utc();
    let xml = creds.envelope("wsfe").unwrap();
    let doc = roxmltree::Document::parse(&xml).unwrap();
    let root = doc.root_element();
    assert!(root.has_tag_name((SOAP, "Envelope")));
    let body = root.first_element_child().unwrap();
    assert!(body.has_tag_name((SOAP, "Body")));
    let operation = body.first_element_child().unwrap();
    assert!(operation.has_tag_name((NS, "loginCms")));
    let input = operation.first_element_child().unwrap();
    assert!(input.has_tag_name((NS, "in0")));
    let der = STANDARD.decode(input.text().unwrap()).unwrap();
    // SHA-256 digest OID, distinct from sha256WithRSAEncryption in the certificate.
    let digest_oid = [
        0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x01,
    ];
    assert!(der.windows(digest_oid.len()).any(|w| w == digest_oid));
    let mut trust = X509StoreBuilder::new().unwrap();
    trust.add_cert(material().0.clone()).unwrap();
    let trust = trust.build();
    let mut signed = Vec::new();
    CmsContentInfo::from_der(&der)
        .unwrap()
        .verify(
            None,
            Some(&trust),
            None,
            Some(&mut signed),
            CMSOptions::BINARY,
        )
        .unwrap();
    let tra = roxmltree::Document::parse(std::str::from_utf8(&signed).unwrap()).unwrap();
    let root = tra.root_element();
    assert!(root.has_tag_name("loginTicketRequest"));
    assert_eq!(root.attribute("version"), Some("1.0"));
    let fields: Vec<_> = root
        .descendants()
        .filter(|n| n.is_element())
        .skip(1)
        .map(|n| n.tag_name().name())
        .collect();
    assert_eq!(
        fields,
        [
            "header",
            "uniqueId",
            "generationTime",
            "expirationTime",
            "service"
        ]
    );
    let value = |field: &str| {
        root.descendants()
            .find(|n| n.has_tag_name(field))
            .unwrap()
            .text()
            .unwrap()
    };
    assert_eq!(value("service"), "wsfe");
    assert!(value("uniqueId").parse::<u32>().is_ok());
    let generated = OffsetDateTime::parse(value("generationTime"), &Rfc3339).unwrap();
    let expires = OffsetDateTime::parse(value("expirationTime"), &Rfc3339).unwrap();
    assert!(generated < before && generated >= before - time::Duration::minutes(5));
    assert!(expires > before && expires <= before + time::Duration::minutes(15));
    // The signature covers the service. Tampering must fail even with a trusted signer.
    let mut tampered = der;
    let offset = tampered.windows(4).position(|w| w == b"wsfe").unwrap();
    tampered[offset] = b'x';
    assert!(
        CmsContentInfo::from_der(&tampered)
            .unwrap()
            .verify(None, Some(&trust), None, None, CMSOptions::BINARY)
            .is_err()
    );
}

#[test]
fn service_names_follow_the_tra_contract() {
    let now = OffsetDateTime::now_utc();
    for valid in [
        "wsfe",
        "sire-ws",
        "ws_sr_constancia_inscripcion",
        "ws_sr_padron_a10",
        &"a".repeat(32),
    ] {
        assert!(ticket_request(valid, now).is_ok(), "{valid}");
    }
    for invalid in [
        "",
        "ab",
        "3wsa",
        "ws fe",
        "<wsfe/>",
        "wsfe\n",
        &"a".repeat(33),
    ] {
        assert_eq!(ticket_request(invalid, now), Err(AuthError::InvalidService));
    }
}

#[test]
fn escaped_response_preserves_opaque_credentials_and_redacts_debug() {
    let now = OffsetDateTime::now_utc().to_offset(time::macros::offset!(-3));
    let xml = response_at(now, time::Duration::hours(1));
    let (head, rest) = xml.split_once("<![CDATA[").unwrap();
    let (inner, tail) = rest.split_once("]]>").unwrap();
    let escaped = inner
        .replace("sample-sign", "sample&amp;sign")
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let ticket = response::parse(&format!("{head}{escaped}{tail}"), now).unwrap();
    assert_eq!(ticket.token(), "sample-token");
    assert_eq!(ticket.sign(), "sample&sign");
    assert!(!format!("{ticket:?}").contains("sample"));
}

#[test]
fn reject_ambiguous_incomplete_and_untrusted_ticket_xml() {
    let now = OffsetDateTime::now_utc();
    let xml = test_response();
    for bad in [
        xml.replace(NS, "urn:foreign"),
        xml.replace("loginCmsReturn", "wrongMethod"),
        xml.replace(
            "</loginCmsResponse>",
            "<loginCmsReturn>second</loginCmsReturn></loginCmsResponse>",
        ),
        xml.replace(
            "<loginTicketResponse ",
            "<!DOCTYPE a [<!ENTITY b 'data'>]><loginTicketResponse ",
        ),
        xml.replace("<credentials>", "<credentials xmlns='urn:foreign'>"),
        xml.replace("<credentials>", "<credentials><token>first</token>"),
        xml.replace("sample-token", "<x>wrapped</x>"),
        xml.replace("sample-token", "prefix<!--hidden-->suffix"),
        xml.replace("sample-sign", " "),
        xml.replace("<uniqueId>1", "<uniqueId>-1"),
        xml.replace("</header>", "<unexpected/></header>"),
        xml.replace("version=\"1.0\"><header>", "version=\"1.1\"><header>"),
    ] {
        let error = response::parse(&bad, now).unwrap_err();
        assert!(!format!("{error:?} {error}").contains("sample"));
    }
}

#[test]
fn ticket_times_are_checked_before_caching() {
    let now = OffsetDateTime::now_utc();
    for bad in [
        response_at(now, time::Duration::ZERO),
        response_at(now, time::Duration::hours(-1)),
        response_at(now, time::Duration::hours(25)),
        response_at(now + time::Duration::hours(1), time::Duration::hours(1)),
        response_at(now, time::Duration::hours(1))
            .replace("<expirationTime>", "<expirationTime>bad"),
    ] {
        assert!(matches!(
            response::parse(&bad, now),
            Err(Error::Auth(AuthError::InvalidTicketTime))
        ));
    }
}

async fn login() -> Result<Ticket, Error> {
    response::parse(&test_response(), OffsetDateTime::now_utc())
}

#[tokio::test(start_paused = true)]
async fn clients_and_services_are_isolated_and_renew_after_expiration() {
    let auth = Arc::new(Auth::new(test_credentials()));
    let calls = Arc::new(AtomicUsize::new(0));
    let mut clients = Vec::new();
    for _ in 0..32 {
        let auth = Arc::clone(&auth);
        let calls = Arc::clone(&calls);
        clients.push(tokio::spawn(async move {
            auth.cached("wsfe", || async move {
                calls.fetch_add(1, Ordering::Relaxed);
                tokio::task::yield_now().await;
                login().await
            })
            .await
            .unwrap()
        }));
    }
    let first = clients.pop().unwrap().await.unwrap();
    for client in clients {
        assert!(Arc::ptr_eq(&client.await.unwrap(), &first));
    }
    assert_eq!(calls.load(Ordering::Relaxed), 1);
    let other_service = auth.cached("wsfex", login).await.unwrap();
    let other_client = Auth::new(test_credentials())
        .cached("wsfe", login)
        .await
        .unwrap();
    assert!(!Arc::ptr_eq(&first, &other_service));
    assert!(!Arc::ptr_eq(&first, &other_client));
    tokio::time::advance(Duration::from_secs(3599)).await;
    assert!(Arc::ptr_eq(
        &first,
        &auth.cached("wsfe", login).await.unwrap()
    ));
    tokio::time::advance(Duration::from_secs(2)).await;
    let renewed = auth.cached("wsfe", login).await.unwrap();
    assert!(!Arc::ptr_eq(&first, &renewed));
}

#[tokio::test]
async fn cancelling_the_initiator_does_not_lose_a_ticket_or_block_other_services() {
    let auth = Arc::new(Auth::new(test_credentials()));
    let (started, pending) = oneshot::channel();
    let (done, release) = oneshot::channel();
    let task = {
        let auth = Arc::clone(&auth);
        tokio::spawn(async move {
            auth.cached("wsfe", || async {
                started.send(()).unwrap();
                release.await.unwrap();
                login().await
            })
            .await
        })
    };
    pending.await.unwrap();
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
    tokio::time::timeout(Duration::from_secs(2), auth.cached("wsfex", login))
        .await
        .unwrap()
        .unwrap();
    done.send(()).unwrap();
    let result = auth.cached("wsfe", || async { Err(Error::Timeout) }).await;
    assert!(result.is_ok(), "a second login was attempted");
}

#[tokio::test(start_paused = true)]
async fn login_failures_observe_wsaa_cooldowns_and_terminal_faults() {
    for (code, wait) in [
        ("wsaa.internalError", 60),
        ("wsn.unavailable", 60),
        ("coe.alreadyAuthenticated", 600),
    ] {
        let auth = Auth::new(test_credentials());
        let first = auth
            .cached("wsfe", || async move {
                Err(Error::SoapFault(Fault(code.into())))
            })
            .await;
        assert!(matches!(first, Err(Error::SoapFault(_))));
        tokio::time::advance(Duration::from_secs(wait - 1)).await;
        assert!(matches!(
            auth.cached("wsfe", login).await,
            Err(Error::Auth(AuthError::CoolingDown { .. }))
        ));
        tokio::time::advance(Duration::from_secs(1)).await;
        auth.cached("wsfe", login).await.unwrap();
    }
    let auth = Auth::new(test_credentials());
    auth.cached("wsfe", || async {
        Err(Error::SoapFault(Fault("coe.notAuthorized".into())))
    })
    .await
    .unwrap_err();
    tokio::time::advance(Duration::from_secs(3600)).await;
    assert!(matches!(
        auth.cached("wsfe", login).await,
        Err(Error::Auth(AuthError::Blocked))
    ));
    auth.cached("wsfex", login).await.unwrap();
}
