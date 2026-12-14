//! SQLx contract against a fresh, private PostgreSQL Unix socket.
use super::*;
use sqlx::{
    ConnectOptions,
    postgres::{PgConnectOptions, PgPoolOptions, PgSslMode},
};
use std::{env, fs::Permissions, os::unix::fs::PermissionsExt, process::Command, time::Duration};
use tempfile::{Builder, TempDir};

const SCOPE: [u8; 32] = [0x42; 32];
const ROTATE: &str = "SELECT arca_wsaa.retire_generation($1, 1)";
const PRINCIPAL: Uuid = Uuid::from_u128(1);
const ISSUER: Uuid = Uuid::from_u128(2);
const SECOND_ISSUER: Uuid = Uuid::from_u128(3);
type TestResult = Result<(), Box<dyn std::error::Error>>;

fn isolated(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut process = Command::new(program);
    process
        .env_clear()
        .env("PATH", env::var_os("PATH").expect("PATH"));
    process
}

mod contention;
mod failover;
mod processes;
mod tls;

const LOCAL: &str =
    "-c listen_addresses='' -c unix_socket_directories=. -c unix_socket_permissions=0700";
struct Server(TempDir, u16);

impl Server {
    fn empty(port: u16) -> Self {
        let dir = Builder::new()
            .permissions(Permissions::from_mode(0o700))
            .prefix("arca-sqlx-")
            .tempdir_in("/tmp")
            .expect("private socket directory");
        Self(dir, port)
    }

    fn initialize(port: u16) -> Self {
        let server = Self::empty(port);
        let init = isolated("initdb")
            .args(["-U", "fixture_admin", "-E", "UTF8", "--no-locale"])
            .args(["--auth-host=reject", "--auth-local=trust", "--no-sync"])
            .arg("-D")
            .arg(server.0.path())
            .output()
            .expect("local initdb");
        assert!(init.status.success(), "initdb failed");
        server
    }

    fn start() -> Self {
        let server = Self::initialize(5432);
        server.launch(LOCAL);
        server
    }

    fn launch(&self, options: &str) {
        let startup = self
            .control()
            .arg("-l")
            .arg(self.0.path().join("server.log"))
            // pg_ctl passes one string of server options after -o.
            .args(["-o", options, "start"])
            .output()
            .expect("local pg_ctl");
        assert!(startup.status.success(), "PostgreSQL startup failed");
    }

    fn control(&self) -> Command {
        let mut process = isolated("pg_ctl");
        process.args(["-w", "-t", "30", "-D"]).arg(self.0.path());
        process
    }

    async fn connect(&self, role: &str) -> sqlx::Result<PgPool> {
        connect_socket(self.0.path(), self.1, role).await
    }
}

async fn connect_socket(dir: &std::path::Path, port: u16, role: &str) -> sqlx::Result<PgPool> {
    let options = PgConnectOptions::new_without_pgpass()
        .socket(dir)
        .port(port)
        .disable_statement_logging()
        .database("postgres")
        .username(role)
        .ssl_mode(PgSslMode::Disable);
    PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(Duration::from_secs(5))
        .connect_with(options)
        .await
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.control().args(["-m", "immediate", "stop"]).output();
    }
}

fn adapter(pool: &PgPool, principal: Uuid, issuer: Uuid, generation: u32) -> SqlxTicketStore {
    let identity = Representation {
        principal_id: principal,
        represented_id: issuer,
        // Public QR specification example. Only the opaque IDs reach PostgreSQL.
        cuit: "30000000007".parse().expect("public QR example"),
    };
    SqlxTicketStore::new(pool.clone(), identity, NonZeroU32::new(generation).unwrap())
        .expect("valid test configuration")
}

async fn install(admin: &PgPool) -> sqlx::Result<()> {
    let socket_only: bool = sqlx::query_scalar("SELECT inet_server_addr() IS NULL")
        .fetch_one(admin)
        .await?;
    assert!(socket_only);
    let mut tx = admin.begin().await?;
    sqlx::raw_sql(
        "CREATE ROLE fixture_owner NOLOGIN;
         CREATE ROLE app LOGIN;
         CREATE ROLE outsider LOGIN;
         GRANT CREATE ON DATABASE postgres TO fixture_owner;
         SET LOCAL ROLE fixture_owner;",
    )
    .execute(&mut *tx)
    .await?;
    sqlx::raw_sql(MIGRATION).execute(&mut *tx).await?;
    sqlx::raw_sql(
        "GRANT USAGE ON SCHEMA arca_wsaa TO app, outsider;
         GRANT EXECUTE ON FUNCTION arca_wsaa.read_ticket, arca_wsaa.authorized,
             arca_wsaa.compare_exchange TO app, outsider;",
    )
    .execute(&mut *tx)
    .await?;
    tx.commit().await
}

