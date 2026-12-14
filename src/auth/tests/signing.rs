//! Only ephemeral synthetic material. The public API builds every request.
use std::sync::OnceLock;

use cms::{
    cert::CertificateChoices,
    content_info::{CmsVersion, ContentInfo},
    der::{
        Decode, Encode, EncodePem,
        asn1::{ObjectIdentifier, OctetString},
        oid::{AssociatedOid, db::rfc5911},
        pem::LineEnding::LF,
    },
    signed_data::{SignedData, SignerIdentifier},
    spki::SubjectPublicKeyInfoOwned,
};
use pkcs8::{EncodePrivateKey, PrivateKeyInfoRef, pkcs5::pbes2::Parameters};
use rsa::{
    PrivateKey,
    pkcs1::EncodeRsaPrivateKey,
    pkcs1v15::{Signature, SigningKey, VerifyingKey},
    signature::Verifier,
};
use sha2::{Digest, Sha256};
use x509_cert::{
    Certificate,
    builder::{Builder, CertificateBuilder, profile::cabf::Root},
    name::Name,
    time::Validity,
};

use crate::auth::*;

fn material() -> &'static (Certificate, PrivateKey) {
    static PAIR: OnceLock<(Certificate, PrivateKey)> = OnceLock::new();
    PAIR.get_or_init(|| {
        let key = PrivateKey::new(&mut getrandom::SysRng, MIN_RSA_BITS as usize).unwrap();
        let subject: Name = "CN=synthetic-signing-identity,O=Test,C=AR".parse().unwrap();
        let cert = CertificateBuilder::new(
            Root::new(true, subject).unwrap(),
            1u32.into(),
            Validity::from_now(time::Duration::days(1).unsigned_abs()).unwrap(),
            SubjectPublicKeyInfoOwned::from_key(&key.to_public_key()).unwrap(),
        )
        .unwrap()
        .build(&SigningKey::<Sha256>::new(key.clone()))
        .unwrap();
        (cert, key)
    })
}

pub(crate) fn test_credentials() -> Credentials {
    let (certificate, key) = material();
    Credentials::from_pem(
        Environment::Homologation,
        certificate.to_pem(LF).unwrap().as_bytes(),
        key.to_pkcs8_pem(LF).unwrap().as_bytes(),
    )
    .unwrap()
}

fn encrypted_pem(key: &PrivateKey, secret: &[u8]) -> Zeroizing<String> {
    // Cheap synthetic fixture parameters. Generate independent salt and IV per file.
    let mut salt = [0; 16];
    let mut iv = [0; 16];
    getrandom::fill(&mut salt).unwrap();
    getrandom::fill(&mut iv).unwrap();
    const FIXTURE_ITERATIONS: u32 = 2048;
    let params =
        Parameters::generate_pbkdf2_sha256_aes256cbc(FIXTURE_ITERATIONS, &salt, iv).unwrap();
    let pkcs8 = key.to_pkcs8_der().unwrap();
    PrivateKeyInfoRef::from_der(pkcs8.as_bytes())
        .unwrap()
        .encrypt_with_params(params, secret)
        .unwrap()
        .to_pem("ENCRYPTED PRIVATE KEY", LF)
        .unwrap()
}

#[test]
fn encrypted_keys_do_not_prompt_or_expose_input() {
    let (cert, key) = material();
    let cert = cert.to_pem(LF).unwrap();
    let cert = cert.as_bytes();
    let secret = b"synthetic-passphrase";
    let pem = encrypted_pem(key, secret);
    let pem = pem.as_bytes();
    let plain = key.to_pkcs8_pem(LF).unwrap();
    let empty_password = encrypted_pem(key, b"");
    let env = Environment::Homologation;
    assert!(Credentials::from_pem(env, cert, plain.as_bytes()).is_ok());
    for invalid in [
        Credentials::from_pem(env, cert, pem),
        Credentials::from_encrypted_pem(env, cert, plain.as_bytes(), secret),
        Credentials::from_encrypted_pem(env, cert, empty_password.as_bytes(), b""),
        Credentials::from_encrypted_pem(env, cert, pem, b"wrong"),
        Credentials::from_encrypted_pem(env, cert, pem, b"synthetic-passphrase\0junk"),
        Credentials::from_encrypted_pem(env, cert, pem, &[0x61; 8192]),
    ] {
        let err = invalid.unwrap_err();
        assert_eq!(err, AuthError::InvalidPrivateKey);
        assert!(!format!("{err:?} {err}").contains("synthetic"));
    }
    let identity = Credentials::from_encrypted_pem(env, cert, pem, secret).unwrap();
    assert_eq!(identity.environment(), env);
    assert!(identity.not_before() <= SystemTime::now());
    assert!(identity.expires_at() > SystemTime::now());
    assert!(!format!("{identity:?}").contains("synthetic"));
}

