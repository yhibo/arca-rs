//! WSAA signing, validation and ticket reuse across clones or cooperating processes.
use std::{
    collections::HashMap,
    fmt,
    future::Future,
    sync::Arc,
    time::{Duration, SystemTime},
};

use base64::{Engine, engine::general_purpose::STANDARD};
use openssl::{
    asn1::{Asn1Time, Asn1TimeRef},
    cms::{CMSOptions, CmsContentInfo},
    error::ErrorStack,
    pkey::{Id, PKey, Private},
    rand,
    x509::X509,
};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use tokio::{sync::Mutex, time::Instant};
use zeroize::Zeroizing;

use crate::{Environment, Error, Http};

mod response;
mod shared;
pub(crate) use shared::Shared;
pub use shared::{
    MAX_RECORD_BYTES, StoreError, StoreFuture, TICKET_KEY_BYTES, TicketScope, TicketStore,
};

#[cfg(test)]
mod tests;
#[cfg(test)]
pub(crate) use shared::TestStore;
#[cfg(test)]
pub(crate) use tests::{test_credentials, test_response};

use crate::http::SOAP;
const NS: &str = "http://wsaa.view.sua.dvadac.desein.afip.gov";
const MIN_RSA_BITS: u32 = 2048;
const SERVICE_NAME_BYTES: std::ops::RangeInclusive<usize> = 3..=32;
const CLOCK_SKEW: time::Duration = time::Duration::minutes(2);
const REQUEST_VALIDITY: time::Duration = time::Duration::minutes(10);
const TRANSIENT_COOLDOWN: Duration = Duration::from_secs(60);
const SANDBOX_DUPLICATE_COOLDOWN: Duration = Duration::from_secs(600);
const PRODUCTION_DUPLICATE_COOLDOWN: Duration = Duration::from_secs(120);

/// A local credential, ticket validation or login scheduling failure.
///
/// A SOAP fault from WSAA is returned separately as [`Error::SoapFault`].
#[non_exhaustive]
#[derive(Debug, Copy, Clone, Eq, PartialEq, thiserror::Error)]
pub enum AuthError {
    /// The certificate or its validity interval could not be parsed.
    #[error("expected a PEM X.509 certificate with valid dates")]
    InvalidCertificate,
    /// The private key could not be read or decrypted.
    #[error("check the PEM private key and its passphrase")]
    InvalidPrivateKey,
    /// WSASS requires RSA keys with at least 2048 bits.
    #[error("use an RSA key with at least 2048 bits")]
    UnsupportedKey,
    /// The certificate and key belong to different key pairs.
    #[error("private key does not match the certificate")]
    KeyMismatch,
    /// The certificate's validity window has not opened.
    #[error("certificate is not yet valid, check the system clock")]
    NotYetValid,
    /// A new certificate is required.
    #[error("certificate expired, check the system clock or renew the certificate")]
    Expired,
    /// The requested service identifier violates the TRA constraints.
    #[error("invalid WSAA service identifier")]
    InvalidService,
    /// The local cryptographic provider failed to construct the CMS message.
    #[error("could not sign the WSAA request")]
    Signing,
    /// The WSAA reply lacked a unique, well-formed ticket and credentials.
    #[error("invalid WSAA ticket response")]
    InvalidResponse,
    /// The response is expired, implausibly far in the future or inconsistent.
    #[error("invalid ticket generation or expiration time, check the system clock")]
    InvalidTicketTime,
    /// Automatic authentication is temporarily suppressed after a failed attempt.
    #[error("WSAA login temporarily suspended, wait at least {retry_after:?}")]
    CoolingDown {
        /// Remaining minimum wait before asking WSAA again.
        retry_after: Duration,
    },
    /// A previous non-transient fault requires configuration repair. With a
    /// shared store, review the durable block before resetting the row.
    #[error("correct the previous WSAA fault and reset the affected ticket state")]
    Blocked,
    /// An opt-in shared store rejected the operation or could not complete it.
    #[error(transparent)]
    Store(#[from] StoreError),
    /// The runtime interrupted an authentication task.
    #[error("authentication task interrupted")]
    Interrupted,
}

/// A locally validated signing identity bound to one environment.
///
/// Supply the leaf certificate first. Local validation checks the key type, pairing
/// and dates. WSAA checks the issuing authority, environment and permissions.
/// Keep the source buffers private and erase them after construction.
pub struct Credentials {
    environment: Environment,
    certificate: X509,
    key: PKey<Private>,
    not_before: SystemTime,
    expires_at: SystemTime,
}

impl fmt::Debug for Credentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Credentials")
            .field("environment", &self.environment)
            .finish_non_exhaustive()
    }
}

