<p align="center">
  <img src="docs/assets/banner.svg" alt="arca-rs" width="100%">
</p>

<h1 align="center">arca-rs · SDK de Rust para ARCA (ex AFIP)</h1>

<p align="center">
  <a href="https://github.com/yhibo/arca-rs/actions/workflows/ci.yml"><img src="https://github.com/yhibo/arca-rs/actions/workflows/ci.yml/badge.svg?branch=main" alt="Pruebas de Rust"></a>
  <a href="https://github.com/yhibo/arca-rs/actions/workflows/dependencies.yml"><img src="https://github.com/yhibo/arca-rs/actions/workflows/dependencies.yml/badge.svg?branch=main" alt="Seguridad de dependencias"></a>
  <a href="CONTRIBUTING.md#prepare-a-checkout"><img src="docs/assets/badges/rust.svg" alt="Rust 1.90 o posterior"></a>
  <br>
  <a href="https://crates.io/crates/arca-rs"><img src="https://img.shields.io/crates/v/arca-rs?labelColor=243955&amp;color=995010" alt="Última versión en crates.io"></a>
  <a href="https://crates.io/crates/arca-rs"><img src="https://img.shields.io/crates/d/arca-rs?label=descargas&amp;labelColor=243955&amp;color=06658a" alt="Descargas totales en crates.io"></a>
  <a href="https://docs.rs/arca-rs/"><img src="https://img.shields.io/docsrs/arca-rs?label=docs.rs&amp;labelColor=243955" alt="Estado de la documentación de la API en docs.rs"></a>
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2Fyhibo%2Farca-rs%2Fmain%2FCargo.toml&amp;query=%24.package.license&amp;label=licencia&amp;labelColor=243955&amp;color=06658a" alt="MIT OR Apache-2.0"></a>
</p>

<div align="center">

