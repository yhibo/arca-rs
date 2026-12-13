# Verification and release limits

**2026-12-12 · pre-release 0.1.0 · macOS arm64**

[Operation matrix](coverage.md) · [Source register](sources.md) · [Enrollment](security.md) · [Reproduce the checks](../CONTRIBUTING.md)

The SDK implements **805 of 811 named operations** discovered in public sources. **75** distinct operations passed in homologación, including **63** public reads and **12** authenticated operations. The authenticated run covered WSAA and read-only WSFE requests. No live invoice submission, other fiscal write or production API was tested. Do not treat this snapshot as clearance for fiscal use.

## What each count establishes

| Layer | Result | Evidence and limits |
|---|---:|---|
| Service inventory | 73 entries | Includes restricted and retired services. 65 have at least one typed operation. Seven have no reliable public operation list. |
| Schema-based SOAP | 794 operations in 62 services | Each has an independent pair of XML vectors, typed request encoding, response decoding and element-by-element comparisons. |
| WSAA | 1 operation | TRA and attached CMS, simulated ticket responses, renewal, cancellation, error handling and independent signature checks. |
| SUD restrictions | 3 operations | Handwritten models tested against manual examples. The published WSDL could not be retrieved. |
| SETI | 7 routes | HTTP exchanges with loopback servers. Includes raw JSON documents for pre-VEP and key-set reads. A separately issued token is required. |
| Public homologación | 63 passed of 65 attempted | 61 generated SOAP health checks, SETI status and ENYSA version. Two failed endpoints are listed below. |
| Authenticated homologación | 12 passed of 12 distinct operations | WSAA login, nine WSFE reference catalogs, batch limit and exchange rate. Also checked a business rejection for the same rate operation. |
| Production | 0 attempted | Offline checks only. Production API testing is outside this verification plan. |

The 730 implemented operations without a successful live result include two failed public probes and 728 unattempted operations. Private or newly introduced services may be absent from the inventory. Public availability and an account’s permission to call a service are separate questions.

### Six named gaps

