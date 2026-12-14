# arca · offline tools

English | [Español](README.es.md)

Build from the checkout with `cargo build --locked -p arca-rs-cli`. Run `target/debug/arca --help` or install locally using `cargo install --locked --path tools/arca-rs-cli`. This development binary has no submission command. Commands below assume it is on PATH.

| Command | Input and output |
|---|---|
| `arca manifest wsaa wsfev1 wscpe` | Print a dependency on the published SDK with the minimum Cargo features. Never enables production. |
| `arca service ws_sr_padron_a5` | Look up one of 73 catalog entries, including five retired services. Suggest a replacement for review without redirecting. A `null` in `named_operations` means the inventory is unknown. |
| `arca preflight homologation wsfev1 FEParamGetPtosVenta` | Show protocol, authentication, WSAA audience and possible side effects. With `production`, identify disabled routes or those needing review. No live service or grant checks. |
| `arca relationship delegate accepted wsfev1 FEParamGetTiposMonedas` | Show the next manual step for a production designation. See [stages and roles](../../docs/enrollment.md). |
| `arca status wsfev1 FECAESolicitar` | Read the development checkout's recorded evidence for the exact operation as JSON, including known gaps. No live probe. |
| `arca qr check` | Read one QR JSON object or verification URL per line on stdin. Print only a structural check per record. |
| `arca qr encode` or `arca qr decode` | Convert the same input to normalized ARCA URLs or JSON per line. The output contains sensitive invoice data. |
| `arca preview 58` | Read one URL or QR object and write a single draft PDF to stdout. Also supports 80 and a4. |
| `arca doctor pem CERT KEY` | Check a local certificate and plaintext PEM key. |
| `arca doctor encrypted CERT KEY` | Check a certificate and encrypted PEM key using a passphrase from a pipe. |
| `arca doctor --trust ENV ROOTS pfx BUNDLE` | Validate the pair and chain against explicit PEM roots. Also supports `pem` and `encrypted`. |
| `arca rotation ENV ROOTS CURRENT NEXT` | Compare two valid PEM chains locally. Does not change certificates, keys or grants. |
| `arca doctor pfx BUNDLE` | Check a password-protected PKCS#12 key and leaf certificate locally. |
| `arca csr SUBJECT_JSON ENCRYPTED_KEY` | Use an existing encrypted RSA key to sign a PKCS#10 request. Redirect stdout to a private file. No upload. |

## QR batches from files

