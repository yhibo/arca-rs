# arca-rs-workflows

[English](README.md) · [Agro](../../docs/agriculture.es.md) · [Impuestos](../../docs/tax.es.md)

Validá referencias y prepará consultas de recuperación desde el registro de tu aplicación. Esta crate local usa Rust 1.90 y no abre conexiones. Las funciones de cada régimen se activan por separado. Apuntá todos los paquetes al mismo checkout.

```toml
[dependencies]
arca-rs-workflows = { path = "../arca-rs/crates/arca-rs-workflows", features = ["agriculture", "tax", "invoicing"] }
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

## Pruebas locales

```sh
cargo test --locked -p arca-rs-workflows --all-features
cargo test --locked -p arca-rs-cli --test changes
```

Las pruebas de la CLI aplican los mismos controles de ámbito, revisión, rechazo y respuesta perdida a cada operación clasificada con posibles efectos. La simulación no comprueba los roles habilitados ni la aceptación en ARCA. No hay operaciones fiscales ni tokens en las pruebas.
