# Comprobantes de prueba con `arca`

[English](invoices.md)

Usá `sandbox` para practicar sin red. El perfil `homologation` se conecta a los servicios de prueba de ARCA y puede registrar comprobantes de prueba. La CLI no emite en producción. Ninguno de sus PDF tiene validez fiscal.

## Primer comprobante local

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
- Las operaciones nacionales usan pesos. WSFE recibe totales. Las descripciones quedan en el archivo local y en el PDF. La CLI limita cada solicitud a 256 líneas y 32 originales. Los textos impresos admiten caracteres imprimibles ASCII y Latin-1. Usá hasta 120 bytes UTF-8 en `issuer_name` y 200 en `customer_name` y `description`.
- A requiere CUIT, tipo 80, y condición de IVA 1, 6, 13 o 16. B admite 4, 5, 7, 8, 9, 10 o 15. C usa las condiciones compatibles del SDK. Para consumidor final, condición 5, se aceptan DNI 96, CUIT 80, CUIL 86 o CDI 87. Solo la factura C de productos admite 99 con número 0. Los demás contribuyentes deben identificarse con CUIT. La CLI no decide el encuadre fiscal ni habilita regímenes especiales.
- `concept` vale 1 para productos por defecto. En servicios (2) y mixtos (3), agregá `"service": {"start":"20261201","end":"20261214","due":"20261230"}`. La fecha de pago no puede preceder a la emisión. Omití `service` en productos.
- Una nota común requiere **una** forma de asociación. Usá `"originals":[{"voucher_type":6,"point_of_sale":1,"number":1,"issue_date":"20261214"}]` para una factura B o `"period":{"start":"20261201","end":"20261214"}` para un período. Los originales deben ser facturas o notas de la misma clase, sin duplicados. En homologación se leen los originales y se comprueban número, fecha, autorización, moneda y receptor. Verificá el saldo disponible por separado.
- El recibo usa los importes de su clase. En homologación se exige un código vigente en el catálogo de WSFE. Algunas combinaciones pueden estar ausentes o quedar rechazadas por el servicio.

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

La CBU del ejemplo es ficticia. Los dos indicadores son declaraciones del operador. En homologación verificá antes la titularidad, la inscripción de la cuenta, la habilitación MiPyME y que la operación no requiera remitos. El motor comprueba los dígitos de control, el vencimiento y el canal `ADC` o `SCA`. Consulta la obligación para el comprador y la fecha en `wsfecred` y compara el total con el umbral devuelto antes de solicitar CAE en `wsfe`. Se requieren ambos permisos. El alta de facturas queda separada de la gestión de la cuenta corriente.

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

Usá el identificador tributario extranjero del cliente de prueba, el país, idioma, moneda y unidad según WSFEX. Se declara la cotización exacta en pesos, con hasta 4 enteros y 6 decimales. Se comprueban idioma y destino contra los catálogos al enviar. El identificador de solicitud `export.id` debe seguir al último de WSFEX, independientemente del número de factura. En homologación `arca invoice last 19` devuelve el número de la serie y `last_export_id`. La CLI verifica ambos antes de enviar. Solo admite servicios ordinarios sin permisos aduaneros ni campos sectoriales.

## Notas sobre facturas E y MiPyME

Generá un JSON completo con `arca invoice example 21` o `arca invoice example 203`. Cambiá el número de tipo en el comando para probar las demás variantes. Cada nota lleva su propio número de serie y **una sola factura original** en `originals`. No se admite un período como sustituto. El borrador y el simulador comprueban la estructura localmente. El original se verifica en homologación.

| Factura original | Débito | Crédito | Condiciones |
| --- | --- | --- | --- |
| E 19 | 20 | 21 | Servicios con identificación extranjera |
| FCE A 201 | 202 | 203 | Productos en pesos |
| FCE B 206 | 207 | 208 | Productos en pesos |
| FCE C 211 | 212 | 213 | Productos en pesos |

