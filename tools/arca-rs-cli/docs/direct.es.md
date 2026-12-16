# Emitir desde una aplicación

[English](direct.md) · [Campos y emisión con revisión](invoices.es.md) · [CLI](../README.es.md)

Si tu aplicación ya aprobó la venta, usá `arca --json --profile NOMBRE invoice create ARCHIVO --issue AMBIENTE`. En una sola invocación, la CLI valida la entrada, consulta la serie remota cuando corresponde, registra el intento y devuelve el resultado. Agregá `--pdf RUTA` para guardar el PDF. No hace falta obtener un token de revisión ni abrir una terminal.

**`--issue production` puede emitir un comprobante fiscal real.** Fijá el ejecutable, el espacio de trabajo, el perfil y el ambiente en la configuración de tu aplicación. Pasá los datos del cliente en el JSON. Evitá que el cliente elija el comando, perfil, clave, ruta de salida o ambiente. El ambiente indicado debe coincidir exactamente con el del perfil. Tener un perfil activo por sí solo es insuficiente.

## Probar sin red

Empezá en una carpeta privada vacía con un perfil de demostración nuevo. Estos comandos usan datos ficticios y funcionan sin conexión.

```sh
arca init --demo
arca --json invoice types
arca invoice example 11 | arca --json --profile "Taller Demo" invoice create - --issue sandbox --pdf demo.pdf --paper 80
arca invoice example 13 | arca --json --profile "Taller Demo" invoice create - --issue sandbox
```

