# Verification and release limits

The [0.2.1 release](https://github.com/yhibo/arca-rs/releases/tag/v0.2.1) updates the [SDK](https://crates.io/crates/arca-rs/0.2.1) and the [CLI](https://crates.io/crates/arca-rs-cli/0.2.1). The eight companion libraries remain at [0.2.0](https://github.com/yhibo/arca-rs/releases/tag/v0.2.0). See the [release checks](https://github.com/yhibo/arca-rs/actions/workflows/ci.yml) for package, feature, database and CLI tests. The [operation matrix](coverage.md) now treats twelve additional methods as potential writes. The live results below describe the original run and do not imply new calls to ARCA.

## CLI voucher verification

**2026-12-16 · macOS arm64.** These checks cover the [direct interface](../tools/arca-rs-cli/docs/direct.md) and [interactive terminal](../tools/arca-rs-cli/README.md#interactive-assistant) included in `arca-rs-cli` 0.2.1. The SDK operation counts below reflect a separate, earlier run.

| Flow | Evidence | Limits |
|---|---|---|
| Public homologación | All 16 `live_status` tests enabled by the workspace passed, including WSFEv1, WSFEXv1, WSCT and WSFEcredAgente. | These are public availability probes without credentials or fiscal data. |
| Authenticated homologación | Login for WSFEv1, WSFEXv1, registration, WSFEcred and WSCDC. Public health checks, nine WSFE catalogs, the DOL rate and the issuer’s own registration returned usable results. | No customer records, responses, credentials or issuer numbers are part of the fixtures. Login alone does not verify the operations of a service. |
| Series in homologación | `invoice last` returned successfully for 1–4, 6–9, 11–13, 15, 19–21, 201–203, 206–208 and 211–213. | These are **24 reads**. A last number does not reserve the next number or establish eligibility. Both point-of-sale and activity queries reported WSFE 602 (no results). Readiness remained incomplete. No authorization request was sent. |
| Local sandbox | [Process tests](../tools/arca-rs-cli/tests/product.rs) and [direct invocation tests](../tools/arca-rs-cli/tests/direct.rs) exercise all 24 templates, journal lookup and PDF generation. [Terminal checks](../.github/scripts/test_terminal.py) exercise real keyboard interaction with fictitious data. | A simulation produces a draft without CAE or fiscal QR. |
| Authorization, recovery and printing | [Local tests](../tools/arca-rs-cli/src/billing/tests.rs) bind synthetic authorizations to each type in both environment configurations and render A4, 58 and 80 mm. The wrong environment must fail. An independent local run rasterized the 144 synthetic PDFs at 210 dpi with Poppler and decoded them with ZXing. All payloads matched the expected issuer, date, type, number, point, total, currency, exchange rate, authorization and applicable recipient fields. The three public sample sizes and the web preview were independently decoded from pixels and matched all 13 [ARCA QR fields](https://www.arca.gob.ar/fe/qr/documentos/QRespecificaciones.pdf). | Production was simulated. Synthetic approvals test local rendering, not ARCA acceptance or legal suitability for any issuer. The public example is marked as invalid for fiscal use. |

For field constraints see the [voucher guide](../tools/arca-rs-cli/docs/invoices.md), [WSFEv1 manual](https://www.afip.gob.ar/ws/documentacion/manuales/manual-desarrollador-ARCA-COMPG.pdf) and [WSFEXv1 manual](https://www.afip.gob.ar/ws/documentacion/manuales/WSFEX-Manualparaeldesarrollador_V3.1.1_ARCA.pdf).

## SDK snapshot

**2026-12-13 · 0.1.0 verification snapshot · macOS arm64**

[Results by service](services.md) · [Operation matrix](coverage.md) · [Source register](sources.md) · [Enrollment](security.md) · [Reproduce the checks](../CONTRIBUTING.md)

The SDK implements **805 of 811 named operations** discovered in public sources. **233 of 243** distinct operations with reported outcomes passed in homologación. The successful checks include **63** public reads and **170** authenticated operations across **25** service modules. The latter include WSAA login, WSFE queries, [two registry checks](#registry-checks) and [reference catalogs](#expanded-catalog-results) for agriculture, tax and invoicing. The run also included **34 private checks** and [**107 synthetic checks**](#synthetic-lookups). This brings the total to **384** distinct operations attempted. There are 243 published pass or fail results. No live invoice submission, other fiscal write or production API was tested. Do not treat this snapshot as clearance for fiscal use.

**Operation classification.** The historical counts below use the original classifications. The [current matrix](coverage.md) treats WSRGIVA batch lookup, the SCA accepted invoice query and ten customs detail methods as possible writes because they may notify taxpayers, change invoice state or consume pending events. Of 421 uncalled operations, the revised classification yields 187 reads and 234 possible writes.

## What each count establishes

| Layer | Result | Evidence and limits |
|---|---:|---|
| Service inventory | 73 entries | Includes restricted and retired services. 65 have at least one typed operation. Seven have no reliable public operation list. |
| Schema-based SOAP | 794 operations in 62 services | Each has a local HTTP exchange, two failure paths, a primary XML pair and at least one schema-valid alternative response. |
| WSAA | 1 operation | TRA and attached CMS, simulated ticket responses, renewal, cancellation, error handling and independent signature checks. |
| SUD restrictions | 3 operations | Handwritten models tested against manual examples. The published WSDL could not be retrieved. |
| SETI | 7 routes | HTTP exchanges with loopback servers. Includes raw JSON documents for pre-VEP and key-set reads. A separately issued token is required. |
| Public homologación | 63 passed of 65 attempted | 61 generated SOAP health checks, SETI status and ENYSA version. Two failed endpoints are listed below. |
| WSAA and WSFE | 12 passed of 14 distinct operations | WSAA login, nine WSFE reference catalogs, batch limit and exchange rate. The rate test also checked a business rejection. Two [issuer checks](#issuer-configuration) were inconclusive. |
| Initial authenticated catalogs | 20 passed of 22 attempted | All 10 agriculture and 3 tax catalogs passed. In invoicing, 7 of 9 passed. See [results and prerequisites](#additional-read-only-checks). |
| Expanded catalogs | 136 passed of 140 new operations | [Grouped results](#expanded-catalog-results) exclude two diagnostics already counted above. |
| Private checks | 34 additional operations | Only the scope of these [issuer checks](#issuer-configuration) is published. They are excluded from the pass and fail counts. |
| Registry checks | 2 passed | The [A100 province table and the A4 testing record](#registry-checks) both passed field checks. |
| Synthetic checks | 107 additional operations | [Fixed test inputs](#synthetic-lookups) exercised lookups and error handling. These calls contribute only to the attempted count. |
| Production | 0 attempted | Offline checks only. Production API testing is outside this verification plan. |

At least one call was attempted for each of the 65 implemented services. In 63 services at least one response passed its checks. The run included every public method in the SDK, with two attempts for WSFE status and both a status and a version query for ENYSA. Authenticated checks reached 30 modules. At least one authenticated operation passed in 25 of them. The public and authenticated counts overlap at the service level.

Of the 805 implemented operations, 421 have no recorded call in homologación. They comprise 199 reads and all 222 possible writes. Ten reported checks did not pass. Two public endpoints failed, two WSFE issuer checks were inconclusive and six general catalog replies did not pass validation. Private or newly introduced services may be absent from the inventory. Public availability and an account’s permission to call a service are separate questions.

### Six named gaps

- Four operations belong to retired WSCREATEVEP. Use the SETI contract where authorized. There is no automatic migration of credentials, IDs or payloads.
- Mi Argentina’s `ObtenerResumenLiquidacion` appears in manual 2.2. The WSDL omits it and [the sandbox method page](https://webserviceshomoext.afip.gob.ar/miargentina-ws/servicios.asmx?op=ObtenerResumenLiquidacion) reports that the method is missing.
- `wsfecredagente.obtenerCuitsEmisores` has an abstract WSDL operation and XML types without a corresponding SOAP binding. Obtain a working binding before enabling it.

The seven entries without reliable operation lists include four replaced interfaces, APE, SUD contrataciones and WSAUTH. ARCA’s linked SUD contrataciones PDF describes a different service. The public SETI materials require WSAUTH without specifying a usable issuance contract. See [service-by-service notes](sources.md) for versions and sources.

## How to assess an operation

1. Find your module in the [service results](services.md). Check its Cargo feature, restrictions and delivery environment in the [source register](sources.md).
2. Find the exact method in the [matrix](coverage.md). A public status reply says nothing about the ability to look up a person, submit a declaration or settle an order. The distinction between **read** and **write** reflects the SDK’s handling of uncertain outcomes. A WSDL alone does not establish side effects.
3. Run the relevant local cases, then verify the specific operation under your own association in homologación. Check business errors, returned identifiers, amounts and individual outcomes. For a write, test reconciliation after a lost reply before deploying. No production readiness is inferred from these results.

### Transport and schema checks

The [HTTP fixture](../src/client/tests.rs) redirects only test builds to a server on the loopback interface. The [contract harness](../src/contracts.rs) uses the real typed client on all 797 SOAP operations other than WSAA. Each operation receives a successful synthetic reply, an HTTP 500 SOAP fault and a response for the wrong operation. The test checks the HTTP media type, SOAP action, authentication behavior, exact request body and decoded fields. The two errors must remain identifiable on reads. After a possible write they must carry `Error::Uncertain` and the correct operation name. Separate calls are deliberate. Extra HTTP requests fail the test. The SDK's 220 SOAP writes and 2 SETI writes were exercised only locally.

- A [pinned dispatch table](../tests/fixtures/dispatch.tsv) checks names, schema version of the SOAP envelope, authentication and write classification. A [matrix regression test](../src/contracts/inventory.rs) also reconciles the documented SOAP methods with their test cases and policies. The [Rust SDK workflow](https://github.com/yhibo/arca-rs/actions/workflows/ci.yml) runs this suite on Linux for pushes and pull requests.
- A separate verifier followed ports, bindings, operations, messages and root names for all 794 generated methods. It found 789 SOAP 1.1 bindings and 5 SOAP 1.2 bindings. 764 actions have a URI, 25 specify an empty action and 5 omit it. The SDK uses HTTPS on two services that advertise HTTP in the WSDL. Three services omit a trailing slash from the published address. The local tests cannot confirm routing at the provider. Three methods also declare response headers outside the modeled body.
- A fresh retrieval from homologación matched 64 of 65 public definition files byte for byte. MTXCA still exposes only a fragment of its schema. Its single declared element changed, while the 27 operation bindings and messages matched. The [supplemental schema](sources.md#contract-differences) remains a source of uncertainty. This comparison includes two imports and SETI’s OpenAPI. It excludes retired WSCREATEVEP and the unavailable WSCTA and SUD WSDLs.
- The [additional examples](../tests/fixtures/alternatives.tsv) exercise 665 request roots and 1,626 reply roots independently validated with libxml2. These include 784 three-entry lists with distinguishable values and 57 alternative choice branches. The additional cases run through the Rust codec. The primary cases exercise the full HTTP client. Not every possible combination or fiscal rule has been tested.
- [Business cases](../src/contracts/business.rs) cover mixed taxpayer batches, missing debt responses, partial errors in grain orders, cargo validation, refund precision, certificate numbers and electronic inbox paging. The [WSLPG regressions](../src/wire/wslpg_tests.rs) reproduce a list order defect in five methods and reject misplaced fields without imposing the cancellation group’s size limit on ordered lists.
- SETI tests use a separate JSON server. The SDK checks record identity, bounded identifiers and valid tax codes. Use `Order::matches_obligations` to check the sum of the returned line items, then compare the amounts and identifiers with your original order. Use `Batch::references` to distinguish known orders from unmatched receipts. A missing reference in a partial response is insufficient evidence to close a payment.

## Additional read-only checks

On 2026-12-13 the [catalog probe](../tests/reference.rs) checked 22 distinct operations in homologación. Each query used the typed client and a WSAA ticket for its service in homologación. No query took a taxpayer, transaction or document as a search parameter. The counts below cover reference data only. They do not establish the right to retrieve records or submit transactions.

| Area | Passed | What the successful checks returned |
|---|---:|---|
| Agriculture | 10 of 10 | Province lists, packaging and goods types |
| Tax | 3 of 3 | Response codes and states, including the electronic mailbox service |
| Invoicing | 7 of 9 | Currencies for exports, insurance, both BFE versions and MTXCA, document types and credit invoice rejection reasons |

The SDK decoded service errors in both `wsct::consultarMonedas` and `wsfecredagente::obtenerMotivosRechazo`. Repeated diagnostics confirmed these results. The operation matrix retains **Catalog not validated** for both.

### Expanded catalog results

On 2026-12-13 the [grouped test](../tests/expanded.rs) exercised 142 methods across the same 22 modules. Two requests repeated the failures above. Of the **140 new operations**, 134 passed on the first run and two more passed on follow-up. Together the two suites validated **156 of 162 distinct catalogs**. A successful check requires usable typed data, such as a populated code and description or a positive exchange rate for the requested date. A ticket, a successful HTTP status or a decoded error alone cannot pass.

| Service | Evidence and limit |
|---|---|
| WSCT | 16 of 17 general reads passed. The currency list returned code 5000, a general application error in the [manual, p. 14](https://www.arca.gob.ar/ws/documentacion/manuales/Manual_Desarrollador_WSCT_v1.6.4.pdf#page=14). Other methods accepted the same ticket. The payment list and card types passed together using the credit-card selection after the debit example returned validation 1200. See [p. 115](https://www.arca.gob.ar/ws/documentacion/manuales/Manual_Desarrollador_WSCT_v1.6.4.pdf#page=115). |
| WSFECREDAGENTE | The rejection-reasons catalog requires an eligible agent in addition to WSAA access. Check the [common eligibility rules, pp. 18–19](https://servicioscf.afip.gob.ar/facturadecreditoelectronica/documentos/Manual_Desarrollador_WSFECREDAGENTE-1.1.0.pdf#page=18) before repeating this test. |
| WSTABACO | The product list passed after the SDK accepted an omitted `eventos` field as documented in the [manual, pp. 151–152](https://www.arca.gob.ar/ws/WSTABACO/Manual_Desarrollador_WSTABACO_v1_0.pdf#page=151). A [regression test](../src/contracts/business.rs) still rejects missing or empty products and malformed events. |
| WSAGR, WSBFE and WSCDC | `ConsultaObs`, legacy `BFEGetCotizacion` and `OpcionalesTipoConsultar` returned service errors. A later WSCDC attempt timed out. The separate WSBFEv1 rate query passed. |
| WSFEXv1 | `FEXGetPARAM_MON_CON_COTIZACION` did not produce a usable row for either requested day. On repeat, the currency and positive rate checks succeeded but the returned date did not match the request. The single currency rate method passed. |

Configure the [private sandbox directory](security.md#run-the-read-only-checks). Choose a module from the table below, using `wsbfe-pair` for both BFE bindings. For a focused recheck set `ARCA_CATALOG_RECHECK=1` in the same invocation for one of the services in the results table. The optional `ARCA_SHOW_CATALOG_CODES=1` diagnostic adds only recognized error codes and quote validation flags. Keep output private. Allow the WSAA login interval between runs for the same service.

```sh
ARCA_CATALOG_GROUP=wsct cargo test --frozen --no-default-features --features agriculture,tax,invoicing --test expanded expanded_catalogs -- --ignored --exact
```

### Repeat a catalog check

The probe is opt-in. With an authorized homologación identity, [configure the private directory](security.md#run-the-read-only-checks) and choose one service. The fixed allowlist accepts no business parameters. The test checks for usable reference data, without printing identifiers or payloads. It does not request permissions.

```sh
ARCA_REFERENCE_SERVICE=wscpe cargo test --frozen --no-default-features --features agriculture --test reference reference_catalog -- --ignored --exact
```

| Cargo feature | Select one module | Reference data |
|---|---|---|
| `agriculture` | `wscpe`, `wslca`, `wslsp`, `wsltv`, `wslum`, `wsremcarne`, `wsremharina`, `wslpg` | Provinces |
| `agriculture` | `wsremazucar`, `wstabaco` | Packaging or goods types |
| `tax` | `wsagr`, `wsccomu`, `wsicdb` | Response codes or states |
| `invoicing` | `wsfexv1`, `wsseg`, `wsbfev1`, `wsbfe`, `wsmtxca`, `wsct` | Currencies |
| `invoicing` | `wscdc` | Document types |
| `invoicing` | `wsfecred`, `wsfecredagente` | Rejection reasons |

These 22 modules use 21 WSAA service identifiers. Check the [sandbox mapping](sources.md) before requesting access. Run one selector per invocation with defaults disabled and omit the production feature. Both BFE versions share `wsbfe`. To check both, use the paired selector below. It passed both queries with one client and a shared ticket. Separate invocations must respect the [WSAA login interval](https://www.arca.gob.ar/ws/WSAA/WSAAmanualDev.pdf).

```sh
ARCA_REFERENCE_SERVICE=wsbfe-pair cargo test --frozen --no-default-features --features invoicing --test reference reference_catalog -- --ignored --exact
```

In the first authorization check, WSAA denied access for four service identifiers before any catalog call. Those checks do not count as catalog attempts. After the necessary test associations were confirmed, all four returned usable catalogs. Verify the association in [WSASS](https://www.arca.gob.ar/ws/WSASS/WSASS_manual.pdf) before retrying. See the [operation matrix](coverage.md) for calls that actually reached the service.

## Credential checks

Offline verification covered key pairing, signed requests, environment-specific certificate chains and validity windows. Account-specific readiness records remain private. No revocation status check or production service authorization was performed. A valid certificate alone cannot establish WSAA access. Keep expiry dates, local paths and all identifying values in restricted operational records.

## Live evidence

An earlier run repeated the public and authenticated checks after the transport, credential handling and privacy changes. All public probes assert homologación before sending. Each generated status probe also checks the selected host against the test-host list and requires one nonempty value for each of the application, database and authentication components.

Of 65 distinct public probes, 48 reported OK for all checked components, [14 returned other values](services.md#component-reports), one reported a version and two failed. A decoded status is evidence of a usable exchange. It cannot determine the cause of a non-OK indicator or confirm downstream availability. WSFE was checked twice and counted once. SETI checks application and database only. The table also preserves earlier findings from troubleshooting.

| Observation | Outcome |
|---|---|
| WSFEv1 `FEDummy` | Application, database and authentication reported OK. The public example also ran successfully. |
| WSBFEv1, WSSEG and WSSV | Initial routing selected the wrong binding. Selecting the SOAP operation corrected all three probes. |
| WSCCOMU | A real response used SOAP 1.2, multipart MTOM and a different server-field order. A bounded multipart parser and a targeted order exception passed the rerun. |
| Legacy WSBFE | Public health check passed. Its production route remains disabled. |
| WSCTA | HTTP 404 from the manual’s homologación address. Confirm the active endpoint and contract with ARCA. |
| SUD restricciones | The default trust store rejected the test chain. An independent TLS probe using only [ARCA’s published homologación root](https://www.arca.gob.ar/ws/documentacion/certificados.asp) for this host passed certificate validation. The peer reset the WSDL and dummy exchanges before an HTTP response. Confirm endpoint access and trust configuration with ARCA. No global trust settings changed. |

Repeat public probes explicitly. These commands contact ARCA and include the two endpoints that failed. They never select production.

```sh
cargo test --lib --all-features live_status -- --ignored --test-threads=2 --nocapture
cargo test --all-features --test homologation _status -- --ignored --test-threads=1
cargo test --all-features --test homologation enysa_version -- --ignored --exact
```

### Sector status checks

A repeat run of the public `dummy` operations for SIRE, JAZA, WSCEC and Trabajo F931 returned `OK` for all three components in each reply. Each method counts once in the public total. This check used no credentials and establishes no access to records. All 27 operations across the four services passed the local HTTP tests, including two WSCEC queries that may create jobs.

### Authenticated homologación

The [read-only integration test](../tests/homologation.rs) ran with defaults disabled and the production feature absent. The SDK sent an attached RSA/SHA-256 CMS to WSAA and obtained a ticket accepted by WSFE. All requests shared a single client. The test never exported the ticket or logged fiscal payloads.

| Live evidence | What passed |
|---|---|
| WSAA `loginCms` | The SDK decoded the ticket and authenticated subsequent requests. This resolves the digest question for this sandbox integration. |
| Nine WSFE catalogs | Currency, VAT rate, tax, concept, voucher type, identity document, optional field, country and recipient VAT condition for class C. Every list had at least one non-nil entry and no business errors. |
| `FECompTotXRequest` | Positive record limit with no business errors. |
| `FEParamGetCotizacion` | A DOL query returned the expected currency and a positive quote. A deliberately unknown code returned a nonzero business error and no quote. The test does not rely on the wording or assign a specific error cause. |

Each WSFE catalog run covered 11 distinct WSFE operations in 12 exchanges. Adding login gives 12 authenticated operations for this test. A second run after the [WSAA duplicate-login window](https://www.arca.gob.ar/ws/WSAA/WSAAmanualDev.pdf) passed with the stricter rate assertion that checks only the significand. A third run with the current credential loader and redacted diagnostics reproduced all 12 checks. Repeated calls do not increase the count of distinct operations. The [sandbox guide](security.md#run-the-read-only-checks) describes prerequisites, the exact test filter and duplicate-login limits. Additional services require their own associations, some with separate agreements. An invoice end-to-end trial needs an eligible synthetic issuer, point of sale and permitted test data. No automated live test creates an invoice, payment or filing.

### Issuer configuration

The separate `issuer_configuration` test reads only the authorized issuer’s WSFE setup in homologación. Both `FEParamGetActividades` and `FEParamGetPtosVenta` returned decodable replies. Neither met the requirement for a nonempty list of complete entries without business errors. The matrix records **No usable list** for both. A later read-only CLI check successfully authenticated and received [WSFE business code 602](https://www.arca.gob.ar/fe/ayuda/documentos/wsfev1-RG-4291.pdf#page=21) on both calls. A single 602 with no rows maps to `no_results` and leaves readiness unconfirmed. It does not establish the production registration. In the same session, the nine general tables, exchange rate, numbering and registration reads succeeded. Only aggregate outcomes were retained.

To repeat this check, first follow the [private directory setup](security.md#run-the-read-only-checks) and respect the WSAA login interval after the catalog test. The test reports only which checks passed and discards the returned lists.

```sh
cargo +stable test --workspace --frozen --no-default-features --test homologation issuer_configuration -- --ignored --exact
```

#### Additional private checks

The [separate, opt-in tests](../tests/expanded.rs) use the same sandbox safeguards. `issuer_setup` covers 19 reads for sales or dispatch points, activities and last request identifiers. `issuer_numbers` covers 15 sequence queries at a fixed example point or branch. This example is synthetic and may be unassigned. The checks require a usable response, with a positive previous number for the numbering test. An empty or uninitialized series can therefore be inconclusive. Neither test uses a returned number to retrieve or create a document.

Only run these checks with explicit authorization for your own test issuer. Select a group in the relevant source file, respect the WSAA login interval, and keep logs private. The catalog selector cannot start an issuer check. The matrix records **Private check** only for methods exercised. It discloses neither returned data nor per-operation outcomes.

```sh
ARCA_ISSUER_GROUP=wsmtxca cargo test --frozen --no-default-features --features agriculture,tax,invoicing --test expanded issuer_setup -- --ignored --exact
ARCA_NUMBERS_GROUP=wsfev1 cargo test --frozen --no-default-features --features agriculture,tax,invoicing --test expanded issuer_numbers -- --ignored --exact
```

### Registry checks

Both calls used WSAA in homologación. They cover two distinct operations.

- **A100** `getParameterCollectionByName` returned the requested [province collection](https://www.arca.gob.ar/ws/ws_sr_padron_a100/manual_ws_sr_padron_a100_v2.1.pdf#page=15), `SUPA.E_PROVINCIA`. The check required the matching collection name and at least one entry with a nonempty code and description.
- **A4** `getPersona` used the first legal entity in the [A4 testing list published by ARCA](https://www.arca.gob.ar/ws/documentacion/catalogo.asp). The identifier matched the request, the type was a legal entity and both the registered name and registration status were present. The checker discarded the record in memory. It never used that identifier with another service.

The remaining registry probes used an impossible identifier. They cannot confirm positive lookups for Constancia, A10, A13 or WSAPOC. Both WSAPOC bulk methods remain untested in homologación.

### Synthetic lookups

The read-only checks covered 107 operations with test inputs in homologación. The original 96 used fixed document numbers, bounded date ranges and deliberately invalid identifiers. Another 11 covered six Constancia operations, one A10 lookup, three A13 queries and one WSAPOC lookup. Each list request supplied a single impossible identifier. The runners kept credentials outside the checkout, discarded replies and recorded only operation names with the label **Synthetic check**. This label covers negative tests and responses that could not be validated. A rejection can exercise error handling without demonstrating that an authorized caller can retrieve a valid record.

**Incomplete error responses.** [Regression tests](../src/contracts/business.rs) cover seven reads on WSFECRED, WSLPG and WSREMAZUCAR. When a required history or certificate field cannot be read, or a required list is empty, the SDK returns `Error::Malformed`. Three controls show that a response containing only errors is accepted where the operation makes its result fields optional. Inspect the error collection before using the result. These fixtures are synthetic and the operation counts above exclude repeat attempts.

The remaining 199 reads have different prerequisites. 176 use 25 WSAA service names and five require confirmation of the service profile. Four SETI reads use WSAUTH. Seven WSCPE queries need an isolated test context and five queries lack filters that would limit results to test records. Two further WSAPOC methods retrieve lists for all cases or a range of publication dates. A WSAA ticket request alone never counts as a call to a business operation.

**Side effects.** The [agent manual, p. 25](https://servicioscf.afip.gob.ar/facturadecreditoelectronica/documentos/Manual_Desarrollador_WSFECREDAGENTE-1.1.0.pdf#page=25) states that `wsfecredagente::consultarFacturasInformadas` moves available invoices to pending confirmation. The SDK treats it as a write. It was tested only on loopback. Reconcile any `Error::Uncertain` before deciding whether to retry.

**WSCEC recovery.** The [WSCEC manual, sections 1.4, 1.5 and 2.3](https://www.arca.gob.ar/ws/wscec/manual-wscec.pdf#page=8) describes asynchronous export queries. Both `consultarComprobantesExpoPeriodo` and `consultarComprobantesExpoInscripcion` can start a pending job. If the reply is lost the SDK returns `Error::Uncertain` for ambiguous outcomes. Before resubmitting, use `obtenerConsultas` with the intended taxpayer and both date bounds to find the job and check its state. A duplicate pending query can return error 4019. Retrieve an existing result by its query code. No authenticated WSCEC or F931 call was made with a personal account.

## Quality gates

The table summarizes local checks on macOS. The default and all-feature suites, formatting and Clippy were rerun after the write classification and diagnostic tests changed. Coverage and isolated feature counts describe the earlier runs identified below.

For a specific commit, check [Rust SDK](https://github.com/yhibo/arca-rs/actions/workflows/ci.yml) and [Dependency security](https://github.com/yhibo/arca-rs/actions/workflows/dependencies.yml). CI uses local test servers and does not need ARCA credentials. See the [reproduction steps](../CONTRIBUTING.md).

| Check | Local result |
|---|---|
| Formatting, all-target all-feature Clippy with warnings denied, default all-target check | Passed |
| All features | 902 library tests, 5 integration tests and 10 doctests passed. 73 cases ignored by default, covering live probes and a microbenchmark. |
| Default and minimal feature sets | 253 and 86 tests passed respectively, including doctests. |
| Feature isolation | All seven features passed individual test runs with defaults disabled. An earlier run checked all 21 two-feature pairs across all targets on macOS arm64. The all-feature build passed. Intermediate groups of three to six features were not exhaustively tested. |
| Documentation | 6 default doctests passed. Both default and all-feature rustdoc builds passed with warnings denied. The published names and response links for 797 SOAP operations, 7 SETI method anchors and the public WSAA setup and execution path were checked against the rendered HTML. Compile-only live examples were never executed as doctests. |
| Compatibility | Rust 1.90.0 passed a locked all-feature check across all targets, including examples and tests. |
| Dependencies | The lockfile contains the SDK and 135 external packages. The fresh resolution matched the lockfile. Neither graph has duplicate versions. [Dependency policy and native verification](dependencies.md). |
| Credential example | Seven unsafe configurations rejected, covering relative paths, in-tree storage, directory permissions, file permissions, symlinks, hard links and oversized files. A file of exactly 64 KiB passed the size check. |

### Feature runs

Each row records an earlier isolated run, before the three additional error-response tests. The command was `cargo test --workspace --frozen --no-default-features --features <feature>`. The counts include shared core tests and doctests, so adding rows would double-count cases. The production feature only compiles and exercises local behavior. The live checks above are separate.

| Feature | Passed | Ignored by default |
|---|---:|---:|
| `agriculture` | 391 | 16 |
| `customs` | 339 | 30 |
| `invoicing` | 233 | 16 |
| `production` | 87 | 5 |
| `registry` | 105 | 10 |
| `seti` | 113 | 6 |
| `tax` | 161 | 19 |

### Coverage and test design

The preceding instrumented library run passed 899 tests. LLVM reported **91.73% of lines** (5,577 of 6,080), **89.83% of regions** and **88.27% of functions**. Run `cargo llvm-cov --workspace --lib --all-features --show-missing-lines` to reproduce it. Branch counts were unavailable. The instrumented set includes the contract harness and ignored status probes. For comparison, excluding the four contract test files (`contract_cases.rs`, `contracts.rs` and both files in `contracts/`) leaves 2,476 covered lines of 2,623 in the report. The badge uses the full measured total. Most generated declarations expand through shared macros and do not appear as separate files in LLVM’s totals. The operation matrix is the better measure of contract breadth.

The first successful measurement showed 89.79% line coverage. Inspecting uncovered code led to regression tests for a missing production endpoint, a service-specific ticket name, a SOAP 1.2 fault, XML control characters after long ASCII text and a header-only rejection without diagnostics. The final measurement still misses parts of the cryptographic and task-failure paths, some multipart and SETI error handling, and alternative wire types. The live probes were run separately without instrumentation. A separate integration regression checks that exponent digits in a zero quote cannot satisfy a positive-rate assertion.

- The [SOAP contract harness](../src/contracts.rs) checks request elements, namespace qualification, values, order, attributes, credential injection and response round trips. The external generator independently produced 794 pairs. libxml2 validated 1,568 message roots. Twenty requests have no body element. The primary examples generally exercise one occurrence and a single choice. The extra vectors and handwritten tests cover further choices, cardinality boundaries and absent, empty and nil values.
- The [WSAA tests](../src/auth/tests.rs) generate ephemeral keys and certificates, exercise mismatched or expired credentials and verify attached CMS. Tests cover overlapping logins, initiating caller cancellation, isolation, duplicate-ticket cooldowns and permanent failures.
- [Shared ticket tests](../src/auth/shared/tests.rs) exercise restart, expiration, key mismatch, scope separation, grant revocation, a failed commit, a lost response and duplicate-login cooldown. Two [independent Unix processes](../src/auth/shared/process_tests.rs) compete for an empty record and complete a single simulated login. The example SQL passed 13 checks with [PGlite](https://pglite.dev/docs/) in an isolated in-memory database. This does not establish concurrent behavior or permissions for an application’s PostgreSQL deployment.
- [Invoice tests](../src/invoice/tests.rs) cover DNI, CUIT, CUIL, CDI and unidentified consumers in requests, approvals and reconciliation. The unbound `Buyer::unidentified()` remains restricted to homologación. With `production`, tests cover the explicit exception in `Buyer::unidentified_for`, including date and total mismatches and both sides of the [identification threshold](https://www.boletinoficial.gob.ar/detalleAviso/primera/343656/20260629). No live acceptance is claimed. See the [WSFEv1 manual](https://www.arca.gob.ar/fe/ayuda/documentos/wsfev1-RG-4291.pdf) and check the applicable identification rules independently.
- [Transport tests](../src/client/tests.rs) simulate dropped replies, malformed XML, SOAP faults, redirects and size limits. A synthetic invoice submission loses its response, then a read confirms the same invoice without a second authorization request. [Invoice tests](../src/invoice/tests.rs) cover contradictory replies, rejections, mismatched identities, amount and issue-window limits.
- [Property tests](../src/wire.rs) include 1,024 XML injection cases and 1,024 mutations of invoice responses per run. Additional properties exercise CUIT changes, exact amounts and decimal scale. These are bounded randomized tests.
- An external mutation run applied 32,768 deterministic byte edits to a synthetic WSAA response and another 32,768 to a synthetic MTOM message. No panic, empty accepted ticket credential, oversized decoded attachment result or tested error-marker disclosure occurred. Some edits preserve valid structure. This run checks specific properties and cannot establish that every accepted message is valid. Long-running coverage-guided fuzzing remains future work.
- [SETI tests](../src/seti/tests.rs) exercise owner and transaction matching, cancelled payments, query escaping, duplicated or missing sub-order identifiers and uncertain writes. The [OpenAPI comparison](https://seti-setipago-api-qaext.arca.gob.ar/v3/api-docs) matched the seven route names and verbs, including the distinct transaction spellings. The request and response models together expose all 83 properties by name and JSON kind across 12 object schemas. This comparison combines directions and does not check every constraint. The tests cover typed payment identifiers, taxpayer mismatches, optional descriptions, posting dates and partial receipts. Use `Receipt::has_required_fields()` to detect a partial receipt and `response.order_descriptions()` to read labels on demand. A complete receipt can still be cancelled. The pre-VEP and key-set routes return documents without a typed payload. Validate any additional fields needed for your workflow. The v1 selector conflict with the manual remains open.

### Independent evidence

The separate `arca-rs-verification` workspace contains WSDL hashes, scripts, reports and pinned package archives. The Rust test suite does not use that workspace. No account data was sent to comparison providers.

| Comparison | Result |
|---|---|
| [Arca SDK](https://github.com/ralcorta/arcasdk), TypeScript | The published `@arcasdk/core` 2.0.2 artifact accepted all 1,540 numeric CUIT candidates, including invalid check digits. Its reported source revision has a 1.2.0 manifest. We pinned the package and make no source-equivalence claim. |
| [Second TypeScript implementation](https://github.com/ramiidv/arca-sdks) | Rust agreed with `@ramiidv/arca-common` 0.11.0 on all 1,540 numeric cases. Both accepted 139. Rust rejected all ten malformed or noncanonical controls, including punctuation the other client normalizes. This tests syntax, not registration. |
| Cryptography and schemas | OpenSSL 3.5.10 CLI verified attached SHA-256 signatures for three synthetic audiences. libxml2 validated request, TRA and simulated response structures. The CLI and Rust use OpenSSL, so this cross-check shares the cryptographic provider. WSAA 1.2.2 names SHA-1. The live sandbox accepted SHA-256. The SDK never silently downgrades the digest. |
| MTXCA | The public WSDL is incomplete. A supplemental schema matches the service’s 27 operations and 55 messages. Across two manual editions, 49 of 53 nonempty roots per edition had identical field-name sets. Four differences per edition remain. This does not validate every type or field constraint. |

## Architecture and trade-offs

**Typed SOAP operations.** A sealed trait ties every request to one response, a fixed endpoint and the declared write policy. The generated models are checked in so ordinary builds require no generator or network discovery. Regenerating all bindings and fixtures in a disposable checkout and applying the documented formatting steps reproduced the source and tests byte for byte. Features limit the number of service types a client must compile. On this target, Cargo listed 98 unique direct and transitive normal dependencies for both the minimal and default builds, and 103 with all features. This count excludes development and build edges. The SETI feature enables direct Serde and JSON support. The trade-off is a large source tree. Two bindings need an explicit WSAA service name in homologación. Nineteen lack a production default. See the [environment-specific mappings](sources.md). SOAP dates and identifiers can still be strings or integer fields according to the schema. General pattern, scale, enumeration and fiscal checks are incomplete. Outbound MTOM is unavailable.

**Authentication and transport.** Immutable client identity scopes ticket storage more narrowly than a shared cache keyed only by service. Clones share an HTTP pool and independent service locks. Queued tasks reuse the first successful login. The default cache is in memory. With [shared tickets](replicas.md), the SDK encrypts the state and coordinates login through a caller-provided store. Per-CUIT authorization remains mandatory even for in-memory reuse. The parser bounds response bytes and XML node counts. It retains the reply during decoding. Size limits do not cap total process memory. See [security](security.md) for ownership, timeouts and recovery.

**Financial outcomes.** Monetary XML values preserve lexical precision. The guided Factura C and SETI workflows use integer centavos. The invoice object permits one write attempt and exposes exact-number reconciliation. A durable, application-level lock and intent record remain necessary. The generic API leaves partial approvals, business errors and eligibility checks to the caller. The high-level workflow covers only the documented domestic goods case.

### Local performance

Release measurements on arm64, without a network. The WSFE benchmark preceded the dependency changes and used seven alternating pairs of runs. Each run reports the median of 21 batches of 1,000 operations. The first series ran during other builds. The repeat used the same two binaries after the project builds finished. Use the results to identify hot paths, not as latency guarantees.

| Workload | Baseline | After optimization |
|---|---:|---:|
| Encode 6,312-byte WSFE request during builds | 15.78 µs | 4.99 µs |
| Decode 862-byte response during builds | 10.18 µs | 11.55 µs |
| Encode, repeat after builds | 7.902 µs | 2.585 µs |
| Decode, repeat after builds | 5.355 µs | 5.357 µs |

Reserving space for credentials and copying long safe ASCII spans reduced median encoding time by about 68%. The decode algorithm was unchanged in this comparison. Its measured time rose about 13%. The repeat showed a 67% encoding reduction and essentially unchanged decoding. The initial decoding slowdown did not reproduce. See the [benchmark](../benches/codec.rs). No heap-allocation counts or network throughput estimates were collected.

A separate run with the updated lockfile, Rust 1.100.1 and static OpenSSL 3.5.10 measured 21-batch medians of **699.86 µs** for a synthetic RSA-2048 TRA, CMS and envelope, **36.96 µs** for ticket parsing and **0.389 µs** for an uncontended cache hit. The signing workload starts with parsed credentials. This supports reusing tickets and moving signing off the async worker. It excludes server response time, TLS, process startup and contention.

The project uses a small in-crate timing harness to measure private codecs, with no Criterion dependency. Standard Cargo runs include doctests. Nextest is optional. The [dependency checks](../CONTRIBUTING.md#review-dependency-changes) include license enforcement. Distribution of the SDK still requires a license decision. The crate forbids unsafe Rust. Full Miri runs would cross OpenSSL FFI and real socket boundaries, so they are outside the current gates.
