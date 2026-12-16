# arca-rs-postgres

English | [Español](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-postgres/README.es.md) · [crates.io](https://crates.io/crates/arca-rs-postgres) · [docs.rs](https://docs.rs/arca-rs-postgres/)

Share encrypted WSAA tickets across processes with one PostgreSQL primary. Each call checks the current representation grant and deployment generation. The SDK handles authentication, encryption and renewal. Coordinate invoice numbers and retries separately.

## Install from crates.io

Use Rust 1.90 or later, Tokio with timers, a dedicated PostgreSQL pool and a trusted mapping between application identities and represented CUITs. The default `deadpool` feature includes the driver.

```toml
[dependencies]
arca-rs = { version = "0.2.0", default-features = false }
arca-rs-postgres = "0.2.0"
deadpool-postgres = "0.15"
```

If you already use SQLx, install [`arca-rs-sqlx`](https://crates.io/crates/arca-rs-sqlx) instead. It reuses `Representation` and `MIGRATION` with `deadpool` disabled.

## Provision

1. Run [the migration](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-postgres/migrations/0001_wsaa.sql) once inside a transaction as a dedicated non-login owner, for example with `SET LOCAL ROLE`. The crate exports the same text as `MIGRATION`. Use a database with restrictive default privileges and a writable primary. Never run migrations on the request path.
2. Grant only schema usage and runtime function execution to the service login. Keep table access, schema creation, role management and rotation with trusted administrators. The functions check `SESSION_USER`. Use separate database logins for mutually untrusted deployments.

```sql
GRANT USAGE ON SCHEMA arca_wsaa TO app_worker;
GRANT EXECUTE ON FUNCTION arca_wsaa.authorized,
    arca_wsaa.read_ticket, arca_wsaa.compare_exchange TO app_worker;
```

3. Each application principal and represented CUIT has a private, immutable UUID from your identity directory. Verify the official association before granting access. Bind these IDs, the matching CUIT and generation in trusted server code. Never take them directly from request parameters. All principals sharing one database login must trust the application to enforce this mapping.
4. Provision the opaque `TicketScope::storage_key()` once per environment, signing certificate and logical WSAA service. An administrative tool can capture this key in `TicketStore::authorize` while returning `Denied`. The [SDK implementation](https://github.com/yhibo/arca-rs/blob/v0.2.0/src/auth/shared.rs) specifies the derivation. Keep the same row when adding another represented identity. Bind each SQL statement separately in one transaction. The first and third statements take the scope key and generation. The second takes the key and the two UUIDs. Start with generation 1.

```sql
INSERT INTO arca_wsaa.scopes (scope_key, generation) VALUES ($1, $2);
INSERT INTO arca_wsaa.grants (scope_key, login_role, principal_id, represented_id)
    VALUES ($1, 'app_worker', $2, $3);
UPDATE arca_wsaa.scopes SET enabled = true
    WHERE scope_key = $1 AND generation = $2;
```

## Bind the client

Use an authenticated, primary-only pool built with `deadpool_postgres::Manager`. For network connections require TLS with certificate and hostname verification. The pool and connector remain under application control. Use dedicated connections with server timeouts. Keep database and driver bind-value logging disabled.

```rust
use std::{num::NonZeroU32, sync::Arc};
use arca_rs::{Client, Credentials, Error, auth::TICKET_KEY_BYTES};
use arca_rs_postgres::{Pool, PostgresTicketStore, Representation};

fn replica(pool: Pool, grant: Representation, generation: NonZeroU32,
           credentials: Credentials, key: &[u8; TICKET_KEY_BYTES]) -> Result<Client, Error> {
    let builder = Client::builder().identity(grant.cuit.clone(), credentials);
    let store = PostgresTicketStore::new(pool, grant, generation);
    builder.shared_tickets(Arc::new(store), key).build()
}
```

The example selects homologación. Use separate grants, credentials, encryption keys and pools for production. Enable `production` on the SDK and opt in on its builder only for authorized deployments. Load a dedicated random 32-byte key from secret storage and clear your input buffer after construction.

## Failure and rotation

Each operation uses a short read-committed transaction with shared locks on the scope and grant. The adapter bounds lock waits at one second, statements at three and the whole call at five including pool access and commit. No database transaction spans a WSAA request.

- `Denied` means the CUIT, role, grant, enabled status or generation does not match. Revocation affects subsequent calls, including warm-cache checks.
- `Unavailable` includes commit failures and lost responses. Check durable state before recovery. A compare-and-exchange returning `false` means another value won.
- `InvalidRecord` requires investigation. Never delete, expire or replay rows. Do not fall back to independent logins. See [recovery and key limits](https://github.com/yhibo/arca-rs/blob/main/docs/replicas.md).

Stop and drain workers, disable the affected scopes and resolve outstanding reservations. After ticket and cooldown expiry, call `SELECT arca_wsaa.retire_generation($1, $2)` as owner with the scope and previous generation. It archives any encrypted row and increments the generation atomically. The scope stays disabled. Review grants, rebuild all clients with a fresh key and returned generation, then re-enable the scope. A new certificate needs a new scope.

## Verify

Run these checks from the [repository root](https://github.com/yhibo/arca-rs).

```sh
cargo test -p arca-rs-postgres
PATH="$(pg_config --bindir):$PATH" cargo test -p arca-rs-postgres --lib -- --ignored
```

The second command is opt-in. It requires PostgreSQL server tools on Unix and a non-root user. It creates a fresh private cluster on a Unix socket, without TCP, live credentials or ARCA traffic. Tests cover contention, permission changes, commit failure, locking, record limits and rotation. A simulated failed commit does not reproduce every possible network partition.

[PostgreSQL locks](https://www.postgresql.org/docs/current/explicit-locking.html#LOCKING-ROWS) · [SECURITY DEFINER](https://www.postgresql.org/docs/current/sql-createfunction.html#SQL-CREATEFUNCTION-SECURITY) · [ON CONFLICT](https://www.postgresql.org/docs/current/sql-insert.html) · [tokio-postgres](https://docs.rs/tokio-postgres/0.7.19/tokio_postgres/) · [deadpool-postgres](https://docs.rs/deadpool-postgres/0.15.0/deadpool_postgres/)

MIT OR Apache-2.0.