All `qr` commands accept `--input FILE` instead of stdin. Pass `--csv` before `--input` to read the local CSV profile. Try `arca qr check --csv --input example.csv` with this [public example](https://www.arca.gob.ar/fe/qr/documentos/QRespecificaciones.pdf) adapted to the CLI format.

```csv
ver,fecha,cuit,ptoVta,tipoCmp,nroCmp,importe,moneda,ctz,tipoDocRec,nroDocRec,tipoCodAut,codAut
1,2020-10-13,30000000007,10,1,94,12100,DOL,65,80,20000000001,E,70417054367476
```

Use the exact header, UTF-8 without BOM, one row per line, a decimal point and all 14 authorization digits including leading zeros. Outer double quotes are optional around individual values. Embedded quotes, separators and line breaks are invalid in every field. Leave both recipient fields empty when they do not apply. Amounts are read as decimal text. Avoid spreadsheet conversions that can change identifiers. The 10,000-row limit excludes the header. The 8 MiB budget includes it. This template is for exchanging QR data between applications without any tax filing.

## Prepare a WSCDC voucher check

Enable the optional `checks` feature to check whether every QR in the batch can build a WSCDC request. Save the CSV example above in a temporary directory and replace `muestra.csv` with its path.

```sh
cargo run --locked -p arca-rs-cli --features checks -- qr wscdc --original-currency --csv --input muestra.csv
```

The sample is in dollars. Without `--original-currency` only peso amounts are accepted. With it the printed amount is preserved without conversion. Each valid row produces `{"valid_request":true,"submitted":false,"authorization":"unchecked"}`. One invalid row prevents output for the entire batch. Data stays on the machine. Foreign-currency acceptance by the service still needs independent confirmation. To check the eventual response or prepare a CAI lookup, use [arca-rs-checks](../../crates/arca-rs-checks/README.md).

## Match the evidence to the version

`manifest` recommends the Cargo requirement `0.1.0` for the published SDK. Cargo can resolve a compatible patch. The CLI has an independent version. In `status`, `cli_version` identifies the tool, `manifest_sdk_requirement` gives the Cargo requirement and `catalog_source` is `workspace`. The operation metadata comes from the [matrix](../../docs/coverage.md) embedded when the tool was built. Rebuild to pick up changes.

For example, `arca status wsrgiva consultarConstanciaPorLote_v2` reports a possible write because the consultation may notify the taxpayer. SDK 0.1.0 treated that method, ten customs detail queries and SCA accepted invoice retrieval as reads. On that release, a lost reply may lack `Error::Uncertain` for these methods. Reconcile the result before considering another request.

## Preview a draft

`preview` prints only the voucher type, issue date and total with currency under `BORRADOR - SIN VALIDEZ`. It omits the original-copy label, QR, authorization, voucher number and party identifiers. The draft still contains sensitive data. For a QR printing test, run the [receipt example](../../crates/arca-rs-pdf/examples/receipt.rs) with its fixed public vector.

## Protect the data

Keep keys, subjects and output in a restricted directory outside Git. Use separate material for each environment and a private file creation mask such as `umask 077`. For encrypted inputs, pipe a single nonempty passphrase directly from a secret manager. No secret belongs in a command argument or shell history. Limit the passphrase to 4096 input bytes including an optional line ending. PFX requires UTF-8. Key files, bundles and subjects are limited to 1 MiB each.

Doctor checks key strength, matching and validity times. It reports remaining whole days and a 30-day warning. By default it checks the pair only. Check the [official certificate process](https://www.arca.gob.ar/ws/documentacion/wsaa.asp) separately. CSR input is a JSON object with exactly three string fields, `organization`, `common_name` and `cuit`. Use an existing encrypted RSA key of at least 2048 bits. The request uses the [official subject layout](https://www.arca.gob.ar/ws/WSASS/html/generarcsr.html), SHA-256 and a self-signature check. The resulting CSR contains taxpayer data.

Batches accept up to 10,000 lines and 8 MiB. Invalid input aborts the entire batch before writing. A writer failure can leave a partial output file. Never infer authorization from a QR. Exit 0 means the local command completed, 1 means invalid data or I/O failure, and 2 indicates incorrect usage.

## Prepare a rollover

Use `homologation` or `production` for ENV. This label identifies the trust bundle you selected. Verify its provenance independently. ROOTS contains explicit trust anchors. CURRENT and NEXT each start with the leaf certificate followed by intermediates. Extra certificates inside PKCS#12 are untrusted intermediates. Chain verification uses the local clock and does not check revocation or contact a remote service.

During overlap, require the same holder in the serialNumber field with the `CUIT …` format, a new public key and a later expiration. Validate the new key pair with `doctor --trust` and independently verify grants per service. Provision the new certificate scope, keep store generations separate and retain the previous scope until outstanding operations are reconciled. This report never authorizes activation.

## Lost a response?

Run `arca preflight homologation wsfev1 FECAESolicitar` without any tax data. The JSON includes `recovery` for all 234 operations with possible side effects. This example returns `compare_original` and lists `FECompConsultar` in `read_candidates`. Keep the original request and match the issuer, environment, outlet, type, number, amounts and outcome for each voucher. Partial matches and empty results leave the case unresolved.

For 168 operations, review one or more same-service lookups using the appropriate permissions. Choose the one that matches the original document. For the remaining 66, `manual_review` means the responsible operator needs to check the original reference. `automatic_retry` is always `false`. The command reads only the local catalog and cannot establish acceptance.

## Migrate a retired method

`arca preflight homologation wscreatevep findMyVEPByTransactionId` returns `routing = unimplemented`. Its `gap.review` identifies the SETI contract to review and the lookup keys for this transaction. Authenticated access requires an agreement and WSAUTH. No automatic redirection occurs. For the two names without a callable contract, `gap.reason` describes the blocker. See [the SETI guide](../../docs/tax.md).
