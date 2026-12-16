# arca-rs-workflows

[English](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-workflows/README.md) · [Agro](https://github.com/yhibo/arca-rs/blob/main/docs/agriculture.es.md) · [Impuestos](https://github.com/yhibo/arca-rs/blob/main/docs/tax.es.md) · [crates.io](https://crates.io/crates/arca-rs-workflows) · [docs.rs](https://docs.rs/arca-rs-workflows/)

Validá referencias y prepará consultas de recuperación desde el registro de tu aplicación. Esta crate requiere Rust 1.90 o posterior y funciona sin conexión. Agregá estas dependencias de crates.io a `Cargo.toml` y activá solo las familias que necesites.

```toml
[dependencies]
arca-rs = { version = "0.2.0", default-features = false }
arca-rs-workflows = { version = "0.2.0", features = ["agriculture", "tax", "invoicing"] }
```

| Feature | Uso |
|---|---|
| Sin features | `compare_unique` conserva ausencia, ambigüedad y conflicto. `transition::Change` evita resolver dos veces la misma instancia. |
| `agriculture` | `Waybill` por orden o CTG. Automotor, ferrocarril, derivados, destino y ductos. `Coe` y `GrainOrder` para liquidaciones primarias, secundarias y certificaciones. `DeliveryNote` distingue IDs de solicitud de harina, azúcar y carne. `Settlement` cubre leche, caña y sector pecuario. Las consultas de tabaco conservan el tipo textual. |
| `tax` | `sire::Withholding` valida C2005 numerados, relaciones de crédito y ajuste, fecha, régimen, condición e importes. Prepara la solicitud, la consulta por comprobante y la comparación. `by_certificate` y `cancellation` conservan los ceros iniciales. |
| `invoicing` | `Reference` construye consultas independientes de bonos, bonos V1 y caución. Contrasta emisor, clave del comprobante, moneda e importe textual. El código heredado no habilita un destino de producción. |

## Ante una respuesta perdida

1. Usá datos de confianza para definir ambiente, emisor, actor, servicio, operación, referencia, versión del esquema y revisión del permiso. Verificá elegibilidad, catálogo y transición permitida para ese rol. Guardá la solicitud original y su estado pendiente en una transacción local antes del envío. El objeto `Change` vive en memoria. La aplicación debe coordinar los procesos y conservar esos datos.
2. Recuperá la referencia por una consulta autorizada del mismo servicio. Nunca cambies el contrato para buscar una aprobación. El identificador de la carta de porte y el CTG son alternativas distintas. En una liquidación, elegí la familia que emitió el documento.
3. Verificá el resultado de negocio, los errores y la integridad de todas las páginas. Revalidá el permiso y el estado actual. Si la lectura sigue vacía, dejá el caso pendiente. Si hay diferencias o duplicados, detené la conciliación y pedí revisión. Un rechazo explícito no equivale a una pérdida de respuesta.
4. Una coincidencia exacta es local a los campos comparados. Conservá las observaciones, verificá la autorización y conciliá los demás importes, actores y líneas antes de cerrar la operación. No hay reenvío automático.

Para [SIRE IVA](https://www.arca.gob.ar/ws/sistemaIntegralRetenElect/SOAP-SIRE-IVA-Manualparaeldesarrollador_V1_0_0.pdf) se usa versión 100, impuesto 216 y fecha con milisegundos y huso explícito. El período de búsqueda se toma del mes local de retención. Corroborá el período y el formato particular del número con el régimen antes de enviar. La aplicación debe proveer las tablas vigentes y validar el certificado original. Una referencia externa sin corroborar sigue pendiente. Los constructores de escritura solo preparan datos.

Se controla el número según la tabla 5.3. Los tipos 1 a 4 y 17 a 20 usan `00001-00000001`, el tipo 6 admite hasta 12 caracteres alfanuméricos ASCII y los tipos 5, 9 y 11 hasta 16. El período de retención debe caber en el contrato de consulta hasta diciembre de 2099.

## Cómo interpretar la evidencia

Los siguientes ejemplos reciben respuestas ya decodificadas. Tu aplicación obtiene y renueva los permisos, conserva el pedido y comprueba que todo provenga del mismo ambiente y emisor. Nunca registres CUIT, comprobantes, códigos de seguridad, archivos ni cuerpos SOAP en logs.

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

### Bonos y caución

En [BFE V1](https://arca.gob.ar/fe/ayuda/documentos/WSBFEV1-Manual-Para-El-Desarrollador.pdf), [BFE anterior](https://www.arca.gob.ar/ws/WSBFE/WSBFE%20-%20Manual%20para%20el%20desarrollador_V1_1.pdf) y [SEG](https://www.arca.gob.ar/ws/documentacion/manuales/WSSEG-ManualParaElDesarrollador_ARCA.pdf), usá respectivamente `Reference::bind_bond`, `bind_legacy_bond` o `bind_surety`. Pasá el emisor, el pedido guardado con fecha explícita y la respuesta de tipos de comprobante. El perfil exige una única entrada vigente, ítems y cotización. Aplicá `review` al acuse directo o `recover` a la consulta por comprobante.

- Para `Approved` y `ApprovedWithObservations` se exige A, CAE de 14 dígitos y vencimiento compatible. El acuse directo solo devuelve algunos campos. La consulta coteja también receptor, moneda, cotización, importes e ítems con sus decimales textuales. BFE omite la zona en la consulta.
- `Rejected` requiere R con motivo y sin CAE ni vencimiento. Ante errores del servicio, datos parciales o diferencias, conservá el pedido para conciliación. `Pending` y `Conflict` bloquean el cierre automático por parte de la aplicación. Revisá [las pruebas de los tres contratos](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-workflows/tests/sector_invoices.rs).

### Agro

- [WSCPE 2.2.2, §§2.6–2.9 y 4.2–4.4](https://www.arca.gob.ar/ws/documentos/manual-wscpe.pdf). `Waybill::correlate` coteja tipo, orden o CTG, destino y destinatario en seis modalidades. El solicitante sale de la clave guardada. El error 550 aislado señala un problema del PDF. Para el próximo cambio, `Snapshot::check` compara el permiso guardado con el vigente, incluida la solicitud exacta. Por ejemplo, el destino informa el arribo de AC a CF y el solicitante informa una contingencia de AC a CO. Una edición, prórroga o desvío requiere cotejar también el detalle nuevo. La tabla de métodos incluye rechazo en ductos y el diagrama de estados no lo muestra. El [perfil local](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-workflows/tests/waybill.rs) deja ese caso y las demás variantes sin modelar para revisión.
- [Emisión en destino de derivados, pág. 7](https://www.arca.gob.ar/actividadesAgropecuarias/documentos/Resumen-normativa-presentacion-CPDG-24-02-2023.pdf#page=7). Para el tipo 286 usá `Waybill::by_order` y `check_destination_issue` con el titular de la planta de destino. Solo se cubre el caso en que coincide con la CUIT de destino. `check_origin_decision` exige al origen, estado PO, planta y una única referencia pendiente. Contrasta carga, transporte, intervinientes y destinatario. Una aceptación proyecta AC y una negativa IN. Verificá el estado posterior y el CTG de la carta activada. Controlá aparte SISA, registro de plantas, domicilios, permisos y catálogos. [Pruebas con los mensajes reales del contrato](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-workflows/tests/destination.rs).
- [WSLPG 1.25, §§2.4.6, 2.4.30–31 y 2.4.40–41](https://www.afip.gob.ar/ws/WSLiquiGranos/manual-wslpg.pdf). `GrainOrder` verifica los estados por orden y COE. `advance` recupera el COE del anticipo. `grains::contract_codes` conserva referencias distintas y `adjustment_status` contrasta el original. Revisá por separado los ajustes secundarios divididos. El acuse A de anulación primaria puede corresponder a PA y el contrato local omite ese estado del acuse. Buscá AN en la consulta. En certificados, el depositario solicita desde AC y el depositante confirma si la lectura posterior da PA. [Casos de prueba](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-workflows/tests/grains.rs).
- [Harina](https://www.arca.gob.ar/ws/remitoHTSDMT/Manual_Desarrollador_WSREMHARINA_v2.9.pdf), [azúcar](https://www.arca.gob.ar/ws/remitoElecAzucar/Manual-DesarrolladorWSREMAZUCAR%20v2_0_9.pdf) y [carne](https://www.arca.gob.ar/ws/remitoElecCarnico/Manual_Desarrollador_WSREMCARNE_v3_6.pdf). `DeliveryNote` permite verificar anulación por el emisor en PEM, corrección del emisor en NCO y aprobación o denegación del titular o depositario según el catálogo, respectivamente. En carne conservá el emisor porque la respuesta lo omite. Para [CATHE](https://www.arca.gob.ar/ws/WSTABACO/Manual_Desarrollador_WSTABACO_v1_0.pdf), `distribution::ownership_decision` coteja el pedido y exige vendedor en PV o comprador en PC. Una aprobación puede requerir otra parte. [Casos de prueba](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-workflows/tests/distribution.rs).
- [Liquidaciones](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-workflows/tests/settlements.rs). Los métodos `*_candidate` de `Settlement` y `settlements::tobacco_candidate` devuelven un CAE positivo con vencimiento informado. En [leche](https://www.arca.gob.ar/ws/wslum/manual_wslum1.4.pdf) cotejan comprador, tambero y ajuste, en [caña](https://www.arca.gob.ar/ws/WSLCA/manual_wslca.pdf) los ítems del ajuste de precio, en [tabaco](https://www.arca.gob.ar/ws/tabaco/manual-wsltv-1.4.pdf) la lista de CAE ajustados y en [pecuaria y avícola](https://www.arca.gob.ar/ws/WSLSP/manual_wslsp_2.0.6.pdf) el comprobante ajustado o documento del receptor, respectivamente. Quedan aparte el ajuste físico de caña y el original avícola que la consulta no identifica.
- [Control económico](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-workflows/tests/summary_amounts.rs). Después de cotejar la cabecera, pasá la misma respuesta y un resumen completo calculado de forma independiente a `settlements::totals::{dairy, cane, tobacco, livestock, poultry}`. En las dos últimas funciones pasá también el código de operación original como segundo argumento. Las cifras deben coincidir incluso en su representación decimal. Se verifican en centavos las sumas de leche (tabla 7), caña (§4.1) y el neto pecuario y avícola según operación (§4.4.4). En tabaco solo se cotejan los valores, sin deducir fórmulas de los ejemplos. Si un importe necesario falta o requiere redondeo, dejá el caso para revisión. No lo reemplaces por cero.

### Impuestos y permisos

En [SIRE](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-workflows/tests/sire.rs), `issue_lookup` usa el número del acuse de alta y `Withholding::reconcile_issue` lo contrasta con la consulta y sus filas. `cancellation_lookup` usa el número del certificado anulador. Confirmá por separado la relación con el original.

Para [DDJJ](https://www.arca.gob.ar/ws/wsddjj/WSPresentaciondeDDJJManualparaelDesarrollador.pdf), [WSRGIVA](https://www.arca.gob.ar/ws/documentacion/manuales/manualdesarrolladorWSRGIVA.pdf) y [WSCEC](https://www.arca.gob.ar/ws/wscec/manual-wscec.pdf), guardá `Grant<tax::Profile>` con el contrato y la versión o huella revisada. Ante una rotación de esquema o permiso, incrementá la revisión. La aplicación debe resolver las diferencias de esquema y volver a validar el acceso.

- [`tax::filing`](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-workflows/tests/tax.rs) compara los cuatro campos de identificación y la transacción cuando existe. MD5 es un campo de protocolo. Protegé el archivo por separado.
- [`tax::perceptions`](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-workflows/tests/tax.rs) conserva el orden de uno a cien sujetos, tipo de bien 1. Distingue datos faltantes, vigencia, errores 4001–4003 por sujeto y casos para revisión. La consulta puede notificar a los sujetos. No la repitas automáticamente ni deduzcas una alícuota del código.
- [`tax::ExportSearch`](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-workflows/tests/export_search.rs) continúa una consulta ya iniciada. Usá `request` y `accept` con permisos actualizados. PE sigue pendiente, TE puede requerir más páginas y CA exige evidencia de error. Un duplicado entre páginas impide avanzar. El cursor conserva una clave por comprobante en memoria.

Fuentes consultadas el 14 de diciembre de 2026. Las comprobaciones cubren las claves y relaciones indicadas. Verificá importes, fechas, ítems restantes, catálogos y atribuciones sectoriales antes de usar un resultado. Las pruebas emplean datos ficticios, sin envíos ni certificación de ARCA.

## Pruebas locales

Ejecutá estas pruebas desde la raíz del [repositorio](https://github.com/yhibo/arca-rs).

```sh
cargo test --locked -p arca-rs-workflows --all-features
cargo test --locked -p arca-rs-cli --test changes
```

Las pruebas de la CLI aplican los mismos controles de ámbito, revisión, rechazo y respuesta perdida a cada operación clasificada con posibles efectos. La simulación no comprueba los roles habilitados ni la aceptación en ARCA. No hay operaciones fiscales ni tokens en las pruebas.
