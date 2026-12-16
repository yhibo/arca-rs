# arca · Electronic invoicing from the terminal

English · [Español](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/README.es.md) · [Voucher format](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/invoices.md)

`arca-rs-cli` installs `arca`. Automate tasks with CLI commands or run `arca ui` to create invoices in its interactive terminal interface (TUI). Practice with the [homologation tutorial](#homologation) or an offline simulator without credentials.

**Development version.** The videos, `invoice types`, `--issue`, `--passphrase-line` and new shortcuts use this checkout. Run `cargo install --path tools/arca-rs-cli --locked` at the repository root to try them. The crates.io command installs the published release.

[Automation and JSON contract](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/direct.md) · [Headless demo](https://arca.yhibo.dev/assets/cli/automation.mp4)

[![Simulating a class C sale and saving the resulting draft PDF](https://arca.yhibo.dev/assets/cli/walkthrough.gif)](https://arca.yhibo.dev/en/cli/)

[From a sale to a PDF in the TUI](https://arca.yhibo.dev/en/cli/) · [MP4](https://arca.yhibo.dev/assets/cli/walkthrough.mp4) · [Draft PDF from the video](https://arca.yhibo.dev/assets/cli/borrador.pdf) · [First run](https://arca.yhibo.dev/assets/cli/onboarding.png) · [Dashboard](https://arca.yhibo.dev/assets/cli/dashboard.png) · [Actions](https://arca.yhibo.dev/assets/cli/palette.png) · [Customer](https://arca.yhibo.dev/assets/cli/invoice.png) · [Review](https://arca.yhibo.dev/assets/cli/review.png)

| Goal | Start here | Where the data lives |
|---|---|---|
| Set up production | [Getting started](#production) or `arca guide` | ARCA and local journal |
| Review a sale before issuing | [Customer, print settings and draft](#print-settings-and-drafts) | Profile and private local files |
| Practice with the keyboard | `arca init --demo` then `arca` | Persistent local profile |
| Integrate an application | [HTTP simulator](#http-simulator) | Process memory |
| Explore the SDK from an assistant | [MCP](#mcp) | No profile access |
| Query ARCA's test services | [Homologation](#homologation) | Test services and local journal |
| Check a QR or certificate | [Local diagnostics](#local-diagnostics) | Files and standard input |

## Installation

Install [`arca-rs-cli`](https://crates.io/crates/arca-rs-cli) with Rust 1.90 or later, Cargo and the system linker. The `arca` binary includes the interactive interface. Use the [`arca-rs` library](https://crates.io/crates/arca-rs) to call ARCA from Rust code.

```sh
cargo install arca-rs-cli --locked
arca --version
arca help invoice
```

TLS and WSAA signing use rustls and RustCrypto by default, without OpenSSL or a C compiler. To switch **both**, append `--features openssl` or `--features aws-lc-rs` to the install command. These options have [native prerequisites](https://github.com/yhibo/arca-rs/blob/main/CONTRIBUTING.md#prepare-a-checkout). OpenSSL takes precedence if both are enabled. Check `crypto_backend` with `arca --version`. The default `checks` feature enables `qr wscdc` and `verify`.

You can also download a [prebuilt binary](https://github.com/yhibo/arca-rs/releases/tag/v0.2.0) and [verify it](https://github.com/yhibo/arca-rs/blob/main/docs/releasing.md#verify-downloaded-cli-binaries). To build from the repository root without installing, run `cargo build --locked -p arca-rs-cli` followed by `target/debug/arca --help`. The examples below assume `arca` is on your `PATH`.

### Test your printer before setting up a profile

Choose a new path each time. The sample is clearly marked and carries the QR from [ARCA’s public example](https://www.arca.gob.ar/fe/qr/documentos/QRespecificaciones.pdf). Scan it to check print quality. It does not certify a real transaction.

```sh
arca invoice sample --output sample-a4.pdf
arca invoice sample --paper 80 --output sample-80.pdf
arca invoice sample --paper 58 --output sample-58.pdf
```

[A4](https://arca.yhibo.dev/assets/examples/sample-a4.pdf) · [80 mm](https://arca.yhibo.dev/assets/examples/sample-80.pdf) · [58 mm](https://arca.yhibo.dev/assets/examples/sample-58.pdf)

## Production

Run `arca` and choose **Configurar producción** or run `arca guide` for the command sequence. Put the represented CUIT in a private `emisor.txt` file, replace `PUNTO` with a point of sale enabled for Web Services and choose the applicable class. These steps end at a draft review.

```sh
arca init --profile Negocio --issuer-file emisor.txt --point PUNTO --class C --env production
arca --profile Negocio login --cert cert.pem --key clave.pem
arca --profile Negocio readiness
arca --profile Negocio invoice last
arca --profile Negocio invoice create factura.json
```

- For an encrypted key, add `--encrypted` to `login`. The full-screen assistant asks for a hidden passphrase. In scripts, pipe it from your password manager on each operation that uses the key.
- After [homologation](#homologation), you can replace the first command with `arca --profile Pruebas promote --profile Negocio --point PUNTO`. This creates a new active profile with the same issuer and class. Credentials, vouchers, contacts, templates and test numbering stay separate.
- The active profile is used when you open `arca`. Pin scripts with `--profile`. Installation alone never selects production. Unscoped `health` always checks homologation. Use `arca --profile Negocio health --all` for live endpoints.
- **Issuing may create a real tax record.** In the review workflow, check all fields before appending `--submit --confirm ID --approve TOKEN` to the create command. Copy `id` and `confirmation` from the preview. Editing the request or changing the profile invalidates the code. This local review is independent of ARCA authorization.
- Append `--pdf factura.pdf` to save the voucher before printing. For an output failure use `invoice get ID` and recover the PDF with `invoice pdf ID --output otra.pdf`. For an uncertain decision use `invoice reconcile ID`. Avoid resubmission.
- **Evidence** · Production behavior was tested locally with synthetic data. Live tests used [read-only homologation checks](https://github.com/yhibo/arca-rs/blob/main/docs/verification.md). Review the [supported scenarios](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/invoices.md) and coordinate numbering with any other systems using your series.

### Daily checks and tools

| Task | Command and result |
|---|---|
| Check the issuer | `readiness` checks WSAA, active point of sale, activities and numbering. Investigate `ready: false`. It does not reserve numbers. |
| WSFE 602 | `points list` and `activities list` return `status: no_results`, `code: 602` and `rows: []` when WSFE [finds no records](https://www.arca.gob.ar/fe/ayuda/documentos/wsfev1-RG-4291.pdf#page=21). Review the issuer, environment and Web Services registration. A test result cannot establish the production registration. |
| History and tables | `invoice recent 11 5` looks up the latest five C invoices. Append `--offline` or `--refresh` to [use the cache or refresh the results](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/invoices.md#online-and-offline-queries). See `tables currencies` and `help tables` for available catalogs. |
| Registration and FCE | `taxpayer lookup self` reports VAT evidence for review. `fce threshold CUIT AAAAMMDD` retrieves the dated credit invoice threshold. Avoid identifiers in shared shell history. |
| Verification | `verify ARCHIVO_QR` or `verify --manual datos.json` to check CAI, CAE or CAEA in pesos. Run `help verify` for the fields. |
| Monotributo | `monotributo categories` and `monotributo simulate -` compare local inputs with a [dated table](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/monotributo.md). `monotributo current` checks the issuer’s registration. |
| Local data | `data status` and `data backups` show storage and daily backups. `completions install zsh DIRECTORIO` writes completions without editing shell settings. Bash and Fish are also supported. |

## From JSON to PDF in one call

Start with a fresh private workspace in the development build. These commands create a local profile and simulate a sale.

```sh
arca init --demo
arca invoice types
arca invoice example C > venta.json
arca --json --profile "Taller Demo" invoice create venta.json --issue sandbox --pdf venta.pdf
```

The response has `state: simulated`, `submitted: false` and `pdf_saved: true`. The PDF is marked as a draft. For application use, parse the JSON and check the state before continuing. To see a fictitious invoice with a QR code, use `arca invoice sample --output sample.pdf`.

For an authorized integration, `arca --json --profile Negocio invoice create venta.json --issue production --pdf venta.pdf` **requests a real fiscal authorization**. Supply your own data and pin the profile and environment in the application. Use the test profile with `--issue homologation` for ARCA testing. Omit `--issue` to keep the review step.

| Prepare | Example template |
|---|---|
| Invoice A, B or C | `arca invoice example A`, `B` or `C` |
| Debit note B, credit note C, receipt A | `arca invoice example 7`, `13` or `4` |
| Exports and E notes | `arca invoice example E-goods`, `E`, `E-other`, `20` or `21` |
| MiPyME A, B, C and notes | `arca invoice example 201`, `206` or `211`. Use `invoice types` to select a note. |
| Batch | `arca invoice example batch > lote.json` generates two C invoices for a new series. |

For an authorized test profile use `arca --json --profile Pruebas invoice batch lote.json --issue homologation` with your own test data. Each remote row is recorded separately. A rejection or uncertain result stops the remaining rows. For encrypted keys and JSON on the same pipe, see [input framing and recovery](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/direct.md). `invoice last` does not reserve a number. Coordinate issuers using separate `ARCA_HOME` directories.

## Your first PDF

In a Unix-like shell, start in a private temporary directory. This keeps the sample files and practice history separate from other profiles and from Git.

```sh
umask 077
cd "$(mktemp -d)"
export ARCA_HOME="$PWD/state"
arca init --demo
arca invoice example C > factura.json
arca invoice create factura.json
```

Check the `Taller Demo` draft. The example uses today's date in Argentina, point of sale 1 and one unit of `Muestra` for **100.00 PES**. At this stage, `state` is `draft` and `submitted` is `false`. No number has been reserved. Save the simulation in this profile with the following commands.

```sh
arca invoice create factura.json --confirm
arca invoice list
arca --json invoice get 0001-00000001
arca invoice pdf 0001-00000001 --output prueba.pdf
```

Look for `Simulación local guardada. Sin validez fiscal.` and a `state` of `simulated`. `prueba.pdf` is an A4 draft without a CAE authorization code or QR. For thermal paper, add `--paper 58` or `--paper 80` and use a fresh filename. `invoice pdf`, `export` and `backup` refuse existing destinations. Shell redirection with `>` can overwrite files.

The generator always proposes number 1. Running `init --demo` again selects the existing profile and keeps its history. Next, use `arca invoice last 11` or let `invoice new` pick the next local number. On other profiles, use the ID returned by the CLI, such as `0001-00000001` for the profile's default invoice type or `013-0001-00000001` for a class C credit note.

Confirming the same simulated request again returns the existing entry with `reused: true` and `submitted: false`. Changing its contents while keeping the same ID produces an error.

### Print settings and drafts

Stay in the demo profile. Save the printed issuer name and your usual paper size. Then prepare a sale and preview it on 58 mm paper.

```sh
arca profiles print example > impresion.json
arca profiles print set impresion.json
arca --json profiles print show
arca fc --template Muestra --customer "Cliente de prueba" --save-draft venta.json
arca invoice create venta.json --preview-pdf vista.pdf --paper 58
```

Reopen `venta.json` with `arca invoice create venta.json` or press `J` from the console home screen. `vista.pdf` is marked as a draft without a CAE or QR. Each option creates a new file. Saving a draft leaves the journal and numbering unchanged and sends nothing to ARCA. Use either option with `invoice new` or `invoice create` separately from confirmation.

To load preferences from standard input, use `arca profiles print set - < impresion.json`. `arca profiles print clear --confirm` removes preferences for the selected profile. Saved vouchers retain their data. Review [print fields and limits](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/invoices.md#print-details) before entering business information.

### Contacts and history

With `Taller Demo` active, add a fictional customer, find them by document number and save a local simulation.

```sh
arca contacts add Sur 87654321 5 --name "Almacén Sur" --address "Calle de prueba 12" --email caja@example.invalid
arca contacts search 87.654.321
arca contacts update Sur 87654321 5 --clear-email
arca fc --customer Sur --template Muestra --payment-terms Contado --note "Retiro en local" --confirm
arca contacts history Sur
```

Each profile has its own contacts. Use the alias to select a customer in the terminal. The voucher shows `--name` when set and otherwise the alias. The email stays in the address book. `search` matches an alias, name, address, email or part of a document number. Supply the alias, document and VAT status again when editing. `update` preserves omitted optional fields. Use `--clear-name`, `--clear-address` or `--clear-email` to remove them.

To add a recipient from a saved voucher, use `arca contacts from-invoice ALIAS ID` with a new alias. It copies the name, document, VAT status and address if available. The address book distinguishes document types even if two IDs share the same digits. `history` tracks document type and number even if the name changes. Both operations require an identified recipient and a saved simulation or a locally verifiable authorization. In the history, `omitted` counts matching entries without sufficient confirmation.

Use `--document-type` to keep the document type. New sales inherit `--payment-terms` and `--note`, which you can override in a draft or remove with `--clear-payment-terms` and `--clear-note`. See [customers and history](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/invoices.md#customers-and-history) for CUIL, CDI and using an overseas customer in an export invoice.

## Interactive assistant

Open `arca` or `arca ui` in a terminal. Choose `N` for production, `H` for the tutorial or `D` for offline practice. With an active profile use `L` for queries, `J` to review a JSON file and `M` for monotributo.

On the home screen, press `/` or `Ctrl+K` and type `fact` or `homologacion`. Use the arrow keys and `Enter` to choose a command. `Ctrl+U` clears the search and `Esc` returns. In the voucher list, press `R` to repeat or `P` for print options.

**In development.** A scrollbar shows which part of the home menu is visible. In a choice field, press `Enter` to list the options or type a name or code, such as `15` for the VAT status. A check mark (✓) identifies the current value. Move with `↑` and `↓`, apply with `Enter` or cancel with `Esc`. Press `F5` to continue from the last field. On a review or record, `Enter` lists the available actions.

To save a PDF during review, press `P`, choose a paper size with `←` or `→` and press `Tab`. Enter a new file path and press `F5` to save. Drafts do not reserve a number or include a CAE or QR code.

Use `ARCA_MOTION=off arca` for a still interface or `NO_COLOR=1 arca` to also disable color.

| Screen | Keys |
|---|---|
| Home | `F` invoice, `C` vouchers, `A` contacts, `P` templates, `E` export, `V` activity, `S` services, `G` settings |
| Form | `Tab` and `Shift+Tab` move between fields. `F2` opens contacts when entering a recipient and `F3` picks a template when adding a line. `F5` validates. |
| Profile and contacts | Press `G` then `P` to edit print settings for the **active profile**. In `A` select a contact and press `H` for their history. |
| Review | Check the customer, items and total. `J` saves the JSON and `P` previews the PDF. Neither submits the voucher. In sandbox, `S` saves a simulation. For ARCA, `E` opens manual confirmation. |
| Lists | `/` filters and `Enter` opens a row. On a saved voucher, `P` reprints it and `R` starts a new draft from a supported invoice or receipt. |
| Help and exit | `F1` shows the guide, `Esc` goes back and `Ctrl+C` exits. |

For line-by-line navigation use `ARCA_CONSOLE=plain arca` and enter `:ayuda`. In the development version, `:opciones` lists choices for the current field. When input or output is redirected, `arca` without arguments prints help.

### New terminal workflows

- In A and B profiles, choose the class for each invoice, receipt or MiPyME invoice. The profile supplies the default. Changing it requires identifying the recipient again. Notes and repeats retain the original class.
- Press `T` for exports and MiPyME. Choose `E` for services, `B` for goods, `O` for other exports or `M` for electronic credit invoices. From Home use `A` then `X` to add a foreign customer. `F2` filters compatible contacts.
- In `C` open the original invoice and choose `N` or `D` for a credit or debit note. Guided MiPyME notes require a goods invoice.
- On individual review, `G` combines the sale and PDF. Choose paper, press `Tab`, enter a new path and press `F5`. For ARCA, read to the end and enter the code once. Use `P` to save just a draft.
- At Home, `O` imports a JSON array. Review every row. Use `S` in sandbox. For ARCA, reach the end, choose `E` and enter the code. Open results with `Enter`. Depending on the result, `P` prints, `X` reconciles and `K` corrects a rejection. Use `C` later to recover each voucher by ID.

### Desktop shortcut

To open the assistant from your desktop, run this command once in a private folder outside Git. Choose a new directory name.

```sh
arca desktop create "Arca"
```

Inside the new folder, open `Arca.command` on macOS, `arca.desktop` on Linux or `Arca.cmd` on Windows. Linux uses the system terminal icon and your desktop may ask you to approve the launcher. Creation only writes the local shortcut. It does not launch programs or change preferences or menus.

The shortcut runs `arca ui` using the absolute path to the current binary. Without a global install, use the executable path in place of `arca`. Keep the binary in a stable, trusted location. Choose a simple path without shell expansion characters. Windows requires a local drive and an ASCII executable path. The launcher stores no credentials, profile or `ARCA_HOME`. It inherits the desktop environment, which may differ from your terminal. Recreate the shortcut if you move the binary. To remove it, delete the launcher file.

## From a template to a batch

The demo profile already has a customer and a template. Try the first command to calculate the next voucher without saving it. The remaining commands add two sample records, prepare another draft and export the saved history.

```sh
arca invoice new --template Muestra --customer "Cliente de prueba"
arca contacts add Mostrador 0 5
arca templates add Caja "Caja de muestra" 125.50
arca invoice new --template Caja --customer Mostrador
arca export csv historial.csv
arca export json historial.json
```

- Run `arca --profile Negocio vat-book sales 2026-11` to review a closed month. Add `--output IVA-2026-11` to write both [sales VAT book files](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/vat-book.md). Coverage is limited to verified local A and B sales across production profiles of the same issuer. Check for gaps and special cases before importing. Nothing is submitted to ARCA.
- `contacts` takes an alias, CUIT, DNI, CUIL or CDI and a VAT status code. `0 5` means an unidentified final consumer and is limited to class C product invoices. `templates` takes a name, description and amount. Both support `list`, `get NAME`, `update` with the same arguments as `add` and `remove NAME --confirm`. Removing an entry preserves existing vouchers.
- For a single line use `arca invoice new --description Muestra --amount 100.00`. Classes A and B require `--customer` or `--name`, `--document-type`, `--document` and `--vat-status`. You can supply `--date YYYYMMDD`, `--number N` and `--vat 21` where applicable. In sandbox, append `--confirm` to save.
- For multiple lines, notes, receipts, MiPyME credit invoices or service exports, see the [JSON schema and limits by type](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/invoices.md). `arca invoice example` generates `A`, `B`, `C`, `E` or `FCE` examples. Supply amounts as decimal strings such as `"100.00"`. `invoice create` accepts a file of up to 1 MiB or `-` for standard input.
- To generate a debit or credit note, use its numeric code, for example `arca invoice example 21`. Debit/credit pairs are 20/21 for E and 202/203, 207/208 or 212/213 for MiPyME classes A, B or C. Consult the [voucher guide](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/invoices.md) for original document references and limits by regime.
- `arca invoice batch lote.json` validates a JSON array of 1 to 100 vouchers, up to 8 MiB, numbered consecutively per type. In sandbox, `--confirm` saves locally. For ARCA review [sequential submission and recovery](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/invoices.md#queries-recovery-and-pdf). `export` saves profile summaries. For a full voucher, read the `invoice` field of `arca --json invoice get ID`.

The shortcuts `fa fb fc`, `ra rb rc`, `nca ncb ncc` and `nda ndb ndc` select invoices, receipts, credit notes and debit notes by class. They use the `invoice new` review. For services use `--service-start`, `--service-end` and `--due` in YYYYMMDD. For a simple adjustment add `--original ID --original-date YYYYMMDD`. See `invoice example B-foreign`, `invoice example E-goods` and `invoice example E-other` for foreign currency and export examples.

In the assistant, an identified recipient lets you choose a currency other than `PES`. Enter the ARCA code, the peso exchange rate per unit and the payment currency. Check the exchange market closures before proceeding. Repeating a foreign currency voucher or creating a linked note keeps the original currency and asks for a new rate. Enter line prices in the selected currency.

## HTTP simulator

Exercise your client with synthetic data. The server uses a sample issuer and an in-memory store independent of `ARCA_HOME`. Stopping it with `Ctrl+C` discards the data. Other local processes could read it. Keep it off external networks.

In one terminal start `arca sandbox start --port 8765`. If you omit the port or use `--port 0`, set `base` to the URL printed by the server. `--once` exits after the first connection, even a health check. For these three calls leave `--once` off and open a second terminal.

```sh
base=http://127.0.0.1:8765
curl -q --noproxy '*' -i "$base/health"
arca invoice example C | curl -q --noproxy '*' -i \
  -H 'Content-Type: application/json' --data-binary @- "$base/v1/invoices"
curl -q --noproxy '*' -i "$base/v1/invoices/0001-00000001"
```

Use `127.0.0.1` and the exact port. Requests carrying `Origin`, `Authorization` or `Cookie` are refused. `GET /health` checks the simulator. **`arca health` connects to ARCA's WSFE homologation service**, even without a profile.

| Result | Meaning |
|---|---|
| `201` / `200` on POST | New voucher / same ID and contents. Both keep `submitted` at `false`. |
| `409` / `404` | ID reused with different data / requested ID missing. |
| `400` / `415` / `422` | Incompatible JSON / missing `application/json` / invalid voucher. |
| `413` / `507` | Unreadable body or over 128 KiB / reached the 256-record limit. |

The simulator validates content and catches ID conflicts. It does not reproduce fiscal authorization or the local profile's sequential numbering.

## MCP

In an MCP client, configure the `arca` executable with arguments `["mcp","serve"]` and `stdio` transport. It supports local lookups and validation with a sample issuer. It has no access to profiles, user files or ARCA services. Use synthetic data in the client as well. To explore the tools without installing another program, try the session below.

```sh
arca mcp serve <<'JSON'
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"demo","version":"1"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/list"}
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"services","arguments":{"query":"wsfe"}}}
JSON
```

Send one JSON-RPC message per line, up to 128 KiB per message. `preflight` takes `service` and `operation` to inspect homologation. `validate_invoice` takes an `invoice` JSON object and returns total, currency, service and `submitted: false`. Check `result.isError` before interpreting `result.content`.

## Homologation

Start with `arca health --all` for five parallel public health checks in homologation. No profile is opened. Use `arca health wsfexv1` for one service. Status is `ok` when application, database and authentication all report OK. A failed connection returns `unavailable`, missing fields return `incomplete` and a component reporting a problem returns `degraded`. Any failed check sets exit code 3 with details on stdout. Public health does not establish account permissions.

Open a **separate shell** and choose a persistent private directory. The default workspace is `~/.arca`. Set `ARCA_HOME` before creating the profile to change it. Use only the identity, certificates and grants assigned to testing. Queries may expose issuer data and submission records an operation with ARCA's test services.

1. Check [enrollment and service grants](https://github.com/yhibo/arca-rs/blob/main/docs/enrollment.md). If you need a key, `arca keygen clave.pem` creates an encrypted PKCS#8 file. To request a certificate, use `arca csr sujeto.json clave.pem > solicitud.csr`. Both require the passphrase via a pipe. Read [Protect the data](#protect-the-data) before generating files.
2. Create the profile with `arca init --profile Pruebas --issuer-file emisor.txt --point POINT --class C --env homologation`. Supply your assigned point and class. Select one issuer option. With `--issuer-file FILE`, use a private UTF-8 file of up to 64 bytes containing the 11-digit test CUIT. The alternative `--issuer CUIT` exposes the identifier in process arguments and may leave it in shell history. Check `arca summary`. Each combination of environment, issuer and point of sale has a single history within that workspace.
3. Validate the pair and link the paths. In the examples, `leer-secreto` stands for **your secret manager's command** that outputs a single line to standard output. Replace it on each line. Never type the passphrase as an argument.

```sh
leer-secreto | arca doctor encrypted cert.pem clave.pem
leer-secreto | arca --profile Pruebas login --cert cert.pem --key clave.pem --encrypted --service wsfev1
leer-secreto | arca --profile Pruebas points list
leer-secreto | arca --profile Pruebas invoice last 11
```

`login` obtains or reuses a WSAA ticket. `business_access: "unchecked"` means service access still needs confirmation. To request a different audience, run `login --service SERVICE` using the linked paths. With an encrypted key, **every authenticated command** requires the pipe, even with a valid ticket. Supply vouchers for submission as files because the passphrase uses standard input.

| Command in the test profile | Service and purpose |
|---|---|
| `points list`, `rates DOL [YYYYMMDD]` | `wsfev1` for points of sale and exchange rates |
| `arca activities list` | Look up the issuer’s activities in `wsfev1` with code, order and description. When WSFE returns only code 602 and no rows, the CLI reports `no_results`. An empty list without that code, incomplete rows or a mix of errors still cause the command to fail. |
| `arca taxpayer lookup self` | Look up the profile issuer’s registration status v2 using `ws_sr_constancia_inscripcion`. For another authorized test CUIT use `taxpayer lookup CUIT`. |
| `verify QR_FILE` | `wscdc` for one peso-denominated QR as JSON or URL. Requires `checks`. |
| `invoice last 19` | `wsfexv1` for the last voucher number and `last_export_id` |
| MiPyME credit invoice | Requires `wsfecred` to check the obligation and `wsfev1` to request authorization. |

### Submit once and reconcile

Prepare your own homologation file using the [voucher guide](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/invoices.md). `arca --profile Pruebas invoice create pedido.json` validates locally. Review the ID, recipient, total, date and sequence. `invoice last` looks up the last number without reserving the next one. Coordinate with any other systems sharing the sequence.

Only when you intend to transmit, use `leer-secreto | arca --profile Pruebas invoice create pedido.json --submit --confirm ID` for an encrypted key. Replace `ID` with the exact value from the draft. The CLI records `pending` before requesting authorization. If interrupted, keep the original and journal and avoid retrying.

| State | Next step |
|---|---|
| `approved` or `observed` | Review codes and observations with `invoice get ID`. You can generate a homologation PDF. |
| `rejected` | Review the explicit rejection. Read the codes with `invoice get ID` before preparing a correction. |
| `pending` or `conflict` | Run `leer-secreto \| arca --profile Pruebas invoice reconcile ID`. The lookup compares the response against the local record. An empty result leaves the case unresolved. |

`invoice get ID` reads local history. `invoice lookup ID` returns a summary that may come from the cache. `invoice lookup ID --refresh` forces a read from ARCA without changing the journal. `invoice reconcile ID` updates the record without resubmitting. A pending or conflicting operation blocks further submissions of the same type in that profile. For exports, this blocks E submissions across all points of sale in the workspace for the same issuer and environment.

**Only after an explicit rejection in homologation**, use `invoice last TYPE` to check that the number is still available and validate the corrected file without submitting. To request authorization for the same ID, use `leer-secreto | arca --profile Pruebas invoice create corregido.json --correct-rejected --submit --confirm ID`. Fiscal data must differ from previous rejected attempts. Earlier codes remain in `rejected_attempts`. Read the [correction guide](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/invoices.md#correcting-an-explicit-rejection) before confirming.

## Profiles, automation and backup

`arca profiles list` shows the active profile. Switch it for the assistant with `arca profiles use "Taller Demo"` or put `--profile` before a command for a single invocation. Explore commands with `arca help`, `arca help invoice` and `arca completions bash`, `zsh` or `fish`. Completions go to standard output.

```sh
arca --json --profile "Taller Demo" summary
arca --json services wsfe
arca --json operations FECAE
arca --json logs --limit 10
```

`--json` lets you process results without parsing tables. `arca --json logs --follow` streams one JSON event per line until `Ctrl+C`. History retains up to 2,000 events across the workspace with sequence, Unix time, action and result. For `arca --json health` inspect `healthy`. For `verify` check `outcome`.

| Exit | Meaning |
|---|---|
| `0` | Command completed. Check the service or voucher status when applicable. |
| `1` | Validation, I/O or service access failed. |
| `2` | Usage error or incomplete initial setup. |
| `3` | Service unavailable, `ready: false`, `pdf_saved: false`, batch stopped or a voucher needs attention. Voucher result is `rejected`, `pending` or `conflict`. Read the result on stdout before deciding what to do. |

With `--issue`, exit `3` indicates rejection, `4` requires reconciliation and `5` means the voucher was saved but PDF output failed. Use `invoice pdf ID --output another.pdf` to recover it without resubmission. Other workflows retain the codes above.

Single-user state lives in **unencrypted** JSON in `~/.arca` or the absolute path `ARCA_HOME`. The limit is 64 MiB. On Unix use mode `700` on the directory and `600` or `400` on private keys. If another command holds the lock, wait and check the state. The lock does not coordinate with other machines or directories.

Contacts, email addresses, print settings and vouchers are stored in plain text, including in backups. Use the same care with drafts, PDFs and exports. Use the interactive console to keep names and addresses out of shell history. Command-line arguments may be visible to others.

- `arca backup copia.json` saves all profiles, linked paths, events and vouchers. The daily copy under `backups/` preserves the state before the first change that day to an existing file. Protect both copies like the original. They exclude key material, tickets and the [query cache](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/docs/invoices.md#online-and-offline-queries).
- `arca restore copia.json` requires a new, empty `ARCA_HOME`. Only use your own trusted backups. Restoring unlinks credentials. Link them again and check numbering and outstanding operations against ARCA before continuing.
- Encrypted tickets live in `tickets/`. The key is generated in `.arca-session-keys` next to the data directory or in the private absolute path `ARCA_KEY_HOME`. Supply an existing 32-byte binary key with `login --ticket-key FILE` alongside `--cert` and `--key`. Keep it separate from the data. `arca logout` unlinks profile paths and leaves files, grants and tickets intact.

## Local diagnostics

These commands work offline without a profile. They retain their own output formats, even with `--json`. `doctor pfx`, `doctor --trust` and `rotation` require a build with `--features openssl`.

| Command | Input and output |
|---|---|
| `arca manifest wsaa wsfev1 wscpe` | Print a dependency on the published SDK with the minimum Cargo features. Never enables production. |
| `arca service ws_sr_padron_a5` | Look up one of 73 catalog entries, including five retired services. Suggest a replacement for review without redirecting. A `null` in `named_operations` means the inventory is unknown. |
| `arca preflight homologation wsfev1 FEParamGetPtosVenta` | Show protocol, authentication, WSAA audience and possible side effects. With `production`, identify disabled routes or those needing review. No live service or grant checks. |
| `arca relationship delegate accepted wsfev1 FEParamGetTiposMonedas` | Show the next manual step for a production designation. See [stages and roles](https://github.com/yhibo/arca-rs/blob/main/docs/enrollment.md). |
| `arca status wsfev1 FECAESolicitar` | Print the bundled evidence for this operation as JSON, including known gaps. Works offline. |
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

Use the default `checks` feature to check whether every QR in the batch can build a WSCDC request. Save the CSV example above in a temporary directory and replace `muestra.csv` with its path.

```sh
arca qr wscdc --original-currency --csv --input muestra.csv
```

The sample is in dollars. Without `--original-currency` only peso amounts are accepted. With it the printed amount is preserved without conversion. Each valid row produces `{"valid_request":true,"submitted":false,"authorization":"unchecked"}`. One invalid row prevents output for the entire batch. Data stays on the machine. Foreign-currency acceptance by the service still needs independent confirmation. To check the eventual response or prepare a CAI lookup, use [arca-rs-checks](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-checks/README.md).

## Match the evidence to the version

`manifest` recommends the Cargo requirement `0.2.0` for the SDK. Cargo can resolve a compatible patch. In `status`, `cli_version` identifies the tool, `manifest_sdk_requirement` gives the Cargo requirement and `catalog_source` is `workspace`. The [operation matrix](https://github.com/yhibo/arca-rs/blob/main/docs/coverage.md) is embedded at build time. Update the CLI to pick up new evidence.

For example, `arca status wsrgiva consultarConstanciaPorLote_v2` reports a possible write because the consultation may notify the taxpayer. SDK 0.1.0 treated that method, ten customs detail queries and SCA accepted invoice retrieval as reads. On that release, a lost reply may lack `Error::Uncertain` for these methods. Reconcile the result before considering another request.

## Preview a draft

`preview` prints only the voucher type, issue date and total with currency under `BORRADOR - SIN VALIDEZ`. It omits the original-copy label, QR, authorization, voucher number and party identifiers. The draft still contains sensitive data. For a QR printing test, run the [receipt example](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-pdf/examples/receipt.rs) with its fixed public vector.

## Protect the data

Treat JSON responses, history, PDFs and exports as private data. Avoid logging arguments that contain identifiers or sending data to shared logs. Keep keys, subjects and output in a restricted directory outside Git. Use separate material for each environment and a private file creation mask such as `umask 077`. For encrypted inputs, pipe a single nonempty passphrase directly from a secret manager. No secret belongs in a command argument or shell history. Limit the passphrase to 4096 input bytes including an optional line ending. PFX requires UTF-8. Key files, bundles and subjects are limited to 1 MiB each.

Doctor checks key strength, matching and validity times. It reports remaining whole days and a 30-day warning. By default it checks the pair only. Check the [official certificate process](https://www.arca.gob.ar/ws/documentacion/wsaa.asp) separately. CSR input is a JSON object with exactly three string fields, `organization`, `common_name` and `cuit`. Use an existing encrypted RSA key of at least 2048 bits. The request uses the [official subject layout](https://www.arca.gob.ar/ws/WSASS/html/generarcsr.html), SHA-256 and a self-signature check. The resulting CSR contains taxpayer data.

The `qr` commands accept batches of up to 10,000 lines and 8 MiB. Invalid input aborts the entire batch before writing. A writer failure can leave a partial output file. Never infer authorization from a QR. These local diagnostics use exit codes 0, 1 and 2.

## Prepare a rollover

Build with `--features openssl`. Use `homologation` or `production` for ENV. This label identifies the trust bundle you selected. Verify its provenance independently. ROOTS contains explicit trust anchors. CURRENT and NEXT each start with the leaf certificate followed by intermediates. Extra certificates inside PKCS#12 are untrusted intermediates. Chain verification uses the local clock and does not check revocation or contact a remote service.

During overlap, require the same holder in the serialNumber field with the `CUIT …` format, a new public key and a later expiration. Validate the new key pair with `doctor --trust` and independently verify grants per service. Provision the new certificate scope, keep store generations separate and retain the previous scope until outstanding operations are reconciled. This report never authorizes activation.

## Lost a response?

Run `arca preflight homologation wsfev1 FECAESolicitar` without any tax data. The JSON includes `recovery` for all 234 operations with possible side effects. This example returns `compare_original` and lists `FECompConsultar` in `read_candidates`. Keep the original request and match the issuer, environment, outlet, type, number, amounts and outcome for each voucher. Partial matches and empty results leave the case unresolved.

For 168 operations, review one or more same-service lookups using the appropriate permissions. Choose the one that matches the original document. For the remaining 66, `manual_review` means the responsible operator needs to check the original reference. `automatic_retry` is always `false`. The command reads only the local catalog and cannot establish acceptance.

## Migrate a retired method

`arca preflight homologation wscreatevep findMyVEPByTransactionId` returns `routing = unimplemented`. Its `gap.review` identifies the SETI contract to review and the lookup keys for this transaction. Authenticated access requires an agreement and WSAUTH. No automatic redirection occurs. For the two names without a callable contract, `gap.reason` describes the blocker. See [the SETI guide](https://github.com/yhibo/arca-rs/blob/main/docs/tax.md).
