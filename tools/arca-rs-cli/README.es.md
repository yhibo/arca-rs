# arca · Facturación electrónica desde la terminal

[English](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/README.md) · Español · [Formato de los comprobantes](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/invoices.es.md)

`arca-rs-cli` instala `arca`. Automatizá tareas con comandos o usá su interfaz interactiva (TUI) con `arca ui` para facturar paso a paso. Para practicar podés seguir el [tutorial de homologación](#homologación) o usar el simulador sin credenciales.

**Versión en desarrollo.** Los recorridos de los videos, `invoice types`, `--issue`, `--passphrase-line` y las teclas nuevas requieren compilar este repositorio. Desde la raíz, usá `cargo install --path tools/arca-rs-cli --locked`. La descarga de crates.io instala la versión publicada.

[Automatización y contrato JSON](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/direct.es.md) · [Demo sin terminal interactiva](https://arca.yhibo.dev/assets/cli/automation.mp4)

[![Simulación de una factura C y guardado del PDF en una sola operación](https://arca.yhibo.dev/assets/cli/walkthrough.gif)](https://arca.yhibo.dev/cli/)

[De la venta al PDF en la TUI](https://arca.yhibo.dev/cli/) · [MP4](https://arca.yhibo.dev/assets/cli/walkthrough.mp4) · [Borrador del video](https://arca.yhibo.dev/assets/cli/borrador.pdf) · [Bienvenida](https://arca.yhibo.dev/assets/cli/onboarding.png) · [Inicio](https://arca.yhibo.dev/assets/cli/dashboard.png) · [Acciones](https://arca.yhibo.dev/assets/cli/palette.png) · [Cliente](https://arca.yhibo.dev/assets/cli/invoice.png) · [Revisión](https://arca.yhibo.dev/assets/cli/review.png)

| Quiero… | Por dónde empezar | Dónde quedan los datos |
|---|---|---|
| Configurar producción | [Guía de alta](#producción) o `arca guide` | ARCA y registro local |
| Revisar una venta antes de emitir | [Cliente, impresión y borrador](#impresión-y-borradores) | Perfil y archivos locales privados |
| Practicar con el teclado | `arca init --demo` y luego `arca` | Perfil local persistente |
| Integrar mi aplicación | [Simulador HTTP](#simulador-http) | Memoria del proceso |
| Explorar el SDK desde un asistente | [MCP](#mcp) | Sin acceso a perfiles |
| Consultar ARCA de prueba | [Homologación](#homologación) | Servicios de prueba y registro local |
| Revisar un QR o certificado | [Diagnósticos locales](#diagnósticos-locales) | Archivos y entrada estándar |

## Instalación

Instalá [`arca-rs-cli`](https://crates.io/crates/arca-rs-cli) con Rust 1.90 o posterior, Cargo y el enlazador del sistema. El ejecutable `arca` incluye la interfaz interactiva. Para llamar a ARCA desde código Rust, usá la [biblioteca `arca-rs`](https://crates.io/crates/arca-rs).

```sh
cargo install arca-rs-cli --locked
arca --version
arca help invoice
```

Por defecto la CLI usa rustls y RustCrypto para TLS y la firma de WSAA, sin OpenSSL ni compilador de C. Para cambiar **ambos**, agregá `--features openssl` o `--features aws-lc-rs` al comando de instalación. Estas opciones tienen [requisitos nativos](https://github.com/yhibo/arca-rs/blob/main/CONTRIBUTING.md#prepare-a-checkout). Si habilitás las dos, tiene prioridad OpenSSL. Verificá `crypto_backend` con `arca --version`. La feature `checks` viene activada y habilita `qr wscdc` y `verify`.

También podés descargar un [binario precompilado](https://github.com/yhibo/arca-rs/releases/tag/v0.2.0) y [verificarlo](https://github.com/yhibo/arca-rs/blob/main/docs/releasing.md#verify-downloaded-cli-binaries). Para compilar sin instalar desde la raíz del repositorio, usá `cargo build --locked -p arca-rs-cli` y ejecutá `target/debug/arca --help`. Los ejemplos siguientes suponen que `arca` está en el `PATH`.

### Probá la impresora sin configurar un perfil

Usá una ruta nueva en cada ejecución. La muestra lleva una leyenda de prueba y el QR del [ejemplo público de ARCA](https://www.arca.gob.ar/fe/qr/documentos/QRespecificaciones.pdf). Podés escanearlo para comprobar la impresión. No acredita una operación real.

```sh
arca invoice sample --output sample-a4.pdf
arca invoice sample --paper 80 --output sample-80.pdf
arca invoice sample --paper 58 --output sample-58.pdf
```

[A4](https://arca.yhibo.dev/assets/examples/sample-a4.pdf) · [80 mm](https://arca.yhibo.dev/assets/examples/sample-80.pdf) · [58 mm](https://arca.yhibo.dev/assets/examples/sample-58.pdf)

## Producción

Abrí `arca` y elegí **Configurar producción**. Si preferís comandos, `arca guide` te muestra el recorrido. Prepará un archivo privado `emisor.txt` con la CUIT representada, reemplazá `PUNTO` por el número habilitado para Web Services y elegí la clase que corresponda. Estos pasos llegan hasta la revisión del borrador.

```sh
arca init --profile Negocio --issuer-file emisor.txt --point PUNTO --class C --env production
arca --profile Negocio login --cert cert.pem --key clave.pem
arca --profile Negocio readiness
arca --profile Negocio invoice last
arca --profile Negocio invoice create factura.json
```

- Para una clave cifrada agregá `--encrypted` a `login`. En la consola de pantalla completa se pide la contraseña sin eco. En scripts, pasala desde tu gestor por entrada estándar en cada operación que use la clave.
- Si ya probaste [homologación](#homologación), reemplazá el primer comando por `arca --profile Pruebas promote --profile Negocio --point PUNTO`. Se crea un perfil activo nuevo con el mismo emisor y clase. Los certificados, comprobantes, contactos, plantillas y numeración de prueba quedan separados.
- Una vez activo, el perfil se usa al abrir `arca`. En scripts fijalo con `--profile`. La instalación por sí sola no selecciona producción. `health` sin perfil siempre consulta homologación. Para el ambiente real usá `arca --profile Negocio health --all`.
- **Emitir puede generar un comprobante fiscal real.** Revisá los datos completos. Para confirmar el borrador revisado agregá `--submit --confirm ID --approve TOKEN` al comando de creación. Usá `id` y `confirmation` del borrador. El código cambia si modificás la operación o el perfil. Es una comprobación de revisión local, independiente de la autorización de ARCA.
- Con `--pdf factura.pdf` al final, la CLI guarda el comprobante antes de imprimir. Ante un error de salida, verificá `invoice get ID` y recuperá el PDF con `invoice pdf ID --output otra.pdf`. Si el resultado fiscal quedó pendiente, usá `invoice reconcile ID`. Evitá reenviar.
- **Evidencia** · El circuito de producción se verificó localmente con datos ficticios. Las pruebas en línea se limitaron a [lecturas en homologación](https://github.com/yhibo/arca-rs/blob/main/docs/verification.md). Antes de operar, revisá las [condiciones de cada tipo](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/invoices.es.md) y asegurá la coordinación de la numeración si hay otros emisores.

### Diagnóstico y trabajo diario

| Necesidad | Comando y resultado |
|---|---|
| Configuración del emisor | `readiness` revisa WSAA, punto activo, actividades y serie. `ready: false` requiere revisión. No reserva números. |
| WSFE 602 | `points list` y `activities list` devuelven `status: no_results`, `code: 602` y `rows: []` si el servicio [no encontró registros](https://www.arca.gob.ar/fe/ayuda/documentos/wsfev1-RG-4291.pdf#page=21). Revisá el emisor, el ambiente y el alta para Web Services. Un resultado de prueba no describe producción. |
| Historial y tablas | `invoice recent 11 5` consulta las últimas cinco facturas C. Para [consultar sin conexión o actualizar](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/invoices.es.md#consultas-con-y-sin-conexión), agregá `--offline` o `--refresh`. `tables currencies` y `help tables` muestran las consultas de catálogos disponibles. |
| Constancia y FCE | `taxpayer lookup self` informa la evidencia para inferir IVA sin decidirlo por vos. `fce threshold CUIT AAAAMMDD` consulta el umbral de recepción de crédito electrónico. Evitá identificadores en historiales compartidos. |
| Verificación | `verify ARCHIVO_QR` o `verify --manual datos.json` para comprobar CAI, CAE o CAEA en pesos. Consultá `help verify` para ver los campos. |
| Monotributo | `monotributo categories` y `monotributo simulate -` comparan parámetros locales con una [tabla fechada](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/monotributo.es.md). `monotributo current` consulta la constancia del emisor. |
| Datos locales | `data status` y `data backups` muestran tamaño y copias diarias. `completions install zsh DIRECTORIO` escribe el completado sin editar tu shell. También admite Bash y Fish. |

## Del JSON al PDF en una llamada

En la versión de desarrollo, probá desde un espacio privado vacío. Estos comandos crean un perfil local y simulan una venta.

```sh
arca init --demo
arca invoice types
arca invoice example C > venta.json
arca --json --profile "Taller Demo" invoice create venta.json --issue sandbox --pdf venta.pdf
```

El resultado combina `state: simulated`, `submitted: false` y `pdf_saved: true`. El archivo lleva la marca de borrador. Para integrar la CLI usá la salida JSON y revisá el estado antes de continuar. Para ver un QR con datos ficticios usá `arca invoice sample --output muestra.pdf`.

Para integrar un sistema autorizado, `arca --json --profile Negocio invoice create venta.json --issue production --pdf venta.pdf` **solicita una emisión fiscal real**. Prepará datos propios y fijá el perfil y el ambiente en tu aplicación. Para homologación usá su perfil y `--issue homologation`. Omití `--issue` para conservar la revisión previa.

| Preparar | Plantilla de ejemplo |
|---|---|
| Factura A, B o C | `arca invoice example A`, `B` o `C` |
| Nota de débito B, crédito C, recibo A | `arca invoice example 7`, `13` o `4` |
| Exportación E y notas | `arca invoice example E-goods`, `E`, `E-other`, `20` o `21` |
| MiPyME A, B, C y notas | `arca invoice example 201`, `206` o `211`. Usá `invoice types` para elegir la nota. |
| Lote | `arca invoice example batch > lote.json` genera dos facturas C para una serie nueva. |

En un perfil de prueba autorizado usá `arca --json --profile Pruebas invoice batch lote.json --issue homologation` con datos adaptados. Cada fila se guarda por separado y un rechazo o resultado incierto detiene las siguientes. Para una clave cifrada y JSON por la misma tubería, consultá [entrada por líneas y recuperación](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/direct.es.md). `invoice last` no reserva el número. Coordiná los emisores que no comparten `ARCA_HOME`.

## Tu primer PDF

En una terminal tipo Unix, abrí un directorio temporal privado. Así los archivos y el historial de prueba quedan separados de tus otros perfiles y de Git.

```sh
umask 077
cd "$(mktemp -d)"
export ARCA_HOME="$PWD/state"
arca init --demo
arca invoice example C > factura.json
arca invoice create factura.json
```

Revisá el borrador de `Taller Demo`. El ejemplo usa la fecha de Argentina, el punto de venta 1 y una unidad de `Muestra` por **100.00 PES**. Hasta acá, `state` es `draft` y `submitted` es `false`. Todavía no se reservó ningún número. Para guardar la simulación en este perfil, ejecutá lo siguiente.

```sh
arca invoice create factura.json --confirm
arca invoice list
arca --json invoice get 0001-00000001
arca invoice pdf 0001-00000001 --output prueba.pdf
```

Buscá `Simulación local guardada. Sin validez fiscal.` y `state` igual a `simulated`. `prueba.pdf` es un borrador A4 sin CAE ni QR. Para papel térmico agregá `--paper 58` o `--paper 80` y elegí un nombre nuevo. `invoice pdf`, `export` y `backup` rechazan destinos existentes. Las redirecciones de la terminal con `>` sí pueden sobrescribir archivos.

El ejemplo siempre propone el número 1. `init --demo` vuelve a seleccionar el perfil existente y conserva su historial. Para seguir, usá `arca invoice last 11` o dejá que `invoice new` tome el siguiente número local. En otros perfiles copiá el ID devuelto por la CLI, por ejemplo `0001-00000001` para la factura de la clase del perfil o `013-0001-00000001` para una nota de crédito C.

Si repetís la confirmación de la misma solicitud ya simulada, la CLI devuelve el registro con `reused: true` y `submitted: false`. Si cambiás los datos y mantenés el mismo ID, rechaza la operación.

### Impresión y borradores

Seguí en el perfil de prueba. Guardá la razón social y el papel que usás a diario. Después prepará una venta y mirá cómo quedaría impresa en 58 mm.

```sh
arca profiles print example > impresion.json
arca profiles print set impresion.json
arca --json profiles print show
arca fc --template Muestra --customer "Cliente de prueba" --save-draft venta.json
arca invoice create venta.json --preview-pdf vista.pdf --paper 58
```

`venta.json` se puede volver a abrir con `arca invoice create venta.json` o desde la consola con `J`. `vista.pdf` lleva la marca de borrador, sin CAE ni QR. Cada opción crea un archivo nuevo. Ninguna registra la venta, reserva un número ni envía datos a ARCA. Podés usarlas en `invoice new` e `invoice create`, por separado y sin confirmar.

Para cargar preferencias por entrada estándar usá `arca profiles print set - < impresion.json`. `arca profiles print clear --confirm` quita las preferencias del perfil elegido. Los comprobantes guardados conservan sus datos. Revisá [campos y límites de impresión](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/invoices.es.md#datos-de-impresión) antes de cargar los datos del negocio.

### Agenda e historial

Con `Taller Demo` activo, probá agregar un cliente ficticio, buscarlo por documento y guardar una simulación local.

```sh
arca contacts add Sur 87654321 5 --name "Almacén Sur" --address "Calle de prueba 12" --email caja@example.invalid
arca contacts search 87.654.321
arca contacts update Sur 87654321 5 --clear-email
arca fc --customer Sur --template Muestra --payment-terms Contado --note "Retiro en local" --confirm
arca contacts history Sur
```

Cada perfil tiene su agenda. El alias identifica al cliente en la terminal. En el comprobante figura `--name` o, si falta, el alias. El correo queda en la agenda. `search` busca por alias, nombre, domicilio, correo o parte del documento. Al editar repetí alias, documento y condición de IVA. `update` conserva los campos opcionales que omitas. Para vaciarlos usá `--clear-name`, `--clear-address` o `--clear-email`.

Para incorporar un receptor de un comprobante guardado, usá `arca contacts from-invoice ALIAS ID` con un alias nuevo. Copia nombre, documento, condición de IVA y domicilio si existe. La agenda distingue el tipo de documento aunque dos identificaciones compartan los mismos dígitos. `history` busca por tipo y número de documento, aun si cambia el nombre. Ambas operaciones requieren un receptor identificado y una simulación guardada o una autorización local verificable. En el historial, `omitted` cuenta coincidencias que quedaron fuera por falta de confirmación.

Para conservar el tipo de documento usá `--document-type`. Las preferencias `--payment-terms` y `--note` se aplican a ventas nuevas y se pueden cambiar en cada borrador. Para quitarlas usá `--clear-payment-terms` o `--clear-note`. La guía de [clientes e historial](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/invoices.es.md#clientes-e-historial) muestra cómo conservar CUIL y CDI y cómo usar una ficha de otro país en una factura E.

## Asistente interactivo

Abrí `arca` o `arca ui` en una terminal. Elegí `N` para producción, `H` para el tutorial o `D` para practicar sin conexión. Con perfil activo, `L` abre las consultas, `J` importa un archivo JSON para revisión y `M` abre monotributo.

En Inicio, abrí el buscador con `/` o `Ctrl+K`. Escribí, por ejemplo, `fact` o `homologacion`. Elegí con las flechas y `Enter`. `Ctrl+U` limpia la búsqueda y `Esc` vuelve. En la lista de comprobantes, usá `R` para repetir o `P` para imprimir la selección.

**En desarrollo.** La barra de Inicio indica qué parte de la lista ves. En un campo con opciones, pulsá `Enter` para abrir la lista o escribí un nombre o código, por ejemplo `15` en la condición de IVA. La marca ✓ indica el valor actual. Elegí con `↑` y `↓`, aplicá con `Enter` o cancelá con `Esc`. En el último campo, `F5` continúa. En una revisión o ficha, `Enter` muestra las acciones disponibles.

Para guardar un PDF durante la revisión, presioná `P`, elegí el papel con `←` o `→` y avanzá con `Tab`. Escribí una ruta nueva y guardá con `F5`. El borrador no reserva numeración ni incluye CAE o QR.

Usá `ARCA_MOTION=off arca` para desactivar las animaciones o `NO_COLOR=1 arca` para desactivar también el color.

| En la pantalla… | Teclas |
|---|---|
| Inicio | `F` facturar, `C` comprobantes, `A` agenda, `P` plantillas, `E` exportar, `V` actividad, `S` servicios, `G` configuración |
| Formulario | `Tab` y `Mayús+Tab` cambian de campo. `F2` abre la agenda al ingresar el receptor y `F3` elige una plantilla al cargar un concepto. `F5` valida. |
| Perfil y agenda | Presioná `G` y luego `P` para editar la impresión del **perfil activo**. En `A` elegí un cliente y presioná `H` para ver su historial. |
| Revisión | Revisá cliente, líneas y total. `J` guarda el JSON y `P` genera una vista previa en PDF. Podés guardar ambos sin enviar nada. En sandbox, `S` guarda una simulación. En ARCA, `E` abre la confirmación manual. |
| Listas | `/` filtra y `Enter` abre la fila. En un comprobante guardado, `P` genera otra copia y `R` inicia un borrador nuevo para una factura o recibo compatible. |
| Ayuda y salida | `F1` muestra la guía, `Esc` vuelve y `Ctrl+C` sale. |

Para lectura lineal probá `ARCA_CONSOLE=plain arca` y escribí `:ayuda`. En la versión en desarrollo, `:opciones` muestra las alternativas del campo activo. Si la entrada o la salida están redirigidas, `arca` sin argumentos muestra la ayuda.

### Recorridos nuevos de la TUI

- En perfiles A y B, elegí la clase para cada factura, recibo o MiPyME. La selección inicial es la del perfil. Cambiarla requiere volver a identificar al receptor. Las notas y repeticiones mantienen la clase del original.
- `T` abre exportación y MiPyME. Elegí `E` para servicios, `B` para bienes, `O` para otras exportaciones o `M` para crédito electrónico. Desde Inicio, usá `A` y luego `X` para cargar un cliente del exterior. `F2` filtra la agenda según la operación.
- Desde `C` abrí la factura original y elegí `N` o `D` para preparar una nota. Las notas MiPyME guiadas requieren una factura de productos.
- En la revisión individual, `G` combina la operación con el PDF. Elegí el papel, avanzá con `Tab`, escribí una ruta nueva y presioná `F5`. En ARCA leé hasta el final e ingresá el código una vez. Para guardar solo el borrador usá `P`.
- Desde Inicio, `O` importa el arreglo JSON del lote. Revisá todas las filas. `S` simula en sandbox. En ARCA llegá hasta el final, elegí `E` e ingresá el código. Abrí un resultado con `Enter`. Según el estado, `P` imprime, `X` concilia y `K` corrige un rechazo. Después podés recuperar cada comprobante por ID desde `C`.

### Acceso directo al asistente

Para abrir la consola desde el escritorio, ejecutá este comando una vez en una carpeta privada fuera de Git. Elegí un nombre nuevo para el directorio.

```sh
arca desktop create "Arca"
```

Abrí `Arca.command` en macOS, `arca.desktop` en Linux o `Arca.cmd` en Windows dentro de la carpeta creada. En Linux se usa el icono de terminal del sistema y el escritorio puede pedirte que autorices el lanzador. El comando solo crea el archivo local. No abre programas ni cambia preferencias o menús.

El acceso ejecuta `arca ui` con la ruta absoluta del binario actual. Sin instalación global, podés usar la ruta del ejecutable en lugar de `arca`. Conservá el binario en una ubicación estable de confianza. Usá una ruta sencilla, sin caracteres de expansión del intérprete. En Windows se requiere una unidad local y una ruta ASCII al ejecutable. El acceso no guarda credenciales, perfil ni `ARCA_HOME`. Al abrirlo se usa el entorno del escritorio, que puede diferir del de la terminal. Si movés el binario, generá otro acceso. Para quitarlo basta con eliminar el archivo.

## De una plantilla a un lote

El perfil de práctica ya tiene cliente y plantilla. Probá el primer comando para calcular el siguiente comprobante sin guardarlo. Los demás crean dos registros de ejemplo, preparan otro borrador y exportan el historial guardado.

```sh
arca invoice new --template Muestra --customer "Cliente de prueba"
arca contacts add Mostrador 0 5
arca templates add Caja "Caja de muestra" 125.50
arca invoice new --template Caja --customer Mostrador
arca export csv historial.csv
arca export json historial.json
```

- Para revisar un mes cerrado, usá `arca --profile Negocio vat-book sales 2026-11`. Con `--output IVA-2026-11` guarda los dos TXT del [Libro IVA Digital de ventas](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/vat-book.es.md). El alcance se limita a ventas locales verificadas A y B de los perfiles de producción del mismo emisor. Revisá faltantes y regímenes antes de importar. No envía datos a ARCA.
- `contacts` recibe alias, CUIT, DNI, CUIL o CDI y código de condición de IVA. `0 5` significa consumidor final sin identificar y solo aplica a la factura C de productos. `templates` recibe nombre, descripción e importe. Ambos admiten `list`, `get NOMBRE`, `update` con los mismos argumentos que `add` y `remove NOMBRE --confirm`. Borrar un registro conserva los comprobantes.
- Para una sola línea usá `arca invoice new --description Muestra --amount 100.00`. A y B requieren `--customer` o `--name`, `--document-type`, `--document` y `--vat-status`. Podés indicar `--date AAAAMMDD`, `--number N` y `--vat 21` cuando corresponda. En sandbox agregá `--confirm` al final para guardar.
- Para varias líneas, notas, recibos, FCE MiPyME o exportación de bienes, servicios y otros conceptos consultá el [esquema JSON y los límites por tipo](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/invoices.es.md). `arca invoice example` genera `A`, `B`, `C`, `E` o `FCE`. Pasá importes como cadenas decimales, por ejemplo `"100.00"`. `invoice create` lee un archivo de hasta 1 MiB o `-` para entrada estándar.
- Para generar un ejemplo de nota de débito o crédito usá el código numérico, por ejemplo `arca invoice example 21`. Los pares débito/crédito son 20/21 para E y 202/203, 207/208 o 212/213 para FCE MiPyME A, B o C. Revisá la [guía de comprobantes](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/invoices.es.md) para vincular el original y verificar los límites de cada régimen.
- `arca invoice batch lote.json` valida un arreglo de 1 a 100 comprobantes, hasta 8 MiB y con numeración consecutiva por tipo. En sandbox, `--confirm` guarda todo localmente. Para ARCA revisá [el envío secuencial y la recuperación](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/invoices.es.md#consultas-conciliación-y-pdf). `export` guarda resúmenes del perfil. Para el JSON completo de un comprobante usá el campo `invoice` de `arca --json invoice get ID`.

Los atajos `fa fb fc`, `ra rb rc`, `nca ncb ncc` y `nda ndb ndc` seleccionan factura, recibo, nota de crédito o nota de débito por clase. Comparten la revisión de `invoice new`. Para servicios usá `--service-start`, `--service-end` y `--due` en AAAAMMDD. Para una nota simple agregá `--original ID --original-date AAAAMMDD`. Para un comprobante en moneda extranjera o una exportación consultá `invoice example B-foreign`, `invoice example E-goods` e `invoice example E-other`.

En el asistente, el receptor identificado permite elegir una moneda distinta de `PES`. Ingresá el código de ARCA, la cotización en pesos por unidad y la moneda de pago. Revisá los cierres cambiarios antes de avanzar. Al repetir un comprobante en moneda extranjera o crear una nota asociada se conserva su moneda y se solicita una cotización nueva. Los importes de los conceptos se expresan en la moneda elegida.

## Simulador HTTP

Probá tu cliente con datos ficticios. El servidor usa un emisor de muestra y un registro en memoria independiente de `ARCA_HOME`. Se pierde al detenerlo con `Ctrl+C`. Cualquier proceso local podría consultarlo. No lo expongas a otras máquinas.

En una terminal arrancá `arca sandbox start --port 8765`. Si omitís el puerto o elegís `--port 0`, asigná a `base` la URL que imprime el servidor. `--once` termina tras la primera conexión, incluso si solo consultás el estado. Para probar las tres llamadas, iniciá el servidor sin `--once` y abrí otra terminal.

```sh
base=http://127.0.0.1:8765
curl -q --noproxy '*' -i "$base/health"
arca invoice example C | curl -q --noproxy '*' -i \
  -H 'Content-Type: application/json' --data-binary @- "$base/v1/invoices"
curl -q --noproxy '*' -i "$base/v1/invoices/0001-00000001"
```

Usá `127.0.0.1` y el puerto exacto. Se rechazan `Origin`, `Authorization` y `Cookie`. `GET /health` comprueba el simulador. **`arca health` se conecta al WSFE de homologación**, incluso sin perfil.

| Resultado | Significado |
|---|---|
| `201` / `200` en POST | Nuevo comprobante / mismo ID y contenido. En ambos casos `submitted` sigue en `false`. |
| `409` / `404` | Se reutilizó un ID con otros datos / el ID consultado no existe. |
| `400` / `415` / `422` | JSON incompatible / falta `application/json` / comprobante inválido. |
| `413` / `507` | Cuerpo ilegible o mayor a 128 KiB / se alcanzaron los 256 registros. |

Este simulador valida el contenido y detecta conflictos por ID. No reproduce la autorización fiscal ni la asignación secuencial del perfil local.

## MCP

En un cliente MCP configurá el ejecutable `arca` con argumentos `["mcp","serve"]` y transporte `stdio`. Solo admite consultas locales y validación con emisor ficticio. No abre perfiles, archivos del usuario ni conexiones con ARCA. Usá datos sintéticos también en el cliente. Para explorar las herramientas sin instalar otro programa, probá la siguiente sesión.

```sh
arca mcp serve <<'JSON'
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"demo","version":"1"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/list"}
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"services","arguments":{"query":"wsfe"}}}
JSON
```

Enviá un mensaje JSON-RPC por línea, hasta 128 KiB por mensaje. `preflight` recibe `service` y `operation` para inspeccionar homologación. `validate_invoice` recibe `invoice` como objeto JSON y devuelve total, moneda, servicio y `submitted: false`. Leé `result.isError` antes de interpretar `result.content`.

## Homologación

Probá primero `arca health --all`. Consulta en paralelo los cinco servicios públicos de estado de homologación sin abrir el perfil. Para revisar uno solo usá, por ejemplo, `arca health wsfexv1`. El estado es `ok` cuando aplicación, base de datos y autenticación responden OK. Una falla de red devuelve `unavailable`, un campo faltante `incomplete` y un componente con problemas `degraded`. Si algún servicio falla, el proceso devuelve 3 y conserva el detalle en stdout. El estado público no acredita permisos.

Para esta sección abrí **otra terminal** y elegí un directorio privado persistente. El espacio predeterminado es `~/.arca`. Podés cambiarlo con `ARCA_HOME` antes de crear el perfil. Usá exclusivamente la identidad, los certificados y los permisos destinados a pruebas. Las consultas pueden revelar datos del emisor y el envío registra una operación en los servicios de prueba de ARCA.

1. Verificá el [alta y las asociaciones por servicio](https://github.com/yhibo/arca-rs/blob/main/docs/enrollment.es.md). Si necesitás una clave, `arca keygen clave.pem` crea un archivo PKCS#8 cifrado. Para solicitar el certificado usá `arca csr sujeto.json clave.pem > solicitud.csr`. Ambos leen la contraseña por una tubería. Consultá [Datos privados](#datos-privados) antes de generar archivos.
2. Creá el perfil con `arca init --profile Pruebas --issuer-file emisor.txt --point PUNTO --class C --env homologation`. Sustituí el punto y la clase por los asignados. Elegí una sola opción. Con `--issuer-file ARCHIVO` usá un archivo privado UTF-8 de hasta 64 bytes con la CUIT de prueba de 11 dígitos. La alternativa `--issuer CUIT` deja el identificador en los argumentos del proceso y puede quedar en el historial. Verificá `arca summary`. Cada combinación de ambiente, emisor y punto de venta tiene un único historial en ese espacio.
3. Validá el par y vinculá las rutas. En los ejemplos, `leer-secreto` representa **el comando de tu gestor** que entrega una sola línea por salida estándar. Reemplazalo en cada línea. Nunca escribas la contraseña como argumento.

```sh
leer-secreto | arca doctor encrypted cert.pem clave.pem
leer-secreto | arca --profile Pruebas login --cert cert.pem --key clave.pem --encrypted --service wsfev1
leer-secreto | arca --profile Pruebas points list
leer-secreto | arca --profile Pruebas invoice last 11
```

`login` obtiene o reutiliza un ticket WSAA. `business_access: "unchecked"` indica que aún falta confirmar acceso en el servicio. Para otra audiencia usá `login --service SERVICIO` con las rutas ya vinculadas. Con clave cifrada, **cada comando autenticado** requiere la tubería, incluso con ticket vigente. Usá archivos para los comprobantes que vayas a enviar porque la contraseña ocupa la entrada estándar.

| Comando dentro del perfil de prueba | Servicio y alcance |
|---|---|
| `points list`, `rates DOL [AAAAMMDD]` | `wsfev1` para puntos de venta y cotización |
| `arca activities list` | Consultá las actividades del emisor en `wsfev1` con código, orden y descripción. Si WSFE devuelve solo el código 602 y ninguna fila, la CLI informa `no_results`. Una lista vacía sin ese código, filas incompletas o errores combinados siguen siendo fallos. |
| `arca taxpayer lookup self` | Consultá la constancia v2 del emisor del perfil con `ws_sr_constancia_inscripcion`. Para otra CUIT de prueba autorizada usá `taxpayer lookup CUIT`. |
| `verify ARCHIVO_QR` | `wscdc` para un QR en pesos, JSON o URL. Requiere `checks`. |
| `invoice last 19` | `wsfexv1` para el último número y `last_export_id` |
| Factura de crédito MiPyME | Requiere `wsfecred` para consultar la obligación y `wsfev1` para pedir autorización. |

### Enviar una vez y conciliar

Prepará un archivo propio de homologación según la [guía de comprobantes](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/invoices.es.md). `arca --profile Pruebas invoice create pedido.json` valida localmente. Revisá el ID, el receptor, el total, la fecha y la numeración. `invoice last` consulta el último número y no reserva el siguiente. Coordiná los demás sistemas que usen la serie.

Solo si querés transmitir, el comando con clave cifrada es `leer-secreto | arca --profile Pruebas invoice create pedido.json --submit --confirm ID`. Reemplazá `ID` por el valor exacto del borrador. La CLI registra `pending` antes del pedido de autorización. Ante un corte, conservá tanto el original como el historial y evitá reintentar.

| Estado | Siguiente paso |
|---|---|
| `approved` o `observed` | Revisá los códigos y observaciones con `invoice get ID`. Podés generar el PDF de homologación. |
| `rejected` | Revisá el rechazo explícito. Consultá los códigos con `invoice get ID` antes de preparar una corrección. |
| `pending` o `conflict` | Ejecutá `leer-secreto \| arca --profile Pruebas invoice reconcile ID`. La consulta compara la respuesta con el registro local. Un resultado vacío sigue sin resolver el caso. |

`invoice get ID` lee el historial local. `invoice lookup ID` devuelve un resumen que puede provenir de la caché. `invoice lookup ID --refresh` fuerza una consulta a ARCA sin modificar el historial. `invoice reconcile ID` actualiza el registro sin reenviar el pedido. Una operación pendiente o en conflicto frena nuevos envíos del mismo tipo en ese perfil. En exportación se bloquean los envíos E del mismo emisor y ambiente en todos los puntos de venta de ese espacio.

**Solo ante un rechazo explícito en homologación**, verificá con `invoice last TIPO` que el número siga disponible y validá el archivo corregido sin enviar. Para solicitar una autorización con el mismo ID usá `leer-secreto | arca --profile Pruebas invoice create corregido.json --correct-rejected --submit --confirm ID`. Los datos fiscales deben diferir de los intentos rechazados. Los códigos anteriores se conservan en `rejected_attempts`. Revisá la [guía de correcciones](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/invoices.es.md#cómo-corregir-un-rechazo) antes de confirmar.

## Perfiles, automatización y respaldo

`arca profiles list` muestra el perfil activo. Cambialo para el asistente con `arca profiles use "Taller Demo"` o usá `--profile` antes del comando para una sola ejecución. Para explorar comandos usá `arca help`, `arca help invoice` y `arca completions bash`, `zsh` o `fish`. El completado se escribe en la salida estándar.

```sh
arca --json --profile "Taller Demo" summary
arca --json services wsfe
arca --json operations FECAE
arca --json logs --limit 10
```

`--json` permite procesar los resultados sin analizar tablas. `arca --json logs --follow` emite un evento JSON por línea hasta `Ctrl+C`. El historial conserva hasta 2.000 eventos del espacio completo con secuencia, hora Unix, acción y resultado. El diagnóstico `arca --json health` requiere leer `healthy`. Para `verify` revisá `outcome`.

| Salida | Interpretación |
|---|---|
| `0` | El comando terminó. Revisá el estado del servicio o del comprobante cuando corresponda. |
| `1` | Falló una validación, una operación de entrada o salida o el acceso al servicio. |
| `2` | Error de uso o configuración inicial incompleta. |
| `3` | Servicio sin confirmar, `ready: false`, `pdf_saved: false`, lote detenido o comprobante pendiente de revisión. Resultado de comprobante `rejected`, `pending` o `conflict`. Leé el resultado en stdout antes de decidir. |

Con `--issue`, el código `3` informa rechazo, `4` requiere conciliación y `5` indica que el comprobante quedó guardado pero falló el PDF. Usá `invoice pdf ID --output otra.pdf` para recuperarlo sin reenviar. Los demás flujos conservan los códigos de la tabla.

El estado de uso individual se guarda como JSON **sin cifrar** en `~/.arca` o en la ruta absoluta `ARCA_HOME`. El límite es 64 MiB. En Unix reservá modo `700` para el directorio y `600` o `400` para claves privadas. Si otra ejecución mantiene el bloqueo, esperá y consultá el estado. El bloqueo no coordina otras máquinas ni otros directorios.

La agenda, los correos, las preferencias de impresión y los comprobantes quedan en claro, también en los respaldos. Protegé los borradores, PDF y exportaciones del mismo modo. La consola evita poner nombres y domicilios en el historial del shell. Los argumentos de línea de comandos pueden quedar visibles.

- `arca backup copia.json` guarda todos los perfiles, rutas vinculadas, eventos y comprobantes. La copia diaria en `backups/` conserva el estado previo al primer cambio del día sobre un archivo existente. Protegé ambas copias como el original. No incluyen el contenido de las claves, los tickets ni la [caché de consultas](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/invoices.es.md#consultas-con-y-sin-conexión).
- `arca restore copia.json` requiere un `ARCA_HOME` nuevo y vacío. Usá solo copias propias de confianza. La restauración desvincula las credenciales. Volvé a asociarlas y contrastá la numeración y los pendientes con ARCA antes de continuar.
- Los tickets cifrados quedan en `tickets/`. La clave se genera en `.arca-session-keys` junto al directorio de datos o en la ruta absoluta privada `ARCA_KEY_HOME`. Podés indicar una clave binaria propia de 32 bytes con `login --ticket-key ARCHIVO` junto con `--cert` y `--key`. Mantenela separada de los datos. `arca logout` desvincula rutas del perfil, conserva los archivos y no revoca permisos ni tickets.

## Diagnósticos locales

Estos comandos funcionan sin perfil ni red y conservan su formato de salida específico, incluso con `--json`. `doctor pfx`, `doctor --trust` y `rotation` requieren compilar con `--features openssl`.

| Comando | Entrada y salida |
|---|---|
| `arca manifest wsaa wsfev1 wscpe` | Genera la dependencia del SDK publicado con las features mínimas de Cargo. Nunca habilita producción. |
| `arca service ws_sr_padron_a5` | Busca en los 73 nombres del catálogo, incluidos cinco retirados. Indica el reemplazo para revisión sin redirección automática. El valor `null` en `named_operations` significa inventario desconocido. |
| `arca preflight homologation wsfev1 FEParamGetPtosVenta` | Muestra el protocolo, la autenticación, la audiencia de WSAA y los posibles efectos. Con `production` señala rutas deshabilitadas o pendientes de revisión. No consulta el servicio ni confirma permisos. |
| `arca relationship delegate accepted wsfev1 FEParamGetTiposMonedas` | Muestra el paso manual siguiente para una designación de producción. Ver [etapas y roles](https://github.com/yhibo/arca-rs/blob/main/docs/enrollment.es.md). |
| `arca status wsfev1 FECAESolicitar` | Muestra en JSON la evidencia incluida para este método y los faltantes conocidos. Funciona sin conexión. |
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

Con la feature `checks`, activada de forma predeterminada, la CLI puede validar que cada QR del lote permita armar la solicitud de WSCDC. Guardá el CSV anterior en una carpeta temporal y reemplazá `muestra.csv` por su ruta.

```sh
arca qr wscdc --original-currency --csv --input muestra.csv
```

El ejemplo está en dólares. Sin `--original-currency` se aceptan únicamente importes en pesos. Con la opción se conserva el importe original, sin conversión. El resultado de cada fila válida es `{"valid_request":true,"submitted":false,"authorization":"unchecked"}`. Si falla una fila, el lote no emite resultados. El contenido queda en el equipo. La aceptación de divisas por el servicio sigue pendiente de confirmación. Para comprobar la respuesta posterior o preparar una consulta de CAI, usá [arca-rs-checks](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-checks/README.es.md).

## Versión y evidencia

`manifest` recomienda el requisito de Cargo `0.2.0` para el SDK. Cargo puede resolver un parche compatible. En `status`, `cli_version` identifica la herramienta, `manifest_sdk_requirement` indica el requisito de Cargo y `catalog_source` vale `workspace`. La [matriz de operaciones](https://github.com/yhibo/arca-rs/blob/main/docs/coverage.md) se incluye al compilar. Actualizá la CLI para incorporar nuevas verificaciones.

Por ejemplo, `arca status wsrgiva consultarConstanciaPorLote_v2` informa una posible escritura porque la consulta puede notificar al contribuyente. El SDK 0.1.0 trataba ese método, diez consultas de detalle de Aduana y la recuperación de facturas aceptadas de SCA como lecturas. En esa versión, una respuesta perdida puede quedar sin `Error::Uncertain` para esos métodos. Conciliá el resultado antes de considerar otro envío.

## Vista previa

`preview` muestra el tipo de comprobante, la fecha de emisión y el total con su moneda bajo el título `BORRADOR - SIN VALIDEZ`. Omite la leyenda de original, el QR, la autorización, el número de comprobante y los identificadores de las partes. El borrador aún contiene datos sensibles. Para probar la impresión de QR, usá el [ejemplo de impresión](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-pdf/examples/receipt.rs) con sus datos públicos fijos.

## Datos privados

Tratá los resultados JSON, el historial, los PDF y las exportaciones como datos privados. Evitá registrar argumentos con identificadores o redirigir datos a logs compartidos. Guardá los archivos fuera de Git, con permisos restrictivos, por ejemplo con `umask 077`. Separá las claves por ambiente. En los modos cifrados pasá la contraseña directamente desde un gestor por una tubería. Nunca la incluyas en argumentos ni en el historial. Se admite una línea de hasta 4096 bytes incluyendo el salto de línea opcional. PFX requiere UTF-8. Cada archivo de certificado, clave, paquete o sujeto admite hasta 1 MiB.

Doctor verifica vigencia, tipo y coincidencia del par. Informa días completos restantes y alerta a 30 días. El trámite de [certificación y asociación](https://www.arca.gob.ar/ws/documentacion/wsaa.asp), la confianza en la autoridad, el ambiente y los permisos se verifican aparte. Para la solicitud usá un objeto JSON con tres cadenas, `organization`, `common_name` y `cuit`. Se requiere una clave RSA cifrada de al menos 2048 bits. Se usa el [formato oficial](https://www.arca.gob.ar/ws/WSASS/html/generarcsr.html) y se comprueba la firma SHA-256 antes de escribir. El CSR contiene datos del titular.

Los lotes de `qr` admiten hasta 10.000 líneas y 8 MiB. Si hay datos inválidos se rechaza antes de escribir. Descartá archivos parciales si falla la escritura. Un QR válido no demuestra autorización. Estos diagnósticos locales usan los códigos de salida 0, 1 y 2.

## Preparar una rotación

Compilá con `--features openssl`. Usá `homologation` o `production` como ENV. El ambiente solo identifica el conjunto de raíces que elegiste. Verificá su procedencia por separado. ROOTS contiene anclas de confianza explícitas. En los archivos CURRENT y NEXT poné primero la hoja y después los intermediarios. En PKCS#12 los certificados adicionales se tratan como intermediarios. El comando comprueba la cadena y la hora local sin consultar listas de revocación ni servicios externos.

Durante el solapamiento, exigí el mismo titular en el campo serialNumber con formato `CUIT …`, una clave pública nueva y un vencimiento posterior. Validá el par nuevo con `doctor --trust` y verificá aparte las asociaciones por servicio. Identificá el nuevo alcance por certificado, separá las generaciones del almacén y mantené el anterior hasta conciliar las operaciones en curso. El informe nunca autoriza la activación.

## ¿Se perdió la respuesta?

Ejecutá `arca preflight homologation wsfev1 FECAESolicitar` sin datos fiscales. En las 234 operaciones que podrían cambiar datos, el JSON incluye `recovery`. Para este ejemplo devuelve `compare_original` y sugiere `FECompConsultar` en `read_candidates`. Conservá la solicitud y cotejá emisor, ambiente, punto, tipo, número, importes y resultado de cada comprobante. Una coincidencia parcial o una lista vacía deja el caso pendiente.

En 168 casos hay una o más consultas del mismo servicio para evaluar con los permisos correspondientes. Elegí la que corresponda al documento original. Para los otros 66, `manual_review` indica que hay que consultar al responsable con la referencia original. `automatic_retry` siempre es `false`. `preflight` se limita a leer el catálogo local y no determina la aceptación de una operación.

## Migrar un nombre retirado

`arca preflight homologation wscreatevep findMyVEPByTransactionId` devuelve `routing = unimplemented`. Dentro de `gap.review` indica qué contrato de SETI revisar y qué parámetros identifican la transacción. El acceso autenticado necesita un convenio y WSAUTH. No hay redirección automática. Para los dos nombres sin contrato invocable, `gap.reason` explica el impedimento. Consultá [la guía de SETI](https://github.com/yhibo/arca-rs/blob/main/docs/tax.es.md).
