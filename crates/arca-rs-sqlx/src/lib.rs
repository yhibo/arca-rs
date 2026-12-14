//! SQLx PostgreSQL adapter for shared encrypted WSAA records.
//!
//! The application supplies a PostgreSQL primary pool with a dedicated runtime
//! role. Retain the administrator separately. Use verified TLS over networks,
//! a Tokio runtime with timers and private, immutable identity mappings.
//! Apply the SDK's `0001_wsaa.sql` once under a separate owner.
//!
//! ```
//! use std::{num::NonZeroU32, sync::Arc};
//! use arca_rs::{Cuit, auth::TicketStore};
//! use arca_rs_sqlx::{Representation, SqlxTicketStore};
//! use sqlx::{PgPool, types::Uuid};
//!
//! fn bind(pool: PgPool, principal_id: Uuid, represented_id: Uuid,
//!         cuit: Cuit, generation: NonZeroU32) -> Result<Arc<dyn TicketStore>, arca_rs_sqlx::ConfigError> {
//!     let identity = Representation { principal_id, represented_id, cuit };
//!     Ok(Arc::new(SqlxTicketStore::new(pool, identity, generation)?))
//! }
//! ```
//!
//! This adapter never renews tickets itself. Any lost commit response is an
//! unavailable store, never an invitation to obtain another login.

use arca_rs::{
    Cuit,
    auth::{MAX_RECORD_BYTES, StoreError, StoreFuture, TicketScope, TicketStore},
};
pub use arca_rs_postgres::{MIGRATION, Representation, Uuid};
use sqlx::{
    PgPool, Row,
    postgres::{PgRow, PgSslMode},
};
use std::{fmt, num::NonZeroU32, time::Duration};

// Same transaction policy as the tokio-postgres adapter. Budget includes
// acquisition, row locks and the final acknowledgement from the primary.
const DEADLINE: Duration = Duration::from_secs(5);
const SETTINGS: &str = "
SELECT NOT pg_catalog.pg_is_in_recovery()
       AND current_user = session_user
       AND NOT EXISTS (
           SELECT 1 FROM (VALUES ('arca_wsaa.tickets'), ('arca_wsaa.retired'),
                                ('arca_wsaa.grants'), ('arca_wsaa.scopes')) AS t(name)
           WHERE pg_catalog.has_table_privilege(t.name, 'SELECT,INSERT,UPDATE,DELETE,TRUNCATE')
       )
       AND (pg_catalog.inet_client_addr() IS NULL OR EXISTS (
           SELECT 1 FROM pg_catalog.pg_stat_ssl
           WHERE pid = pg_catalog.pg_backend_pid() AND ssl
       )), pg_catalog.set_config('search_path','pg_catalog, pg_temp',true),
       pg_catalog.set_config('synchronous_commit','on',true),
       pg_catalog.set_config('lock_timeout','1s',true),
       pg_catalog.set_config('statement_timeout','3s',true),
       pg_catalog.set_config('idle_in_transaction_session_timeout','4s',true)";
const ALLOW: &str = "SELECT 1 WHERE arca_wsaa.authorized($1,$2,$3,$4)";
const READ: &str = "SELECT present, payload FROM arca_wsaa.read_ticket($1,$2,$3,$4,$5)";
const CAS: &str = "SELECT * FROM arca_wsaa.compare_exchange($1,$2,$3,$4,$5,$6)";

/// Invalid caller-owned connection configuration. No SQL or connection details are retained.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConfigError {
    /// Network connections require TLS with certificate and host verification.
    UnverifiedTransport,
    /// Both identifiers must be provisioned, non-nil UUIDs.
    MissingIdentity,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::UnverifiedTransport => "use a private Unix socket or verified PostgreSQL TLS",
            Self::MissingIdentity => "missing application identity",
        })
    }
}

impl std::error::Error for ConfigError {}

fn transport(pool: &PgPool) -> Result<(), ConfigError> {
    let options = pool.connect_options();
    match options.get_socket() {
        Some(path) if path.is_absolute() => Ok(()),
        None if matches!(options.get_ssl_mode(), PgSslMode::VerifyFull)
            && !options.get_host().starts_with('/') =>
        {
            Ok(())
        }
        _ => Err(ConfigError::UnverifiedTransport),
    }
}

/// A SQLx PostgreSQL ticket store for one identity and encryption-key generation.
///
/// Clones share the pool. A rejected grant, an absent row and an unavailable
/// primary have different outcomes. No automatic transaction retry is used.
#[derive(Clone)]
pub struct SqlxTicketStore {
    pool: PgPool,
    identity: Representation,
    generation: NonZeroU32,
}

impl fmt::Debug for SqlxTicketStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SqlxTicketStore([redacted])")
    }
}

enum Action<'a> {
    Authorize,
    Read,
    Exchange(Option<&'a [u8]>, &'a [u8]),
}

fn valid(bytes: &[u8]) -> bool {
    (1..=MAX_RECORD_BYTES).contains(&bytes.len())
}