impl Credentials {
    /// Loads a PEM X.509 certificate and its unencrypted RSA private key.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError`] for invalid, expired, unsupported or mismatched material.
    /// Encrypted keys require [`Self::from_encrypted_pem`]. No terminal prompts are used.
    pub fn from_pem(
        environment: Environment,
        certificate: &[u8],
        key: &[u8],
    ) -> Result<Self, AuthError> {
        Self::load(environment, certificate, key, None)
    }

    /// Loads an encrypted PEM private key using a nonempty in-memory passphrase.
    ///
    /// # Errors
    ///
    /// In addition to [`Self::from_pem`] checks, an unencrypted key or an empty
    /// or incorrect passphrase yields [`AuthError::InvalidPrivateKey`].
    pub fn from_encrypted_pem(
        environment: Environment,
        certificate: &[u8],
        key: &[u8],
        passphrase: &[u8],
    ) -> Result<Self, AuthError> {
        if passphrase.is_empty() {
            return Err(AuthError::InvalidPrivateKey);
        }
        Self::load(environment, certificate, key, Some(passphrase))
    }

    fn load(
        environment: Environment,
        certificate: &[u8],
        key: &[u8],
        mut passphrase: Option<&[u8]>,
    ) -> Result<Self, AuthError> {
        // OpenSSL's memory BIO uses a signed int for the input length.
        if certificate.len() > i32::MAX as usize {
            return Err(AuthError::InvalidCertificate);
        }
        if key.len() > i32::MAX as usize {
            return Err(AuthError::InvalidPrivateKey);
        }
        let certificate = X509::from_pem(certificate).map_err(|_| AuthError::InvalidCertificate)?;
        // The default OpenSSL callback may prompt on stdin. Refuse to prompt,
        // truncate long passphrases or turn arbitrary input into a C string.
        let key = PKey::private_key_from_pem_callback(key, |dst| {
            let secret = passphrase.take().ok_or_else(ErrorStack::get)?;
            dst.get_mut(..secret.len())
                .ok_or_else(ErrorStack::get)?
                .copy_from_slice(secret);
            Ok(secret.len())
        })
        .map_err(|_| AuthError::InvalidPrivateKey)?;
        // OpenSSL skips the callback for plaintext keys. An unused passphrase
        // therefore signals a mode mismatch without a second PEM parse.
        if passphrase.is_some() {
            return Err(AuthError::InvalidPrivateKey);
        }
        if key.id() != Id::RSA || key.bits() < MIN_RSA_BITS {
            return Err(AuthError::UnsupportedKey);
        }
        let public = certificate
            .public_key()
            .map_err(|_| AuthError::InvalidCertificate)?;
        if !key.public_eq(&public) {
            return Err(AuthError::KeyMismatch);
        }
        let credentials = Self {
            environment,
            not_before: system_time(certificate.not_before())?,
            expires_at: system_time(certificate.not_after())?,
            certificate,
            key,
        };
        credentials.validate_time(SystemTime::now())?;
        Ok(credentials)
    }

    fn validate_time(&self, now: SystemTime) -> Result<(), AuthError> {
        if now < self.not_before {
            Err(AuthError::NotYetValid)
        } else if now >= self.expires_at {
            Err(AuthError::Expired)
        } else {
            Ok(())
        }
    }

    /// Returns the environment selected when the credentials were loaded.
    #[must_use]
    pub fn environment(&self) -> Environment {
        self.environment
    }

    /// Returns the certificate's expiration instant for renewal monitoring.
    #[must_use]
    pub fn expires_at(&self) -> SystemTime {
        self.expires_at
    }