El primer resultado incluye `"state":"simulated"`, `"submitted":false` y `"pdf_saved":true`. El PDF es un borrador sin CAE ni QR. La segunda solicitud es una nota de crédito C. Hay plantillas JSON para los 24 códigos de `invoice types`. [Elegí la familia y revisá los campos obligatorios](invoices.es.md#solicitud-json).

## Vincular un emisor autorizado

[Configurá un perfil y un certificado por ambiente](invoices.es.md#preparar-producción). Indicá en tu archivo el punto de venta, número, fecha, receptor, importes y asociaciones correspondientes. Usá cadenas decimales para los importes. Reemplazá **todos** los datos del ejemplo. La emisión directa en producción bloquea identidades y datos bancarios de las plantillas. La exactitud de las declaraciones y los datos sigue siendo responsabilidad del emisor.

Elegí el comando del ambiente que necesitás. El segundo solicita una autorización **real**.

```sh
arca --json --profile Pruebas invoice create prueba.json --issue homologation --pdf prueba.pdf
arca --json --profile Negocio invoice create venta.json --issue production --pdf venta.pdf
```

- El papel predeterminado es el del perfil o A4. Después de la ruta del PDF podés indicar `--paper a4`, `--paper 58` o `--paper 80`. Los PDF aprobados usan la autorización guardada. Los de homologación llevan una advertencia de prueba.
- Elegí una ruta nueva en una carpeta privada. Un archivo o enlace existente en destino bloquea el envío. La CLI guarda [sin sobrescribir](https://docs.rs/tempfile/latest/tempfile/struct.NamedTempFile.html#method.persist_noclobber). Una carpeta inexistente, un archivo creado en simultáneo o un disco lleno pueden impedir la impresión después de la aprobación.
- `invoice new` y sus atajos nacionales aceptan `--issue AMBIENTE` después de las opciones del comprobante. Fuera de sandbox indicá `--number N`. Para datos privados preferí JSON.
- Para revisar antes, omití `--issue` y confirmá el borrador con `--submit --confirm ID`. En producción agregá `--approve TOKEN`. Los dos métodos son excluyentes. La vista previa no reserva numeración.

## Clave cifrada y JSON por la misma tubería

Si vinculaste la clave con `login --encrypted`, podés pasar el JSON como archivo y la contraseña por stdin, o usar `- --passphrase-line`. Escribí la contraseña de 1 a 4096 bytes, LF o CRLF, un único valor JSON en UTF-8 y cerrá la entrada. La contraseña conserva los espacios y debe estar libre de NUL, CR o LF. El límite del JSON es de 1 MiB por comprobante individual u 8 MiB por lote. Con clave sin cifrar usá `-` solo con el JSON. La vista previa funciona sin contraseña.

La opción requiere un envío remoto explícito y rechaza la entrada desde una terminal interactiva. La [lectura acotada](https://doc.rust-lang.org/std/io/trait.BufRead.html#method.read_until) mantiene la contraseña fuera del JSON, los argumentos y el registro local. La CLI [borra su búfer de contraseña al liberarlo](https://docs.rs/zeroize/latest/zeroize/struct.Zeroizing.html). Protegé también la memoria de tu aplicación, la tubería, los registros y la salida.

```python
import json
import subprocess

def emitir_prueba(factura, clave_bytes):
    # Obtené los bytes en memoria desde tu gestor de secretos. Evitá registrar la entrada.
    if not 1 <= len(clave_bytes) <= 4096 or any(c in clave_bytes for c in b"\0\r\n"):
        raise ValueError("Línea de contraseña inválida")
    resultado = subprocess.run(
        ["arca", "--json", "--profile", "Pruebas", "invoice", "create", "-",
         "--passphrase-line", "--issue", "homologation", "--pdf", "prueba.pdf"],
        input=clave_bytes + b"\n" + json.dumps(factura).encode("utf-8"),
        capture_output=True, shell=False, check=False,
    )
    if not resultado.stdout:
        raise RuntimeError("Revisá el historial y stderr antes de continuar")
    return resultado.returncode, json.loads(resultado.stdout)
```

## Contrato de salida

Con `--json`, leé el resultado completo en stdout **incluso con códigos 3, 4 o 5**. La emisión directa devuelve `mode: "direct"`, `profile`, `issuer`, `environment`, `state`, `id` y `submitted`. El resultado individual normalmente incluye `invoice`, `currency`, `total` y, si se guardó una respuesta, `authorization` con `cae`, `expires` y `codes`. `submitted` indica si hubo envío en esta invocación. Una solicitud idéntica a un éxito local verificado puede devolver `reused: true` y `submitted: false`.

| Código | Resultado directo | Acción |
| --- | --- | --- |
| 0 | `approved`, `observed`, `completed` o `simulated` local | Verificá el ambiente y los códigos de observación. |
| 1, 2 | Error operativo o de uso | Leé `error.code` y `error.message` en stderr. Ante dudas, revisá el registro. |
| 3 | `rejected` o lote detenido por rechazo | Revisá el rechazo antes de corregir. |
| 4 | `pending`, `conflict` o lote detenido con resultado incierto | Conservá el original y conciliá. |
| 5 | Comprobante guardado, `pdf_saved: false` | Conservá la autorización y recuperá solo el PDF. |

Los comandos con revisión conservan el código 3 para cualquier decisión pendiente, incluso ante incertidumbre o fallo de impresión. Leé `state` y `pdf_saved`. Si falta `pdf_saved`, la CLI no intentó crear un PDF final. Los arreglos `recovery` y `pdf_recovery` contienen argumentos individuales. Verificá el perfil y el ID originales, elegí otra ruta y usá la lista de argumentos sin intérprete de comandos.

## Lotes y recuperación

```sh
arca invoice example batch > lote.json
arca --json --profile "Taller Demo" invoice batch lote.json --issue sandbox
```

Este ejemplo empieza en el número 1 y requiere un perfil de demostración nuevo. Para una integración autorizada en producción usá `arca --json --profile Negocio invoice batch ventas.json --issue production`. Se admiten los mismos formatos por stdin. Enviá un arreglo de 1 a 100 comprobantes consecutivos por tipo, con ID de exportación consecutivos entre todos los tipos E. La CLI valida todas las filas localmente antes de empezar. Los envíos remotos son secuenciales y cada uno tiene su propio registro. Las autorizaciones anteriores se conservan si el lote se interrumpe.

Leé `rows`, `completed` y `submitted_count`. Un lote detenido identifica la primera fila sin resolver y deja las siguientes como `not_attempted`. Si ves `check_journal`, revisá el registro local y la numeración remota. Para imprimir o recuperar usá el ID de cada comprobante. El ID del lote identifica la entrada completa.

- Si falta la respuesta, la salida está incompleta o se cortó el proceso, revisá `arca --profile Negocio invoice get ID` y la serie original antes de continuar. Usá `arca --profile Negocio invoice reconcile ID` ante pendientes o conflictos. Una consulta vacía por sí sola no demuestra un rechazo. `journal_saved: false` indica que falló el guardado de la respuesta después de la reserva.
- Tras una aprobación usá `arca --profile Negocio invoice pdf ID --output copia.pdf`. Nunca repitas la emisión para recuperar un PDF.
- Solo después de un rechazo explícito y una corrección fiscal, usá el mismo ID con `arca --json --profile Negocio invoice create corregido.json --correct-rejected --issue production`. Corregí de a un comprobante. Los rechazos anteriores se conservan en `invoice get ID`.

En un lote mixto, los números de los comprobantes siguen la serie de cada tipo. Los identificadores `export.id` de las filas E son consecutivos entre sí aunque cambie el tipo o haya filas nacionales intercaladas. La revisión local controla la secuencia. Antes del envío, WSFEX también debe confirmar el último identificador.

## Numeración y concurrencia

`invoice last TIPO` consulta la serie. **No reserva un número.** Para E consultá `last_export_id`, compartido por los tipos E. Los procesos que usan el mismo directorio privado `ARCA_HOME` toman un [bloqueo exclusivo](https://doc.rust-lang.org/std/fs/struct.File.html#method.try_lock) durante el comando. Si está ocupado, el comando falla de inmediato. Antes de cada envío remoto la CLI guarda la solicitud como pendiente. Un intento sin resolver bloquea esa serie y, para E, las otras series E del emisor en el mismo ambiente y espacio de trabajo. La CLI nunca reintenta automáticamente una escritura fiscal.

Otros directorios, equipos y aplicaciones son independientes. Coordiná las emisiones por emisor, ambiente, punto y tipo. Para exportaciones coordiná además el ID compartido. Conservá la relación entre cada operación de negocio y su ID de comprobante. Si se pierde una respuesta después del envío, el registro local por sí solo no garantiza una única entrega entre sistemas.
