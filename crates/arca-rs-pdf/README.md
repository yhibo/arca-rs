# arca-rs-pdf

English | [Español](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-pdf/README.es.md) · [crates.io](https://crates.io/crates/arca-rs-pdf) · [docs.rs](https://docs.rs/arca-rs-pdf/)

Render A4 documents and 58 or 80 mm receipts locally in Rust. No browser, native font service, network, certificate or ARCA client is required. Use Rust 1.90 or later.

```sh
cargo add arca-rs-pdf@0.2.0
```

For a standalone PDF, add `arca-rs-documents` to supply the authorization data. If your application uses the SDK’s Factura C workflow, enable `documents` on `arca-rs` and pass the result of `receipt.document()?` to the renderer.

## Itemized invoices

`invoice::Invoice` lays out the issuer, class, point of sale, serial, recipient, line items and taxes. Supply the commercial details and calculated amounts. Enter ungrouped decimals with a period and dates as `YYYYMMDD` or `YYYY-MM-DD`. Printed values retain their precision with an Argentine decimal comma. A4 repeats the document identity on each page. The 58 and 80 mm formats adjust the paper length to the content.

Use `invoice::Status::Draft` for a preview without authorization or QR. For a reconciled authorization, select `Homologation` or `Production` and provide the `Document` and expiry. Use `invoice::recipient_label` for a recipient identified in the QR. The renderer checks the printed QR fields against the document. Your application must verify the authorization, tax treatment, sum of the lines and required disclosures.

The [CLI](https://crates.io/crates/arca-rs-cli) generates a sample marked “SIN VALIDEZ FISCAL” with [ARCA’s public QR example](https://www.arca.gob.ar/fe/qr/documentos/QRespecificaciones.pdf). Choose `a4`, `58` or `80` for the paper size.

```sh
cargo install arca-rs-cli --locked
arca invoice sample --paper 80 --output sample.pdf
```

[A4](https://arca.yhibo.dev/assets/examples/sample-a4.pdf) · [80 mm](https://arca.yhibo.dev/assets/examples/sample-80.pdf) · [58 mm](https://arca.yhibo.dev/assets/examples/sample-58.pdf)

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

The application supplies the required tax, item and commercial disclosures for its regime. This is a presentation layer. Never retry issuance after a print error. For a preview use `Print::draft`, which emits a marked single copy without a QR. `Print::new` also accepts a trusted document built with [arca-rs-documents](https://crates.io/crates/arca-rs-documents). Reprinting requires only the archived data.

- Use `lines` for addresses, tax information and legal text. Each entry wraps separately. Use printable Latin-1 without control characters. The PDF uses Courier and Courier-Bold with WinAnsi encoding. A4 adds Helvetica and Helvetica-Bold. Other characters return an error.
- Use `.emphasize_lines(&[0, 3])` to highlight the first and fourth custom lines as section headings on A4. Indexes start at zero before wrapping. An out-of-range index fails validation. Thermal layouts ignore valid highlights.
- Use `items` for extended amounts and discounts, signed in hundredths of the document currency. Include all adjustments. The sum must match the authorized total exactly when items are provided.
- Use `logo` with raw 8-bit grayscale pixels up to 1024 × 1024, and `footer` for a final message. The renderer does not fetch remote resources.
- Up to 4096 wrapped lines with a 128 KiB layout input budget including generated fields. Jobs are paginated. `write_to` validates and buffers the completed PDF before writing. Protect the output and dispose of partial files on I/O failure.
- Print at actual size. Check the printable width, paper, driver and QR readability on the target hardware. Automated raster tests do not replace a physical test.

## Select a form

Use `Print::from_approval` for a confirmed `Document` and the original commercial details. For example, given an approved Factura C, the names and a slice of priced items, the following produces a triplicate.

```rust
use arca_rs_pdf::{Copies, Details, Form, Paper, Print};

let pdf = Print::from_approval(receipt.document()?, Details {
    issuer,
    customer,
    expires: receipt.expires_on(),
    items,
    form: Form::Domestic,
})
.copies(Copies::Triplicate)
.margin_mm(16)
.render(Paper::A4)?;
```

The renderer checks names, a nonempty item list, the exact total and an authorization expiry on or after issue. Dates accept `YYYY-MM-DD` or `YYYYMMDD`. Customer and profile text fields have a 4096-byte limit each. The host confirms the approval, chooses the form, supplies missing disclosures via `lines` and checks the [required placement](https://www.argentina.gob.ar/normativa/nacional/resoluci%C3%B3n-1415-2003-81316/actualizacion) before use.

| Form | Codes | Profile checks |
|---|---|---|
| `Domestic` | 1, 6, 11 | Ordinary A, B, C |
| `DeclaredAccount`, `Withholding` | 1, 51 | [Class A headings](https://github.com/yhibo/arca-rs/blob/main/docs/regimes.md) from 2025-12-01. Code 1 alone cannot determine the heading. |
| `Export` | 19 | Destination and customer ID |
| `Tourism` | 195 | Residence, travel document and index of a negative VAT refund item |
| `CreditInvoice` | 201, 206, 211 | Recipient type 80, place, due date, amount in words and a 22-digit CBU with both check digits validated or an alias. Verify account ownership and [legal wording](https://biblioteca.arca.gob.ar/dcp/LEY_C_027440_2018_05_09) separately. |
| `Receipt` | 4, 9, 15, 54 | A, B or C receipt with authorized wording for class A |
| `Settlement` | 60, 61, 63, 64 | A/B sales account or settlement with the underlying transaction reference |
| `DomesticNote` | 2, 3, 7, 8, 12, 13, 52, 53 | WSFE A/B/C note with a list of electronic originals or an associated period |
| `ClassANote` | 2, 3, 52, 53 | Class and wording consistent with the code. Requires an electronic original from December 2025 onward |
| `ExportNote` | 20, 21 | Original E invoice, destination and customer reference |
| `TourismNote` | 196, 197 | Original T invoice, residence and travel document. Omit the refund index only for excess-only adjustments |
| `CreditInvoiceNote` | 202, 203, 207, 208, 212, 213 | MiPyME invoice, recipient CUIT and adjustment from optional 22. This template allows full annulment only on a credit note for the original amount |
| `Note` | 2–3, 7–8, 12–13, 20–21, 202–203, 207–208, 212–213 | One original with the matching class, issuer, recipient data, currency and an issue date no later than the note |

For [exports](https://www.arca.gob.ar/ws/documentacion/manuales/WSFEX-Manualparaeldesarrollador_V3.1.1_ARCA.pdf) and [tourism](https://www.arca.gob.ar/ws/documentacion/manuales/Manual_Desarrollador_WSCT_v1.6.4.pdf), correlate the response with the saved request before constructing a `Document`. Copy the confirmed CAE and its expiry from the matched reply. Keep the original currency, rate, amounts and customer from that transaction. The application maps these values explicitly. Stop on missing or inconsistent evidence.

Use the specific profile for each regime to preserve its disclosures. Supply `Legend::Ordinary`, `Legend::DeclaredAccount` or `Legend::Withholding` according to the authorization for receipts, settlements and A notes. These new profiles start on 2025-12-01. The WSFE workflow excludes 058 and 059. See the [RG 5764 classes](https://biblioteca.arca.gob.ar/search/query/norma.aspx?p=t%3ARAG%7Cn%3A5764%7Co%3A9%7Ca%3A2025%7Cf%3A24%2F09%2F2025) and [WSFEv1](https://www.arca.gob.ar/fe/ayuda/documentos/wsfev1-RG-4291.pdf) rules 10040, 10154 and 10167. Verify the balance, buyer's decision, foreign identity and additional sector disclosures separately.

[CBU checks](https://www.bcra.gob.ar/archivos/Pdfs/comytexord/A8303.pdf#page=4) preserve leading zeros and catch errors in either block. The profile restricts the [alias](https://www.bcra.gob.ar/alias-cbu-2/) to 6–20 ASCII letters, digits, periods and hyphens. Verify current registration and ownership before printing.

This example links an approved note to its T invoice. The refund index starts at zero.

```rust
use arca_rs_documents::Document;
use arca_rs_pdf::Form;

fn tourism_note(original: &Document) -> Form<'_> {
    Form::TourismNote {
        original,
        residence: "Example",
        travel_document: "TEST",
        refund_index: Some(1),
    }
}
```

## WSFE notes covering multiple originals or a period

Use the association authorized on the note. `Association::Originals` preserves input order and keeps each key on the same page as its date. Supply at least one document. Checks cover the issuer, recipient data, currency, class and date of each original. Duplicates and self-references are rejected. Check the recipient separately if both QR records omit their identity. Current profile date limits apply to special class A wording.

`Association::Period` displays the inclusive `PeriodoAsoc` dates. Use `YYYYMMDD` or `YYYY-MM-DD`. The start must be after 2006-01-01 and the end must fall between the start and the note's issue date. Verify that the authorized period covers the adjusted transactions. Report service dates separately.

```rust
use arca_rs_documents::Document;
use arca_rs_pdf::{Association, Form, Legend};

fn related(originals: &[Document]) -> Form<'_> {
    Form::DomesticNote {
        legend: Legend::Ordinary,
        association: Association::Originals(originals),
    }
}

let by_period = Form::DomesticNote {
    legend: Legend::Ordinary,
    association: Association::Period { start: "20261101", end: "20261130" },
};
```

Set `Details::form` to one of these variants. Keep the dedicated export, tourism and MiPyME profiles for those vouchers. See [WSFEv1 rules 10196–10208](https://www.arca.gob.ar/fe/ayuda/documentos/wsfev1-RG-4291.pdf#page=67) and [reference, date and pagination tests](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-pdf/tests/templates.rs).

## Reprint and verify

Authenticate the reader and verify the archive's integrity, environment and document binding first. `ArchivedPdf::from_trusted(&saved, &bytes)?` checks PDF framing only. Call `archive.reprint_to(&expected, writer)?` to compare the saved document with the expected one and copy the original bytes unchanged. Use this path for historical electronic M invoices. Keep the print worker separate from issuance.

Set `margin_mm` within 12–20 on A4, 5–8 on 58 mm or 4–14 on 80 mm. The renderer references standard PDF fonts without embedding font files. To check page boundaries, copy labels, discounts, fonts and QR payloads at 203 and 300 dpi, use Python with PyMuPDF, Pillow and zxing-cpp from the workspace root. This optional test processes six example PDFs in memory, one job at a time.

```sh
cargo test --locked -p arca-rs-pdf --all-features
cargo build --locked -p arca-rs-pdf --example receipt
python3 crates/arca-rs-pdf/tests/verify_layout.py --samples site/assets/examples
python3 -B crates/arca-rs-pdf/tests/verify_layout.py target/debug/examples/receipt
```

Use the `long` example mode for physical tests of multi-page triplicates, contrast and paper cutting. To measure the renderer alone on macOS, run `/usr/bin/time -l target/debug/examples/receipt 58 long >/dev/null` and repeat with `80` and `a4`. In one local debug build on Apple silicon the three long jobs produced 43,169, 39,650 and 28,024 bytes respectively, with peak resident memory up to 2,228,224 bytes. These figures depend on the build, platform and document.

Licensed under MIT OR Apache-2.0.
