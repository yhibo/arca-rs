# Verification by service

[Operation results](coverage.md) · [Sources and access](sources.md) · [Method and limits](verification.md)

Find the service and Cargo feature first. Then check the exact operation in the matrix. A status probe measures the availability of a service at one point in time. It does not exercise a filing, settlement or authorization.

**Local** counts distinct implemented operations with a passing Rust test. The denominator is the number of named operations in the inventory. **Writes** flags methods where a lost reply can leave the outcome unknown. **Extra XML** counts additional request or response roots checked against pinned schemas, beyond the primary pair. WSAA, SUD and SETI have separate tests.

The last five columns partition the implemented operations by homologación evidence. **Public** means a status or version check. **Authorized** counts successful WSAA login, WSFE reads, [single](verification.md#additional-read-only-checks) or [grouped](verification.md#expanded-catalog-results) catalog checks, the A100 province table and an A4 lookup using ARCA’s test data. Each operation counts once, including repeated diagnostics. **Failed** includes unavailable endpoints, invalid responses and lists that failed validation. A login denial before the method was sent leaves that method untested. **Private** combines [issuer checks](verification.md#issuer-configuration) and [lookups with synthetic inputs](verification.md#synthetic-lookups), including registry rejection tests. For both groups only the invocation is disclosed. Neither contributes to success or failure counts. **Untested** means no recorded call. All business writes were simulated locally. No production API was tested.

## core

23 local operations across 2 services.

| Service | Purpose | Local | Writes | Extra XML | Public | Authorized | Failed | Private | Untested |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| [wsaa](../src/auth.rs) | Autenticación y Autorización | 1/1 | 0 | 0 | 0 | 1 | 0 | 0 | 0 |
| [wsfev1](../src/services/wsfev1.rs) | Factura electrónica sin detalle | 22/22 | 4 | 55 | 1 | 11 | 2 | 4 | 4 |

## registry

17 local operations across 5 services.

| Service | Purpose | Local | Writes | Extra XML | Public | Authorized | Failed | Private | Untested |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| [ws_sr_constancia_inscripcion](../src/services/ws_sr_constancia_inscripcion.rs) | Constancia de inscripción | 7/7 | 0 | 19 | 1 | 0 | 0 | 6 | 0 |
| [ws_sr_padron_a10](../src/services/ws_sr_padron_a10.rs) | Padrón A10 | 2/2 | 0 | 4 | 1 | 0 | 0 | 1 | 0 |
| [ws_sr_padron_a100](../src/services/ws_sr_padron_a100.rs) | Padrón A100 | 2/2 | 0 | 4 | 1 | 1 | 0 | 0 | 0 |
| [ws_sr_padron_a13](../src/services/ws_sr_padron_a13.rs) | Padrón A13 | 4/4 | 0 | 10 | 1 | 0 | 0 | 3 | 0 |
| [ws_sr_padron_a4](../src/services/ws_sr_padron_a4.rs) | Padrón A4 | 2/2 | 0 | 4 | 1 | 1 | 0 | 0 | 0 |

## agriculture

299 local operations across 10 services.

| Service | Purpose | Local | Writes | Extra XML | Public | Authorized | Failed | Private | Untested |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| [wscpe](../src/services/wscpe.rs) | Carta de porte electrónica | 75/75 | 49 | 213 | 1 | 8 | 0 | 10 | 56 |
| [wslca](../src/services/wslca.rs) | Liquidación de caña de azúcar | 14/14 | 3 | 35 | 1 | 7 | 0 | 3 | 3 |
| [wslpg](../src/services/wslpg.rs) | Liquidación primaria de granos | 48/48 | 18 | 136 | 1 | 12 | 0 | 17 | 18 |
| [wslsp](../src/services/wslsp.rs) | Liquidación del sector pecuario | 23/23 | 4 | 55 | 1 | 14 | 0 | 4 | 4 |
| [wsltv](../src/services/wsltv.rs) | Liquidación de tabaco verde | 15/15 | 3 | 37 | 1 | 5 | 0 | 5 | 4 |
| [wslum](../src/services/wslum.rs) | Liquidación mensual de lechería | 10/10 | 1 | 24 | 1 | 4 | 0 | 4 | 1 |
| [wsremazucar](../src/services/wsremazucar.rs) | Remito de azúcar y alcohol | 27/27 | 9 | 81 | 1 | 10 | 0 | 7 | 9 |
| [wsremcarne](../src/services/wsremcarne.rs) | Remito cárnico | 29/29 | 10 | 80 | 1 | 8 | 0 | 10 | 10 |
| [wsremharina](../src/services/wsremharina.rs) | Remito de harinas de trigo | 29/29 | 10 | 107 | 1 | 9 | 0 | 9 | 10 |
| [wstabaco](../src/services/wstabaco.rs) | Régimen tabacalero | 29/29 | 10 | 80 | 1 | 6 | 0 | 11 | 11 |

## customs

248 local operations across 24 services.

| Service | Purpose | Local | Writes | Extra XML | Public | Authorized | Failed | Private | Untested |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| [wconscomunicacionembarque](../src/services/wconscomunicacionembarque.rs) | Consultas de comunicación de embarque | 6/6 | 0 | 20 | 1 | 0 | 0 | 0 | 5 |
| [wconscuit](../src/services/wconscuit.rs) | MOA · Consultas de CUIT | 13/13 | 0 | 47 | 1 | 0 | 0 | 0 | 12 |
| [wconsdeclaracion](../src/services/wconsdeclaracion.rs) | MOA · Declaraciones | 41/41 | 0 | 166 | 1 | 0 | 0 | 0 | 40 |
| [wconsdepfiel](../src/services/wconsdepfiel.rs) | Consultas de depositario fiel | 3/3 | 0 | 6 | 1 | 0 | 0 | 0 | 2 |
| [wconsdepositariofiel](../src/services/wconsdepositariofiel.rs) | MOA · Depositario fiel | 9/9 | 0 | 30 | 1 | 0 | 0 | 0 | 8 |
| [wconsrecaudacion](../src/services/wconsrecaudacion.rs) | MOA · Recaudación | 24/24 | 0 | 101 | 1 | 0 | 0 | 0 | 23 |
| [wdepmovimientos](../src/services/wdepmovimientos.rs) | Movimientos de terminales y depósitos | 6/6 | 3 | 16 | 1 | 0 | 0 | 0 | 5 |
| [wdiautides](../src/services/wdiautides.rs) | Actualización y consulta PEMA | 8/8 | 3 | 18 | 1 | 0 | 0 | 0 | 7 |
| [wdigdepfiel](../src/services/wdigdepfiel.rs) | Digitalización de depositario fiel | 3/3 | 2 | 6 | 1 | 0 | 0 | 0 | 2 |
| [wenysa](../src/services/wenysa.rs) | Eventos de entrada y salida de vehículos | 6/6 | 3 | 12 | 2 | 0 | 0 | 0 | 4 |
| [wgescomunicacionembarque](../src/services/wgescomunicacionembarque.rs) | Comunicación de embarque | 16/16 | 15 | 68 | 1 | 0 | 0 | 0 | 15 |
| [wgescouparticulares](../src/services/wgescouparticulares.rs) | AIDA · courier | 4/4 | 1 | 13 | 1 | 0 | 0 | 0 | 3 |
| [wgesinfantiataxffm](../src/services/wgesinfantiataxffm.rs) | Información anticipada aérea · IATA XFFM | 2/2 | 1 | 4 | 1 | 0 | 0 | 0 | 1 |
| [wgesinfantiataxfhl](../src/services/wgesinfantiataxfhl.rs) | Información anticipada aérea · IATA XFHL | 2/2 | 1 | 4 | 1 | 0 | 0 | 0 | 1 |
| [wgesinfantiataxfwb](../src/services/wgesinfantiataxfwb.rs) | Información anticipada aérea · IATA XFWB | 2/2 | 1 | 4 | 1 | 0 | 0 | 0 | 1 |
| [wgesinfantiataxfzb](../src/services/wgesinfantiataxfzb.rs) | Información anticipada aérea · IATA XFZB | 2/2 | 1 | 4 | 1 | 0 | 0 | 0 | 1 |
| [wgesinformacionanticipada](../src/services/wgesinformacionanticipada.rs) | Información anticipada marítima | 12/12 | 11 | 55 | 1 | 0 | 0 | 0 | 11 |
| [wgesinv](../src/services/wgesinv.rs) | Despachos INV | 7/7 | 3 | 16 | 1 | 0 | 0 | 0 | 6 |
| [wgesprecintosdepfis](../src/services/wgesprecintosdepfis.rs) | Coraza electrónica de seguridad (WSCES) | 8/8 | 4 | 21 | 1 | 0 | 0 | 0 | 7 |
| [wgestabref](../src/services/wgestabref.rs) | Tablas de referencia MARIA | 13/13 | 0 | 36 | 1 | 0 | 0 | 0 | 12 |
| [wgestiendaslibres](../src/services/wgestiendaslibres.rs) | Stock en tiendas libres | 17/17 | 11 | 73 | 1 | 0 | 0 | 0 | 16 |
| [wssv](../src/services/wssv.rs) | Seguimiento vehicular | 7/7 | 3 | 15 | 1 | 0 | 0 | 0 | 6 |
| [wutidestinaciones](../src/services/wutidestinaciones.rs) | Destinaciones aduaneras | 27/27 | 10 | 78 | 1 | 0 | 0 | 0 | 26 |
| [wutigopdeclaraciones](../src/services/wutigopdeclaraciones.rs) | Grandes operadores | 10/10 | 0 | 27 | 1 | 0 | 0 | 0 | 9 |

## tax

66 local operations across 13 services.

| Service | Purpose | Local | Writes | Extra XML | Public | Authorized | Failed | Private | Untested |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| [jaza](../src/services/jaza.rs) | Juegos de azar | 11/11 | 5 | 33 | 1 | 0 | 0 | 0 | 10 |
| [miargentina](../src/services/miargentina.rs) | Mi Argentina | 2/3 | 0 | 4 | 1 | 0 | 0 | 0 | 1 |
| [sire](../src/services/sire.rs) | Sistema Integral de Retenciones Electrónicas | 5/5 | 2 | 10 | 1 | 0 | 0 | 0 | 4 |
| [sud_restricciones](../src/services/sud_restricciones.rs) | Consulta de deuda | 3/3 | 0 | 0 | 0 | 0 | 1 | 0 | 2 |
| [trabajo_f931](../src/services/trabajo_f931.rs) | Declaraciones juradas F931 | 6/6 | 0 | 13 | 1 | 0 | 0 | 0 | 5 |
| [wsagr](../src/services/wsagr.rs) | AGR (Reproweb) | 8/8 | 0 | 22 | 1 | 2 | 1 | 4 | 0 |
| [wsapoc](../src/services/wsapoc.rs) | Contribuyentes apócrifos | 4/4 | 0 | 11 | 1 | 0 | 0 | 1 | 2 |
| [wsccomu](../src/services/wsccomu.rs) | Comunicaciones de ventanilla electrónica | 5/5 | 1 | 13 | 1 | 2 | 0 | 1 | 1 |
| [wscec](../src/services/wscec.rs) | Comprobantes de economía del conocimiento | 5/5 | 2 | 13 | 1 | 0 | 0 | 0 | 4 |
| [wscta](../src/services/wscta.rs) | Certificados DNRPA | 4/4 | 2 | 7 | 0 | 0 | 1 | 0 | 3 |
| [wsddjj](../src/services/wsddjj.rs) | Presentación de declaraciones juradas | 3/3 | 1 | 5 | 1 | 0 | 0 | 0 | 2 |
| [wsicdb](../src/services/wsicdb.rs) | Registro de beneficios fiscales de créditos y débitos | 8/8 | 0 | 17 | 1 | 2 | 0 | 3 | 2 |
| [wsrgiva](../src/services/wsrgiva.rs) | Régimen de percepción de IVA | 2/2 | 1 | 4 | 1 | 0 | 0 | 0 | 1 |

## invoicing

145 local operations across 10 services.

| Service | Purpose | Local | Writes | Extra XML | Public | Authorized | Failed | Private | Untested |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| [wsbfe](../src/services/wsbfe.rs) | Bonos fiscales electrónicos | 14/14 | 1 | 29 | 1 | 8 | 1 | 3 | 1 |
| [wsbfev1](../src/services/wsbfev1.rs) | Bonos fiscales electrónicos V1 | 15/15 | 1 | 31 | 1 | 10 | 0 | 3 | 1 |
| [wscdc](../src/services/wscdc.rs) | Constatación de comprobantes | 6/6 | 0 | 13 | 1 | 3 | 1 | 1 | 0 |
| [wsct](../src/services/wsct.rs) | Comprobantes T de turismo | 22/22 | 1 | 49 | 1 | 16 | 1 | 3 | 1 |
| [wsfecred](../src/services/wsfecred.rs) | Registro de facturas de crédito electrónicas MiPyME | 21/21 | 6 | 69 | 1 | 4 | 0 | 9 | 7 |
| [wsfecredagente](../src/services/wsfecredagente.rs) | Facturas de crédito · depósito colectivo | 7/8 | 4 | 24 | 1 | 0 | 1 | 1 | 4 |
| [wsfecredsca](../src/services/wsfecredsca.rs) | Facturas de crédito · circulación abierta | 3/3 | 1 | 7 | 1 | 0 | 0 | 0 | 2 |
| [wsfexv1](../src/services/wsfexv1.rs) | Factura electrónica de exportación | 19/19 | 1 | 39 | 1 | 10 | 1 | 6 | 1 |
| [wsmtxca](../src/services/wsmtxca.rs) | Factura electrónica con detalle | 27/27 | 7 | 71 | 1 | 10 | 0 | 9 | 7 |
| [wsseg](../src/services/wsseg.rs) | Seguros de caución | 11/11 | 1 | 23 | 1 | 6 | 0 | 3 | 1 |

## seti

7 local operations across 1 services.

| Service | Purpose | Local | Writes | Extra XML | Public | Authorized | Failed | Private | Untested |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| [setiws-pago-api](../src/seti.rs) | Pagos y creación de VEP | 7/7 | 2 | 0 | 1 | 0 | 0 | 0 | 6 |

## Component reports

In 14 status replies, at least one component returned a nonempty value other than `OK` (ignoring case and surrounding spaces). The SDK decoded the replies. This result alone cannot distinguish a degraded component from a different reporting convention.

`wconsdepfiel`, `wdepmovimientos`, `wdiautides`, `wdigdepfiel`, `wenysa`, `wgesinfantiataxffm`, `wgesinfantiataxfhl`, `wgesinfantiataxfwb`, `wgesinfantiataxfzb`, `wgesinv`, `wgesprecintosdepfis`, `wgestabref`, `wutidestinaciones`, `wutigopdeclaraciones`.

The remaining completed probes include SETI (two components), SOAP status calls (three components) and a separate ENYSA version query. See [live evidence](verification.md#live-evidence) for counts and failures.

## Outside the implemented set

Four retired WSCREATEVEP operations have no SDK binding. The two remaining method gaps are listed under Mi Argentina and WSFECRedAgente in the [operation matrix](coverage.md). No public operation count could be confirmed for `ape`, `ws_sr_padron_a5`, `padron_n3`, `padron_n10`, `wsfe_v0`, `sud_contrataciones`, `wsauth`.

## Reproduce a local check

For a generated SOAP service, use its module as a Cargo test filter. The first command exercises the entire grain settlement service. The second runs additional business cases. Use the last command for every service, including SETI and WSAA.

```sh
cargo test --frozen --lib --all-features contracts::wslpg::
cargo test --frozen --lib --all-features contracts::business::
cargo test --frozen --workspace --all-features
```
