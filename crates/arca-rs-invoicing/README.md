# arca-rs-invoicing

English | [Español](README.es.md)

Check a draft, review the exact totals, then prepare one typed `FECAESolicitar` request for WSFEv1. Supports ordinary A, B and C invoices and linked credit or debit notes for goods, services and mixed transactions. All steps run locally without credentials. The application retains control of numbering, submission and reconciliation.

## Install from the workspace

Use Rust 1.90 or newer and the [SDK build requirements](https://github.com/yhibo/arca-rs/blob/main/CONTRIBUTING.md#prepare-a-checkout), including OpenSSL. Point both dependencies at the same checkout so their Rust types match. The default build covers WSFEv1. Add `features = ["specialized"]` to the invoicing dependency to enable the SDK's `invoicing` family.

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

## Coordinate local workflows

- **Catalogs.** Build a `catalog::Snapshot` from authorized point-of-sale or activity responses with a monotonic timestamp, lifetime and explicit coverage. A `Scope` includes the environment, issuer, principal and grant revision. Recheck authorization before lookup. A partial list, different scope, expired or invalidated snapshot cannot establish that an item is absent. Inspect the point's mode, blocked flag and deactivation date.
- **Additional fields.** `Validated::with_buyers` checks tax IDs, a largest share for the recipient and an exact 100% sum for goods. `with_optional_fields` accepts ordinary non-repeating fields from the caller's allowlist. Check regime-specific values separately. `with_activities` requires current issuer assignments. Use only one ordinary activity group. The catalog does not identify sector-specific waybill requirements.
- **Batches.** Obtain `batch::Limit` from the latest `FECompTotXRequest` result. `Batch::plan` takes the current scope, limit, submission date and an ordered sequence of reserved numbers paired with validated drafts. It splits at the limit or a series change. `review` preserves matching approvals and distinguishes an explicit rejection from unresolved positions. Keep the full response and reconcile uncertain positions individually with `FECompConsultar`.
- **CAEA contingency.** `caea::Period` prepares a lookup or request for one half-month. Bind the returned grant to the originating scope. Use a single `Journal` under an application lock for each dedicated point, issuer and period. Pass the actual same-day generation timestamp. Reports are accepted locally from the second day through the earlier of the returned deadline and eight days after the period ends. Only declare an unused point after closure and after independently checking its complete history.

The journal is in memory. It prevents conflicting usage and no-activity reports within the same instance. Persist every operation externally and rebuild the history before resuming after a restart. The library cannot see activity through another process or guarantee delivery. A pending entry requires reconciliation.

For anonymous buyers, sector-specific waybills, linked rental or insurance options, fixed taxes and other special regimes, use the [WSFEv1 contract](https://docs.rs/arca-rs/latest/arca_rs/services/wsfev1/). Local checks cover a subset of ARCA's business rules. See [RG 5782/2025, articles 4–6](https://biblioteca.arca.gob.ar/search/query/norma.aspx?p=t%3ARAG%7Cn%3A5782%7Co%3A9%7Ca%3A2025%7Cf%3A28%2F10%2F2025) for CAEA timing and dedicated points.

## Itemized, export and tourism invoices

Enable `specialized` to check the original typed service records locally. Pass the actual submission date in Argentina and a current `catalog::Scope`. The [synthetic examples](tests/specialized.rs) include complete inputs and matching responses for each workflow.

- **[MTXCA 0.25.9](https://www.arca.gob.ar/fe/ayuda/documentos/wsmtxca-RG-2904.pdf)**. Use `specialized::mtxca::prepare` with an ordinary taxable A or B invoice and `YYYY-MM-DD` dates. A unit prices exclude VAT. B prices include VAT. Checks cover GTIN-8, -12 and -13 digits, pack quantities, discounts, tax and subtotals. Use `adjustment` for a VAT-only note against one invoice. Use `report` or `report_adjustment` for a confirmed CAEA grant and a same-day local generation timestamp. Verify registration, units, point of sale, grant ownership and history independently. Review the [MTXCA contract differences](https://github.com/yhibo/arca-rs/blob/main/docs/sources.md#contract-differences) before testing with ARCA.
- **[WSFEXv1 3.1.1](https://www.arca.gob.ar/ws/documentacion/manuales/WSFEX-Manualparaeldesarrollador_V3.1.1_ARCA.pdf)**. Reserve the request ID and voucher number first. Use `specialized::export::prepare` with `YYYYMMDD` dates for an E invoice (19) or a note (20 or 21) against a single approved invoice in the same currency. Run `check_destinations` with a current country snapshot. Check exporter status, permits, sale terms and official exchange quotes separately. Special units, sector options and waybills need the raw contract.
- **[WSCT 1.6.4](https://www.arca.gob.ar/ws/documentacion/manuales/Manual_Desarrollador_WSCT_v1.6.4.pdf)**. Use `specialized::tourism::prepare` for a T invoice (195) with `YYYY-MM-DD` dates. Supply verified provider eligibility for relationship 1 or 5, a current country snapshot and allowed nonresident customer statuses. Only lodging items 1 and 2 count toward the negative refund. Item 5 stays outside it. Verify payment evidence externally. This workflow excludes payment instruments, T notes and agency-to-agency sales.

`specialized::line_total` accepts up to 12 integer and 6 fractional digits per quantity, price and absolute discount. It rounds half to even after subtracting the discount. These workflows require exact cents even when the service permits a tolerance.

Read the typed payload with `prepared.request(&scope)`. Keep it and the full response private, including observations. Check a direct result with `approval` or a CAEA report with `acknowledgment`. If uncertain, use `lookup` to prepare a query for the original voucher. Pass the separately obtained response to `recover`. A missing or mismatched field, even a changed decimal representation in an item, can leave the outcome unresolved. Reconcile such cases manually. This crate does not send or retry a request.

## Verification

Run `cargo test --locked -p arca-rs-invoicing --all-features` from the workspace root. Tests exercise the typed fields, public multi-rate arithmetic, half-even ties, overflows, date windows and invalid associations. All fixtures use public or synthetic data.

Consulted on 14 December 2026. The [WSFEv1 v4.8 manual](https://www.arca.gob.ar/ws/documentacion/manuales/manual-desarrollador-ARCA-COMPG.pdf) covers request rules, rounding and VAT status by class. ARCA's [VAT code table](https://www.arca.gob.ar/iva/documentos/Libro-IVA-Digital-Tablas-del-Sistema.pdf) lists the rates.

Licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
