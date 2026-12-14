# arca-rs-pdf

English | [Español](README.es.md)

Render A4 documents and 58 or 80 mm receipts locally in Rust. No browser, native font service, network, certificate or ARCA client is required. Use Rust 1.90 or later from the workspace checkout.

```sh
cargo run --quiet -p arca-rs-pdf --example receipt -- 80 > sample.pdf
cargo test -p arca-rs-pdf
```

The example uses the [public QR specification](https://www.arca.gob.ar/fe/qr/documentos/QRespecificaciones.pdf). Its data is illustrative. Accepted formats are `a4`, `58` and `80`. A sibling project can use `cargo add arca-rs-pdf --path ../arca-rs/crates/arca-rs-pdf`.

## From an approval

With the SDK's optional `documents` feature, save the approval, then call `receipt.document()?` on an approved or reconciled Factura C. Keep the environment with the saved record. Test receipts must be visibly marked. Only print trusted data. A QR URL alone is not proof of approval.

```rust
use arca_rs_pdf::{Copies, Paper, Print};

let data = receipt.document()?;
let notes = [format!("Vencimiento CAE {}", receipt.expires_on())];
let pdf = Print::new(data, "Empresa de ejemplo")
    .lines(&[&notes[0]])
    .copies(Copies::Duplicate)
    .render(Paper::A4)?;
```

The application supplies the required tax, item and commercial disclosures for its regime. This is a presentation layer. Never retry issuance after a print error. For a preview use `Print::draft`, which emits a marked single copy without a QR. `Print::new` also accepts a trusted document built with [arca-rs-documents](../arca-rs-documents). Reprinting requires only the archived data.

- Use `lines` for addresses, tax information and legal text. Each entry wraps separately. Use printable Latin-1 without control characters. The PDF uses Courier and Courier-Bold with WinAnsi encoding. Other characters return an error.
- Use `items` for extended amounts and discounts, signed in hundredths of the document currency. Include all adjustments. The sum must match the authorized total exactly when items are provided.
- Use `logo` with raw 8-bit grayscale pixels up to 1024 × 1024, and `footer` for a final message. The renderer does not fetch remote resources.
- Up to 4096 wrapped lines with a 128 KiB layout input budget including generated fields. Jobs are paginated. `write_to` validates and buffers the completed PDF before writing. Protect the output and dispose of partial files on I/O failure.
- Print at actual size. Check the printable width, paper, driver and QR readability on the target hardware. Automated raster tests do not replace a physical test.

Licensed under MIT OR Apache-2.0.
