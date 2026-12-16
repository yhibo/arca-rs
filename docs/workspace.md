# Integrating the arca-rs packages

[Español](workspace.es.md) · [Services](services.md) · [Operation evidence](coverage.md) · [Build requirements](../CONTRIBUTING.md#prepare-a-checkout)

Use Rust 1.90 or later with the [SDK](https://crates.io/crates/arca-rs), the [CLI](https://crates.io/crates/arca-rs-cli) and the companion libraries. The [SQLx adapter](../crates/arca-rs-sqlx/README.md) and full workspace builds require Rust 1.94. The PostgreSQL adapters share a migration and can be installed independently. Start with the [quick start](../README.md#get-started) or try the offline walkthrough below.

[Setup and permissions](enrollment.md) · [Special regimes](regimes.md) · [Agriculture](agriculture.md) · [Customs](customs.md) · [Tax and SETI](tax.md)

## Select the smallest set of dependencies

For an application that prepares drafts, authorizes a Factura C and prints receipts, add these dependencies from crates.io to `Cargo.toml`. Omit any packages you do not use.

```toml
[dependencies]
arca-rs = { version = "0.2.0", default-features = false, features = ["documents"] }
arca-rs-invoicing = "0.2.0"
arca-rs-pdf = "0.2.0"
```

The SDK includes WSAA and WSFEv1 with defaults disabled. `documents` exposes `Receipt::document`. To print authorizations from another system, use `arca-rs-documents` and `arca-rs-pdf` on their own. They require neither the SDK nor TLS or a database. Cargo [unifies features](https://doc.rust-lang.org/cargo/reference/features.html#feature-unification) of shared dependencies. Inspect the graph with `cargo tree -e features -i arca-rs`. The SDK and CLI default to RustCrypto and rustls without OpenSSL or a C compiler. The [provider selection](dependencies.md#choosing-a-cryptographic-provider) for TLS and WSAA signing gives `openssl` precedence over `aws-lc-rs`.

## Recover a sector operation

[arca-rs-workflows](../crates/arca-rs-workflows/README.md) prepares typed reads and compares a previous operation. Enable `agriculture`, `tax` or `invoicing` by service. Without features, `Change` checks the scope and revision of one pending operation in memory. Persist state in your application before sending. After a lost response, reconcile by query or leave the case pending.

## If the response is lost

1. Save the original request, environment, issuer, outlet, voucher type and number. Block resubmission while the outcome is uncertain.
2. Run `arca preflight homologation wsfev1 FECAESolicitar`. The [CLI](../tools/arca-rs-cli/README.md) reads a local catalog and returns `recovery.read_candidates`. Here it suggests `FECompConsultar`. Check permissions and scope before reading.
3. For a batch, prepare a read per number with `Batch::lookup` and compare the reply using `Batch::recovery_status`. Keep observations. Review any conflicting data and leave an empty lookup pending. Track reported CAEA usage separately from code validity.
4. Recovery guidance covers all 234 operations with possible side effects. There are candidate reads for 168 and manual review for 66. The catalog never retries a submission. Sector workflows have their own state and scope requirements.

### Reconstruct CAEA state after restart

Save the intent and typed request before transmission. Keep an independent manifest with the issuer, environment, point, grant, permission revision and expected record count. To restore a half-month, pass the archived data to [`Grant::restore`](../crates/arca-rs-invoicing/src/caea/replay.rs) under the same exclusive lock. Each `Record` carries the revalidated draft and original request or the no-activity declaration. A handoff counts as one additional entry.

The SDK compares full requests. Confirmed entries require a matching response or lookup. Missing confirmations leave entries pending. If a record is missing, a grant changes or content differs, investigate before proceeding. Never replace a failed restore with an empty journal. Your application stores the archive and guarantees integrity and freshness. [Restart tests](../crates/arca-rs-invoicing/tests/workflows/replay.rs).

## From sale to receipt

1. **Identify the recipient.** The [registry adapter](../crates/arca-rs-registry/README.md) reports matches, missing records and partial responses. Leave ambiguous identities or insufficient VAT evidence for the application that knows the customer to resolve.
2. **Prepare a draft.** [Invoicing](../crates/arca-rs-invoicing/README.md) checks amounts, rates, currency, dates and references. Review the totals before assigning a number. The package's `specialized` feature adds support for preparing selected MTXCA, export E, tourism T and MiPyME credit requests. Check the guide for supported variants.
3. **Reserve and persist.** Serialize numbering by environment, issuer, point of sale and voucher type. Persist an operation key, the number and the request before sending it. Reading the latest number alone exposes a race between processes. The [PostgreSQL adapter](../crates/arca-rs-postgres/README.md) shares WSAA tickets. The sales system owns number reservations.
4. **Reconcile.** If the connection drops after submission, retain the uncertain state and query the reserved number. Compare the original fields. A conflict needs review. With `InvoiceC`, persist the approved or reconciled receipt before calling `receipt.document()?`.
5. **Print or reprint.** The [document](../crates/arca-rs-documents/README.md) holds the QR data. The [PDF renderer](../crates/arca-rs-pdf/README.md) accepts additional presentation data. Save the environment, template version and commercial data separately. On file generation failure, retry only the rendering step.
6. **Check a voucher where appropriate.** [WSCDC](../crates/arca-rs-checks/README.md) accepts a check in pesos prepared from a CAE or CAEA document or manual CAI data. Local QR decoding verifies structure. Querying the service requires an explicit call and permissions. Replies that disagree with the request remain unconfirmed. CAE and CAEA in foreign currencies have an opt-in constructor with local checks of the original amount. Sandbox acceptance remains unconfirmed.

## Reproducible walkthrough

Install the CLI once from crates.io. The next four commands run offline without a profile. The sample uses ARCA’s public QR example and is marked as a sample. Choose a new output path and use `58` or `a4` for other paper sizes.

```sh
cargo install arca-rs-cli --locked
arca manifest wsfev1 ws_sr_padron_a13
arca status wsfev1 FECAESolicitar
arca preflight homologation wsfev1 FECAESolicitar
arca invoice sample --paper 80 --output sample.pdf
```

### Run the repository tests

From the repository root, fetch dependencies once, then run the checks offline. The PDF example writes to a temporary directory.

```sh
cargo fetch --locked
cargo test --frozen -p arca-rs-cli --features checks --test commands
cargo test --frozen -p arca-rs-workflows --all-features
out=$(mktemp -d)
cargo run --frozen --quiet -p arca-rs-pdf --example receipt -- 80 > "$out/sample.pdf"
cargo test --frozen -p arca-rs --no-default-features --features documents --lib invoice::
cargo test --frozen -p arca-rs-invoicing --features specialized
cargo test --frozen -p arca-rs-checks -p arca-rs-registry
```

The [CLI](../tools/arca-rs-cli/README.md) also checks PEM files, generates certificate requests and processes QR batches. Its `openssl` feature enables PFX, chain checks and rotation. Keep keys, output and receipts outside the repository. Avoid logging QR contents. They can identify the parties and omit the environment.

## What the evidence establishes

Local tests use synthetic data. The [matrix](coverage.md) records which methods have been called in homologación and what evidence was obtained. A successful status check applies to that method alone. Validate each new workflow with the relevant roles and tax regime before deploying. Review commercial fields, the physical print medium and applicable requirements before adopting a PDF layout.

## Time-bounded reads

Automatic retries are restricted to 18 reviewed WSFEv1 reads. Check `ReadPolicy::supports_retry::<R>()` before opting in. For other SOAP reads use a single attempt. A WSRGIVA batch consultation can trigger a digital notification and is excluded even from single-attempt reads.

Enable `resilience` on `arca-rs` and use `ReadPolicy::new(3, Duration::from_secs(8), Duration::from_millis(200))?` for up to three attempts in eight seconds. The delay increases from 200 to 400 ms. The deadline includes preparation, WSAA and backoff. `policy.execute(&client, &request).await` rejects writes before authentication. `policy.observe` also accepts a synchronous callback that receives only attempt metadata. Correlate events using an opaque identifier and avoid blocking the runtime.

With `ReadPolicy::observe`, each attempt reports `ticket_elapsed` and `ticket_source`. Distinguish an in-memory hit, a restored shared ticket and a WSAA login. A duration with no source indicates an unsuccessful or interrupted acquisition. Correlate attempts with an opaque application trace ID. Keep CUITs, tickets and SOAP bodies out of logs.

The policy retries connection failures, transfer errors, read timeouts and HTTP 502 or 504. It stops on preparation errors, SOAP faults, 429, 503 or a typed business reply. Cancelling prevents further attempts. A shared WSAA login already in flight can finish. `Client::execute` retains its single-send behavior. SETI has its own client.

## Technical references

[RFC 9110, §9.2.2](https://www.rfc-editor.org/rfc/rfc9110.html#section-9.2.2) · [RFC 6585, §4](https://www.rfc-editor.org/rfc/rfc6585.html#section-4) · [Tokio timeout_at](https://docs.rs/tokio/latest/tokio/time/fn.timeout_at.html)
