//! Local preflight. No certificate issuance, portal operations or WSAA login.
use std::{
    io::{self, IsTerminal},
    time::SystemTime,
};

use arca_rs::{Credentials, Cuit, Environment};
use openssl::{
    hash::MessageDigest,
    nid::Nid,
    pkcs12::Pkcs12,
    pkey::{Id, PKey},
    x509::{X509Name, X509Req},
};
use serde::Deserialize;
use zeroize::Zeroizing;

mod trust;
use super::{Failure, Result, bounded, file};
pub(super) use trust::rotation;

const DAY_SECONDS: u64 = 24 * 60 * 60;
const RENEWAL_DAYS: u64 = 30;
const MIN_RSA_BITS: u32 = 2048;

fn secret() -> Result<Zeroizing<Vec<u8>>> {
    if io::stdin().is_terminal() {
        return Err(Failure::Secret);
    }
    let mut bytes = bounded(io::stdin().lock(), 4096)?;
    if bytes.last() == Some(&b'\n') {
        bytes.pop();
        if bytes.last() == Some(&b'\r') {
            bytes.pop();
        }
    }
    if bytes.is_empty() || bytes.iter().any(|b| matches!(b, 0 | b'\n' | b'\r')) {
        return Err(Failure::Secret);
    }
    Ok(bytes)
}

pub(super) fn doctor(args: &[&str]) -> Result<String> {
    let (trust, args) = match args {
        ["--trust", env, roots, rest @ ..] => (Some(trust::Authority::new(env, roots)?), rest),
        _ => (None, args),
    };
    // Without a trust bundle the environment is only an inert label.
    let env = trust
        .as_ref()
        .map_or(Environment::Homologation, |t| t.environment);
    let creds = match args {
        [mode @ ("pem" | "encrypted"), cert, key] => {
            let pem = file(cert)?;
            if let Some(authority) = &trust {
                authority.verify_pem(&pem)?;
            }
            if *mode == "pem" {
                Credentials::from_pem(env, &pem, &file(key)?)
            } else {
                Credentials::from_encrypted_pem(env, &pem, &file(key)?, &secret()?)
            }
        }
        ["pfx", path] => {
            let pass = secret()?;
            let pass = std::str::from_utf8(&pass).map_err(|_| Failure::Secret)?;
            let parts = Pkcs12::from_der(&file(path)?)
                .and_then(|p| p.parse2(pass))
                .map_err(|_| Failure::Material)?;
            let cert = parts.cert.ok_or(Failure::Material)?;
            if let Some(authority) = &trust {
                let chain = parts
                    .ca
                    .unwrap_or(openssl::stack::Stack::new().map_err(|_| Failure::Material)?);
                authority.verify(&cert, &chain)?;
            }
            let pem = cert.to_pem().map_err(|_| Failure::Material)?;
            let key = Zeroizing::new(
                parts
                    .pkey
                    .ok_or(Failure::Material)?
                    .private_key_to_pem_pkcs8()
                    .map_err(|_| Failure::Material)?,
            );
            Credentials::from_pem(env, &pem, &key)
        }
        _ => return Err(Failure::Usage),
    }
    .map_err(|_| Failure::Material)?;
    let remaining = creds
        .expires_at()
        .duration_since(SystemTime::now())
        .map_err(|_| Failure::Material)?;
    let days = remaining.as_secs() / DAY_SECONDS;
    let result = serde_json::json!({"pair_valid":true,"whole_days_left":days,
        "within_30_days":remaining.as_secs()<=RENEWAL_DAYS*DAY_SECONDS,
        "authority_checked":trust.is_some(), "environment":trust.as_ref().map(|t|t.label),"service_access_checked":false,"revocation_checked":false});
    Ok(format!("{result}\n"))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Subject {
    organization: String,
    common_name: String,
    cuit: String,
}

/// Build the ARCA WSASS subject from structured fields, without interpreting
/// delimiters as distinguished-name syntax. Never print the input on failure.
pub(super) fn csr(subject: &str, key: &str) -> Result<Vec<u8>> {
    let subject: Subject = serde_json::from_slice(&file(subject)?).map_err(|_| Failure::Subject)?;
    let cuit: Cuit = subject.cuit.parse().map_err(|_| Failure::Subject)?;
    for field in [&subject.organization, &subject.common_name] {
        if field.trim().is_empty() || field.len() > 64 || field.chars().any(char::is_control) {
            return Err(Failure::Subject);
        }
    }
    let pass = secret()?;
    let mut used = false;
    let key = PKey::private_key_from_pem_callback(&file(key)?, |dst| {
        if used || pass.len() > dst.len() {
            return Err(openssl::error::ErrorStack::get());
        }
        used = true;
        dst[..pass.len()].copy_from_slice(&pass);
        Ok(pass.len())
    })
    .map_err(|_| Failure::Material)?;
    if !used || key.id() != Id::RSA || key.bits() < MIN_RSA_BITS {
        return Err(Failure::Material);
    }
    let mut name = X509Name::builder().map_err(|_| Failure::Material)?;
    for (field, value) in [
        (Nid::COUNTRYNAME, "AR"),
        (Nid::ORGANIZATIONNAME, subject.organization.as_str()),
        (Nid::COMMONNAME, subject.common_name.as_str()),
        (Nid::SERIALNUMBER, &format!("CUIT {}", cuit.as_str())),
    ] {
        name.append_entry_by_nid(field, value)
            .map_err(|_| Failure::Subject)?;
    }
    let mut req = X509Req::builder().map_err(|_| Failure::Material)?;
    // RFC 2986 section 4.1 defines the PKCS#10 v1 version integer as zero.
    req.set_version(0).map_err(|_| Failure::Material)?;
    req.set_subject_name(&name.build())
        .map_err(|_| Failure::Subject)?;
    req.set_pubkey(&key).map_err(|_| Failure::Material)?;
    req.sign(&key, MessageDigest::sha256())
        .map_err(|_| Failure::Material)?;
    let req = req.build();
    if !req.verify(&key).map_err(|_| Failure::Material)? {
        return Err(Failure::Material);
    }
    req.to_pem().map_err(|_| Failure::Material)
}
