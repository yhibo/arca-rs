# Dependency and provider decisions

[Feature table](../README.md#choose-a-service) · [Security checks](../CONTRIBUTING.md#review-dependency-changes) · [Test evidence](verification.md)

Provider choices below describe the **development checkout**. The [published 0.1.0 manifest](https://github.com/yhibo/arca-rs/blob/v0.1.0/Cargo.toml) uses native TLS and OpenSSL. Before distributing an application, review its resolved dependencies, runtime libraries, operating system and trust store. See [third-party sources and notices](third-party.md) for the distinction between the source package and a compiled application.

## Supported configurations

The [public switches](../Cargo.toml) are additive. The core includes WSAA and WSFEv1 even with defaults disabled. In the development workspace `seti` and `documents` add optional dependencies using Cargo’s `dep:` syntax. The optional `resilience` read policy uses the existing Tokio time driver without new dependencies. Compiling `production` exposes an explicit selection API. Homologación remains the default if another crate enables every feature.

### Choosing a cryptographic provider

The same build-time choice controls the TLS provider and the RSA signature on WSAA requests. [Cargo combines features](https://doc.rust-lang.org/cargo/reference/features.html#feature-unification) requested by other crates. Inspect `arca_rs::crypto_backend()` at startup and the final application graph with `cargo tree -e features -i arca-rs`. There is no runtime fallback to a different provider.

| Features on arca-rs | Backend | Dependencies to review |
|---|---|---|
| Neither provider feature, including `default-features = false` | `rustcrypto` | [RustCrypto RSA](https://docs.rs/rsa/0.10.0/rsa/) and [rustls-pq-rustcrypto](https://docs.rs/rustls-pq-rustcrypto/0.1.11/rustls_pq_rustcrypto/). The SDK passes `Standby::OFF` explicitly so environment switches do not select algorithms. |
| `aws-lc-rs` only | `aws-lc-rs` | [AWS-LC signatures](https://docs.rs/aws-lc-rs/latest/aws_lc_rs/signature/) and [Rustls’s AWS-LC provider](https://docs.rs/rustls/latest/rustls/crypto/aws_lc_rs/). Review the native AWS-LC build and its toolchain. |
| `openssl`, including both features | `openssl` | [OpenSSL signatures](https://docs.rs/openssl/0.10.82/openssl/sign/) and [rustls-openssl](https://docs.rs/rustls-openssl/0.4.2/rustls_openssl/). Both native dependencies may compile when both features are enabled. |

All three configurations use the same [PEM checks](security.md#enroll-a-dedicated-identity), CMS encoding, SHA-256 fingerprints and AES-256-GCM protected records. Enabling a provider adds dependencies and does not replace every cryptographic operation in the application. Check each configuration separately, since `--all-features` selects OpenSSL.

```sh
cargo test --locked -p arca-rs --lib auth::
cargo test --locked -p arca-rs --lib --features aws-lc-rs auth::
cargo test --locked -p arca-rs --lib --features openssl auth::
cargo test --locked -p arca-rs --lib --features openssl,aws-lc-rs auth::
```

### Shared implementation

| Role | Choice and trade-off |
|---|---|
| HTTPS | [reqwest](https://docs.rs/reqwest/0.13.5/reqwest/tls/index.html) with `rustls-no-provider` and a client-specific Rustls configuration. Both clients use HTTP/1 and disable redirects, automatic retries, proxies and response decompression. |
| WSAA signing | [CMS SignedData](https://www.rfc-editor.org/rfc/rfc5652.html#section-5) includes the TRA and leaf certificate. The selected RSA provider signs the DER-encoded attributes with PKCS#1 v1.5 and SHA-256. |
| Sensitive buffers | [Bytes::from_owner](https://docs.rs/bytes/latest/bytes/struct.Bytes.html#method.from_owner) lets the HTTP stack share a [zeroizing buffer](https://docs.rs/zeroize/latest/zeroize/) until the last reference drops. The locked graph already includes bytes through reqwest and Tokio. The direct dependency enables this ownership transfer without adding a package or feature. |
| Parsing | roxmltree borrows XML text and supplies the positions required by MTOM. JSON numbers and raw documents use serde_json with explicit features. Enforce byte and node limits before trusting response contents. |
| Time | The existing time crate covers date arithmetic, fixed offsets and ticket timestamps. Jiff would be worth reconsidering for named time zones. In isolated manifests Jiff with only std and the current time configuration each resolved 12 external packages. |
| Tests | proptest with std retains the current strategies and shrinking. The suite has no dependency on subprocess isolation or bit sets. |

### Using reqwest in the same application

The SDK configures its own [Rustls provider](https://docs.rs/rustls/latest/rustls/crypto/struct.CryptoProvider.html) and the Mozilla trust anchors compiled into [webpki-roots](https://docs.rs/webpki-roots/latest/webpki_roots/). This does not install a process-wide provider or import the OS trust store. Update the roots, rebuild and redeploy to pick up changes. Test your deployment’s HTTPS routes after migrating from 0.1.0. A private root installed only on the host will not establish trust here. Keep certificate verification enabled.

Cargo can also unify reqwest’s features. Configure your application’s other HTTP clients independently and review `cargo tree -e features -i reqwest`. A client that uses `rustls-no-provider` needs a provider of its own.

### Why this signer

[RUSTSEC-2023-0071](https://rustsec.org/advisories/RUSTSEC-2023-0071.html) lists RSA 0.10.0 as the first patched release. [Policy](../deny.toml) blocks affected RSA versions. The SDK uses [CMS 0.3.0-rc.2](https://docs.rs/crate/cms/0.3.0-rc.2/features) for ASN.1 types without its optional builder. This release candidate shares the current X.509 and DER types. Review the exact pin when upstream changes and repeat the signature and record compatibility tests. Offline verification does not establish live WSAA acceptance.

## Native patch verification

Skip this section for an application with no native providers. For AWS-LC check the resolved `aws-lc-rs` and `aws-lc-sys` releases and [upstream security advisories](https://github.com/aws/aws-lc/security/advisories). Rebuild native components and redeploy after patching.

For OpenSSL, verify the actual linked library separately from the Rust wrapper. Consult the [OpenSSL advisories](https://openssl-library.org/news/vulnerabilities/) and the distribution's security records for backports. The 0.1.0 local verification run used 3.5.10 LTS. Check for newer fixes before building.

For a private prefix with patched static libraries, run the following after setting `OPENSSL_DIR` to its absolute path.

```sh
export OPENSSL_DIR="${OPENSSL_DIR:?select a patched OpenSSL prefix}"
export OPENSSL_STATIC=1
export PATH="$OPENSSL_DIR/bin:$PATH"
openssl version
cargo test --locked --workspace --all-features
```

Check openssl-sys build output for the expected search path, version and static link directives. A CLI version alone cannot identify the library inside an application. Rebuild and redeploy statically linked applications after a patch. Verify dynamically linked libraries again in the deployment image. Keep certificate verification enabled.

## Auditable costs and exceptions

The [0.1.0 lockfile](https://github.com/yhibo/arca-rs/blob/v0.1.0/Cargo.lock) covered 135 external packages across run, build, development and platform-specific edges. Consolidating base64 and disabling unused proptest defaults removed 18 entries. Other HTTP dependencies still enable base64's default features, including `simd-unsafe`. The SDK uses the general-purpose engine. The crate forbids unsafe Rust in its own code. Native code, build scripts, procedural macros and dependencies have separate trust boundaries.

### Workspace changes

The optional document conversion links a pure value and QR crate. The root never depends on rendering, databases or the CLI. `pdf-writer` writes PDF objects and escapes text without an HTML engine. `qrcode` runs without its default image and export features. [The four-module border](https://www.qrcode.com/en/howto/code.html) is included in the shared monochrome image. The line printer uses Courier and adds Helvetica for A4. Structured invoices use standard Helvetica and Helvetica-Bold on all media. The `time` crate already used by the document crate checks calendar dates before printing, with default features disabled. No external resources are fetched.

The PostgreSQL adapter uses `tokio-postgres` and `deadpool-postgres` to let the caller supply a TLS-configured pool. The adapter uses a new transaction for each authorized operation. The protocol depends on a digest implementation for database authentication, independently of the SDK's WSAA provider. Only install a database adapter in an application that uses that store.

Several platform-specific build dependencies require different major versions. The x86-64 implementation of curve25519-dalek uses syn 2 through its derive macro while other macros use syn 3. On WASI, `mio` requires Preview 1 bindings and `tokio-postgres → whoami → wasite` requires Preview 2. These APIs have incompatible major lines. Both appear when reviewing every platform, neither was present in the native macOS build. The [policy](../deny.toml) pins the Preview 2 exception to 0.14.7 and the macro exception to syn 2.0.119. Review this entry on every dependency update and remove it when either path changes. All RustSec and license checks still apply to both. There are no advisory exceptions.

The Android dependency path through `rustls-platform-verifier` brings in `jni` 0.22.5, which requires `windows-link` 0.100. The Windows paths through `parking_lot_core` and `windows-sys` still require 0.2. The duplicate-version exception covers only `windows-link` 0.100.0. Remove it when these requirements converge.

The [workflow](../.github/workflows/dependencies.yml) audits locked and fresh resolutions. Matching graphs share results. It checks vulnerability, maintenance, unsoundness, yank, license, source and duplicate findings and rejects unused direct dependencies. The [contributor guide](../CONTRIBUTING.md) describes reproduction and remediation. A successful run only covers known issues and the checked resolution.

### SQLx integration

The optional `arca-rs-sqlx` package uses [SQLx 0.9.1](https://docs.rs/sqlx/0.9.1/sqlx/) on Rust 1.94+. Disabling SQLx defaults avoids macros and unrelated drivers. Applications select their TLS provider. The shared migration and identity mapping come from `arca-rs-postgres` without its default `deadpool` feature. CI checks each adapter separately, including its resolved normal dependencies. The Zlib license exception is limited to foldhash 0.2.0 via hashlink. The two narrowly pinned duplicate-version exceptions for base64 and hashbrown should be removed when the SQLx dependency graph converges.

### Additional tools evaluated

- Cargo-vet could add independent source audits. Introduce it with reviewed trust roots and a plan to audit missing coverage. No blanket exemptions or audit attestations are included.
- Cargo-geiger counts unsafe constructs. Its counts cannot establish reachability, FFI safety or correctness. Native linkage and critical call sites need separate review.
- Cargo-outdated reports available releases. Fresh compatible resolution and Dependabot already check update opportunities. Major changes need manual review.
- Cargo-semver-checks can compare future changes against the public API of 0.1.0 once that release is available.

These four tools were evaluated for fit and were not run as verification gates.
