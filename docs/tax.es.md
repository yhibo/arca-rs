# Impuestos, SIRE, SETI y F.931

[English](tax.md) | Español

Activá **`tax`** para los 13 servicios SOAP de esta guía, **`seti`** para los volantes de pago por REST e **`invoicing`** para bonos fiscales y seguros de caución. Conservá solo las opciones que necesites.

```toml
[dependencies]
arca-rs = { version = "0.1", default-features = false, features = ["tax", "seti", "invoicing"] }
```

Para preparar consultas de recuperación desde registros originales usá [arca-rs-workflows](../crates/arca-rs-workflows/README.es.md) con la feature `tax`.

## Qué se probó

| Alcance | Contratos locales | Evidencia de homologación de la versión 0.1.0 |
|---|---|---|
| [Impuestos](services.md#tax) | 66 operaciones. 63 pares XML con 109 casos adicionales (152 fragmentos XML) y tres intercambios de SUD escritos a mano. | Pasaron 11 consultas públicas de estado y seis de catálogos con autenticación. Otras nueve consultas usaron datos sintéticos. WSCTA devolvió HTTP 404, falló la conexión con SUD y `ConsultaObs` de WSAGR devolvió errores del servicio. |
| [SETI](services.md#seti) | Siete rutas con un servidor JSON local. | Pasó únicamente `GET /dummy`. No se registraron intercambios autenticados. |
| [BFE y SEG](services.md#invoicing) | 40 operaciones entre tres contratos. | Pasaron 27 consultas de estado y catálogos. Se contabilizan aparte seis verificaciones privadas y tres sintéticas. La consulta de cotización del BFE anterior devolvió errores del servicio. |

No se ejercitaron escrituras contra ARCA ni operaciones en producción. Un estado decodificado o un rechazo con datos sintéticos deja pendiente la aceptación de negocio. Consultá la [matriz de operaciones](coverage.md) y el [informe de verificación](verification.md).

Separá el certificado y la clave de WSAA del token WSAUTH de SETI. Para SOAP, confirmá la [identidad, el servicio y la delegación](security.md) en homologación antes de usar `Client::builder().identity(cuit, credentials).build()?`. Al llamar a `client.execute(&request).await?`, el cliente incorpora las credenciales de WSAA. Una respuesta tipada puede contener errores de negocio. Revisá el resultado, los códigos y la identidad del registro esperado. Mantené los detalles de errores, identificadores, acuses y adjuntos fuera de los registros de ejecución. Ante `Error::Uncertain` o una escritura interrumpida, conciliá antes de volver a enviar.

Cada enlace XML apunta a una fila con un pedido y una respuesta sintéticos. Las filas prueban el formato del intercambio. Nunca las envíes a ARCA.

## SIRE y el certificado de retención de IVA C2005

[`sire`](../src/services/sire.rs) · [Manual 1.0.3](https://www.arca.gob.ar/ws/sistemaIntegralRetenElect/SOAP-SIRE-IVA-Manualparaeldesarrollador_V1_0_0.pdf) · [WSDL](https://ws-aplicativos-reca.homo.afip.gob.ar/sire/ws/v1/c2005/2005?wsdl) · [XSD](https://ws-aplicativos-reca.homo.afip.gob.ar/sire/ws/v1/c2005/C2005_schema.xsd) · [Vigencia por régimen](https://www.arca.gob.ar/sire/percepciones-retenciones/vigencia.asp)

El agente de retención necesita el alta en el régimen correspondiente y la habilitación del servicio WSAA `sire-ws`. Solo pasó [`dummy`](../tests/fixtures/sire.tsv#L1) → `Dummy` en homologación. El manual desarrolla la emisión y la anulación. El WSDL de homologación incluye además dos consultas. Ambas devuelven `Vec<Certificado>`, que puede estar vacío o contener varios elementos.

| Paso | Operación SOAP y pedido Rust | Qué controlar |
|---|---|---|
| Emisión simulada | [`emitir`](../tests/fixtures/sire.tsv#L2) → `Emitir` | Validá primero el certificado. Guardá `certificado_nro` sin modificarlo y protegé `codigo_seguridad` por separado. |
| Consulta por origen | [`consultarCertificadoPorComprobante`](../tests/fixtures/sire.tsv#L5) → `ConsultarCertificadoPorComprobante` | Indicá un período entre 2000 y 2099 con mes de 01 a 12, el tipo de comprobante SIRE y un número no vacío. Cotejá sujeto retenido, régimen, fecha e importes. |
| Consulta por número | [`consultarCertificadoPorNumero`](../tests/fixtures/sire.tsv#L4) → `ConsultarCertificadoPorNumero` | Conservá los 25 dígitos, incluidos los ceros iniciales. Además de la autenticación, la consulta solo pide el número. |
| Anulación simulada | [`anular`](../tests/fixtures/sire.tsv#L3) → `Anular` | Usá `CertificadoAnulacion`, el número exacto y un motivo de la tabla 5.6. Protegé ambos datos devueltos por la anulación. |

### Validá antes de emitir

Estos controles le corresponden a la aplicación. Consultá las secciones 3.2, 3.3 y 5 del manual y confirmá con ARCA la vigencia del régimen antes de habilitarlo.

- La versión documentada del C2005 es `100` y el código de impuesto para IVA es `216`. Contrastá el régimen con la tabla vigente para ese impuesto. Validá juntos el régimen y la condición. Por ejemplo, la sección 5.5 enumera las condiciones 1 y 2 para el régimen 831.
- Interpretá las fechas `xs:dateTime` con su zona horaria antes de compararlas. El manual admite fechas de retención desde el 01/12/2019. La fecha del comprobante debe ser anterior o igual a la de retención. Los tipos 3, 19 y 20 exigen igualdad y requieren el número, la fecha de retención y el importe del certificado original. El tipo 3 también exige el motivo de la nota de crédito.
- Contrastá el número de comprobante con la tabla 5.3. Para facturas SIRE de tipo 1 usá cinco dígitos, un guion y ocho dígitos. Omití los opcionales que no correspondan. El manual prevé un tratamiento transitorio para COE y CAE. Confirmá la regla aplicable a tu régimen.
- Usá decimales exactos para la base, la retención y el importe del comprobante. El formato `11,2` admite once enteros y dos decimales. Si fue imposible retener, exigí el motivo. Ante una exclusión, controlá la fecha de publicación y el porcentaje documentado de 50 o 100. Omití `motivo_anulacion` en `Emitir`.

Estas funciones arman pedidos locales con una factura ficticia. No envían datos.

```rust
use arca_rs::services::sire::{ConsultarCertificadoPorComprobante, ConsultarCertificadoPorNumero};

const INVOICE: i32 = 1; // SIRE §5.3

fn by_invoice() -> ConsultarCertificadoPorComprobante {
    ConsultarCertificadoPorComprobante {
        periodo: "202601".into(),
        tipo_comprobante: INVOICE,
        numero_comprobante: "00001-00000042".into(),
    }
}

fn by_number(number: &str) -> Option<ConsultarCertificadoPorNumero> {
    if number.len() != 25 || !number.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(ConsultarCertificadoPorNumero { numero_certificado: number.to_owned() })
}
```

### Ensayá una referencia repetida

El manual describe `codigo_trazabilidad` como texto libre opcional de hasta 36 caracteres, sin garantía de deduplicación. En una prueba local, reservá una referencia por ambiente y agente representado, asociala a una huella de los datos de negocio y simulá la pérdida de la primera respuesta. Una repetición con datos idénticos debe iniciar la conciliación. Si cambian los importes, detené el proceso por conflicto. Verificá que ninguno de los dos caminos vuelva a emitir. Consultá por número si lo tenés, o por origen en caso contrario. Un resultado vacío o ambiguo requiere revisión. La [prueba de SIRE](../src/contracts/business.rs) verifica la conservación del número y la presencia del código de seguridad. La aplicación debe asegurar la unicidad de la referencia.

## SETI, pre-VEP y conciliación de pagos

[REST](../src/seti.rs) · [Manual 1.1.1](https://www.arca.gob.ar/ws/SETIWS-PAGO-API/Manual_para_el_desarrollador_setiws-pago-api.pdf) · [OpenAPI 1.0.31](https://seti-setipago-api-qaext.arca.gob.ar/v3/api-docs) · [F.3012](https://www.arca.gob.ar/ws/SETIWS-PAGO-API/Manual_para_el_desarrollador_setiws-pago-api-anexo-F3012.pdf)

ARCA restringe SETI a organismos públicos externos con convenio vigente. Confirmá con el equipo de Osiris cada formulario, tipo de pago, impuesto, concepto, subconcepto y entidad de pago. El anexo F.3012 trata anticipos de tributos aduaneros y campos de detalle específicos. Otros formularios requieren su propia parametrización.

Usá un `arca_rs::seti::Client` independiente. Obtené un JWT firmado por el circuito autorizado de WSAUTH para el ambiente y el organismo. `with_token` comprueba el formato compacto. ARCA verifica la firma, el vencimiento y la delegación. Cuando cambie el JWT, reemplazá el cliente y retirá los clones anteriores. El titular es el organismo que genera el VEP. El contribuyente obligado y el pagador pueden ser personas distintas.

| Ruta | Método del cliente | Alcance |
|---|---|---|
| `GET /dummy` | `status` | Pública. Controlá los componentes de aplicación y base de datos. |
| `GET /api/v1/preveps/{cuit}` | `pre_veps` | Requiere contribuyente y `groups` no vacío. Devuelve un `Document` JSON. |
| `GET /.well-known/jwks.json` | `jwks` | El SDK exige JWT. Devuelve un documento sin configurar la confianza en las claves. |
| `GET /api/v1/veps` | `lookup` | Un volante y su comprobante de pago, si existe. |
| `POST /api/v1/veps` | `create` | Envía un VEP a una entidad de pago. El número solo confirma la creación. |
| `GET /api/v2/veps` | `lookup_batch` | Recupera un volante consolidado para conciliar sus integrantes. |
| `POST /api/v2/veps` | `create_batch` | Envía un lote con un identificador de transacción propio e identificadores individuales distintos. |

### Migrar desde WSCREATEVEP

El [catálogo de ARCA](https://www.arca.gob.ar/ws/documentacion/catalogo.asp) identifica SETI como reemplazo. El comando `arca preflight homologation wscreatevep findMyVEPByTransactionId` permite revisar el cambio sin invocar el servicio. Para el identificador de la transacción usá `owner-cuit` con `owner-transaction-id` en `GET /api/v1/veps`. Para el número usá `owner-cuit` con `nro-vep`. `GET /dummy` solo comprueba disponibilidad. Antes de considerar `POST /api/v1/veps`, conciliá cualquier pedido pendiente y verificá el convenio, WSAUTH y la versión del contrato.

### Consultá el pre-VEP antes de generar el volante

El OpenAPI de homologación agrega pre-VEP, JWKS y v2 al manual de v1. Declara ambos documentos como cadenas JSON sin un esquema de campos. Acordá primero los grupos permitidos y la versión del contenido. La función asincrónica realiza una consulta autenticada **solo cuando se invoca**. La segunda función trabaja en local.

```rust
use arca_rs::{Cuit, Environment};
use arca_rs::seti::{Amount, Client, Document, Error, Obligation, Vep};

async fn fetch_pre_veps(
    owner: Cuit,
    jwt: String,
    taxpayer: &Cuit,
    allowed_groups: &str,
) -> Result<Document, Error> {
    let client = Client::new(Environment::Homologation)?.with_token(owner, jwt)?;
    client.pre_veps(taxpayer, allowed_groups).await
}

fn check_lines(
    draft: &Vep,
    approved_lines: &[Obligation],
    approved_total: Amount,
) -> Result<bool, Error> {
    let computed = draft.validate()?;
    Ok(computed == approved_total && draft.obligations.as_slice() == approved_lines)
}
```

Usá `Document::as_json()` únicamente en un analizador privado del esquema acordado. Rechazá versiones desconocidas, obligaciones ausentes, referencias duplicadas y diferencias con el contribuyente o período esperado. Nunca reenvíes ese documento como cuerpo del POST. Armá un `Vep` aparte con datos revisados. El control local compara las líneas en orden con valores aprobados por separado. `Vep::validate()` revisa rangos y suma las obligaciones en centavos exactos. Controlá además los campos propios del formulario, la entidad de pago y el contribuyente. Un período anual lleva mes `00`.

### Conciliá en v1 y v2

1. Guardá el ambiente, el titular, un identificador único de transacción y el contenido previsto antes del envío. El manual de v1 identifica duplicados por `ownerCuit` y `ownerTransactionId`. Ante `seti::Error::Uncertain` o una interrupción, consultá primero con `client.lookup(Lookup::Transaction(id), Qr::Omit).await?`. Si el convenio indica repetir el POST, conservá exactamente la misma identidad y el mismo cuerpo. Confirmá aparte la recuperación en v2.
2. Para v1, el manual admite el número de VEP o el identificador de transacción. OpenAPI marca ambos como obligatorios. El SDK envía una clave y el titular. Usa `owner-transaction-id` en v1 y `owner-transaccion-id` en v2. Para v2, usá `lookup_batch` con el identificador del lote y conciliá cada integrante por identificador aunque cambie el orden. Dejá pendientes los faltantes y los comprobantes sin correspondencia en `Batch::references`.
3. Revisá `record.order.matches_obligations()` y compará cada línea, contribuyente, período, formulario y total con el pedido original. Sin comprobante, el pago queda sin confirmar. Si existe, cotejá número de VEP, contribuyente, importe, moneda, fecha y hora de pago y `cancelled_on`. El manual indica moneda 1 para ARS y 4 para USD. El SDK exige la moneda explícita aunque un ejemplo la omite. Usá `Receipt::has_required_fields()` si necesitás todos los datos obligatorios de OpenAPI.
4. Para migrar del servicio retirado [WSCREATEVEP](https://www.arca.gob.ar/ws/documentacion/catalogo.asp), tramitá la nueva autorización, abrí un registro de transacciones independiente y conciliá con ARCA los volantes anteriores pendientes. Mantené las credenciales, los identificadores y los mensajes SOAP antiguos fuera de la integración nueva.

## Declaraciones, percepciones y servicios sectoriales

| Servicio | Ejemplo SOAP y pedido Rust | Controles de integración |
|---|---|---|
| [`wsddjj`](../src/services/wsddjj.rs) · [Manual](https://www.arca.gob.ar/ws/wsddjj/WSPresentaciondeDDJJManualparaelDesarrollador.pdf) | [`consulta`](../tests/fixtures/wsddjj.tsv#L3) → `Consulta` | En presentaciones autorizadas de controladores fiscales, conciliá por nombre de archivo, contribuyente, formulario y el campo MD5 del protocolo. Revisá el número de transacción. [`upload`](../tests/fixtures/wsddjj.tsv#L1) presenta una declaración. Confirmá el nombre de WSAA para el perfil, configurá `ticket_service` y probá MTOM aparte. Producción deshabilitada. |
| [`wsrgiva`](../src/services/wsrgiva.rs) · [Manual](https://www.arca.gob.ar/ws/documentacion/manuales/manualdesarrolladorWSRGIVA.pdf) | [`consultarConstanciaPorLote_v2`](../tests/fixtures/wsrgiva.tsv#L2) → `ConsultarConstanciaPorLoteV2` | Solo portales designados. Armá lotes de 1 a 100 sujetos y conciliá por `idContribuyente`. Revisá errores, vigencia y leyenda por sujeto. Algunos ejemplos omiten el sufijo `_v2` del [WSDL](https://fwshomo.afip.gov.ar/wsrgiva/services/RegimenPercepcionIVAService?wsdl). Revisá la advertencia sobre notificaciones. |
| [`wsagr`](../src/services/wsagr.rs) · [Manual](https://www.arca.gob.ar/ws/agrREPROWEB/manual_desarrollador_wsagr.pdf) | [`Consulta`](../tests/fixtures/wsagr.tsv#L1) | Para AGR/Reproweb, obtené el límite del lote con [`ConsultaCantCuit`](../tests/fixtures/wsagr.tsv#L6). Cotejá período y sujetos e interpretá los códigos con [`ConsultaCodResp`](../tests/fixtures/wsagr.tsv#L5). Separá los errores de observaciones. Producción deshabilitada. |
| [`wsicdb`](../src/services/wsicdb.rs) · [Manual](https://www.arca.gob.ar/ws/registroICBD/manual_wsicdb1.2.pdf) | [`consultarEstadoCuentaPorFecha`](../tests/fixtures/wsicdb.tsv#L3) → `ConsultarEstadoCuentaPorFecha` | Con perfil bancario habilitado, consultá la cuenta a una fecha. Cotejá cliente, CBU y fecha y contrastá con [`consultarEstados`](../tests/fixtures/wsicdb.tsv#L5). Producción deshabilitada. |
| [`wsapoc`](../src/services/wsapoc.rs) · [Manual](https://www.arca.gob.ar/ws/wsapoc/ManualUsuario-1.0.9.pdf) | [`GetPublicacionAPOC`](../tests/fixtures/wsapoc.tsv#L3) → `GetPublicacionApoc` | Verificá la identidad delegada y el código de respuesta antes de interpretar las publicaciones para un contribuyente. Usá [`GetAllByPublicacion`](../tests/fixtures/wsapoc.tsv#L4) para un rango de fechas. Un resultado vacío por sí solo no acredita regularidad fiscal. |
| [`wsccomu`](../src/services/wsccomu.rs) · [Manual](https://www.arca.gob.ar/ws/WSCComu/vecuwsconcomunicaciones.pdf) | [`consultarComunicaciones`](../tests/fixtures/wsccomu.tsv#L1) → `ConsultarComunicaciones` | Usá el servicio `veconsumerws` para la ventanilla habilitada. Limitá el historial a 360 días y las páginas a 500 registros. El servicio usa SOAP 1.2 y MTOM. [`consumirComunicacion`](../tests/fixtures/wsccomu.tsv#L4) registra la lectura y puede registrar una transferencia de archivo. |
| [`wscec`](../src/services/wscec.rs) · [Manual](https://www.arca.gob.ar/ws/wscec/manual-wscec.pdf) | [`consultarComprobantesExpoCodigoConsulta`](../tests/fixtures/wscec.tsv#L5) → `ConsultarComprobantesExpoCodigoConsulta` | Los usuarios habilitados de economía del conocimiento pueden continuar por código y página. `PE` indica pendiente, `TE` terminado y `CA` cancelado. Revisá `hayMas` y errores. [`obtenerConsultas`](../tests/fixtures/wscec.tsv#L2) permite recuperar el código. Las consultas por período e inscripción pueden iniciar procesos. |
| [`jaza`](../src/services/jaza.rs) · [Manual](https://www.arca.gob.ar/juegosdeazar/documentos/Web_Service_JAZA_20240122_v1.0.5.pdf) | [`consultarLoteME`](../tests/fixtures/jaza.tsv#L11) → `ConsultarLoteMe` | Usá el punto de explotación habilitado del operador de juegos y el rango de lotes o fechas. Revisá errores de formato y de negocio antes de conciliar los informes de máquinas. El servicio de homologación es `wsjaza`. |
| [`miargentina`](../src/services/miargentina.rs) · [Manual](https://www.arca.gob.ar/ws/Mi-argentina/MiArgentina-Webservice-Manual-del-Desarrollador-v2.2.pdf) | [`ObtenerInformacionLaboral`](../tests/fixtures/miargentina.tsv#L2) | Integración estatal. Revisá `EstadoTransaccion` antes de interpretar los datos laborales del CUIL autorizado. La sección 2.5 del manual menciona `ObtenerResumenLiquidacion`, ausente del [WSDL de homologación](https://webserviceshomoext.afip.gob.ar/miargentina-ws/servicios.asmx?wsdl). El SDK no incluye ese método. |
| [`wscta`](../src/services/wscta.rs) · [Manual](https://www.arca.gob.ar/ws/WSCTA/WSCTA-ManualParaElDesarrollador.pdf) | [`getCertificadoPDF`](../tests/fixtures/wscta.tsv#L2) → `GetCertificadoPdf` | Para DNRPA, cotejá un certificado vigente con el dominio del vehículo. Protegé el PDF recibido. El nombre sigue el WSDL incluido en el manual. Confirmá el destino activo tras el 404 registrado. Aprobar o rechazar cambia el estado. |
| [`sud_restricciones`](../src/services/sud_restricciones.rs) · [Manual](https://www.arca.gob.ar/ws/SudRestricciones/manual_sud_restricciones_1.3.pdf) | [`tieneDeudaV2`](../src/contracts/business.rs#L69) → `TieneDeudaV2` | Solo bancos. Exigí un indicador de deuda explícito y validá impuesto y período de cada detalle. El WSDL no estaba disponible y el manual se contradice sobre el espacio de nombres de v2. Mantené activa la validación TLS. |

**WSRGIVA puede notificar a terceros.** El [manual, págs. 8–9](https://www.arca.gob.ar/ws/documentacion/manuales/manualdesarrolladorWSRGIVA.pdf#page=8) describe la comunicación digital de la alícuota al sujeto alcanzado. La versión 0.1.0 clasificaba la consulta como lectura. El código actual del repositorio la trata como posible escritura. Simulala en local y evitá reintentos automáticos.

Cuando cambie un esquema, compará la operación del WSDL, los elementos raíz de entrada y salida, los espacios de nombres y las cardinalidades con el [inventario de operaciones](../tests/fixtures/dispatch.tsv) y los modelos generados. Actualizá los pares XML y probá un rechazo antes de pasar al perfil habilitado de homologación. Resolvé las [diferencias de contrato](sources.md#contract-differences) antes de ir a producción.

## Consultas de la declaración F.931

[`trabajo_f931`](../src/services/trabajo_f931.rs) · [Manual 1.0](https://www.arca.gob.ar/ws/TRABAJO_F931/TrabajoF931-ManualParaElDesarrollador.pdf) · [WSDL](https://testdia.afip.gov.ar/diirss/trabajoF931/F931.asmx?WSDL) · [Libro de Sueldos Digital](https://arca.gob.ar/LibrodeSueldosDigital/empleadores/default.asp)

El servicio está dirigido a organismos externos autorizados. El nombre para WSAA es `trabajo_f931`. Solo pasó [`dummy`](../tests/fixtures/trabajo_f931.tsv#L1) → `Dummy` en homologación. El manual 1.0 describe las dos consultas originales de datos. El WSDL agrega dos operaciones v2 y REPRO.

| Ejemplo SOAP y pedido Rust | Caso local |
|---|---|
| [`getRemEmpleado`](../tests/fixtures/trabajo_f931.tsv#L2) → `GetRemEmpleado` | Cotejá empleador, empleado y período. Revisá el código de respuesta antes de usar remuneraciones totales e imponibles. |
| [`getRemEmpleadoV2`](../tests/fixtures/trabajo_f931.tsv#L4) → `GetRemEmpleadoV2` | Conciliá por empleado y período. Separá faltantes, valores nulos, duplicados y rechazos. |
| [`getDeterminativa`](../tests/fixtures/trabajo_f931.tsv#L3) → `GetDeterminativa` | Revisá período del empleador, cantidad de empleados, remuneración total y base imponible. |
| [`getDeterminativaV2`](../tests/fixtures/trabajo_f931.tsv#L5) → `GetDeterminativaV2` | Probá la respuesta v2 por separado. Conciliá únicamente períodos coincidentes con respuesta exitosa. |
| [`getDatosEmpleadorREPRO`](../tests/fixtures/trabajo_f931.tsv#L6) → `GetDatosEmpleadorRepro` | Cotejá período inicial y parámetro. El WSDL declara `DatosEmpleador.Cuit` como `s:int`. Una CUIT completa de 11 dígitos excede `i32`. Pedí a ARCA que aclare el campo antes de usarlo para identificar al empleador. |

Generar y presentar el F.931 requiere un circuito de liquidación aparte. Separá el control del borrador, la presentación y el acuse oficial de estas cinco consultas. El SDK carece de generador de F.931 y de un circuito de presentación de F.931 verificado. Confirmá con ARCA la vía aplicable antes de usar un servicio general de presentaciones.

## Bonos fiscales y seguros de caución

Confirmá que el emisor y el punto de venta estén habilitados para el sector. Cada módulo tiene tipos de pedido propios. Los enlaces cubren un catálogo de monedas, una autorización simulada y la consulta de un comprobante exacto.

| Contrato | Casos XML | Alcance |
|---|---|---|
| [`wsbfev1`](../src/services/wsbfev1.rs) · [Manual](https://www.arca.gob.ar/ws/documentacion/manuales/WSBFEV1-ManualParaElDesarrollador.pdf) | [`BFEGetPARAM_MON`](../tests/fixtures/wsbfev1.tsv#L10) · [`BFEAuthorize`](../tests/fixtures/wsbfev1.tsv#L1) · [`BFEGetCMP`](../tests/fixtures/wsbfev1.tsv#L2) | Interfaz actual para bienes de capital. Consultá [`BFEGetPARAM_Tipo_Opc`](../tests/fixtures/wsbfev1.tsv#L5) para los códigos opcionales. Contrastá el [directorio publicado](https://www.arca.gob.ar/ws/documentacion/ws-factura-electronica.asp) con el [manual 3.2 de homologación](https://www.arca.gob.ar/ws/documentacion/homologacion-externa.asp). |
| [`wsbfe`](../src/services/wsbfe.rs) · [Manual](https://www.arca.gob.ar/ws/WSBFE/WSBFE%20-%20Manual%20para%20el%20desarrollador_V1_1.pdf) | [`BFEGetPARAM_MON`](../tests/fixtures/wsbfe.tsv#L10) · [`BFEAuthorize`](../tests/fixtures/wsbfe.tsv#L2) · [`BFEGetCMP`](../tests/fixtures/wsbfe.tsv#L3) | Contrato anterior para homologación. Comparte el nombre WSAA `wsbfe` con v1. Producción deshabilitada. Falló la consulta de cotización. |
| [`wsseg`](../src/services/wsseg.rs) · [Manual](https://www.arca.gob.ar/ws/documentacion/manuales/WSSEG-ManualParaElDesarrollador_ARCA.pdf) | [`SEGGetPARAM_MON`](../tests/fixtures/wsseg.tsv#L6) · [`SEGAuthorize`](../tests/fixtures/wsseg.tsv#L1) · [`SEGGetCMP`](../tests/fixtures/wsseg.tsv#L2) | Seguros de caución bajo el servicio `wsseg`. Revisá [`SEGGetCondicionIvaReceptor`](../tests/fixtures/wsseg.tsv#L11) para el catálogo de condiciones de IVA del receptor. |

En la respuesta local de autorización, revisá errores y eventos antes de interpretar `Resultado`, `Reproceso`, `Obs`, CAE y vencimiento. Protegé los detalles de los rechazos. Si falta la respuesta, consultá el mismo contrato por tipo, punto de venta y número. Cotejá receptor, importes, moneda y autorización. El último identificador o número por sí solo no permite identificar el comprobante.

## Servicios que aún carecen de un contrato verificable

El [catálogo de ARCA](https://www.arca.gob.ar/ws/documentacion/catalogo.asp) y el [registro de fuentes](sources.md) distinguen los servicios reemplazados de las integraciones restringidas.

- **WSAUTH**. El manual de SETI exige WSAUTH, pero la documentación pública revisada no define una API de emisión. Obtené por el convenio el ambiente autorizado, el circuito de emisión y renovación, los atributos exigidos y las reglas de delegación. El SDK acepta un JWT emitido externamente. No hay conversión de WSAA a JWT.
- **SUD contrataciones**. El [PDF enlazado](https://www.arca.gob.ar/ws/SudContrataciones/manual_sud_contrataciones.pdf) describe SUD restricciones. Conseguí el contrato propio de contrataciones y el perfil de organismo público habilitado antes de usarlo.
- **APE**. El catálogo describe un intercambio restringido sin especificación técnica enlazada. Confirmá el acceso y pedí la interfaz vigente.
- **Reemplazos**. Para A5 evaluá `ws_sr_constancia_inscripcion`, para N3 evaluá `ws_sr_padron_a4`, para N10 evaluá `ws_sr_padron_a10` y para WSFE v0 usá `wsfev1`. Verificá requisitos y campos de cada servicio nuevo. Consultá los [otros métodos pendientes](verification.md#six-named-gaps) para los VEP retirados, Mi Argentina y el método sin enlace SOAP `wsfecredagente.obtenerCuitsEmisores`.

## Ejecutá los casos locales

Desde la raíz del repositorio, con las dependencias ya descargadas, ejecutá los [contratos en Rust](../src/contract_cases.rs), [casos adicionales](../src/contracts/business.rs) y [pruebas de SETI](../src/seti/tests.rs) seleccionados. No necesitás credenciales. Dejá desactivadas las pruebas contra ARCA.

```sh
cargo test --frozen -p arca-rs --lib --no-default-features --features tax,seti,invoicing -- \
  contracts::sire:: contracts::trabajo_f931:: contracts::business::sud_ \
  contracts::business::withholding_certificate_ contracts::business::electronic_inbox_ \
  contracts::jaza:: contracts::miargentina:: contracts::wsagr:: contracts::wsapoc:: \
  contracts::wsccomu:: contracts::wscec:: contracts::wscta:: contracts::wsddjj:: \
  contracts::wsicdb:: contracts::wsrgiva:: contracts::wsbfe:: contracts::wsbfev1:: \
  contracts::wsseg:: seti::tests::
```

Para pre-VEP, comenzá por la [conservación del JSON y la codificación de grupos](../src/seti/tests.rs#L241) y el [manejo de credenciales ausentes y documentos malformados](../src/seti/tests.rs#L572). Para pagos, compará [un volante pendiente con diferencia de centavos](../src/seti/tests.rs#L481) y [los comprobantes parciales](../src/seti/tests.rs#L735). Estas pruebas usan datos sintéticos. Validá aparte los grupos y el esquema de formulario de tu convenio.