- Four operations belong to retired WSCREATEVEP. Use the SETI contract where authorized. There is no automatic migration of credentials, IDs or payloads.
- Mi Argentina’s `ObtenerResumenLiquidacion` appears in manual 2.2. The WSDL omits it and [the sandbox method page](https://webserviceshomoext.afip.gob.ar/miargentina-ws/servicios.asmx?op=ObtenerResumenLiquidacion) reports that the method is missing.
- `wsfecredagente.obtenerCuitsEmisores` has an abstract WSDL operation and XML types without a corresponding SOAP binding. Obtain a working binding before enabling it.

The seven entries without reliable operation lists include four replaced interfaces, APE, SUD contrataciones and WSAUTH. ARCA’s linked SUD contrataciones PDF describes a different service. The public SETI materials require WSAUTH without specifying a usable issuance contract. See [service-by-service notes](sources.md) for versions and sources.

## Credential checks

Offline verification covered key pairing, signed requests, environment-specific certificate chains and validity windows. Account-specific readiness records remain private. No revocation status check or production service authorization was performed. A valid certificate alone cannot establish WSAA access. Keep expiry dates, local paths and all identifying values in restricted operational records.

## Live evidence

These historical observations predate the privacy changes to buffer handling, credential files and diagnostics. The subsequent audit ran offline and did not repeat requests to ARCA.

Rerunning the public probes after the transport and dependency changes reproduced the same 63 successful operations, HTTP 404 and connection failure. The probes assert homologación before sending. Each generated status probe also checks the selected host against the test-host list. Success means the operation decoded. Some services can report a degraded component in a valid response. The dedicated WSFE and SETI tests additionally check the returned health values.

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
cargo test --lib --all-features live_status -- --ignored --test-threads=1
cargo test --all-features --test homologation _status -- --ignored --test-threads=1
cargo test --all-features --test homologation enysa_version -- --ignored --exact
```

### Authenticated homologación

The [read-only integration test](../tests/homologation.rs) ran with defaults disabled and the production feature absent. The SDK sent an attached RSA/SHA-256 CMS to WSAA and obtained a ticket accepted by WSFE. All requests shared a single client. The test never exported the ticket or logged fiscal payloads.

| Live evidence | What passed |
|---|---|
| WSAA `loginCms` | The SDK decoded the ticket and authenticated subsequent requests. This resolves the digest question for this sandbox integration. |
| Nine WSFE catalogs | Currency, VAT rate, tax, concept, voucher type, identity document, optional field, country and recipient VAT condition for class C. Every list had at least one non-nil entry and no business errors. |
| `FECompTotXRequest` | Positive record limit with no business errors. |
| `FEParamGetCotizacion` | A DOL query returned the expected currency and a positive quote. A deliberately unknown code returned a nonzero business error and no quote. The test does not rely on the wording or assign a specific error cause. |

Each run covered 11 distinct WSFE operations in 12 exchanges. Adding login gives 12 authenticated operations. A second run after the [WSAA duplicate-login window](https://www.arca.gob.ar/ws/WSAA/WSAAmanualDev.pdf) passed with the stricter rate assertion that checks only the significand. Repeated calls do not increase the count of distinct operations. The [sandbox guide](security.md#run-the-read-only-checks) describes prerequisites, the exact test filter and duplicate-login limits. Additional services require their own associations, some with separate agreements. An invoice end-to-end trial needs an eligible synthetic issuer, point of sale and permitted test data. No automated live test creates an invoice, payment or filing.

## Quality gates

Local runs used Rust 1.99.1 and 1.100.1 with the checked-in lockfile. The six principal checks and all three test configurations passed on 1.100.1. A toolchain change interrupted the initial coverage link. The rerun used 1.100.1 throughout. CI is configured for Linux. Hosted CI has not run. See [exact commands](../CONTRIBUTING.md).

| Check | Local result |
|---|---|
| Formatting, all-target all-feature Clippy with warnings denied, default all-target check | Passed |
| All features | 870 library tests, 5 integration tests and 10 doctests passed. 68 cases ignored by default, covering live probes and a microbenchmark. |
| Default and minimal feature sets | 248 and 84 tests passed respectively, including doctests. |
| Feature isolation | Before the shared ticket and buyer changes, all seven features passed individual test runs with defaults disabled. That earlier run also checked all 21 two-feature pairs across all targets on macOS arm64. The all-feature build passed. Intermediate groups of three to six features were not exhaustively tested. |
| Documentation | Six default doctests passed. Both default and all-feature rustdoc builds passed with warnings denied. Compile-only live examples were never executed as doctests. |
| Compatibility | Rust 1.90.0 passed a locked all-feature check across all targets, including examples and tests. |
| Dependencies | The 137 lockfile entries include 136 external packages. Locked and fresh graphs matched. cargo-audit loaded 1,641 advisories and reported no warnings. cargo-deny and cargo-machete passed. [Native verification and duplicate exception](dependencies.md). |
| Credential example | Seven unsafe configurations rejected, covering relative paths, in-tree storage, directory permissions, file permissions, symlinks, hard links and oversized files. A file of exactly 64 KiB passed the size check. |

### Coverage and test design

The final instrumented library run passed 870 tests. LLVM reported **90.38% of lines** (5,029 of 5,564), **88.36% of regions** and **86.80% of functions**. Run `cargo llvm-cov --workspace --lib --all-features --show-missing-lines` to reproduce it. Branch counts were unavailable. The instrumented set includes the contract harness and ignored status probes. Most generated declarations expand through shared macros and do not appear as separate files in LLVM’s totals. The operation matrix is the better measure of contract breadth.

The first successful measurement showed 89.79% line coverage. Inspecting uncovered code led to regression tests for a missing production endpoint, a service-specific ticket name, a SOAP 1.2 fault, XML control characters after long ASCII text and a header-only rejection without diagnostics. The final measurement still misses parts of the cryptographic and task-failure paths, some multipart and SETI error handling, and alternative wire types. The live probes were run separately without instrumentation. A separate integration regression checks that exponent digits in a zero quote cannot satisfy a positive-rate assertion.

- The [SOAP contract harness](../src/contracts.rs) checks request elements, namespace qualification, values, order, attributes, credential injection and response round trips. The external generator independently produced 794 pairs. libxml2 validated 1,568 message roots. Twenty requests have no body element. These examples generally exercise one occurrence and a single choice. Dedicated tests cover selected alternate choices, cardinality boundaries and absent, empty and nil values.
- The [WSAA tests](../src/auth/tests.rs) generate ephemeral keys and certificates, exercise mismatched or expired credentials and verify attached CMS. Tests cover overlapping logins, initiating caller cancellation, isolation, duplicate-ticket cooldowns and permanent failures.
- [Shared ticket tests](../src/auth/shared/tests.rs) exercise restart, expiration, key mismatch, scope separation, grant revocation, a failed commit, a lost response and duplicate-login cooldown. Two [independent Unix processes](../src/auth/shared/process_tests.rs) compete for an empty record and complete a single simulated login. The example SQL passed 13 checks with [PGlite](https://pglite.dev/docs/) in an isolated in-memory database. This does not establish concurrent behavior or permissions for an application’s PostgreSQL deployment.
- [Invoice tests](../src/invoice/tests.rs) cover DNI, CUIT, CUIL, CDI and unidentified consumers in requests, approvals and reconciliation. The guided workflow blocks 99/0 outside homologación. No live acceptance is claimed. See the [WSFEv1 manual](https://www.arca.gob.ar/fe/ayuda/documentos/wsfev1-RG-4291.pdf) and check the applicable identification rules independently.
- [Transport tests](../src/client/tests.rs) simulate dropped replies, malformed XML, SOAP faults, redirects and size limits. A synthetic invoice submission loses its response, then a read confirms the same invoice without a second authorization request. [Invoice tests](../src/invoice/tests.rs) cover contradictory replies, rejections, mismatched identities, amount and issue-window limits.
- [Property tests](../src/wire.rs) include 1,024 XML injection cases and 1,024 mutations of invoice responses per run. Additional properties exercise CUIT changes, exact amounts and decimal scale. These are bounded randomized tests.
- An external mutation run applied 32,768 deterministic byte edits to a synthetic WSAA response and another 32,768 to a synthetic MTOM message. No panic, empty accepted ticket credential, oversized decoded attachment result or tested error-marker disclosure occurred. Some edits preserve valid structure. This run checks specific properties and cannot establish that every accepted message is valid. Long-running coverage-guided fuzzing remains future work.
- [SETI tests](../src/seti/tests.rs) exercise owner and transaction matching, cancelled payments, query escaping, duplicated or missing sub-order identifiers and uncertain writes. Raw JSON for two routes needs application-level schema validation.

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
