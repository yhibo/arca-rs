# arca-rs-checks

English | [Español](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-checks/README.es.md) · [crates.io](https://crates.io/crates/arca-rs-checks) · [docs.rs](https://docs.rs/arca-rs-checks/)

Prepare a WSCDC voucher check from a CAE or CAEA document or a printed CAI. Verify the returned fields against the original request and keep functional observations separate from service errors. This crate never issues a voucher or requests a new authorization.

## Install from crates.io

Use Rust 1.90 or later. This adapter enables the SDK’s `invoicing` feature for WSCDC. Add the following to `Cargo.toml` to run the examples.

```toml
[dependencies]
arca-rs = { version = "0.2.0", default-features = false, features = ["invoicing"] }
arca-rs-documents = "0.2.0"
arca-rs-checks = "0.2.0"
```

## Prepare or send a check

Use an existing `Document` for CAE or CAEA. A document reconstructed from a QR still needs verification. Only `execute` calls ARCA. Configure an SDK client for the represented identity with access to `wscdc`. Homologación is the default. Production requires explicit opt-in via the SDK feature and client builder. See the [credential guide](https://github.com/yhibo/arca-rs/blob/main/docs/security.md).

```rust
use arca_rs::Client;
use arca_rs_checks::{Check, Error, Report};
use arca_rs_documents::Document;

async fn verify(client: &Client, document: &Document) -> Result<Report, Error> {
    let query = Check::from_document(document)?;
    query.execute(client).await
}
```

For a printed CAI, prepare the query offline. This synthetic example contains no usable credentials.

```rust
use arca_rs_checks::{Check, Error, Voucher};

fn prepare() -> Result<Check, Error> {
    Check::cai(Voucher {
        issuer_cuit: "30000000007",
        issue_date: "20250115",
        point_of_sale: 1,
        voucher_type: 11,
        voucher_number: 42,
        currency: "PES",
        amount: "125.60",
        authorization_code: "00000000000001",
        recipient: None,
    })
}
```

Borrow `Check::request()` for the typed `ComprobanteConstatar` request. Use `Check::resolve(reply)` to reconcile a response offline. Pass approved additional fields through `with_optionals` before sending. It rejects empty lists, duplicate or blank IDs and oversized fields. Consult the current WSCDC catalogs for permitted voucher types, document types and optional fields.

## Interpret the report

Inspect `Report::outcome()` alongside `errors()`, `observations()` and `events()`. The complete typed result remains available through `response()`. Keep diagnostic text, voucher data, QR payloads and authorization digits out of logs.

| Outcome | Meaning |
| --- | --- |
| `Authorized` | A with a matching voucher, valid processing timestamp and no errors or observations |
| `Observed` | A with observations. Review them, including CAEA code 200 for pending reporting |
| `Rejected` | R with matching fields and functional observations |
| `Errors` | A format, access or service error. It may arrive without a voucher echo |
| `Unconfirmed` | Missing, inconsistent or malformed fields. Inspect the reason before proceeding |

A missing result container returns `Error::MissingResult`. SDK failures remain available as `Error::Service`. No automatic retry runs. A failed check cannot establish the status of the original authorization.

## Boundaries

- `Check::from_document` and `Check::cai` require **PES**. For CAE and CAEA in another currency, `Check::from_original_currency` keeps the original printed amount without conversion, with up to 13 whole and two fractional digits. Use zero when a type has no total. For classes with a peso threshold, foreign amounts require an identified recipient. The exchange rate is never used to infer that obligation.
- The public [CAE](https://servicioscf.arca.gob.ar/publico/comprobantes/cae.aspx) and [CAEA](https://servicioscf.arca.gob.ar/publico/comprobantes/caea.aspx) forms request the original currency amount. SOAP has no currency or exchange rate field. This interpretation has been tested locally only. A matching echo cannot establish currency or sandbox acceptance.
- Reconciliation compares all eleven fields of `CmpResp`, including the authorization mode, original code, both recipient fields and ordered optional values. Totals must be numerically identical, allowing equivalent scale and exponent notation. Rule 110 describes ARCA's internal tolerance against its own database. This helper applies exact equality to the echoed request.
- The minimum date is 2013-01-01. Rule 3 allows points of sale through 99,998 despite the narrower response table. The recipient field table permits 20 characters while rule 9 describes 11 numeric digits. This helper caps the number at 11 digits, retains shorter numeric IDs and validates CUIT, CUIL and CDI checksums. It never truncates digits.
- [Local recipient rules](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-checks/src/request.rs) cover listed A and MiPyME types requiring CUIT, the strict threshold above PES 10,000,000 in rules 115–116, and T document types in rule 118. Check the issuing regime, effective dates, identification requirements and current catalogs separately. The local table cannot establish service eligibility.

## Verification

Run these checks from the [repository root](https://github.com/yhibo/arca-rs).

```sh
cargo test -p arca-rs-checks
cargo clippy -p arca-rs-checks --all-targets -- -D warnings
```

Synthetic tests cover all three modes, local constraints, conflicting echoes, exact totals, functional rejection and service diagnostics. The helper has not been exercised against ARCA. Underlying operation results are listed in the [coverage matrix](https://github.com/yhibo/arca-rs/blob/main/docs/coverage.md).

Official references reviewed on 2026-12-14

[WSCDC 0.4, §§2.2.2–2.2.6](https://www.arca.gob.ar/ws/WSCDCV1/WSCDC-manual-desarrollador-v4.pdf) · [Libro IVA Digital](https://www.afip.gob.ar/iva/documentos/Libro-IVA-Digital-Tablas-del-Sistema.pdf) · [ARCA RG 5764/2025](https://biblioteca.arca.gob.ar/search/query/norma.aspx?p=t%3ARAG%7Cn%3A5764%7Co%3A9%7Ca%3A2025%7Cf%3A24%2F09%2F2025)

MIT OR Apache-2.0.
