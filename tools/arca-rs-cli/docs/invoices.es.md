# Facturación con `arca`

[English](invoices.md) · [Emisión directa y automatización](direct.es.md) · [PDF de ejemplo](#imprimir-un-ejemplo-con-qr) · [Monotributo](monotributo.es.md) · [Manuales de ARCA](https://www.arca.gob.ar/ws/documentacion/ws-factura-electronica.asp)

## Preparar producción

Una solicitud confirmada en `production` puede generar un comprobante fiscal real. `arca guide` muestra los pasos. Para empezar con un ensayo, podés ir al [tutorial de homologación](#tutorial-de-homologación).

Indicá en `emisor.txt` la CUIT representada, sin guiones. Reemplazá `PUNTO` por el punto habilitado para el servicio, elegí tu clase y usá un certificado de producción con permisos para ese emisor. Guardá los archivos fuera de Git. Estos comandos llegan hasta la vista previa sin solicitar una autorización.

```sh
arca init --profile Negocio --issuer-file emisor.txt --point PUNTO --class C --env production
arca --profile Negocio login --cert cert.pem --key clave.pem
arca --profile Negocio readiness
arca --profile Negocio invoice last 11
arca --profile Negocio invoice create factura.json
```

Agregá `--encrypted` a `login` para una clave cifrada. Prepará `factura.json` con [los datos de la operación](#solicitud-json). Los ejemplos de esta guía contienen datos ficticios para el simulador. Quien usa `invoice new` puede indicar la razón social con `--issuer-name`. Si se omite, se usa la razón social configurada para impresión o, en su ausencia, el alias del perfil.

**Antes de emitir**, revisá el perfil, la CUIT, el punto, la fecha, la numeración, el receptor, la descripción y los importes. Verificá que el tipo y régimen correspondan a tu operación. Si decidís emitir, reemplazá `ID` y `TOKEN` por `id` y `confirmation` de esa vista previa.

```sh
arca --profile Negocio invoice create factura.json --submit --confirm ID --approve TOKEN
```

La confirmación vincula el perfil y el contenido de la solicitud. Si cambia alguno, repetí la vista previa. Es un control de revisión local. La autorización la otorga ARCA. Podés agregar `--pdf factura.pdf` al final para guardar también el PDF. Usá una ruta nueva. Si falla la impresión después de emitirse el comprobante, recuperá el PDF con `invoice pdf` sin repetir el envío.

Si tu aplicación ya revisó y autorizó la venta, el comando
`arca --json --profile Negocio invoice create venta.json --issue production --pdf venta.pdf`
puede emitir una factura **real** en una sola invocación. Requiere perfil y ambiente explícitos.
Antes de habilitarlo, leé la [guía de emisión directa](direct.es.md) con lotes, manejo de contraseñas,
códigos de salida y recuperación del PDF.

## Tutorial de homologación

Con otro certificado y un punto de prueba, creá un perfil separado. Prepará un archivo de ensayo con la fecha y el número de esa serie. La última línea pide autorización en el ambiente de prueba. Sustituí `ID` por el que devolvió la vista previa.

```sh
arca init --profile Pruebas --issuer-file emisor.txt --point PUNTO --class C --env homologation
arca --profile Pruebas login --cert prueba.pem --key clave-prueba.pem
arca --profile Pruebas readiness
arca --profile Pruebas invoice last 11
arca --profile Pruebas invoice create prueba.json
arca --profile Pruebas invoice create prueba.json --submit --confirm ID
```

Para pasar a producción, `arca --profile Pruebas promote --profile Negocio --point PUNTO` crea un perfil nuevo con el emisor y la clase. Elegí el punto de producción. Vinculá el certificado correspondiente y continuá desde `login`. Cada ambiente conserva su propio historial, sus credenciales y sus autorizaciones.

## Imprimir un ejemplo con QR

Probá la impresora o el lector con `invoice sample` antes de configurar un perfil. Elegí una ruta nueva para cada PDF. El tamaño predeterminado es A4. Las otras opciones son rollos térmicos de 80 y 58 mm.

```sh
arca invoice sample --output sample-a4.pdf
arca invoice sample --paper 80 --output sample-80.pdf
arca invoice sample --paper 58 --output sample-58.pdf
```

Cada archivo muestra la misma factura A ficticia. Los tres productos suman USD 10.000,00 netos. Con el 21 % de IVA, el total es USD 12.100,00. El QR y el CAE corresponden al [ejemplo publicado por ARCA](https://arca.gob.ar/fe/qr/documentos/30000000007_001_00010_00000094.pdf). Cada página lleva las leyendas **EJEMPLO** y **SIN VALIDEZ FISCAL**.

El comando funciona sin conexión y usa datos fijos. Solo acepta el tamaño de papel y la ruta de salida. La generación del PDF deja intactos los perfiles y la numeración. No hay envíos a ARCA. Para editar los datos, usá `invoice example` como se muestra en la sección siguiente.

## Práctica local sin red

En una carpeta vacía y con el perfil de demostración recién creado, ejecutá los siguientes comandos. El ejemplo genera la fecha local de Argentina y datos ficticios.

```sh
arca init --demo
arca invoice example C > factura.json
arca invoice create factura.json
arca invoice create factura.json --confirm
arca invoice get 0001-00000001
arca invoice pdf 0001-00000001 --paper a4 --output factura.pdf
```

La primera llamada a `create` valida. La segunda guarda una simulación. El borrador impreso no lleva CAE ni QR. También se admite papel `58` y `80` en milímetros. Si ya usaste el perfil, consultá `arca invoice last 11` y elegí un número libre que siga la serie. Usá el ID que devuelve el comando. El formato habitual es `PUNTO-NÚMERO`. Para otro tipo, `TIPO-PUNTO-NÚMERO`.

## Clientes e historial

Probá estos ejemplos en el perfil de demostración. La agenda pertenece al perfil activo. Usá datos ficticios en la terminal porque el historial del shell puede guardar los argumentos.

```sh
arca contacts add Norte 20000000001 5 --document-type 86 --name "Cliente Norte" --payment-terms "A 30 días" --note "Entrega en sucursal"
arca fc --template Muestra --customer Norte --payment-terms "Contado"
arca contacts update Norte 20000000001 5 --clear-note
arca contacts history Norte
```

- `--document-type` admite CUIT (80), CUIL (86), CDI (87), DNI (96) o consumidor sin identificar (99, número 0). Salvo CUIT, usá IVA 5. Al crear un cliente sin indicar el tipo, la CLI interpreta once dígitos como CUIT, cero como 99 y los demás números válidos como DNI. Para CUIL o CDI indicá el tipo. Al editar se conserva el tipo guardado.
- `invoice new --customer ALIAS` y sus atajos toman el domicilio, la condición de venta y la nota de la ficha. Los valores de la venta tienen prioridad sobre los del cliente y estos sobre los del perfil. `contacts update` conserva los campos opcionales omitidos. Usá `--clear-payment-terms` o `--clear-note` para volver a los del perfil. El correo queda en la agenda.
- `contacts from-invoice ALIAS ID` crea una ficha desde una simulación guardada o una autorización verificable. Copia la identidad y el domicilio disponible, sin trasladar notas ni condiciones de esa venta. El historial usa el tipo y número exactos, por eso distingue una CUIT de un CUIL con los mismos dígitos. El tipo 99 queda fuera de la importación y del historial. `omitted` cuenta coincidencias sin confirmación verificable.

Para clientes del exterior, usá el código de destino WSFEX y el ID impositivo tal como figura en el comprobante. La agenda usa ambos datos para identificar al cliente y consultar su historial.

```sh
arca contacts add-export Delta 212 001-DEMO --name "Estudio Delta" --address "Plaza de prueba 7"
arca invoice example E > entrada-e.json
arca invoice apply-customer Delta entrada-e.json --save-draft borrador-e.json
arca invoice create borrador-e.json
```

`contacts update-export` requiere los mismos argumentos que `add-export`. `apply-customer` acepta solo una factura E nueva (19) sin referencias. Completa `customer_name`, `export.destination`, `export.customer_id` y `export.address`. Conserva las condiciones de pago de la operación. Si falta el bloque de impresión se aplican las preferencias habituales. Valida sin conexión y guarda en un archivo nuevo, sin enviar ni reservar número. Antes de emitir, revisá el destino, los permisos si corresponden, el pago, la numeración y `export.id` en la [guía de exportación](#fce-y-exportación).

## Datos de impresión

Para preparar la próxima venta sin emitir, seguí en el perfil de práctica y usá archivos nuevos. El siguiente ejemplo guarda las preferencias del emisor, crea un borrador y genera una vista previa en 80 mm.

```sh
arca profiles print example > impresion.json
arca profiles print set impresion.json
arca --json profiles print show
arca invoice new --template Muestra --customer "Cliente de prueba" --save-draft pedido.json
arca invoice create pedido.json --preview-pdf vista.pdf --paper 80
```

- `profiles print set ARCHIVO` reemplaza la configuración del perfil. También acepta `profiles print set -` por entrada estándar. El JSON admite hasta 8 KiB. Usá `issuer_name` para la razón social, `paper` para el papel (`"a4"` por defecto, `"58"` o `"80"`) y `details` para los campos de impresión del ejemplo de abajo, salvo `customer_address`. El domicilio del receptor va en la agenda o en la operación.
- `profiles print show` muestra los datos vigentes. `profiles print clear --confirm` borra las preferencias para futuros borradores. En la consola, `G` y luego `P` edita el perfil activo. `invoice new` y sus atajos permiten ajustar `--customer-address`, `--payment-terms` y `--note` para una venta.
- Al final de `invoice new`, un atajo o `invoice create` elegí **una sola salida**. `--save-draft ARCHIVO` guarda solo la solicitud JSON para abrirla con `invoice create`. Revisá el perfil y el emisor al volver a abrirla. `--preview-pdf ARCHIVO` genera un borrador sin CAE ni QR. Podés agregar `--paper a4`, `--paper 58` o `--paper 80` después de la ruta del PDF. Ambas salidas funcionan sin conexión, incluso en un perfil de producción. En `invoice new` fuera de sandbox, indicá el número de la serie con `--number` antes de elegir la salida. No admiten opciones de confirmación, no reservan un número ni modifican el historial. La vista previa en consola permite guardar con `J` o `P`.
- En perfiles A y B podés elegir la clase en cada factura o recibo. Las notas y repeticiones conservan la clase del original.
- En el detalle de una factura o recibo compatible, `R` prepara una venta nueva con hasta 100 conceptos. En MiPyME, volvé a ingresar la CBU y confirmá las declaraciones. Revisá la fecha, numeración y condiciones actuales. Para otra copia del mismo comprobante, usá `P` en el detalle o `invoice pdf ID --output copia.pdf`. La reimpresión toma los datos guardados con la operación aunque después cambies la agenda o el emisor. El papel se puede volver a elegir.

### Cómo leer el PDF

Revisá el emisor, el receptor, la clase y el número de comprobante, la fecha y la condición de venta. El PDF usa el formato numérico argentino. Un importe de `12100.00` en el JSON se imprime como `12.100,00`. Los códigos `PES` y `DOL` se muestran como ARS y USD. Los comprobantes en moneda extranjera también indican el tipo de cambio.

- En A y B, los precios y subtotales por renglón son netos. El desglose usa los mismos importes de IVA por alícuota que la solicitud de WSFE. Los importes exentos y no gravados aparecen por separado cuando corresponden. En los comprobantes B a consumidor final también figura el IVA contenido en el total.
- En C y E no se discrimina el IVA. En E figuran el domicilio de destino, las condiciones de pago y los datos de exportación de la operación.
- En los comprobantes autorizados, la última página muestra el QR, el CAE y su fecha de vencimiento. Las vistas previas y las simulaciones del sandbox son borradores sin CAE ni QR. Para recuperar un comprobante autorizado, seguí los [pasos de reimpresión](#consultas-conciliación-y-pdf).

## Solicitud JSON

Se rechazan campos desconocidos. Usá números enteros JSON para códigos, cantidades, documentos y numeración. Las fechas son cadenas `AAAAMMDD`. Los importes son cadenas decimales exactas con punto y hasta dos decimales. Evitá guardar datos en el historial de la terminal. Podés leer la entrada con `arca invoice create -`. Con clave cifrada, usá un archivo JSON y pasá la contraseña por stdin, o enviá [ambos por una tubería](direct.es.md#clave-cifrada-y-json-por-la-misma-tubería) con `- --passphrase-line` al emitir.

Consultá los 24 códigos disponibles sin credenciales. Cada ejemplo escribe JSON ficticio en stdout. Reemplazá los datos y verificá la habilitación del emisor antes de cualquier envío remoto.

```sh
arca --json invoice types
arca invoice example 1       # Factura A
arca invoice example 7       # Nota de débito B
arca invoice example 13      # Nota de crédito C
arca invoice example 15      # Recibo C
arca invoice example 19      # Factura de exportación E
arca invoice example 21      # Nota de crédito de exportación E
arca invoice example 201     # Factura de crédito MiPyME A
arca invoice example 208     # Nota de crédito MiPyME B
arca invoice example batch   # Dos facturas C consecutivas
```

Ejemplo de la estructura de una factura B.

```json
{
  "voucher_type": 6,
  "point_of_sale": 1,
  "number": 1,
  "issue_date": "20261214",
  "issuer_name": "Taller Demo",
  "customer_name": "Cliente de prueba",
  "document_type": 96,
  "document_number": 12345678,
  "vat_status": 5,
  "concept": 1,
  "print": {
    "issuer_address": "Calle de prueba 123",
    "issuer_vat": "Responsable inscripto",
    "gross_income": "Ejemplo-42",
    "activity_start": "20240101",
    "customer_address": "Local de prueba 4",
    "payment_terms": "Transferencia",
    "note": "Retiro en el local"
  },
  "lines": [
    {"description": "Artículo de muestra", "quantity": 2, "unit_price": "100.00", "vat": "21"}
  ]
}
```

El ejemplo B da 200,00 netos, 42,00 de IVA y 242,00 pesos en total. El emisor se toma del perfil. El nombre impreso lo aporta el archivo. El punto debe coincidir con el perfil y estar entre 1 y 99.998. Los números van de 1 a 99.999.999 por serie.

Usá `print` para los datos de impresión local. Tanto el objeto como cada campo son opcionales. Si omitís el objeto y `issuer_name` coincide exactamente con la razón social configurada, la CLI copia `details` del perfil. Si incluís `print`, el objeto reemplaza todas las preferencias. Usá `"print": {}` para omitirlas. Al volver a abrir un archivo que no incluya `print`, revisá los valores heredados. En el flujo con revisión, los cambios de impresión requieren una nueva confirmación de producción. Por sí solos no corrigen un rechazo fiscal.

| Campo de `print` | Límite en bytes UTF-8 o formato |
| --- | --- |
| `issuer_address`, `customer_address`, `note` | 200 cada uno |
| `issuer_vat`, `payment_terms` | 120 cada uno |
| `gross_income` | 64 para el texto de Ingresos Brutos |
| `activity_start` | `AAAAMMDD`, hasta la fecha de emisión inclusive |

En comprobantes E usá solo `export.address` y `export.payment` para el domicilio del cliente y el pago. La CLI omite la condición de venta del perfil en este caso. Guardá las preferencias, la agenda, los JSON, los PDF y sus respaldos fuera de Git en un directorio privado. Los archivos contienen datos en claro.

### Tipos de comprobante nacionales

| Clase | Factura | Débito | Crédito | Recibo | FCE |
| --- | --- | --- | --- | --- | --- |
| A | 1 | 2 | 3 | 4 | 201 |
| B | 6 | 7 | 8 | 9 | 206 |
| C | 11 | 12 | 13 | 15 | 211 |

- Cada línea lleva `description`, `unit_price` positivo y `vat`. La cantidad `quantity` es un entero positivo y vale 1 si se omite. A y B toman precios **netos**, con IVA agrupado por alícuota. Usá en `vat` los textos `0`, `2.5`, `5`, `10.5`, `21`, `27`, `exempt` o `non_taxable`. Para C usá `class_c`. El cero gravado, el exento y el no gravado son distintos.
- Las operaciones nacionales usan pesos por defecto. WSFE recibe totales. Las descripciones quedan en el archivo local y en el PDF. La CLI limita cada solicitud a 256 líneas y 32 originales. Los textos impresos admiten caracteres imprimibles ASCII y Latin-1. Usá hasta 120 bytes UTF-8 en `issuer_name` y 200 en `customer_name` y `description`.
- A requiere CUIT, tipo 80, y condición de IVA 1, 6, 13 o 16. B admite 4, 5, 7, 8, 9, 10 o 15. C usa las condiciones compatibles del SDK. Para consumidor final, condición 5, se aceptan DNI 96, CUIT 80, CUIL 86 o CDI 87. La CLI admite 99 con número 0 en la [factura C de productos](#consumidor-final-sin-identificar). Los demás contribuyentes deben identificarse con CUIT. La CLI no decide el encuadre fiscal ni habilita regímenes especiales.
- `concept` vale 1 para productos por defecto. En servicios (2) y mixtos (3), agregá `"service": {"start":"20261201","end":"20261214","due":"20261230"}`. La fecha de pago no puede preceder a la emisión. Omití `service` en productos.
- Una nota común requiere **una** forma de asociación. Usá `"originals":[{"voucher_type":6,"point_of_sale":1,"number":1,"issue_date":"20261214"}]` para una factura B o `"period":{"start":"20261201","end":"20261214"}` para un período. Los originales deben ser facturas o notas de la misma clase, sin duplicados. Antes de enviar se leen los originales y se comprueban número, fecha, autorización, moneda y receptor. Verificá el saldo disponible por separado.
- El recibo usa los importes de su clase. Antes de enviar se exige un código vigente en el catálogo de WSFE. Algunas combinaciones pueden estar ausentes o quedar rechazadas por el servicio.

## Consumidor final sin identificar

En producción, la CLI admite este caso únicamente para **factura C de productos en pesos**. Usá `document_type: 99`, `document_number: 0`, `vat_status: 5`, `concept: 1` y `vat: "class_c"`. Si verificaste que no corresponde identificar al comprador, agregá `"identification_not_required": true` o usá `--identification-not-required` con `invoice new`.

La excepción implementada cubre fechas desde el 1 de julio de 2026 y operaciones completas **menores a $10.000.000**. La [RG 5866/2026, arts. 1 f y 4](https://www.boletinoficial.gob.ar/detalleAviso/primera/343656/20260629) exige CUIT si el comprador la solicita para deducir el gasto en Ganancias, cualquiera sea el importe. Verificá también cualquier exigencia particular de la actividad y las reglas vigentes. La CLI comprueba el total de las líneas y la fecha. La declaración del operador cubre las condiciones que el programa no puede conocer. En sandbox y homologación podés practicar con 99/0 sin la declaración.

## Moneda extranjera en WSFE

`arca invoice example B-foreign` genera una factura B con este bloque en la raíz de la solicitud.

Para cargarlo con el teclado, usá `F` y elegí un receptor identificado. Indicá la moneda en el formulario del receptor y avanzá con `F5`. El paso de cotización acepta coma o punto decimal. Cargá los cierres adicionales como fechas `AAAAMMDD` separadas por comas. Al repetir o asociar un comprobante, la consola conserva la moneda, pide la cotización y vuelve a solicitar la revisión del calendario.

```json
{
  "foreign": {
    "currency": "DOL",
    "rate": "1000.123456",
    "same_currency": true,
    "closures": []
  }
}
```

- Usá el código WSFE y una cotización positiva en pesos con hasta cuatro enteros y seis decimales. Expresá los precios e importes en la moneda del comprobante.
- `same_currency` indica si el pago se hará en la misma moneda extranjera. Indicá en `closures` todas las fechas de cierre cambiario adicionales en formato `AAAAMMDD`. El SDK ya considera los fines de semana. Revisá el calendario antes de usar una lista vacía.
- La CLI comprueba el catálogo y la cotización del día hábil anterior a la menor fecha entre emisión y envío. Aplica la coincidencia exacta en ambas modalidades como alcance de esta herramienta. Si el precio pactado usa otra cotización, este flujo no corresponde. Consultá la [regla 10038 de WSFE](https://www.arca.gob.ar/fe/ayuda/documentos/wsfev1-RG-4291.pdf).
- Se admiten facturas, recibos y notas A/B/C ordinarios con receptor identificado. Los originales asociados deben coincidir en moneda. Las FCE y el consumidor sin identificar siguen en pesos. Para E usá `export.currency` y `export.rate`.

## FCE y exportación

`arca invoice example FCE` genera una factura de crédito electrónica MiPyME de demostración. Para A, B o C se requiere CUIT del comprador, condición 1, 4 o 6 compatible con la clase y el bloque siguiente.

```json
{
  "credit": {
    "due": "20261231",
    "cbu": "0000001700000000000017",
    "channel": "ADC",
    "owner_verified": true,
    "no_delivery_notes": true
  }
}
```

La CBU del ejemplo es ficticia. Los dos indicadores son declaraciones del operador. Antes de enviar verificá la titularidad, la inscripción de la cuenta, la habilitación MiPyME y que la operación no requiera remitos. El motor comprueba los dígitos de control, el vencimiento y el canal `ADC` o `SCA`. Consulta la obligación para el comprador y la fecha en `wsfecred` y compara el total con el umbral devuelto antes de solicitar CAE en `wsfe`. Se requieren ambos permisos. El alta de facturas queda separada de la gestión de la cuenta corriente.

`arca invoice example E` genera una factura E, código 19, de servicios. Indicá `concept` 2 sin bloque `service`, los tres campos locales del receptor en cero, `vat` igual a `export` y agregá el bloque siguiente.

```json
{
  "export": {
    "id": 1,
    "destination": 212,
    "language": 1,
    "customer_id": "FICTICIO",
    "address": "Domicilio de prueba",
    "payment": "Transferencia",
    "payment_date": "20261231",
    "currency": "DOL",
    "rate": "1000.00",
    "unit": 7
  }
}
```

Usá el identificador tributario extranjero del cliente, el país, idioma, moneda y unidad según WSFEX. Se declara la cotización exacta en pesos, con hasta 4 enteros y 6 decimales. Al enviar se comprueban tipo de exportación, moneda, unidad, idioma, destinos e Incoterm cuando corresponda. El identificador de solicitud `export.id` debe seguir al último de WSFEX, independientemente del número de factura. Con un perfil conectado, `arca invoice last 19` devuelve el número de la serie y `last_export_id`. La CLI verifica ambos antes de enviar. Verificá el punto de exportación, la habilitación como exportador y la cotización aplicable por separado. No se incluyen campos sectoriales.

### Bienes, servicios y otros conceptos E

Usá el mismo código en `concept` y `export.export_type`. Si omitís `export_type`, el valor predeterminado es 2 para conservar las solicitudes previas. Estos códigos corresponden a [WSFEX](https://www.arca.gob.ar/ws/documentacion/manuales/WSFEX-Manualparaeldesarrollador_V3.1.1_ARCA.pdf).

| Ejemplo | Código | Fecha de pago en factura | Despacho e Incoterm |
| --- | --- | --- | --- |
| `arca invoice example E-goods` | 1 bienes | Opcional | `permits` e `incoterms` obligatorios |
| `arca invoice example E` | 2 servicios | Obligatoria | Omití `permits` |
| `arca invoice example E-other` | 4 otros | Obligatoria | Omití `permits` |

En una factura de bienes, usá `"permits": []` si todavía no disponés de despacho. Cuando ya exista, indicá cada permiso y su destino dentro de `export`. Este fragmento contiene un identificador ficticio.

```json
{
  "export_type": 1,
  "incoterms": "FOB",
  "incoterms_description": "Puerto de prueba",
  "permits": [{"id":"12345ABCD123456E","destination":212}]
}
```

Indicá tres letras mayúsculas para el Incoterm. El detalle es opcional y admite hasta 20 bytes. La CLI admite hasta 32 permisos por solicitud. Comprueba los destinos contra el catálogo y consulta cada par con `FEXCheckPermiso` antes de enviar. Si falta confirmación de alguno, se detiene. La conciliación también compara permisos y condiciones de venta.

## Notas sobre facturas E y MiPyME

Generá un JSON completo con `arca invoice example 21` o `arca invoice example 203`. Cambiá el número de tipo en el comando para probar las demás variantes. Cada nota lleva su propio número de serie y **una sola factura original** en `originals`. No se admite un período como sustituto. El borrador y el simulador comprueban la estructura localmente. El original se verifica en el ambiente del perfil al enviar.

| Factura original | Débito | Crédito | Condiciones |
| --- | --- | --- | --- |
| E 19 | 20 | 21 | Bienes, servicios u otros con identificación extranjera |
| FCE A 201 | 202 | 203 | Productos en pesos |
| FCE B 206 | 207 | 208 | Productos en pesos |
| FCE C 211 | 212 | 213 | Productos en pesos |

**Notas E.** Conservá el tipo de exportación de la factura original. Omití `export.permits` y `export.payment_date`, mantené `export.payment` y elegí el siguiente `export.id` según `arca invoice last 20` o `arca invoice last 21`. El identificador WSFEX es compartido entre series. Agregá la referencia de la factura E, por ejemplo `"originals":[{"voucher_type":19,"point_of_sale":1,"number":1,"issue_date":"20261214"}]`. Antes de enviar o conciliar se consulta el original por `FEXGetCMP` y se comprueban autorización, fecha, país, identidad tributaria, moneda y cotización de los servicios. La conciliación verifica además la asociación y los ítems de la nota. El saldo disponible y la procedencia del ajuste requieren revisión independiente.

**Notas MiPyME.** Indicá `concept` 1 y el mismo comprador identificado por CUIT. Reemplazá `credit` por los campos de este fragmento para una nota sobre una FCE A. No incluyas datos bancarios.

```json
{
  "originals": [
    {"voucher_type": 201, "point_of_sale": 1, "number": 1, "issue_date": "20261214"}
  ],
  "credit_note": {"annulment": false}
}
```

La CLI consulta la autorización original en WSFE y la cuenta en WSFEcred. Ambas deben coincidir en tipo, numeración, comprador, CAE e importe. El SDK admite el primer ajuste sobre una cuenta modificable dentro de la ventana de aceptación y limita el crédito al importe de la factura. `annulment` en `true` exige una nota de crédito por el importe total de una FCE rechazada en el registro. Esa factura ya tiene un CAE. El rechazo de una solicitud de CAE se trata por separado con `--correct-rejected`. Las notas de servicios MiPyME, los ajustes sucesivos y los cambios de estado de cuenta quedan fuera de este flujo. La conciliación consulta el detalle WSFE de la nota y contrasta también la opción de anulación.

## Consultas con y sin conexión

`invoice lookup ID` muestra un resumen. `invoice recent [TIPO [LÍMITE]]` devuelve los últimos de la serie, del más reciente al más antiguo. Si omitís los parámetros, usa la clase del perfil y hasta cinco comprobantes. Podés pedir entre 1 y 50.

Este ejemplo requiere un perfil de homologación vinculado. En `lookup` usá el tipo, punto y número de una fila de la primera consulta. Si no hay comprobantes, omití el último comando. Si la clave está cifrada, pasá la contraseña por entrada estándar para la consulta en línea.

```sh
arca --json --profile Pruebas invoice recent 11 5 --refresh
arca --json --profile Pruebas invoice recent 11 5 --offline
arca --json --profile Pruebas invoice lookup 011-0001-00000001 --offline
```

| Modo | `lookup` | `recent` |
| --- | --- | --- |
| Predeterminado | Usa el resumen vigente si está guardado. Si falta, consulta ARCA. | Lee el último número en ARCA y consulta solo los resúmenes faltantes o vencidos. |
| `--refresh` | Actualiza el resumen desde ARCA. | Consulta la numeración y todos los resúmenes solicitados en ARCA. |
| `--offline` | Lee solo la caché sin abrir claves ni conectarse. | Requiere el último número de una consulta `recent` anterior y todas las filas solicitadas en caché. |

Elegí como máximo una opción al final. Si falta evidencia en modo local, la CLI devuelve un error. Si falla una lectura remota, no devuelve una lista parcial ni la sustituye con datos anteriores. En sandbox ambos comandos usan siempre el historial de simulaciones.

Cada lectura vence **24 horas después de la consulta original**. Leer la caché no renueva el plazo. Los datos vencidos pueden permanecer en disco. En `--json` revisá `source` y `queried_at` en cada fila. En `recent` los campos generales se refieren a la numeración. `cached_count` y `fetched_count` indican cuántas filas se reutilizaron y cuántas se leyeron en línea. `cache_saved: false` indica que la respuesta llegó pero no se pudo guardar.

`ARCA_HOME/queries/` conserva hasta 200 resúmenes y 256 KiB por perfil, separados por ambiente, emisor, punto, clase y alias. Guarda en claro servicio, tipo, punto, número, fecha, total, moneda, estado y marcas de tiempo, sin nombres, documentos del receptor ni CAE. No forma parte de `arca backup`. La caché no autoriza una emisión, define el siguiente número ni resuelve un envío incierto.

## Consultas, conciliación y PDF

- `invoice last TIPO` consulta el último autorizado. **No reserva el siguiente número**. Si se agotó la serie, `next` vale `null`. Coordiná cualquier otro sistema emisor que use esa serie.
- `invoice get ID` e `invoice list` leen el historial del perfil. Si necesitás una [consulta actualizada](#consultas-con-y-sin-conexión), usá `invoice lookup ID --refresh`. Para resolver un envío incierto usá `invoice reconcile ID`.
- `invoice batch ARCHIVO` valida un arreglo JSON de 1 a 100 solicitudes consecutivas por tipo. En sandbox se guarda con `--confirm`. Para el flujo con revisión en producción, verificá todas las filas y usá `invoice batch ARCHIVO --submit --confirm ID --approve TOKEN` con la identificación y confirmación del lote. En homologación omití `--approve TOKEN`. Los identificadores de WSFEX deben ser consecutivos aunque cambie el tipo E. El envío es secuencial, con un registro por comprobante. Si se interrumpe, los anteriores conservan sus autorizaciones. Verificá cada resultado y conciliá cualquier pendiente antes de continuar. Para [automatización autorizada](direct.es.md#lotes-y-recuperación), usá `--profile` y `--issue AMBIENTE` explícitos en lugar de los argumentos de revisión.

Antes del envío se verifican el siguiente número y la fecha del anterior, si existe. Una lectura fallida bloquea el envío. La CLI registra el intento pendiente antes de pedir autorización. Cada intento se envía como máximo una vez.

| Estado | Qué hacer |
| --- | --- |
| `approved` o `observed` | Conservá la autorización. Revisá los códigos de observación. |
| `rejected` | Revisá el rechazo explícito antes de corregirlo. |
| `pending` o `conflict` | Ejecutá `arca --profile Negocio invoice reconcile ID` en el perfil original. Conservá el registro y evitá reenviar. |

La conciliación solo consulta y compara los datos fiscales. Una respuesta vacía no demuestra rechazo. La serie queda bloqueada mientras haya un pendiente o conflicto. Para E el bloqueo incluye todos los puntos del mismo emisor en ese ambiente y espacio de trabajo.

Generá una copia con `arca --profile Negocio invoice pdf ID --paper a4 --output factura.pdf`. También hay rollos de 58 y 80 mm. En tus operaciones, solo una aprobación vinculada al ambiente, emisor y solicitud habilita el CAE y el [QR de ARCA](https://www.arca.gob.ar/fe/qr/documentos/QRespecificaciones.pdf). En homologación aparecen leyendas de prueba. El QR no identifica el ambiente. La suma de verificación local detecta mezclas accidentales, pero no prueba autenticidad. Protegé el directorio privado, los PDF y las copias de respaldo.

La representación de producción incluye los datos disponibles del comprobante. Antes de entregarla, verificá los [requisitos de impresión](https://www.arca.gob.ar/fe/emision-autorizacion/datos-comprobantes.asp) de tu régimen, incluidos domicilios, inscripciones y leyendas aplicables. Esta plantilla no valida la integridad legal del formato.

## Cómo corregir un rechazo

Revisá `invoice get ID` y verificá con `invoice last TIPO` que el número siga disponible. Corregí el archivo y revisá `invoice create corregido.json`. Para pedir autorización con la misma identificación, usá la confirmación de la nueva vista previa.

- Producción usa `invoice create corregido.json --correct-rejected --submit --confirm ID --approve TOKEN`.
- Homologación usa `invoice create corregido.json --correct-rejected --submit --confirm ID`.

La corrección requiere datos fiscales distintos de los intentos rechazados. En WSFE cambiar un texto de impresión, agregar ceros decimales o dividir una línea conservando los mismos totales por tratamiento de IVA no habilita un nuevo envío. Antes de solicitar la autorización se guarda el rechazo anterior y se deja pendiente la nueva solicitud en una única actualización del historial. `arca invoice get ID` muestra los códigos anteriores y el momento de archivo en `rejected_attempts`. Esta opción no permite corregir comprobantes aprobados, observados, pendientes ni en conflicto.
