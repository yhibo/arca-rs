use super::*;
use sqlx::{
    ConnectOptions,
    postgres::{PgConnectOptions, PgPoolOptions},
};

const KEY: [u8; 32] = [7; 32];

async fn closed() -> SqlxTicketStore {
    let options = PgConnectOptions::new_without_pgpass()
        .ssl_mode(PgSslMode::VerifyFull)
        .disable_statement_logging();
    let pool = PgPoolOptions::new().connect_lazy_with(options);
    pool.close().await;
    let identity = Representation {
        principal_id: Uuid::from_u128(1),
        represented_id: Uuid::from_u128(2),
        cuit: "30000000007".parse().expect("public example"),
    };
    SqlxTicketStore::new(pool, identity, NonZeroU32::MIN).expect("valid settings")
}

#[tokio::test]
async fn a_closed_pool_is_never_absence_or_a_lost_race() {
    let store = closed().await;
    assert_eq!(store.authorize_key(KEY).await, Err(StoreError::Unavailable));
    assert_eq!(store.load_key(KEY).await, Err(StoreError::Unavailable));
    assert_eq!(
        store.exchange_key(KEY, None, b"replacement").await,
        Err(StoreError::Unavailable)
    );
}

#[tokio::test]
async fn reject_invalid_records_before_acquisition() {
    let store = closed().await;
    let oversized = vec![0; MAX_RECORD_BYTES + 1];
    for invalid in [b"".as_slice(), oversized.as_slice()] {
        assert_eq!(
            store.exchange_key(KEY, None, invalid).await,
            Err(StoreError::InvalidRecord)
        );
        assert_eq!(
            store.exchange_key(KEY, Some(invalid), b"new").await,
            Err(StoreError::InvalidRecord)
        );
    }
}

#[tokio::test]
async fn scope_rejection_is_local_and_debug_is_redacted() {
    fn is_store<T: Clone + Send + Sync + TicketStore + fmt::Debug>() {}
    is_store::<SqlxTicketStore>();
    let store = closed().await;
    assert_eq!(store.check_identity(&store.identity.cuit), Ok(()));
    let different = "20000000001".parse().expect("public recipient");
    assert_eq!(store.check_identity(&different), Err(StoreError::Denied));
    assert_eq!(format!("{store:?}"), "SqlxTicketStore([redacted])");
    assert_eq!(
        format!("{:?}", store.identity),
        "Representation([redacted])"
    );
}

#[tokio::test]
async fn validate_both_identities_and_transport_without_connecting() {
    let store = closed().await;
    for id in [
        Representation {
            principal_id: Uuid::nil(),
            ..store.identity.clone()
        },
        Representation {
            represented_id: Uuid::nil(),
            ..store.identity.clone()
        },
    ] {
        assert_eq!(
            SqlxTicketStore::new(store.pool.clone(), id, NonZeroU32::MIN).unwrap_err(),
            ConfigError::MissingIdentity
        );
    }
    let tcp = PgConnectOptions::new_without_pgpass().host("db.invalid");
    for mode in [
        PgSslMode::Disable,
        PgSslMode::Allow,
        PgSslMode::Prefer,
        PgSslMode::Require,
        PgSslMode::VerifyCa,
    ] {
        let pool = PgPoolOptions::new().connect_lazy_with(tcp.clone().ssl_mode(mode));
        assert_eq!(
            SqlxTicketStore::new(pool, store.identity.clone(), NonZeroU32::MIN).unwrap_err(),
            ConfigError::UnverifiedTransport
        );
    }
    let relative = tcp.clone().ssl_mode(PgSslMode::VerifyFull).socket("local");
    store.pool.set_connect_options(relative);
    assert_eq!(
        transport(&store.pool),
        Err(ConfigError::UnverifiedTransport)
    );
    store
        .pool
        .set_connect_options(tcp.ssl_mode(PgSslMode::Prefer));
    assert_eq!(
        transport(&store.pool),
        Err(ConfigError::UnverifiedTransport)
    );
    assert_eq!(store.load_key(KEY).await, Err(StoreError::Unavailable));
}
