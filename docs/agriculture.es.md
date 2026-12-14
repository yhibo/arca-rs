# Servicios agropecuarios en Rust

[English](agriculture.md) | Español

Elegí una consulta de carta de porte, liquidación, tabaco o remito y abrí su ejemplo XML. Los diez casos usan el contrato de cada servicio para comparar una solicitud con su respuesta. Podés ejecutarlos en local sin credenciales. Para consultar un registro en homologación necesitás una identidad habilitada para ese servicio y ese registro.

```toml
[dependencies]
arca-rs = { version = "0.1", default-features = false, features = ["agriculture"] }
```

Para preparar consultas de recuperación desde registros originales usá [arca-rs-workflows](../crates/arca-rs-workflows/README.es.md) con la feature `agriculture`.

## Qué se verificó

| Entorno | Evidencia del [informe de la versión 0.1.0](verification.md) |
|---|---|
| Local | Las [pruebas de contrato](../src/contracts.rs) cubren las 299 operaciones con un par de solicitud y respuesta por operación y 848 documentos XML adicionales. Las pruebas simulan HTTP, WSAA cuando corresponde y las 117 escrituras. Las 10 consultas de estado llevan el cuerpo SOAP vacío. |
| Homologación pública | Se decodificaron las 10 respuestas de estado. |
| Homologación con WSAA | Pasaron 83 consultas de catálogos. También se registraron 16 [consultas privadas del emisor](verification.md#additional-private-checks) y 64 [consultas con datos sintéticos](verification.md#synthetic-lookups), sin publicar el resultado de negocio. |
| Sin invocación en homologación | 9 lecturas y las 117 escrituras. |
| Producción | Ninguna llamada. |

[Resultados por servicio](services.md#agriculture) · [Matriz de operaciones](coverage.md) · [Manuales, WSDL y nombres de WSAA](sources.md)

## Elegí una consulta

Las diez operaciones figuran como **Synthetic check** en la matriz. La prueba en homologación con datos ficticios pudo terminar en rechazo o en una respuesta inconclusa. Queda pendiente recuperar y cotejar un registro válido para cada perfil.

Cada fila enlaza al módulo y al manual o contrato utilizado. La flecha une el nombre exacto en SOAP con el tipo de pedido en Rust. El perfil es un ejemplo de quién realizaría la consulta. Confirmá con ARCA la habilitación del representado y su participación en el comprobante. La columna XML indica la fila de prueba contando desde uno. Los ejemplos muestran cómo representar los campos y pueden combinar alternativas que en una solicitud real se excluyen.

### Carta de porte y liquidaciones

| Módulo y fuente | Operación | Perfil | Tarea y control | XML |
|---|---|---|---|---|
| [`wscpe`](../src/services/wscpe.rs) · [Manual 2.2.2](https://www.arca.gob.ar/ws/documentos/manual-wscpe.pdf) | `consultarCPEAutomotor` → `ConsultarCpeAutomotor` | Solicitante de la carta de porte | Buscá una carta de porte automotor por `nroCTG` o por los datos de `cartaPorte`. Cotejá `sucursal` y `nroOrden` en la cabecera. Revisá `estado` y `fechaVencimiento` antes de planificar la descarga. | [L62](../tests/fixtures/wscpe.tsv#L62) |
| [`wslpg`](../src/services/wslpg.rs) · [WSDL](https://fwshomo.afip.gov.ar/wslpg/LpgService?wsdl) | `lsgConsultarXCoe` → `LsgConsultarXCoe` | Emisor de la liquidación secundaria | Consultá una liquidación secundaria de granos por `coe`. Revisá `errores` y `erroresFormato` y recorré todas las entradas de `liquidaciones`. Un ajuste puede tener una parte de débito y otra de crédito. | [L28](../tests/fixtures/wslpg.tsv#L28) |
| [`wslum`](../src/services/wslum.rs) · [Manual 1.4](https://www.arca.gob.ar/ws/wslum/manual_wslum1.4.pdf) | `consultarLiquidacionPorCae` → `ConsultarLiquidacionPorCae` | Adquirente emisor de la liquidación mensual | Recuperá la liquidación mensual de leche por `cae`. Compará `periodo`, `puntoVenta` y `nroComprobante` del encabezado con el cierre del mes. Pedí `pdf` solo si necesitás una copia. | [L8](../tests/fixtures/wslum.tsv#L8) |
| [`wslca`](../src/services/wslca.rs) · [Manual 1.0.1](https://www.arca.gob.ar/ws/WSLCA/manual_wslca.pdf) | `consultarLiquidacionPorNroComprobante` → `ConsultarLiquidacionPorNroComprobante` | Emisor de la liquidación de compra | Buscá una compra de caña de azúcar por `puntoVenta`, `tipoComprobante` y `nroComprobante`. Revisá `autorizacion` y `fechaVencimientoCae`. Si viene `ajuste`, identificá si hubo devolución de mercadería. | [L12](../tests/fixtures/wslca.tsv#L12) |
| [`wsltv`](../src/services/wsltv.rs) · [Manual 1.4](https://www.arca.gob.ar/ws/tabaco/manual-wsltv-1.4.pdf) | `consultarLiquidacionXCAE` → `ConsultarLiquidacionXcae` | Emisor de la liquidación de tabaco verde | Consultá el detalle por `cae`. Antes de conciliar una compra, cotejá `codDepositoAcopio`, `puntoVenta` y `nroComprobante` en la cabecera. | [L10](../tests/fixtures/wsltv.tsv#L10) |
| [`wslsp`](../src/services/wslsp.rs) · [Manual 2.0.6](https://www.arca.gob.ar/ws/WSLSP/manual_wslsp_2.0.6.pdf) | `consultarLiquidacionPorNroComprobante` → `ConsultarLiquidacionPorNroComprobante` | Emisor del sector bovino o porcino | Consultá por `puntoVenta`, `tipoComprobante` y `nroComprobante`. Controlá `codOperacion` y el `cae` del encabezado. Para aves usá `consultarLiquidacionAvicolaPorNroComp` según la sección 4.7 del manual. | [L18](../tests/fixtures/wslsp.tsv#L18) |

El [catálogo de ARCA](https://www.arca.gob.ar/ws/documentacion/catalogo.asp) anuncia el manual 1.25 de `wslpg`. El enlace devolvió HTTP 404 al revisarlo el 14 de diciembre de 2026. El contrato del SDK proviene del WSDL de homologación. El [manual anterior, sección 2.3.28](https://www.arca.gob.ar/ws/WSLiquiGranos/manual_wslpg_1.15.pdf#page=173), describe el caso de varios resultados para un COE. Verificá las reglas vigentes antes de operar.

El SDK mantiene deshabilitado el destino de producción de `wslum`. El [selector de WSAA](../src/client/audiences.rs) reconoce `wslum` en homologación. Cambiar el nombre del servicio no habilita el destino de producción.

### Tabaco y remitos electrónicos

| Módulo y fuente | Operación | Perfil | Tarea y control | XML |
|---|---|---|---|---|
| [`wstabaco`](../src/services/wstabaco.rs) · [Manual 1.0](https://www.arca.gob.ar/ws/WSTABACO/Manual_Desarrollador_WSTABACO_v1_0.pdf) | `consultarSolicitudCambioTitular` → `ConsultarSolicitudCambioTitular` | Informante del cambio de titularidad de CATHE | Buscá por `idSolicitud` una transferencia de titularidad sin movimiento físico de tabaco. Verificá el identificador, `errores`, `estado` y los códigos de `arrayCathes` antes de actualizar el inventario. | [L16](../tests/fixtures/wstabaco.tsv#L16) |
| [`wsremharina`](../src/services/wsremharina.rs) · [Manual 2.9](https://www.arca.gob.ar/ws/remitoHTSDMT/Manual_Desarrollador_WSREMHARINA_v2.9.pdf) | `consultarRemitosReceptor` → `ConsultarRemitosReceptor` | Receptor de harina | Listá los remitos pendientes con `estadoRecepcion` igual a `PEN`. Repetí los filtros al incrementar `nroPagina` mientras `hayMas` sea `S`. Usá `codRemito` para pedir el detalle. | [L21](../tests/fixtures/wsremharina.tsv#L21) |
| [`wsremazucar`](../src/services/wsremazucar.rs) · [Manual 2.0.9](https://www.arca.gob.ar/ws/remitoElecAzucar/Manual-DesarrolladorWSREMAZUCAR%20v2_0_9.pdf) | `consultarRemitosTitular` → `ConsultarRemitosTitular` | Titular de la mercadería | Buscá remitos de azúcar o alcohol entre `fechaDesde` y `fechaHasta` del mismo año, con hasta 31 días de diferencia. Contrastá `numeroPagina` con `maxPaginas` y `cuitTitularMercaderia` con el titular esperado. | [L19](../tests/fixtures/wsremazucar.tsv#L19) |
| [`wsremcarne`](../src/services/wsremcarne.rs) · [Manual 3.6](https://www.arca.gob.ar/ws/remitoElecCarnico/Manual_Desarrollador_WSREMCARNE_v3_6.pdf) | `consultarEstadosRemito` → `ConsultarEstadosRemito` | Emisor del remito cárnico | Reconstruí el historial por `codRemito`. Verificá que la respuesta corresponda a ese remito. En `arrayEstados` revisá cada `estado` y su `fecha` antes de interpretar la recepción. | [L23](../tests/fixtures/wsremcarne.tsv#L23) |

El manual 2.0.9 de `wsremazucar` está marcado como borrador. Contrastá las reglas de paginado y de participación con la versión que corresponda al entorno.

## Reproducí los diez casos en local

Desde la raíz del repositorio, con las dependencias descargadas, ejecutá el siguiente comando. El resultado esperado es **10 passed**. Cada [caso en Rust](../src/contract_cases.rs) usa un servidor local, el par XML indicado y dos filas de la [tabla de variantes](../tests/fixtures/alternatives.tsv). En conjunto, estas diez consultas suman 29 documentos XML adicionales. Las diez operaciones figuran como lecturas SOAP 1.1 con WSAA en el [inventario](../tests/fixtures/dispatch.tsv).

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

Para probar las 75 operaciones de carta de porte, usá `cargo test --frozen -p arca-rs --lib --no-default-features --features agriculture -- contracts::wscpe::`. Cambiá `wscpe` por otro módulo para verificar ese servicio.

## Revisá una página de remitos

En `wsremharina`, la página y el indicador de continuación son opcionales en el contrato. Si esperás remitos y falta la lista o la información de paginado, conservá el caso para revisión. Esta función local distingue los errores declarados de una página incompleta y solo devuelve filas cuando coinciden el número de página y los campos necesarios.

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

Para los remitos de harina ya recibidos, informá un rango dentro del mismo año con hasta 31 días de diferencia. En pendientes (`PEN`), el servicio ignora ese rango. Cada página admite hasta 2.000 resultados. Conservá los filtros y detené la consulta si el estado queda sin resolver. El contrato de azúcar usa `numeroPagina` y `maxPaginas`. Aplicá las reglas de cada servicio por separado.

## Antes de consultar en homologación

1. Seguí la [guía de alta](security.md) con una identidad exclusiva de prueba. Confirmá el servicio en WSASS, la entidad representada, el rol sectorial y el acceso a un registro ficticio acordado. Si te falta alguno de esos datos, seguí con las pruebas locales.
2. Construí el cliente con `Client::builder().identity(cuit, credentials).build()?`. Por defecto usa homologación. Para una consulta de prueba, elegí un solo criterio permitido por el manual. Por ejemplo, en `wscpe` usá un CTG de prueba asignado o los datos de la carta de porte.
3. `client.execute(&request).await?` se comunica con ARCA. El SDK incorpora los datos de WSAA. Comprobá los errores de formato y de negocio antes de comparar el resultado con el registro esperado. Una respuesta con campos obligatorios ausentes puede producir `Error::Malformed`. Véanse las [regresiones de liquidaciones y remitos](../src/contracts/business.rs).
4. Registrá únicamente servicio, operación y resultado del control. Mantené fuera del repositorio y de los logs los identificadores, contratos, certificados, PDF y mensajes originales. Nunca envíes los XML de prueba a ARCA. Ante una escritura de resultado incierto, conciliá el estado del registro antes de considerar un nuevo envío.
