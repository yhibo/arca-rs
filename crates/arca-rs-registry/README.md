# arca-rs-registry

English | [Español](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-registry/README.es.md) · [crates.io](https://crates.io/crates/arca-rs-registry) · [docs.rs](https://docs.rs/arca-rs-registry/)

Look up taxpayers, preserve each registry's original fields and match incomplete responses by identifier. Prepare requests and interpret typed replies offline, or send one authenticated read with an existing `arca_rs::Client`.

## Install from crates.io

Use Rust 1.90 or later. This adapter enables only the SDK’s `registry` feature. Add these dependencies to `Cargo.toml` for the examples.

```toml
[dependencies]
arca-rs = { version = "0.2.0", default-features = false, features = ["registry"] }
arca-rs-registry = "0.2.0"
```

## Prepare a query offline

```rust
use arca_rs::Cuit;
use arca_rs_registry::{Batch, Document, Lookup, MAX_BATCH_SIZE};

fn plan(ids: &[Cuit]) -> Result<(), arca_rs_registry::Error> {
    for group in ids.chunks(MAX_BATCH_SIZE) {
        let batch = Batch::new(group)?;
        assert!(batch.request().id_persona.len() <= group.len());
    }
    let document = Document::new("00123")?;
    assert_eq!(document.request().documento, "00123");
    if let Some(id) = ids.first() {
        let request = Lookup::new(id)?.a13_request();
        assert!(request.id_persona > 0);
    }
    Ok(())
}
```

| Data | Query | Match an existing response |
| --- | --- | --- |
| Constancia de inscripción v2 | `Lookup::registration` | `match_registration` |
| A4, A10, A13 v2 | `Lookup::a4`, `a10`, `a13` | `match_a4`, `match_a10`, `match_a13` |
| Constancia batch v2 | `Batch::execute` | `Batch::resolve` |
| A13 numeric document | `Document::execute` | `Candidates::from_response` |
| A100 named parameters | `Collection::execute` | `Collection::resolve` |

Each lookup verifies the returned person ID. Inspect `Record::source`, `status`, `timestamp` and `data` before using it. An inactive key, an unknown status and a rejection are distinct. Only the exact documented Constancia error with an identified rejection and no conflicting person data yields `NotFound`. Missing data and SOAP faults never imply absence.

An A13 document search preserves leading zeros and all candidate positions, including duplicates, invalid IDs and explicit nulls. Review zero, one or multiple results without automatically selecting a person. Keep each reply paired with its originating document because A13 omits it in the response. For formats other than ASCII digits use the lower-level service. A100 checks the echoed collection name and preserves original parameter fields and nils.

## Read a bounded batch

Use a client configured for the intended environment and represented identity. Each registry requires its own association. Homologación is the default. Production requires the SDK feature and explicit selection. Follow the [SDK credential guide](https://github.com/yhibo/arca-rs/blob/main/docs/security.md). Keep all identifiers, timestamps and returned fields out of logs.

```rust
use arca_rs::{Client, Cuit};
use arca_rs_registry::{Batch, BatchResult, Error};

async fn registrations(client: &Client, ids: &[Cuit]) -> Result<BatchResult, Error> {
    let batch = Batch::new(ids)?;
    batch.execute(client).await
}
```

Constancia 4.1 §3.3 allows up to 250 keys per call. The helper accepts 1–250 input positions before deduplication. Split larger inputs explicitly. `BatchResult::outcomes()` follows the original order, sharing one record for repeated inputs.

- `Matched` identifies a single row, including any individual rejection. Review its status and section errors.
- `Missing` means no row could be assigned safely. Inspect `unmatched()` for nulls, unidentifiable rows, unrelated IDs and conflicts.
- `Ambiguous` flags duplicate replies or incompatible IDs. No positional fallback or automatic retry occurs.

A missing result container, an invalid key or a mismatched individual record returns an error. SDK transport and protocol failures remain available through `Error::Service`.

## Read VAT evidence

`Record::vat()` interprets Constancia only. It requires an active identifier, a nonempty response timestamp, no section errors and consistent tax rows with the exact status `AC` shown in the manual. The supported signals are 20 in the simplified section and 30 or 32 in the general section. `Inference::Inferred` exposes the reported tax, optional period, source and timestamp. Validate the timestamp and freshness for your use case. Missing, contradictory or unsupported evidence yields `Unknown` with a reason.

This is a local inference. The codes identify registrations and cannot be used as WSFE recipient codes. Never assume final consumer status from missing data. Verify the applicable condition independently before invoicing.

## Verification

Run these checks from the [repository root](https://github.com/yhibo/arca-rs).

```sh
cargo test -p arca-rs-registry
cargo clippy -p arca-rs-registry --all-targets -- -D warnings
```

The tests use synthetic typed replies without credentials or traffic. They check ordering, duplicates, mixed results, limits, ambiguous documents, redaction and evidence. Live verification of these helpers remains pending. The [SDK evidence](https://github.com/yhibo/arca-rs/blob/main/docs/verification.md#registry-checks) covers specific underlying operations.

Official references reviewed on 2026-12-14

[Constancia 4.1](https://www.arca.gob.ar/ws/WSCI/manual_ws_sr_ws_constancia_inscripcion.pdf) · [A4 1.3](https://www.arca.gob.ar/ws/ws_sr_padron_a4/manual_ws_sr_padron_a4_v1.3.pdf) · [A10 1.2](https://www.arca.gob.ar/ws/ws_sr_padron_a10/manual_ws_sr_padron_a10_v1.2.pdf) · [A13 1.4](https://www.arca.gob.ar/ws/ws-padron-a13/manual-ws-sr-padron-a13-v1.4.pdf) · [A100 2.1](https://www.arca.gob.ar/ws/ws_sr_padron_a100/manual_ws_sr_padron_a100_v2.1.pdf) · [WSFE 15010](https://www.arca.gob.ar/fe/ayuda/documentos/wsfev1-RG-4291.pdf#page=94)

MIT OR Apache-2.0.
