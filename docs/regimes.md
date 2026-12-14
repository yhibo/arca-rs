# Special invoice types, settlements and historical class M

English | [Español](regimes.es.md)

**Code 051 has two meanings in an archive.** It can identify a historical M invoice or a current A invoice subject to withholding. Keep the original class, wording, date, channel, authorization and rendered document together. For new issuance, verify the issuer’s current authorization independently.

## Choose the document and channel

The first three rows list codes in invoice, debit note, credit note and receipt order. Leading zeroes are for display. The [WSFEv1 contract](../src/services/wsfev1.rs) takes an integer.

| Case | Codes | Application check |
|---|---|---|
| Electronic M through 2025-11-30 | 051, 052, 053, 054 | Preserve the original class for reprints. The [VAT book table, p. 3](https://www.arca.gob.ar/iva/documentos/Libro-IVA-Digital-Tablas-del-Sistema.pdf#page=3) still labels these M. |
| A from 2025-12-01 | 001, 002, 003, 004 | Ordinary A and A with **PAGO EN CBU INFORMADA** share codes. Confirm the authorized variant and, where applicable, payment to the declared account. |
| A with **OPERACIÓN SUJETA A RETENCIÓN** from 2025-12-01 | 051, 052, 053, 054 | Confirm withholding rules and exceptions with the responsible specialist. Continue each former M sequence by code at the same point of sale. A new point has its own sequence. |
| Sales accounts and net proceeds (*cuentas de venta y líquido producto*) | 060 A, 061 B | Distinguish these from settlements. Check the transaction, issuer role and applicable service. |
| Settlements (*liquidaciones*) | 063 A, 064 B | Check the specific regime first. [Grain and dairy settlements](agriculture.md) have dedicated services. |
| Print authorization under RG 100 from 2025-12-01 | 058 sales account, 059 settlement, both A with withholding | [RG 5764, art. 1](https://biblioteca.arca.gob.ar/search/query/norma.aspx?p=t%3ARAG%7Cn%3A5764%7Co%3A9%7Ca%3A2025%7Cf%3A24%2F09%2F2025) lists them for printing. WSFEv1 rule 10007 omits both. Do not route them to `FECAESolicitar`. |

[RG 5762, arts. 10–12, 21–22 and 27–32](https://biblioteca.arca.gob.ar/search/query/norma.aspx?p=t%3ARAG%7Cn%3A5762%7Co%3A9%7Ca%3A2025%7Cf%3A24%2F09%2F2025) and [RG 5764, arts. 7 and 9](https://biblioteca.arca.gob.ar/search/query/norma.aspx?p=t%3ARAG%7Cn%3A5764%7Co%3A9%7Ca%3A2025%7Cf%3A24%2F09%2F2025) govern the transition. Previously authorized M forms printed under RG 100 have a separate validity period under their print authorization (CAI). Check it separately. From 2026-07-01, [RG 5830](https://biblioteca.arca.gob.ar/search/query/norma.aspx?p=t%3ARAG%7Cn%3A5830%7Co%3A9%7Ca%3A2026%7Cf%3A25%2F02%2F2026) exempts the specified financial and insurance entities from **Title I** of RG 5762. Check scope before applying a general rule.

## Before issuing

1. Confirm the issuer’s authorization, recipient VAT status and [point of sale](enrollment.md). Check [RG 1415, art. 18 and Annex II](https://www.argentina.gob.ar/normativa/nacional/resoluci%C3%B3n-1415-2003-81316/actualizacion) for required data and layout. For either special A variant put its exact Spanish wording beside the A at the top of the graphic representation. Check [ARCA’s recipient-specific wording](https://www.arca.gob.ar/facturacion/regimen-general/comprobantes.asp) for sales by a VAT-registered issuer to a monotributista.
2. Check [WSFEv1 v4.8, rule 10007](https://www.arca.gob.ar/ws/documentacion/manuales/manual-desarrollador-ARCA-COMPG.pdf#page=40) and [the catalog](https://www.arca.gob.ar/ws/documentacion/manuales/manual-desarrollador-ARCA-COMPG.pdf#page=102) via `FeParamGetTiposCbte {}`. Review errors, events, `id`, `desc`, `fch_desde` and optional `fch_hasta`. Stop on conflicts. Catalog presence alone cannot establish issuer eligibility. A new adjustment needs its own check of [rule 10040 on linked documents](https://www.arca.gob.ar/ws/documentacion/manuales/manual-desarrollador-ARCA-COMPG.pdf#page=47).
3. The ordinary [`Voucher` workflow](../crates/arca-rs-invoicing/README.md) covers A/B/C invoices and notes. It cannot select statutory wording, process historical M, or build 051–054 or settlements. [PDF output](../crates/arca-rs-pdf/README.md) needs application-supplied disclosures and layout review.

## Keep reprints separate

Give the reprint handler read-only access to approved archives and permission to print. Leave out credentials, the number allocator and the submission queue. Test these cases with synthetic records.

| Input | Expected behavior |
|---|---|
| Archived electronic 051 dated 2025-11-30 and 051 dated 2025-12-01 under the new regime | Reproduce the first as M and the second as A with its recorded wording. Preserve both numbers. Assert zero reservations and zero calls to ARCA, including after printer failure. |
| Only a QR, incomplete archive or unknown authorization outcome | Block reprinting. Reconcile separately using an authorized `FeCompConsultar` for the original issuer, environment, point, type and number. Never fall back to `FeCaeSolicitar`. |

The [test matrix](coverage.md) records a passing catalog read and a synthetic lookup in homologación. Special issuance remains unverified. Sources reviewed **2026-12-14**. Confirm applicability with a qualified adviser.
