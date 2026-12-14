//! Locally validated RSA keys and the WSAA attached CMS profile.
use std::time::SystemTime;

use cms::{
    cert::{CertificateChoices, IssuerAndSerialNumber},
    content_info::{CmsVersion, ContentInfo},
    der::{
        self, Any, Decode, Encode, SecretDocument,
        asn1::{ObjectIdentifier, OctetString, OctetStringRef, SetOfVec},
        oid::{AssociatedOid, db::rfc5911},
        referenced::OwnedToRef,
    },
    signed_data::{
        CertificateSet, EncapsulatedContentInfo, SignedData, SignerIdentifier, SignerInfo,
        SignerInfos,
    },
    spki::AlgorithmIdentifierOwned,
};
use pkcs8::{EncryptedPrivateKeyInfoRef, PrivateKeyInfoRef, pkcs5::pbes2::Kdf};
use rsa::{
    PrivateKey, PublicKey,
    pkcs1::{self, DecodeRsaPrivateKey},
    traits::PublicKeyParts,
};
use sha2::{Digest, Sha256};
use x509_cert::{Certificate, attr::Attribute, time::Time};

use super::{AuthError, AuthError::InvalidPrivateKey, MIN_RSA_BITS};

#[cfg(any(feature = "openssl", feature = "aws-lc-rs"))]
use pkcs8::EncodePrivateKey;

// Build only the selected provider in normal builds. Tests can compare the
// exact same SignedData across all compiled signers, including --all-features.
pub(super) enum Signer {
    #[cfg(any(test, not(any(feature = "openssl", feature = "aws-lc-rs"))))]
    RustCrypto(Box<rsa::pkcs1v15::SigningKey<Sha256>>),
    #[cfg(feature = "openssl")]
    OpenSsl(openssl::pkey::PKey<openssl::pkey::Private>),
    #[cfg(all(feature = "aws-lc-rs", any(test, not(feature = "openssl"))))]
    AwsLc(aws_lc_rs::signature::RsaKeyPair),
}

impl Signer {
    pub(super) fn load(
        certificate: &Certificate,
        pem: &[u8],
        passphrase: Option<&[u8]>,
    ) -> Result<Self, AuthError> {
        let key = parse_key(pem, passphrase)?;
        if key.n().bit_width() < MIN_RSA_BITS {
            return Err(AuthError::UnsupportedKey);
        }
        let spki = certificate.tbs_certificate().subject_public_key_info();
        if spki.algorithm.oid != pkcs1::ALGORITHM_OID {
            return Err(AuthError::KeyMismatch);
        }
        let public =
            PublicKey::try_from(spki.owned_to_ref()).map_err(|_| AuthError::InvalidCertificate)?;
        if key.to_public_key() != public {
            return Err(AuthError::KeyMismatch);
        }
        #[cfg(any(feature = "openssl", feature = "aws-lc-rs"))]
        let secret = key.to_pkcs8_der().map_err(|_| InvalidPrivateKey)?;
        #[cfg(feature = "openssl")]
        let signer = Self::OpenSsl(
            openssl::pkey::PKey::private_key_from_pkcs8(secret.as_bytes())
                .map_err(|_| InvalidPrivateKey)?,
        );
        #[cfg(all(feature = "aws-lc-rs", not(feature = "openssl")))]
        let signer = Self::AwsLc(
            aws_lc_rs::signature::RsaKeyPair::from_pkcs8(secret.as_bytes())
                .map_err(|_| InvalidPrivateKey)?,
        );
        #[cfg(not(any(feature = "openssl", feature = "aws-lc-rs")))]
        let signer = Self::RustCrypto(Box::new(rsa::pkcs1v15::SigningKey::new(key)));
        Ok(signer)
    }

    pub(super) fn sign(
        &self,
        certificate: &Certificate,
        tra: &[u8],
        now: SystemTime,
    ) -> Result<Vec<u8>, AuthError> {
        signed_data(self, certificate, tra, now).map_err(|_| AuthError::Signing)
    }

