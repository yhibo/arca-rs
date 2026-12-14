# arca · herramientas locales

[English](README.md) | Español

Compilá con `cargo build --locked -p arca-rs-cli` y probá `target/debug/arca --help`. También podés instalarlo localmente con `cargo install --locked --path tools/arca-rs-cli`. Esta herramienta de desarrollo no envía solicitudes a ARCA.

| Comando | Entrada y salida |
|---|---|
| `arca manifest wsaa wsfev1 wscpe` | Genera la dependencia del SDK publicado con las features mínimas de Cargo. Nunca habilita producción. |
| `arca service ws_sr_padron_a5` | Busca en los 73 nombres del catálogo, incluidos cinco retirados. Indica el reemplazo para revisión sin redirección automática. El valor `null` en `named_operations` significa inventario desconocido. |
| `arca preflight homologation wsfev1 FEParamGetPtosVenta` | Muestra el protocolo, la autenticación, la audiencia de WSAA y los posibles efectos. Con `production` señala rutas deshabilitadas o pendientes de revisión. No consulta el servicio ni confirma permisos. |
| `arca relationship delegate accepted wsfev1 FEParamGetTiposMonedas` | Muestra el paso manual siguiente para una designación de producción. Ver [etapas y roles](../../docs/enrollment.es.md). |
| `arca status wsfev1 FECAESolicitar` | Muestra en JSON la evidencia de la versión en desarrollo para el método exacto. Incluye faltantes conocidos. |
| `arca qr check` | Lee un JSON o URL de QR por línea desde la entrada estándar. Solo indica validez estructural. |
| `arca qr encode` o `arca qr decode` | Convierte el mismo lote a URL o JSON normalizado. El resultado contiene datos sensibles. |
| `arca preview 58` | Lee un JSON o URL y escribe un único borrador en PDF en la salida estándar. También admite 80 y a4. |
| `arca doctor pem CERT KEY` | Comprueba el certificado y la clave PEM sin cifrar. |
| `arca doctor encrypted CERT KEY` | Comprueba el certificado y la clave PEM cifrada. Lee la contraseña por entrada estándar. |
| `arca doctor --trust ENV ROOTS pfx BUNDLE` | Comprueba el par y la cadena contra las raíces PEM indicadas. También admite los modos `pem` y `encrypted`. |
| `arca rotation ENV ROOTS CURRENT NEXT` | Compara dos cadenas PEM vigentes. No modifica certificados, claves ni permisos. |
| `arca doctor pfx BUNDLE` | Valida el par de un archivo PKCS#12 protegido con contraseña. |
| `arca csr SUBJECT_JSON ENCRYPTED_KEY` | Firma una solicitud PKCS#10 con una clave RSA cifrada existente. Redirigí la salida a un archivo privado. No se transmite. |

## Lotes de QR desde archivos

