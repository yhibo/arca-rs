# Invoicing with `arca`

[Español](invoices.es.md) · [Direct issuance and automation](direct.md) · [Sample PDF](#print-a-sample-with-a-qr-code) · [Monotributo](monotributo.md) · [ARCA service manuals](https://www.arca.gob.ar/ws/documentacion/ws-factura-electronica.asp)

## Set up production

A confirmed submission in `production` can issue a real tax document. Run `arca guide` for an overview or start with the [homologation tutorial](#homologation-tutorial).

Put the represented CUIT without separators in `issuer.txt`. Replace `POINT` with a point enabled for the service, choose your class and use a production certificate authorized for this issuer. Keep private files outside Git. These commands stop at the preview.

```sh
arca init --profile Business --issuer-file issuer.txt --point POINT --class C --env production
arca --profile Business login --cert cert.pem --key key.pem
arca --profile Business readiness
arca --profile Business invoice last 11
arca --profile Business invoice create invoice.json
```

Add `--encrypted` to `login` for an encrypted key. Prepare `invoice.json` with [your transaction details](#json-request). The samples in this guide use synthetic data for local practice. With `invoice new`, set the printed issuer name with `--issuer-name`. It defaults to the configured issuer name, falling back to the profile alias.

**Before issuing**, review the profile, CUIT, point, date, number, recipient, description and amounts. Confirm that the voucher type and regime apply to this transaction. To issue, replace `ID` and `TOKEN` with `id` and `confirmation` from that preview.

```sh
arca --profile Business invoice create invoice.json --submit --confirm ID --approve TOKEN
```

The confirmation binds the profile and request content for local review. Preview again after any change. ARCA decides authorization. Optionally append `--pdf invoice.pdf` to save a PDF at a new path. If printing fails after approval, run `invoice pdf` separately. Never resubmit to recover a PDF.

For an application that already reviewed and authorized the sale, the single command
`arca --json --profile Business invoice create sale.json --issue production --pdf sale.pdf`
can issue a **real** invoice. It requires an explicit profile and environment. Read the
[direct workflow](direct.md) before enabling this path. It includes batch submission,
passphrase handling, exit codes and PDF recovery.

## Homologation tutorial

Use a test certificate and point in a separate profile. Prepare a test voucher with the date and number for that series. The last command requests a test authorization. Replace `ID` with the preview identifier.

```sh
arca init --profile Practice --issuer-file issuer.txt --point POINT --class C --env homologation
arca --profile Practice login --cert test.pem --key test-key.pem
arca --profile Practice readiness
arca --profile Practice invoice last 11
arca --profile Practice invoice create test.json
arca --profile Practice invoice create test.json --submit --confirm ID
```

To switch to production, `arca --profile Practice promote --profile Business --point POINT` creates a fresh profile with the same issuer and class. Choose your production point. Continue from `login` with the production certificate. Each environment retains separate records, credentials and authorizations.

## Print a sample with a QR code

Use `invoice sample` to test a printer or scanner before setting up a profile. Choose a new path for each PDF. A4 is the default. The other sizes are 80 and 58 mm thermal rolls.

```sh
arca invoice sample --output sample-a4.pdf
arca invoice sample --paper 80 --output sample-80.pdf
arca invoice sample --paper 58 --output sample-58.pdf
```

Each file shows the same fictional class A invoice. The three items add up to USD 10,000.00 before VAT. At 21% VAT the total is USD 12,100.00. The QR and CAE come from [ARCA’s published example](https://arca.gob.ar/fe/qr/documentos/30000000007_001_00010_00000094.pdf). Each page says **EJEMPLO** and **SIN VALIDEZ FISCAL**.

The command runs offline with fixed data. It accepts only the paper size and output path, leaves profiles and numbering untouched and never submits a request. For editable input, use `invoice example` in the next section.

## Offline practice

Start in an empty directory with a fresh demo profile. The example generator uses the current Argentine date and synthetic data.

```sh
arca init --demo
arca invoice example C > invoice.json
arca invoice create invoice.json
arca invoice create invoice.json --confirm
arca invoice get 0001-00000001
arca invoice pdf 0001-00000001 --paper a4 --output invoice.pdf
```

The first `create` validates the file. The second saves a simulation. The printed draft omits the CAE and QR. The paper choices also include `58` and `80` in millimeters. If you have already used the profile, run `arca invoice last 11` and choose the next available number. Use the ID returned by the command. The usual format is `POINT-NUMBER`. For a different type use `TYPE-POINT-NUMBER`.

## Customers and history

Try these examples in the demo profile. Each profile has its own address book. Use synthetic data at the command line because the shell may retain arguments in its history.

```sh
arca contacts add Norte 20000000001 5 --document-type 86 --name "Cliente Norte" --payment-terms "A 30 días" --note "Entrega en sucursal"
arca fc --template Muestra --customer Norte --payment-terms "Contado"
arca contacts update Norte 20000000001 5 --clear-note
arca contacts history Norte
```

- `--document-type` accepts CUIT (80), CUIL (86), CDI (87), DNI (96) or an unidentified consumer (99, number 0). Only CUIT supports a VAT status other than 5. For new contacts without a type, the CLI interprets eleven digits as CUIT, zero as 99 and other valid numbers as DNI. Specify CUIL and CDI explicitly. Edits preserve the stored type.
- `invoice new --customer ALIAS` and its shortcuts use the customer's address, payment terms and note. Values on the sale take priority over contact defaults, which in turn override profile defaults. `contacts update` preserves omitted optional fields. Use `--clear-payment-terms` or `--clear-note` to fall back to the profile. Email stays in the address book.
- `contacts from-invoice ALIAS ID` creates a contact from a saved simulation or a verifiable authorization. It copies the recipient's identity and any address, leaving the original sale's terms and notes behind. History matches both document type and number, keeping CUIT and CUIL separate even when the digits coincide. Type 99 is excluded from import and history. The `omitted` count covers matches without verifiable confirmation.

For foreign customers, use the WSFEX destination code and the exact tax ID as shown on the invoice. The address book uses both fields for identification and history.

```sh
arca contacts add-export Delta 212 001-DEMO --name "Estudio Delta" --address "Plaza de prueba 7"
arca invoice example E > entrada-e.json
arca invoice apply-customer Delta entrada-e.json --save-draft borrador-e.json
arca invoice create borrador-e.json
```

`contacts update-export` requires the same arguments as `add-export`. `apply-customer` accepts only a new E invoice (19) without references. It fills in `customer_name`, `export.destination`, `export.customer_id` and `export.address`, preserving the transaction's payment terms. The usual print defaults apply when the print block is omitted. It validates offline and saves to a new file without submitting or reserving a number. Before issuing, review the destination, applicable permits, payment, numbering and `export.id` in the [export guide](#fce-and-exports).

## Print details

Stay in the demo profile and choose new filenames to prepare a sale without submitting it. This example saves the issuer preferences, creates a draft and previews it on 80 mm paper.

```sh
arca profiles print example > impresion.json
arca profiles print set impresion.json
arca --json profiles print show
arca invoice new --template Muestra --customer "Cliente de prueba" --save-draft pedido.json
arca invoice create pedido.json --preview-pdf vista.pdf --paper 80
```

- `profiles print set FILE` replaces the profile settings. Use `profiles print set -` for standard input. The JSON limit is 8 KiB. Use `issuer_name` for the printed issuer name, `paper` for the paper size (`"a4"` by default, `"58"` or `"80"`) and `details` for the print fields shown below, except `customer_address`. Set the customer's address on the contact or transaction.
- `profiles print show` displays the current settings. `profiles print clear --confirm` removes defaults for future drafts. In the console, press `G` then `P` to edit the active profile. Use `--customer-address`, `--payment-terms` and `--note` with `invoice new` or its shortcuts to customize one sale.
- Choose **one output** at the end of `invoice new`, a shortcut or `invoice create`. `--save-draft FILE` saves only the JSON request to reopen with `invoice create`. Check the issuer and profile before reopening it. `--preview-pdf FILE` creates a draft without a CAE or QR. Append `--paper a4`, `--paper 58` or `--paper 80` after the PDF path to change the size. Both outputs work offline, including in a production profile. For `invoice new` outside sandbox, supply the series number with `--number` before choosing the output. They reject confirmation options and leave numbering and journal entries unchanged. In the console review screen, save with `J` or `P`.
- In A and B profiles, choose the class for each invoice or receipt. Notes and repeats retain the original class.
- On a supported invoice or receipt, `R` starts a new sale with up to 100 lines. For MiPyME, re-enter the CBU and confirm the declarations. Check the new date, number and current terms. For another copy of the original, use `P` on its detail screen or `invoice pdf ID --output copia.pdf`. Reprints use the saved transaction details even if the contact or issuer settings change. You can select a different paper size.

### Reading the PDF

Check the issuer and recipient, voucher class and number, date and terms before reviewing the items. The PDF uses Argentine punctuation. A JSON amount of `12100.00` prints as `12.100,00`. Currency codes `PES` and `DOL` appear as ARS and USD. Foreign currency vouchers also show the exchange rate.

- For A and B, prices and line subtotals are net. The breakdown uses the same VAT amounts per rate as the WSFE request. Exempt and non-taxable amounts appear separately when present. Class B vouchers for final consumers also show the VAT included in the total.
- C and E have no separate VAT breakdown. E uses the destination address, payment terms and export data from the transaction.
- On approved documents, the final page shows the QR, CAE and expiration date. Local previews and sandbox records remain drafts without a CAE or QR. For an approved transaction, follow the [reprint instructions](#queries-recovery-and-pdf).

## JSON request

Unknown fields are rejected. Use JSON integers for codes, quantities, document numbers and sequence numbers. Dates are `YYYYMMDD` strings. Monetary values are exact decimal strings with a decimal point and up to two fractional digits. Keep private data out of shell history. The CLI also accepts standard input through `arca invoice create -`. For encrypted keys, use a JSON file and supply the passphrase on stdin, or send [both through a pipe](direct.md#encrypted-key-and-json-in-one-pipe) with `- --passphrase-line` when submitting.

Discover the 24 supported codes without credentials. Each command below writes fictitious JSON to stdout. Replace the fields and confirm the issuer's eligibility before a remote submission.

```sh
arca --json invoice types
arca invoice example 1       # Invoice A
arca invoice example 7       # Debit note B
arca invoice example 13      # Credit note C
arca invoice example 15      # Receipt C
arca invoice example 19      # Export invoice E
arca invoice example 21      # Export credit note E
arca invoice example 201     # MiPyME credit invoice A
arca invoice example 208     # MiPyME credit note B
arca invoice example batch   # Two consecutive C invoices
```

A class B invoice uses this shape.

```json
{
  "voucher_type": 6,
  "point_of_sale": 1,
  "number": 1,
  "issue_date": "20261214",
  "issuer_name": "Demo workshop",
  "customer_name": "Test customer",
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
    {"description": "Sample product", "quantity": 2, "unit_price": "100.00", "vat": "21"}
  ]
}
```

The B example yields a net of 200.00, VAT of 42.00 and a total of 242.00 pesos. The issuer comes from the profile. The file supplies the printed name. The point must match the profile and fall between 1 and 99,998. Voucher numbers range from 1 to 99,999,999 per series.

Use `print` for local print details. The object and each field are optional. Omit the object to inherit profile `details` when `issuer_name` matches the configured name exactly. Supplying `print` replaces the entire set. Use `"print": {}` to omit all defaults. When reopening a file that omits `print`, review any inherited values. In the reviewed workflow, editing print details requires a fresh production confirmation and does not by itself qualify as a fiscal correction.

| `print` field | UTF-8 byte limit or format |
| --- | --- |
| `issuer_address`, `customer_address`, `note` | 200 each |
| `issuer_vat`, `payment_terms` | 120 each |
| `gross_income` | 64 for gross income tax registration text |
| `activity_start` | `YYYYMMDD`, on or before the issue date |

For E vouchers, supply the customer's address and payment only in `export.address` and `export.payment`. The CLI skips the profile's payment terms for exports. Keep preferences, contacts, JSON files, PDFs and backups in a private directory outside Git. These files contain plain text data.

### Domestic voucher types

| Class | Invoice | Debit note | Credit note | Receipt | FCE |
| --- | --- | --- | --- | --- | --- |
| A | 1 | 2 | 3 | 4 | 201 |
| B | 6 | 7 | 8 | 9 | 206 |
| C | 11 | 12 | 13 | 15 | 211 |

- Every line includes `description`, a positive `unit_price` and `vat`. The optional positive integer `quantity` defaults to 1. A and B use **net** unit prices. VAT is grouped by rate. Supply one of the strings `0`, `2.5`, `5`, `10.5`, `21`, `27`, `exempt` or `non_taxable` in `vat`. For C use `class_c`. Zero-rated, exempt and outside-scope transactions are distinct.
- Domestic transactions default to Argentine pesos. WSFE receives totals. Line descriptions remain local and appear in the PDF. The CLI limits a request to 256 lines and 32 originals. Printed text supports printable ASCII and Latin-1 characters. Use at most 120 UTF-8 bytes for `issuer_name` and 200 each for `customer_name` and `description`.
- A requires a CUIT, type 80, with VAT status 1, 6, 13 or 16. B accepts 4, 5, 7, 8, 9, 10 or 15. C follows the SDK's supported statuses. Final consumers with status 5 may present DNI 96, CUIT 80, CUIL 86 or CDI 87. The CLI supports 99 with number 0 on a [C goods invoice](#unidentified-final-consumers). Other taxpayers require a CUIT. Determine tax eligibility independently. The CLI covers ordinary regimes.
- `concept` defaults to 1 for goods. For services (2) or mixed supplies (3), add `"service":{"start":"20261201","end":"20261214","due":"20261230"}`. The due date cannot precede the issue date. Omit `service` for goods.
- An ordinary note requires **one** association method. Use `"originals":[{"voucher_type":6,"point_of_sale":1,"number":1,"issue_date":"20261214"}]` for a B invoice or `"period":{"start":"20261201","end":"20261214"}` for an associated period. Originals must be unique invoices or notes of the same class. Before submission the CLI checks each original's key, date, approval, currency and recipient. Check the outstanding balance separately.
- Receipts use the arithmetic of their class. Submission requires a current code in the WSFE catalog. The service may omit a type or reject a specific combination.

## Unidentified final consumers

In production, the CLI supports this case only for **Factura C for goods in pesos**. Set `document_type: 99`, `document_number: 0`, `vat_status: 5`, `concept: 1` and `vat: "class_c"`. After checking that identification is unnecessary, add `"identification_not_required": true` or pass `--identification-not-required` to `invoice new`.

The implemented exception covers dates from July 1, 2026 and whole transactions **below ARS 10,000,000**. Under [RG 5866/2026, arts. 1(f) and 4](https://www.boletinoficial.gob.ar/detalleAviso/primera/343656/20260629), include the buyer's CUIT when requested for an income tax deduction regardless of amount. Check for current rules and sector-specific requirements. The CLI checks date and aggregate total. The operator confirms the circumstances that software cannot determine. Sandbox and homologation also allow 99/0 practice without the declaration.

## Foreign currency in WSFE

`arca invoice example B-foreign` creates a B invoice with this top-level object.

To use the keyboard, press `F` and choose an identified recipient. Set the currency on the recipient form and press `F5`. The exchange rate accepts a decimal point or comma. Enter additional closure dates as comma-separated `YYYYMMDD` values. Repeating a voucher or preparing a linked note keeps its currency and requires a new rate and calendar review.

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

- Use the WSFE currency code and a positive peso exchange rate with up to four integer and six fractional digits. Keep prices and totals in the voucher currency.
- `same_currency` indicates settlement in the invoiced foreign currency. Include all additional exchange closures in `closures` using `YYYYMMDD`. The SDK already skips weekends. Verify the calendar before supplying an empty list.
- The CLI checks the currency catalog and the reference quote for the business day before the earlier of issue and submission. This workflow requires an exact match for either settlement option. If the agreed rate differs, this workflow is unsuitable. See [WSFE rule 10038](https://www.arca.gob.ar/fe/ayuda/documentos/wsfev1-RG-4291.pdf).
- This covers ordinary A/B/C invoices, receipts and notes with an identified recipient. Referenced originals must match the currency. FCE and unidentified consumer sales remain peso-only. For E use `export.currency` and `export.rate`.

## FCE and exports

`arca invoice example FCE` generates an example MiPyME electronic credit invoice. For A, B or C, use the buyer's CUIT, a compatible VAT status from 1, 4 or 6 and the following object.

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

The sample bank account is synthetic. Both flags are assertions by the operator. Before submission, verify the bank account's ownership and registration, MiPyME eligibility and whether any delivery notes are required. The engine checks both check digits, the due date and the `ADC` or `SCA` channel. It queries the dated buyer obligation via `wsfecred` and compares the total to the returned threshold before requesting a CAE through `wsfe`. Both permissions are required. Invoice issuance is separate from account administration.

`arca invoice example E` generates an E service invoice, code 19. Set `concept` to 2, omit `service`, set the three domestic recipient fields to zero, use `export` for `vat` and add the following object.

```json
{
  "export": {
    "id": 1,
    "destination": 212,
    "language": 1,
    "customer_id": "FICTICIO",
    "address": "Sample address",
    "payment": "Transferencia",
    "payment_date": "20261231",
    "currency": "DOL",
    "rate": "1000.00",
    "unit": 7
  }
}
```

Use the customer's foreign tax ID and WSFEX country, language, currency and unit codes. Supply an exact peso exchange rate with up to four integer and six fractional digits. The engine checks export type, currency, unit, language, destinations and any Incoterm against live catalogs. The request identifier `export.id` must follow the latest WSFEX identifier independently of the invoice number. With a connected profile, `arca invoice last 19` returns the series number and `last_export_id`. The CLI checks both before submission. Check the export point, exporter eligibility and applicable exchange rate independently. Sector-specific fields are outside this workflow.

### E invoices for goods, services and other exports

Use the same code for `concept` and `export.export_type`. Omitting `export_type` defaults to 2 for backward compatibility. See the [WSFEX manual](https://www.arca.gob.ar/ws/documentacion/manuales/WSFEX-Manualparaeldesarrollador_V3.1.1_ARCA.pdf).

| Example | Code | Payment date for invoices | Customs clearance and Incoterm |
| --- | --- | --- | --- |
| `arca invoice example E-goods` | 1 goods | Optional | Both `permits` and `incoterms` required |
| `arca invoice example E` | 2 services | Required | Omit `permits` |
| `arca invoice example E-other` | 4 other | Required | Omit `permits` |

For a goods invoice, set `"permits": []` if no clearance is available yet. Otherwise list every permit and destination inside `export`. This fragment uses a synthetic ID.

```json
{
  "export_type": 1,
  "incoterms": "FOB",
  "incoterms_description": "Sample port",
  "permits": [{"id":"12345ABCD123456E","destination":212}]
}
```

Use a three-letter uppercase Incoterm. Its optional description accepts up to 20 bytes. The CLI accepts up to 32 permits per request. It checks destinations against the catalog and queries each pair with `FEXCheckPermiso` before submission. Missing confirmation stops the request. Reconciliation also compares the permits and trade terms.

## Notes against E and MiPyME invoices

Generate a complete request using `arca invoice example 21` or `arca invoice example 203`. Replace the type number to generate another variant. Each note needs its own sequence number and **exactly one original invoice** in `originals`. A reference period is ineligible. Drafts and the simulator validate the structure locally. Submission verifies the original in the selected environment.

| Original invoice | Debit | Credit | Scope |
| --- | --- | --- | --- |
| E 19 | 20 | 21 | Goods, services or other exports with a foreign tax ID |
| FCE A 201 | 202 | 203 | Goods in pesos |
| FCE B 206 | 207 | 208 | Goods in pesos |
| FCE C 211 | 212 | 213 | Goods in pesos |

**E notes.** Keep the export type of the original E invoice. Omit `export.permits` and `export.payment_date`, keep `export.payment` and choose the next `export.id` using `arca invoice last 20` or `arca invoice last 21`. All E series share the WSFEX identifier. Add an original reference such as `"originals":[{"voucher_type":19,"point_of_sale":1,"number":1,"issue_date":"20261214"}]`. Before submission or reconciliation the CLI retrieves the original using `FEXGetCMP` and checks approval, date, country, tax identity, currency and service exchange rate. Reconciliation also compares the note's association and line items. Review the remaining balance and eligibility independently.

**MiPyME notes.** Use `concept` 1 and the original buyer's CUIT. For a note against FCE A, replace `credit` with the fields in this fragment. Omit bank details.

```json
{
  "originals": [
    {"voucher_type": 201, "point_of_sale": 1, "number": 1, "issue_date": "20261214"}
  ],
  "credit_note": {"annulment": false}
}
```

The CLI retrieves the original authorization from WSFE and the account from WSFEcred. Both must agree on invoice type, number, buyer, CAE and amount. The SDK accepts a first adjustment on a modifiable account within the acceptance window and limits credit to the invoice total. Setting `annulment` to `true` requires a full credit note for an FCE rejected in the registry. That invoice already has a CAE. The separate `--correct-rejected` flow applies to an explicitly rejected CAE request. MiPyME service notes, subsequent adjustments and account status changes are outside this workflow. Reconciliation compares the note's WSFE detail including its annulment flag.

## Online and offline queries

`invoice lookup ID` shows a summary. `invoice recent [TYPE [LIMIT]]` lists the latest vouchers in a series, newest first. The defaults are the profile's invoice class and up to five vouchers. Choose a limit from 1 to 50.

This example requires a linked homologation profile. For `lookup`, use the type, point and number of a row from the first query. Skip the last command if no vouchers were returned. For an encrypted key, supply the passphrase on standard input for the online query.

```sh
arca --json --profile Practice invoice recent 11 5 --refresh
arca --json --profile Practice invoice recent 11 5 --offline
arca --json --profile Practice invoice lookup 011-0001-00000001 --offline
```

| Mode | `lookup` | `recent` |
| --- | --- | --- |
| Default | Uses a fresh cached summary when available, otherwise reads from ARCA. | Reads the latest number from ARCA and fetches only missing or expired summaries. |
| `--refresh` | Fetches the summary from ARCA. | Reads the latest number and all requested summaries from ARCA. |
| `--offline` | Reads the cache without opening keys or connecting to ARCA. | Requires the last number from a prior `recent` query and all requested rows in the cache. |

Choose at most one trailing option. Missing offline data results in an error. When a remote read fails the CLI never returns a partial list or substitutes an older result. In sandbox both commands always use the simulation history.

A reading expires **24 hours after the original query**. Cache hits leave the timestamp unchanged. Expired data may remain on disk. In `--json` check each row's `source` and `queried_at`. In `recent` the top-level fields describe the series number. `cached_count` and `fetched_count` report reused and newly fetched rows. `cache_saved: false` means the query succeeded but the local copy could not be saved.

`ARCA_HOME/queries/` holds up to 200 summaries and 256 KiB per profile, scoped by environment, issuer, point, class and alias. It stores service, type, point, number, date, total, currency, status and timestamps in plain text. Names, recipient document numbers and CAE codes are excluded. `arca backup` excludes the cache. Cached results cannot authorize issuance, select the next number or settle an uncertain submission.

## Queries, recovery and PDF

- `invoice last TYPE` reads the last authorized number. **It does not reserve the next one.** An exhausted series returns `null` for `next`. Coordinate with any other systems that issue on that series.
- `invoice get ID` and `invoice list` read the profile journal. Use `invoice lookup ID --refresh` for a [fresh summary](#online-and-offline-queries). Use `invoice reconcile ID` to resolve uncertain submissions.
- `invoice batch FILE` validates an array of 1 to 100 JSON requests with consecutive numbers by type. In sandbox save it with `--confirm`. For reviewed production submission, check every row and use `invoice batch FILE --submit --confirm ID --approve TOKEN` with the batch ID and confirmation. Omit `--approve TOKEN` for homologation. WSFEX request IDs must be consecutive across E types. Submission runs sequentially with a journal record for each voucher. An interruption leaves earlier approvals intact. Check each result and reconcile pending items before continuing. For [authorized automation](direct.md#batches-and-recovery), use an explicit `--profile` and `--issue ENV` instead of the review arguments.

Before submission the CLI verifies the next number and the previous voucher date when available. A failed read blocks submission. A pending attempt is recorded before requesting authorization. Each attempt submits at most once.

| State | Next action |
| --- | --- |
| `approved` or `observed` | Keep the authorization. Review observation codes. |
| `rejected` | Review the explicit rejection before correcting it. |
| `pending` or `conflict` | Run `arca --profile Business invoice reconcile ID` in the original profile. Keep the record and avoid resubmission. |

Reconciliation only reads and compares fiscal details. An empty response does not establish rejection. Pending or conflicting records block that series. An unresolved E voucher blocks E submissions across all points for the same issuer and environment in that workspace.

Reprint with `arca --profile Business invoice pdf ID --paper a4 --output invoice.pdf`. The CLI also supports 58 and 80 mm rolls. For your own transactions, only an approval bound to the environment, issuer and request enables the CAE and [ARCA QR](https://www.arca.gob.ar/fe/qr/documentos/QRespecificaciones.pdf). Homologation copies carry test warnings. The QR does not encode the environment. A local checksum detects accidental mismatches but cannot establish authenticity. Protect your private directory, PDFs and backups.

Production PDFs include the available voucher data. Before delivery, review the [printing requirements](https://www.arca.gob.ar/fe/emision-autorizacion/datos-comprobantes.asp) for your regime, including applicable addresses, registrations and disclosures. The template does not establish legal completeness.

## Correcting an explicit rejection

Review `invoice get ID` and verify that the number remains available with `invoice last TYPE`. Correct the file and preview it with `invoice create corrected.json`. Request another authorization under the same identity using the new confirmation.

- Production uses `invoice create corrected.json --correct-rejected --submit --confirm ID --approve TOKEN`.
- Homologation uses `invoice create corrected.json --correct-rejected --submit --confirm ID`.

The correction must change fiscal data compared with the rejected attempts. For WSFE, changing printed labels, adding trailing decimal zeros or splitting a line while keeping the same totals per VAT treatment cannot trigger a new submission. Before requesting authorization, the CLI archives the previous rejection and marks the new attempt pending in one journal update. `arca invoice get ID` displays archived codes and timestamps in `rejected_attempts`. Approved, observed, pending and conflicting vouchers are ineligible for this operation.
