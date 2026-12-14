# arca-rs-invoicing

English | [Español](README.es.md)

Check a draft, review the exact totals, then prepare one typed `FECAESolicitar` request for WSFEv1. Supports ordinary A, B and C invoices and linked credit or debit notes for goods, services and mixed transactions. All steps run locally without credentials. The application retains control of numbering, submission and reconciliation.

## Install from the workspace

Use Rust 1.90 or newer and the [SDK build requirements](https://github.com/yhibo/arca-rs/blob/main/CONTRIBUTING.md#prepare-a-checkout), including OpenSSL. Point both dependencies at the same checkout so their Rust types match. This package has no feature flags.

```toml
[dependencies]
arca-rs = { path = "../arca-rs", default-features = false }
arca-rs-invoicing = { path = "../arca-rs/crates/arca-rs-invoicing" }
```

## Prepare a draft

The identifiers, dates and reserved number in this example are illustrative.

```rust
use arca_rs::invoice::Buyer;
use arca_rs_invoicing::{Concept, Currency, Draft, Line, Recipient, Treatment, VatRate, Voucher};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let issuer = "30000000007".parse()?;
    let customer = Buyer::dni(12_345_678)?;
    let lines = [Line::new("100.00".parse()?, Treatment::Taxed(VatRate::Percent21))];
    let draft = Draft {
        issuer: &issuer,
        recipient: Recipient::Consumer(&customer),
        voucher: Voucher::InvoiceB,
        point_of_sale: 1,
        issue_date: "20261210",
        concept: Concept::Goods,
        currency: Currency::Pesos,
        lines: &lines,
        taxes: &[],
        associated: None,
    };
    let validated = draft.validate()?;
    assert_eq!(validated.totals().total.cents(), 12_100);
    let request = validated.request(42, "20261210")?;
    assert!(request.fe_cae_req.is_some());
    Ok(())
}
```

Inspect `Error.field` and `Error.rule` if validation fails. The values exclude customer data. The request, individual fields and `Amount` display text contain sensitive information.

## Calculation and validation

- **Amounts.** Pass exact unsigned decimals with up to 13 integer and 2 fractional digits. Use `Amount::from_cents` for minor units and `times` for whole quantities. Pass extended amounts before VAT. Each line must stay positive after its absolute discount. A percentage is in basis points, so 150 means 1.50%.
- **VAT.** Group discounted bases by rate before rounding once per group to cents, with ties to even. Keep zero-rated, exempt and non-taxable supplies separate. For C, use `Treatment::ClassC` on every line. Supply any additional percentage taxes in `taxes` with their own bases. Omit taxes that round to zero.
- **Recipients.** Use `Recipient::Taxpayer` with a CUIT and eligible VAT status for A. B and C can also use an identified final consumer. Verify eligibility, catalogs and active registration separately.
- **Dates.** Use `YYYYMMDD` in Argentina. Goods must fall within five days of submission and the same month. Services and mixed operations allow ten days either way and require a service period plus a payment due date on or after issue.
- **Notes.** Provide a period or a nonempty list of unique vouchers from the same issuer, class and currency. This workflow requires originals dated on or before the note. Confirm customer, balances and other original details in your records.
- **Exchange rates.** `Pesos` uses 1. For foreign invoices settled in another currency, supply a positive 4+6 decimal quote in `Currency::Foreign`. For settlement in the same foreign currency, `SameForeignCurrency` sets `CanMisMonExt=S` and omits the quote under rule 10038. Verify the official rate and applicable business date separately.

Use a client representing the same issuer. Check the last authorized date and number, reserve the next number under a lock for the environment, issuer, point of sale and voucher type, and save the intended request before sending. Reconcile an uncertain outcome before considering any resubmission. This package never sends a request, retries a write or confirms approval.

For batches, anonymous buyers, special regimes, multiple buyers, optional fields, activities, fixed taxes or CAEA, use the [WSFEv1 contract](https://docs.rs/arca-rs/latest/arca_rs/services/wsfev1/). Local checks cover a subset of ARCA's business rules.

## Verification

Run `cargo test --locked -p arca-rs-invoicing` from the workspace root. Tests exercise the typed fields, public multi-rate arithmetic, half-even ties, overflows, date windows and invalid associations. All fixtures use public or synthetic data.

Consulted on 14 December 2026. The [WSFEv1 v4.8 manual](https://www.arca.gob.ar/ws/documentacion/manuales/manual-desarrollador-ARCA-COMPG.pdf) covers request rules, rounding and VAT status by class. ARCA's [VAT code table](https://www.arca.gob.ar/iva/documentos/Libro-IVA-Digital-Tablas-del-Sistema.pdf) lists the rates.

Licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