Los comandos `qr` admiten `--input ARCHIVO` en lugar de la entrada estándar. Agregá `--csv` antes de `--input` para leer el perfil CSV local. Probá `arca qr check --csv --input ejemplo.csv` con este [ejemplo público](https://www.arca.gob.ar/fe/qr/documentos/QRespecificaciones.pdf) adaptado al formato de la herramienta.

```csv
ver,fecha,cuit,ptoVta,tipoCmp,nroCmp,importe,moneda,ctz,tipoDocRec,nroDocRec,tipoCodAut,codAut
1,2020-10-13,30000000007,10,1,94,12100,DOL,65,80,20000000001,E,70417054367476
```

Usá el encabezado exacto, UTF-8 sin BOM, una fila por línea, punto decimal y el código de autorización de 14 dígitos con sus ceros iniciales. Cada valor admite comillas dobles exteriores. Ningún campo admite comillas internas, separadores o saltos de línea. Si corresponde omitir el receptor, dejá ambos campos vacíos. Los importes se leen como texto decimal. Evitá abrir los datos en hojas de cálculo que reformateen los códigos. Las 10.000 filas se cuentan sin el encabezado y los 8 MiB lo incluyen. Esta plantilla sirve para intercambiar datos de QR entre aplicaciones, sin presentaciones fiscales.

## Preparar una constatación WSCDC

Con la feature opcional `checks`, la CLI puede validar que cada QR del lote permita armar la solicitud de WSCDC. Guardá el CSV anterior en una carpeta temporal y reemplazá `muestra.csv` por su ruta.

```sh
cargo run --locked -p arca-rs-cli --features checks -- qr wscdc --original-currency --csv --input muestra.csv
```

El ejemplo está en dólares. Sin `--original-currency` se aceptan únicamente importes en pesos. Con la opción se conserva el importe original, sin conversión. El resultado de cada fila válida es `{"valid_request":true,"submitted":false,"authorization":"unchecked"}`. Si falla una fila, el lote no emite resultados. El contenido queda en el equipo. La aceptación de divisas por el servicio sigue pendiente de confirmación. Para comprobar la respuesta posterior o preparar una consulta de CAI, usá [arca-rs-checks](../../crates/arca-rs-checks/README.es.md).

## Versión y evidencia

`manifest` recomienda el requisito de Cargo `0.1.0` para el SDK publicado. Cargo puede resolver un parche compatible. La CLI lleva su propia versión. En `status`, `cli_version` identifica la herramienta, `manifest_sdk_requirement` indica el requisito de Cargo y `catalog_source` vale `workspace`. Los datos de cada operación provienen de la [matriz](../../docs/coverage.md) incluida al compilar la CLI. Volvé a compilarla para incorporar cambios.

Por ejemplo, `arca status wsrgiva consultarConstanciaPorLote_v2` informa una posible escritura porque la consulta puede notificar al contribuyente. El SDK 0.1.0 trataba ese método, diez consultas de detalle de Aduana y la recuperación de facturas aceptadas de SCA como lecturas. En esa versión, una respuesta perdida puede quedar sin `Error::Uncertain` para esos métodos. Conciliá el resultado antes de considerar otro envío.

## Vista previa

`preview` muestra el tipo de comprobante, la fecha de emisión y el total con su moneda bajo el título `BORRADOR - SIN VALIDEZ`. Omite la leyenda de original, el QR, la autorización, el número de comprobante y los identificadores de las partes. El borrador aún contiene datos sensibles. Para probar la impresión de QR, usá el [ejemplo de impresión](../../crates/arca-rs-pdf/examples/receipt.rs) con sus datos públicos fijos.

## Datos privados

Guardá los archivos fuera de Git, con permisos restrictivos, por ejemplo con `umask 077`. Separá las claves por ambiente. En los modos cifrados pasá la contraseña directamente desde un gestor por una tubería. Nunca la incluyas en argumentos ni en el historial. Se admite una línea de hasta 4096 bytes incluyendo el salto de línea opcional. PFX requiere UTF-8. Cada archivo de entrada admite hasta 1 MiB.

Doctor verifica vigencia, tipo y coincidencia del par. Informa días completos restantes y alerta a 30 días. El trámite de [certificación y asociación](https://www.arca.gob.ar/ws/documentacion/wsaa.asp), la confianza en la autoridad, el ambiente y los permisos se verifican aparte. Para la solicitud usá un objeto JSON con tres cadenas, `organization`, `common_name` y `cuit`. Se requiere una clave RSA cifrada de al menos 2048 bits. Se usa el [formato oficial](https://www.arca.gob.ar/ws/WSASS/html/generarcsr.html) y se comprueba la firma SHA-256 antes de escribir. El CSR contiene datos del titular.

El lote admite hasta 10.000 líneas y 8 MiB. Si hay datos inválidos se rechaza antes de escribir. Descartá archivos parciales si falla la escritura. Un QR válido no demuestra autorización. Código de salida 0 para operación local completa, 1 para datos inválidos o fallo de entrada o salida y 2 para uso incorrecto.

## Preparar una rotación

Usá `homologation` o `production` como ENV. El ambiente solo identifica el conjunto de raíces que elegiste. Verificá su procedencia por separado. ROOTS contiene anclas de confianza explícitas. En los archivos CURRENT y NEXT poné primero la hoja y después los intermediarios. En PKCS#12 los certificados adicionales se tratan como intermediarios. El comando comprueba la cadena y la hora local sin consultar listas de revocación ni servicios externos.

Durante el solapamiento, exigí el mismo titular en el campo serialNumber con formato `CUIT …`, una clave pública nueva y un vencimiento posterior. Validá el par nuevo con `doctor --trust` y verificá aparte las asociaciones por servicio. Identificá el nuevo alcance por certificado, separá las generaciones del almacén y mantené el anterior hasta conciliar las operaciones en curso. El informe nunca autoriza la activación.

## ¿Se perdió la respuesta?

Ejecutá `arca preflight homologation wsfev1 FECAESolicitar` sin datos fiscales. En las 234 operaciones que podrían cambiar datos, el JSON incluye `recovery`. Para este ejemplo devuelve `compare_original` y sugiere `FECompConsultar` en `read_candidates`. Conservá la solicitud y cotejá emisor, ambiente, punto, tipo, número, importes y resultado de cada comprobante. Una coincidencia parcial o una lista vacía deja el caso pendiente.

En 168 casos hay una o más consultas del mismo servicio para evaluar con los permisos correspondientes. Elegí la que corresponda al documento original. Para los otros 66, `manual_review` indica que hay que consultar al responsable con la referencia original. `automatic_retry` siempre es `false`. La herramienta se limita a leer el catálogo local y no determina la aceptación de una operación.

## Migrar un nombre retirado

`arca preflight homologation wscreatevep findMyVEPByTransactionId` devuelve `routing = unimplemented`. Dentro de `gap.review` indica qué contrato de SETI revisar y qué parámetros identifican la transacción. El acceso autenticado necesita un convenio y WSAUTH. No hay redirección automática. Para los dos nombres sin contrato invocable, `gap.reason` explica el impedimento. Consultá [la guía de SETI](../../docs/tax.es.md).