    fn sign_attributes(&self, attrs: &[u8]) -> Result<Vec<u8>, AuthError> {
        match self {
            #[cfg(any(test, not(any(feature = "openssl", feature = "aws-lc-rs"))))]
            Self::RustCrypto(key) => {
                use rsa::signature::{SignatureEncoding, Signer as _};
                key.try_sign(attrs)
                    .map(|signature| signature.to_vec())
                    .map_err(|_| AuthError::Signing)
            }
            #[cfg(feature = "openssl")]
            Self::OpenSsl(key) => {
                use openssl::{hash::MessageDigest, rsa::Padding, sign::Signer};
                let mut signer =
                    Signer::new(MessageDigest::sha256(), key).map_err(|_| AuthError::Signing)?;
                signer
                    .set_rsa_padding(Padding::PKCS1)
                    .and_then(|()| signer.sign_oneshot_to_vec(attrs))
                    .map_err(|_| AuthError::Signing)
            }
            #[cfg(all(feature = "aws-lc-rs", any(test, not(feature = "openssl"))))]
            Self::AwsLc(key) => {
                use aws_lc_rs::{rand::SystemRandom, signature::RSA_PKCS1_SHA256};
                let mut signature = vec![0; key.public_modulus_len()];
                key.sign(
                    &RSA_PKCS1_SHA256,
                    &SystemRandom::new(),
                    attrs,
                    &mut signature,
                )
                .map_err(|_| AuthError::Signing)?;
                Ok(signature)
            }
        }
    }
}

fn parse_key(pem: &[u8], passphrase: Option<&[u8]>) -> Result<PrivateKey, AuthError> {
    let text = str::from_utf8(pem).map_err(|_| InvalidPrivateKey)?;
    let (label, secret) = SecretDocument::from_pem(text).map_err(|_| InvalidPrivateKey)?;
    // Match the caller's mode before doing any decryption. Never retry as plaintext.
    let pkcs8 = match (label, passphrase) {
        ("RSA PRIVATE KEY", None) => {
            return PrivateKey::from_pkcs1_der(secret.as_bytes()).map_err(|_| InvalidPrivateKey);
        }
        ("PRIVATE KEY", None) => secret,
        ("ENCRYPTED PRIVATE KEY", Some(password)) => {
            let encrypted = EncryptedPrivateKeyInfoRef::from_der(secret.as_bytes())
                .map_err(|_| InvalidPrivateKey)?;
            let params = encrypted
                .encryption_algorithm
                .pbes2()
                .ok_or(InvalidPrivateKey)?;
            if !within_budget(&params.kdf) {
                return Err(InvalidPrivateKey);
            }
            encrypted.decrypt(password).map_err(|_| InvalidPrivateKey)?
        }
        _ => return Err(InvalidPrivateKey),
    };
    let info = PrivateKeyInfoRef::from_der(pkcs8.as_bytes()).map_err(|_| InvalidPrivateKey)?;
    // An RSASSA-PSS restricted key must not be used to sign PKCS#1 v1.5.
    if info.algorithm.oid != pkcs1::ALGORITHM_OID {
        return Err(AuthError::UnsupportedKey);
    }
    PrivateKey::try_from(info).map_err(|_| InvalidPrivateKey)
}

// These are loader work limits, not parameters for creating encrypted keys.
fn within_budget(kdf: &Kdf) -> bool {
    const MAX_ITERATIONS: u32 = 10_000_000;
    const MAX_SCRYPT_WORK: u64 = 256 * 1024 * 1024;
    // RFC 7914 §4–6. Each of p invocations processes N blocks of 128*r bytes.
    const SCRYPT_BLOCK_BYTES: u64 = 128;
    match kdf {
        Kdf::Pbkdf2(params) => (1..=MAX_ITERATIONS).contains(&params.iteration_count),
        Kdf::Scrypt(params) => {
            let work = params
                .cost_parameter
                .saturating_mul(SCRYPT_BLOCK_BYTES)
                .saturating_mul(params.block_size.into())
                .saturating_mul(params.parallelization.into());
            (1..=MAX_SCRYPT_WORK).contains(&work)
        }
        _ => false,
    }
}

