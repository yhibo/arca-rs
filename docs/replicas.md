# Share WSAA tickets across replicas

[Getting started](../README.md) · [Credentials and recovery](security.md) · [TicketStore contract](../src/auth/shared.rs)

WSAA can reject a second login while an earlier ticket is valid. A lock alone cannot recover that ticket after a restart. Use one authoritative, durable store across all processes that share a signing certificate, environment and WSAA service. See [ARCA’s WSAA manual, §10.6](https://www.arca.gob.ar/ws/WSAA/WSAAmanualDev.pdf#page=32).

## Bind each client

Implement `auth::TicketStore` in your application. The [builder](../src/client.rs) accepts an `Arc<dyn TicketStore>` and a dedicated random 32-byte encryption key. Load the same key from a secret manager on every replica in the group. Separate environments and clear your source buffer after building the client.

```rust
let client = Client::builder()
    .identity(represented_cuit, credentials)
    .shared_tickets(store, &key)
    .build()?;
```

Use `TicketScope::storage_key()` unchanged as the row key. It covers the environment, signing leaf certificate and logical WSAA audience. All represented CUITs in that scope coordinate through one row. Check the caller’s authority for each represented CUIT independently, including on memory hits. Maintain these grants against the [service associations](security.md#choose-the-identity-first).

## Implement the PostgreSQL operations

The following SQL illustrates an application adapter. Provision a scope and its grants through a restricted administrative path. Bind each adapter to an authenticated application principal and its deployment’s key generation. Resolve `scope.represented_cuit()` to a private identity ID. Never accept those IDs or the active generation from request parameters.

```sql
CREATE TABLE wsaa_scope (
    scope_key bytea PRIMARY KEY CHECK (octet_length(scope_key) = 32),
    generation bigint NOT NULL,
    enabled boolean NOT NULL DEFAULT false
);
CREATE TABLE wsaa_grant (
    scope_key bytea REFERENCES wsaa_scope,
    principal_id uuid,
    represented_id uuid,
    PRIMARY KEY (scope_key, principal_id, represented_id)
);
CREATE TABLE wsaa_ticket (
    scope_key bytea PRIMARY KEY REFERENCES wsaa_scope,
    sealed bytea NOT NULL
);
```

Start each method in its own short transaction on the primary. Run this check first for `authorize`, `load` and `compare_exchange`. Require one row or roll back with `StoreError::Denied`. [Shared row locks](https://www.postgresql.org/docs/current/explicit-locking.html#LOCKING-ROWS) hold the grant and generation steady through that transaction. For `authorize`, commit here.

```sql
SELECT 1 FROM wsaa_scope s JOIN wsaa_grant g USING (scope_key)
WHERE s.scope_key = $1 AND s.enabled AND s.generation = $2
  AND g.principal_id = $3 AND g.represented_id = $4
FOR SHARE OF s, g;
```

For `load`, bind the same key and `auth::MAX_RECORD_BYTES` (8 MiB). Return `Ok(None)` only for an absent row. A present row with a null result means `InvalidRecord`. Keep each statement’s parameter list separate.

```sql
SELECT CASE WHEN octet_length(sealed) BETWEEN 1 AND $2 THEN sealed END
FROM wsaa_ticket WHERE scope_key = $1;
```

For `compare_exchange`, bind the key and replacement bytes. Choose exactly one statement. With `Some(expected)`, bind the exact prior bytes as the third parameter. Reject oversized records before writing.

```sql
-- None
INSERT INTO wsaa_ticket (scope_key, sealed) VALUES ($1, $2)
ON CONFLICT (scope_key) DO NOTHING RETURNING 1;

-- Some(expected)
UPDATE wsaa_ticket SET sealed = $2
WHERE scope_key = $1 AND sealed = $3 RETURNING 1;
```

Commit before returning. One row from [INSERT](https://www.postgresql.org/docs/current/sql-insert.html) or [UPDATE](https://www.postgresql.org/docs/current/sql-update.html) means `Ok(true)`. A lost race means `Ok(false)`. Bound pool acquisition, lock waits, statements and commit. Map database failures and ambiguous commits to `Unavailable`. Never hold a transaction across a network call to ARCA.

## Handle contention and recovery

The SDK reuses a valid ticket or reserves a login with a durable compare-and-exchange. Only the winner contacts WSAA. It publishes the result against that exact reservation before using the ticket. Other processes can poll up to 20 more times at 50 ms intervals, plus storage latency.

| Outcome | Action |
|---|---|
| `CoolingDown` | Honor `retry_after`. Keep clocks synchronized. |
| `Pending` | Check whether another worker is still running. A crash or lost WSAA reply may leave a reservation even after ticket issuance. Never take it over on a timer. |
| `Denied` or `Unavailable` | Check the grant, deployment generation and storage service. Keep shared mode enabled. |
| `Conflict`, `InvalidRecord` or `Blocked` | Stop the affected scope. Investigate publication, key, deployment and authorization history. Rebuilding a client cannot clear a persistent block. |

Keep the [encrypted records](../src/auth/shared/record.rs) opaque. Never log bind values, evict rows or restore stale state into service. Authentication cannot detect replay of older valid bytes for the same scope. Budget all AES-GCM encryptions across replicas, including losing reservations, below [NIST’s 2³² limit per key, §8.3](https://nvlpubs.nist.gov/nistpubs/legacy/sp/nistspecialpublication800-38d.pdf#page=29).

For key rotation, stop new work and drain every client, including background login tasks. Disable affected scopes, resolve uncertain attempts and establish that old tickets and cooldowns have expired. Under administrative control, move retired records out of the active table and advance the generation atomically. Rebuild clients with the new key and generation before re-enabling traffic. A certificate change creates a different scope and requires fresh grant checks.

## Keep invoice recovery separate

The application decides when identification is required. Use [`Buyer`](../src/invoice.rs) for DNI, CUIT, CUIL or CDI. `Buyer::unidentified()` (99/0) is limited to homologación. For a production Factura C goods sale, use `Buyer::unidentified_for(issue_date, total)` only after checking that identification is unnecessary. The decision is bound to the date and full amount. The implemented rule covers dates from July 1, 2026 and totals below ARS 10,000,000. Include CUIT when requested for an income tax deduction and check any special requirements. See [RG 5866/2026](https://www.boletinoficial.gob.ar/detalleAviso/primera/343656/20260629). Persist the original buyer, any explicit exception and the intent securely before sending. Serialize numbering by environment, issuer, point of sale and invoice type.

After an uncertain write, cancellation or restart, reconstruct `InvoiceC::products_for` with the original details and call `reconcile`. Only `Confirmed` establishes a match. Investigate conflicts and keep unresolved attempts pending. A shared ticket gives no protection against duplicate invoices.

Review the [store tests](../src/auth/shared/tests.rs), [process tests](../src/auth/shared/process_tests.rs) and [invoice fixtures](../src/invoice/tests.rs). Test the adapter separately against PostgreSQL, including lost commits, simultaneous reservations and revocation on a warm cache.
