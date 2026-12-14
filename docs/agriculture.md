# Agricultural services in Rust

English | [Español](agriculture.es.md)

Choose a waybill, settlement, tobacco or delivery note query and open its XML example. The ten cases compare a request and a response using each service’s contract. Run them locally without credentials. A sandbox lookup requires an identity authorized for the service and the record.

```toml
[dependencies]
arca-rs = { version = "0.1", default-features = false, features = ["agriculture"] }
```

To prepare recovery queries from original records, use [arca-rs-workflows](../crates/arca-rs-workflows/README.md) with the feature `agriculture`.

## What was verified

| Environment | Evidence in the [0.1.0 verification report](verification.md) |
|---|---|
| Local | The [contract tests](../src/contracts.rs) cover all 299 operations with 299 synthetic request and response pairs and 848 additional XML documents. The tests simulate HTTP, WSAA where needed and all 117 writes. The 10 status calls have empty SOAP request bodies. |
| Public sandbox | All 10 status responses decoded. |
| Authenticated sandbox | 83 catalog reads passed. Another 16 [private issuer checks](verification.md#additional-private-checks) and 64 [synthetic lookups](verification.md#synthetic-lookups) were recorded without publishing business outcomes. |
| Uncalled in the sandbox | 9 reads and all 117 writes. |
| Production | No calls. |

[Service results](services.md#agriculture) · [Operation matrix](coverage.md) · [Manuals, WSDL and WSAA names](sources.md)

## Choose a query

All ten operations are marked **Synthetic check** in the matrix. A sandbox query with synthetic data may have returned a rejection or an inconclusive result. Retrieving and matching a valid record remains to be demonstrated for each profile.

Each row links to the module and its manual or contract. The arrow connects the exact SOAP operation name to the Rust request type. The profile illustrates a party who might run the query. Confirm the represented party’s permissions and involvement in the transaction with ARCA. XML links point to one-based fixture lines. These examples show how to encode fields and may combine mutually exclusive search keys.

### Waybills and settlements

| Module and source | Operation | Profile | Task and check | XML |
|---|---|---|---|---|
| [`wscpe`](../src/services/wscpe.rs) · [Manual 2.2.2](https://www.arca.gob.ar/ws/documentos/manual-wscpe.pdf) | `consultarCPEAutomotor` → `ConsultarCpeAutomotor` | Waybill applicant | Look up a road grain waybill by `nroCTG` or the `cartaPorte` key. Match `sucursal` and `nroOrden` in the header. Check `estado` and `fechaVencimiento` before scheduling unloading. | [L62](../tests/fixtures/wscpe.tsv#L62) |
| [`wslpg`](../src/services/wslpg.rs) · [WSDL](https://fwshomo.afip.gov.ar/wslpg/LpgService?wsdl) | `lsgConsultarXCoe` → `LsgConsultarXCoe` | Secondary settlement issuer | Find a secondary grain settlement by `coe`. Inspect `errores` and `erroresFormato` and read every entry in `liquidaciones`. An adjustment can include both a debit and a credit. | [L28](../tests/fixtures/wslpg.tsv#L28) |
| [`wslum`](../src/services/wslum.rs) · [Manual 1.4](https://www.arca.gob.ar/ws/wslum/manual_wslum1.4.pdf) | `consultarLiquidacionPorCae` → `ConsultarLiquidacionPorCae` | Dairy buyer issuing the monthly settlement | Retrieve a monthly dairy settlement by `cae`. Compare `periodo`, `puntoVenta` and `nroComprobante` in its header with your month-end records. Request `pdf` only if a copy is needed. | [L8](../tests/fixtures/wslum.tsv#L8) |
| [`wslca`](../src/services/wslca.rs) · [Manual 1.0.1](https://www.arca.gob.ar/ws/WSLCA/manual_wslca.pdf) | `consultarLiquidacionPorNroComprobante` → `ConsultarLiquidacionPorNroComprobante` | Purchase settlement issuer | Find a sugar cane purchase by `puntoVenta`, `tipoComprobante` and `nroComprobante`. Inspect `autorizacion` and `fechaVencimientoCae`. If `ajuste` is present, check for returned goods. | [L12](../tests/fixtures/wslca.tsv#L12) |
| [`wsltv`](../src/services/wsltv.rs) · [Manual 1.4](https://www.arca.gob.ar/ws/tabaco/manual-wsltv-1.4.pdf) | `consultarLiquidacionXCAE` → `ConsultarLiquidacionXcae` | Green tobacco settlement issuer | Retrieve a green tobacco purchase by `cae`. Match `codDepositoAcopio`, `puntoVenta` and `nroComprobante` in the header before reconciling the purchase. | [L10](../tests/fixtures/wsltv.tsv#L10) |
| [`wslsp`](../src/services/wslsp.rs) · [Manual 2.0.6](https://www.arca.gob.ar/ws/WSLSP/manual_wslsp_2.0.6.pdf) | `consultarLiquidacionPorNroComprobante` → `ConsultarLiquidacionPorNroComprobante` | Cattle or hog settlement issuer | Query by `puntoVenta`, `tipoComprobante` and `nroComprobante`. Check `codOperacion` and the header’s `cae`. For poultry use `consultarLiquidacionAvicolaPorNroComp` per section 4.7 of the manual. | [L18](../tests/fixtures/wslsp.tsv#L18) |

The [ARCA catalog](https://www.arca.gob.ar/ws/documentacion/catalogo.asp) lists `wslpg` manual 1.25. Its link returned HTTP 404 when checked on 14 December 2026. The SDK uses the sandbox WSDL for the contract. An [earlier manual, section 2.3.28](https://www.arca.gob.ar/ws/WSLiquiGranos/manual_wslpg_1.15.pdf#page=173), describes multiple results for a single COE. Confirm current rules before use.

The SDK keeps the production endpoint for `wslum` disabled. The [WSAA selector](../src/client/audiences.rs) recognizes `wslum` in the sandbox. Changing the service name does not enable production.

### Tobacco and electronic delivery notes

| Module and source | Operation | Profile | Task and check | XML |
|---|---|---|---|---|
| [`wstabaco`](../src/services/wstabaco.rs) · [Manual 1.0](https://www.arca.gob.ar/ws/WSTABACO/Manual_Desarrollador_WSTABACO_v1_0.pdf) | `consultarSolicitudCambioTitular` → `ConsultarSolicitudCambioTitular` | Party reporting a CATHE ownership change | Find a tobacco ownership transfer without physical movement by `idSolicitud`. Match the identifier and inspect `errores`, `estado` and the codes in `arrayCathes` before updating inventory. | [L16](../tests/fixtures/wstabaco.tsv#L16) |
| [`wsremharina`](../src/services/wsremharina.rs) · [Manual 2.9](https://www.arca.gob.ar/ws/remitoHTSDMT/Manual_Desarrollador_WSREMHARINA_v2.9.pdf) | `consultarRemitosReceptor` → `ConsultarRemitosReceptor` | Flour recipient | List pending delivery notes with `estadoRecepcion` set to `PEN`. Keep filters fixed and increment `nroPagina` while `hayMas` is `S`. Use `codRemito` to retrieve details. | [L21](../tests/fixtures/wsremharina.tsv#L21) |
| [`wsremazucar`](../src/services/wsremazucar.rs) · [Manual 2.0.9](https://www.arca.gob.ar/ws/remitoElecAzucar/Manual-DesarrolladorWSREMAZUCAR%20v2_0_9.pdf) | `consultarRemitosTitular` → `ConsultarRemitosTitular` | Goods owner | List sugar or alcohol delivery notes between `fechaDesde` and `fechaHasta` in one calendar year, at most 31 days apart. Compare `numeroPagina` with `maxPaginas` and `cuitTitularMercaderia` with the expected owner. | [L19](../tests/fixtures/wsremazucar.tsv#L19) |
| [`wsremcarne`](../src/services/wsremcarne.rs) · [Manual 3.6](https://www.arca.gob.ar/ws/remitoElecCarnico/Manual_Desarrollador_WSREMCARNE_v3_6.pdf) | `consultarEstadosRemito` → `ConsultarEstadosRemito` | Meat delivery note issuer | Reconstruct a meat delivery note’s history by `codRemito`. Verify that the reply identifies the same note. In `arrayEstados`, inspect each `estado` and its `fecha` before deciding whether the goods were received. | [L23](../tests/fixtures/wsremcarne.tsv#L23) |

The `wsremazucar` manual 2.0.9 is marked as a draft. Confirm pagination and participant rules for the deployed version.

## Reproduce the ten cases locally

Run the command from the repository root with dependencies already cached. Expect **10 passed**. Each [Rust case](../src/contract_cases.rs) uses a local server, the indicated XML pair and two rows from the [alternatives table](../tests/fixtures/alternatives.tsv). Across these ten queries the table adds 29 XML documents. The [inventory](../tests/fixtures/dispatch.tsv) lists all ten operations as SOAP 1.1 reads with WSAA.

```sh
cargo test --frozen -p arca-rs --lib --no-default-features --features agriculture -- --exact \
  contracts::wscpe::consultar_cpe_automotor \
  contracts::wslpg::lsg_consultar_x_coe \
  contracts::wslum::consultar_liquidacion_por_cae \
  contracts::wslca::consultar_liquidacion_por_nro_comprobante \
  contracts::wsltv::consultar_liquidacion_xcae \
  contracts::wslsp::consultar_liquidacion_por_nro_comprobante \
  contracts::wstabaco::consultar_solicitud_cambio_titular \
  contracts::wsremharina::consultar_remitos_receptor \
  contracts::wsremazucar::consultar_remitos_titular \
  contracts::wsremcarne::consultar_estados_remito
```

To test all 75 waybill operations, run `cargo test --frozen -p arca-rs --lib --no-default-features --features agriculture -- contracts::wscpe::`. Replace `wscpe` with a different module to check that service.

## Inspect a page of delivery notes

In `wsremharina` the page number and continuation flag are optional in the contract. If you expect records and the list or pagination fields are missing, keep the case for review. This local function distinguishes reported errors from incomplete results. It returns rows only when the requested page number and required fields match.

```rust
use arca_rs::services::wsremharina::{ConsultarRemitosReceptorResponse, InfoRemitoType};

enum Page<'a> {
    Errors,
    Incomplete,
    Ready { rows: &'a [InfoRemitoType], more: bool },
}

fn inspect(reply: &ConsultarRemitosReceptorResponse, expected: i16) -> Page<'_> {
    let page = &reply.consultar_remitos_return;
    if page.array_errores.is_some() || page.array_errores_formato.is_some() {
        return Page::Errors;
    }
    if expected < 1 || page.nro_pagina != Some(expected) {
        return Page::Incomplete;
    }
    match (&page.array_remitos, page.hay_mas.as_deref()) {
        (Some(list), Some(flag @ ("S" | "N"))) if !list.info_remito.is_empty() => {
            Page::Ready { rows: &list.info_remito, more: flag == "S" }
        }
        _ => Page::Incomplete,
    }
}
```

For flour shipments already received, use dates in one calendar year at most 31 days apart. Pending queries (`PEN`) ignore the date range. Each page holds up to 2,000 entries. Keep filters fixed and stop if a result remains unresolved. The sugar service uses `numeroPagina` and `maxPaginas`. Apply the pagination rules for each service separately.

## Before a sandbox lookup

1. Follow the [setup guide](security.md) with a dedicated test identity. Confirm the WSASS association, represented party, sector role and access to an agreed fictional record. Stay with local tests until those prerequisites are met.
2. Build the client with `Client::builder().identity(cuit, credentials).build()?`. It defaults to the sandbox. Choose one search key allowed by the manual. For example, look up an assigned test CTG or a waybill key in `wscpe`.
3. `client.execute(&request).await?` contacts ARCA. The SDK adds WSAA data. Check format and business errors before comparing details with the expected record. Missing mandatory fields may produce `Error::Malformed`. See the [settlement and delivery note regressions](../src/contracts/business.rs).
4. Record only the service, operation and check outcome. Keep identifiers, contracts, certificates, PDFs and original messages out of the repository and logs. Never submit the sample XML to ARCA. Reconcile a write with an uncertain outcome before considering another submission.
