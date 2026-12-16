# arca-rs-documents

English | [Español](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-documents/README.es.md) · [crates.io](https://crates.io/crates/arca-rs-documents) · [docs.rs](https://docs.rs/arca-rs-documents/)

Generate the exact text for an ARCA invoice QR and read it back offline. Use the same validated fields to print a receipt or reprint an authorized invoice. This package runs independently of the [arca-rs SDK](https://github.com/yhibo/arca-rs), without HTTP, OpenSSL, certificates or a rendering engine.

## Build a verification QR

Use **Rust 1.90** or later. Add the crate to your application from crates.io.

```sh
cargo add arca-rs-documents@0.2.0
```

Start from a confirmed authorization and the original transaction data. The following values come from ARCA's public example.

```rust
use arca_rs_documents::{Authorization, Document, DocumentData, Recipient};

fn main() -> Result<(), arca_rs_documents::Error> {
    let document = Document::new(DocumentData {
        issue_date: "2020-10-13",
        issuer_cuit: "30000000007",
        point_of_sale: 10,
        voucher_type: 1,
        voucher_number: 94,
        amount: "12100.00",
        currency: "DOL",
        exchange_rate: "65",
        recipient: Some(Recipient {
            document_type: 80,
            document_number: 20_000_000_001,
        }),
        authorization: Authorization::Cae("70417054367476"),
    })?;

    let url = document.qr_url();
    let decoded = Document::from_qr_url(&url)?;
    assert_eq!(decoded.data().amount, "12100.00");
    assert_eq!(decoded, document);
    Ok(())
}
```

Pass `url` directly to a QR encoder. The URL already contains the HTTPS prefix and standard Base64. For JSON integrations use `qr_json()` and `Document::from_qr_json()`. For printing, `data()` borrows the invoice fields without cloning them.

## Preserve the original values

| Input | Contract |
| --- | --- |
| Date | Supply `YYYY-MM-DD` or `YYYYMMDD`. The QR always uses a full calendar date with hyphens. |
| Total and rate | Pass unsigned decimal strings with a point, up to 13 integer digits and respectively 2 or 6 fractional digits. Excess precision returns an error. Use rate `1` for `PES`. |
| Recipient | Use `None` to omit both fields. An explicit unidentified consumer uses type 99 and number 0. The `u128` number preserves up to 20 digits. |
| Authorization | Supply a nonzero 14-digit CAE or CAEA. ARCA uses `E` for CAE and `A` for CAEA. The JSON number loses leading zeros, which `data()` restores for display. |

`Error::Invalid(field)` identifies a field to correct. Checks include dates, CUIT, CUIL and CDI checksums, format and numeric ranges. Use the issuing service's current catalogs for currency, document and voucher codes. A valid format alone cannot establish authorization, entitlement or fiscal compliance. Keep drafts free of authorization QRs.

Treat scanned input as untrusted. The decoder accepts only the current ARCA verification prefix and the historical AFIP prefix, checks a 2,048-byte JSON limit and rejects duplicate or unknown keys. Decoding never opens a URL. Keep the raw fields, QR, JSON and URL out of logs. Base64 is reversible.

## Verify the implementation

The [ARCA QR specification, version 1](https://www.arca.gob.ar/fe/qr/documentos/QRespecificaciones.pdf) was checked on 14 December 2026. New URLs use the ARCA host specified on page 1. The public sample on page 2 still uses AFIP. Tests check the same payload byte for byte, an independently encoded boundary vector, malformed inputs and randomized numeric round trips. See the [WSFEv1 manual](https://www.arca.gob.ar/fe/ayuda/documentos/wsfev1-RG-4291.pdf) for recipient identification rules.

From the repository root, run `cargo test --locked -p arca-rs-documents`. See the [contribution guide](https://github.com/yhibo/arca-rs/blob/main/CONTRIBUTING.md) for workspace checks.

Licensed under [MIT](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-documents/LICENSE-MIT) or [Apache-2.0](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-documents/LICENSE-APACHE), at your option.
