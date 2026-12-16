# arca-rs-documents

[English](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-documents/README.md) | Español · [crates.io](https://crates.io/crates/arca-rs-documents) · [docs.rs](https://docs.rs/arca-rs-documents/)

Generá el texto exacto del QR de un comprobante de ARCA y leelo sin conexión. Usá los mismos datos validados para imprimir un ticket o reimprimir una factura autorizada. Este paquete funciona de manera independiente del [SDK arca-rs](https://github.com/yhibo/arca-rs), sin HTTP, OpenSSL, certificados ni motor de impresión.

## Generá un QR de verificación

Usá **Rust 1.90** o posterior. Agregá la crate a tu aplicación desde crates.io.

```sh
cargo add arca-rs-documents@0.2.0
```

Partí de una autorización confirmada y de los datos originales de la operación. Los valores del ejemplo provienen de la especificación pública de ARCA.

```rust
use arca_rs_documents::{Authorization, Document, DocumentData, Recipient};

fn main() -> Result<(), arca_rs_documents::Error> {
    let document = Document::new(DocumentData {
        issue_date: "2020-10-13",
        issuer_cuit: "30000000007",
        point_of_sale: 10,
        voucher_type: 1,
        voucher_number: 94,
        amount: "12100.00",
        currency: "DOL",
        exchange_rate: "65",
        recipient: Some(Recipient {
            document_type: 80,
            document_number: 20_000_000_001,
        }),
        authorization: Authorization::Cae("70417054367476"),
    })?;

    let url = document.qr_url();
    let decoded = Document::from_qr_url(&url)?;
    assert_eq!(decoded.data().amount, "12100.00");
    assert_eq!(decoded, document);
    Ok(())
}
```

Pasale `url` directamente al generador de QR. La URL ya incluye el prefijo HTTPS y el contenido en Base64 estándar. Para trabajar con JSON, usá `qr_json()` y `Document::from_qr_json()`. Para imprimir, `data()` te da acceso a los campos del comprobante sin copiarlos.

## Conservá los valores originales

| Dato | Formato |
| --- | --- |
| Fecha | Ingresá `AAAA-MM-DD` o `AAAAMMDD`. El QR siempre lleva la fecha completa con guiones. |
| Importe y cotización | Pasá cadenas decimales sin signo y con punto, hasta 13 dígitos enteros y 2 o 6 decimales, respectivamente. Si sobra precisión, recibís un error. Para `PES`, usá cotización `1`. |
| Receptor | Usá `None` para omitir ambos campos. Para indicar expresamente un consumidor sin identificar, usá tipo 99 y número 0. El número `u128` conserva hasta 20 dígitos. |
| Autorización | Pasá un CAE o CAEA de 14 dígitos distinto de cero. ARCA usa `E` para CAE y `A` para CAEA. El número JSON pierde los ceros iniciales y `data()` los recupera para imprimir. |

`Error::Invalid(campo)` te indica qué dato corregir. Los controles abarcan fechas, dígitos verificadores de CUIT, CUIL y CDI, formato y rangos numéricos. Consultá los catálogos vigentes del servicio emisor para los códigos de moneda, documento y comprobante. La validez del formato por sí sola no acredita autorización, permisos ni cumplimiento fiscal. Dejá los borradores sin QR de autorización.

Tratá los datos de un QR escaneado como información de origen desconocido. El decodificador acepta únicamente el prefijo de verificación actual de ARCA y el histórico de AFIP, limita el JSON a 2048 bytes y rechaza claves repetidas o desconocidas. La lectura nunca abre la URL. Evitá guardar los campos, el QR, el JSON o la URL en los logs. Base64 es reversible.

## Verificá la implementación

Consultamos la [especificación del QR de ARCA, versión 1](https://www.arca.gob.ar/fe/qr/documentos/QRespecificaciones.pdf) el 14 de diciembre de 2026. Las URL nuevas usan el dominio de ARCA de la primera página. El ejemplo público de la segunda página todavía usa AFIP. Las pruebas comparan ese contenido byte por byte e incluyen un caso límite codificado de forma independiente, entradas inválidas y pruebas de ida y vuelta con valores numéricos aleatorios. Consultá las reglas de identificación del receptor en el [manual de WSFEv1](https://www.arca.gob.ar/fe/ayuda/documentos/wsfev1-RG-4291.pdf).

Desde la raíz del repositorio, ejecutá `cargo test --locked -p arca-rs-documents`. La [guía para contribuir](https://github.com/yhibo/arca-rs/blob/main/CONTRIBUTING.md) detalla los controles del workspace.

Podés elegir entre las licencias [MIT](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-documents/LICENSE-MIT) y [Apache-2.0](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-documents/LICENSE-APACHE).
