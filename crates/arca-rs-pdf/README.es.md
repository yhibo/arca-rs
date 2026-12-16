# arca-rs-pdf

[English](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-pdf/README.md) | Español · [crates.io](https://crates.io/crates/arca-rs-pdf) · [docs.rs](https://docs.rs/arca-rs-pdf/)

Generá comprobantes en PDF A4 y tickets de 58 u 80 mm en Rust, sin navegador, fuentes externas, red, certificado ni cliente de ARCA. Usá Rust 1.90 o posterior.

```sh
cargo add arca-rs-pdf@0.2.0
```

Para generar un PDF de forma independiente, agregá `arca-rs-documents` y pasale los datos de la autorización. Si usás el flujo de factura C del SDK, activá `documents` en `arca-rs` y pasale al generador el resultado de `receipt.document()?`.

## Factura con detalle y totales

`invoice::Invoice` imprime emisor, clase, punto de venta, numeración, receptor, renglones e impuestos. Completá los datos comerciales y calculá los importes antes de imprimir. Usá decimales con punto, sin separadores de miles, y fechas `AAAAMMDD` o `AAAA-MM-DD`. La impresión conserva los decimales y usa coma. A4 repite la identificación en cada página. Los rollos de 58 y 80 mm ajustan su largo al contenido.

Usá `invoice::Status::Draft` para una vista previa sin CAE ni QR. Para una autorización conciliada, elegí `Homologation` o `Production` y pasá el `Document` y su vencimiento. Usá `invoice::recipient_label` para identificar al receptor cuando figure en el QR. Se comprueba la coincidencia del documento y los campos impresos del QR. La aplicación debe verificar la autorización, los impuestos, la suma de los renglones y los requisitos de su régimen.

La [CLI](https://crates.io/crates/arca-rs-cli) genera una muestra con el [QR público de ARCA](https://www.arca.gob.ar/fe/qr/documentos/QRespecificaciones.pdf) y la leyenda «SIN VALIDEZ FISCAL». Elegí `a4`, `58` u `80` para el tamaño de papel.

```sh
cargo install arca-rs-cli --locked
arca invoice sample --paper 80 --output sample.pdf
```

[A4](https://arca.yhibo.dev/assets/examples/sample-a4.pdf) · [80 mm](https://arca.yhibo.dev/assets/examples/sample-80.pdf) · [58 mm](https://arca.yhibo.dev/assets/examples/sample-58.pdf)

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

La aplicación aporta el detalle, las leyendas y los datos obligatorios de su régimen. Un error de impresión nunca justifica repetir la emisión. Para previsualizar usá `Print::draft`, que genera una única copia marcada sin QR. Podés reimprimir desde datos confiables archivados con [arca-rs-documents](https://crates.io/crates/arca-rs-documents).

- `lines` admite datos del emisor, receptor y tributos. Cada entrada se ajusta al ancho del papel. Se usan Courier y Courier-Bold con WinAnsi. A4 suma Helvetica y Helvetica-Bold. Solo se acepta texto Latin-1 imprimible sin caracteres de control.
- Usá `.emphasize_lines(&[0, 3])` para destacar la primera y la cuarta línea adicional como títulos de sección en A4. Los índices empiezan en cero antes de ajustar el texto al ancho. Un índice fuera de rango falla la validación. Los tickets térmicos ignoran los destacados válidos.
- `items` recibe importes finales y descuentos con signo en centésimos de la moneda. Si se incluyen, deben sumar el total autorizado. Incluí todos los ajustes.
- `logo` acepta hasta 1024 × 1024 píxeles en escala de grises de 8 bits sin comprimir. Usá `footer` para el mensaje final.
- Se admiten hasta 4096 líneas después del ajuste y 128 KiB de entrada, incluidos los campos generados. Se pagina el resultado. `write_to` valida y arma el PDF completo en memoria antes de escribir. Protegé el archivo y descartá las salidas parciales si falla la escritura.
- Imprimí en tamaño real. Comprobá ancho, papel, controlador y legibilidad del QR en tu impresora. Las pruebas digitales no verifican la impresión en papel.

## Elegir un modelo

Usá `Print::from_approval` con un `Document` confirmado y los datos originales de la venta. Con la aprobación de una factura C, los nombres y la lista de importes, podés generar un triplicado.

```rust
use arca_rs_pdf::{Copies, Details, Form, Paper, Print};

let pdf = Print::from_approval(receipt.document()?, Details {
    issuer,
    customer,
    expires: receipt.expires_on(),
    items,
    form: Form::Domestic,
})
.copies(Copies::Triplicate)
.margin_mm(16)
.render(Paper::A4)?;
```

Se validan los nombres, el detalle no vacío, el total exacto y que la autorización venza el día de emisión o después. Las fechas admiten `YYYY-MM-DD` o `YYYYMMDD`. El nombre del cliente y cada texto específico del modelo admiten hasta 4096 bytes. Tu aplicación confirma la autorización, elige el modelo, completa las leyendas con `lines` y verifica la [ubicación obligatoria de los datos](https://www.argentina.gob.ar/normativa/nacional/resoluci%C3%B3n-1415-2003-81316/actualizacion).

| Modelo | Códigos | Controles específicos |
|---|---|---|
| `Domestic` | 1, 6, 11 | A común, B, C |
| `DeclaredAccount`, `Withholding` | 1, 51 | [Leyendas de A](https://github.com/yhibo/arca-rs/blob/main/docs/regimes.es.md) desde el 01/12/2025. El código 1 por sí solo no permite elegir la leyenda. |
| `Export` | 19 | Destino e identificador del cliente |
| `Tourism` | 195 | Residencia, documento de viaje e índice de un ítem negativo de reintegro de IVA |
| `CreditInvoice` | 201, 206, 211 | Receptor tipo 80, lugar, vencimiento, importe en letras y una CBU de 22 dígitos con ambos verificadores válidos o alias. Verificá aparte la titularidad y el [texto legal](https://biblioteca.arca.gob.ar/dcp/LEY_C_027440_2018_05_09). |
| `Receipt` | 4, 9, 15, 54 | Recibo A, B o C y leyenda de A si corresponde |
| `Settlement` | 60, 61, 63, 64 | Cuenta de venta y líquido producto o liquidación A/B, con referencia a la operación |
| `DomesticNote` | 2, 3, 7, 8, 12, 13, 52, 53 | Nota WSFE A/B/C con una lista de originales electrónicos o un período asociado |
| `ClassANote` | 2, 3, 52, 53 | Clase y leyenda compatibles con el código. Requiere una referencia electrónica desde diciembre de 2025 |
| `ExportNote` | 20, 21 | Factura E original, destino y referencia del cliente |
| `TourismNote` | 196, 197 | Factura T original, residencia y documento de viaje. Omití el índice del reintegro solo cuando corresponda un ajuste de excedentes |
| `CreditInvoiceNote` | 202, 203, 207, 208, 212, 213 | Factura MiPyME, CUIT del receptor y ajuste según el opcional 22. Esta plantilla admite anulación total solo con una nota de crédito por el mismo importe |
| `Note` | 2–3, 7–8, 12–13, 20–21, 202–203, 207–208, 212–213 | Un original con clase, emisor, datos de receptor y moneda coincidentes y fecha anterior o igual a la nota |

Para [exportación](https://www.arca.gob.ar/ws/documentacion/manuales/WSFEX-Manualparaeldesarrollador_V3.1.1_ARCA.pdf) y [turismo](https://www.arca.gob.ar/ws/documentacion/manuales/Manual_Desarrollador_WSCT_v1.6.4.pdf), cotejá la respuesta con la solicitud guardada antes de armar el `Document`. Copiá el CAE y su vencimiento de la respuesta confirmada. Conservá la moneda, la cotización, los importes y el cliente originales de la operación. Tu aplicación debe trasladar esos campos de forma explícita. Frená ante datos faltantes o inconsistentes.

Usá la plantilla específica de cada régimen para conservar sus datos. Para los perfiles de recibo, liquidación y nota A, indicá `Legend::Ordinary`, `Legend::DeclaredAccount` o `Legend::Withholding` según la autorización. Los perfiles nuevos de esta familia comienzan el 01/12/2025. No se incluyen 058 ni 059 en el flujo WSFE. Revisá las [clases de la RG 5764](https://biblioteca.arca.gob.ar/search/query/norma.aspx?p=t%3ARAG%7Cn%3A5764%7Co%3A9%7Ca%3A2025%7Cf%3A24%2F09%2F2025) y las reglas 10040, 10154 y 10167 de [WSFEv1](https://www.arca.gob.ar/fe/ayuda/documentos/wsfev1-RG-4291.pdf). Confirmá por separado el saldo, la decisión del comprador, la identidad extranjera y los datos sectoriales que deban imprimirse.

Los [controles de CBU](https://www.bcra.gob.ar/archivos/Pdfs/comytexord/A8303.pdf#page=4) preservan ceros iniciales y detectan errores en ambos bloques. La plantilla limita el [alias](https://www.bcra.gob.ar/alias-cbu-2/) a 6–20 caracteres ASCII entre letras, números, puntos y guiones. Verificá el registro y la titularidad vigentes antes de imprimir.

El siguiente ejemplo vincula una nota autorizada a su factura T. El índice del reintegro se cuenta desde cero.

```rust
use arca_rs_documents::Document;
use arca_rs_pdf::Form;

fn tourism_note(original: &Document) -> Form<'_> {
    Form::TourismNote {
        original,
        residence: "Example",
        travel_document: "TEST",
        refund_index: Some(1),
    }
}
```

## Notas WSFE con varios originales o un período

Copiá la modalidad autorizada de la nota. `Association::Originals` conserva el orden y muestra cada clave junto a su fecha en la misma página. La lista debe contener al menos un documento. El control compara emisor, datos del receptor, moneda, clase y fecha de cada original. Rechaza referencias repetidas y a la propia nota. Si faltan datos del receptor en ambos QR, verificá esa identidad por separado. Para A con leyenda aplican los límites de fecha del perfil vigente.

`Association::Period` toma las fechas inclusivas de `PeriodoAsoc`. Usá `AAAAMMDD` o `AAAA-MM-DD`. El inicio debe ser posterior al 01/01/2006 y el fin debe estar entre el inicio y la emisión de la nota. Comprobá que el período autorizado corresponda a las operaciones ajustadas. Las fechas del servicio facturado se consignan aparte.

```rust
use arca_rs_documents::Document;
use arca_rs_pdf::{Association, Form, Legend};

fn related(originals: &[Document]) -> Form<'_> {
    Form::DomesticNote {
        legend: Legend::Ordinary,
        association: Association::Originals(originals),
    }
}

let by_period = Form::DomesticNote {
    legend: Legend::Ordinary,
    association: Association::Period { start: "20261101", end: "20261130" },
};
```

Elegí una de las dos variantes para `Details::form`. Mantené las plantillas específicas de exportación, turismo y MiPyME para esos comprobantes. Ver [WSFEv1, reglas 10196–10208](https://www.arca.gob.ar/fe/ayuda/documentos/wsfev1-RG-4291.pdf#page=67) y [pruebas de referencias, fechas y paginación](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-pdf/tests/templates.rs).

## Reimprimir y verificar

Autorizá el acceso y verificá la integridad del archivo, el ambiente y su asociación con el comprobante. `ArchivedPdf::from_trusted(&saved, &bytes)?` solo revisa el inicio y fin del PDF. `archive.reprint_to(&expected, writer)?` compara el documento guardado con el esperado y copia los bytes originales sin cambios. Usá esta vía para las M electrónicas históricas. Separá el proceso de impresión del de emisión.

Configurá `margin_mm` entre 12 y 20 en A4, 5 y 8 en 58 mm o 4 y 14 en 80 mm. El PDF referencia fuentes estándar sin incluir sus archivos. Para verificar límites de página, copias, descuentos, fuentes y contenido del QR a 203 y 300 dpi, usá Python con PyMuPDF, Pillow y zxing-cpp desde la raíz del workspace. La prueba opcional procesa seis PDF de ejemplo en memoria, uno por vez.

```sh
cargo test --locked -p arca-rs-pdf --all-features
cargo build --locked -p arca-rs-pdf --example receipt
python3 crates/arca-rs-pdf/tests/verify_layout.py --samples site/assets/examples
python3 -B crates/arca-rs-pdf/tests/verify_layout.py target/debug/examples/receipt
```

Usá el modo `long` del ejemplo para probar en papel los triplicados de varias páginas, el contraste y el corte. Para medir solo el generador en macOS, ejecutá `/usr/bin/time -l target/debug/examples/receipt 58 long >/dev/null` y repetí con `80` y `a4`. En una prueba local sin optimizaciones en Apple silicon los tres comprobantes largos ocuparon 43.169, 39.650 y 28.024 bytes respectivamente, con un pico de memoria residente de hasta 2.228.224 bytes. Los valores dependen de la compilación, la plataforma y el documento.

Licencia MIT OR Apache-2.0.
