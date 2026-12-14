use crate::Representation;
#[cfg(test)]
use crate::{MIGRATION, Uuid};
use std::{fmt, num::NonZeroU32, time::Duration};

use arca_rs::{
    Cuit,
    auth::{MAX_RECORD_BYTES, StoreError, StoreFuture, TicketScope, TicketStore},
};
use bytes::BytesMut;
pub use deadpool_postgres::Pool;
use tokio_postgres::{
    IsolationLevel, Row,
    types::{IsNull, ToSql, Type, to_sql_checked},
};
// Bound pool acquisition and commit as well as the SQL exchange. Leave
// room for rollback and network latency after a server-side timeout.
const DEADLINE: Duration = Duration::from_secs(5);
const TRANSACTION_SETTINGS: &str = "
    SET LOCAL search_path = pg_catalog, pg_temp;
    SET LOCAL synchronous_commit = on;
    SET LOCAL lock_timeout = '1s';
    SET LOCAL statement_timeout = '3s';
    SET LOCAL idle_in_transaction_session_timeout = '4s'";

/// A shared WSAA ticket store bound to one representation and key generation.
///
/// Clones share the pool. Each call checks both the local CUIT and the current
/// database grants under row locks. A database failure, timeout or ambiguous
/// commit returns [`StoreError::Unavailable`]. Never fall back to a local login.
#[derive(Clone)]
pub struct PostgresTicketStore {
    pool: Pool,
    identity: Representation,
    generation: NonZeroU32,
}

impl fmt::Debug for PostgresTicketStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PostgresTicketStore([redacted])")
    }
}

impl PostgresTicketStore {
    /// Bind a dedicated primary-only pool and the deployed encryption key generation.
    ///
    /// This performs no I/O. Configure a verified TLS connection for networked
    /// databases. Use a dedicated login without ownership or table privileges.
    #[must_use]
    pub fn new(pool: Pool, identity: Representation, generation: NonZeroU32) -> Self {
        Self {
            pool,
            identity,
            generation,
        }
    }

    fn key(&self, scope: &TicketScope) -> Result<[u8; 32], StoreError> {
        self.check_identity(scope.represented_cuit())?;
        Ok(scope.storage_key())
    }

    fn check_identity(&self, cuit: &Cuit) -> Result<(), StoreError> {
        if self.identity.cuit == *cuit {
            Ok(())
        } else {
            Err(StoreError::Denied)
        }
    }

    async fn authorize_key(&self, key: [u8; 32]) -> Result<(), StoreError> {
        self.run(key, Operation::Authorize).await.map(|_| ())
    }

    async fn load_key(&self, key: [u8; 32]) -> Result<Option<Vec<u8>>, StoreError> {
        let row = self.run(key, Operation::Load).await?;
        let present: bool = row.try_get(0).map_err(unavailable)?;
        let payload: Option<Vec<u8>> = row.try_get(1).map_err(unavailable)?;
        match (present, payload) {
            (false, None) => Ok(None),
            (true, Some(bytes)) if valid_record(&bytes) => Ok(Some(bytes)),
            _ => Err(StoreError::InvalidRecord),
        }
    }

    async fn exchange_key(
        &self,
        key: [u8; 32],
        expected: Option<&[u8]>,
        replacement: &[u8],
    ) -> Result<bool, StoreError> {
        if !valid_record(replacement) || expected.is_some_and(|prior| !valid_record(prior)) {
            return Err(StoreError::InvalidRecord);
        }
        self.run(
            key,
            Operation::Exchange {
                expected,
                replacement,
            },
        )
        .await?
        .try_get(0)
        .map_err(unavailable)
    }

    async fn run(&self, key: [u8; 32], op: Operation<'_>) -> Result<Row, StoreError> {
        tokio::time::timeout(DEADLINE, self.transaction(&key, op))
            .await
            .map_err(unavailable)?
    }

    async fn transaction(&self, key: &[u8; 32], op: Operation<'_>) -> Result<Row, StoreError> {
        let mut client = self.pool.get().await.map_err(unavailable)?;
        let tx = client
            .build_transaction()
            .isolation_level(IsolationLevel::ReadCommitted)
            .read_only(false)
            .start()
            .await
            .map_err(unavailable)?;
        tx.batch_execute(TRANSACTION_SETTINGS)
            .await
            .map_err(unavailable)?;

        let k = Private(key.as_slice());
        let generation = i64::from(self.generation.get());
        let principal = Private(self.identity.principal_id);
        let represented = Private(self.identity.represented_id);
        let args: [(&(dyn ToSql + Sync), Type); 4] = [
            (&k, Type::BYTEA),
            (&generation, Type::INT8),
            (&principal, Type::UUID),
            (&represented, Type::UUID),
        ];
        let row = match op {
            Operation::Authorize => {
                tx.query_typed_opt("SELECT 1 WHERE arca_wsaa.authorized($1, $2, $3, $4)", &args)
                    .await
            }
            Operation::Load => {
                let limit = i32::try_from(MAX_RECORD_BYTES).map_err(unavailable)?;
                let [a, b, c, d] = args;
                tx.query_typed_opt(
                    "SELECT present, payload FROM arca_wsaa.read_ticket($1, $2, $3, $4, $5)",
                    &[a, b, c, d, (&limit, Type::INT4)],
                )
                .await
            }
            Operation::Exchange {
                expected,
                replacement,
            } => {
                let [a, b, c, d] = args;
                tx.query_typed_opt(
                    "SELECT * FROM arca_wsaa.compare_exchange($1, $2, $3, $4, $5, $6)",
                    &[
                        a,
                        b,
                        c,
                        d,
                        (&Private(expected), Type::BYTEA),
                        (&Private(replacement), Type::BYTEA),
                    ],
                )
                .await
            }
        }
        .map_err(unavailable)?
        .ok_or(StoreError::Denied)?;
        tx.commit().await.map_err(unavailable)?;
        Ok(row)
    }
}

impl TicketStore for PostgresTicketStore {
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

enum Operation<'a> {
    Authorize,
    Load,
    Exchange {
        expected: Option<&'a [u8]>,
        replacement: &'a [u8],
    },
}

fn valid_record(bytes: &[u8]) -> bool {
    (1..=MAX_RECORD_BYTES).contains(&bytes.len())
}

fn unavailable(_: impl std::error::Error) -> StoreError {
    StoreError::Unavailable
}

// Drivers can format bind parameters at trace level. Keep redaction in
// the bound value itself, including borrowed ciphertext and lookup keys.
struct Private<T>(T);

impl<T> fmt::Debug for Private<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[redacted]")
    }
}

impl<T: ToSql> ToSql for Private<T> {
    fn to_sql(
        &self,
        ty: &Type,
        out: &mut BytesMut,
    ) -> Result<IsNull, Box<dyn std::error::Error + Sync + Send>> {
        self.0.to_sql(ty, out)
    }

    fn accepts(ty: &Type) -> bool {
        T::accepts(ty)
    }

    to_sql_checked!();
}

#[cfg(test)]
mod tests;