#[test]
fn key_pair_and_validity_are_checked_before_signing() {
    let env = Environment::Homologation;
    let (certificate, key) = material();
    let cert = certificate.to_pem(LF).unwrap();
    let chain = format!("{cert}{cert}");
    let creds = Credentials::from_pem(
        env,
        chain.as_bytes(),
        key.to_pkcs1_pem(LF).unwrap().as_bytes(),
    )
    .unwrap();
    let wrong = PrivateKey::new(&mut getrandom::SysRng, MIN_RSA_BITS as usize)
        .unwrap()
        .to_pkcs1_pem(LF)
        .unwrap();
    assert_eq!(
        Credentials::from_pem(env, cert.as_bytes(), wrong.as_bytes()).unwrap_err(),
        AuthError::KeyMismatch
    );
    assert_eq!(
        Credentials::from_pem(env, b"malformed", wrong.as_bytes()).unwrap_err(),
        AuthError::InvalidCertificate
    );
    let weak = PrivateKey::new(&mut getrandom::SysRng, 1024)
        .unwrap()
        .to_pkcs1_pem(LF)
        .unwrap();
    assert_eq!(
        Credentials::from_pem(env, cert.as_bytes(), weak.as_bytes()).unwrap_err(),
        AuthError::UnsupportedKey
    );
    assert_eq!(
        creds.validate_time(creds.not_before() - Duration::from_secs(1)),
        Err(AuthError::NotYetValid)
    );
    assert_eq!(
        creds.validate_time(creds.expires_at()),
        Err(AuthError::Expired)
    );
}

fn request(creds: &Credentials) -> Vec<u8> {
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
    STANDARD.decode(input.text().unwrap()).unwrap()
}

fn verified_content(der: &[u8]) -> Option<Vec<u8>> {
    let ci = ContentInfo::from_der(der).unwrap();
    assert_eq!(ci.content_type, rfc5911::ID_SIGNED_DATA);
    let sd = ci.content.decode_as::<SignedData>().unwrap();
    assert_eq!(sd.version, CmsVersion::V1);
    assert_eq!(sd.encap_content_info.econtent_type, rfc5911::ID_DATA);
    let tra = sd
        .encap_content_info
        .econtent
        .unwrap()
        .decode_as::<OctetString>()
        .unwrap();
    let (leaf, key) = material();
    let certificates = sd.certificates.unwrap().0;
    assert_eq!(certificates.len(), 1);
    assert_eq!(
        certificates.get(0),
        Some(&CertificateChoices::Certificate(leaf.clone()))
    );
    assert_eq!(sd.signer_infos.0.len(), 1);
    let signer = sd.signer_infos.0.get(0).unwrap();
    let SignerIdentifier::IssuerAndSerialNumber(id) = &signer.sid else {
        panic!("expected an issuer and serial number");
    };
    assert_eq!(&id.issuer, leaf.tbs_certificate().issuer());
    assert_eq!(&id.serial_number, leaf.tbs_certificate().serial_number());
    assert_eq!(signer.digest_alg.oid, Sha256::OID);
    assert_eq!(sd.digest_algorithms.get(0), Some(&signer.digest_alg));
    assert_eq!(signer.signature_algorithm.oid, rsa::pkcs1::ALGORITHM_OID);
    let attrs = signer.signed_attrs.as_ref().unwrap();
    let attr = |oid| {
        attrs
            .iter()
            .find(|a| a.oid == oid)
            .unwrap()
            .values
            .get(0)
            .unwrap()
    };
    assert_eq!(
        attr(rfc5911::ID_CONTENT_TYPE)
            .decode_as::<ObjectIdentifier>()
            .unwrap(),
        rfc5911::ID_DATA
    );
    let digest = attr(rfc5911::ID_MESSAGE_DIGEST)
        .decode_as::<OctetString>()
        .unwrap();
    if digest.as_bytes() != Sha256::digest(tra.as_bytes()).as_slice() {
        return None;
    }
    let signature = Signature::try_from(signer.signature.as_bytes()).unwrap();
    VerifyingKey::<Sha256>::new(key.to_public_key())
        .verify(&attrs.to_der().unwrap(), &signature)
        .ok()?;
    Some(tra.as_bytes().to_owned())
}

