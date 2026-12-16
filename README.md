<p align="center">
  <img src="docs/assets/banner.svg" alt="arca-rs" width="100%">
</p>

<h1 align="center">arca-rs · Rust SDK for ARCA (formerly AFIP)</h1>

<p align="center">
  <a href="https://github.com/yhibo/arca-rs/actions/workflows/ci.yml"><img src="https://github.com/yhibo/arca-rs/actions/workflows/ci.yml/badge.svg?branch=main" alt="Rust checks"></a>
  <a href="https://github.com/yhibo/arca-rs/actions/workflows/dependencies.yml"><img src="https://github.com/yhibo/arca-rs/actions/workflows/dependencies.yml/badge.svg?branch=main" alt="Dependency security"></a>
  <a href="CONTRIBUTING.md#prepare-a-checkout"><img src="docs/assets/badges/rust.svg" alt="Rust 1.90 or newer"></a>
  <br>
  <a href="https://crates.io/crates/arca-rs"><img src="https://img.shields.io/crates/v/arca-rs?labelColor=243955&amp;color=995010" alt="Latest version on crates.io"></a>
  <a href="https://crates.io/crates/arca-rs"><img src="https://img.shields.io/crates/d/arca-rs?label=downloads&amp;labelColor=243955&amp;color=06658a" alt="Total downloads on crates.io"></a>
  <a href="https://docs.rs/arca-rs/"><img src="https://img.shields.io/docsrs/arca-rs?label=docs.rs&amp;labelColor=243955" alt="API documentation build on docs.rs"></a>
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2Fyhibo%2Farca-rs%2Fmain%2FCargo.toml&amp;query=%24.package.license&amp;label=license&amp;labelColor=243955&amp;color=06658a" alt="MIT OR Apache-2.0"></a>
</p>

<div align="center">

