//! Lose the acknowledgement of a real synchronous commit, recover its WAL
//! on a standby, fence the old primary and promote. No external cluster.
use super::*;
use tokio::time::{sleep, timeout};

async fn observe(admin: &PgPool, sql: &'static str) -> TestResult {
    timeout(Duration::from_secs(20), async {
        while !sqlx::query_scalar::<_, bool>(sql).fetch_one(admin).await? {
            sleep(Duration::from_millis(50)).await;
        }
        Ok::<_, sqlx::Error>(())
    })
    .await??;
    Ok(())
}

#[tokio::test]
#[ignore = "requires matching PostgreSQL server and pg_basebackup binaries"]
async fn recover_uncertain_commit() -> TestResult {
    if isolated_test("postgres::failover::recover_uncertain_commit")? {
        return Ok(());
    }
    let primary = Server::start();
    let admin = provision(&primary).await?;
    let worker = primary.connect("app").await?;
    let store = adapter(&worker, PRINCIPAL, ISSUER, 1);
    // The base backup includes the primary socket lock in its data directory.
    let standby = Server::empty(primary.1 + 1);
    let backup = isolated("pg_basebackup")
        .args([
            "--no-sync",
            "--wal-method=stream",
            "--write-recovery-conf",
            "--checkpoint=fast",
            "--no-password",
            "--username=fixture_admin",
            "--host",
        ])
        .arg(primary.0.path())
        .arg("--pgdata")
        .arg(standby.0.path())
        .output()?;
    assert!(backup.status.success(), "private cluster backup failed");

    // The replica is offline. COMMIT reaches local disk before the client
    // deadline but cannot yet obtain the replication acknowledgement.
    sqlx::query("ALTER SYSTEM SET synchronous_standby_names = '*'")
        .execute(&admin)
        .await?;
    sqlx::query("SELECT pg_reload_conf()")
        .execute(&admin)
        .await?;
    observe(
        &admin,
        "SELECT current_setting('synchronous_standby_names') = '*'",
    )
    .await?;
    let (write, wait) = tokio::join!(
        store.exchange_key(SCOPE, None, b"first"),
        observe(
            &admin,
            "SELECT EXISTS (SELECT FROM pg_stat_activity WHERE wait_event = 'SyncRep')"
        )
    );
    wait?;
    assert_eq!(write, Err(StoreError::Unavailable));
    standby.launch(&format!("{LOCAL} -p {}", standby.1));
    observe(&admin,"SELECT EXISTS (SELECT FROM pg_stat_replication WHERE sync_state = 'sync' AND replay_lsn >= pg_current_wal_flush_lsn())").await?;
    let replica = standby.connect("app").await?;
    let reader = adapter(&replica, PRINCIPAL, ISSUER, 1);
    assert_eq!(reader.load_key(SCOPE).await, Err(StoreError::Unavailable));
    assert_eq!(
        store.load_key(SCOPE).await?.as_deref(),
        Some(b"first".as_slice())
    );
    admin.close().await;
    worker.close().await;
    replica.close().await;
    assert!(
        primary
            .control()
            .args(["-m", "immediate", "stop"])
            .output()?
            .status
            .success()
    );
    assert!(standby.control().arg("promote").output()?.status.success());
    let promoted = standby.connect("app").await?;
    let current = adapter(&promoted, PRINCIPAL, ISSUER, 1);
    assert_eq!(
        current.load_key(SCOPE).await?.as_deref(),
        Some(b"first".as_slice())
    );
    assert!(!current.exchange_key(SCOPE, None, b"duplicate").await?);
    assert!(
        current
            .exchange_key(SCOPE, Some(b"first"), b"second")
            .await?
    );
    promoted.close().await;
    Ok(())
}
