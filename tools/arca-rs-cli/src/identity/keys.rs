//! Offline RSA key generation and PKCS#10 signing.
use pkcs8::{
    EncodePrivateKey, EncryptedPrivateKeyInfoRef, PrivateKeyInfoRef,
    der::{
        self, Any, Decode, Encode, EncodePem, SecretDocument, Tag, oid::db::rfc4519,
        pem::LineEnding::LF,
    },
    pkcs5::pbes2::{Kdf, Parameters},
};
use rsa::{
    PrivateKey,
    pkcs1v15::SigningKey,
    signature::{Keypair, Signer, Verifier},
    traits::PublicKeyParts,
};
use serde::Deserialize;
use sha2::Sha256;
use x509_cert::{
    attr::AttributeTypeAndValue,
    name::{Name, RdnSequence, RelativeDistinguishedName},
    request::{CertReq, CertReqInfo, Version},
    spki::{
        DynSignatureAlgorithmIdentifier, SignatureBitStringEncoding, SubjectPublicKeyInfoOwned,
    },
};
use zeroize::Zeroizing;

use super::{Cuit, Failure, Failure::Material, MIN_RSA_BITS, Result, file, secret};

const ENCRYPTED_LABEL: &str = "ENCRYPTED PRIVATE KEY";

/// Return only a PKCS#8 encrypted PEM. No plaintext private key crosses this boundary.
pub(crate) fn generate_key() -> Result<Zeroizing<Vec<u8>>> {
    // PBKDF2-HMAC-SHA256 work factor from the OWASP Password Storage Cheat Sheet.
    const ITERATIONS: u32 = 600_000;
    const SALT_BYTES: usize = 16;
    const AES_BLOCK_BYTES: usize = 16;
    let password = secret()?;
    let mut salt = [0; SALT_BYTES];
    let mut iv = [0; AES_BLOCK_BYTES];
    getrandom::fill(&mut salt).map_err(|_| Material)?;
    getrandom::fill(&mut iv).map_err(|_| Material)?;
    let params = Parameters::generate_pbkdf2_sha256_aes256cbc(ITERATIONS, &salt, iv)
        .map_err(|_| Material)?;
    let key =
        PrivateKey::new(&mut getrandom::SysRng, MIN_RSA_BITS as usize).map_err(|_| Material)?;
    let secret = key.to_pkcs8_der().map_err(|_| Material)?;
    let encrypted = PrivateKeyInfoRef::from_der(secret.as_bytes())
        .map_err(|_| Material)?
        .encrypt_with_params(params, password.as_slice())
        .map_err(|_| Material)?;
    let pem = encrypted
        .to_pem(ENCRYPTED_LABEL, LF)
        .map_err(|_| Material)?;
    Ok(Zeroizing::new(pem.as_bytes().to_owned()))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Subject {
    organization: String,
    common_name: String,
    cuit: String,
}

impl Subject {
    fn name(self) -> Result<Name> {
        const MAX_FIELD_BYTES: usize = 64;
        let cuit: Cuit = self.cuit.parse().map_err(|_| Failure::Subject)?;
        for field in [&self.organization, &self.common_name] {
            if field.trim().is_empty()
                || field.len() > MAX_FIELD_BYTES
                || field.chars().any(char::is_control)
            {
                return Err(Failure::Subject);
            }
        }
        self.distinguished_name(cuit).map_err(|_| Failure::Subject)
    }

    // Construct four independent RDNs. Literal punctuation is data, never DN syntax.
    fn distinguished_name(self, cuit: Cuit) -> der::Result<Name> {
        let mut rdns = RdnSequence::default();
        for (oid, tag, value) in [
            (rfc4519::COUNTRY_NAME, Tag::PrintableString, "AR".to_owned()),
            (
                rfc4519::ORGANIZATION_NAME,
                Tag::Utf8String,
                self.organization,
            ),
            (rfc4519::COMMON_NAME, Tag::Utf8String, self.common_name),
            (
                rfc4519::SERIAL_NUMBER,
                Tag::PrintableString,
                format!("CUIT {}", cuit.as_str()),
            ),
        ] {
            let value = Any::new(tag, value.into_bytes())?;
            let field = AttributeTypeAndValue { oid, value };
            rdns.push(RelativeDistinguishedName::try_from(vec![field])?);
        }
        Name::from_der(&rdns.to_der()?)
    }
}

fn signing_key(pem: &[u8], password: &[u8]) -> Result<SigningKey<Sha256>> {
    let text = str::from_utf8(pem).map_err(|_| Material)?;
    let (label, secret) = SecretDocument::from_pem(text).map_err(|_| Material)?;
    if label != ENCRYPTED_LABEL {
        return Err(Material);
    }
    let encrypted =
        EncryptedPrivateKeyInfoRef::from_der(secret.as_bytes()).map_err(|_| Material)?;
    let params = encrypted.encryption_algorithm.pbes2().ok_or(Material)?;
    // Match the SDK's import budget before requesting password-based decryption.
    const MAX_ITERATIONS: u32 = 10_000_000;
    const MAX_SCRYPT_WORK: u64 = 256 * 1024 * 1024;
    const SCRYPT_BLOCK_BYTES: u64 = 128;
    let within_budget = match &params.kdf {
        Kdf::Pbkdf2(p) => (1..=MAX_ITERATIONS).contains(&p.iteration_count),
        Kdf::Scrypt(p) => {
            let work = p
                .cost_parameter
                .saturating_mul(SCRYPT_BLOCK_BYTES)
                .saturating_mul(p.block_size.into())
                .saturating_mul(p.parallelization.into());
            (1..=MAX_SCRYPT_WORK).contains(&work)
        }
        _ => false,
    };
    if !within_budget {
        return Err(Material);
    }
    let der = encrypted.decrypt(password).map_err(|_| Material)?;
    let info = PrivateKeyInfoRef::from_der(der.as_bytes()).map_err(|_| Material)?;
    if info.algorithm.oid != rsa::pkcs1::ALGORITHM_OID {
        return Err(Material);
    }
    let key = PrivateKey::try_from(info).map_err(|_| Material)?;
    if key.n().bit_width() < MIN_RSA_BITS {
        return Err(Material);
    }
    Ok(SigningKey::new(key))
}

/// Produce a minimal PKCS#10 request with no extension or challenge-password attributes.
pub(crate) fn csr(subject: &str, key: &str) -> Result<Vec<u8>> {
    let subject: Subject = serde_json::from_slice(&file(subject)?).map_err(|_| Failure::Subject)?;
    let subject = subject.name()?;
    let signer = signing_key(&file(key)?, &secret()?)?;
    let public = signer.verifying_key();
    let info = CertReqInfo {
        version: Version::V1,
        subject,
        public_key: SubjectPublicKeyInfoOwned::from_key(&public).map_err(|_| Material)?,
        attributes: Default::default(),
    };
    let payload = info.to_der().map_err(|_| Material)?;
    let signature = signer.try_sign(&payload).map_err(|_| Material)?;
    public.verify(&payload, &signature).map_err(|_| Material)?;
    let csr = CertReq {
        info,
        algorithm: signer
            .signature_algorithm_identifier()
            .map_err(|_| Material)?,
        signature: signature.to_bitstring().map_err(|_| Material)?,
    };
    Ok(csr.to_pem(LF).map_err(|_| Material)?.into_bytes())
}
