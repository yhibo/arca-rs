//! Opt-in coordination across independently constructed clients.
//!
//! The row follows WSAA's signer and audience, not the business request's CUIT.
//! Every use remains conditional on a separate representation check.
use std::{fmt, future::Future, pin::Pin, sync::Arc, time::Duration};

use openssl::hash::MessageDigest;
use time::OffsetDateTime;
use zeroize::Zeroizing;

use super::{AuthError, Credentials, Ticket, TicketSource, failure_delay};
use crate::{Cuit, Environment, Error};

mod record;
use record::Record;

#[cfg(all(test, unix))]
mod process_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
use super::response;
#[cfg(test)]
pub(crate) use tests::TestStore;

/// Length in bytes of a dedicated AES-256 ticket encryption key.
pub const TICKET_KEY_BYTES: usize = 32;

// Bound contention independently of the database's own operation deadlines.
// An abandoned reservation requires investigation, never automatic takeover.
const POLL_INTERVAL: Duration = Duration::from_millis(50);
const MAX_POLLS: usize = 20;

/// Context for a ticket operation. Check the represented identity on every use.
/// Use only [`Self::storage_key`] for the shared row, including across branches.
pub struct TicketScope {
    environment: Environment,
    service: &'static str,
    certificate: [u8; 32],
    represented: Cuit,
}

impl TicketScope {
    /// Environment of both authentication and the business service.
    pub fn environment(&self) -> Environment {
        self.environment
    }

    /// Logical WSAA service, which can differ from the SDK module name.
    pub fn service(&self) -> &'static str {
        self.service
    }

    /// SHA-256 digest of the signing leaf certificate in DER format. Keep private.
    pub fn certificate_sha256(&self) -> &[u8; 32] {
        &self.certificate
    }

    /// CUIT requiring permission for this signer, environment and service.
    pub fn represented_cuit(&self) -> &Cuit {
        &self.represented
    }

    /// Opaque, stable row identifier for the signing certificate, environment
    /// and service. Distinct representations of this signer must coordinate.
    pub fn storage_key(&self) -> [u8; 32] {
        let mut hash = openssl::sha::Sha256::new();
        hash.update(b"arca-rs/wsaa/");
        hash.update(match self.environment {
            Environment::Homologation => b"homologation/",
            Environment::Production => b"production/",
        });
        hash.update(&self.certificate);
        hash.update(self.service.as_bytes());
        hash.finish()
    }
}

impl fmt::Debug for TicketScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TicketScope([redacted])")
    }
}

/// Storage failures intentionally carry no backend messages or record contents.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum StoreError {
    /// The represented CUIT is not authorized for this scope.
    #[error("WSAA representation denied")]
    Denied,
    /// The store could not complete the operation within its deadline.
    #[error("WSAA ticket store unavailable")]
    Unavailable,
    /// Authentication, version, key or record validation failed. Do not delete the row.
    #[error("invalid protected WSAA record")]
    InvalidRecord,
    /// Another worker reserved a login. Review abandoned attempts before recovery.
    #[error("WSAA login pending, check the shared reservation")]
    Pending,
    /// A reservation changed during an exchange. The result cannot be used.
    #[error("WSAA reservation changed during login")]
    Conflict,
}

impl From<StoreError> for Error {
    fn from(error: StoreError) -> Self {
        AuthError::Store(error).into()
    }
}

/// A bounded asynchronous backend operation. Map diagnostics locally to [`StoreError`].
pub type StoreFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, StoreError>> + Send + 'a>>;

/// Durable storage for opaque, authenticated records. No plaintext tickets cross this API.
///
/// Enforce deadlines and use one authoritative, strongly consistent store. Never
/// evict, roll back or log records. Return an error if the store is unavailable.
/// Compare and publish in one short transaction, committed **before** returning.
/// The SDK holds no database transaction open during a network exchange.
///
/// See [`crate::ClientBuilder::shared_tickets`] for configuration.
pub trait TicketStore: Send + Sync + 'static {
    /// Verify the current application's authority to represent this CUIT under
    /// this certificate, environment and service. Called even on memory hits.
    /// Return [`StoreError::Denied`] unless the complete association is allowed.
    fn authorize<'a>(&'a self, scope: &'a TicketScope) -> StoreFuture<'a, ()>;

    /// Read the exact bytes at [`TicketScope::storage_key`]. Only a genuinely
    /// absent row may return `Ok(None)`. Limit reads to [`MAX_RECORD_BYTES`].
    fn load<'a>(&'a self, scope: &'a TicketScope) -> StoreFuture<'a, Option<Vec<u8>>>;

    /// Insert if absent (`expected == None`) or replace only on an exact byte
    /// match. Return `Ok(false)` on a race. Never simulate this with a separate
    /// read followed by an unconditional write.
    fn compare_exchange<'a>(
        &'a self,
        scope: &'a TicketScope,
        expected: Option<&'a [u8]>,
        replacement: &'a [u8],
    ) -> StoreFuture<'a, bool>;
}

