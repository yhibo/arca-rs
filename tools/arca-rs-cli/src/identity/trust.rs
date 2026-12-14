//! Explicit local anchors only. Bundled intermediates never become trust roots.
use super::{Cuit, Environment, Failure, Id, MIN_RSA_BITS, Nid, Result, file};
use openssl::{
    stack::{Stack, StackRef},
    x509::{
        X509, X509Ref, X509StoreContext,
        store::{X509Store, X509StoreBuilder},
    },
};

pub(super) struct Authority {
    pub(super) environment: Environment,
    pub(super) label: &'static str,
    store: X509Store,
}

fn invalid(_: openssl::error::ErrorStack) -> Failure {
    Failure::Material
}

impl Authority {
    pub(super) fn new(env: &str, roots: &str) -> Result<Self> {
        let (environment, label) = match env {
            "homologation" => (Environment::Homologation, "homologation"),
            "production" => (Environment::Production, "production"),
            _ => return Err(Failure::Usage),
        };
        let mut store = X509StoreBuilder::new().map_err(invalid)?;
        let anchors = X509::stack_from_pem(&file(roots)?).map_err(invalid)?;
        if anchors.is_empty() {
            return Err(Failure::Material);
        }
        for anchor in anchors {
            store.add_cert(anchor).map_err(invalid)?;
        }
        Ok(Self {
            environment,
            label,
            store: store.build(),
        })
    }

    pub(super) fn verify(&self, cert: &X509Ref, chain: &StackRef<X509>) -> Result<()> {
        let mut context = X509StoreContext::new().map_err(invalid)?;
        let valid = context
            .init(&self.store, cert, chain, |ctx| ctx.verify_cert())
            .map_err(invalid)?;
        let public = cert.public_key().map_err(invalid)?;
        if !valid || public.id() != Id::RSA || public.bits() < MIN_RSA_BITS {
            return Err(Failure::Material);
        }
        Ok(())
    }

    pub(super) fn verify_pem(&self, bytes: &[u8]) -> Result<X509> {
        let mut certificates = X509::stack_from_pem(bytes).map_err(invalid)?.into_iter();
        let leaf = certificates.next().ok_or(Failure::Material)?;
        let mut chain = Stack::new().map_err(invalid)?;
        for intermediate in certificates {
            chain.push(intermediate).map_err(invalid)?;
        }
        self.verify(&leaf, &chain)?;
        Ok(leaf)
    }
}

fn holder(cert: &X509Ref) -> Result<Cuit> {
    let mut fields = cert.subject_name().entries_by_nid(Nid::SERIALNUMBER);
    let serial = fields.next().ok_or(Failure::Material)?.data().as_slice();
    if fields.next().is_some() {
        return Err(Failure::Material);
    }
    let value = serial.strip_prefix(b"CUIT ").ok_or(Failure::Material)?;
    std::str::from_utf8(value)
        .map_err(|_| Failure::Material)?
        .parse()
        .map_err(|_| Failure::Material)
}

/// A conservative rollover check for two simultaneously valid certificates.
pub(crate) fn rotation(env: &str, roots: &str, current: &str, next: &str) -> Result<String> {
    let trust = Authority::new(env, roots)?;
    let current = trust.verify_pem(&file(current)?)?;
    let next = trust.verify_pem(&file(next)?)?;
    let old_key = current.public_key().map_err(invalid)?;
    let new_key = next.public_key().map_err(invalid)?;
    if holder(&current)? != holder(&next)?
        || old_key.public_eq(&new_key)
        || next.not_after() <= current.not_after()
    {
        return Err(Failure::Material);
    }
    let summary = serde_json::json!({
        "environment":trust.label,"authority_checked":true,"overlap_now":true,
        "same_holder":true,"new_public_key":true,"later_expiration":true,
        "private_key_checked":false,"revocation_checked":false,
        "service_access_checked":false,"activated":false
    });
    Ok(format!("{summary}\n"))
}
