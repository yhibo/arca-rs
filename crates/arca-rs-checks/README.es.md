# arca-rs-checks

[English](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-checks/README.md) | Español · [crates.io](https://crates.io/crates/arca-rs-checks) · [docs.rs](https://docs.rs/arca-rs-checks/)

Prepará una constatación de WSCDC a partir de un documento con CAE o CAEA, o de un comprobante impreso con CAI. Verificá que los datos devueltos coincidan con la solicitud y distinguí observaciones funcionales de errores del servicio. La crate no emite comprobantes ni solicita autorizaciones.

## Instalación desde crates.io

Usá Rust 1.90 o posterior. El adaptador activa la feature `invoicing` del SDK para WSCDC. Para probar los ejemplos, agregá estas dependencias a `Cargo.toml`.

```toml
[dependencies]
arca-rs = { version = "0.2.0", default-features = false, features = ["invoicing"] }
arca-rs-documents = "0.2.0"
arca-rs-checks = "0.2.0"
```

## Preparar o enviar una constatación

Usá un `Document` existente para CAE o CAEA. Si reconstruiste el documento desde el QR, todavía tenés que verificarlo. Solo `execute` llama a ARCA. Configurá un cliente del SDK para la identidad representada con acceso a `wscdc`. El ambiente predeterminado es homologación. Producción requiere habilitar la feature del SDK y seleccionar ese ambiente en el constructor del cliente. Consultá la [guía de credenciales](https://github.com/yhibo/arca-rs/blob/main/docs/security.md).

```rust
use arca_rs::Client;
use arca_rs_checks::{Check, Error, Report};
use arca_rs_documents::Document;

async fn verify(client: &Client, document: &Document) -> Result<Report, Error> {
    let query = Check::from_document(document)?;
    query.execute(client).await
}
```

Para un comprobante impreso con CAI, prepará la consulta sin conexión. El ejemplo usa datos ficticios y carece de credenciales válidas.

```rust
use arca_rs_checks::{Check, Error, Voucher};

fn prepare() -> Result<Check, Error> {
    Check::cai(Voucher {
        issuer_cuit: "30000000007",
        issue_date: "20250115",
        point_of_sale: 1,
        voucher_type: 11,
        voucher_number: 42,
        currency: "PES",
        amount: "125.60",
        authorization_code: "00000000000001",
        recipient: None,
    })
}
```

Consultá `Check::request()` para obtener la solicitud tipada `ComprobanteConstatar`. Usá `Check::resolve(reply)` para conciliar una respuesta sin conexión. Agregá campos adicionales autorizados con `with_optionals` antes del envío. El método rechaza listas vacías, identificadores repetidos o en blanco y campos demasiado largos. Consultá los catálogos vigentes de WSCDC para verificar qué tipos de comprobante, documentos y campos opcionales admite.

## Interpretar el resultado

Revisá `Report::outcome()` junto con `errors()`, `observations()` y `events()`. Podés consultar el resultado tipado completo con `response()`. Mantené fuera de los logs los textos de diagnóstico, los datos del comprobante, el contenido del QR y los códigos de autorización.

| Resultado | Significado |
| --- | --- |
| `Authorized` | A con datos coincidentes, fecha de proceso válida y sin errores ni observaciones |
| `Observed` | A con observaciones. Revisalas, incluido el código 200 de CAEA pendiente de rendición |
| `Rejected` | R con datos coincidentes y observaciones funcionales |
| `Errors` | Error de formato, acceso o servicio. Puede llegar sin los datos del comprobante |
| `Unconfirmed` | Faltan campos, son inconsistentes o tienen un formato inválido. Revisá el motivo antes de continuar |

Si falta el contenedor de resultados, se devuelve `Error::MissingResult`. Las fallas del SDK se conservan en `Error::Service`. No hay reintentos automáticos. Una consulta fallida no permite determinar el estado de la autorización original.

## Límites

- `Check::from_document` y `Check::cai` exigen **PES**. Para CAE y CAEA en otra moneda, `Check::from_original_currency` conserva el total de origen sin convertirlo, con hasta 13 dígitos enteros y dos decimales. Indicá cero para tipos sin importe. Si la clase tiene un umbral en pesos, exigimos un receptor identificado al usar divisas. No usamos la cotización para estimar esa obligación.
- Los formularios públicos de [CAE](https://servicioscf.arca.gob.ar/publico/comprobantes/cae.aspx) y [CAEA](https://servicioscf.arca.gob.ar/publico/comprobantes/caea.aspx) piden la moneda original. El contrato SOAP carece de moneda y cotización. Esta interpretación se probó localmente, sin confirmación en homologación. Un eco coincidente tampoco acredita la moneda.
- La conciliación compara los once campos de `CmpResp`, incluidos la modalidad, el código original, ambos datos del receptor y los opcionales en su orden. Los importes deben ser idénticos en valor, aunque difieran la escala o la notación exponencial. La regla 110 describe la tolerancia que aplica ARCA al comparar con su base. El asistente exige igualdad exacta contra la solicitud enviada.
- La fecha mínima es el 1 de enero de 2013. La regla 3 admite puntos de venta hasta 99.998 pese al ancho menor de la tabla de respuesta. La tabla de campos permite 20 caracteres para el número de documento del receptor y la regla 9 describe 11 dígitos. El asistente limita el número a 11 dígitos, conserva números más cortos y valida el dígito verificador de CUIT, CUIL y CDI. Nunca trunca datos.
- Las [reglas locales del receptor](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-checks/src/request.rs) cubren los tipos A y MiPyME enumerados que exigen CUIT, el umbral estrictamente superior a 10.000.000 de pesos de las reglas 115 y 116, y los documentos de turismo T de la regla 118. Verificá por separado el régimen de emisión, las fechas de vigencia, las exigencias de identificación y los catálogos actuales. La tabla local no acredita habilitación.

## Verificar

Ejecutá estas pruebas desde la raíz del [repositorio](https://github.com/yhibo/arca-rs).

```sh
cargo test -p arca-rs-checks
cargo clippy -p arca-rs-checks --all-targets -- -D warnings
```

Las pruebas ficticias cubren las tres modalidades, los límites locales, las respuestas inconsistentes, los importes exactos, los rechazos funcionales y los diagnósticos del servicio. El asistente no se probó contra ARCA. Los resultados de las operaciones subyacentes figuran en la [matriz de cobertura](https://github.com/yhibo/arca-rs/blob/main/docs/coverage.md).

Fuentes oficiales revisadas el 14 de diciembre de 2026

[WSCDC 0.4, §§2.2.2–2.2.6](https://www.arca.gob.ar/ws/WSCDCV1/WSCDC-manual-desarrollador-v4.pdf) · [Libro IVA Digital](https://www.afip.gob.ar/iva/documentos/Libro-IVA-Digital-Tablas-del-Sistema.pdf) · [ARCA RG 5764/2025](https://biblioteca.arca.gob.ar/search/query/norma.aspx?p=t%3ARAG%7Cn%3A5764%7Co%3A9%7Ca%3A2025%7Cf%3A24%2F09%2F2025)

MIT OR Apache-2.0.