    fn envelope(&self, service: &str) -> Result<Zeroizing<String>, AuthError> {
        let now = SystemTime::now();
        self.validate_time(now)?;
        let tra = ticket_request(service, now.into())?;
        // Attached SignedData includes both the original XML bytes and certificate.
        let cms = CmsContentInfo::sign(
            Some(&self.certificate),
            Some(&self.key),
            None,
            Some(tra.as_bytes()),
            CMSOptions::BINARY | CMSOptions::NOSMIMECAP,
        )
        .and_then(|cms| cms.to_der())
        .map_err(|_| AuthError::Signing)?;
        let mut xml = Zeroizing::new(format!(
            r#"<s:Envelope xmlns:s="{SOAP}"><s:Body><loginCms xmlns="{NS}"><in0>"#
        ));
        let closing = "</in0></loginCms></s:Body></s:Envelope>";
        let encoded_len = base64::encoded_len(cms.len(), true).ok_or(AuthError::Signing)?;
        xml.reserve(encoded_len + closing.len());
        STANDARD.encode_string(Zeroizing::new(cms).as_slice(), &mut xml);
        xml.push_str(closing);
        Ok(xml)
    }
}

fn system_time(value: &Asn1TimeRef) -> Result<SystemTime, AuthError> {
    let delta = Asn1Time::from_unix(0)
        .and_then(|epoch| epoch.diff(value))
        .map_err(|_| AuthError::InvalidCertificate)?;
    let secs = time::Duration::days(i64::from(delta.days)).whole_seconds() + i64::from(delta.secs);
    let duration = Duration::from_secs(secs.unsigned_abs());
    if secs < 0 {
        SystemTime::UNIX_EPOCH.checked_sub(duration)
    } else {
        SystemTime::UNIX_EPOCH.checked_add(duration)
    }
    .ok_or(AuthError::InvalidCertificate)
}

fn ticket_request(service: &str, now: OffsetDateTime) -> Result<String, AuthError> {
    if !SERVICE_NAME_BYTES.contains(&service.len())
        || !service.as_bytes()[0].is_ascii_alphabetic()
        || !service
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
    {
        return Err(AuthError::InvalidService);
    }
    let mut bytes = [0; size_of::<u32>()];
    rand::rand_bytes(&mut bytes).map_err(|_| AuthError::Signing)?;
    let id = u32::from_be_bytes(bytes);
    // The TRA covers the exchange only. WSAA sets the actual ticket lifetime.
    let generated = (now - CLOCK_SKEW)
        .format(&Rfc3339)
        .map_err(|_| AuthError::Signing)?;
    let expires = (now + REQUEST_VALIDITY)
        .format(&Rfc3339)
        .map_err(|_| AuthError::Signing)?;
    Ok(format!(
        "<loginTicketRequest version=\"1.0\"><header><uniqueId>{id}</uniqueId>\
         <generationTime>{generated}</generationTime><expirationTime>{expires}</expirationTime>\
         </header><service>{service}</service></loginTicketRequest>"
    ))
}

pub(crate) struct Ticket {
    token: Zeroizing<String>,
    sign: Zeroizing<String>,
    expires_at: OffsetDateTime,
    deadline: Instant,
}

impl Ticket {
    pub(crate) fn token(&self) -> &str {
        &self.token
    }

    pub(crate) fn sign(&self) -> &str {
        &self.sign
    }

    fn valid(&self) -> bool {
        OffsetDateTime::now_utc() < self.expires_at && Instant::now() < self.deadline
    }
}

impl fmt::Debug for Ticket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Ticket([redacted])")
    }
}

#[derive(Default)]
enum State {
    #[default]
    Empty,
    Ready(Arc<Ticket>),
    CoolingDown(Instant),
    Blocked,
}

/// Where the current call obtained a usable WSAA ticket after authorization.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TicketSource {
    /// The client or one of its clones held a valid in-memory ticket.
    Memory,
    /// Another client had already persisted a valid ticket.
    Shared,
    /// This call completed a WSAA login.
    Login,
}

// One cache per immutable client identity. Service names come from the SDK
// catalog, so callers cannot fill the map with unbounded keys.
pub(crate) struct Auth {
    credentials: Arc<Credentials>,
    binding: Option<shared::Binding>,
    slots: Mutex<HashMap<&'static str, Arc<Mutex<State>>>>,
}

impl Auth {
    pub(crate) fn new(credentials: Credentials) -> Self {
        Self {
            credentials: Arc::new(credentials),
            binding: None,
            slots: Mutex::default(),
        }
    }

    pub(crate) fn with_shared(
        mut self,
        shared: Shared,
        represented: &crate::Cuit,
    ) -> Result<Self, Error> {
        self.binding = Some(shared::Binding::new(
            shared,
            represented,
            &self.credentials,
        )?);
        Ok(self)
    }

