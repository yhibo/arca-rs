# arca · offline tools

English | [Español](README.es.md)

Build from the checkout with `cargo build --locked -p arca-rs-cli`. Run `target/debug/arca --help` or install locally using `cargo install --locked --path tools/arca-rs-cli`. This development binary has no submission command. Commands below assume it is on PATH.

| Command | Input and output |
|---|---|
| `arca manifest wsaa wsfev1 wscpe` | Deduplicate the required Cargo features using the service catalog. Never enables production. |
| `arca status wsfev1 FECAESolicitar` | Read the recorded evidence for the exact operation as JSON, including known gaps. No live probe. |
| `arca qr check` | Read one QR JSON object or verification URL per line on stdin. Print only a structural check per record. |
| `arca qr encode` or `arca qr decode` | Convert the same input to normalized ARCA URLs or JSON per line. The output contains sensitive invoice data. |
| `arca preview 58` | Read one URL or QR object and write a labelled sample PDF to stdout. Also supports 80 and a4. |
| `arca doctor pem CERT KEY` | Check a local certificate and plaintext PEM key. |
| `arca doctor encrypted CERT KEY` | Check a certificate and encrypted PEM key using a passphrase from a pipe. |
| `arca doctor pfx BUNDLE` | Check a password-protected PKCS#12 key and leaf certificate locally. |
| `arca csr SUBJECT_JSON ENCRYPTED_KEY` | Use an existing encrypted RSA key to sign a PKCS#10 request. Redirect stdout to a private file. No upload. |

## Protect the data

Keep keys, subjects and output in a restricted directory outside Git. Use separate material for each environment and a private file creation mask such as `umask 077`. For encrypted inputs, pipe a single nonempty passphrase directly from a secret manager. No secret belongs in a command argument or shell history. Limit the passphrase to 4096 input bytes including an optional line ending. PFX requires UTF-8. Key files, bundles and subjects are limited to 1 MiB each.

Doctor checks key strength, matching and validity times. It reports remaining whole days and a 30-day warning. It does not verify an issuing authority, environment, delegations or service access. Check the [official certificate process](https://www.arca.gob.ar/ws/documentacion/wsaa.asp) separately. CSR input is a JSON object with exactly three string fields, `organization`, `common_name` and `cuit`. Use an existing encrypted RSA key of at least 2048 bits. The request uses the [official subject layout](https://www.arca.gob.ar/ws/WSASS/html/generarcsr.html), SHA-256 and a self-signature check. The resulting CSR contains taxpayer data.

Batches accept up to 10,000 lines and 8 MiB. Invalid input aborts the entire batch before writing. A writer failure can leave a partial output file. Never infer authorization from a QR. Exit 0 means the local command completed, 1 means invalid data or I/O failure, and 2 indicates incorrect usage.
