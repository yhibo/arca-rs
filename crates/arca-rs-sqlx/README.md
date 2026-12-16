# arca-rs-sqlx · PostgreSQL with SQLx

[Español](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-sqlx/README.es.md) · [Implementation](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-sqlx/src/lib.rs) · [Database contract](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-sqlx/src/postgres.rs) · [crates.io](https://crates.io/crates/arca-rs-sqlx) · [docs.rs](https://docs.rs/arca-rs-sqlx/)

Use your SQLx 0.9.1 `PgPool` to share encrypted WSAA tickets between processes. This adapter requires **Rust 1.94** or later. The SDK and [deadpool adapter](https://crates.io/crates/arca-rs-postgres) support Rust 1.90.

Choose TLS for PostgreSQL independently of the SDK’s RustCrypto and rustls defaults. The example below selects SQLx’s `tls-native-tls`, which can require system libraries such as OpenSSL.

```toml
[dependencies]
arca-rs = { version = "0.2.0", default-features = false }
arca-rs-sqlx = "0.2.0"
sqlx = { version = "0.9.1", default-features = false, features = ["postgres", "runtime-tokio", "uuid", "tls-native-tls"] }
```

1. Apply the [shared migration](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-postgres/migrations/0001_wsaa.sql) once as a separate owner. Follow the [grant procedure](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-postgres/README.md) to provision the exact scope, key generation and represented party.
2. Pass a primary-only `PgPool` with the restricted runtime role. Use a dedicated pool if the existing role differs. Tokio needs I/O and timers. For TCP, choose [`PgSslMode::VerifyFull`](https://docs.rs/sqlx/0.9.1/sqlx/postgres/enum.PgSslMode.html) with a trusted root. The caller creates the pool. Turn off [statement logging](https://docs.rs/sqlx/0.9.1/sqlx/postgres/struct.PgConnectOptions.html#method.disable_statement_logging) before opening connections and prevent server logs from collecting bound values.
3. Build `Representation` from a trusted mapping of principal and represented UUIDs. The CUIT check runs locally. The [tested Rust example](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-sqlx/src/lib.rs) returns `Arc<dyn TicketStore>` for the SDK’s [shared ticket flow](https://github.com/yhibo/arca-rs/blob/main/docs/replicas.md). Keep the encryption key outside PostgreSQL.

Every call rechecks access under a five-second total deadline. Missing records, lost races, denied access and database failures have distinct outcomes. A commit error can leave the result uncertain. Keep logins stopped while the store is unavailable. Coordinate fiscal numbering separately.

## Deployment checklist

`SqlxTicketStore::new` returns `ConfigError` for nil UUIDs or unverified network settings. For Unix sockets, use an absolute path in a private directory. Supply a dedicated, immutable pool with no connections from another role. Use a writable primary. A TLS-terminating proxy must also encrypt the PostgreSQL connection. Changed roles and direct table privileges prevent operation.

On failover, fence the old primary, confirm WAL replay and open a new pool. Read the record before deciding whether renewal is necessary. After WAL loss or a stale restore, disable the scope and follow the [recovery guide](https://github.com/yhibo/arca-rs/blob/main/docs/replicas.md) before resuming. Exercise expiration, rotation, restore and capacity with the limits of your deployment. Keep tickets, SQL values, keys and connection strings out of logs.

## Verification

Run these checks from the [repository root](https://github.com/yhibo/arca-rs).

```sh
cargo test --locked -p arca-rs-sqlx
cargo clippy --locked -p arca-rs-sqlx --all-targets -- -D warnings
cargo doc --locked -p arca-rs-sqlx --no-deps
cargo test --locked -p arca-rs-sqlx --lib -- --ignored --test-threads=1
```

The last command requires Unix, an unprivileged user, OpenSSL 3 or newer and matching `postgres`, `pg_ctl`, `initdb` and `pg_basebackup` on PATH. Tests use private temporary directories, synthetic records and a loopback TLS connection. They exercise permissions, rotation, process races, certificates, lock contention and replica recovery after a missing commit acknowledgement. No fiscal credentials are required.

The contention test uses four pooled connections and 100 attempts to create the same record. Exactly one must win. It also cancels a queued request and revokes access while connections are open. This checks adapter consistency. Measure capacity and latency separately with your own network, proxy, pool limits and replication policy.
