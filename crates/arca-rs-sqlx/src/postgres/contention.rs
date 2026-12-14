//! Exercise bounded pools through the adapter, including cancellation while queued.
use super::*;
use std::{future::poll_fn, pin::pin, task::Poll};
use tokio::task::JoinSet;

const CONTENDERS: u8 = 100;
const POOL_SIZE: u32 = 4;

#[tokio::test]
#[ignore = "requires disposable local PostgreSQL"]
async fn bounded_pool() -> TestResult {
    if isolated_test("postgres::contention::bounded_pool")? {
        return Ok(());
    }
    let server = Server::start();
    let admin = provision(&server).await?;
    let single = server.connect("app").await?;
    let store = adapter(&single, PRINCIPAL, ISSUER, 1);

    // Poll once with the only lease held. Dropping this future must neither
    // retain a permit nor leave a queued INSERT that can run on its own.
    let lease = single.acquire().await?;
    {
        let mut queued = pin!(store.exchange_key(SCOPE, None, b"abandoned"));
        poll_fn(|cx| {
            assert!(queued.as_mut().poll(cx).is_pending());
            Poll::Ready(())
        })
        .await;
    }
    drop(lease);
    assert_eq!(store.load_key(SCOPE).await?, None);

    let pool = PgPoolOptions::new()
        .max_connections(POOL_SIZE)
        .connect_with(single.connect_options().as_ref().clone())
        .await?;
    let shared = adapter(&pool, PRINCIPAL, ISSUER, 1);
    let mut jobs = JoinSet::new();
    for id in 0..CONTENDERS {
        let worker = shared.clone();
        jobs.spawn(async move {
            let inserted = worker.exchange_key(SCOPE, None, &[id]).await?;
            Ok::<_, StoreError>((id, inserted))
        });
    }
    let mut winner = None;
    while let Some(result) = jobs.join_next().await {
        let (id, inserted) = result??;
        if inserted {
            assert!(winner.replace(id).is_none(), "duplicate creator");
        }
    }
    let winner = winner.expect("one committed creator");
    assert_eq!(store.load_key(SCOPE).await?, Some(vec![winner]));
    assert!(pool.size() <= POOL_SIZE);
    sqlx::query("DELETE FROM arca_wsaa.grants")
        .execute(&admin)
        .await?;
    denied(&shared).await;
    denied(&store).await;
    for pool in [pool, single, admin] {
        pool.close().await;
    }
    Ok(())
}