    pub(crate) async fn ticket(
        &self,
        service: &'static str,
        http: &Http,
    ) -> Result<(Arc<Ticket>, TicketSource), Error> {
        self.resolve_ticket(service, || {
            let credentials = Arc::clone(&self.credentials);
            let http = http.clone();
            async move {
                let endpoint = match credentials.environment {
                    Environment::Homologation => {
                        "https://wsaahomo.afip.gov.ar/ws/services/LoginCms"
                    }
                    Environment::Production => "https://wsaa.afip.gov.ar/ws/services/LoginCms",
                };
                let request = tokio::task::spawn_blocking(move || credentials.envelope(service))
                    .await
                    .map_err(|_| AuthError::Interrupted)??;
                let xml = http.post(endpoint, "", request).await?;
                response::parse(&xml, OffsetDateTime::now_utc())
            }
        })
        .await
    }

    #[cfg(test)]
    async fn cached<F>(
        &self,
        service: &'static str,
        login: impl FnOnce() -> F,
    ) -> Result<Arc<Ticket>, Error>
    where
        F: Future<Output = Result<Ticket, Error>> + Send + 'static,
    {
        self.resolve_ticket(service, login)
            .await
            .map(|(ticket, _)| ticket)
    }

    async fn resolve_ticket<F>(
        &self,
        service: &'static str,
        login: impl FnOnce() -> F,
    ) -> Result<(Arc<Ticket>, TicketSource), Error>
    where
        F: Future<Output = Result<Ticket, Error>> + Send + 'static,
    {
        let slot = self.slots.lock().await.entry(service).or_default().clone();
        let mut state = slot.lock_owned().await;
        self.credentials.validate_time(SystemTime::now())?;
        let environment = self.credentials.environment;
        let shared = match &self.binding {
            Some(binding) => Some(binding.authorized(environment, service).await?),
            None => None,
        };
        match &*state {
            State::Ready(ticket) if ticket.valid() => {
                return Ok((Arc::clone(ticket), TicketSource::Memory));
            }
            State::CoolingDown(until) if Instant::now() < *until => {
                return Err(AuthError::CoolingDown {
                    retry_after: until.saturating_duration_since(Instant::now()),
                }
                .into());
            }
            State::Blocked => return Err(AuthError::Blocked.into()),
            _ => {}
        }

        // Losing the first caller must not abandon an issued ticket or race
        // another login. Only this service's lock moves into the bounded task.
        let pending = login();
        let credentials = shared.as_ref().map(|_| Arc::clone(&self.credentials));
        tokio::spawn(async move {
            let result = match shared {
                None => pending.await.map(|ticket| (ticket, TicketSource::Login)),
                Some((store, scope)) => {
                    // Database contention or login can outlive the original grant.
                    // A successful login remains durable even if access was revoked.
                    let (ticket, source) = store.resolve_with_source(&scope, pending).await?;
                    store.authorize(&scope).await?;
                    if !ticket.valid() {
                        return Err(AuthError::InvalidTicketTime.into());
                    }
                    Ok((ticket, source))
                }
            }
            .map(|(ticket, source)| (Arc::new(ticket), source));
            if let Some(credentials) = credentials {
                credentials.validate_time(SystemTime::now())?;
            }
            *state = match &result {
                Ok((ticket, _)) => State::Ready(Arc::clone(ticket)),
                Err(error) => after_error(error, environment),
            };
            result
        })
        .await
        .map_err(|_| AuthError::Interrupted)?
    }
}

fn after_error(error: &Error, environment: Environment) -> State {
    match failure_delay(error, environment) {
        Some(delay) => State::CoolingDown(Instant::now() + delay),
        None => State::Blocked,
    }
}

fn failure_delay(error: &Error, environment: Environment) -> Option<Duration> {
    // WSAA 1.2.2 p. 8 and developer manual §10.6. There is no automatic replay.
    Some(match error {
        Error::SoapFault(fault) => match fault.code() {
            "coe.alreadyAuthenticated" => match environment {
                Environment::Homologation => SANDBOX_DUPLICATE_COOLDOWN,
                Environment::Production => PRODUCTION_DUPLICATE_COOLDOWN,
            },
            code if code.starts_with("wsaa.") || code == "wsn.unavailable" => TRANSIENT_COOLDOWN,
            _ => return None,
        },
        _ => TRANSIENT_COOLDOWN,
    })
}
