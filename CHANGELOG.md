# Changelog

## [Unreleased]

## [0.2.1] - 2026-12-16

### CLI issuance and recovery

- Discover 24 voucher types with `invoice types`. Generate a JSON template for any code with `invoice example CODE` or two consecutive demo invoices with `invoice example batch`.
- Use `--profile NAME` and `--issue ENVIRONMENT` for authorized direct creation or sequential batches. Individual requests can include `--pdf PATH`. The reviewed workflow and its exit codes remain available.
- Pipe one passphrase line followed by JSON with `--passphrase-line` for an encrypted key. Direct mode distinguishes rejection (3), uncertainty (4) and a saved voucher with a failed PDF (5). Reconciliation and PDF recovery never resubmit.
- Validate export IDs across all rows during batch review. Release the workspace lock explicitly on close. Nested help works without a profile.

### Terminal workflows and guides

- Open special invoices with `T` and review JSON batches with `O`. At individual review `G` combines submission and PDF output. Real submissions retain manual confirmation. The contact book now supports foreign recipients.
- Add bilingual CLI guides, two recorded simulations, a QR sample preview and a new project mark. The guides show how to install the release, try local simulations and switch to a production profile.

### Terminal navigation

- Press `Enter` to choose a field value or see actions for a review, voucher, contact or template. Search by name or full code. `Esc` cancels a choice, `Tab` keeps the current value and advances, and `F5` continues from the last field. Explicit confirmation is still required for writes.
- Fix multi-character VAT input such as `15` and `10.5`. Restore focus to the incompatible field when validating an unidentified customer.
- Show a proportional scrollbar on long menus and tables. Navigate filtered results with the arrow keys and clear searches with `Ctrl+U`. Empty lists now offer the next available action.

## [0.2.0] - 2026-12-16

