use super::*;
use crate::{
    Fault,
    auth::{Auth, test_credentials, test_response},
};
use std::{
    collections::HashMap,
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

const SIGNER_KEY: [u8; TICKET_KEY_BYTES] = [7; TICKET_KEY_BYTES];
const REPRESENTED: &str = "20123456786";

#[derive(Default)]
pub(crate) struct TestStore {
    rows: Mutex<HashMap<[u8; 32], Vec<u8>>>,
    pub(crate) denied: AtomicBool,
    unavailable: AtomicBool,
    conflict: AtomicBool,
}

impl TicketStore for TestStore {
    fn authorize<'a>(&'a self, scope: &'a TicketScope) -> StoreFuture<'a, ()> {
        Box::pin(async move {
            assert_eq!(scope.environment(), Environment::Homologation);
            assert_eq!(scope.service(), "wsfe");
            assert_ne!(scope.certificate_sha256(), &[0; 32]);
            assert_eq!(format!("{scope:?}"), "TicketScope([redacted])");
            if self.denied.load(Ordering::SeqCst)
                || scope.represented_cuit().as_str() != REPRESENTED
            {
                return Err(StoreError::Denied);
            }
            Ok(())
        })
    }

    fn load<'a>(&'a self, scope: &'a TicketScope) -> StoreFuture<'a, Option<Vec<u8>>> {
        Box::pin(async move {
            if self.unavailable.load(Ordering::SeqCst) {
                return Err(StoreError::Unavailable);
            }
            Ok(self.rows.lock().unwrap().get(&scope.storage_key()).cloned())
        })
    }

    fn compare_exchange<'a>(
        &'a self,
        scope: &'a TicketScope,
        expected: Option<&'a [u8]>,
        replacement: &'a [u8],
    ) -> StoreFuture<'a, bool> {
        Box::pin(async move {
            if self.unavailable.load(Ordering::SeqCst) {
                return Err(StoreError::Unavailable);
            }
            let mut rows = self.rows.lock().unwrap();
            let key = scope.storage_key();
            if self.conflict.load(Ordering::SeqCst) || rows.get(&key).map(Vec::as_slice) != expected
            {
                return Ok(false);
            }
            rows.insert(key, replacement.to_vec());
            Ok(true)
        })
    }
}

fn replica(store: &Arc<TestStore>, cuit: &str) -> Auth {
    Auth::new(test_credentials())
        .with_shared(
            Shared::new(store.clone(), &SIGNER_KEY),
            &cuit.parse().unwrap(),
        )
        .unwrap()
}

fn scope() -> TicketScope {
    TicketScope {
        environment: Environment::Homologation,
        certificate: [3; 32],
        service: "wsfe",
        represented: REPRESENTED.parse().unwrap(),
    }
}

async fn issue() -> Result<Ticket, Error> {
    response::parse(&test_response(), OffsetDateTime::now_utc())
}

async fn unexpected() -> Result<Ticket, Error> {
    panic!("login must not be polled")
}

#[tokio::test]
async fn only_authorized_representations_can_use_cold_or_cached_tickets() {
    let store = Arc::new(TestStore::default());
    let first = replica(&store, REPRESENTED);
    first.cached("wsfe", issue).await.unwrap();
    assert!(matches!(
        replica(&store, "30000000007")
            .cached("wsfe", unexpected)
            .await,
        Err(Error::Auth(AuthError::Store(StoreError::Denied)))
    ));
    store.denied.store(true, Ordering::SeqCst);
    assert!(matches!(
        first.cached("wsfe", unexpected).await,
        Err(Error::Auth(AuthError::Store(StoreError::Denied)))
    ));
    store.denied.store(false, Ordering::SeqCst);
    assert!(first.cached("wsfe", unexpected).await.unwrap().valid());
}

#[tokio::test]
async fn restart_restores_only_authenticated_records_for_this_signer_and_service() {
    let store = Arc::new(TestStore::default());
    let scope = scope();
    Shared::new(store.clone(), &SIGNER_KEY)
        .resolve(&scope, issue())
        .await
        .unwrap();
    let restarted = Shared::new(store.clone(), &SIGNER_KEY);
    let recovered = restarted.resolve(&scope, unexpected()).await.unwrap();
    assert_eq!(
        (recovered.token(), recovered.sign()),
        ("sample-token", "sample-sign")
    );
    let bytes = store.load(&scope).await.unwrap().unwrap();
    for secret in ["sample-token", "sample-sign", REPRESENTED] {
        assert!(!bytes.windows(secret.len()).any(|w| w == secret.as_bytes()));
    }
    let changed_key = Shared::new(store.clone(), &[9; TICKET_KEY_BYTES]);
    assert!(matches!(
        changed_key.resolve(&scope, unexpected()).await,
        Err(Error::Auth(AuthError::Store(StoreError::InvalidRecord)))
    ));
    let other_cuit = TicketScope {
        represented: "30000000007".parse().unwrap(),
        ..self::scope()
    };
    assert_eq!(scope.storage_key(), other_cuit.storage_key());
    for other in [
        TicketScope {
            service: "wsfex",
            ..self::scope()
        },
        TicketScope {
            certificate: [4; 32],
            ..self::scope()
        },
        TicketScope {
            environment: Environment::Production,
            ..self::scope()
        },
    ] {
        assert_ne!(scope.storage_key(), other.storage_key());
        store
            .rows
            .lock()
            .unwrap()
            .insert(other.storage_key(), bytes.clone());
        assert!(matches!(
            restarted.resolve(&other, unexpected()).await,
            Err(Error::Auth(AuthError::Store(StoreError::InvalidRecord)))
        ));
    }
    let mut altered = bytes;
    for offset in [0, altered.len() / 2, altered.len() - 1] {
        altered[offset] ^= 1;
        assert!(matches!(
            Record::open(&altered, &SIGNER_KEY, &scope.storage_key()),
            Err(StoreError::InvalidRecord)
        ));
        altered[offset] ^= 1;
    }
    assert!(matches!(
        Record::open(&[], &SIGNER_KEY, &scope.storage_key()),
        Err(StoreError::InvalidRecord)
    ));
}