**Notas E.** Usá el esquema de la factura E con `concept` 2. Omití `export.payment_date`, mantené `export.payment` y elegí el siguiente `export.id` según `arca invoice last 20` o `arca invoice last 21`. El identificador WSFEX es compartido entre series. Agregá la referencia de la factura E, por ejemplo `"originals":[{"voucher_type":19,"point_of_sale":1,"number":1,"issue_date":"20261214"}]`. Antes de enviar o conciliar se consulta el original por `FEXGetCMP` y se comprueban autorización, fecha, país, identidad tributaria, moneda y cotización de los servicios. La conciliación verifica además la asociación y los ítems de la nota. El saldo disponible y la procedencia del ajuste requieren revisión independiente.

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

## Homologación y recuperación

Con un perfil de homologación autorizado, revisá `arca invoice last TIPO`, el archivo y el resultado de `arca invoice create ARCHIVO`. La consulta del último número **no lo reserva**. Una serie agotada devuelve `next` en `null`. Coordiná otros emisores que usen la misma serie. El envío explícito se solicita con `arca invoice create ARCHIVO --submit --confirm ID` usando el ID exacto mostrado. Verificá siempre el perfil, el receptor, la fecha actual y los importes. Los ejemplos de esta guía sirven para el simulador.

Antes de enviar se verifica el siguiente número y, si ya hay un comprobante, también su fecha. Una lectura fallida bloquea el envío. La CLI registra el intento pendiente antes de pedir autorización. Cada intento se ejecuta como máximo una vez. Una respuesta `approved` u `observed` habilita el PDF de homologación con el CAE y QR. Revisá las observaciones. `rejected` indica rechazo explícito.

Para `pending` o `conflict` ejecutá `arca invoice reconcile ID`. Esta operación solo consulta y compara el detalle fiscal. Una consulta vacía no demuestra rechazo. Mientras siga pendiente o en conflicto, queda bloqueada la serie. Un comprobante E sin resolver bloquea los nuevos envíos E de todos los puntos del mismo emisor y ambiente en ese espacio de trabajo. Evitá reenviar el comprobante o borrar su registro. `arca invoice lookup ID` devuelve un resumen remoto sin conciliar. `arca invoice get ID` lee el registro local. El PDF contrasta la solicitud, el emisor y la aprobación con una suma de verificación local. Esa suma detecta mezclas accidentales y no acredita autoría. Protegé el directorio privado y las copias de respaldo. Los archivos pueden incluir identificación, CBU, importes y autorizaciones de prueba.

`arca invoice batch ARCHIVO` valida un arreglo JSON de 1 a 100 solicitudes consecutivas por tipo. Solo el perfil local permite registrar el lote con `--confirm`. En homologación revisá y confirmá cada operación por separado.

## Cómo corregir un rechazo

Solo en homologación y después de un rechazo explícito, revisá el motivo con `arca invoice get ID`. Verificá con `arca invoice last TIPO` que siga disponible el número. Corregí el archivo y revisá la vista previa con `arca invoice create CORREGIDO.json`. Para solicitar otra autorización con esa misma identificación usá `arca invoice create CORREGIDO.json --correct-rejected --submit --confirm ID`. La opción también funciona al final de los campos de `invoice new`, con la misma secuencia de confirmación.

La corrección requiere datos fiscales distintos de los intentos rechazados. En WSFE cambiar un texto de impresión, agregar ceros decimales o dividir una línea conservando los mismos totales por tratamiento de IVA no habilita un nuevo envío. Antes de solicitar la autorización se guarda el rechazo anterior y se deja pendiente la nueva solicitud en una única actualización del historial. `arca invoice get ID` muestra los códigos anteriores y el momento de archivo en `rejected_attempts`. Esta opción no permite corregir comprobantes aprobados, observados, pendientes ni en conflicto.