async fn grant(admin: &PgPool, issuer: Uuid) -> sqlx::Result<()> {
    sqlx::query("INSERT INTO arca_wsaa.grants VALUES ($1, 'app', $2, $3)")
        .bind(SCOPE.as_slice())
        .bind(PRINCIPAL)
        .bind(issuer)
        .execute(admin)
        .await?;
    Ok(())
}

async fn denied(store: &SqlxTicketStore) {
    assert_eq!(store.authorize_key(SCOPE).await, Err(StoreError::Denied));
    assert_eq!(store.load_key(SCOPE).await, Err(StoreError::Denied));
    assert_eq!(
        store.exchange_key(SCOPE, None, b"blocked").await,
        Err(StoreError::Denied)
    );
}

fn sqlstate(error: sqlx::Error, expected: &str) {
    let code = error.as_database_error().and_then(|e| e.code());
    assert_eq!(code.as_deref(), Some(expected));
}

async fn privileges(worker: &PgPool) {
    for statement in [
        "SELECT * FROM arca_wsaa.tickets",
        "SELECT * FROM arca_wsaa.retired",
        "DELETE FROM arca_wsaa.grants WHERE false",
        "UPDATE arca_wsaa.scopes SET enabled = true WHERE false",
        "SELECT arca_wsaa.retire_generation(NULL, 1)",
    ] {
        sqlstate(
            sqlx::query(statement).execute(worker).await.unwrap_err(),
            "42501",
        );
    }
}

async fn race<'a>(
    left: &SqlxTicketStore,
    right: &SqlxTicketStore,
    prior: Option<&[u8]>,
    values: [&'a [u8]; 2],
) -> Result<&'a [u8], StoreError> {
    let (a, b) = tokio::join!(
        left.exchange_key(SCOPE, prior, values[0]),
        right.exchange_key(SCOPE, prior, values[1])
    );
    let winner = match (a?, b?) {
        (true, false) => values[0],
        (false, true) => values[1],
        _ => panic!("exactly one writer must win"),
    };
    assert_eq!(right.load_key(SCOPE).await?.as_deref(), Some(winner));
    Ok(winner)
}

async fn deferred_failure(admin: &PgPool, store: &SqlxTicketStore, current: &[u8]) -> TestResult {
    // The statement returns true, but its deferred trigger rejects COMMIT.
    sqlx::raw_sql(
        "CREATE FUNCTION abort_write() RETURNS trigger LANGUAGE plpgsql AS $$
             BEGIN RAISE EXCEPTION 'fixture rollback'; END $$;
         CREATE CONSTRAINT TRIGGER rollback_write AFTER UPDATE ON arca_wsaa.tickets
             DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION abort_write();",
    )
    .execute(admin)
    .await?;
    assert_eq!(
        store.exchange_key(SCOPE, Some(current), b"rollback").await,
        Err(StoreError::Unavailable)
    );
    sqlx::query("DROP TRIGGER rollback_write ON arca_wsaa.tickets")
        .execute(admin)
        .await?;
    assert_eq!(store.load_key(SCOPE).await?.as_deref(), Some(current));
    Ok(())
}

async fn retire(admin: &PgPool) -> sqlx::Result<i64> {
    sqlx::query_scalar(ROTATE)
        .bind(SCOPE.as_slice())
        .fetch_one(admin)
        .await
}

async fn rotation(admin: &PgPool, worker: &PgPool, current: &[u8]) -> TestResult {
    let old = adapter(worker, PRINCIPAL, ISSUER, 1);
    sqlstate(retire(admin).await.unwrap_err(), "P0002");
    let mut lock = admin.begin().await?;
    sqlx::query("UPDATE arca_wsaa.scopes SET enabled = false")
        .execute(&mut *lock)
        .await?;
    assert_eq!(old.authorize_key(SCOPE).await, Err(StoreError::Unavailable));
    lock.commit().await?;
    denied(&old).await;
    assert_eq!(retire(admin).await?, 2);
    sqlstate(retire(admin).await.unwrap_err(), "P0002");
    let archived: Vec<u8> =
        sqlx::query_scalar("SELECT sealed FROM arca_wsaa.retired WHERE generation = 1")
            .fetch_one(admin)
            .await?;
    assert_eq!(archived, current);
    let new = adapter(worker, PRINCIPAL, ISSUER, 2);
    denied(&new).await;
    sqlx::query("UPDATE arca_wsaa.scopes SET enabled = true")
        .execute(admin)
        .await?;
    denied(&old).await;
    assert_eq!(new.load_key(SCOPE).await?, None);
    assert!(new.exchange_key(SCOPE, None, b"fresh").await?);

    // Simulate a bad restore. read_ticket filters the oversized payload in SQL.
    sqlx::query("ALTER TABLE arca_wsaa.tickets DROP CONSTRAINT tickets_sealed_check")
        .execute(admin)
        .await?;
    sqlx::query("UPDATE arca_wsaa.tickets SET sealed = repeat('x', $1)::bytea")
        .bind(i32::try_from(arca_rs::auth::MAX_RECORD_BYTES + 1)?)
        .execute(admin)
        .await?;
    assert_eq!(new.load_key(SCOPE).await, Err(StoreError::InvalidRecord));
    Ok(())
}

