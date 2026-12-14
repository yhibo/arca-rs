# Tax filings, SIRE, SETI and F.931

English | [Español](tax.es.md)

Use **`tax`** for the 13 SOAP services in this guide, **`seti`** for REST payment orders and **`invoicing`** for fiscal bonds and surety insurance. Enable only the features you need.

```toml
[dependencies]
arca-rs = { version = "0.1", default-features = false, features = ["tax", "seti", "invoicing"] }
```

To prepare recovery queries from original records, use [arca-rs-workflows](../crates/arca-rs-workflows/README.md) with the feature `tax`.

## What has been tested

| Scope | Local contracts | Homologación evidence for 0.1.0 |
|---|---|---|
| [Tax](services.md#tax) | 66 operations. 63 XML pairs with 109 additional cases (152 XML fragments) and three handwritten SUD exchanges. | 11 public status responses and six authenticated catalog checks passed. Nine synthetic queries exercised response handling. WSCTA returned HTTP 404, SUD failed to connect and WSAGR `ConsultaObs` returned service errors. |
| [SETI](services.md#seti) | Seven routes on a loopback JSON server. | Only `GET /dummy` passed. No authenticated exchange recorded. |
| [BFE and SEG](services.md#invoicing) | 40 operations across three contracts. | 27 status and catalog checks passed. Six private and three synthetic checks are separate. The legacy BFE exchange-rate query returned service errors. |

No write or production operation was exercised against ARCA. A decoded status or synthetic rejection cannot establish business acceptance. See the [operation matrix](coverage.md) and [verification report](verification.md).

Keep the WSAA certificate and key separate from SETI’s WSAUTH token. For SOAP, confirm the [identity, service and delegation](security.md) in homologación before using `Client::builder().identity(cuit, credentials).build()?`. The client supplies WSAA credentials on `client.execute(&request).await?`. A typed reply can still contain operation errors. Check the service result, codes and expected record identity. Keep fault details, identifiers, receipts and attachments out of logs. After `Error::Uncertain` or a cancelled write, reconcile before submitting anything else.

Each XML link below points to a numbered row with a synthetic request and response. The rows test the wire format. Never submit them to ARCA.

## SIRE and the C2005 VAT withholding certificate

[`sire`](../src/services/sire.rs) · [Manual 1.0.3](https://www.arca.gob.ar/ws/sistemaIntegralRetenElect/SOAP-SIRE-IVA-Manualparaeldesarrollador_V1_0_0.pdf) · [WSDL](https://ws-aplicativos-reca.homo.afip.gob.ar/sire/ws/v1/c2005/2005?wsdl) · [XSD](https://ws-aplicativos-reca.homo.afip.gob.ar/sire/ws/v1/c2005/C2005_schema.xsd) · [Regime eligibility](https://www.arca.gob.ar/sire/percepciones-retenciones/vigencia.asp)

The withholding agent needs enrollment in the relevant regime and WSAA service `sire-ws`. Only [`dummy`](../tests/fixtures/sire.tsv#L1) → `Dummy` passed in homologación. The manual describes issuance and cancellation. The sandbox WSDL also defines two lookups. Both return `Vec<Certificado>`, including the possibility of zero or several entries.

| Step | SOAP operation and Rust request | What to verify |
|---|---|---|
| Issue, simulated | [`emitir`](../tests/fixtures/sire.tsv#L2) → `Emitir` | Validate the certificate first. Store `certificado_nro` verbatim and protect `codigo_seguridad` separately. |
| Find by source | [`consultarCertificadoPorComprobante`](../tests/fixtures/sire.tsv#L5) → `ConsultarCertificadoPorComprobante` | Use a period in 2000–2099 with month 01–12, the SIRE document type and a nonblank number. Match the returned withholding subject, regime, date and amounts. |
| Find by number | [`consultarCertificadoPorNumero`](../tests/fixtures/sire.tsv#L4) → `ConsultarCertificadoPorNumero` | Preserve 25 digits, including leading zeroes. The query takes the number alone in addition to authentication. |
| Cancel, simulated | [`anular`](../tests/fixtures/sire.tsv#L3) → `Anular` | Use `CertificadoAnulacion`, the exact certificate number and a reason from §5.6. Protect both fields returned by the cancellation. |

### Validate before issuing

The following checks belong in the application. Consult §§3.2–3.3 and 5 of the manual and confirm current eligibility with ARCA before enabling a new regime.

- The documented C2005 version is `100` and the VAT tax code is `216`. Verify the regime against the current table for that tax. Check the regime and condition together. For example, §5.5 lists conditions 1 and 2 for regime 831.
- Use a calendar-aware comparison of the `xs:dateTime` values with explicit offsets. The manual starts withholding dates on 2019-12-01. The source document date must be on or before the withholding date. Types 3, 19 and 20 require equality and the original certificate’s number, withholding date and amount. Type 3 also requires a credit-note reason.
- Check the source number against §5.3. For SIRE type 1 invoices use five digits, a hyphen and eight digits. Omit unrelated optional fields. The manual documents transitional treatment for COE and CAE fields. Confirm the applicable rule for your regime.
- Use exact decimals for the base, withholding and document totals. The specified `11,2` allows eleven integer digits and two decimals. Require a reason if withholding was impossible. For an exclusion, check its publication date and the documented percentage of 50 or 100. Keep `motivo_anulacion` out of `Emitir`.

The following functions construct local requests using a fictitious invoice. They send nothing.

```rust
use arca_rs::services::sire::{ConsultarCertificadoPorComprobante, ConsultarCertificadoPorNumero};

const INVOICE: i32 = 1; // SIRE §5.3

fn by_invoice() -> ConsultarCertificadoPorComprobante {
    ConsultarCertificadoPorComprobante {
        periodo: "202601".into(),
        tipo_comprobante: INVOICE,
        numero_comprobante: "00001-00000042".into(),
    }
}

fn by_number(number: &str) -> Option<ConsultarCertificadoPorNumero> {
    if number.len() != 25 || !number.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(ConsultarCertificadoPorNumero { numero_certificado: number.to_owned() })
}
```

### Rehearse a repeated reference

The manual describes `codigo_trazabilidad` as optional free text up to 36 characters. It gives no deduplication guarantee. In a local test, reserve one application reference per environment and represented agent, associate it with a fingerprint of the business fields, and simulate losing the first response. A repeat with identical data should enter reconciliation. A repeat with changed amounts should stop as a conflict. Assert that neither path emits another certificate. Look up by number if known, otherwise by source. An empty or ambiguous match needs review. The existing [SIRE test](../src/contracts/business.rs) checks number preservation and the required security code. Reference uniqueness remains an application responsibility.

## SETI, pre-VEPs and payment reconciliation

[REST](../src/seti.rs) · [Manual 1.1.1](https://www.arca.gob.ar/ws/SETIWS-PAGO-API/Manual_para_el_desarrollador_setiws-pago-api.pdf) · [OpenAPI 1.0.31](https://seti-setipago-api-qaext.arca.gob.ar/v3/api-docs) · [F.3012](https://www.arca.gob.ar/ws/SETIWS-PAGO-API/Manual_para_el_desarrollador_setiws-pago-api-anexo-F3012.pdf)

ARCA restricts SETI to external public bodies with a current agreement. Confirm each form, payment type, tax, concept, subconcept and payment entity with the Osiris team. The F.3012 annex covers customs advances and specific detail fields. Other forms need their own parameters.

Use a separate `arca_rs::seti::Client`. Obtain a signed JWT through the authorized WSAUTH process for that environment and organization. `with_token` checks compact syntax. ARCA checks signature, expiry and delegation. Replace clients and retire old clones when credentials rotate. The owner is the organization creating the VEP. The taxpayer whose obligation is due and the payer can differ.

| Endpoint | Client method | Contract boundary |
|---|---|---|
| `GET /dummy` | `status` | Public. Check application and database components. |
| `GET /api/v1/preveps/{cuit}` | `pre_veps` | Requires a taxpayer and nonblank `groups`. Returns a JSON `Document`. |
| `GET /.well-known/jwks.json` | `jwks` | SDK requires a JWT. Returns a document and does not configure signing trust. |
| `GET /api/v1/veps` | `lookup` | One order and optional payment receipt. |
| `POST /api/v1/veps` | `create` | Sends one VEP to a payment entity. A number confirms creation only. |
| `GET /api/v2/veps` | `lookup_batch` | Retrieve a consolidated order and reconcile its members. |
| `POST /api/v2/veps` | `create_batch` | Sends a batch with its own transaction ID and distinct member IDs. |

### Migrate from WSCREATEVEP

[ARCA’s catalog](https://www.arca.gob.ar/ws/documentacion/catalogo.asp) lists SETI as its replacement. Inspect the change offline with `arca preflight homologation wscreatevep findMyVEPByTransactionId`. For the transaction ID use `owner-cuit` with `owner-transaction-id` on `GET /api/v1/veps`. For the VEP number use `owner-cuit` with `nro-vep`. `GET /dummy` checks availability only. Before considering `POST /api/v1/veps`, reconcile any pending request and verify the agreement, WSAUTH and contract version.

### Read a pre-VEP before creating an order

The sandbox OpenAPI adds pre-VEPs, JWKS and v2 to the v1 manual. It labels both document responses as JSON strings without a field-level schema. Agree on the allowed groups and payload version first. The async function below makes an authenticated read **only when called**. The second function runs locally.

```rust
use arca_rs::{Cuit, Environment};
use arca_rs::seti::{Amount, Client, Document, Error, Obligation, Vep};

async fn fetch_pre_veps(
    owner: Cuit,
    jwt: String,
    taxpayer: &Cuit,
    allowed_groups: &str,
) -> Result<Document, Error> {
    let client = Client::new(Environment::Homologation)?.with_token(owner, jwt)?;
    client.pre_veps(taxpayer, allowed_groups).await
}

fn check_lines(
    draft: &Vep,
    approved_lines: &[Obligation],
    approved_total: Amount,
) -> Result<bool, Error> {
    let computed = draft.validate()?;
    Ok(computed == approved_total && draft.obligations.as_slice() == approved_lines)
}
```

Use `Document::as_json()` only in a private parser for the agreed schema. Reject unknown versions, missing obligations, duplicate references and mismatches with the expected taxpayer or period. Never forward this document as a POST body. Build a separate `Vep` from reviewed data. The local check compares lines in order with independently approved values. `Vep::validate()` checks field ranges and sums the lines in exact cents. Check form-specific fields, payment entity and taxpayer separately. An annual period uses month `00`.

### Reconcile v1 and v2

1. Persist the environment, owner and unique transaction ID with the intended payload before sending. The v1 manual keys deduplication on `ownerCuit` and `ownerTransactionId`. After `seti::Error::Uncertain` or cancellation, first call `client.lookup(Lookup::Transaction(id), Qr::Omit).await?`. If the agreement calls for repeating the POST, preserve the same identity and exact body. Confirm v2 recovery separately.
2. For v1, the manual permits either a VEP number or a transaction ID. The OpenAPI marks both required. The SDK sends one key and the owner. It uses `owner-transaction-id` in v1 and `owner-transaccion-id` in v2. For v2 use `lookup_batch` with the batch ID and match member identifiers even if order changes. Keep any missing members and receipts lacking a matching `Batch::references` entry pending.
3. Check `record.order.matches_obligations()`, then compare each line, taxpayer, period, form and total with the original intent. A missing receipt leaves settlement unconfirmed. For a receipt, check VEP number, taxpayer, amount, currency, payment time and `cancelled_on`. The manual gives currency 1 for ARS and 4 for USD. The SDK requires an explicit currency despite its omission in one example. Use `Receipt::has_required_fields()` when full OpenAPI fields are required.
4. For migration from retired [WSCREATEVEP](https://www.arca.gob.ar/ws/documentacion/catalogo.asp), provision the new authorization, establish a separate transaction ledger and reconcile outstanding legacy orders with ARCA. Keep old credentials, identifiers and SOAP payloads out of the new integration.

## Returns, collections and sector services

| Service | SOAP fixture and Rust request | Integration checks |
|---|---|---|
| [`wsddjj`](../src/services/wsddjj.rs) · [Manual](https://www.arca.gob.ar/ws/wsddjj/WSPresentaciondeDDJJManualparaelDesarrollador.pdf) | [`consulta`](../tests/fixtures/wsddjj.tsv#L3) → `Consulta` | For authorized fiscal device filings, reconcile a submission by file name, taxpayer, form and the protocol’s MD5 field. Check the transaction number. [`upload`](../tests/fixtures/wsddjj.tsv#L1) submits a filing. Confirm the profile-specific WSAA name through `ticket_service` and test MTOM separately. Production is disabled. |
| [`wsrgiva`](../src/services/wsrgiva.rs) · [Manual](https://www.arca.gob.ar/ws/documentacion/manuales/manualdesarrolladorWSRGIVA.pdf) | [`consultarConstanciaPorLote_v2`](../tests/fixtures/wsrgiva.tsv#L2) → `ConsultarConstanciaPorLoteV2` | Designated portals only. Model a batch of 1–100 subjects and match by `idContribuyente`. Check each error, validity and legend. Some examples omit the [WSDL](https://fwshomo.afip.gov.ar/wsrgiva/services/RegimenPercepcionIVAService?wsdl) suffix `_v2`. See the notification warning below. |
| [`wsagr`](../src/services/wsagr.rs) · [Manual](https://www.arca.gob.ar/ws/agrREPROWEB/manual_desarrollador_wsagr.pdf) | [`Consulta`](../tests/fixtures/wsagr.tsv#L1) | For AGR/Reproweb, obtain the batch limit with [`ConsultaCantCuit`](../tests/fixtures/wsagr.tsv#L6). Match the period and subjects and interpret response codes via [`ConsultaCodResp`](../tests/fixtures/wsagr.tsv#L5). Keep observation errors distinct. Production is disabled. |
| [`wsicdb`](../src/services/wsicdb.rs) · [Manual](https://www.arca.gob.ar/ws/registroICBD/manual_wsicdb1.2.pdf) | [`consultarEstadoCuentaPorFecha`](../tests/fixtures/wsicdb.tsv#L3) → `ConsultarEstadoCuentaPorFecha` | Under the authorized banking profile, check the account on a specific date. Reconcile customer, CBU and date, then compare with [`consultarEstados`](../tests/fixtures/wsicdb.tsv#L5). Production is disabled. |
| [`wsapoc`](../src/services/wsapoc.rs) · [Manual](https://www.arca.gob.ar/ws/wsapoc/ManualUsuario-1.0.9.pdf) | [`GetPublicacionAPOC`](../tests/fixtures/wsapoc.tsv#L3) → `GetPublicacionApoc` | Check the delegated identity and publication response code before reading results for one taxpayer. Use [`GetAllByPublicacion`](../tests/fixtures/wsapoc.tsv#L4) for a bounded date range. An empty result alone gives no general clearance. |
| [`wsccomu`](../src/services/wsccomu.rs) · [Manual](https://www.arca.gob.ar/ws/WSCComu/vecuwsconcomunicaciones.pdf) | [`consultarComunicaciones`](../tests/fixtures/wsccomu.tsv#L1) → `ConsultarComunicaciones` | Use service `veconsumerws` for an authorized inbox. Restrict history to 360 days and pages to 500 entries. SOAP 1.2 and MTOM apply. [`consumirComunicacion`](../tests/fixtures/wsccomu.tsv#L4) records a read event and can register a file transfer. |
| [`wscec`](../src/services/wscec.rs) · [Manual](https://www.arca.gob.ar/ws/wscec/manual-wscec.pdf) | [`consultarComprobantesExpoCodigoConsulta`](../tests/fixtures/wscec.tsv#L5) → `ConsultarComprobantesExpoCodigoConsulta` | Authorized knowledge-economy users can resume by query code and page. `PE` remains pending, `TE` is complete and `CA` is cancelled. Check `hayMas` and errors. [`obtenerConsultas`](../tests/fixtures/wscec.tsv#L2) can recover the code. Period and registration queries can start jobs. |
| [`jaza`](../src/services/jaza.rs) · [Manual](https://www.arca.gob.ar/juegosdeazar/documentos/Web_Service_JAZA_20240122_v1.0.5.pdf) | [`consultarLoteME`](../tests/fixtures/jaza.tsv#L11) → `ConsultarLoteMe` | Use the gaming operator’s authorized location and batch or date range. Inspect both format and business errors before matching machine reports. The sandbox service is `wsjaza`. |
| [`miargentina`](../src/services/miargentina.rs) · [Manual](https://www.arca.gob.ar/ws/Mi-argentina/MiArgentina-Webservice-Manual-del-Desarrollador-v2.2.pdf) | [`ObtenerInformacionLaboral`](../tests/fixtures/miargentina.tsv#L2) | Government integration. Check `EstadoTransaccion` before interpreting employment data for an authorized CUIL. Manual §2.5 lists `ObtenerResumenLiquidacion`, absent from the [sandbox WSDL](https://webserviceshomoext.afip.gob.ar/miargentina-ws/servicios.asmx?wsdl). It has no binding. |
| [`wscta`](../src/services/wscta.rs) · [Manual](https://www.arca.gob.ar/ws/WSCTA/WSCTA-ManualParaElDesarrollador.pdf) | [`getCertificadoPDF`](../tests/fixtures/wscta.tsv#L2) → `GetCertificadoPdf` | For DNRPA, match a non-cancelled certificate with the vehicle registration. Protect the returned PDF. The method follows the embedded WSDL. Confirm an active endpoint after the recorded 404. Approval and rejection change state. |
| [`sud_restricciones`](../src/services/sud_restricciones.rs) · [Manual](https://www.arca.gob.ar/ws/SudRestricciones/manual_sud_restricciones_1.3.pdf) | [`tieneDeudaV2`](../src/contracts/business.rs#L69) → `TieneDeudaV2` | Banks only. Require an explicit debt flag, then validate the tax and period on every detail. The WSDL was unavailable and the manual conflicts on the v2 namespace. Keep TLS validation enabled. |

**WSRGIVA can notify third parties.** The [manual, pp. 8–9](https://www.arca.gob.ar/ws/documentacion/manuales/manualdesarrolladorWSRGIVA.pdf#page=8) describes digital notification of the applicable rate to the subject. Version 0.1.0 classified the lookup as a read. The current workspace treats it as a possible write. Simulate it locally and avoid automatic replay.

When changing schemas, compare the WSDL operation, input and output wrappers, namespaces and cardinalities with the [dispatch inventory](../tests/fixtures/dispatch.tsv) and generated models. Refresh the XML pairs and test a rejection before moving to a newly authorized sandbox profile. Resolve [contract differences](sources.md#contract-differences) before production.

## F.931 payroll declaration lookups

[`trabajo_f931`](../src/services/trabajo_f931.rs) · [Manual 1.0](https://www.arca.gob.ar/ws/TRABAJO_F931/TrabajoF931-ManualParaElDesarrollador.pdf) · [WSDL](https://testdia.afip.gov.ar/diirss/trabajoF931/F931.asmx?WSDL) · [Libro de Sueldos Digital](https://arca.gob.ar/LibrodeSueldosDigital/empleadores/default.asp)

The service addresses authorized external organizations. WSAA uses `trabajo_f931`. Only [`dummy`](../tests/fixtures/trabajo_f931.tsv#L1) → `Dummy` passed in homologación. Manual 1.0 covers the two original data queries. The WSDL adds two v2 operations and REPRO.

| SOAP fixture and Rust request | Local case |
|---|---|
| [`getRemEmpleado`](../tests/fixtures/trabajo_f931.tsv#L2) → `GetRemEmpleado` | Match employer, employee and period. Check the response code before using total and taxable pay. |
| [`getRemEmpleadoV2`](../tests/fixtures/trabajo_f931.tsv#L4) → `GetRemEmpleadoV2` | Correlate each row by employee and period. Keep missing, nil, duplicate and rejected entries separate. |
| [`getDeterminativa`](../tests/fixtures/trabajo_f931.tsv#L3) → `GetDeterminativa` | Check the employer’s period, employee count, total pay and taxable base. |
| [`getDeterminativaV2`](../tests/fixtures/trabajo_f931.tsv#L5) → `GetDeterminativaV2` | Exercise the v2 response independently. Reconcile only matching periods and successful responses. |
| [`getDatosEmpleadorREPRO`](../tests/fixtures/trabajo_f931.tsv#L6) → `GetDatosEmpleadorRepro` | Match the initial period and parameter. The WSDL types `DatosEmpleador.Cuit` as `s:int`. A complete 11-digit CUIT exceeds `i32`. Ask ARCA to clarify this field before relying on identity matching. |

Generating and filing an F.931 require a separate payroll process. Keep draft validation, submission and the official acknowledgment separate from these five reads. The SDK has no F.931 generator or verified F.931 filing flow. Confirm the applicable route with ARCA before using any general filing service.

## Fiscal bonds and surety insurance

Confirm the issuer’s eligibility and enabled point of sale for the sector. The three modules have separate request types. The links cover a currency catalog, a simulated authorization and an exact-document lookup.

| Contract | XML cases | Scope |
|---|---|---|
| [`wsbfev1`](../src/services/wsbfev1.rs) · [Manual](https://www.arca.gob.ar/ws/documentacion/manuales/WSBFEV1-ManualParaElDesarrollador.pdf) | [`BFEGetPARAM_MON`](../tests/fixtures/wsbfev1.tsv#L10) · [`BFEAuthorize`](../tests/fixtures/wsbfev1.tsv#L1) · [`BFEGetCMP`](../tests/fixtures/wsbfev1.tsv#L2) | Current capital goods interface. Use [`BFEGetPARAM_Tipo_Opc`](../tests/fixtures/wsbfev1.tsv#L5) for optional codes. Compare the [published directory](https://www.arca.gob.ar/ws/documentacion/ws-factura-electronica.asp) with [sandbox manual 3.2](https://www.arca.gob.ar/ws/documentacion/homologacion-externa.asp). |
| [`wsbfe`](../src/services/wsbfe.rs) · [Manual](https://www.arca.gob.ar/ws/WSBFE/WSBFE%20-%20Manual%20para%20el%20desarrollador_V1_1.pdf) | [`BFEGetPARAM_MON`](../tests/fixtures/wsbfe.tsv#L10) · [`BFEAuthorize`](../tests/fixtures/wsbfe.tsv#L2) · [`BFEGetCMP`](../tests/fixtures/wsbfe.tsv#L3) | Legacy sandbox contract. Shares WSAA name `wsbfe` with v1. Production disabled. Its exchange-rate check failed. |
| [`wsseg`](../src/services/wsseg.rs) · [Manual](https://www.arca.gob.ar/ws/documentacion/manuales/WSSEG-ManualParaElDesarrollador_ARCA.pdf) | [`SEGGetPARAM_MON`](../tests/fixtures/wsseg.tsv#L6) · [`SEGAuthorize`](../tests/fixtures/wsseg.tsv#L1) · [`SEGGetCMP`](../tests/fixtures/wsseg.tsv#L2) | Surety insurance under service `wsseg`. Check [`SEGGetCondicionIvaReceptor`](../tests/fixtures/wsseg.tsv#L11) for the recipient VAT catalog. |

In the local authorization response, review errors and events before `Resultado`, `Reproceso`, `Obs`, CAE and expiry. Preserve rejection details securely. If the response is missing, query the same contract by document type, point of sale and number, then compare recipient, amounts, currency and authorization. The last ID or last number alone cannot identify the intended document.

## Services still missing a verifiable contract

The [ARCA directory](https://www.arca.gob.ar/ws/documentacion/catalogo.asp) and the [source register](sources.md) distinguish replaced services from restricted integrations.

- **WSAUTH**. The SETI manual requires WSAUTH but the public material reviewed does not define an issuance API. Obtain the authorized environment, issuance and renewal procedure, required claims and delegation rules through the agreement. The SDK accepts an externally issued JWT. There is no WSAA-to-JWT conversion.
- **SUD contrataciones**. The [linked PDF](https://www.arca.gob.ar/ws/SudContrataciones/manual_sud_contrataciones.pdf) describes SUD restrictions. Obtain the contracting service’s own binding and authorized public body profile before using it.
- **APE**. The directory describes a restricted exchange without a linked technical contract. Confirm access and request the current interface.
- **Replacements**. For A5 evaluate `ws_sr_constancia_inscripcion`, for N3 evaluate `ws_sr_padron_a4`, for N10 evaluate `ws_sr_padron_a10` and for WSFE v0 use `wsfev1`. Verify each new service’s eligibility and fields. See [other named gaps](verification.md#six-named-gaps) for the retired VEP methods, Mi Argentina and the missing SOAP binding for `wsfecredagente.obtenerCuitsEmisores`.

## Run the local cases

From the workspace root with dependencies cached, run the selected [Rust contracts](../src/contract_cases.rs), [additional cases](../src/contracts/business.rs) and [SETI tests](../src/seti/tests.rs). Credentials are unnecessary. Leave the live tests ignored.

```sh
cargo test --frozen -p arca-rs --lib --no-default-features --features tax,seti,invoicing -- \
  contracts::sire:: contracts::trabajo_f931:: contracts::business::sud_ \
  contracts::business::withholding_certificate_ contracts::business::electronic_inbox_ \
  contracts::jaza:: contracts::miargentina:: contracts::wsagr:: contracts::wsapoc:: \
  contracts::wsccomu:: contracts::wscec:: contracts::wscta:: contracts::wsddjj:: \
  contracts::wsicdb:: contracts::wsrgiva:: contracts::wsbfe:: contracts::wsbfev1:: \
  contracts::wsseg:: seti::tests::
```

For pre-VEP review, start with [preserving JSON and escaping group filters](../src/seti/tests.rs#L241) and [handling missing credentials and malformed documents](../src/seti/tests.rs#L572). For settlement, compare [a pending order with a cent discrepancy](../src/seti/tests.rs#L481) and [partial receipts](../src/seti/tests.rs#L735). These checks run against synthetic inputs. Validate your agreement’s actual group and form schema separately.
