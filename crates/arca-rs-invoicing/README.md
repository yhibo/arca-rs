# arca-rs-invoicing

English | [Español](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-invoicing/README.es.md) · [crates.io](https://crates.io/crates/arca-rs-invoicing) · [docs.rs](https://docs.rs/arca-rs-invoicing/)

Check a draft, review the exact totals, then prepare one typed `FECAESolicitar` request for WSFEv1. Supports ordinary A, B and C invoices and linked credit or debit notes for goods, services and mixed transactions. All steps run locally without credentials. The application retains control of numbering, submission and reconciliation.

## Install from crates.io

Use Rust 1.90 or later. The default build covers WSFEv1 and uses the SDK’s pure Rust crypto provider. No OpenSSL or C compiler is required. Add `features = ["specialized"]` to `arca-rs-invoicing` to enable the SDK’s `invoicing` family.

```toml
[dependencies]
arca-rs = { version = "0.2.0", default-features = false }
arca-rs-invoicing = "0.2.0"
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

## Check a dated foreign exchange quote

For an explicit quote, start with `validated.quote_plan(&scope, submitted, closed, &currencies)?`. Supply an authorized `FeParamGetTiposMonedasResponse`, the submission date in Argentina and all weekday market closures in `YYYYMMDD`. The plan skips weekends and those closures before the earlier of issue and submission. For CAEA use the issue date. Review the applicable exchange calendar and [RG 5616, art. 2](https://biblioteca.arca.gob.ar/search/query/norma.aspx?p=t%3ARAG%7Cn%3A5616%7Co%3A9%7Ca%3A2024%7Cf%3A17%2F12%2F2024) independently.

Send `plan.request(&scope)?` with your authorized client. Pass its typed reply to `plan.confirm(&scope, verified_rate, &reply)?`. The reference service is indicative. Supply the independently verified fixed-point rate. An exact match sets the explicit quote for same-currency settlement while preserving `CanMisMonExt=S`. For settlement in another currency use this optional comparison only when the agreed rate must match the reference. A changed cutoff, failed lookup, wrong currency or missing date blocks the check. Keep the response and review events. See the [dated examples](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-invoicing/tests/workflows.rs) and [WSFEv1 4.8, pages 46 and 119–122](https://www.arca.gob.ar/ws/documentacion/manuales/manual-desarrollador-ARCA-COMPG.pdf#page=119).

## Coordinate local workflows

- **Catalogs.** Build a `catalog::Snapshot` from authorized point-of-sale or activity responses with a monotonic timestamp, lifetime and explicit coverage. A `Scope` includes the environment, issuer, principal and grant revision. Recheck authorization before lookup. A partial list, different scope, expired or invalidated snapshot cannot establish that an item is absent. Inspect the point's mode, blocked flag and deactivation date.
- **Points of sale.** To compare two complete lists, use `Snapshot::points` for WSFE and `Snapshot::point_export` for the normalized rows of an authorized export. `compare_points` walks both sorted indexes once and distinguishes changes, gaps, deactivations, blocks and unknown fields. An empty WSFE list leaves coverage incomplete. A match cannot authorize issuance. See [enrollment and permissions](https://github.com/yhibo/arca-rs/blob/main/docs/enrollment.md).
- **Additional fields.** `Validated::with_buyers` checks tax IDs, a largest share for the recipient and an exact 100% sum for goods. `with_optional_fields` accepts ordinary non-repeating fields from the caller's allowlist. Check regime-specific values separately. `with_activities` requires current issuer assignments. Use only one ordinary activity group. The catalog does not identify sector-specific waybill requirements.
- **Batches.** Obtain `batch::Limit` from the latest `FECompTotXRequest` result. `Batch::plan` takes the current scope, limit, submission date and an ordered sequence of reserved numbers paired with validated drafts. It splits at the limit or a series change. `review` preserves the confirmed sequence of approvals and the first explicit rejection. Later positions remain unresolved. Reconcile the whole batch on global errors or a contradictory partial summary. Keep the full response and reconcile uncertain positions individually with `FECompConsultar`.
- **CAEA contingency.** `caea::Period` prepares a lookup or request for one half-month. Bind the returned grant to the originating scope. Use a single `Journal` under an application lock for each dedicated point, issuer and period. Pass the actual same-day generation timestamp. Reports are accepted locally from the second day through the earlier of the returned deadline and eight days after the period ends. Only declare an unused point after closure and after independently checking its complete history.

The journal is in memory. It prevents conflicting usage and no-activity reports within the same instance. Persist every operation externally and rebuild the history before resuming after a restart. The library cannot see activity through another process or guarantee delivery. A pending entry requires reconciliation.

For anonymous buyers, sector-specific waybills, fixed taxes and other special regimes, use the [WSFEv1 contract](https://docs.rs/arca-rs/latest/arca_rs/services/wsfev1/). Local checks cover a subset of ARCA's business rules. See [RG 5782/2025, articles 4–6](https://biblioteca.arca.gob.ar/search/query/norma.aspx?p=t%3ARAG%7Cn%3A5782%7Co%3A9%7Ca%3A2025%7Cf%3A28%2F10%2F2025) for CAEA timing and dedicated points.

Use `with_catalog_options` to intersect your allowlist with active optional fields on the issue date. WSFE rule 10169 reserves IDs 22, 27, 2101 and 2102 for MiPyME credit documents. For CAEA, `Period::containing` and `following` handle month boundaries. `Journal::advance` opens the next active half-month once, keeping prior pending work available for reconciliation. Check both with `reporting`. A pending unused-point report requires a unique point and grant match through `recover_unused`.

## Co-owners and grouped optional fields

Use `with_registered_buyers` to check shares against current VAT evidence for each buyer. Return `None` for missing or inactive registrations. The class A check requires at least one registered VAT or Monotributo buyer. The named recipient's status must match the draft.

For residential rental B/C, `with_residential_rental` pairs each landlord's CUIT with their name. Intermediaries must supply at least one owner. Direct billing lists only additional owners. For surety insurance A/B, `with_surety` accepts 1 to 3,000 policy and endorsement pairs of up to 30 ASCII alphanumeric characters each. Independently verify the issuer's registration and authorization for the SEGWS point.

Each group requires a current `FEParamGetTiposOpcional` reply. Use one group at a time. For CAE see [WSFEv1 4.8](https://www.arca.gob.ar/ws/documentacion/manuales/manual-desarrollador-ARCA-COMPG.pdf#page=58) rules 10054, 10123–10150 and 10273–10282 and the [synthetic examples](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-invoicing/tests/workflows.rs).

### CAEA eligibility

For class B residential rental invoices and notes, pass the validated draft built with `with_residential_rental` to `Journal::prepare_usage`. The report preserves the billing mode (17) and each ordered landlord CUIT and name pair (1801/1802). Check each landlord in the registry and verify that the point is authorized for CAEA. Use optional codes from a single resolution per voucher (813).

The journal rejects the `Compradores` array even for registered buyers (1432), all optional fields on ordinary class C vouchers (1426), and surety groups for SEGWS points (1444 and 10279). Rejection leaves the journal unchanged. The individual recipient remains identified. See the [CAEA controls](https://www.arca.gob.ar/ws/documentacion/manuales/manual-desarrollador-ARCA-COMPG.pdf#page=145) and [local tests](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-invoicing/tests/workflows/caea_extras.rs).

**Manual discrepancy.** The SDK follows the [specific class B rental rules 1517–1526](https://www.arca.gob.ar/ws/documentacion/manuales/manual-desarrollador-ARCA-COMPG.pdf#page=154) added in version 4.3. The [general table 1100–1101](https://www.arca.gob.ar/ws/documentacion/manuales/manual-desarrollador-ARCA-COMPG.pdf#page=164) still lists only ID 2 without repetition. Confirm acceptance in homologación, especially for multiple landlords. Local tests verify request preparation and reconciliation.

## Resolve uncertain submissions

After `Batch::review`, check `outcome.decision()` for each position. If the response was lost, use the reserved number in `batch.lookup(&scope, number)?` to prepare a read-only query. Keep every request and response bound to the same issuer, environment and grant. Some responses omit the issuer or voucher key.

```rust
use arca_rs::services::wsfev1::FeCompConsultarResponse;
use arca_rs_invoicing::{Decision, batch::Batch, catalog::Scope};

fn classify(batch: &Batch, scope: &Scope, number: u32,
            reply: &FeCompConsultarResponse) -> Decision {
    batch.recovery_status(scope, number, reply)
}
```

For `Approved` or `Observed`, call `recover` for the authorization. Inspect the original observations. `Rejected` requires an explicit submission rejection. `Conflict` means an authorized record at the same key differs from your request. Compare list ordering, omitted fields and decimal spelling as well. `Pending` includes missing evidence, global errors and unrelated keys. Never automatically retry based on these results.

Use `decision` and `recovery_status` for MTXCA, WSCT, WSFEX and MiPyME issuance. MTXCA and WSCT result `O` requires a correlated authorization with observations. Interpret a keyless rejection only with the reply from that exact call. For CAEA, `Journal::usage_decision` classifies the acknowledgment. Use `usage_lookup` and `recover_usage` to confirm a report against the complete row retained in memory, the grant code and its validity end. Keep the local generation time separately because [FECompConsultar](https://www.arca.gob.ar/ws/documentacion/manuales/manual-desarrollador-ARCA-COMPG.pdf) omits it.

## Special documents and archives

For A/B/C notes, `validated.check_originals(&scope, &replies)?` compares explicit references to CAE lookups in the same order. For one current A/B note against one or more originals, `regime.check_note(&scope, &catalog, &request, &replies)?` checks the active codes and link to an invoice, note, receipt, sales account or settlement under rule 10040. This latter check excludes originals predating December 2025. Verify balance, eligibility, wording and sector requirements separately.

`regimes::Regime::wsfe_code` checks the selected A/B variant against a typed document catalog from 2025-12-01. `legend` returns the RG 5762 wording for the heading. Printing codes 058 and 059 fall outside WSFEv1 rule 10007. This is classification only. It does not select eligibility, calculate withholding or issue special documents. [RG 5762, arts. 10, 21 and 27–32](https://biblioteca.arca.gob.ar/search/query/norma.aspx?p=t%3ARAG%7Cn%3A5762%7Co%3A9%7Ca%3A2025%7Cf%3A24%2F09%2F2025) and [RG 5764, arts. 1 and 7](https://biblioteca.arca.gob.ar/search/query/norma.aspx?p=t%3ARAG%7Cn%3A5764%7Co%3A9%7Ca%3A2025%7Cf%3A24%2F09%2F2025) distinguish electronic codes and printed stock.

The [archive examples](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-invoicing/tests/regimes.rs) use `regimes::Reprint::from_archive` for electronic 051–054. Supply the original issue date, verified class and approved rendering from protected storage. `as_bytes` borrows the unchanged original, without an issuer client, credentials or number allocation. Verify approval, archive integrity and permissions in your application.

## Itemized, export and tourism invoices

Enable `specialized` to check the original typed service records locally. Pass the actual submission date in Argentina and a current `catalog::Scope`. The [synthetic examples](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-invoicing/tests/specialized.rs) include complete inputs and matching responses for each workflow.

- **[MTXCA 0.25.9](https://www.arca.gob.ar/fe/ayuda/documentos/wsmtxca-RG-2904.pdf)**. Use `specialized::mtxca::prepare` with an ordinary taxable A or B invoice and `YYYY-MM-DD` dates. A unit prices exclude VAT. B prices include VAT. Checks cover GTIN-8, -12 and -13 digits, pack quantities, discounts, tax and subtotals. Use `adjustment` for a VAT-only note against one invoice. Use `report` or `report_adjustment` for a confirmed CAEA grant and a same-day local generation timestamp. Verify registration, units, point of sale, grant ownership and history independently. Review the [MTXCA contract differences](https://github.com/yhibo/arca-rs/blob/main/docs/sources.md#contract-differences) before testing with ARCA.
- **[WSFEXv1 3.1.1](https://www.arca.gob.ar/ws/documentacion/manuales/WSFEX-Manualparaeldesarrollador_V3.1.1_ARCA.pdf)**. Reserve the request ID and voucher number first. Use `specialized::export::prepare` with `YYYYMMDD` dates for an E invoice (19) or a note (20 or 21) against a single approved invoice in the same currency. Run `check_destinations` with a current country snapshot. Check exporter status, permits, sale terms and official exchange quotes separately. Special units, sector options and waybills need the raw contract.
- **[WSCT 1.6.4](https://www.arca.gob.ar/ws/documentacion/manuales/Manual_Desarrollador_WSCT_v1.6.4.pdf)**. Use `specialized::tourism::prepare` for a T invoice (195) with `YYYY-MM-DD` dates. Supply verified provider eligibility for relationship 1 or 5, a current country snapshot and allowed nonresident customer statuses. Only lodging items 1 and 2 count toward the negative refund. Item 5 stays outside it. Verify payment evidence externally. This workflow excludes payment instruments and agency-to-agency sales.

For a T note (196/197), pass a draft without associations to `tourism::prepare_note` along with the original invoice plan, its authorized lookup and the voucher catalog. It attaches the original after checking the tourist, dates, country and currency. Excess-only notes may omit the refund. This workflow holds oversized credits for review. [WSCT](https://www.arca.gob.ar/ws/documentacion/manuales/Manual_Desarrollador_WSCT_v1.6.4.pdf#page=44) classifies rule 807 as an observation. Check previous adjustments independently.

`specialized::line_total` accepts up to 12 integer and 6 fractional digits per quantity, price and absolute discount. It rounds half to even after subtracting the discount. These workflows require exact cents even when the service permits a tolerance.

Read the typed payload with `prepared.request(&scope)`. Keep it and the full response private, including observations. Check a direct result with `approval` or a CAEA report with `acknowledgment`. If uncertain, use `lookup` to prepare a query for the original voucher. Pass the separately obtained response to `recover`. A missing or mismatched field, even a changed decimal representation in an item, can leave the outcome unresolved. Reconcile such cases manually. This crate does not send or retry a request.

For additional checks, use `check_units` with a fresh MTXCA unit catalog, `check_document_type` with the WSCT document catalog and `check_language` with the export language catalog. Use `permit_checks` to pair each WSFEX shipment permit with its destination. Call `confirm_permit` only with the reply to that exact request. ARCA returns status without repeating the permit or destination. Empty, rejected or ambiguous evidence requires review.

## MiPyME electronic credit invoices

Enable `specialized` and import `arca_rs_invoicing::specialized::credit`. The [offline examples](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-invoicing/tests/credit.rs) walk through a seller, a buyer and two separate intermediary roles. No account mutation or circulation operation was tested with ARCA.

1. **Establish who may act.** Build `Evidence::new` with a current `Scope`, the verified `Role`, Argentina's business date in `YYYY-MM-DD`, the oldest applicable check time and a lifetime bounded by the earliest expiry. Verify the mandate, parties, registrations, applicable activity, electronic tax domicile and legal deadlines independently. Use separate evidence per transaction. Rebuild it if any prerequisite changes. `plan.request(&scope, today)` checks the date, clock and scope before lending the typed request.
2. **Check whether the buyer meets the threshold.** `Evidence::threshold` prepares `consultarMontoObligadoRecepcion` for that buyer and issue date. `obligation` compares the exact peso total with the returned inclusive minimum. Keep the request and response together because the reply does not echo the buyer or date. Missing, inconsistent or observed data leaves the decision unresolved.
3. **Prepare the WSFEv1 request.** Pass a validated ordinary A, B or C draft, the original threshold response, a reserved number and `InvoiceTerms` to `invoice`. This flow supports one identified buyer and domestic pesos. Verify that the issuer owns the active CBU. The library compares the supplied owner with the issuer and checks all 22 digits, including both check digits. Supply all confirmed, unused type 91 delivery notes for the same parties and choose ADC or SCA. WSFE dates use `YYYYMMDD`. Use `lookup` and `recover` to compare a returned CAE with the request. Keep the full response private.
4. **Read the registry.** `vouchers` and `accounts` start with a counterparty and an ISO issue date range. Call `page` for each result and follow its `next` plan only when present. Keep filters stable and deduplicate across pages. Missing lists, observations and unclear pagination require review. Summaries omit some identifying data. Use `account` and `recover` to match the complete invoice and both parties before acting. Compare the recovered account number with the selected summary. Use `delivery_notes` for a separate check.
5. **Choose one action.** The issuer can change the channel on a modifiable account or prepare an ordinary goods note against one invoice. Use the ordinary invoice class in the note's reference. The library maps it to the matching FCE class. A rejected invoice supports only full annulment by credit note. A buyer can reject an invoice or a received note with a current reason and justification. `accept` covers a verified, unadjusted positive peso balance without notes, withholdings, payments or garnishments. For SCA it expressly omits the buyer CBU. Use the raw contract for other cases.
6. **Reconcile before proceeding.** On an accepted, outstanding ADC account the buyer can report full payment or the issuer can report to a listed depository account. The two actions compete. Persist the current state, serialize decisions and reload after each response. `review` compares the response key and result. Preserve observations. A timeout, unknown result or stale account calls for a new lookup. Never replay an uncertain write automatically.

**Intermediaries.** Both `consultarFacturasAceptadas` (SCA) and `consultarFacturasInformadas` (ADC) can move available invoices into a pending state. Treat retrieval as a write. Only the corresponding operator should use `receive_sca` or `confirm_agent`, for one previously retrieved pending item at a time. Confirm the source and account independently. Agent rejection requires a current numeric reason. An approved confirmation of rejection means the rejection was recorded. The SDK excludes `obtenerCuitsEmisores` because its SOAP binding is missing.

Sources checked on 14 December 2026 include [WSFEv1 4.8](https://www.arca.gob.ar/ws/documentacion/manuales/manual-desarrollador-ARCA-COMPG.pdf) rules 10016 and 10151–10232, [WSFECRED 2.0.3](https://servicioscf.afip.gob.ar/facturadecreditoelectronica/documentos/Manual_Desarrollador_WSFECRED_v2.0.3.pdf) sections 2.4 and 3, [WSFECREDSCA 1.3.0](https://servicioscf.afip.gob.ar/facturadecreditoelectronica/documentos/Manual_Desarrollador_WSFECREDSCA-1.3.0.pdf) and [WSFECREDAGENTE 1.1.0](https://servicioscf.afip.gob.ar/facturadecreditoelectronica/documentos/Manual_Desarrollador_WSFECREDAGENTE-1.1.0.pdf).

Voucher pages and full accounts check authorization type, currency rates and the issuer CBU when supplied. The [BCRA block layout](https://www.bcra.gob.ar/archivos/Pdfs/Texord/t-snp-spd.pdf#page=4) and [SNP3016, page 23](https://web2.bcra.gob.ar/Pdfs/SistemasFinancierosYdePagos/SNP3016.pdf#page=23) define independent modulo-10 checks using weights 9713. The checks cannot establish registration, ownership or whether the account is active. Delivery-note reconciliation requires issuer-matched type 91 entries, including when the supplied and returned keys agree.

**Compare the histories.** Obtain fresh responses for `account.history()` and `account.invoice_history()` in the same scope. Call `account.reconcile_histories(&account_reply, &invoice_reply)?` against the recovered detail. Each latest state and timestamp must match exactly once regardless of ordering. Within each history, use either local timestamps or RFC 3339 timestamps with explicit offsets, with at most nine fractional digits. If the detail changed between reads, fetch it again. Matching histories alone cannot prove which action caused a change or whether funds moved.

**Simulate the register.** The [movement tests](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-invoicing/tests/credit/movements.rs) exercise three independent scenarios. One ADC invoice reaches the depository and a separate ADC invoice is reported as fully settled. A third scenario changes the channel to SCA before acceptance and confirms receipt as the operator. The tests use separate synthetic reads for the opening, accepted and settled balances in pesos. They check role restrictions and competing actions against the refreshed account. The host must correlate intermediary records, serialize decisions and keep its own durable ledger. These examples never initiate a bank transfer.

## Verification

Run `cargo test --locked -p arca-rs-invoicing --all-features` from the workspace root. Tests exercise the typed fields, public multi-rate arithmetic, half-even ties, overflows, date windows and invalid associations. All fixtures use public or synthetic data.

Consulted on 14 December 2026. The [WSFEv1 v4.8 manual](https://www.arca.gob.ar/ws/documentacion/manuales/manual-desarrollador-ARCA-COMPG.pdf) covers request rules, rounding and VAT status by class. ARCA's [VAT code table](https://www.arca.gob.ar/iva/documentos/Libro-IVA-Digital-Tablas-del-Sistema.pdf) lists the rates.

Licensed under [MIT](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-invoicing/LICENSE-MIT) or [Apache-2.0](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-invoicing/LICENSE-APACHE), at your option.

## Restore the CAEA journal

[`Grant::restore`](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-invoicing/src/caea/replay.rs) rebuilds a complete journal without transmitting anything. Keep the original archive and an independent count under an exclusive lock. A failed restore requires investigation before continuing. The [restart examples](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-invoicing/tests/workflows/replay.rs) cover direct replies, independent reads, missing confirmations and the handoff to the next period.
