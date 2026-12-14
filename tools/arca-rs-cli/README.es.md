# arca · herramientas locales

[English](README.md) | Español

Compilá con `cargo build --locked -p arca-rs-cli` y probá `target/debug/arca --help`. También podés instalarlo localmente con `cargo install --locked --path tools/arca-rs-cli`. Esta herramienta de desarrollo no envía solicitudes a ARCA.

| Comando | Entrada y salida |
|---|---|
| `arca manifest wsaa wsfev1 wscpe` | Obtiene las features mínimas de Cargo sin duplicados. Nunca habilita producción. |
| `arca status wsfev1 FECAESolicitar` | Muestra en JSON la evidencia registrada para el método exacto. Incluye faltantes conocidos. |
| `arca qr check` | Lee un JSON o URL de QR por línea desde la entrada estándar. Solo indica validez estructural. |
| `arca qr encode` o `arca qr decode` | Convierte el mismo lote a URL o JSON normalizado. El resultado contiene datos sensibles. |
| `arca preview 58` | Lee un JSON o URL y escribe una vista previa marcada en PDF. También admite 80 y a4. |
| `arca doctor pem CERT KEY` | Comprueba el certificado y la clave PEM sin cifrar. |
| `arca doctor encrypted CERT KEY` | Comprueba el certificado y la clave PEM cifrada. Lee la contraseña por entrada estándar. |
| `arca doctor pfx BUNDLE` | Valida el par de un archivo PKCS#12 protegido con contraseña. |
| `arca csr SUBJECT_JSON ENCRYPTED_KEY` | Firma una solicitud PKCS#10 con una clave RSA cifrada existente. Redirigí la salida a un archivo privado. No se transmite. |

## Datos privados

Guardá los archivos fuera de Git, con permisos restrictivos, por ejemplo con `umask 077`. Separá las claves por ambiente. En los modos cifrados pasá la contraseña directamente desde un gestor por una tubería. Nunca la incluyas en argumentos ni en el historial. Se admite una línea de hasta 4096 bytes incluyendo el salto de línea opcional. PFX requiere UTF-8. Cada archivo de entrada admite hasta 1 MiB.

Doctor verifica vigencia, tipo y coincidencia del par. Informa días completos restantes y alerta a 30 días. El trámite de [certificación y asociación](https://www.arca.gob.ar/ws/documentacion/wsaa.asp), la confianza en la autoridad, el ambiente y los permisos se verifican aparte. Para la solicitud usá un objeto JSON con tres cadenas, `organization`, `common_name` y `cuit`. Se requiere una clave RSA cifrada de al menos 2048 bits. Se usa el [formato oficial](https://www.arca.gob.ar/ws/WSASS/html/generarcsr.html) y se comprueba la firma SHA-256 antes de escribir. El CSR contiene datos del titular.

El lote admite hasta 10.000 líneas y 8 MiB. Si hay datos inválidos se rechaza antes de escribir. Descartá archivos parciales si falla la escritura. Un QR válido no demuestra autorización. Código de salida 0 para operación local completa, 1 para datos inválidos o fallo de entrada o salida y 2 para uso incorrecto.
