//! The opt-in test starts a new socket-only database and ignores all connection settings.
use super::*;
use std::{env, fs::Permissions, os::unix::fs::PermissionsExt, process::Command};
use tempfile::{Builder, TempDir};

struct Cluster(TempDir);

impl Cluster {
    fn start() -> Self {
        let dir = Builder::new()
            .prefix("arca-pg-")
            .permissions(Permissions::from_mode(0o700))
            .tempdir_in("/tmp")
            .expect("private local test directory");
        let init = Self::command("initdb")
            .arg("-D")
            .arg(dir.path())
            .args([
                "--no-sync",
                "--no-locale",
                "-E",
                "UTF8",
                "-U",
                "test_admin",
                "--auth-local=trust",
                "--auth-host=reject",
            ])
            .output()
            .expect("initdb is required on PATH");
        assert!(
            init.status.success(),
            "could not initialize the test database"
        );
        let cluster = Self(dir);
        // Postgres resolves the relative Unix socket directory from PGDATA.
        let started = cluster.control()
            .arg("-l").arg(cluster.0.path().join("postgres.log"))
            .args(["-o", "-c listen_addresses='' -c unix_socket_directories=. -c unix_socket_permissions=0700",
                   "start"])
            .output().expect("pg_ctl is required on PATH");
        assert!(
            started.status.success(),
            "could not start the private test database"
        );
        cluster
    }

    fn command(program: &str) -> Command {
        let mut command = Command::new(program);
        command
            .env_clear()
            .env("PATH", env::var_os("PATH").expect("PATH"));
        command
    }

    fn control(&self) -> Command {
        let mut command = Self::command("pg_ctl");
        command
            .arg("-D")
            .arg(self.0.path())
            .args(["-w", "-t", "30"]);
        command
    }

    fn pool(&self, login: &str) -> Pool {
        let mut config = Config::new();
        config
            .host_path(self.0.path())
            .user(login)
            .dbname("postgres");
        pool(config)
    }

    fn store(&self, login: &str) -> PostgresTicketStore {
        PostgresTicketStore::new(self.pool(login), representation(), NonZeroU32::MIN)
    }
}

