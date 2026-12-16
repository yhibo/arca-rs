# Integración de los paquetes de arca-rs

[English](workspace.md) · [Servicios](services.md) · [Evidencia por operación](coverage.md) · [Preparación del entorno](../CONTRIBUTING.md#prepare-a-checkout)

Usá Rust 1.90 o posterior con el [SDK](https://crates.io/crates/arca-rs), la [CLI](https://crates.io/crates/arca-rs-cli) y las bibliotecas complementarias. El [adaptador SQLx](../crates/arca-rs-sqlx/README.es.md) y la compilación completa del workspace requieren Rust 1.94. Ambos adaptadores de PostgreSQL comparten la migración y se pueden instalar por separado. Podés seguir los [primeros pasos](../README.es.md#primeros-pasos) o el recorrido sin conexión de esta guía.

[Alta y permisos](enrollment.es.md) · [Regímenes especiales](regimes.es.md) · [Agro](agriculture.es.md) · [Aduana](customs.es.md) · [Impuestos y SETI](tax.es.md)

## Elegí el paquete más chico que resuelva el problema

Para preparar borradores, autorizar una factura C e imprimir comprobantes, agregá estas dependencias de crates.io a `Cargo.toml`. Omití los paquetes que no uses.

```toml
[dependencies]
arca-rs = { version = "0.2.0", default-features = false, features = ["documents"] }
arca-rs-invoicing = "0.2.0"
arca-rs-pdf = "0.2.0"
```

El SDK incluye WSAA y WSFEv1 aun con los valores predeterminados desactivados. `documents` agrega `Receipt::document`. Si solo imprimís desde autorizaciones de otro sistema, podés usar `arca-rs-documents` y `arca-rs-pdf` sin el SDK, TLS ni una base de datos. Cargo [unifica las features](https://doc.rust-lang.org/cargo/reference/features.html#feature-unification) de las dependencias compartidas. Revisá el resultado con `cargo tree -e features -i arca-rs`. El SDK y la CLI usan RustCrypto y rustls por defecto, sin OpenSSL ni compilador de C. En la [selección del proveedor](dependencies.md#choosing-a-cryptographic-provider) para TLS y firma de WSAA, `openssl` tiene prioridad sobre `aws-lc-rs`.

## Recuperar una operación sectorial

[arca-rs-workflows](../crates/arca-rs-workflows/README.es.md) prepara consultas tipadas y verifica datos de una operación previa. Activá `agriculture`, `tax` o `invoicing` según el servicio. Sin features, `Change` controla el ámbito y la revisión de una operación pendiente en memoria. Persistí el estado en tu aplicación antes del envío. Ante una respuesta ausente, corroborá por consulta o dejá el caso pendiente.

## Si se pierde la respuesta

1. Guardá el pedido original con ambiente, emisor, punto, tipo y número. Bloqueá el reenvío mientras el resultado sea incierto.
2. Ejecutá `arca preflight homologation wsfev1 FECAESolicitar`. La [CLI](../tools/arca-rs-cli/README.es.md) usa un catálogo local y devuelve `recovery.read_candidates`. Para esta factura propone `FECompConsultar`. Verificá los permisos y el alcance antes de consultar.
3. En un lote, prepará la lectura con `Batch::lookup` por cada número y compará la respuesta con `Batch::recovery_status`. Conservá las observaciones. Un conflicto necesita revisión, y una consulta vacía deja el envío pendiente. Para CAEA distinguí el uso informado de la vigencia del código.
4. Las 234 operaciones con posibles efectos tienen orientación de recuperación. En 168 hay lecturas candidatas y en 66 corresponde revisión manual. El catálogo nunca repite el envío. Los perfiles sectoriales tienen sus propios estados y condiciones.

### Reconstrucción de CAEA tras reiniciar

Guardá la intención y el pedido tipado antes de transmitir. Conservá por separado el emisor, el ambiente, el punto, la autorización, la revisión del permiso y el total esperado de registros. Para recuperar una quincena, devolvé esos datos a [`Grant::restore`](../crates/arca-rs-invoicing/src/caea/replay.rs) bajo el mismo bloqueo exclusivo. Cada `Record` usa el borrador revalidado y el pedido original o una declaración sin movimiento. Un traspaso cuenta como un registro adicional.

El SDK contrasta las solicitudes completas. Las confirmaciones requieren respuesta o lectura coincidente. Si falta la confirmación, la operación sigue pendiente. Si falta un registro, cambia el permiso o difiere el contenido, investigá la discrepancia sin crear un diario vacío. La aplicación conserva el archivo y debe garantizar su integridad y vigencia. [Casos de reinicio](../crates/arca-rs-invoicing/tests/workflows/replay.rs).

## De la venta al comprobante

1. **Identificá al receptor.** [Padrón](../crates/arca-rs-registry/README.es.md) distingue coincidencias, registros ausentes y resultados parciales. Si hay candidatos múltiples o evidencia de IVA insuficiente, pedí una decisión al sistema que conoce al cliente.
2. **Prepará el borrador.** [Facturación](../crates/arca-rs-invoicing/README.es.md) permite validar importes, alícuotas, moneda, fechas y asociaciones. Revisá los totales antes de asignar un número. La feature `specialized` de ese paquete incorpora preparación para casos de MTXCA, exportaciones E, turismo T y crédito MiPyME. Revisá las variantes admitidas en su guía.
3. **Reservá y guardá.** Serializá la numeración por ambiente, emisor, punto de venta y tipo. Persistí una clave de operación, el número y la solicitud antes del envío. Consultar el último comprobante por sí solo deja abierta una carrera entre procesos. El [adaptador PostgreSQL](../crates/arca-rs-postgres/README.es.md) comparte tickets de WSAA. La reserva de numeración pertenece al sistema de ventas.
4. **Conciliá.** Ante una desconexión posterior al envío, conservá el estado incierto y consultá el número reservado. Compará los datos originales. Un conflicto requiere revisión. Para `InvoiceC` guardá el recibo aprobado o conciliado antes de llamar a `receipt.document()?`.
5. **Imprimí o reimprimí.** El [documento](../crates/arca-rs-documents/README.es.md) conserva los datos necesarios para el QR. El [generador de PDF](../crates/arca-rs-pdf/README.es.md) acepta datos adicionales de presentación. Guardá por separado el ambiente, la versión de la plantilla y los datos comerciales. Si falla el archivo, repetí solo la generación del archivo.
6. **Constatá cuando corresponda.** [WSCDC](../crates/arca-rs-checks/README.es.md) permite preparar una consulta en pesos desde un documento con CAE o CAEA, o ingresar datos de CAI. La lectura local del QR comprueba la estructura. Para consultar el servicio se requiere una llamada explícita y permisos. Una respuesta cuyo contenido difiere del pedido queda sin confirmar. Para CAE y CAEA en divisas hay un constructor optativo con verificación local del importe original. Falta corroborar el criterio en homologación.

## Recorrido reproducible

Instalá la CLI una vez desde crates.io. Los cuatro comandos siguientes funcionan sin conexión y sin perfil. La muestra incluye el QR público de ARCA y una leyenda de prueba. Usá una ruta de salida nueva y elegí `58` o `a4` para otros tamaños de papel.

```sh
cargo install arca-rs-cli --locked
arca manifest wsfev1 ws_sr_padron_a13
arca status wsfev1 FECAESolicitar
arca preflight homologation wsfev1 FECAESolicitar
arca invoice sample --paper 80 --output ejemplo.pdf
```

### Pruebas del repositorio

Desde la raíz del repositorio, descargá las dependencias una vez y ejecutá las pruebas sin conexión. El ejemplo de PDF se guarda en un directorio temporal.

```sh
cargo fetch --locked
cargo test --frozen -p arca-rs-cli --features checks --test commands
cargo test --frozen -p arca-rs-workflows --all-features
out=$(mktemp -d)
cargo run --frozen --quiet -p arca-rs-pdf --example receipt -- 80 > "$out/ejemplo.pdf"
cargo test --frozen -p arca-rs --no-default-features --features documents --lib invoice::
cargo test --frozen -p arca-rs-invoicing --features specialized
cargo test --frozen -p arca-rs-checks -p arca-rs-registry
```

La [CLI](../tools/arca-rs-cli/README.es.md) también revisa archivos PEM, genera solicitudes de certificado y procesa lotes de QR. Con la feature `openssl` se habilitan archivos PFX, verificación de cadenas y rotación. Mantené las claves, los resultados y los comprobantes fuera del repositorio. Evitá grabar el contenido del QR en logs. El QR puede identificar a las partes y no distingue ambientes.

## Qué prueba cada resultado

Las pruebas locales usan datos sintéticos. La [matriz](coverage.md) indica qué métodos tuvieron llamadas de homologación y el tipo de evidencia obtenido. Un control de disponibilidad se aplica únicamente a ese método. Las nuevas capas requieren su propia validación por régimen y por perfil antes del despliegue. Los ejemplos de PDF requieren revisión del contenido comercial, del medio físico y de los requisitos aplicables.

## Lecturas con presupuesto de tiempo

Solo se admiten reintentos en 18 lecturas revisadas de WSFEv1. Consultá `ReadPolicy::supports_retry::<R>()`. Usá un solo intento para las demás lecturas SOAP. La consulta por lote de WSRGIVA puede generar una comunicación digital y se excluye incluso con un solo intento.

Activá `resilience` en `arca-rs` y usá `ReadPolicy::new(3, Duration::from_secs(8), Duration::from_millis(200))?` para permitir hasta tres intentos en ocho segundos. La espera crece de 200 a 400 ms. El plazo incluye la preparación, WSAA y la espera. `policy.execute(&client, &request).await` rechaza escrituras antes de autenticarse. `policy.observe` recibe además una función síncrona para registrar solo metadatos de cada intento. Usá un identificador opaco para correlacionar eventos y evitá bloquear el runtime.

Con `ReadPolicy::observe`, cada intento informa `ticket_elapsed` y `ticket_source`. Podés separar un acierto en memoria, la recuperación de un ticket compartido y un login de WSAA. Si hay duración sin origen, la obtención falló o agotó el plazo. Para correlacionar intentos usá un identificador opaco de la aplicación. No registres CUIT, tickets ni cuerpos SOAP.

El mecanismo reintenta fallos de conexión, transporte o tiempo de espera de una lectura y HTTP 502 o 504. Termina ante un error de preparación, un fallo SOAP, un 429, un 503 o una respuesta de negocio. Cancelar impide nuevos intentos. Un login compartido de WSAA que ya empezó puede terminar. `Client::execute` conserva el comportamiento original de un envío. SETI mantiene su propio cliente.

## Referencias técnicas

[RFC 9110, §9.2.2](https://www.rfc-editor.org/rfc/rfc9110.html#section-9.2.2) · [RFC 6585, §4](https://www.rfc-editor.org/rfc/rfc6585.html#section-4) · [Tokio timeout_at](https://docs.rs/tokio/latest/tokio/time/fn.timeout_at.html)
