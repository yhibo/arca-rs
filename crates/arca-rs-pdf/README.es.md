# arca-rs-pdf

[English](README.md) | Español

Generá comprobantes en PDF A4 y tickets de 58 u 80 mm en Rust, sin navegador, fuentes externas, red, certificado ni cliente de ARCA. Usá Rust 1.90 o posterior desde la raíz del workspace.

```sh
cargo run --quiet -p arca-rs-pdf --example receipt -- 58 > ejemplo.pdf
cargo test -p arca-rs-pdf
```

El ejemplo usa datos de la [especificación pública del QR](https://www.arca.gob.ar/fe/qr/documentos/QRespecificaciones.pdf). Admite `a4`, `58` y `80`. En una aplicación vecina usá `cargo add arca-rs-pdf --path ../arca-rs/crates/arca-rs-pdf`.

## Desde una autorización

Con la feature `documents` del SDK, guardá la aprobación y luego usá `receipt.document()?` sobre la factura C aprobada o conciliada. Conservá el ambiente y marcá los comprobantes de prueba. Un QR por sí solo no acredita la autorización.

```rust
use arca_rs_pdf::{Copies, Paper, Print};

let data = receipt.document()?;
let notes = [format!("Vencimiento CAE {}", receipt.expires_on())];
let pdf = Print::new(data, "Empresa de ejemplo")
    .lines(&[&notes[0]])
    .copies(Copies::Duplicate)
    .render(Paper::A4)?;
```

La aplicación aporta el detalle, las leyendas y los datos obligatorios de su régimen. Un error de impresión nunca justifica repetir la emisión. Para previsualizar usá `Print::draft`, que genera una única copia marcada sin QR. Podés reimprimir desde datos confiables archivados con [arca-rs-documents](../arca-rs-documents).

- `lines` admite datos del emisor, receptor y tributos. Cada entrada se ajusta al ancho del papel. Se usa Courier y Courier-Bold con WinAnsi. Solo se acepta texto Latin-1 imprimible sin caracteres de control.
- `items` recibe importes finales y descuentos con signo en centésimos de la moneda. Si se incluyen, deben sumar el total autorizado. Incluí todos los ajustes.
- `logo` acepta hasta 1024 × 1024 píxeles en escala de grises de 8 bits sin comprimir. Usá `footer` para el mensaje final.
- Se admiten hasta 4096 líneas después del ajuste y 128 KiB de entrada, incluidos los campos generados. Se pagina el resultado. `write_to` valida y arma el PDF completo en memoria antes de escribir. Protegé el archivo y descartá las salidas parciales si falla la escritura.
- Imprimí en tamaño real. Comprobá ancho, papel, controlador y legibilidad del QR en tu impresora. Las pruebas digitales no verifican la impresión en papel.

Licencia MIT OR Apache-2.0.