#[tokio::test]
#[ignore = "requires initdb, pg_ctl and postgres on PATH and a non-root user"]
async fn postgres_contract() -> TestResult {
    if isolated_test("postgres::postgres_contract")? {
        return Ok(());
    }
    let server = Server::start();
    let admin = server.connect("fixture_admin").await?;
    install(&admin).await?;
    let first = server.connect("app").await?;
    let second = server.connect("app").await?;
    let outsider = server.connect("outsider").await?;
    privileges(&first).await;
    let writer = adapter(&first, PRINCIPAL, ISSUER, 1);
    let peer = adapter(&second, PRINCIPAL, ISSUER, 1);
    sqlx::query("INSERT INTO arca_wsaa.scopes VALUES ($1, 1, true)")
        .bind(SCOPE.as_slice())
        .execute(&admin)
        .await?;
    denied(&writer).await;
    grant(&admin, ISSUER).await?;
    writer.authorize_key(SCOPE).await?;
    assert_eq!(writer.load_key(SCOPE).await?, None);
    assert_eq!(writer.load_key([0; 32]).await, Err(StoreError::Denied));
    denied(&adapter(&outsider, PRINCIPAL, ISSUER, 1)).await;
    denied(&adapter(&first, Uuid::from_u128(4), ISSUER, 1)).await;
    let alternate = adapter(&first, PRINCIPAL, SECOND_ISSUER, 1);
    denied(&alternate).await;

    let initial = race(&writer, &peer, None, [b"one", b"two"]).await?;
    let current = race(&writer, &peer, Some(initial), [b"three", b"four"]).await?;
    assert!(!writer.exchange_key(SCOPE, Some(initial), b"stale").await?);
    assert!(!writer.exchange_key(SCOPE, None, b"duplicate").await?);
    grant(&admin, SECOND_ISSUER).await?;
    assert_eq!(alternate.load_key(SCOPE).await?.as_deref(), Some(current));
    sqlx::query("DELETE FROM arca_wsaa.grants WHERE represented_id = $1")
        .bind(SECOND_ISSUER)
        .execute(&admin)
        .await?;
    denied(&alternate).await;
    deferred_failure(&admin, &writer, current).await?;
    first.close().await;
    assert_eq!(writer.load_key(SCOPE).await, Err(StoreError::Unavailable));
    let fresh = server.connect("app").await?;
    let reopened = adapter(&fresh, PRINCIPAL, ISSUER, 1);
    assert_eq!(reopened.load_key(SCOPE).await?.as_deref(), Some(current));
    rotation(&admin, &fresh, current).await?;
    for pool in [second, outsider, fresh, admin] {
        pool.close().await;
    }
    Ok(())
}

fn isolated_test(name: &str) -> std::io::Result<bool> {
    // SQLx reads PGOPTIONS even with new_without_pgpass(). Isolate this one
    // test rather than mutating process-wide settings shared by the runner.
    if env::vars_os().any(|(name, _)| name.as_encoded_bytes().starts_with(b"PG")) {
        let result = isolated(env::current_exe()?)
            .args(["--ignored", "--exact", name])
            .status()?;
        assert!(result.success());
        return Ok(true);
    }
    Ok(false)
}

async fn provision(server: &Server) -> sqlx::Result<PgPool> {
    let admin = server.connect("fixture_admin").await?;
    install(&admin).await?;
    sqlx::query("INSERT INTO arca_wsaa.scopes VALUES ($1, 1, true)")
        .bind(SCOPE.as_slice())
        .execute(&admin)
        .await?;
    grant(&admin, ISSUER).await?;
    Ok(admin)
}
