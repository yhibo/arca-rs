# arca-rs-workflows

[Español](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-workflows/README.es.md) · [Agriculture](https://github.com/yhibo/arca-rs/blob/main/docs/agriculture.md) · [Tax](https://github.com/yhibo/arca-rs/blob/main/docs/tax.md) · [crates.io](https://crates.io/crates/arca-rs-workflows) · [docs.rs](https://docs.rs/arca-rs-workflows/)

Prepare recovery queries from the original application record. This crate requires Rust 1.90 or later and makes no network calls. Add the crates.io dependencies below to `Cargo.toml` and keep only the service families you need.

```toml
[dependencies]
arca-rs = { version = "0.2.0", default-features = false }
arca-rs-workflows = { version = "0.2.0", features = ["agriculture", "tax", "invoicing"] }
```

| Feature | Use |
|---|---|
| None | `compare_unique` distinguishes missing, ambiguous and conflicting evidence. `transition::Change` prevents resolving the same instance twice. |
| `agriculture` | `Waybill` queries by order or CTG for road, rail, derivatives, destination and pipeline. `Coe` and `GrainOrder` cover primary and secondary grain settlements and certification. `DeliveryNote` preserves the different flour, sugar and meat request IDs. `Settlement` covers dairy, cane and livestock. Tobacco queries retain the text type. |
| `tax` | `sire::Withholding` checks numbered C2005 records, credit and adjustment references, dates, regime, condition and amounts. Prepare an issue request, look up a voucher and compare returned data. `by_certificate` and `cancellation` retain leading zeros. |
| `invoicing` | `Reference` creates separate bond, bond V1 and surety queries. It compares issuer, voucher key, currency and lexical total. The legacy binding does not enable a production endpoint. |

## Recovering an uncertain result

1. Bind a trusted environment, issuer, actor, service, operation, reference, schema version and policy revision. Verify eligibility, catalog and allowed transition for the role. Persist the original request and its pending state atomically before submission. `Change` is an in-memory value. Your application owns cross-process coordination and durability.
2. Perform an authorized status read using the original service. Keep the same contract. Use either the waybill reference or the CTG. For a settlement, select the issuing family.
3. Verify the business result, errors and completeness of every page. Recheck the grant and current state. Missing records remain pending. Conflicting or duplicate rows require review. Only a correlated business rejection may close an operation as rejected.
4. An exact comparison covers only the compared fields. Preserve observations and check authorization, remaining amounts, parties and line items before closing the operation. No automatic resubmission occurs.

For [SIRE IVA](https://www.arca.gob.ar/ws/sistemaIntegralRetenElect/SOAP-SIRE-IVA-Manualparaeldesarrollador_V1_0_0.pdf) use version 100, tax 216 and timestamps with milliseconds and an explicit offset. Voucher queries use the local withholding month. Verify the period and the regime-specific number format before sending. Supply the current catalogs and verify the original certificate. Uncorroborated external references remain pending. Write constructors only prepare data.

The number check follows table 5.3. Types 1–4 and 17–20 use `00001-00000001`, type 6 accepts up to 12 ASCII alphanumeric characters, and types 5, 9 and 11 accept up to 16. The withholding period must fit the lookup contract through December 2099.

## Interpreting evidence

These examples take decoded responses. Your application verifies and renews permissions, stores the original request and checks that the environment and issuer stay the same. Keep taxpayer identifiers, vouchers, security codes, files and SOAP envelopes out of logs.

```rust
use arca_rs::services::{wscpe, wsbfev1};
use arca_rs_workflows::{
    Error,
    agriculture::{Waybill, waybill::{Detail, Parties, Snapshot}},
    invoicing::{Decision, Submission},
};

fn road_record(
    key: &Waybill,
    parties: &Parties<'_>,
    reply: &wscpe::ConsultarCpeAutomotorResponse,
) -> Result<Snapshot, Error> {
    key.correlate(parties, Detail::Road(&reply.respuesta))
}

fn recover_bond(
    saved: &Submission<'_, wsbfev1::ClsBfeRequest>,
    lookup: &wsbfev1::BfeGetCmpResponse,
) -> Decision {
    saved.recover(lookup)
}
```

### Bonds and surety insurance

For [BFE V1](https://arca.gob.ar/fe/ayuda/documentos/WSBFEV1-Manual-Para-El-Desarrollador.pdf), [legacy BFE](https://www.arca.gob.ar/ws/WSBFE/WSBFE%20-%20Manual%20para%20el%20desarrollador_V1_1.pdf) and [SEG](https://www.arca.gob.ar/ws/documentacion/manuales/WSSEG-ManualParaElDesarrollador_ARCA.pdf), use `Reference::bind_bond`, `bind_legacy_bond` or `bind_surety` respectively. Supply the issuer, the saved request with an explicit date and the voucher type catalog response. This profile requires a single applicable type, items and an exchange rate. Use `review` for the direct acknowledgement or `recover` for the voucher lookup.

- `Approved` and `ApprovedWithObservations` require A, a 14-digit CAE and a consistent expiry. The direct reply echoes limited fields. The lookup also compares the recipient, currency, exchange rate, amounts and items with their original decimal spelling. BFE omits the zone in the lookup.
- `Rejected` requires R with a reason and no CAE or expiry. Keep the request open for reconciliation on service errors, incomplete data or discrepancies. Your application must prevent automatic closure on `Pending` and `Conflict`. See [tests for all three contracts](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-workflows/tests/sector_invoices.rs).

### Agriculture

- [WSCPE 2.2.2, §§2.6–2.9 and 4.2–4.4](https://www.arca.gob.ar/ws/documentos/manual-wscpe.pdf). `Waybill::correlate` checks the type, order or CTG, destination and consignee across six modes. The saved key supplies the applicant. Error 550 alone flags a PDF failure. For the next change, `Snapshot::check` compares the saved and current grants, including the exact request. For example, the destination reports arrival from AC to CF and the applicant reports a contingency from AC to CO. Edits, extensions and diversions also require comparing the changed details. The method table lists pipeline rejection while the state diagram omits it. The [local profile](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-workflows/tests/waybill.rs) leaves that case and other unsupported variants for review.
- [Destination issuance of grain derivatives, page 7](https://www.arca.gob.ar/actividadesAgropecuarias/documentos/Resumen-normativa-presentacion-CPDG-24-02-2023.pdf#page=7). For type 286 use `Waybill::by_order` and `check_destination_issue` with the destination plant holder. This profile covers the case where the holder is also the destination CUIT. `check_origin_decision` requires the origin actor, PO, the plant and a single matching pending entry. It checks cargo, transport, participants and consignee. Acceptance projects AC and refusal projects IN. Verify the subsequent status and the CTG of the activated waybill. Check SISA, plant registrations, addresses, permissions and catalogs separately. [Typed contract tests](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-workflows/tests/destination.rs).
- [WSLPG 1.25, §§2.4.6, 2.4.30–31 and 2.4.40–41](https://www.afip.gob.ar/ws/WSLiquiGranos/manual-wslpg.pdf). `GrainOrder` checks statuses against the order and COE. `advance` recovers an advance COE. `grains::contract_codes` retains distinct references and `adjustment_status` checks the original link. Review split secondary adjustments separately. A primary cancellation acknowledgement A may correspond to PA, which the local acknowledgement type omits. Look for AN on an independent read. For certificates, the depositary requests cancellation from AC and the depositor confirms if the next read reports PA. [Test cases](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-workflows/tests/grains.rs).
- [Flour](https://www.arca.gob.ar/ws/remitoHTSDMT/Manual_Desarrollador_WSREMHARINA_v2.9.pdf), [sugar](https://www.arca.gob.ar/ws/remitoElecAzucar/Manual-DesarrolladorWSREMAZUCAR%20v2_0_9.pdf) and [meat](https://www.arca.gob.ar/ws/remitoElecCarnico/Manual_Desarrollador_WSREMCARNE_v3_6.pdf). `DeliveryNote` checks issuer cancellation in PEM, issuer correction in NCO and approval or denial by the owner or depositary according to the catalog, respectively. Retain the meat issuer separately because the reply omits it. For [CATHE](https://www.arca.gob.ar/ws/WSTABACO/Manual_Desarrollador_WSTABACO_v1_0.pdf), `distribution::ownership_decision` matches the request and requires the seller in PV or buyer in PC. Another party may still have to approve. [Test cases](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-workflows/tests/distribution.rs).
- [Settlements](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-workflows/tests/settlements.rs). The `*_candidate` methods on `Settlement` and `settlements::tobacco_candidate` return a positive CAE with a reported expiry. They check [dairy](https://www.arca.gob.ar/ws/wslum/manual_wslum1.4.pdf) buyer, farmer and adjustment, [cane](https://www.arca.gob.ar/ws/WSLCA/manual_wslca.pdf) price adjustment lines, [tobacco](https://www.arca.gob.ar/ws/tabaco/manual-wsltv-1.4.pdf) adjusted CAEs and [livestock or poultry](https://www.arca.gob.ar/ws/WSLSP/manual_wslsp_2.0.6.pdf) adjusted voucher or recipient document respectively. Review physical cane corrections and the original poultry voucher separately. The poultry lookup omits the adjustment link.
- [Economic checks](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-workflows/tests/summary_amounts.rs). After matching the header, pass the same reply and a complete, independently calculated summary to `settlements::totals::{dairy, cane, tobacco, livestock, poultry}`. For the last two, pass the original operation code as the second argument. Decimal spellings must also match. The additive totals for dairy (table 7), cane (§4.1) and the signed livestock and poultry net (§4.4.4) are checked in exact cents. Tobacco uses direct comparison without inferring formulas from examples. Missing amounts or those requiring rounding need review. Never substitute zero.

### Tax and permissions

For [SIRE](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-workflows/tests/sire.rs), `issue_lookup` uses the issue receipt number and `Withholding::reconcile_issue` compares it against the query and returned rows. `cancellation_lookup` uses the cancelling certificate number. Verify its relationship to the original separately.

For [DDJJ](https://www.arca.gob.ar/ws/wsddjj/WSPresentaciondeDDJJManualparaelDesarrollador.pdf), [WSRGIVA](https://www.arca.gob.ar/ws/documentacion/manuales/manualdesarrolladorWSRGIVA.pdf) and [WSCEC](https://www.arca.gob.ar/ws/wscec/manual-wscec.pdf), save a `Grant<tax::Profile>` with the contract and reviewed schema version or fingerprint. Increment the revision on schema or permission changes. Your application must resolve schema differences and revalidate access.

- [`tax::filing`](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-workflows/tests/tax.rs) checks the four identifying fields and the transaction when available. MD5 is a protocol field. Protect the original file separately.
- [`tax::perceptions`](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-workflows/tests/tax.rs) preserves input order for one to 100 subjects and goods type 1. It distinguishes missing rows, validity, per-subject errors 4001–4003 and cases requiring review. The call can notify subjects. Never retry automatically or derive a rate from a code.
- [`tax::ExportSearch`](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-workflows/tests/export_search.rs) continues an existing query. Use `request` and `accept` with fresh permissions. PE is pending, TE can require more pages and CA requires error evidence. A duplicate across pages prevents advancement. The cursor stores one key per voucher in memory.

Sources consulted on 14 December 2026. Checks cover the listed keys and relationships. Verify amounts, dates, remaining items, catalogs and sector permissions before relying on a result. Tests use synthetic data without submission or ARCA certification.

## Local checks

Run these checks from the [repository root](https://github.com/yhibo/arca-rs).

```sh
cargo test --locked -p arca-rs-workflows --all-features
cargo test --locked -p arca-rs-cli --test changes
```

The CLI tests apply the same scope, revision, rejection and missing-response checks to every operation classified as potentially changing state. This exercise cannot establish an ARCA role or live business acceptance. It uses no fiscal operations or tokens.