[English](README.md) | Español &nbsp; · &nbsp; <a href="https://arca.yhibo.dev/">Explorador de servicios</a> · [API](https://docs.rs/arca-rs/latest/arca_rs/) · [CLI](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/README.es.md) · [Operaciones](docs/coverage.md) · [Certificados](docs/security.md) · [Verificación](docs/verification.md) · [Fuentes](docs/sources.md)

</div>

**arca-rs** es un SDK asíncrono e independiente para los servicios web de ARCA en Argentina. Podés [autenticarte con WSAA](https://docs.rs/arca-rs/latest/arca_rs/auth/index.html), integrar la [facturación electrónica con WSFEv1](https://docs.rs/arca-rs/latest/arca_rs/services/wsfev1/index.html) y [consultar el padrón A4 por CUIT](https://docs.rs/arca-rs/latest/arca_rs/services/ws_sr_padron_a4/struct.GetPersona.html). También cubre agro, aduana, impuestos y pagos.

El cliente se inicia en homologación, el ambiente de pruebas de ARCA. Las pruebas locales cubren **805 operaciones tipadas en 65 servicios**. De ellas, [233 pasaron las pruebas en homologación](docs/services.md). Se simularon todas las operaciones que podían modificar datos fiscales. Consultá las [novedades de la versión 0.1.0](CHANGELOG.md).

## Primeros pasos

Usá Rust **1.90** o posterior, Cargo y el enlazador de tu plataforma. Elegí la versión según lo que necesites.

| Versión | Qué incluye | Requisitos |
|---|---|---|
| Código en desarrollo | SDK, CLI interactiva y paquetes del workspace | El SDK y la CLI usan RustCrypto con rustls por defecto. No requieren compilador de C ni OpenSSL. |
| SDK publicado **0.1.0** | Biblioteca de Rust en crates.io | TLS nativo y OpenSSL. Consultá los [requisitos de compilación](CONTRIBUTING.md#prepare-a-checkout) y los [parches de las bibliotecas nativas](docs/dependencies.md#native-patch-verification). |

### Probá una factura local sin credenciales

Cloná el repositorio, instalá la CLI y calculá una factura C con el cliente y la plantilla de ejemplo. Una vez instalada, la demo funciona sin conexión.

```sh
git clone https://github.com/yhibo/arca-rs.git
cd arca-rs
cargo install --locked --path tools/arca-rs-cli
arca --version
arca init --demo
arca invoice new --template Muestra --customer "Cliente de prueba"
```

El total debería ser **100.00 PES**. Verificá que `state` sea `draft` y `submitted` sea `false`. La demo selecciona el perfil local `Taller Demo`. El borrador deja libre el número. Usá los comandos de la CLI `arca` para automatizar tareas. `arca ui` abre su interfaz interactiva (TUI). Presioná `F` para facturar y, al revisar, `P` para guardar un PDF. La [guía de la CLI](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/README.es.md) te muestra cómo guardar una simulación, imprimir un PDF de borrador y probar tu aplicación contra el servidor HTTP local. Los comprobantes de la demo no tienen validez fiscal.

Para ver el resultado en papel, usá `arca fc --template Muestra --customer "Cliente de prueba" --preview-pdf vista.pdf` en una carpeta privada. Genera un borrador local sin registrar la operación. En el asistente, `G` y luego `P` configuran los datos de impresión del perfil activo. En la agenda, `H` consulta el historial del cliente.

[![Panel de arca con un perfil de demostración y ventas simuladas](https://arca.yhibo.dev/assets/cli/dashboard.png)](https://arca.yhibo.dev/assets/cli/walkthrough.mp4)

[De la venta al PDF en 37 segundos](https://arca.yhibo.dev/assets/cli/walkthrough.mp4) · [Borrador del video](https://arca.yhibo.dev/assets/cli/borrador.pdf) · Factura A de ejemplo · [A4](https://arca.yhibo.dev/assets/examples/sample-a4.pdf) · [80 mm](https://arca.yhibo.dev/assets/examples/sample-80.pdf) · [58 mm](https://arca.yhibo.dev/assets/examples/sample-58.pdf)

En el inicio, buscá acciones con `Ctrl+K` o `/`. Para probar la impresión con el QR del ejemplo público de ARCA, ejecutá `arca invoice sample --output sample.pdf`. Funciona sin perfil y sin conexión. La muestra no tiene validez fiscal.

### Agregá el SDK a tu aplicación

Instalá [arca-rs desde crates.io](https://crates.io/crates/arca-rs) en tu proyecto de Cargo. Usá `arca-rs` en Cargo y `arca_rs` para importar la biblioteca en Rust. Los ejemplos usan Tokio.

```sh
cargo add arca-rs
cargo add tokio --features macros,rt-multi-thread
```

También podés agregar las dependencias directamente en `Cargo.toml`.

```toml
[dependencies]
arca-rs = "0.1.0"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

### Ejecutá los ejemplos desde el repositorio

Desde la raíz del repositorio, ejecutá `cargo test --locked` para probar el SDK con las opciones predeterminadas y sin credenciales. Para usar este código en tu aplicación, consultá la [integración local](docs/workspace.es.md).

**En desarrollo, TLS y la firma de WSAA** comparten una opción de compilación. Podés usar RustCrypto con rustls por defecto o agregar `--features aws-lc-rs` o `--features openssl` al compilar o instalar la CLI. Ambas opciones suman dependencias nativas. Si Cargo habilita las dos, tiene prioridad OpenSSL. Consultá `arca_rs::crypto_backend()` o `arca --version` para verificar la selección. La versión publicada 0.1.0 es anterior a estas opciones.

Antes de migrar, revisá la [configuración de los proveedores](docs/dependencies.md#choosing-a-cryptographic-provider) y las [raíces de confianza](docs/dependencies.md#using-reqwest-in-the-same-application). El código en desarrollo incluye sus propias raíces, por lo que una raíz privada instalada solo en el sistema operativo no alcanza para establecer confianza.

### Consultá el estado de WSFE sin credenciales

Ejecutá `cargo run --example status` desde el repositorio o copiá el [ejemplo](examples/status.rs) en `src/main.rs` de tu aplicación y ejecutá `cargo run`. El código consulta el servicio público de homologación. Si el resultado es verdadero, los tres componentes de WSFE informaron que funcionaban correctamente en el momento de la consulta.

```rust
use arca_rs::{Client, Environment, services::wsfev1::FeDummy};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::builder().build()?;
    assert_eq!(client.environment(), Environment::Homologation);
    let reply = client.execute(&FeDummy {}).await?;
    let status = reply.fe_dummy_result.ok_or("missing WSFE status")?;
    let ready = [status.app_server, status.db_server, status.auth_server]
        .iter()
        .all(|v| v.as_deref() == Some("OK"));
    println!("WSFE homologación ready = {ready}");
    Ok(())
}
```

### Autenticate con WSAA y consultá el catálogo de monedas de WSFE

1. En WSASS, obtené un certificado de homologación y asociá la CUIT representada al servicio `wsfe`. Antes de enviar una solicitud, seguí la [guía de alta](docs/security.md).
2. Guardá `cert.pem`, `key.pem` y `represented.txt` en un directorio privado fuera del repositorio. El archivo de texto debe contener los 11 dígitos de la CUIT representada. Estos ejemplos requieren una clave privada sin cifrar. En Unix, asignale permisos 700 al directorio y 600 a cada archivo.
3. Configurá `ARCA_HOMO_DIR` con la ruta absoluta del directorio. Ejecutá `cargo run --example currencies` desde el repositorio. El [ejemplo](examples/currencies.rs) verifica si WSFE devolvió errores y muestra únicamente la cantidad de monedas.

En tu aplicación, cargá los datos en formato PEM desde tu gestor de secretos. El cliente comprueba localmente que la clave privada corresponda al certificado y solicita un ticket en la primera llamada que requiere autenticación.

```rust
use arca_rs::{Client, Credentials, Cuit, Environment};

fn sandbox(
    represented: Cuit,
    cert: &[u8],
    key: &[u8],
) -> Result<Client, arca_rs::Error> {
    let credentials = Credentials::from_pem(Environment::Homologation, cert, key)?;
    Client::builder().identity(represented, credentials).build()
}
```

Si la clave está protegida con una contraseña, usá `Credentials::from_encrypted_pem`. No guardes claves, respuestas completas, códigos de autorización electrónica (CAE) ni tickets en los registros de la aplicación.

Compartí clones del cliente solo si coinciden el ambiente, la CUIT representada y la identidad firmante. Los clones reutilizan las conexiones y coordinan la renovación de tickets por servicio. Si usás varios procesos, configurá `ClientBuilder::shared_tickets` con un `TicketStore` y una clave de cifrado exclusiva. Consultá la [guía de tickets compartidos y recuperación](docs/replicas.md).

## Paquetes del workspace

**En desarrollo.** Los siguientes paquetes y las features `documents` y `resilience` están en el código fuente. El comando `cargo add arca-rs` instala la versión 0.1.0 publicada, anterior a estos cambios. Consultá la [guía de integración local](docs/workspace.es.md).

¿Qué necesitás instalar? <a href="https://arca.yhibo.dev/#setup">Armá tu Cargo.toml</a> para la versión publicada o <a href="https://arca.yhibo.dev/#operations/wsfev1/FECAESolicitar">explorá la recuperación de una factura</a> antes de integrar el workspace.

| Paquete | Uso |
|---|---|
| [`arca-rs-invoicing`](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-invoicing/README.es.md) | Borradores A/B/C, compradores, notas, lotes, CAEA y conciliación por número. Con `specialized`, MTXCA, E, T y crédito MiPyME. |
| [`arca-rs-registry`](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-registry/README.es.md) | Búsqueda por documento y padrón, respuestas parciales e inferencia de IVA con evidencia. |
| [`arca-rs-checks`](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-checks/README.es.md) | Constatación de CAE, CAEA y CAI en pesos. Importe original optativo en divisas para CAE y CAEA, probado localmente. |
| [`arca-rs-documents`](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-documents/README.es.md) | Datos de autorización y QR v1 de ARCA, codificación y lectura sin conexión. |
| [`arca-rs-pdf`](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-pdf/README.es.md) | PDF A4 y tickets térmicos de 58 y 80 mm con copias y control de totales. |
| [`arca-rs-postgres`](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-postgres/README.es.md) | Tickets cifrados de WSAA entre réplicas, permisos y escrituras condicionales. |
| [`arca-rs-sqlx`](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-sqlx/README.es.md) | Compartí tickets WSAA con un `PgPool` de SQLx. Requiere Rust 1.94 o superior. |
| [`arca-rs-workflows`](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-workflows/README.es.md) | Carta de porte, granos, remitos, SIRE, declaraciones y percepciones. Cotejo de bonos y caución. |
| [`arca-rs-cli`](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/README.es.md) | Perfiles de producción y homologación, facturación interactiva, PDF, simulador HTTP, MCP de solo lectura y recuperación. Validación local de lotes WSCDC con `checks` activada por defecto. |

```sh
cargo run --locked -p arca-rs-cli -- guide
cargo run --locked -p arca-rs-cli -- manifest wsfev1 ws_sr_padron_a13
cargo run --locked -p arca-rs-cli -- preflight homologation wsfev1 FECAESolicitar
cargo run --locked --quiet -p arca-rs-pdf --example receipt -- 80 > sample.pdf
```

La CLI en desarrollo ofrece producción al crear un perfil explícito. `arca guide` acompaña el alta directa o el paso desde homologación. La [guía de emisión](tools/arca-rs-cli/docs/invoices.es.md) explica cómo revisar cada operación y recuperar resultados inciertos. El SDK publicado conserva sus valores predeterminados.

### Guías por sector

[Agro](docs/agriculture.es.md) · [Aduana](docs/customs.es.md) · [Impuestos y SETI](docs/tax.es.md)

Cada guía muestra ejemplos con datos ficticios, el contrato de ARCA y los permisos que faltan por verificar.

## Elegí un servicio

Consultá la [verificación por servicio](docs/services.md) para ver qué operaciones pasaron pruebas locales y cuáles tienen una respuesta registrada de ARCA. Probamos los 65 servicios implementados en homologación y obtuvimos al menos una respuesta válida de 63. En la mayoría de los servicios solo consultamos el estado.

En el [registro de fuentes](docs/sources.md) podés consultar la opción de Cargo, el manual, el identificador de WSAA y los ambientes disponibles para cada servicio. Para SOAP, buscá el tipo de solicitud en la [matriz de operaciones](docs/coverage.md), revisá sus campos en los [módulos de servicios](https://docs.rs/arca-rs/latest/arca_rs/services/index.html) y pasáselo a `client.execute(&request).await`. SETI tiene su propio cliente REST. Para consultar la documentación sin conexión, ejecutá `cargo doc --all-features --no-deps --open` desde el repositorio.

| Opción de Cargo | Interfaces incluidas | Activada por defecto |
|---|---|---|
| Siempre disponible | WSAA, WSFEv1 y [emisión de facturas C](https://docs.rs/arca-rs/latest/arca_rs/invoice/struct.InvoiceC.html) | Sí |
| `invoicing` | [Facturas de exportación (WSFEXv1)](https://docs.rs/arca-rs/latest/arca_rs/services/wsfexv1/index.html), turismo, facturas de crédito, bonos fiscales y [facturación con detalle (WSMTXCA)](https://docs.rs/arca-rs/latest/arca_rs/services/wsmtxca/index.html) | Sí |
| `registry` | Consultas al padrón de contribuyentes y [constancias de inscripción](https://docs.rs/arca-rs/latest/arca_rs/services/ws_sr_constancia_inscripcion/index.html) | Sí |
| `agriculture` | Granos, ganadería, [cartas de porte electrónicas (WSCPE)](https://docs.rs/arca-rs/latest/arca_rs/services/wscpe/index.html) y remitos | No |
| `customs` | [Declaraciones aduaneras (MOA)](https://docs.rs/arca-rs/latest/arca_rs/services/wconsdeclaracion/index.html), comunicaciones de embarque y manifiestos | No |
| `tax` | [Certificados de retención (SIRE)](https://docs.rs/arca-rs/latest/arca_rs/services/sire/index.html), comunicaciones, seguridad social y servicios para organismos | No |
| `seti` | [Generación y consulta de VEP](https://docs.rs/arca-rs/latest/arca_rs/seti/struct.Client.html) con un JWT externo de WSAUTH, y consulta pública de estado sin credenciales | No |
| `resilience` | Límites de tiempo y eventos en consultas SOAP. Solo las lecturas revisadas de WSFEv1 admiten reintentos automáticos | No |
| `documents` | Datos QR de la factura C aprobada o conciliada, desde el workspace | No |
| `aws-lc-rs` | AWS-LC para TLS y la firma de WSAA en el código en desarrollo | No |
| `openssl` | OpenSSL para TLS y la firma de WSAA en el código en desarrollo. Tiene prioridad sobre AWS-LC | No |
| `production` | Permite seleccionar explícitamente el ambiente de producción | No |

Para usar solo WSAA y WSFEv1, configurá `default-features = false`. Activá las demás opciones según lo que necesites.

### Configurá el cliente

**Límites de SOAP** · Por defecto, el cliente SOAP espera hasta 5 segundos para conectarse y hasta 30 segundos para completar cada intercambio. El tamaño máximo de la respuesta es de 8 MiB. Ajustá estos límites con `timeouts` y `response_limit`.

**Autenticación** · Si falta confirmar el identificador de WSAA, configurá la asociación con `ticket_service` antes de autenticarte. Esto se aplica a 2 servicios en homologación y a 19 en producción. Los destinos deshabilitados siguen sin estar disponibles. Consultá los [criterios de selección de dependencias y proveedores](docs/dependencies.md).

**Producción** · Activá la opción `production` y seleccioná `Client::builder().production()`. Usá un certificado aparte y cargalo con `Environment::Production`. En SETI, elegí explícitamente ese ambiente y proporcioná el JWT correspondiente. El cliente nunca cambia de ambiente en forma automática.

## Cómo evaluar un servicio antes de integrarlo

Las **805 operaciones implementadas** tienen pruebas locales. Para los 797 métodos SOAP de negocio y estado, el SDK envía una solicitud tipada a un servidor HTTP local y procesa un éxito, un fallo SOAP y una respuesta de otra operación. Las 7 rutas de SETI tienen pruebas JSON. WSAA tiene pruebas específicas de firma, inicio de sesión y renovación. Todos estos intercambios usan datos sintéticos.

| Qué necesitás | Ejemplo de lo que se prueba localmente |
|---|---|
| Padrón | Un lote con un registro válido, un nulo explícito y un rechazo individual |
| Agro | 40 liquidaciones de granos conservan su orden. Una anulación admite campos en distinto orden |
| Aduana | Los reintegros de exportación mantienen la precisión decimal. Se distingue una fecha ausente de una nula |
| Impuestos | Un certificado de retención conserva los ceros iniciales. Una respuesta incompleta sobre deuda falla la validación |
| SETI | `Order::matches_obligations` comprueba importes exactos y `Batch::references` ayuda a conciliar resultados parciales |
| Facturación | Ante una respuesta perdida, se consulta el comprobante exacto y se coteja el receptor antes de confirmarlo |

SETI expone las 83 propiedades de los 12 esquemas de objetos publicados. Usá `Receipt::has_required_fields()` para detectar comprobantes incompletos y `response.order_descriptions()` para leer las descripciones opcionales. Verificá por separado el importe, la moneda y el estado de anulación. Nunca guardes el documento original en los registros de la aplicación.

## Emití una factura de forma segura

El [flujo de factura C](src/invoice.rs) cubre una venta de bienes en el mercado interno, en pesos, a un consumidor final con DNI, CUIT, CUIL o CDI. Usá `InvoiceC::products_for` con un `Buyer` validado. Este flujo solo admite `Buyer::unidentified()` (99/0) en homologación. La versión en desarrollo agrega `Buyer::unidentified_for` con la opción `production` para una fecha y un total específicos. Tu aplicación debe comprobar si corresponde identificar al comprador. Indicá el importe total con `Pesos::from_centavos` y la fecha de emisión en formato `YYYYMMDD`. Para otros regímenes, usá el [contrato de WSFEv1](src/services/wsfev1.rs) y aplicá las reglas de negocio que correspondan.

1. Asigná los números de comprobante de a uno por cada combinación de ambiente, emisor, punto de venta y tipo de comprobante. Consultar el último número autorizado no reserva el siguiente. Guardá los datos de la factura antes de enviarla.
2. Para DNI, también podés usar `InvoiceC::products`. Luego llamá a `authorize` una sola vez. Si ARCA la aprueba, guardá la autorización y el CAE de forma segura. Revisá los avisos tanto si la aprueba como si la rechaza.
3. Si recibís `Error::Uncertain`, se cancela la operación o se interrumpe el proceso, dejá el intento pendiente. Llamá a `reconcile` con la misma identidad y los datos originales. Solo podés dar por verificada la coincidencia si recibís `Reconciliation::Confirmed`. Si hay un conflicto, investigalo. Una consulta fallida o sin resultado concluyente no habilita un reintento.

El límite de un intento se aplica a cada instancia de la factura. Tu aplicación debe coordinar los intentos entre procesos y después de un reinicio. El cliente no hace reintentos automáticos.

### Interpretá los demás resultados

| Resultado | Cómo actuar |
|---|---|
| `Ok(response)` | Revisá los errores de negocio, los eventos, las advertencias y los resultados individuales. Un lote puede tener aprobaciones parciales. |
| Error de configuración o autenticación | Verificá el ambiente, la vigencia del certificado, el reloj del sistema y la asociación al servicio. Respetá el tiempo de espera antes de volver a autenticarte. |
| Falla del servicio, tiempo de espera agotado o respuesta inválida | Verificá qué efectos pudo tener la operación. Reintentá solo las consultas que sepas que son seguras, con esperas progresivas y acotadas. Si la operación pudo modificar datos, primero conciliá el resultado. |
| Comprobante de pago de SETI | Verificá que coincidan la CUIT del organismo, la transacción, el importe y la moneda. Antes de dar el pago por acreditado, revisá si tiene fecha de anulación. |

## Alcance y verificación

| Alcance | Resultado |
|---|---|
| Pruebas por operación | [805 de 805 operaciones implementadas](docs/services.md) tienen una prueba local exitosa. La política actual identifica 234 posibles escrituras, todas simuladas. [Cambios en IVA, crédito y Aduana](docs/coverage.md). |
| Pruebas locales | La [medición de 0.1.0](docs/verification.md#quality-gates) registra 917 pruebas exitosas. Es anterior a los nuevos paquetes del workspace. |
| Homologación | **233 operaciones distintas pasaron las pruebas**. Se verificaron 63 consultas públicas, el inicio de sesión en WSAA, 11 consultas de WSFE, [156 catálogos más](docs/verification.md#expanded-catalog-results) de agro, impuestos y facturación y [2 consultas de padrón](docs/verification.md#registry-checks) con A100 y A4. En [14 respuestas de estado](docs/services.md#component-reports), al menos un componente devolvió un valor distinto de OK. |
| Pendientes | Fallaron 2 consultas públicas. No se pudieron validar 2 [listas del emisor](docs/verification.md#issuer-configuration) ni 6 catálogos adicionales. Se contabilizan por separado 34 pruebas privadas y [107 pruebas sintéticas](docs/verification.md#synthetic-lookups). Quedan 421 operaciones implementadas sin llamadas registradas en homologación. |
| Producción | Las pruebas no emitieron facturas ni llamaron a las API de producción. |

El SDK implementa 805 de las 811 operaciones del [inventario](docs/coverage.md). Faltan seis. Cuatro pertenecen a WSCREATEVEP, dado de baja, y las otras dos tienen contratos públicos incompletos. Para otros siete servicios no se pudo confirmar la lista de métodos. Los convenios privados y los permisos de cada perfil también pueden limitar el acceso.

El código generado verifica la estructura y algunas restricciones sobre la cantidad de elementos y las alternativas permitidas. `Decimal` y `FixedDecimal` conservan los dígitos originales. Cuando el contrato lo admite, `Option` y `Nillable` distinguen los valores omitidos de los nulos explícitos. Algunos identificadores, fechas, códigos y campos binarios siguen representados como cadenas de texto.

Validá por separado las reglas, los límites y los requisitos de acceso de cada servicio. El SDK no admite el envío de adjuntos por MTOM ni la emisión de tokens de WSAUTH. Antes de la versión 1.0, los tipos pueden cambiar a medida que ARCA actualice los contratos.

### Repetí las pruebas

Ejecutá los comandos desde la raíz del repositorio. El workspace completo requiere Rust 1.94 por SQLx. Para compilar con `--all-features` también necesitás las [herramientas nativas](CONTRIBUTING.md#prepare-a-checkout). Si usás Rust 1.90 a 1.93, agregá `--exclude arca-rs-sqlx` a los dos comandos con `--workspace`.

```sh
cargo test --workspace --all-features
cargo test --workspace --doc
cargo test --test homologation wsfe_status -- --ignored --exact
```

Una vez descargadas las dependencias, los dos primeros comandos ejecutan pruebas sin conexión. El tercero consulta homologación sin credenciales. En los [resultados de las pruebas](docs/verification.md) vas a encontrar las verificaciones independientes, los requisitos para probar contra los servicios de ARCA y los puntos pendientes. Antes de actualizar un contrato o informar un problema, leé la [guía de contribución](CONTRIBUTING.md).

## Licencia

Podés usar arca-rs bajo la [licencia MIT](LICENSE-MIT) o la [licencia Apache 2.0](LICENSE-APACHE), a tu elección. Consultá las [fuentes y los avisos de terceros](docs/third-party.md).
