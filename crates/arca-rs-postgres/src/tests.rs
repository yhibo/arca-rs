use super::*;
use deadpool_postgres::Manager;
use tokio_postgres::{Config, NoTls};

#[cfg(unix)]
mod postgres;

const KEY: [u8; 32] = [17; 32];

fn representation() -> Representation {
    Representation {
        principal_id: Uuid::from_u128(1),
        represented_id: Uuid::from_u128(2),
        cuit: "20123456786".parse().expect("synthetic CUIT"),
    }
}

fn pool(config: Config) -> Pool {
    Pool::builder(Manager::new(config, NoTls))
        .max_size(2)
        .build()
        .expect("test pool")
}

fn unavailable_store() -> PostgresTicketStore {
    let pool = pool(Config::new());
    pool.close();
    PostgresTicketStore::new(pool, representation(), NonZeroU32::MIN)
}

#[test]
fn database_parameters_and_store_debug_hide_identifiers_and_bytes() {
    let store = unavailable_store();
    assert_eq!(format!("{store:?}"), "PostgresTicketStore([redacted])");
    assert_eq!(
        format!("{:?}", store.identity),
        "Representation([redacted])"
    );
    let parameter: &dyn ToSql = &Private(Some(KEY.as_slice()));
    assert_eq!(format!("{parameter:?}"), "[redacted]");
    let parameter: &dyn ToSql = &Private(store.identity.principal_id);
    assert_eq!(format!("{parameter:?}"), "[redacted]");
}

#[test]
fn represented_cuit_is_bound_locally() {
    let store = unavailable_store();
    assert_eq!(store.check_identity(&store.identity.cuit), Ok(()));
    let other = "00000000019".parse().expect("synthetic checksum");
    assert_eq!(store.check_identity(&other), Err(StoreError::Denied));
}

#[tokio::test]
async fn unavailable_never_means_absent_or_lost_race() {
    let store = unavailable_store();
    assert_eq!(store.authorize_key(KEY).await, Err(StoreError::Unavailable));
    assert_eq!(store.load_key(KEY).await, Err(StoreError::Unavailable));
    assert_eq!(
        store.exchange_key(KEY, None, b"record").await,
        Err(StoreError::Unavailable)
    );
}

#[tokio::test]
async fn reject_invalid_record_lengths_before_acquiring_a_connection() {
    let store = unavailable_store();
    let oversized = vec![0; MAX_RECORD_BYTES + 1];
    for invalid in [&[][..], &oversized[..]] {
        assert_eq!(
            store.exchange_key(KEY, None, invalid).await,
            Err(StoreError::InvalidRecord)
        );
        assert_eq!(
            store.exchange_key(KEY, Some(invalid), b"record").await,
            Err(StoreError::InvalidRecord)
        );
    }
    let max = &oversized[..MAX_RECORD_BYTES];
    assert_eq!(
        store.exchange_key(KEY, Some(max), max).await,
        Err(StoreError::Unavailable)
    );
}
