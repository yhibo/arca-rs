# Comprobantes especiales, liquidaciones y clase M histórica

[English](regimes.md) | Español

**El código 051 tiene dos significados en un archivo histórico.** Puede identificar una factura M histórica o una A actual sujeta a retención. Guardá juntos la clase original, la leyenda, la fecha, el canal, la autorización y el documento generado. Para emitir, verificá por separado la habilitación vigente del emisor.

## Elegir el comprobante y el canal

Las primeras tres filas ordenan los códigos por factura, nota de débito, nota de crédito y recibo. Los ceros iniciales son de presentación. El [contrato de WSFEv1](../src/services/wsfev1.rs) recibe un entero.

| Caso | Códigos | Qué controlar |
|---|---|---|
| M electrónica hasta el 30/11/2025 | 051, 052, 053, 054 | Conservá la clase original al reimprimir. La [tabla del Libro IVA, pág. 3](https://www.arca.gob.ar/iva/documentos/Libro-IVA-Digital-Tablas-del-Sistema.pdf#page=3) todavía identifica estos códigos como M. |
| A desde el 01/12/2025 | 001, 002, 003, 004 | La A común y la A con **PAGO EN CBU INFORMADA** comparten códigos. Confirmá la variante habilitada y, cuando corresponda, el pago a la cuenta declarada. |
| A con **OPERACIÓN SUJETA A RETENCIÓN** desde el 01/12/2025 | 051, 052, 053, 054 | Validá las retenciones y excepciones con el responsable impositivo. Continuá la numeración de las M por código en el mismo punto de venta. Un punto nuevo tiene su propia serie. |
| Cuentas de venta y líquido producto | 060 A, 061 B | Distinguí estas cuentas de las liquidaciones. Revisá la operación, el rol del emisor y el servicio aplicable. |
| Liquidaciones | 063 A, 064 B | Revisá primero el régimen específico. Las [liquidaciones de granos y leche](agriculture.es.md) tienen servicios propios. |
| Autorización de impresión por RG 100 desde el 01/12/2025 | 058 cuenta de venta, 059 liquidación, ambas A con retención | La [RG 5764, art. 1](https://biblioteca.arca.gob.ar/search/query/norma.aspx?p=t%3ARAG%7Cn%3A5764%7Co%3A9%7Ca%3A2025%7Cf%3A24%2F09%2F2025) las enumera para impresión. La regla 10007 de WSFEv1 omite ambas. No las envíes a `FECAESolicitar`. |

La [RG 5762, arts. 10–12, 21–22 y 27–32](https://biblioteca.arca.gob.ar/search/query/norma.aspx?p=t%3ARAG%7Cn%3A5762%7Co%3A9%7Ca%3A2025%7Cf%3A24%2F09%2F2025) y la [RG 5764, arts. 7 y 9](https://biblioteca.arca.gob.ar/search/query/norma.aspx?p=t%3ARAG%7Cn%3A5764%7Co%3A9%7Ca%3A2025%7Cf%3A24%2F09%2F2025) regulan la transición. Los formularios M ya impresos según la RG 100 tienen un plazo propio de validez. Revisá su autorización de impresión (CAI). Desde el 01/07/2026, la [RG 5830](https://biblioteca.arca.gob.ar/search/query/norma.aspx?p=t%3ARAG%7Cn%3A5830%7Co%3A9%7Ca%3A2026%7Cf%3A25%2F02%2F2026) exceptúa del **Título I** de la RG 5762 a las entidades financieras y aseguradoras que especifica. Verificá el alcance antes de aplicar la regla general.

## Antes de emitir

1. Confirmá la habilitación del emisor, la condición de IVA del receptor y el [punto de venta](enrollment.es.md). Revisá los datos obligatorios y su ubicación en la [RG 1415, art. 18 y Anexo II](https://www.argentina.gob.ar/normativa/nacional/resoluci%C3%B3n-1415-2003-81316/actualizacion). Para cada A especial, ubicá la leyenda exacta junto a la letra A en la parte superior de la representación gráfica. Consultá la [leyenda adicional de ARCA](https://www.arca.gob.ar/facturacion/regimen-general/comprobantes.asp) cuando un responsable inscripto le factura a un monotributista.
2. Contrastá la [regla 10007 de WSFEv1 v4.8](https://www.arca.gob.ar/ws/documentacion/manuales/manual-desarrollador-ARCA-COMPG.pdf#page=40) con el [catálogo](https://www.arca.gob.ar/ws/documentacion/manuales/manual-desarrollador-ARCA-COMPG.pdf#page=102) mediante `FeParamGetTiposCbte {}`. Revisá errores, eventos, `id`, `desc`, `fch_desde` y `fch_hasta` si existe. Frená ante discrepancias. La presencia en el catálogo por sí sola no acredita la habilitación. Para una nota nueva revisá la [regla 10040 sobre comprobantes asociados](https://www.arca.gob.ar/ws/documentacion/manuales/manual-desarrollador-ARCA-COMPG.pdf#page=47).
3. El [flujo común de `Voucher`](../crates/arca-rs-invoicing/README.es.md) cubre facturas y notas A/B/C. Quedan fuera la selección de leyendas, las M históricas, los tipos 051–054 y las liquidaciones. Para la [salida en PDF](../crates/arca-rs-pdf/README.es.md) tu aplicación aporta los datos obligatorios y verifica su ubicación.

## Separar la reimpresión

Dale al proceso de reimpresión acceso de solo lectura al archivo de aprobaciones y permiso para imprimir. Dejá afuera las credenciales, la reserva de numeración y la cola de envíos. Probá estos casos con datos ficticios.

| Entrada | Resultado esperado |
|---|---|
| Una 051 electrónica del 30/11/2025 y otra del 01/12/2025 bajo el nuevo régimen | Reproducí la primera como M y la segunda como A con la leyenda archivada. Conservá ambos números. Verificá cero reservas y cero llamadas a ARCA, incluso si falla la impresora. |
| Solo un QR, archivo incompleto o autorización incierta | Bloqueá la reimpresión. Conciliá aparte con una consulta autorizada `FeCompConsultar` para el emisor, ambiente, punto, tipo y número originales. Nunca recurras a `FeCaeSolicitar` como alternativa. |

La [matriz de pruebas](coverage.md) registra una lectura exitosa del catálogo y una consulta sintética en homologación. La emisión especial sigue sin verificar. Fuentes consultadas el **14/12/2026**. Confirmá la aplicación a tu caso con un profesional.
