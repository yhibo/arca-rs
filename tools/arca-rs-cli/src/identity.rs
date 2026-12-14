//! Local preflight. No certificate issuance, portal operations or WSAA login.
use std::{
    io::{self, IsTerminal},
    time::SystemTime,
};

use arca_rs::{Credentials, Cuit, Environment};
#[cfg(feature = "openssl")]
use openssl::{nid::Nid, pkcs12::Pkcs12, pkey::Id};
use zeroize::Zeroizing;

mod keys;
#[cfg(feature = "openssl")]
mod trust;
use super::{Failure, Result, bounded, file};
pub(super) use keys::{csr, generate_key};
#[cfg(feature = "openssl")]
pub(super) use trust::rotation;

#[cfg(not(feature = "openssl"))]
pub(super) fn rotation(_: &str, _: &str, _: &str, _: &str) -> Result<String> {
    Err(Failure::RequiresOpenSsl)
}

const DAY_SECONDS: u64 = 24 * 60 * 60;
const RENEWAL_DAYS: u64 = 30;
const MIN_RSA_BITS: u32 = 2048;

pub(crate) fn secret() -> Result<Zeroizing<Vec<u8>>> {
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
    #[cfg(not(feature = "openssl"))]
    if matches!(args, ["--trust", ..] | ["pfx", _]) {
        return Err(Failure::RequiresOpenSsl);
    }
    #[cfg(feature = "openssl")]
    let (trust, args) = match args {
        ["--trust", env, roots, rest @ ..] => (Some(trust::Authority::new(env, roots)?), rest),
        _ => (None, args),
    };
    // Without a trust bundle the environment is only an inert label.
    #[cfg(feature = "openssl")]
    let (env, label) = trust
        .as_ref()
        .map_or((Environment::Homologation, None), |t| {
            (t.environment, Some(t.label))
        });
    #[cfg(not(feature = "openssl"))]
    let (env, label) = (Environment::Homologation, None::<&str>);
    let creds = match args {
        [mode @ ("pem" | "encrypted"), cert, key] => {
            let pem = file(cert)?;
            #[cfg(feature = "openssl")]
            if let Some(authority) = &trust {
                authority.verify_pem(&pem)?;
            }
            if *mode == "pem" {
                Credentials::from_pem(env, &pem, &file(key)?)
            } else {
                Credentials::from_encrypted_pem(env, &pem, &file(key)?, &secret()?)
            }
        }
        #[cfg(feature = "openssl")]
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
        "authority_checked":label.is_some(), "environment":label,"service_access_checked":false,"revocation_checked":false});
    Ok(format!("{result}\n"))
}