English | [Español](README.es.md) &nbsp; · &nbsp; <a href="https://arca.yhibo.dev/en/">Service explorer</a> · [API reference](https://docs.rs/arca-rs/latest/arca_rs/) · [CLI](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/README.md) · [Operations](docs/coverage.md) · [Certificates](docs/security.md) · [Verification](docs/verification.md) · [Sources](docs/sources.md)

</div>

**arca-rs** is an independent async SDK for Argentina’s ARCA web services. Use it for [WSAA authentication](https://docs.rs/arca-rs/latest/arca_rs/auth/index.html), [electronic invoicing with WSFEv1](https://docs.rs/arca-rs/latest/arca_rs/services/wsfev1/index.html) and [taxpayer lookups by CUIT in Padrón A4](https://docs.rs/arca-rs/latest/arca_rs/services/ws_sr_padron_a4/struct.GetPersona.html). It also covers agriculture, customs, taxes and payments.

The client defaults to ARCA’s test environment (homologación). Local tests cover **805 typed operations across 65 services**. Of these, [233 passed live checks in homologación](docs/services.md). Tests simulated all operations that could change tax records. See the [0.1.0 release notes](CHANGELOG.md).

## Get started

Use Rust **1.90** or newer, Cargo and the platform linker. Choose the build that matches your project.

| Build | What you get | Requirements |
|---|---|---|
| Development checkout | SDK, interactive CLI and workspace packages | The SDK and CLI default to RustCrypto with rustls. They need no C compiler or OpenSSL. |
| Published SDK **0.1.0** | Rust library from crates.io | Native TLS and OpenSSL. See the [build prerequisites](CONTRIBUTING.md#prepare-a-checkout) and [native patch checks](docs/dependencies.md#native-patch-verification). |

### Try a local invoice without credentials

From a fresh checkout, install the CLI and calculate a class C invoice using the sample customer and template. After installation, the demo runs entirely on your machine.

```sh
git clone https://github.com/yhibo/arca-rs.git
cd arca-rs
cargo install --locked --path tools/arca-rs-cli
arca --version
arca init --demo
arca invoice new --template Muestra --customer "Cliente de prueba"
```

The total should be **100.00 PES**, with `state` set to `draft` and `submitted` set to `false`. The demo selects the local `Taller Demo` profile. The draft leaves its number available. Use the `arca` CLI to automate tasks. Run `arca ui` to open its interactive terminal interface (TUI) in Spanish. Press `F` to start an invoice and `P` during review to save a PDF. The [CLI guide](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/README.md) walks through saving a simulation, printing a draft PDF and testing your app against the local HTTP server. Demo vouchers have no fiscal validity.

To preview the result on paper, run `arca fc --template Muestra --customer "Cliente de prueba" --preview-pdf vista.pdf` in a private directory. This saves a local draft without registering the sale. In the assistant, press `G` then `P` to configure the active profile’s print settings. Press `H` in the address book for customer history.

[![arca dashboard showing a demo profile and simulated sales](https://arca.yhibo.dev/assets/cli/dashboard.png)](https://arca.yhibo.dev/assets/cli/walkthrough.mp4)

[From sale to PDF in 37 seconds](https://arca.yhibo.dev/assets/cli/walkthrough.mp4) · [Video draft](https://arca.yhibo.dev/assets/cli/borrador.pdf) · Sample invoice A · [A4](https://arca.yhibo.dev/assets/examples/sample-a4.pdf) · [80 mm](https://arca.yhibo.dev/assets/examples/sample-80.pdf) · [58 mm](https://arca.yhibo.dev/assets/examples/sample-58.pdf)

Press `Ctrl+K` or `/` on the home screen to search actions. To test a printer with ARCA’s public example QR, run `arca invoice sample --output sample.pdf`. It works offline without a profile. The sample has no fiscal validity.

### Add the SDK to your application

Install [arca-rs from crates.io](https://crates.io/crates/arca-rs) in your Cargo project. Use `arca-rs` in Cargo and `arca_rs` in Rust imports. The examples use Tokio.

```sh
cargo add arca-rs
cargo add tokio --features macros,rt-multi-thread
```

Alternatively, add the dependencies directly to `Cargo.toml`.

```toml
[dependencies]
arca-rs = "0.1.0"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

### Run the examples from source

From the repository root, run `cargo test --locked` to test the default SDK without credentials. To use the checkout in your application, see [local integration](docs/workspace.md).

**TLS and WSAA signing in development** share one build-time choice. Keep RustCrypto with rustls by default, or add `--features aws-lc-rs` or `--features openssl` to the build or CLI installation command. Both options add native dependencies. If Cargo enables both, OpenSSL takes precedence. Inspect `arca_rs::crypto_backend()` or `arca --version` to confirm the choice. The published 0.1.0 release predates these options.

Review the [provider configurations](docs/dependencies.md#choosing-a-cryptographic-provider) and [trust roots](docs/dependencies.md#using-reqwest-in-the-same-application) before switching. The checkout uses bundled roots, so a private root installed only in the operating system will not establish trust.

### Check WSFE without credentials

Run `cargo run --example status` from the repository, or copy the [example](examples/status.rs) into your application's `src/main.rs` and run `cargo run`. This contacts the public homologación endpoint. A true result means all three WSFE components reported OK at the time of the check.

```rust
use arca_rs::{Client, Environment, services::wsfev1::FeDummy};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::builder().build()?;
    assert_eq!(client.environment(), Environment::Homologation);
    let reply = client.execute(&FeDummy {}).await?;
    let status = reply.fe_dummy_result.ok_or("missing WSFE status")?;
    let ready = [status.app_server, status.db_server, status.auth_server]
        .iter()
        .all(|v| v.as_deref() == Some("OK"));
    println!("WSFE homologación ready = {ready}");
    Ok(())
}
```

### Authenticate with WSAA and read the WSFE currency catalog

1. In WSASS, obtain a homologación certificate and associate the represented CUIT with the `wsfe` service. Follow the [enrollment guide](docs/security.md) before making a request.
2. Keep `cert.pem`, `key.pem` and `represented.txt` in a private directory outside the checkout. The text file holds the represented CUIT as 11 digits. For these examples the key must be unencrypted. Restrict the directory to mode 700 and each file to 600 on Unix.
3. Set `ARCA_HOMO_DIR` to the absolute directory path. Run `cargo run --example currencies` from the repository. The [example](examples/currencies.rs) checks for WSFE errors and prints only the number of currencies.

In an application, load the PEM buffers from your own secret store. The client validates the key pair locally and requests a ticket on the first authenticated call.

```rust
use arca_rs::{Client, Credentials, Cuit, Environment};

fn sandbox(
    represented: Cuit,
    cert: &[u8],
    key: &[u8],
) -> Result<Client, arca_rs::Error> {
    let credentials = Credentials::from_pem(Environment::Homologation, cert, key)?;
    Client::builder().identity(represented, credentials).build()
}
```

Use `Credentials::from_encrypted_pem` for a passphrase-protected key. Keep keys, raw replies, CAEs and tickets out of logs.

Share a client by cloning it within one environment, represented CUIT and identity. Clones reuse connections and coordinate ticket renewal per service. For multiple processes, use `ClientBuilder::shared_tickets` with a `TicketStore` and a dedicated encryption key. See [shared tickets and recovery](docs/replicas.md).

## Workspace packages

**In development.** The following packages and the `documents` and `resilience` features are available from source. The published 0.1.0 release installed with `cargo add arca-rs` predates these changes. Read the [local integration guide](docs/workspace.md).

Choose the right package for your application. <a href="https://arca.yhibo.dev/en/#setup">Build a Cargo.toml</a> for the published SDK or <a href="https://arca.yhibo.dev/en/#operations/wsfev1/FECAESolicitar">explore invoice recovery</a> before integrating the workspace.

| Package | Use |
|---|---|
| [`arca-rs-invoicing`](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-invoicing/README.md) | A/B/C drafts, buyers, notes, batches, CAEA and reconciliation by voucher number. Enable `specialized` for MTXCA, E, T and MiPyME credit. |
| [`arca-rs-registry`](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-registry/README.md) | Document and registry lookup, partial responses and evidence-based VAT inference. |
| [`arca-rs-checks`](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-checks/README.md) | WSCDC checks in pesos for CAE, CAEA and CAI. Optional original foreign amounts for CAE and CAEA, tested locally. |
| [`arca-rs-documents`](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-documents/README.md) | Offline authorization data and ARCA QR v1 encoding and decoding. |
| [`arca-rs-pdf`](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-pdf/README.md) | A4 PDFs and 58 or 80 mm receipts with labelled copies and total checks. |
| [`arca-rs-postgres`](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-postgres/README.md) | Encrypted WSAA tickets shared across replicas with grants and conditional writes. |
| [`arca-rs-sqlx`](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-sqlx/README.md) | Share WSAA tickets using a SQLx `PgPool`. Requires Rust 1.94 or later. |
| [`arca-rs-workflows`](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-workflows/README.md) | Waybills, grain settlements, delivery notes, SIRE, filings and perceptions. Reconcile bonds and surety insurance. |
| [`arca-rs-cli`](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/README.md) | Production and test profiles, interactive invoicing, PDF, HTTP sandbox, read-only MCP and recovery. Local WSCDC batch validation with `checks` enabled by default. |

```sh
cargo run --locked -p arca-rs-cli -- guide
cargo run --locked -p arca-rs-cli -- manifest wsfev1 ws_sr_padron_a13
cargo run --locked -p arca-rs-cli -- preflight homologation wsfev1 FECAESolicitar
cargo run --locked --quiet -p arca-rs-pdf --example receipt -- 80 > sample.pdf
```

The development CLI supports production through an explicit profile. `arca guide` walks through direct setup or a transition from homologation. See the [issuance guide](tools/arca-rs-cli/docs/invoices.md) for review and recovery of uncertain outcomes. The published SDK retains its defaults.

### Sector guides

[Agriculture](docs/agriculture.md) · [Customs](docs/customs.md) · [Tax and SETI](docs/tax.md)

Each guide links synthetic examples to the ARCA contract and lists outstanding permissions to verify.

## Choose a service

Use [verification by service](docs/services.md) to see which operations have passed local tests and which have a recorded reply from ARCA. We attempted a call to each of the 65 implemented services in homologación. At least one reply passed its checks for 63 services. For most services we only queried status.

Start with the [source register](docs/sources.md) for each service’s feature, manual, WSAA identifier and endpoint availability. For SOAP, find the request type in the [operation matrix](docs/coverage.md), check its fields in the [service modules](https://docs.rs/arca-rs/latest/arca_rs/services/index.html) and pass it to `client.execute(&request).await`. SETI has its own REST client. To browse offline, run `cargo doc --all-features --no-deps --open` from the repository.

| Cargo feature | Included interfaces | Default |
|---|---|---|
| Always available | WSAA, WSFEv1 and the [Factura C workflow](https://docs.rs/arca-rs/latest/arca_rs/invoice/struct.InvoiceC.html) | Yes |
| `invoicing` | [Export invoices (WSFEXv1)](https://docs.rs/arca-rs/latest/arca_rs/services/wsfexv1/index.html), tourism, credit invoices, bonds and [itemized invoices (WSMTXCA)](https://docs.rs/arca-rs/latest/arca_rs/services/wsmtxca/index.html) | Yes |
| `registry` | Taxpayer records and [proof of registration](https://docs.rs/arca-rs/latest/arca_rs/services/ws_sr_constancia_inscripcion/index.html) | Yes |
| `agriculture` | Grain, livestock, [electronic waybills (WSCPE)](https://docs.rs/arca-rs/latest/arca_rs/services/wscpe/index.html) and delivery records | No |
| `customs` | [Customs declarations (MOA)](https://docs.rs/arca-rs/latest/arca_rs/services/wconsdeclaracion/index.html), shipment notices and manifests | No |
| `tax` | [Withholding certificates (SIRE)](https://docs.rs/arca-rs/latest/arca_rs/services/sire/index.html), communications, social security and agency services | No |
| `seti` | [VEP creation and queries](https://docs.rs/arca-rs/latest/arca_rs/seti/struct.Client.html) with an external WSAUTH JWT, public status without credentials | No |
| `resilience` | Deadlines and events for SOAP reads. Only reviewed WSFEv1 reads allow automatic retries | No |
| `documents` | QR data for an approved or reconciled Factura C, from the workspace | No |
| `aws-lc-rs` | AWS-LC for TLS and WSAA signing in the development checkout | No |
| `openssl` | OpenSSL for TLS and WSAA signing in the development checkout. Takes precedence over AWS-LC | No |
| `production` | Allows explicit production selection | No |

Set `default-features = false` for WSAA and WSFEv1 alone. Add individual features as needed.

### Configure the client

**SOAP limits** · The builder defaults to a 5-second connection timeout, a 30-second exchange deadline and an 8 MiB reply limit. Adjust these with `timeouts` and `response_limit`.

**Authentication** · For bindings with no confirmed WSAA name, set `ticket_service` before authentication. This applies to 2 bindings in homologación and 19 in production. Disabled endpoints remain unavailable. See [dependency and provider choices](docs/dependencies.md).

**Production** · Enable the `production` feature and call `Client::builder().production()`. Use a separate certificate tagged `Environment::Production`. With SETI, select that environment explicitly and supply its own JWT. There is no fallback between environments.

## Check a service before integration

Each of the **805 implemented operations** has local test evidence. For the 797 SOAP business and status methods, the SDK sends a typed request through a local HTTP server and processes a success, a SOAP fault and an unrelated reply. The 7 SETI routes have JSON tests. WSAA has dedicated signing, login and renewal tests. These exchanges use synthetic data.

| What you need | Example of a case covered locally |
|---|---|
| Registry | A batch with a successful record, an explicit null and an individual rejection |
| Agriculture | 40 grain settlements retain their order. A cancellation reply can return fields out of order |
| Customs | Export refund amounts keep their decimal precision. Missing and null dates remain distinct |
| Tax | A withholding certificate keeps leading zeroes. An incomplete debt reply fails validation |
| SETI | `Order::matches_obligations` checks exact totals and `Batch::references` helps reconcile partial results |
| Invoicing | After a lost response, query the exact document and check its buyer before accepting a match |

SETI exposes all 83 properties across the 12 published object schemas. Use `Receipt::has_required_fields()` to detect incomplete receipts and `response.order_descriptions()` to read optional labels. Check the amount, currency and cancellation status separately. Never log the original document.

## Handle an invoice safely

The [Factura C workflow](src/invoice.rs) covers one domestic sale of goods in pesos to a final consumer with a DNI, CUIT, CUIL or CDI. Use `InvoiceC::products_for` with a validated `Buyer`. Only homologación accepts `Buyer::unidentified()` (99/0) in this workflow. The development build adds `Buyer::unidentified_for` with the `production` feature for one date and total. Your application must verify when identification is required. Use `Pesos::from_centavos` for the total and `YYYYMMDD` for the issue date. For other regimes, use the [WSFEv1 contract](src/services/wsfev1.rs) and apply the relevant business rules.

1. Serialize number allocation by environment, issuer, point of sale and invoice type. The last authorized number query reserves nothing. Persist the intended invoice before sending.
2. For DNI, you can also use `InvoiceC::products`. Then call `authorize` once. Record an approval and its CAE securely. Inspect notices on both approval and rejection.
3. On `Error::Uncertain`, cancellation or a crash, keep the attempt pending. Call `reconcile` using the same identity and original details. Only `Reconciliation::Confirmed` establishes a match. Investigate a conflict. An unresolved or failed lookup never authorizes a retry.

The single-attempt guard belongs to the invoice instance. Coordinate across workers and restarts in your application. The client does not retry automatically.

### Interpret other results

| Observation | What to do |
|---|---|
| `Ok(response)` | Inspect business errors, events, warnings and individual results. Batches can partially succeed. |
| Configuration or authentication error | Check the environment, certificate dates, clock and association. Honor any login cooldown. |
| Fault, timeout or invalid reply | Check the operation’s effects. Retry only a known safe read with bounded backoff. Reconcile writes first. |
| SETI receipt | Match owner, transaction, amount and currency. Check the cancellation date before treating a payment as settled. |

## Scope and verification

| Scope | Result |
|---|---|
| Operation tests | [805 of 805 implemented operations](docs/services.md) have a passing local test. All 234 potential writes under the [updated VAT, credit and customs classification](docs/coverage.md) were simulated. |
| Local tests | The [0.1.0 snapshot](docs/verification.md#quality-gates) records 917 passing tests. It predates the new workspace packages. |
| Homologación | **233 distinct operations passed**. These include 63 public probes, WSAA login, 11 WSFE queries, [156 more catalogs](docs/verification.md#expanded-catalog-results) across agriculture, tax and invoicing, and [2 registry checks](docs/verification.md#registry-checks) using A100 and A4. In [14 status replies](docs/services.md#component-reports), at least one component returned a value other than OK. |
| Outstanding | 2 public probes failed. We could not validate 2 [issuer lists](docs/verification.md#issuer-configuration) or 6 additional catalogs. We count 34 private checks and [107 synthetic checks](docs/verification.md#synthetic-lookups) separately. There are 421 implemented operations without a recorded call in homologación. |
| Production | No live test submitted an invoice or called a production API. |

The SDK implements 805 of the 811 named operations in the [inventory](docs/coverage.md). Six lack bindings. Four belong to retired WSCREATEVEP and two have incomplete public contracts. Seven additional service entries lack a reliable method list. Private agreements and role restrictions can further limit access.

Generated bindings check structure, selected cardinalities and choices. `Decimal` and `FixedDecimal` preserve the original digits. `Option` and `Nillable` distinguish omitted values and explicit nulls where supported. Some identifiers, dates, codes and binary fields remain strings.

Validate service-specific rules, limits and eligibility separately. Outbound MTOM and WSAUTH token issuance are unavailable. Pre-1.0 types may change as ARCA updates contracts.

### Repeat the checks

Run these commands from the repository root. The full workspace requires Rust 1.94 for SQLx. The `--all-features` build also requires the [native toolchains](CONTRIBUTING.md#prepare-a-checkout). On Rust 1.90 through 1.93, add `--exclude arca-rs-sqlx` to both `--workspace` commands.

```sh
cargo test --workspace --all-features
cargo test --workspace --doc
cargo test --test homologation wsfe_status -- --ignored --exact
```

The first two commands run offline tests once dependencies are available. The third contacts homologación without credentials. See [verification](docs/verification.md) for independent checks, live prerequisites and outstanding gaps. Read [Contributing](CONTRIBUTING.md) before updating a contract or reporting an issue.

## License

Choose either the [MIT License](LICENSE-MIT) or the [Apache License 2.0](LICENSE-APACHE) for arca-rs. See [third-party sources and notices](docs/third-party.md).
