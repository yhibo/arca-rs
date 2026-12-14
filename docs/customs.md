# Customs services in Rust

English | [Español](customs.es.md)

Pick a task below and open its XML fixture to compare the request with the response. All 24 services have typed bindings in `arca-rs`. The examples use **17 reads and 7 simulated writes**. Each requires a specific customs profile for a live exchange.

```toml
[dependencies]
arca-rs = { version = "0.1", default-features = false, features = ["customs"] }
```

## What has been verified

| Layer | Evidence in the [0.1.0 snapshot](verification.md) |
|---|---|
| Local | 248 operations, 248 synthetic XML pairs and 574 additional XML cases. The [contract tests](../src/contracts.rs) exercise local HTTP, simulated WSAA where required, dispatch rules and response decoding. |
| Public homologación | 24 status calls and ENYSA’s `GetVersion` returned decodable responses. In [14 status replies](services.md#component-reports) at least one component reported a value other than `OK`. Check the service before relying on it. |
| Authenticated homologación | Zero business calls recorded. The 0.1.0 snapshot listed 160 authenticated reads and 63 potential writes. The current classification yields 150 and 73 respectively. All need role-specific verification. |
| Production | Zero calls. |

[Service counts](services.md#customs) · [Operation matrix](coverage.md) · [Manuals, WSDLs and WSAA names](sources.md)

**Pending notifications.** The ten `wutidestinaciones` detail methods in [section b, pages 11–12](https://www.arca.gob.ar/genericos/documentos/ManualDesarrollo_WutiDestinaciones.pdf#page=11) can consume pending items for a location or taxpayer. Save the lookup key and scope before invoking them. Reconcile lost replies before considering a repeat call. The `Pnd*` methods list pending items.

## Choose an operation

The first column links to the module under `arca_rs::services` and the ARCA manual. The operation is the exact SOAP name. An arrow gives the Rust request type when the spelling differs. Each XML link identifies a one-based row in a local fixture. The profile column lists relevant agent types, roles or programs. Confirm access for your specific operation and represented entity.

### Reference tables and declarations

| Module and manual | Operation | Profile | Task and check | XML |
|---|---|---|---|---|
| [`wgestabref`](../src/services/wgestabref.rs) · [Manual 1.1](https://www.arca.gob.ar/ws/documentos/Manual_del_Desarrollador_wgestabref.pdf) | `ListaPaisesAduanas` | `EXTE` | Read the country or customs office table selected by `IdReferencia`. Check `CodError`, the returned reference and the validity dates before caching entries. | [L4](../tests/fixtures/wgestabref.tsv#L4) |
| [`wconsdeclaracion`](../src/services/wconsdeclaracion.rs) · [Manual 2.6.0](https://www.arca.gob.ar/moa/documentos/nuevos/ManualDesarrolladorWconsdeclaracion.pdf) | `DetalladaEstado` | MOA | Look up one declaration by `argIdentificadorDestinacion`. Check `ListaErrores` before reading `Estado`. | [L7](../tests/fixtures/wconsdeclaracion.tsv#L7) |
| [`wconscuit`](../src/services/wconscuit.rs) · [Manual 2.1.0](https://www.arca.gob.ar/moa/documentos/nuevos/Manual_del_Desarrollador_wconscuit.pdf) | `ConsultarBenefExpoTot` | MOA | Get export benefit totals for the authorized exporter. Group by status and keep empty results distinct from zero amounts. | [L11](../tests/fixtures/wconscuit.tsv#L11) |
| [`wconsrecaudacion`](../src/services/wconsrecaudacion.rs) · [Manual 2.4](https://www.arca.gob.ar/moa/documentos/nuevos/Manual_del_Desarrollador_wconsrecaudacion.pdf) | `ConsultarVepXDestinacion` | MOA | Find electronic payment slips (VEPs) linked to a declaration. Match `DocumentoReferencia` and the represented parties before interpreting `Resultado`. | [L20](../tests/fixtures/wconsrecaudacion.tsv#L20) |
| [`wutigopdeclaraciones`](../src/services/wutigopdeclaraciones.rs) · [Manual 2025-06](https://www.arca.gob.ar/USAduaneros/documentos/WutiGOPDeclaraciones_NuevoEsquema_Manual-Usuario_.pdf) | `ListaGOPEstados` → `ListaGopEstados` | GOP · `DEPO` / `EXTE` | Read `EstadosDeclaracion` for one `IdDecla` at the selected customs office and operating site. Check `Recibo` first. | [L8](../tests/fixtures/wutigopdeclaraciones.tsv#L8) |
| [`wgesinv`](../src/services/wgesinv.rs) · [Manual 2020-12-11](https://www.arca.gob.ar/ws/WGESINV/wgesinv-ManualParaElDesarrollador.pdf) | `ConsultaDespachosPendientes` | INV · `OTEN` / `EXTE` | Reconcile pending wine export declarations by transaction. Compare `CantidadTotal` with the category counts and keep reversals separate. | [L6](../tests/fixtures/wgesinv.tsv#L6) |

The [MOA manuals](https://www.arca.gob.ar/moa/ayuda/manuales.asp) describe how the agent and represented company constrain each query. Common agent types include `IMEX`, `IEOC`, `DESP` and `USUD`. Verify the specific method for the selected role. For `wgestabref`, the manual also lists `TRSP` and uses role `EXTE`. The manual calls the table parameter `argNombreTabla`. The pinned schema uses `IdReferencia`, exposed as `id_referencia` in Rust. Confirm the mapping during homologación.

### Custody and digitization

| Module and manual | Operation | Profile | Task and check | XML |
|---|---|---|---|---|
| [`wconsdepfiel`](../src/services/wconsdepfiel.rs) · [Manual 1.7](https://www.arca.gob.ar/ws/documentos/Manual-Desarrollador-wConsDepFiel.pdf) | `ListaEstado` | `PSAD`, `DESP` | Check a file by folder code and file number. Verify the applicable ticket or SIGEA reference, then inspect `Recibo` and `LegajoEstado`. | [L2](../tests/fixtures/wconsdepfiel.tsv#L2) |
| [`wconsdepositariofiel`](../src/services/wconsdepositariofiel.rs) · [Manual 1.0.3](https://www.arca.gob.ar/moa/documentos/nuevos/Manual_del_Desarrollador_wconsdepositariofiel.pdf) | `ConsultarHistorialDelLegajo` | MOA | Reconstruct one file’s history by `IdLegajo`. Look for execution errors before interpreting the sequence in `Resultado`. | [L1](../tests/fixtures/wconsdepositariofiel.tsv#L1) |
| [`wdigdepfiel`](../src/services/wdigdepfiel.rs) · [Manual 1.6](https://www.arca.gob.ar/ws/documentos/ManualDesaDigDepFiel.pdf) | `AvisoDigit` | `PSAD`, `DESP` | **Write** Simulate notice of completed digitization. Match the file number, document families, total and hash, then check `codError`. | [L2](../tests/fixtures/wdigdepfiel.tsv#L2) |

For `wconsdepfiel` and `wdigdepfiel`, the agent is a filing and digitization provider (`PSAD`) or customs broker (`DESP`) with role `EXTE`. Check which stage the operator can report. The file’s business ticket is separate from the WSAA access ticket.

### Warehouse, transit and vehicle records

| Module and manual | Operation | Profile | Task and check | XML |
|---|---|---|---|---|
| [`wdepmovimientos`](../src/services/wdepmovimientos.rs) · [Manual 0.13.00](https://www.arca.gob.ar/ws/WDEPMOVIMIENTOS/wdepmovimientos-ManualParaElDesarrollador.pdf) | `WdepListaTitulosPorContenedor` | `DEPO` / `EXTE` | List transport documents for a container. Match `IdContenedor`, customs office and operating site before inspecting `Contenedor`. | [L5](../tests/fixtures/wdepmovimientos.tsv#L5) |
| [`wutidestinaciones`](../src/services/wutidestinaciones.rs) · [Manual 1.5](https://www.arca.gob.ar/genericos/documentos/ManualDesarrollo_WutiDestinaciones.pdf) | `ConsultaPorContenedor` | `DEPO` / `EXTE` | Look up a container at the authorized site. Check `Recibo` and reconcile `Manifiestos` against the container identifier. | [L23](../tests/fixtures/wutidestinaciones.tsv#L23) |
| [`wdiautides`](../src/services/wdiautides.rs) · [Manual 1.5.2](https://www.arca.gob.ar/ws/WDIAUTIDES/ManualDesarrollador-WdiaUtiDEs.pdf) | `ConsultaDispositivo` | PEMA · `OTEN` / `EXTE` | Look up an electronic monitoring device by ID. Check `Recibo` and match the requested ID to `Dispositivos`. | [L1](../tests/fixtures/wdiautides.tsv#L1) |
| [`wssv`](../src/services/wssv.rs) · [Manual 1](https://www.arca.gob.ar/ws/WSSV/WSSV-ManualParaElDesarrollador.pdf) | `ListarTrasladosActivos` | OLS | List active transfers for the operator. Check `RError.ErrNum` before matching transfer, seal and route identifiers. | [L5](../tests/fixtures/wssv.tsv#L5) |
| [`wenysa`](../src/services/wenysa.rs) · [Manual 0.1](https://www.arca.gob.ar/ws/wEnysa/wEnysa-ManualDesarrollador.pdf) | `ConsultaDatosVehiculo` | `OTEN` / `EXTE` | Retrieve a vehicle exit form. Match the year, transaction type, customs office and number echoed in the reply and inspect `msgError`. | [L4](../tests/fixtures/wenysa.tsv#L4) |
| [`wgesprecintosdepfis`](../src/services/wgesprecintosdepfis.rs) · [Manual 1.3.2](https://www.arca.gob.ar/ws/WSCES/ManualDesa-wgesprecintosdepfis.pdf) | `ConsultarPrecintosPendientes` | `ISTA` / `EXTE` | Inspect pending seals locally. Check `Recibo` before separating pending actions in `PrecintosPendientes`. | [L1](../tests/fixtures/wgesprecintosdepfis.tsv#L1) |

The [ARCA directory](https://www.arca.gob.ar/ws/documentacion/catalogo.asp) marks RG 3871/16 as repealed for WSCES. Keep `wgesprecintosdepfis` offline until ARCA confirms the applicable process. ENYSA also requires the operator’s connection office and site in its authentication record. The [terminal and warehouse service description](https://servicios3.arca.gob.ar/dia/ws/wdepMovimientos/wdepMovimientos.asmx) lists the container lookup.

### Shipping notices and sea freight

| Module and manual | Operation | Profile | Task and check | XML |
|---|---|---|---|---|
| [`wconscomunicacionembarque`](../src/services/wconscomunicacionembarque.rs) · [Manual 1.1](https://arca.gob.ar/operadoresComercioExterior/comunicacion-de-embarque/documentos/Manual-del-Desarrollador-wconsomunicacionembarque-consulta.pdf) | `ObtenerConsultaEstadosCOEM` → `ObtenerConsultaEstadosCoem` | `TRSP`, `DEPO`, `OPMU` | Query shipping notices (COEM) under one `identificadorCabecera`. Inspect `Errores`, then reconcile each notice and its status. | [L1](../tests/fixtures/wconscomunicacionembarque.tsv#L1) |
| [`wgescomunicacionembarque`](../src/services/wgescomunicacionembarque.rs) · [Manual 1.6](https://www.arca.gob.ar/operadoresComercioExterior/comunicacion-de-embarque/documentos/ManualdelDesarrolladorwgescomunicacionembarque.pdf) | `RegistrarCOEM` → `RegistrarCoem` | `TRSP`, `DEPO` | **Write** Simulate registering a COEM against an existing `IdentificadorCaratula`. Check `ListaErrores` and plan a separate status read. | [L4](../tests/fixtures/wgescomunicacionembarque.tsv#L4) |
| [`wgesinformacionanticipada`](../src/services/wgesinformacionanticipada.rs) · [Manual 4.11](https://arca.gob.ar/manifiestos-carga-importacion/via-maritima/manuales/documentos/Manual_del_Desarrollador_wgesinformacionanticipada-2.pdf) | `RegistrarViaje` | ATA MT · `TRSP` | **Write** Simulate registering a sea voyage. Keep `IdTransaccion` separate from the returned `IdentificadorViaje`. Check `ListaErrores` before using it. | [L1](../tests/fixtures/wgesinformacionanticipada.tsv#L1) |

COEM queries and registrations use separate services. An operator allowed to look up a notice may lack registration rights. For maritime traffic, check the reference tables for customs offices, ports and packaging before constructing the voyage.

### Advance air cargo information

| Module and manual | Operation | Profile | Task and check | XML |
|---|---|---|---|---|
| [`wgesinfantiataxffm`](../src/services/wgesinfantiataxffm.rs) · [Manual 1.6](https://www.arca.gob.ar/manifiestos-carga-importacion/via-aerea/informacion-anticipada/documentos/ManualDesarrollador-wGesInfAntIataXFFM.pdf) | `InfAntIataXFFM` → `InfAntIataXffm` | IATA · XFFM | **Write** Simulate a `FlightManifest`. Match all waybills to the flight and retain the transaction number for the acknowledgment. | [L1](../tests/fixtures/wgesinfantiataxffm.tsv#L1) |
| [`wgesinfantiataxfwb`](../src/services/wgesinfantiataxfwb.rs) · [Manual 1.7](https://www.arca.gob.ar/manifiestos-carga-importacion/via-aerea/informacion-anticipada/documentos/ManualDesarrollador-wGesInfAntIataXFWB.pdf) | `InfAntIataXFWB` → `InfAntIataXfwb` | IATA · XFWB | **Write** Simulate a `Waybill` for a master air waybill. Match its reference to the entry in the flight manifest. | [L1](../tests/fixtures/wgesinfantiataxfwb.tsv#L1) |
| [`wgesinfantiataxfhl`](../src/services/wgesinfantiataxfhl.rs) · [Manual 1.5](https://www.arca.gob.ar/manifiestos-carga-importacion/via-aerea/informacion-anticipada/documentos/ManualDesarrollador-wGesInfAntIataXFHL.pdf) | `InfAntIataXFHL` → `InfAntIataXfhl` | IATA · XFHL | **Write** Simulate a `HouseManifest`. Check that the house waybills belong to the same master waybill. | [L1](../tests/fixtures/wgesinfantiataxfhl.tsv#L1) |
| [`wgesinfantiataxfzb`](../src/services/wgesinfantiataxfzb.rs) · [Manual 1.5](https://arca.gob.ar/manifiestos-carga-importacion/via-aerea/informacion-anticipada/documentos/ManualDesarrollador-wGesInfAntIataXFZB.pdf) | `InfAntIataXFZB` → `InfAntIataXfzb` | IATA · XFZB | **Write** Simulate a `HouseWaybill`. Link one house waybill’s details to the corresponding XFHL entry. | [L1](../tests/fixtures/wgesinfantiataxfzb.tsv#L1) |

The [air cargo guide](https://arca.gob.ar/manifiestos-carga-importacion/via-aerea/informacion-anticipada/alcance.asp) explains how the four messages relate. Their manuals specify `TRSP` followed by the airline’s three-character IATA prefix and role `EXTE`. Each request carries `NroTransaccion`. The binding returns the XFNM acknowledgment as optional text. Validate its contents separately. Preserve the original document and transaction key if the applicable manual calls for retransmission.

### Courier and duty-free shops

| Module and manual | Operation | Profile | Task and check | XML |
|---|---|---|---|---|
| [`wgescouparticulares`](../src/services/wgescouparticulares.rs) · [Manual 1.0](https://www.arca.gob.ar/aplicativos/oProgramasAduaneros/aida/documentos/Manual_del_Desarrollador_wgescouparticulares.pdf) | `ConsultarEnvioNoConfirmado` | `COUR` | Check whether a courier shipment was confirmed. Reconcile the tracking reference and inspect `ListaErrores` before using `EnvioConfirmado`. | [L2](../tests/fixtures/wgescouparticulares.tsv#L2) |
| [`wgestiendaslibres`](../src/services/wgestiendaslibres.rs) · [Manual 1.2](https://www.arca.gob.ar/ws/documentos/ManualDesa-wgestiendaslibres.pdf) | `ConsultarStock` | `TILI` | Check stock by site. Reconcile `ListaStockMercaderia` with the selected product, NCM classification and origin. | [L11](../tests/fixtures/wgestiendaslibres.tsv#L11) |

The SDK disables the production destination for `wgescouparticulares`. Setting a WSAA name cannot enable it. Use the corresponding agent code as the role in these two services.

## Reproduce the 24 cases offline

From a checkout of this repository with dependencies already cached, run the following command. The expected result is **24 passed**. The [Rust cases](../src/contract_cases.rs) use loopback servers, the linked fixture rows, [alternate XML](../tests/fixtures/alternatives.tsv) and the [dispatch inventory](../tests/fixtures/dispatch.tsv). They need no certificate. Even the seven write cases stay local.

```sh
cargo test --frozen -p arca-rs --lib --no-default-features --features customs -- --exact \
  contracts::wgestabref::lista_paises_aduanas \
  contracts::wconsdeclaracion::detallada_estado \
  contracts::wconscuit::consultar_benef_expo_tot \
  contracts::wconsrecaudacion::consultar_vep_x_destinacion \
  contracts::wutigopdeclaraciones::lista_gop_estados \
  contracts::wgesinv::consulta_despachos_pendientes \
  contracts::wconsdepfiel::lista_estado \
  contracts::wconsdepositariofiel::consultar_historial_del_legajo \
  contracts::wdigdepfiel::aviso_digit \
  contracts::wdepmovimientos::wdep_lista_titulos_por_contenedor \
  contracts::wutidestinaciones::consulta_por_contenedor \
  contracts::wdiautides::consulta_dispositivo \
  contracts::wssv::listar_traslados_activos \
  contracts::wenysa::consulta_datos_vehiculo \
  contracts::wgesprecintosdepfis::consultar_precintos_pendientes \
  contracts::wconscomunicacionembarque::obtener_consulta_estados_coem \
  contracts::wgescomunicacionembarque::registrar_coem \
  contracts::wgesinformacionanticipada::registrar_viaje \
  contracts::wgesinfantiataxffm::inf_ant_iata_xffm \
  contracts::wgesinfantiataxfwb::inf_ant_iata_xfwb \
  contracts::wgesinfantiataxfhl::inf_ant_iata_xfhl \
  contracts::wgesinfantiataxfzb::inf_ant_iata_xfzb \
  contracts::wgescouparticulares::consultar_envio_no_confirmado \
  contracts::wgestiendaslibres::consultar_stock
```

To exercise all seven WSSV operations locally, run `cargo test --frozen -p arca-rs --lib --no-default-features --features customs -- contracts::wssv::`. Substitute another module name to cover its operations. Leave the live tests ignored.

## Read the business result

A decoded SOAP response can carry a rejection. For WSSV, the manual defines `RError.ErrNum = 0` as success. This local classifier preserves the rejection code and treats missing evidence as incomplete. An explicit empty list stays empty. Inspect any `Nillable::Nil` entries before counting transfers.

```rust
use arca_rs::Nillable;
use arca_rs::services::wssv::{ListarTrasladosActivosResponse, Traslado};

enum Report<'a> {
    Transfers(&'a [Nillable<Traslado>]),
    Rejected(i16),
    Incomplete,
}

fn classify(reply: &ListarTrasladosActivosResponse) -> Report<'_> {
    let Some(result) = &reply.listar_traslados_activos_result else {
        return Report::Incomplete;
    };
    let Some(status) = &result.r_error else {
        return Report::Incomplete;
    };
    if status.err_num != 0 {
        return Report::Rejected(status.err_num);
    }
    match &result.traslados {
        Some(list) => Report::Transfers(&list.traslado),
        None => Report::Incomplete,
    }
}
```

## Before a sandbox read

1. Follow the [enrollment guide](security.md) with a dedicated test identity. Confirm the WSASS association, the represented entity, the agent type, the role and any operating site required by the manual. Request an authorized test record. If one is unavailable, stay with the fixtures.
2. Use `Client::builder().identity(cuit, credentials).build()?`. The default is homologación. The [WSAA resolver](../src/client/audiences.rs) uses case-sensitive names such as `wGesTabRef`, `wdepMovimientos`, `wutiDestinaciones` and `wssv3`. For `wdiautides`, confirm the exact association with ARCA and call `.ticket_service("wdiautides", confirmed_name)` before building the client. The directory contains two spellings.
3. Construct only the authorized read. For example, an OLS operator can prepare `arca_rs::services::wssv::ListarTrasladosActivos {}`. Calling `client.execute(&request).await?` contacts ARCA. The SDK supplies WSAA credentials. Fill any role and business fields required by the specific service. Compare results with the expected sandbox record.
4. Record only the service, operation and outcome. Keep certificates, identifiers, manifests, receipts and raw exchanges outside the repository and logs. Never replay synthetic fixtures against ARCA. After an uncertain write, check its outcome using the service’s reconciliation procedure before considering another transmission.