Install the SDK with `cargo add arca-rs@0.2.0` and the terminal application with `cargo install arca-rs-cli --locked`. The [workspace guide](https://github.com/yhibo/arca-rs/blob/v0.2.0/docs/workspace.md) covers all ten crates.

### Upgrading from 0.1

Review the [TLS provider and trust roots](https://github.com/yhibo/arca-rs/blob/v0.2.0/docs/dependencies.md) and [encrypted key formats](https://github.com/yhibo/arca-rs/blob/v0.2.0/docs/security.md) before migrating. Recheck workflows that relied on the previous operation classifications.

### Terminal and PDF output

- Navigate the home screen three actions at a time, with a short interruptible introduction, keyboard focus transitions and optional progress feedback. Set `ARCA_MOTION=off` for a static terminal.
- Keep CUIT, CUIL, CDI and DNI identities separate in the address book. Save customer-specific terms and notes and reuse foreign customer details for new export drafts.
- Check a closed month of verifiable local sales with `vat-book sales`. Write the two import files to a new directory without uploading them.

- Search terminal actions with `Ctrl+K` or `/`, review local amounts and open repeat or print actions directly from the voucher list. The CLI guide now includes a recorded simulation and keyboard walkthrough.
- Print itemized A4 invoices and thermal receipts with `arca_rs_pdf::invoice`. Use `arca invoice sample --output sample.pdf` to try ARCA’s public QR example offline. Unsubmitted drafts never receive authorization codes or a QR.

- Highlight the issuer, sections and approved amount on A4. Use `Print::emphasize_lines` to mark headings by line index while preserving the thermal layout.
- Store print preferences per issuer profile, keep each voucher’s commercial details and export reviewed drafts as JSON or a marked PDF. Separate contact aliases from printed names, search the address book and inspect confirmed customer history.
- Add profile-scoped offline reads and explicit refresh to voucher queries. Request a new exchange rate when repeating a foreign currency voucher in the assistant.

### SDK and authentication

- Make RustCrypto and rustls the default for signing and HTTPS. Use bundled trust roots and select an explicit client provider without changing global state. New features `aws-lc-rs` and `openssl` opt into native providers. OpenSSL takes precedence when both features are enabled. See [migration notes](docs/dependencies.md#choosing-a-cryptographic-provider) before changing the TLS or key-file configuration.
- Support encrypted PKCS#8 PEM keys with PBES2. Convert legacy encrypted RSA PEM files before upgrading. Preserve encrypted WSAA store compatibility and expose the validated leaf digest through `Credentials::certificate_sha256`.
- Add `Client::authenticate` for ticket acquisition without invoking a business operation.
- Add a standalone `arca` terminal workspace with a keyboard and line-oriented assistant, local simulation, explicit production profiles, reviewed submission, reconciliation and an optional homologation tutorial, a loopback sandbox and read-only MCP tools. The bilingual guide now includes a runnable example from draft to PDF.

### Invoicing, recovery and companion crates

- Bind approvals to the reviewed request, profile and environment. Add resumable sequential batch processing, PDF recovery, additional WSFE and WSFEX currency and export scenarios, a dated monotributo calculator, WSCDC manual checks and profile diagnostics. Distinguish a WSFE 602 no-data answer from missing permissions.
- Compare individual WSFE batch entries after a lost reply, rebuild a CAEA journal from original requests and evidence, check CAEA usage, validate special buyer and rental fields, and prepare linked tourism notes. Extend print profiles for special documents.
- Add scoped waybill and grain checks, tax filing and perception review, and reconciliation of both bond versions and surety insurance.
- Add CLI recovery guidance for every operation with potential side effects, retirement hints for historical VEP names and optional local WSCDC batch preparation via `checks`.
- Add a bilingual Cargo feature selector and deep links to operation-specific evidence, with local browser checks before deploying the guide.
- Keep the root package and existing default service features. Add optional `documents` conversion from both approval and recovery of a Factura C.
- Add explicit original-currency CAE and CAEA checks while keeping the default in pesos. Add offline service and delegation plans, document templates and local reprint checks.
- Add optional recovery queries for transport, grain and settlement records, local C2005 checks, and scoped reconciliation for uncertain outcomes.
- Report ticket source and acquisition time in opt-in read telemetry. Extend the local diagnostics with explicit trust roots and certificate rollover checks.
- Add a separate SQLx PostgreSQL adapter with verified network transport, the shared WSAA migration and a dedicated Rust 1.94 compatibility check.
- Add separate workspace packages for QR payloads, print layouts, WSFE drafts and batches, optional MTXCA, export, tourism and MiPyME credit workflows, registry lookups, WSCDC checks and PostgreSQL ticket sharing. See [the workspace guide](docs/workspace.md).
- Add local tools for service selection, QR batches from JSON, URLs or a bounded local CSV profile, and certificate preflight. The bilingual site can search the operation matrix by method, effect and evidence.
- Add opt-in `resilience` for time-bounded SOAP reads, restricted backoff and per-attempt metadata. Writes are rejected before WSAA.
- Treat the WSRGIVA batch lookup as a potential write because it may notify the taxpayer. Treat ten WUTI detail methods as possible writes because they can consume pending items. The WSFECREDSCA accepted invoice query can also change invoice state. Limit automatic retries to reviewed WSFEv1 reads.
- No change to the historical live verification counts or default environment.

## 0.1.0

First release of the async Rust SDK for Argentina’s ARCA web services, formerly AFIP.

### What you can use

- Call 805 typed operations across 65 services. Electronic invoicing and taxpayer registries are enabled by default. Enable `agriculture`, `customs`, `tax` or `seti` as needed.
- Authenticate with WSAA using local signing credentials. Cloned clients share connections and cached tickets.
- Build and validate domestic Factura C requests, inspect business results and reconcile uncertain writes before trying again.
- Start with the public WSFE status example in homologación. Production requires both the `production` feature and an explicit environment selection.

### Requirements and verification

Use Rust 1.90 or later, Tokio, a C toolchain, OpenSSL development headers and `pkg-config`. See the [installation guide](README.md#get-started) or the [Spanish README](README.es.md).

Local tests cover all 805 implemented operations. The [verification snapshot](docs/verification.md) records 233 distinct operations that passed in homologación. No production calls or live fiscal writes were tested. Review [results by service](docs/services.md) and the [operation matrix](docs/coverage.md) before enabling a workflow.

The SDK is available under either [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). See [third-party sources and notices](docs/third-party.md).