pub use record::MAX_RECORD_BYTES;

pub(crate) struct Shared {
    store: Arc<dyn TicketStore>,
    key: Zeroizing<[u8; TICKET_KEY_BYTES]>,
}

pub(super) struct Binding {
    shared: Arc<Shared>,
    represented: Cuit,
    certificate: [u8; 32],
}

impl Binding {
    pub(super) fn new(
        shared: Shared,
        represented: &Cuit,
        credentials: &Credentials,
    ) -> Result<Self, AuthError> {
        let digest = credentials
            .certificate
            .digest(MessageDigest::sha256())
            .map_err(|_| AuthError::InvalidCertificate)?;
        Ok(Self {
            shared: Arc::new(shared),
            represented: represented.clone(),
            certificate: digest
                .as_ref()
                .try_into()
                .map_err(|_| AuthError::InvalidCertificate)?,
        })
    }

    pub(super) async fn authorized(
        &self,
        environment: Environment,
        service: &'static str,
    ) -> Result<(Arc<Shared>, TicketScope), StoreError> {
        let scope = TicketScope {
            environment,
            service,
            certificate: self.certificate,
            represented: self.represented.clone(),
        };
        self.shared.authorize(&scope).await?;
        Ok((Arc::clone(&self.shared), scope))
    }
}

impl Shared {
    pub(crate) fn new(store: Arc<dyn TicketStore>, key: &[u8; TICKET_KEY_BYTES]) -> Self {
        Self {
            store,
            key: Zeroizing::new(*key),
        }
    }

    pub(super) async fn authorize(&self, scope: &TicketScope) -> Result<(), StoreError> {
        self.store.authorize(scope).await
    }

    #[cfg(test)]
    pub(super) async fn resolve(
        &self,
        scope: &TicketScope,
        login: impl Future<Output = Result<Ticket, Error>>,
    ) -> Result<Ticket, Error> {
        self.resolve_with_source(scope, login)
            .await
            .map(|(ticket, _)| ticket)
    }

    pub(super) async fn resolve_with_source(
        &self,
        scope: &TicketScope,
        login: impl Future<Output = Result<Ticket, Error>>,
    ) -> Result<(Ticket, TicketSource), Error> {
        let key = scope.storage_key();
        for attempt in 0..=MAX_POLLS {
            if attempt != 0 {
                tokio::time::sleep(POLL_INTERVAL).await;
            }
            let prior = self.store.load(scope).await?;
            if let Some(bytes) = &prior {
                match Record::open(bytes, &self.key, &key)? {
                    Record::Ready(ticket) if ticket.valid() => {
                        return Ok((ticket, TicketSource::Shared));
                    }
                    Record::Pending => continue,
                    Record::Blocked => return Err(AuthError::Blocked.into()),
                    Record::Cooldown(until) => {
                        let left = until - OffsetDateTime::now_utc();
                        if left.is_positive() {
                            return Err(AuthError::CoolingDown {
                                retry_after: left.unsigned_abs(),
                            }
                            .into());
                        }
                    }
                    Record::Ready(_) => {}
                }
            }
            let claim = Record::Pending.seal(&self.key, &key)?;
            if self
                .store
                .compare_exchange(scope, prior.as_deref(), &claim)
                .await?
            {
                // Only this durable reservation's owner may ever poll the login.
                let result = login.await;
                let ticket = match result {
                    Ok(ticket) => ticket,
                    Err(error) => {
                        // A lost response may hide a successful login. Leave the
                        // reservation intact for manual recovery in that case.
                        if matches!(
                            error,
                            Error::Connect
                                | Error::SoapFault(_)
                                | Error::Auth(AuthError::Signing | AuthError::InvalidService)
                        ) {
                            let failure = match failure_delay(&error, scope.environment) {
                                Some(delay) => Record::Cooldown(OffsetDateTime::now_utc() + delay),
                                None => Record::Blocked,
                            };
                            self.publish(scope, &claim, &failure).await?;
                        }
                        return Err(error);
                    }
                };
                self.publish(scope, &claim, &Record::Ready(&ticket)).await?;
                return Ok((ticket, TicketSource::Login));
            }
        }
        Err(StoreError::Pending.into())
    }

    async fn publish(
        &self,
        scope: &TicketScope,
        claim: &[u8],
        record: &Record<&Ticket>,
    ) -> Result<(), StoreError> {
        let sealed = record.seal(&self.key, &scope.storage_key())?;
        if !self
            .store
            .compare_exchange(scope, Some(claim), &sealed)
            .await?
        {
            return Err(StoreError::Conflict);
        }
        Ok(())
    }
}