fn attribute(oid: ObjectIdentifier, value: Any) -> der::Result<Attribute> {
    Ok(Attribute {
        oid,
        values: SetOfVec::try_from(vec![value])?,
    })
}

// RFC 5652 §5.3–5.5. Sign the DER SET OF attributes (universal tag).
// The CMS encoder supplies the implicit [0] tag only in the final SignerInfo.
fn signed_data(
    key: &Signer,
    leaf: &Certificate,
    tra: &[u8],
    now: SystemTime,
) -> der::Result<Vec<u8>> {
    let digest = AlgorithmIdentifierOwned {
        oid: Sha256::OID,
        parameters: None,
    };
    let attrs = SetOfVec::try_from(vec![
        attribute(
            rfc5911::ID_CONTENT_TYPE,
            Any::encode_from(&rfc5911::ID_DATA)?,
        )?,
        attribute(
            rfc5911::ID_MESSAGE_DIGEST,
            Any::encode_from(&OctetStringRef::new(&Sha256::digest(tra))?)?,
        )?,
        attribute(
            rfc5911::ID_SIGNING_TIME,
            Any::encode_from(&Time::try_from(now)?)?,
        )?,
    ])?;
    let signature = key
        .sign_attributes(&attrs.to_der()?)
        .map_err(|_| der::ErrorKind::Failed)?;
    let tbs = leaf.tbs_certificate();
    let signer = SignerInfo {
        version: CmsVersion::V1,
        sid: SignerIdentifier::IssuerAndSerialNumber(IssuerAndSerialNumber {
            issuer: tbs.issuer().clone(),
            serial_number: tbs.serial_number().clone(),
        }),
        digest_alg: digest.clone(),
        signed_attrs: Some(attrs),
        signature_algorithm: AlgorithmIdentifierOwned {
            oid: pkcs1::ALGORITHM_OID,
            parameters: Some(Any::null()),
        },
        signature: OctetString::new(signature)?,
        unsigned_attrs: None,
    };
    let signed = SignedData {
        version: CmsVersion::V1,
        digest_algorithms: SetOfVec::try_from(vec![digest])?,
        encap_content_info: EncapsulatedContentInfo {
            econtent_type: rfc5911::ID_DATA,
            econtent: Some(Any::encode_from(&OctetStringRef::new(tra)?)?),
        },
        certificates: Some(CertificateSet::try_from(vec![
            CertificateChoices::Certificate(leaf.clone()),
        ])?),
        crls: None,
        signer_infos: SignerInfos::try_from(vec![signer])?,
    };
    ContentInfo {
        content_type: rfc5911::ID_SIGNED_DATA,
        content: Any::encode_from(&signed)?,
    }
    .to_der()
}

#[cfg(test)]
#[test]
fn rejects_out_of_budget_kdfs_before_decryption() {
    use pkcs8::pkcs5::pbes2::{Pbkdf2Params, Salt, ScryptParams};

    let mut pbkdf2 = Pbkdf2Params::hmac_sha256(600_000, &[0; 16]).unwrap();
    assert!(within_budget(&Kdf::Pbkdf2(pbkdf2)));
    pbkdf2.iteration_count = 10_000_001;
    assert!(!within_budget(&Kdf::Pbkdf2(pbkdf2)));
    let mut scrypt = ScryptParams {
        salt: Salt::new([0; 16]).unwrap(),
        cost_parameter: 1 << 14,
        block_size: 8,
        parallelization: 1,
        key_length: None,
    };
    assert!(within_budget(&Kdf::Scrypt(scrypt)));
    scrypt.parallelization = u16::MAX;
    assert!(!within_budget(&Kdf::Scrypt(scrypt)));
    scrypt.cost_parameter = u64::MAX;
    assert!(!within_budget(&Kdf::Scrypt(scrypt)));
}
