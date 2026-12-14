# arca-rs-workflows

[Español](README.es.md) · [Agriculture](../../docs/agriculture.md) · [Tax](../../docs/tax.md)

Prepare recovery queries from the original application record. This local crate requires Rust 1.90 and makes no network calls. Select just the service families you need. Use the same checkout for all packages.

```toml
[dependencies]
arca-rs-workflows = { path = "../arca-rs/crates/arca-rs-workflows", features = ["agriculture", "tax", "invoicing"] }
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

## Local checks

```sh
cargo test --locked -p arca-rs-workflows --all-features
cargo test --locked -p arca-rs-cli --test changes
```

The CLI tests apply the same scope, revision, rejection and missing-response checks to every operation classified as potentially changing state. This exercise cannot establish an ARCA role or live business acceptance. It uses no fiscal operations or tokens.
