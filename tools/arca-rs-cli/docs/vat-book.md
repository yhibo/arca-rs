# Monthly sales for Libro IVA Digital

[Español](vat-book.es.md) · [Invoice data](invoices.md) · [CLI guide](../README.md)

Use `arca vat-book sales` to prepare the two sales import files for IVA Simple. This is an offline export of local records. The command never connects to ARCA, uploads files, signs a return, issues a voucher or changes the journal.

## Review a month

Choose a production profile and a completed calendar month in Argentina. The profile selects the issuer. **The export includes every local production profile with the same issuer**, across all points of sale in the current workspace. It excludes other issuers, homologation and sandbox.

```sh
arca --profile Business vat-book sales 2026-11
arca --json --profile Business vat-book sales 2026-11
```

Without `--output`, the command checks the month and reports counts without creating an export. Check `profiles`, `vouchers`, `rates`, `observed` and `excluded_rejections`. Observed approvals are included. Review their observation codes in the original profile. Explicitly rejected entries are counted separately and excluded from sales. Earlier rejections archived during correction are not additional sales.

## Write and reconcile

Choose a **new directory** inside a private folder outside Git. Anyone with access to the files can read buyer identities and amounts. Existing destinations are never replaced.

```sh
arca --profile Business vat-book sales 2026-11 --output sales-2026-11
```

| File | Payload per row | Contents |
| --- | ---: | --- |
| `LIBRO_IVA_DIGITAL_VENTAS_CBTE.txt` | 266 bytes | One record per authorized sale, debit note or credit note |
| `LIBRO_IVA_DIGITAL_VENTAS_ALICUOTAS.txt` | 62 bytes | VAT bases, codes and tax amounts in the same voucher order |

The files use single-byte ANSI text (Windows-1252), CRLF line endings and no headings. The widths exclude CRLF. Records are ordered by point of sale, voucher type and number. The export uses **original invoice currency**. Select the corresponding option in IVA Simple. Amounts have two implied decimal places and exchange rates have six. The voucher type identifies credit notes. Amounts keep their positive values.

Before importing, compare both files with ARCA's preloaded records and every other billing system. Check for missing or duplicate sales, other points of sale, special regimes and adjustments. Local checksums can detect accidental changes to an approval. They cannot establish authenticity, complete coverage of the month or acceptance by ARCA. An empty local month does not establish that there were no transactions.

## Coverage and stops

- The command checks the production binding between each locally authorized request, its issuer and the saved outcome. It reconstructs the WSFE totals and VAT groups from the original request. It never takes buyer data from an updated contact, a PDF or the query cache.
- Supported domestic codes are `001–004`, `006–009`, `201–203` and `206–208` for A and B invoices, receipts, notes and MiPyME electronic credit documents. Ordinary points must be in `00001–09997` under the sales validation manual. The buyer must be identified by CUIT, CUIL, CDI or DNI.
- Taxable amounts are grouped by rate and rounded once per group, as in WSFE. Exempt and non-taxable portions are reported separately. An exclusively exempt or exclusively non-taxable sale uses operation `E` or `N` respectively and a single `0003` row with zero taxable base and tax. An explicit 0% taxable line, or a combination of exempt and non-taxable amounts without a taxable group, requires manual classification.
- The export stops for C and E vouchers, unsupported currencies or taxes, unsupported classifications and buyer names longer than 30 ANSI bytes. It cannot infer an issuer's exemption or a foreign buyer's country CUIT. It does not generate purchases, cancellations, daily grouped records, special regime files or activity breakdowns.
- Pending or conflicting entries in the month, inconsistent approvals, missing intermediate numbers in a local series, an empty selection or a TXT over 10 MB stop the export. Resolve uncertain results with [the reconciliation workflow](invoices.md#queries-recovery-and-pdf). Avoid editing the journal or resubmitting to fix an export. If a write fails, discard any incomplete output and retry with a new directory.

## ARCA references

The [IVA Simple registration guide](https://www.arca.gob.ar/iva/iva-simple/especificaciones-especiales.asp) covers monthly registration, encoding, original currency, record ordering and size limits. Its zero-rate-count rule for B and C refers to the purchases book. For sales the CLI follows the sales chapters of the [validation manual, pp. 3–4 and 7–12](https://www.arca.gob.ar/iva/documentos/Libro-IVA-Digital-Especificaciones.pdf#page=7), the [record design, pp. 1 and 3](https://www.arca.gob.ar/iva/documentos/libro-iva-digital-diseno-registros.pdf) and [system tables](https://www.arca.gob.ar/iva/documentos/Libro-IVA-Digital-Tablas-del-Sistema.pdf).