#[tokio::test]
async fn expired_record_is_replaced_once_across_independent_clients() {
    let store = Arc::new(TestStore::default());
    let scope = scope();
    let mut expired = issue().await.unwrap();
    expired.expires_at = OffsetDateTime::now_utc() - time::Duration::SECOND;
    let sealed = Record::Ready(&expired)
        .seal(&SIGNER_KEY, &scope.storage_key())
        .unwrap();
    store
        .rows
        .lock()
        .unwrap()
        .insert(scope.storage_key(), sealed);
    let a = Shared::new(store.clone(), &SIGNER_KEY);
    let b = Shared::new(store, &SIGNER_KEY);
    let (first, second) = tokio::join!(biased;
        a.resolve(&scope, async { tokio::task::yield_now().await; issue().await }),
        b.resolve(&scope, unexpected()));
    assert!(first.unwrap().valid() && second.unwrap().valid());
}

#[tokio::test(start_paused = true)]
async fn duplicate_login_and_terminal_fault_survive_restart() {
    for (fault, blocked) in [
        ("coe.alreadyAuthenticated", false),
        ("client.unauthorized", true),
    ] {
        let store = Arc::new(TestStore::default());
        let result = replica(&store, REPRESENTED)
            .cached("wsfe", || async {
                Err(Error::SoapFault(Fault(fault.into())))
            })
            .await;
        assert!(matches!(result, Err(Error::SoapFault(_))));
        let retry = replica(&store, REPRESENTED)
            .cached("wsfe", unexpected)
            .await;
        if blocked {
            assert!(matches!(retry, Err(Error::Auth(AuthError::Blocked))));
        } else {
            assert!(
                matches!(retry, Err(Error::Auth(AuthError::CoolingDown {retry_after}))
                if retry_after > crate::auth::SANDBOX_DUPLICATE_COOLDOWN - Duration::from_secs(10) && retry_after <= crate::auth::SANDBOX_DUPLICATE_COOLDOWN)
            );
        }
    }
}

#[tokio::test(start_paused = true)]
async fn uncertain_login_or_failed_commit_never_releases_the_reservation() {
    for expected in [
        Error::Timeout,
        StoreError::Unavailable.into(),
        StoreError::Conflict.into(),
    ] {
        let store = Arc::new(TestStore::default());
        let shared = Shared::new(store.clone(), &SIGNER_KEY);
        let scope = scope();
        let result = shared
            .resolve(&scope, async {
                assert!(store.load(&scope).await.unwrap().is_some());
                match expected {
                    Error::Timeout => return Err(Error::Timeout),
                    Error::Auth(AuthError::Store(StoreError::Unavailable)) => {
                        store.unavailable.store(true, Ordering::SeqCst)
                    }
                    _ => store.conflict.store(true, Ordering::SeqCst),
                }
                issue().await
            })
            .await;
        assert_eq!(result.unwrap_err().to_string(), expected.to_string());
        store.unavailable.store(false, Ordering::SeqCst);
        store.conflict.store(false, Ordering::SeqCst);
        assert!(matches!(
            shared.resolve(&scope, unexpected()).await,
            Err(Error::Auth(AuthError::Store(StoreError::Pending)))
        ));
    }
}

#[tokio::test]
async fn unavailable_store_does_not_fall_back_to_memory_only() {
    let store = Arc::new(TestStore::default());
    store.unavailable.store(true, Ordering::SeqCst);
    assert!(matches!(
        replica(&store, REPRESENTED)
            .cached("wsfe", unexpected)
            .await,
        Err(Error::Auth(AuthError::Store(StoreError::Unavailable)))
    ));
}

#[tokio::test]
async fn revoked_during_login_keeps_the_ticket_without_authorizing_the_caller() {
    let store = Arc::new(TestStore::default());
    let worker = replica(&store, REPRESENTED);
    let access = Arc::clone(&store);
    let result = worker
        .cached("wsfe", || async move {
            access.denied.store(true, Ordering::SeqCst);
            issue().await
        })
        .await;
    assert!(matches!(
        result,
        Err(Error::Auth(AuthError::Store(StoreError::Denied)))
    ));
    store.denied.store(false, Ordering::SeqCst);
    assert!(
        replica(&store, REPRESENTED)
            .cached("wsfe", unexpected)
            .await
            .unwrap()
            .valid()
    );
}
