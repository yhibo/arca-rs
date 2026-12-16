# arca-rs-registry

[English](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-registry/README.md) | Español · [crates.io](https://crates.io/crates/arca-rs-registry) · [docs.rs](https://docs.rs/arca-rs-registry/)

Consultá contribuyentes, conservá los campos de cada padrón y vinculá respuestas incompletas por identificador. Podés armar solicitudes e interpretar respuestas tipadas sin conexión o hacer una lectura autenticada con tu `arca_rs::Client`.

## Instalación desde crates.io

Usá Rust 1.90 o posterior. El adaptador activa únicamente la feature `registry` del SDK. Para probar los ejemplos, agregá estas dependencias a `Cargo.toml`.

```toml
[dependencies]
arca-rs = { version = "0.2.0", default-features = false, features = ["registry"] }
arca-rs-registry = "0.2.0"
```

## Preparar una consulta sin conexión

```rust
use arca_rs::Cuit;
use arca_rs_registry::{Batch, Document, Lookup, MAX_BATCH_SIZE};

fn plan(ids: &[Cuit]) -> Result<(), arca_rs_registry::Error> {
    for group in ids.chunks(MAX_BATCH_SIZE) {
        let batch = Batch::new(group)?;
        assert!(batch.request().id_persona.len() <= group.len());
    }
    let document = Document::new("00123")?;
    assert_eq!(document.request().documento, "00123");
    if let Some(id) = ids.first() {
        let request = Lookup::new(id)?.a13_request();
        assert!(request.id_persona > 0);
    }
    Ok(())
}
```

| Datos | Consulta | Interpretar una respuesta existente |
| --- | --- | --- |
| Constancia de inscripción v2 | `Lookup::registration` | `match_registration` |
| A4, A10 y A13 v2 | `Lookup::a4`, `a10`, `a13` | `match_a4`, `match_a10`, `match_a13` |
| Lote de constancias v2 | `Batch::execute` | `Batch::resolve` |
| Documento numérico en A13 | `Document::execute` | `Candidates::from_response` |
| Parámetros por nombre en A100 | `Collection::execute` | `Collection::resolve` |

Cada consulta individual comprueba el identificador de la persona devuelta. Revisá `Record::source`, `status`, `timestamp` y `data` antes de usarla. Una clave inactiva, un estado desconocido y un rechazo tienen significados distintos. Solo el error exacto que documenta Constancia para un identificador inexistente, con ID y sin datos de persona contradictorios, produce `NotFound`. Los datos ausentes y las fallas SOAP no demuestran inexistencia.

La búsqueda por documento de A13 conserva los ceros iniciales y todas las posiciones, incluidos duplicados, identificadores inválidos y nulos explícitos. Revisá si hay cero, uno o varios candidatos sin elegir automáticamente una persona. Conservá la relación de cada respuesta con el documento consultado porque A13 lo omite en la respuesta. Para formatos que excedan los dígitos ASCII, usá el servicio de bajo nivel. A100 comprueba que coincida el nombre de la colección y conserva los campos y nulos originales.

## Consultar un lote acotado

Configurá el cliente con el ambiente y la identidad representada correspondientes. Cada padrón requiere su propia asociación. El ambiente predeterminado es homologación. Producción requiere habilitar la feature del SDK y seleccionar ese ambiente explícitamente. Seguí la [guía de credenciales](https://github.com/yhibo/arca-rs/blob/main/docs/security.md). Evitá registrar identificadores, fechas o campos de respuesta en los logs.

```rust
use arca_rs::{Client, Cuit};
use arca_rs_registry::{Batch, BatchResult, Error};

async fn registrations(client: &Client, ids: &[Cuit]) -> Result<BatchResult, Error> {
    let batch = Batch::new(ids)?;
    batch.execute(client).await
}
```

El manual de Constancia 4.1, apartado 3.3, permite hasta 250 claves por llamada. El asistente admite de 1 a 250 posiciones antes de quitar duplicados. Dividí las entradas más largas explícitamente. `BatchResult::outcomes()` respeta el orden original y comparte el mismo registro para las entradas repetidas.

- `Matched` identifica una fila única, incluso si contiene un rechazo individual. Revisá su estado y los errores de cada sección.
- `Missing` indica que no se pudo asignar una fila con certeza. Consultá `unmatched()` para ver nulos, filas sin identificar, identificadores ajenos y conflictos.
- `Ambiguous` marca respuestas repetidas o identificadores incompatibles. Nunca se asignan por posición ni se reintentan automáticamente.

La ausencia del contenedor de resultados, una clave inválida o un registro individual que no coincide devuelven un error. Las fallas de transporte y protocolo del SDK se conservan en `Error::Service`.

## Interpretar la evidencia de IVA

`Record::vat()` interpreta exclusivamente la constancia. Exige una clave activa, fecha de respuesta presente, secciones sin errores e impuestos coherentes con el estado exacto `AC` de los ejemplos del manual. Admite el código 20 en monotributo y los códigos 30 o 32 en régimen general. `Inference::Inferred` muestra el impuesto informado, el período si está disponible, el origen y la fecha de respuesta. Validá la fecha y su vigencia para tu caso. Si falta evidencia, es contradictoria o está fuera del alcance, devuelve `Unknown` con el motivo.

La inferencia es local. Los códigos indican inscripciones y no sirven como códigos de condición del receptor en WSFE. Nunca supongas que alguien es consumidor final por falta de datos. Verificá por separado la condición aplicable antes de facturar.

## Verificar

Ejecutá estas pruebas desde la raíz del [repositorio](https://github.com/yhibo/arca-rs).

```sh
cargo test -p arca-rs-registry
cargo clippy -p arca-rs-registry --all-targets -- -D warnings
```

Las pruebas usan respuestas tipadas ficticias sin credenciales ni tráfico. Cubren orden, duplicados, resultados parciales, límites, documentos ambiguos, protección de datos y evidencia. La verificación real de estos asistentes sigue pendiente. La [evidencia del SDK](https://github.com/yhibo/arca-rs/blob/main/docs/verification.md#registry-checks) abarca operaciones puntuales de los servicios subyacentes.

Fuentes oficiales revisadas el 14 de diciembre de 2026

[Constancia 4.1](https://www.arca.gob.ar/ws/WSCI/manual_ws_sr_ws_constancia_inscripcion.pdf) · [A4 1.3](https://www.arca.gob.ar/ws/ws_sr_padron_a4/manual_ws_sr_padron_a4_v1.3.pdf) · [A10 1.2](https://www.arca.gob.ar/ws/ws_sr_padron_a10/manual_ws_sr_padron_a10_v1.2.pdf) · [A13 1.4](https://www.arca.gob.ar/ws/ws-padron-a13/manual-ws-sr-padron-a13-v1.4.pdf) · [A100 2.1](https://www.arca.gob.ar/ws/ws_sr_padron_a100/manual_ws_sr_padron_a100_v2.1.pdf) · [WSFE 15010](https://www.arca.gob.ar/fe/ayuda/documentos/wsfev1-RG-4291.pdf#page=94)

MIT OR Apache-2.0.
