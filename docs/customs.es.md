# Servicios aduaneros en Rust

[English](customs.md) | Español

Elegí una tarea y abrí su ejemplo XML para comparar el pedido con la respuesta. Los 24 servicios tienen tipos propios en `arca-rs`. Los ejemplos cubren **17 consultas y 7 escrituras simuladas**. Para operar con ARCA, cada caso requiere un perfil aduanero específico.

```toml
[dependencies]
arca-rs = { version = "0.1", default-features = false, features = ["customs"] }
```

## Qué se verificó

| Entorno | Evidencia del [informe de la versión 0.1.0](verification.md) |
|---|---|
| Local | 248 operaciones, 248 pares de XML sintéticos y 574 casos XML adicionales. Las [pruebas de contrato](../src/contracts.rs) ejercitan HTTP local, WSAA simulado cuando corresponde, las reglas de envío y la decodificación de la respuesta. |
| Homologación pública | Se decodificaron 24 respuestas de estado y la de `GetVersion` de ENYSA. En [14 respuestas de estado](services.md#component-reports), al menos un componente informó un valor distinto de `OK`. Verificá la disponibilidad antes de operar. |
| Homologación con WSAA | No se registraron operaciones de negocio. En 0.1.0 se informaron 160 lecturas autenticadas y 63 posibles escrituras. La revisión actual identifica 150 y 73 respectivamente. Todas requieren un perfil habilitado. |
| Producción | Ninguna llamada. |

[Resultados por servicio](services.md#customs) · [Matriz de operaciones](coverage.md) · [Manuales, WSDL y nombres de WSAA](sources.md)

**Consumo de novedades.** En `wutidestinaciones` los diez métodos de detalle del [punto b, páginas 11 y 12](https://www.arca.gob.ar/genericos/documentos/ManualDesarrollo_WutiDestinaciones.pdf#page=11) pueden retirar la novedad de la lista pendiente por lugar operativo o CUIT. Guardá la clave y el ámbito de consulta antes de invocarlos. Si perdés la respuesta, conciliá sin reenvío automático. Los métodos `Pnd*` consultan la lista de pendientes.

## Elegí una operación

La primera columna enlaza al módulo de `arca_rs::services` y al manual de ARCA. Cada operación conserva el nombre exacto en SOAP. La flecha indica el tipo de pedido en Rust cuando cambia la escritura. El enlace XML señala la fila del archivo de prueba, contando desde uno. La columna de perfil indica tipos de agente, roles o regímenes. Confirmá el acceso para tu operación y la entidad representada.

### Tablas y declaraciones

| Módulo y manual | Operación | Perfil | Tarea y control | XML |
|---|---|---|---|---|
| [`wgestabref`](../src/services/wgestabref.rs) · [Manual 1.1](https://www.arca.gob.ar/ws/documentos/Manual_del_Desarrollador_wgestabref.pdf) | `ListaPaisesAduanas` | `EXTE` | Consultá la tabla de países o aduanas elegida con `IdReferencia`. Revisá `CodError`, la referencia devuelta y las vigencias antes de guardar los códigos. | [L4](../tests/fixtures/wgestabref.tsv#L4) |
| [`wconsdeclaracion`](../src/services/wconsdeclaracion.rs) · [Manual 2.6.0](https://www.arca.gob.ar/moa/documentos/nuevos/ManualDesarrolladorWconsdeclaracion.pdf) | `DetalladaEstado` | MOA | Consultá una destinación por `argIdentificadorDestinacion`. Revisá `ListaErrores` antes de tomar `Estado`. | [L7](../tests/fixtures/wconsdeclaracion.tsv#L7) |
| [`wconscuit`](../src/services/wconscuit.rs) · [Manual 2.1.0](https://www.arca.gob.ar/moa/documentos/nuevos/Manual_del_Desarrollador_wconscuit.pdf) | `ConsultarBenefExpoTot` | MOA | Consultá los totales de beneficios a la exportación del exportador autorizado. Separá los estados y distinguí una respuesta vacía de un importe cero. | [L11](../tests/fixtures/wconscuit.tsv#L11) |
| [`wconsrecaudacion`](../src/services/wconsrecaudacion.rs) · [Manual 2.4](https://www.arca.gob.ar/moa/documentos/nuevos/Manual_del_Desarrollador_wconsrecaudacion.pdf) | `ConsultarVepXDestinacion` | MOA | Buscá los volantes electrónicos de pago (VEP) de la destinación. Verificá `DocumentoReferencia` y las partes representadas antes de interpretar `Resultado`. | [L20](../tests/fixtures/wconsrecaudacion.tsv#L20) |
| [`wutigopdeclaraciones`](../src/services/wutigopdeclaraciones.rs) · [Manual 2025-06](https://www.arca.gob.ar/USAduaneros/documentos/WutiGOPDeclaraciones_NuevoEsquema_Manual-Usuario_.pdf) | `ListaGOPEstados` → `ListaGopEstados` | GOP · `DEPO` / `EXTE` | Consultá `EstadosDeclaracion` para un `IdDecla` en la aduana y el lugar operativo elegidos. Revisá primero el `Recibo`. | [L8](../tests/fixtures/wutigopdeclaraciones.tsv#L8) |
| [`wgesinv`](../src/services/wgesinv.rs) · [Manual 2020-12-11](https://www.arca.gob.ar/ws/WGESINV/wgesinv-ManualParaElDesarrollador.pdf) | `ConsultaDespachosPendientes` | INV · `OTEN` / `EXTE` | Conciliá las novedades de despachos de exportación de vinos por transacción. Compará `CantidadTotal` con las cantidades por categoría y separá las reversiones. | [L6](../tests/fixtures/wgesinv.tsv#L6) |

Los [manuales de MOA](https://www.arca.gob.ar/moa/ayuda/manuales.asp) detallan cómo influyen el agente y la empresa representada en cada consulta. Entre los tipos de agente figuran `IMEX`, `IEOC`, `DESP` y `USUD`. Confirmá que el método admita el rol elegido. Para `wgestabref`, el manual también contempla `TRSP` y usa el rol `EXTE`. El manual llama `argNombreTabla` al parámetro de la tabla. El esquema usado por el SDK indica `IdReferencia`, que en Rust se llama `id_referencia`. Confirmá la correspondencia en homologación.

### Depositario fiel y digitalización

| Módulo y manual | Operación | Perfil | Tarea y control | XML |
|---|---|---|---|---|
| [`wconsdepfiel`](../src/services/wconsdepfiel.rs) · [Manual 1.7](https://www.arca.gob.ar/ws/documentos/Manual-Desarrollador-wConsDepFiel.pdf) | `ListaEstado` | `PSAD`, `DESP` | Consultá un legajo por código de carpeta y número. Verificá el ticket o SIGEA que corresponda y revisá `Recibo` y `LegajoEstado`. | [L2](../tests/fixtures/wconsdepfiel.tsv#L2) |
| [`wconsdepositariofiel`](../src/services/wconsdepositariofiel.rs) · [Manual 1.0.3](https://www.arca.gob.ar/moa/documentos/nuevos/Manual_del_Desarrollador_wconsdepositariofiel.pdf) | `ConsultarHistorialDelLegajo` | MOA | Reconstruí el historial de un `IdLegajo`. Revisá los errores de ejecución antes de interpretar la secuencia de `Resultado`. | [L1](../tests/fixtures/wconsdepositariofiel.tsv#L1) |
| [`wdigdepfiel`](../src/services/wdigdepfiel.rs) · [Manual 1.6](https://www.arca.gob.ar/ws/documentos/ManualDesaDigDepFiel.pdf) | `AvisoDigit` | `PSAD`, `DESP` | **Escritura** Simulá el aviso de digitalización terminada. Cotejá el número de legajo, las familias documentales, el total y el hash. Revisá `codError`. | [L2](../tests/fixtures/wdigdepfiel.tsv#L2) |

En `wconsdepfiel` y `wdigdepfiel`, el agente es un prestador de archivo y digitalización (`PSAD`) o un despachante (`DESP`) con rol `EXTE`. Confirmá qué etapa puede informar el operador. El ticket del legajo y el ticket de acceso de WSAA cumplen funciones distintas.

### Depósitos, traslados y vehículos

| Módulo y manual | Operación | Perfil | Tarea y control | XML |
|---|---|---|---|---|
| [`wdepmovimientos`](../src/services/wdepmovimientos.rs) · [Manual 0.13.00](https://www.arca.gob.ar/ws/WDEPMOVIMIENTOS/wdepmovimientos-ManualParaElDesarrollador.pdf) | `WdepListaTitulosPorContenedor` | `DEPO` / `EXTE` | Listá los títulos de transporte de un contenedor. Cotejá `IdContenedor`, aduana y lugar operativo antes de usar `Contenedor`. | [L5](../tests/fixtures/wdepmovimientos.tsv#L5) |
| [`wutidestinaciones`](../src/services/wutidestinaciones.rs) · [Manual 1.5](https://www.arca.gob.ar/genericos/documentos/ManualDesarrollo_WutiDestinaciones.pdf) | `ConsultaPorContenedor` | `DEPO` / `EXTE` | Consultá un contenedor del lugar habilitado. Controlá `Recibo` y conciliá los `Manifiestos` con el identificador del contenedor. | [L23](../tests/fixtures/wutidestinaciones.tsv#L23) |
| [`wdiautides`](../src/services/wdiautides.rs) · [Manual 1.5.2](https://www.arca.gob.ar/ws/WDIAUTIDES/ManualDesarrollador-WdiaUtiDEs.pdf) | `ConsultaDispositivo` | PEMA · `OTEN` / `EXTE` | Buscá un dispositivo de monitoreo por identificador. Verificá `Recibo` y comprobá que el dispositivo consultado esté en `Dispositivos`. | [L1](../tests/fixtures/wdiautides.tsv#L1) |
| [`wssv`](../src/services/wssv.rs) · [Manual 1](https://www.arca.gob.ar/ws/WSSV/WSSV-ManualParaElDesarrollador.pdf) | `ListarTrasladosActivos` | OLS | Listá los traslados activos del operador. Verificá `RError.ErrNum` antes de cotejar los identificadores del traslado, el precinto y la ruta. | [L5](../tests/fixtures/wssv.tsv#L5) |
| [`wenysa`](../src/services/wenysa.rs) · [Manual 0.1](https://www.arca.gob.ar/ws/wEnysa/wEnysa-ManualDesarrollador.pdf) | `ConsultaDatosVehiculo` | `OTEN` / `EXTE` | Recuperá el formulario de salida de un vehículo. Cotejá año, tipo de transacción, aduana y número devueltos y revisá `msgError`. | [L4](../tests/fixtures/wenysa.tsv#L4) |
| [`wgesprecintosdepfis`](../src/services/wgesprecintosdepfis.rs) · [Manual 1.3.2](https://www.arca.gob.ar/ws/WSCES/ManualDesa-wgesprecintosdepfis.pdf) | `ConsultarPrecintosPendientes` | `ISTA` / `EXTE` | Revisá en local los precintos pendientes. Controlá `Recibo` antes de distinguir las acciones de `PrecintosPendientes`. | [L1](../tests/fixtures/wgesprecintosdepfis.tsv#L1) |

El [catálogo de ARCA](https://www.arca.gob.ar/ws/documentacion/catalogo.asp) marca la RG 3871/16 de WSCES como derogada. Mantené `wgesprecintosdepfis` en pruebas locales hasta que ARCA confirme el circuito vigente. ENYSA también pide la aduana y el lugar operativo de conexión en la estructura de autenticación. La [descripción del servicio de terminales y depósitos](https://servicios3.arca.gob.ar/dia/ws/wdepMovimientos/wdepMovimientos.asmx) enumera la consulta por contenedor.

### Comunicaciones de embarque y vía marítima

| Módulo y manual | Operación | Perfil | Tarea y control | XML |
|---|---|---|---|---|
| [`wconscomunicacionembarque`](../src/services/wconscomunicacionembarque.rs) · [Manual 1.1](https://arca.gob.ar/operadoresComercioExterior/comunicacion-de-embarque/documentos/Manual-del-Desarrollador-wconsomunicacionembarque-consulta.pdf) | `ObtenerConsultaEstadosCOEM` → `ObtenerConsultaEstadosCoem` | `TRSP`, `DEPO`, `OPMU` | Buscá las comunicaciones de embarque (COEM) de un `identificadorCabecera`. Revisá `Errores` y conciliá cada comunicación con su estado. | [L1](../tests/fixtures/wconscomunicacionembarque.tsv#L1) |
| [`wgescomunicacionembarque`](../src/services/wgescomunicacionembarque.rs) · [Manual 1.6](https://www.arca.gob.ar/operadoresComercioExterior/comunicacion-de-embarque/documentos/ManualdelDesarrolladorwgescomunicacionembarque.pdf) | `RegistrarCOEM` → `RegistrarCoem` | `TRSP`, `DEPO` | **Escritura** Simulá el registro de una COEM para un `IdentificadorCaratula` existente. Revisá `ListaErrores` y prepará una consulta de estado por separado. | [L4](../tests/fixtures/wgescomunicacionembarque.tsv#L4) |
| [`wgesinformacionanticipada`](../src/services/wgesinformacionanticipada.rs) · [Manual 4.11](https://arca.gob.ar/manifiestos-carga-importacion/via-maritima/manuales/documentos/Manual_del_Desarrollador_wgesinformacionanticipada-2.pdf) | `RegistrarViaje` | ATA MT · `TRSP` | **Escritura** Simulá el registro de un viaje marítimo. Distinguí `IdTransaccion` del `IdentificadorViaje` devuelto y revisá `ListaErrores` antes de usarlo. | [L1](../tests/fixtures/wgesinformacionanticipada.tsv#L1) |

La consulta y el registro de COEM usan servicios distintos. Un operador habilitado para consultar puede carecer de permiso para registrar. Para la vía marítima, verificá las tablas de aduanas, puertos y embalajes antes de armar el viaje.

### Información anticipada aérea

| Módulo y manual | Operación | Perfil | Tarea y control | XML |
|---|---|---|---|---|
| [`wgesinfantiataxffm`](../src/services/wgesinfantiataxffm.rs) · [Manual 1.6](https://www.arca.gob.ar/manifiestos-carga-importacion/via-aerea/informacion-anticipada/documentos/ManualDesarrollador-wGesInfAntIataXFFM.pdf) | `InfAntIataXFFM` → `InfAntIataXffm` | IATA · XFFM | **Escritura** Simulá un `FlightManifest`. Cotejá las guías con el vuelo y conservá el número de transacción para el acuse. | [L1](../tests/fixtures/wgesinfantiataxffm.tsv#L1) |
| [`wgesinfantiataxfwb`](../src/services/wgesinfantiataxfwb.rs) · [Manual 1.7](https://www.arca.gob.ar/manifiestos-carga-importacion/via-aerea/informacion-anticipada/documentos/ManualDesarrollador-wGesInfAntIataXFWB.pdf) | `InfAntIataXFWB` → `InfAntIataXfwb` | IATA · XFWB | **Escritura** Simulá un `Waybill` para una guía aérea madre. Cotejá la referencia con la del manifiesto de vuelo. | [L1](../tests/fixtures/wgesinfantiataxfwb.tsv#L1) |
| [`wgesinfantiataxfhl`](../src/services/wgesinfantiataxfhl.rs) · [Manual 1.5](https://www.arca.gob.ar/manifiestos-carga-importacion/via-aerea/informacion-anticipada/documentos/ManualDesarrollador-wGesInfAntIataXFHL.pdf) | `InfAntIataXFHL` → `InfAntIataXfhl` | IATA · XFHL | **Escritura** Simulá un `HouseManifest`. Verificá que las guías hijas correspondan a la misma guía madre. | [L1](../tests/fixtures/wgesinfantiataxfhl.tsv#L1) |
| [`wgesinfantiataxfzb`](../src/services/wgesinfantiataxfzb.rs) · [Manual 1.5](https://arca.gob.ar/manifiestos-carga-importacion/via-aerea/informacion-anticipada/documentos/ManualDesarrollador-wGesInfAntIataXFZB.pdf) | `InfAntIataXFZB` → `InfAntIataXfzb` | IATA · XFZB | **Escritura** Simulá un `HouseWaybill`. Vinculá el detalle de una guía hija con su entrada en el XFHL. | [L1](../tests/fixtures/wgesinfantiataxfzb.tsv#L1) |

La [guía de carga aérea](https://arca.gob.ar/manifiestos-carga-importacion/via-aerea/informacion-anticipada/alcance.asp) explica cómo se relacionan los cuatro mensajes. Los manuales indican `TRSP` seguido del prefijo IATA de la aerolínea de tres caracteres y rol `EXTE`. Cada pedido lleva `NroTransaccion`. El SDK devuelve el acuse XFNM como texto opcional. Validá su contenido por separado. Si el manual aplicable indica retransmitirlo, conservá el documento original y su número de transacción.

### Courier y tiendas libres

| Módulo y manual | Operación | Perfil | Tarea y control | XML |
|---|---|---|---|---|
| [`wgescouparticulares`](../src/services/wgescouparticulares.rs) · [Manual 1.0](https://www.arca.gob.ar/aplicativos/oProgramasAduaneros/aida/documentos/Manual_del_Desarrollador_wgescouparticulares.pdf) | `ConsultarEnvioNoConfirmado` | `COUR` | Consultá si se confirmó un envío. Cotejá el número de seguimiento y revisá `ListaErrores` antes de usar `EnvioConfirmado`. | [L2](../tests/fixtures/wgescouparticulares.tsv#L2) |
| [`wgestiendaslibres`](../src/services/wgestiendaslibres.rs) · [Manual 1.2](https://www.arca.gob.ar/ws/documentos/ManualDesa-wgestiendaslibres.pdf) | `ConsultarStock` | `TILI` | Consultá existencias por lugar operativo. Conciliá `ListaStockMercaderia` con el producto, la posición NCM y el origen elegidos. | [L11](../tests/fixtures/wgestiendaslibres.tsv#L11) |

El SDK mantiene deshabilitado el destino de producción de `wgescouparticulares`. Configurar el nombre de WSAA no lo habilita. En estos dos servicios, el código de rol coincide con el tipo de agente.

## Reproducí los 24 casos en local

Desde la raíz del repositorio, con las dependencias ya descargadas, ejecutá el siguiente comando. El resultado esperado es **24 passed**. Los [casos en Rust](../src/contract_cases.rs) usan servidores locales, las filas indicadas, [variantes de XML](../tests/fixtures/alternatives.tsv) y el [inventario de operaciones](../tests/fixtures/dispatch.tsv). No requieren certificado. Las siete escrituras también se simulan en local.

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

Para ejercitar las siete operaciones de WSSV en local, ejecutá `cargo test --frozen -p arca-rs --lib --no-default-features --features customs -- contracts::wssv::`. Reemplazá `wssv` por el módulo que quieras probar. Dejá desactivadas las pruebas que consultan a ARCA.

## Interpretá el resultado de negocio

Una respuesta SOAP decodificada puede contener un rechazo. En WSSV, el manual define `RError.ErrNum = 0` como éxito. Esta función local conserva el código de rechazo y marca como incompleta una respuesta sin los datos necesarios. Una lista explícitamente vacía se conserva como tal. Revisá las entradas `Nillable::Nil` antes de contar los traslados.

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

## Antes de consultar en homologación

1. Seguí la [guía de alta](security.md) con una identidad exclusiva de prueba. Confirmá la asociación en WSASS, la entidad representada, el tipo de agente, el rol y el lugar operativo que exija el manual. Pedí un registro de prueba autorizado. Si no contás con uno, seguí con los ejemplos locales.
2. Usá `Client::builder().identity(cuit, credentials).build()?`. Por defecto opera en homologación. El [selector de servicios de WSAA](../src/client/audiences.rs) distingue mayúsculas y minúsculas en nombres como `wGesTabRef`, `wdepMovimientos`, `wutiDestinaciones` y `wssv3`. Para `wdiautides`, confirmá la asociación exacta con ARCA y llamá a `.ticket_service("wdiautides", confirmed_name)` antes de construir el cliente. El directorio contiene dos variantes.
3. Prepará únicamente la consulta autorizada. Por ejemplo, un operador OLS puede armar `arca_rs::services::wssv::ListarTrasladosActivos {}`. La llamada a `client.execute(&request).await?` se comunica con ARCA. El SDK incorpora las credenciales de WSAA. Completá los campos de rol y de negocio que pida el servicio. Cotejá la respuesta con el registro de prueba esperado.
4. Registrá solo el servicio, la operación y el resultado. Mantené certificados, identificadores, manifiestos, acuses y mensajes originales fuera del repositorio y de los registros de ejecución. Nunca envíes los ejemplos sintéticos a ARCA. Ante una escritura de resultado incierto, verificá su estado según el procedimiento del servicio antes de considerar un reenvío.