#[test]
fn soap_request_contains_verifiable_attached_cms() {
    let creds = test_credentials();
    let before = OffsetDateTime::now_utc();
    let mut der = request(&creds);
    let signed = verified_content(&der).unwrap();
    let tra = roxmltree::Document::parse(str::from_utf8(&signed).unwrap()).unwrap();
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
    let offset = der.windows(4).position(|w| w == b"wsfe").unwrap();
    der[offset] ^= 1;
    assert!(verified_content(&der).is_none());
    der[offset] ^= 1;
    // The signature is the final octet string, with no unsigned attributes.
    *der.last_mut().unwrap() ^= 1;
    assert!(verified_content(&der).is_none());
}

#[cfg(any(feature = "openssl", feature = "aws-lc-rs"))]
#[test]
fn selected_provider_matches_the_rustcrypto_cms_byte_for_byte() {
    use crate::auth::credentials::Signer;

    let creds = test_credentials();
    let (leaf, key) = material();
    let now = SystemTime::now();
    let tra = ticket_request("wsfe", now.into()).unwrap();
    let sign = |provider: &Signer| provider.sign(leaf, tra.as_bytes(), now).unwrap();
    let rust = Signer::RustCrypto(Box::new(SigningKey::new(key.clone())));
    let der = sign(&rust);
    assert_eq!(sign(&creds.key), der);
    #[cfg(feature = "openssl")]
    assert!(matches!(creds.key, Signer::OpenSsl(_)));
    #[cfg(all(feature = "aws-lc-rs", not(feature = "openssl")))]
    assert!(matches!(creds.key, Signer::AwsLc(_)));
    #[cfg(all(feature = "openssl", feature = "aws-lc-rs"))]
    {
        let secret = key.to_pkcs8_der().unwrap();
        let aws = aws_lc_rs::signature::RsaKeyPair::from_pkcs8(secret.as_bytes()).unwrap();
        assert_eq!(sign(&Signer::AwsLc(aws)), der);
    }
    assert_eq!(verified_content(&der).unwrap(), tra.as_bytes());
}

#[cfg(feature = "openssl")]
#[test]
fn openssl_independently_verifies_the_attached_signature() {
    use openssl::{
        cms::{CMSOptions, CmsContentInfo},
        x509::{X509, store::X509StoreBuilder},
    };
    let mut trust = X509StoreBuilder::new().unwrap();
    trust
        .add_cert(X509::from_der(&material().0.to_der().unwrap()).unwrap())
        .unwrap();
    let trust = trust.build();
    let der = request(&test_credentials());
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
    assert_eq!(verified_content(&der).unwrap(), signed);
}

#[test]
fn fingerprint_uses_the_leaf_even_for_pem_bundles() {
    let (leaf, key) = material();
    let pem = leaf.to_pem(LF).unwrap();
    let credentials = Credentials::from_pem(
        Environment::Homologation,
        format!("{pem}{pem}").as_bytes(),
        key.to_pkcs8_pem(LF).unwrap().as_bytes(),
    )
    .unwrap();
    assert_eq!(
        credentials.certificate_sha256().as_slice(),
        Sha256::digest(leaf.to_der().unwrap()).as_slice()
    );
}
