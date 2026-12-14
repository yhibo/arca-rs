# Facturación con `arca`

[English](invoices.md) · [Monotributo](monotributo.es.md) · [Manuales de ARCA](https://www.arca.gob.ar/ws/documentacion/ws-factura-electronica.asp)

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

Agregá `--encrypted` a `login` para una clave cifrada. Prepará `factura.json` con [los datos de la operación](#solicitud-json). Los ejemplos de esta guía contienen datos ficticios para el simulador. Quien usa `invoice new` puede indicar la razón social con `--issuer-name`. Si se omite, se imprime el nombre del perfil.

**Antes de emitir**, revisá el perfil, la CUIT, el punto, la fecha, la numeración, el receptor, la descripción y los importes. Verificá que el tipo y régimen correspondan a tu operación. Si decidís emitir, reemplazá `ID` y `TOKEN` por `id` y `confirmation` de esa vista previa.

```sh
arca --profile Negocio invoice create factura.json --submit --confirm ID --approve TOKEN
```

La confirmación vincula el perfil y el contenido de la solicitud. Si cambia alguno, repetí la vista previa. Es un control de revisión local. La autorización la otorga ARCA. Podés agregar `--pdf factura.pdf` al final para guardar también el PDF. Usá una ruta nueva. Si falla la impresión después de emitirse el comprobante, recuperá el PDF con `invoice pdf` sin repetir el envío.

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

## Solicitud JSON

Se rechazan campos desconocidos. Usá números enteros JSON para códigos, cantidades, documentos y numeración. Las fechas son cadenas `AAAAMMDD`. Los importes son cadenas decimales exactas con punto y hasta dos decimales. Evitá guardar datos en el historial de la terminal. Podés leer la entrada con `arca invoice create -`. Al enviar con una clave cifrada, usá un archivo JSON porque la contraseña requiere la entrada estándar.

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
  "lines": [
    {"description": "Artículo de muestra", "quantity": 2, "unit_price": "100.00", "vat": "21"}
  ]
}
```

El ejemplo B da 200,00 netos, 42,00 de IVA y 242,00 pesos en total. El emisor se toma del perfil. El nombre impreso lo aporta el archivo. El punto debe coincidir con el perfil y estar entre 1 y 99.998. Los números van de 1 a 99.999.999 por serie.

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

## Consultas, conciliación y PDF

- `invoice last TIPO` consulta el último autorizado. **No reserva el siguiente número**. Si se agotó la serie, `next` vale `null`. Coordiná cualquier otro sistema emisor que use esa serie.
- `invoice get ID` e `invoice list` consultan el historial local. `invoice lookup ID` devuelve un resumen remoto. `invoice recent 11 5` busca los cinco últimos de la serie C, del más reciente al más antiguo. Acepta de 1 a 50. Con un perfil conectado hace una consulta del último número y otra por comprobante. En sandbox usa el historial local. Estas lecturas no resuelven un envío incierto.
- `invoice batch ARCHIVO` valida un arreglo JSON de 1 a 100 solicitudes consecutivas por tipo. En sandbox se guarda con `--confirm`. En producción, revisá todas las filas y usá `invoice batch ARCHIVO --submit --confirm ID --approve TOKEN` con la identificación y confirmación del lote. En homologación omití `--approve TOKEN`. Los identificadores de WSFEX deben ser consecutivos aunque cambie el tipo E. El envío es secuencial, con un registro por comprobante. Si se interrumpe, los anteriores conservan sus autorizaciones. Verificá cada resultado y conciliá cualquier pendiente antes de continuar.

Antes del envío se verifican el siguiente número y la fecha del anterior, si existe. Una lectura fallida bloquea el envío. La CLI registra el intento pendiente antes de pedir autorización. Cada intento se envía como máximo una vez.

| Estado | Qué hacer |
| --- | --- |
| `approved` o `observed` | Conservá la autorización. Revisá los códigos de observación. |
| `rejected` | Revisá el rechazo explícito antes de corregirlo. |
| `pending` o `conflict` | Ejecutá `arca --profile Negocio invoice reconcile ID` en el perfil original. Conservá el registro y evitá reenviar. |

La conciliación solo consulta y compara los datos fiscales. Una respuesta vacía no demuestra rechazo. La serie queda bloqueada mientras haya un pendiente o conflicto. Para E el bloqueo incluye todos los puntos del mismo emisor en ese ambiente y espacio de trabajo.

Generá una copia con `arca --profile Negocio invoice pdf ID --paper a4 --output factura.pdf`. También hay rollos de 58 y 80 mm. Solo una aprobación vinculada al ambiente, emisor y solicitud habilita el CAE y el [QR de ARCA](https://www.arca.gob.ar/fe/qr/documentos/QRespecificaciones.pdf). En homologación aparecen leyendas de prueba. El QR no identifica el ambiente. La suma de verificación local detecta mezclas accidentales, pero no prueba autenticidad. Protegé el directorio privado, los PDF y las copias de respaldo.

La representación de producción incluye los datos disponibles del comprobante. Antes de entregarla, verificá los [requisitos de impresión](https://www.arca.gob.ar/fe/emision-autorizacion/datos-comprobantes.asp) de tu régimen, incluidos domicilios, inscripciones y leyendas aplicables. Esta plantilla no valida la integridad legal del formato.

## Cómo corregir un rechazo

Revisá `invoice get ID` y verificá con `invoice last TIPO` que el número siga disponible. Corregí el archivo y revisá `invoice create corregido.json`. Para pedir autorización con la misma identificación, usá la confirmación de la nueva vista previa.

- Producción usa `invoice create corregido.json --correct-rejected --submit --confirm ID --approve TOKEN`.
- Homologación usa `invoice create corregido.json --correct-rejected --submit --confirm ID`.

La corrección requiere datos fiscales distintos de los intentos rechazados. En WSFE cambiar un texto de impresión, agregar ceros decimales o dividir una línea conservando los mismos totales por tratamiento de IVA no habilita un nuevo envío. Antes de solicitar la autorización se guarda el rechazo anterior y se deja pendiente la nueva solicitud en una única actualización del historial. `arca invoice get ID` muestra los códigos anteriores y el momento de archivo en `rejected_attempts`. Esta opción no permite corregir comprobantes aprobados, observados, pendientes ni en conflicto.