fn unavailable(_: sqlx::Error) -> StoreError {
    StoreError::Unavailable
}

impl SqlxTicketStore {
    /// Bind the verified representation to a caller-owned primary pool, without I/O.
    /// Choose the generation configured for the current SDK encryption key.
    ///
    /// # Errors
    /// Returns [`ConfigError`] for nil identifiers or an unverified transport.
    /// Choose an absolute, private Unix socket directory or configure
    /// [`PgSslMode::VerifyFull`] with the application's trusted CA for TCP.
    pub fn new(
        pool: PgPool,
        identity: Representation,
        generation: NonZeroU32,
    ) -> Result<Self, ConfigError> {
        transport(&pool)?;
        if identity.principal_id.is_nil() || identity.represented_id.is_nil() {
            return Err(ConfigError::MissingIdentity);
        }
        Ok(Self {
            pool,
            identity,
            generation,
        })
    }

    fn check_identity(&self, cuit: &Cuit) -> Result<(), StoreError> {
        if &self.identity.cuit == cuit {
            Ok(())
        } else {
            Err(StoreError::Denied)
        }
    }

    fn key(&self, scope: &TicketScope) -> Result<[u8; 32], StoreError> {
        self.check_identity(scope.represented_cuit())?;
        Ok(scope.storage_key())
    }

    async fn transaction(&self, key: &[u8; 32], action: Action<'_>) -> Result<PgRow, StoreError> {
        transport(&self.pool).map_err(|_| StoreError::Unavailable)?;
        let mut tx = self
            .pool
            .begin_with("BEGIN ISOLATION LEVEL READ COMMITTED READ WRITE")
            .await
            .map_err(unavailable)?;
        let ready: bool = sqlx::query_scalar(SETTINGS)
            .fetch_one(&mut *tx)
            .await
            .map_err(unavailable)?;
        if !ready {
            return Err(StoreError::Unavailable);
        }
        let statement = match action {
            Action::Authorize => ALLOW,
            Action::Read => READ,
            Action::Exchange(..) => CAS,
        };
        let query = sqlx::query(statement)
            .bind(key.as_slice())
            .bind(i64::from(self.generation.get()))
            .bind(self.identity.principal_id)
            .bind(self.identity.represented_id);
        let query = match action {
            Action::Authorize => query,
            Action::Read => {
                query.bind(i32::try_from(MAX_RECORD_BYTES).map_err(|_| StoreError::InvalidRecord)?)
            }
            Action::Exchange(expected, replacement) => query.bind(expected).bind(replacement),
        };
        let result = query.fetch_optional(&mut *tx).await.map_err(unavailable)?;
        tx.commit().await.map_err(unavailable)?;
        result.ok_or(StoreError::Denied)
    }

    async fn run(&self, key: [u8; 32], action: Action<'_>) -> Result<PgRow, StoreError> {
        tokio::time::timeout(DEADLINE, self.transaction(&key, action))
            .await
            .map_err(|_| StoreError::Unavailable)?
    }

    async fn authorize_key(&self, key: [u8; 32]) -> Result<(), StoreError> {
        self.run(key, Action::Authorize).await.map(|_| ())
    }

    async fn load_key(&self, key: [u8; 32]) -> Result<Option<Vec<u8>>, StoreError> {
        let row = self.run(key, Action::Read).await?;
        let present: bool = row.try_get(0).map_err(unavailable)?;
        let payload: Option<Vec<u8>> = row.try_get(1).map_err(unavailable)?;
        match (present, payload) {
            (false, None) => Ok(None),
            (true, Some(bytes)) if valid(&bytes) => Ok(Some(bytes)),
            _ => Err(StoreError::InvalidRecord),
        }
    }

    async fn exchange_key(
        &self,
        key: [u8; 32],
        expected: Option<&[u8]>,
        replacement: &[u8],
    ) -> Result<bool, StoreError> {
        if !valid(replacement) || expected.is_some_and(|bytes| !valid(bytes)) {
            return Err(StoreError::InvalidRecord);
        }
        self.run(key, Action::Exchange(expected, replacement))
            .await?
            .try_get(0)
            .map_err(unavailable)
    }
}

impl TicketStore for SqlxTicketStore {
    fn authorize<'a>(&'a self, scope: &'a TicketScope) -> StoreFuture<'a, ()> {
        Box::pin(async move { self.authorize_key(self.key(scope)?).await })
    }

    fn load<'a>(&'a self, scope: &'a TicketScope) -> StoreFuture<'a, Option<Vec<u8>>> {
        Box::pin(async move { self.load_key(self.key(scope)?).await })
    }

    fn compare_exchange<'a>(
        &'a self,
        scope: &'a TicketScope,
        expected: Option<&'a [u8]>,
        replacement: &'a [u8],
    ) -> StoreFuture<'a, bool> {
        Box::pin(async move {
            self.exchange_key(self.key(scope)?, expected, replacement)
                .await
        })
    }
}

#[cfg(test)]
mod tests;

#[cfg(all(test, unix))]
mod postgres;
