# Ventas mensuales para el Libro IVA Digital

[English](vat-book.md) · [Datos del comprobante](invoices.es.md) · [Guía de la CLI](../README.es.md)

Con `arca vat-book sales` podés preparar los dos archivos de ventas para importar en IVA Simple. La exportación se hace con los registros locales, sin conexión a ARCA. El comando no sube archivos, presenta declaraciones, emite comprobantes ni modifica el historial.

## Revisar un mes

Elegí un perfil de producción y un mes calendario ya terminado en Argentina. El perfil determina el emisor. **Se incluyen todos los perfiles locales de producción del mismo emisor**, con todos sus puntos de venta en el espacio de trabajo actual. Quedan fuera los demás emisores, homologación y sandbox.

```sh
arca --profile Negocio vat-book sales 2026-11
arca --json --profile Negocio vat-book sales 2026-11
```

Sin `--output`, la CLI valida el mes y muestra cantidades sin generar archivos. Revisá los perfiles (`profiles`), comprobantes (`vouchers`), registros de alícuotas (`rates`), autorizaciones con observaciones (`observed`) y rechazos excluidos (`excluded_rejections`). Las autorizaciones observadas se incluyen. Revisá sus códigos en el perfil de origen. Los rechazos explícitos se cuentan aparte y quedan fuera de las ventas. Los intentos rechazados que se archivaron al corregir una operación tampoco suman ventas.

## Generar y conciliar

Elegí una **carpeta nueva** dentro de un directorio privado fuera de Git. Los datos del comprador y los importes quedan en texto claro. La CLI rechaza los destinos existentes.

```sh
arca --profile Negocio vat-book sales 2026-11 --output ventas-2026-11
```

| Archivo | Datos por registro | Contenido |
| --- | ---: | --- |
| `LIBRO_IVA_DIGITAL_VENTAS_CBTE.txt` | 266 bytes | Un registro por venta o nota de débito o crédito autorizada |
| `LIBRO_IVA_DIGITAL_VENTAS_ALICUOTAS.txt` | 62 bytes | Bases, alícuotas e IVA liquidado en el mismo orden de comprobantes |

Los archivos usan texto ANSI de un byte por carácter (Windows-1252), sin encabezados y con finales de línea CRLF. Las longitudes excluyen el CRLF. Los registros se ordenan por punto de venta, tipo y número. Elegí en IVA Simple la opción de importes en **moneda original del comprobante**. Los importes llevan dos decimales implícitos y el tipo de cambio lleva seis. Las notas de crédito se identifican por el tipo de comprobante y conservan importes positivos.

Antes de importar, cotejá los archivos con los comprobantes precargados en ARCA y con todos los sistemas de facturación que uses. Revisá faltantes, duplicados, otros puntos de venta, regímenes especiales y ajustes. Las sumas de verificación locales permiten detectar cambios accidentales en una autorización. No prueban autenticidad, cobertura de todo el mes ni aceptación por ARCA. La falta de ventas locales no permite concluir que corresponda declarar sin movimiento.

## Alcance y motivos de rechazo

- La CLI comprueba el vínculo entre cada solicitud autorizada en producción, el emisor y el resultado guardado. Reconstruye los totales y las alícuotas de WSFE con el pedido original. No toma datos de la agenda actual, de un PDF ni de consultas en caché.
- Admite los códigos nacionales `001–004`, `006–009`, `201–203` y `206–208` para facturas, recibos, notas y comprobantes de crédito electrónicos MiPyME A y B. El manual de validaciones admite puntos de venta ordinarios entre `00001` y `09997`. El comprador debe estar identificado con CUIT, CUIL, CDI o DNI.
- Los importes gravados se agrupan por alícuota y se redondean una sola vez por grupo, como en WSFE. Los conceptos exentos y no gravados se informan por separado. Si la venta es íntegramente exenta o íntegramente no gravada, se informa el código de operación `E` o `N`, respectivamente, con un registro `0003` de base e impuesto cero. Una línea gravada al 0 % o una combinación de conceptos exentos y no gravados sin grupo gravado requieren clasificación manual.
- La exportación se detiene ante comprobantes C o E, monedas o tributos no admitidos, clasificaciones no cubiertas o nombres que superan los 30 bytes ANSI. La CLI no puede deducir la exención del emisor ni la CUIT país de un comprador del exterior. No genera compras, anulaciones, ventas globales diarias, archivos de regímenes especiales ni aperturas por actividad.
- También se detiene si hay pendientes o conflictos del mes, autorizaciones inconsistentes, saltos intermedios de numeración en una serie local, una selección vacía o un TXT que supera 10 MB. Para los resultados inciertos, seguí los [pasos de conciliación](invoices.es.md#consultas-conciliación-y-pdf). Evitá editar el historial o volver a emitir para corregir una exportación. Si falla la escritura, descartá cualquier salida incompleta y elegí una carpeta nueva.

## Referencias de ARCA

La [guía de registración de IVA Simple](https://www.arca.gob.ar/iva/iva-simple/especificaciones-especiales.asp) detalla el período mensual, la codificación, la moneda original, el orden de los registros y los límites de tamaño. La indicación de cantidad cero de alícuotas para B y C corresponde al Libro Compras. Para ventas se siguen los capítulos de ventas del [manual de validaciones, páginas 3–4 y 7–12](https://www.arca.gob.ar/iva/documentos/Libro-IVA-Digital-Especificaciones.pdf#page=7), el [diseño de registros, páginas 1 y 3](https://www.arca.gob.ar/iva/documentos/libro-iva-digital-diseno-registros.pdf) y las [tablas del sistema](https://www.arca.gob.ar/iva/documentos/Libro-IVA-Digital-Tablas-del-Sistema.pdf).