impl Drop for Cluster {
    fn drop(&mut self) {
        let _ = self.control().args(["-m", "immediate", "stop"]).output();
    }
}

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[tokio::test]
#[ignore = "requires local PostgreSQL server tools on PATH and a non-root user"]
async fn postgres_contract() -> TestResult {
    let cluster = Cluster::start();
    let mut admin = cluster.pool("test_admin").get().await?;
    let migration = admin.transaction().await?;
    migration
        .batch_execute(
            "
        CREATE ROLE test_owner NOLOGIN;
        CREATE ROLE test_worker LOGIN;
        CREATE ROLE test_other LOGIN;
        GRANT CREATE ON DATABASE postgres TO test_owner;
        SET LOCAL ROLE test_owner;
    ",
        )
        .await?;
    migration.batch_execute(MIGRATION).await?;
    migration
        .batch_execute(
            "
        GRANT USAGE ON SCHEMA arca_wsaa TO test_worker, test_other;
        GRANT EXECUTE ON FUNCTION arca_wsaa.authorized,
            arca_wsaa.read_ticket, arca_wsaa.compare_exchange TO test_worker, test_other;
    ",
        )
        .await?;
    migration.commit().await?;

    let first = cluster.store("test_worker");
    let second = cluster.store("test_worker");
    let access = &first.identity;
    let key = KEY.as_slice();
    let client = first.pool.get().await?;
    assert!(
        client
            .query("SELECT * FROM arca_wsaa.tickets", &[])
            .await
            .is_err()
    );
    assert!(
        client
            .query("SELECT arca_wsaa.retire_generation($1, 1)", &[&key])
            .await
            .is_err()
    );
    drop(client);

    admin
        .execute(
            "INSERT INTO arca_wsaa.scopes (scope_key, generation) VALUES ($1, 1)",
            &[&key],
        )
        .await?;
    assert_denied(&first).await;
    admin
        .execute(
            "INSERT INTO arca_wsaa.grants VALUES ($1, 'test_worker', $2, $3)",
            &[&key, &access.principal_id, &access.represented_id],
        )
        .await?;
    assert_denied(&first).await;
    admin
        .execute("UPDATE arca_wsaa.scopes SET enabled = true", &[])
        .await?;
    first.authorize_key(KEY).await?;
    assert_eq!(first.load_key(KEY).await?, None);
    assert_denied(&cluster.store("test_other")).await;
    let mut other = first.clone();
    other.identity.principal_id = Uuid::from_u128(3);
    assert_denied(&other).await;
    let mut other = first.clone();
    other.identity.represented_id = Uuid::from_u128(4);
    assert_denied(&other).await;
    assert_eq!(first.load_key([7; 32]).await, Err(StoreError::Denied));

    let (left, right) = tokio::join!(
        first.exchange_key(KEY, None, b"first"),
        second.exchange_key(KEY, None, b"other"),
    );
    let left = left?;
    assert_ne!(left, right?);
    let prior = if left { b"first" } else { b"other" };
    assert_eq!(
        second.load_key(KEY).await?.as_deref(),
        Some(prior.as_slice())
    );
    let (left, right) = tokio::join!(
        first.exchange_key(KEY, Some(prior), b"alpha"),
        second.exchange_key(KEY, Some(prior), b"bravo"),
    );
    let left = left?;
    assert_ne!(left, right?);
    let current = if left { b"alpha" } else { b"bravo" };
    assert!(!first.exchange_key(KEY, Some(prior), b"obsolete").await?);
    assert!(!first.exchange_key(KEY, None, b"unexpected").await?);
    let restarted = cluster.store("test_worker");
    assert_eq!(
        restarted.load_key(KEY).await?.as_deref(),
        Some(current.as_slice())
    );

    // A second granted representation shares the same signer and service row.
    admin
        .execute(
            "INSERT INTO arca_wsaa.grants VALUES ($1, 'test_worker', $2, $3)",
            &[&key, &access.principal_id, &other.identity.represented_id],
        )
        .await?;
    assert_eq!(
        other.load_key(KEY).await?.as_deref(),
        Some(current.as_slice())
    );
    admin
        .execute(
            "DELETE FROM arca_wsaa.grants WHERE represented_id = $1",
            &[&other.identity.represented_id],
        )
        .await?;
    assert_denied(&other).await;

    // A deferred constraint fails only after the CAS statement returned a success.
    admin
        .batch_execute(
            "
        CREATE FUNCTION reject_commit() RETURNS trigger LANGUAGE plpgsql AS $$
        BEGIN RAISE EXCEPTION 'simulated commit failure'; END $$;
        CREATE CONSTRAINT TRIGGER reject_commit AFTER UPDATE ON arca_wsaa.tickets
        DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION reject_commit();
    ",
        )
        .await?;
    assert_eq!(
        first.exchange_key(KEY, Some(current), b"discard").await,
        Err(StoreError::Unavailable)
    );
    assert_eq!(
        second.load_key(KEY).await?.as_deref(),
        Some(current.as_slice())
    );
    admin
        .batch_execute("DROP TRIGGER reject_commit ON arca_wsaa.tickets")
        .await?;

    let locked = admin.transaction().await?;
    locked
        .execute("UPDATE arca_wsaa.scopes SET enabled = false", &[])
        .await?;
    assert_eq!(first.authorize_key(KEY).await, Err(StoreError::Unavailable));
    locked.rollback().await?;
    first.authorize_key(KEY).await?;

    let rotate = "SELECT arca_wsaa.retire_generation($1, 1)";
    assert!(admin.query_one(rotate, &[&key]).await.is_err());
    admin
        .execute("UPDATE arca_wsaa.scopes SET enabled = false", &[])
        .await?;
    assert_denied(&first).await;
    let next: i64 = admin.query_one(rotate, &[&key]).await?.try_get(0)?;
    assert_eq!(next, 2);
    assert!(admin.query_one(rotate, &[&key]).await.is_err());
    let archived: Vec<u8> = admin
        .query_one(
            "SELECT sealed FROM arca_wsaa.retired WHERE generation = 1",
            &[],
        )
        .await?
        .try_get(0)?;
    assert_eq!(archived, current);
    let mut rotated = first.clone();
    rotated.generation = NonZeroU32::new(u32::try_from(next)?).expect("positive generation");
    assert_denied(&rotated).await;
    admin
        .execute("UPDATE arca_wsaa.scopes SET enabled = true", &[])
        .await?;
    assert_denied(&first).await;
    assert_eq!(rotated.load_key(KEY).await?, None);

    // Simulate malformed data restored from a database without the constraint.
    admin
        .batch_execute("ALTER TABLE arca_wsaa.tickets DROP CONSTRAINT tickets_sealed_check")
        .await?;
    admin
        .execute(
            "INSERT INTO arca_wsaa.tickets VALUES ($1, repeat('x', $2)::bytea)",
            &[&key, &i32::try_from(MAX_RECORD_BYTES + 1)?],
        )
        .await?;
    assert_eq!(rotated.load_key(KEY).await, Err(StoreError::InvalidRecord));
    Ok(())
}

async fn assert_denied(store: &PostgresTicketStore) {
    assert_eq!(store.authorize_key(KEY).await, Err(StoreError::Denied));
    assert_eq!(store.load_key(KEY).await, Err(StoreError::Denied));
    assert_eq!(
        store.exchange_key(KEY, None, b"unauthorized").await,
        Err(StoreError::Denied)
    );
}
