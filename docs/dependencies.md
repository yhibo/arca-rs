# Dependency and provider decisions

[Feature table](../README.md#choose-a-service) · [Security checks](../CONTRIBUTING.md#review-dependency-changes) · [Test evidence](verification.md)

Reviewed 2026-12-13 on macOS arm64 for arca-rs 0.1.0. Before distributing an application, review its resolved dependencies, runtime libraries, operating system and trust store. See [third-party sources and notices](third-party.md) for the distinction between the source package and a compiled application.

## Supported configurations

The [public switches](../Cargo.toml) are additive. The core includes WSAA and WSFEv1 even with defaults disabled. In the development workspace `seti` and `documents` add optional dependencies using Cargo’s `dep:` syntax. The optional `resilience` read policy uses the existing Tokio time driver without new dependencies. Compiling `production` exposes an explicit selection API. Homologación remains the default if another crate enables every feature.

Follow the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/naming.html#feature-names-are-free-of-placeholder-words-c-feature) and [Cargo feature unification rules](https://doc.rust-lang.org/cargo/reference/features.html#feature-unification). Use lowercase kebab-case for future compound names. [Quinn](https://docs.rs/crate/quinn/0.11.12/features) names transport and provider combinations. [Sequoia](https://docs.rs/crate/sequoia-openpgp/2.6.0/features) distinguishes cryptographic implementations. This library currently has one implementation per role. Adding another would require independent transport and signing selection, deterministic behavior when both compile, and interoperability tests.

| Role | Choice and trade-off |
|---|---|
| HTTPS | [reqwest](https://docs.rs/reqwest/0.13.5/reqwest/struct.ClientBuilder.html#method.tls_backend_native) with native TLS, HTTP/1 and no ALPN. Both clients select the backend explicitly and disable redirects, automatic retries, proxies and response decompression. This limits behavior changes when a consuming application enables additional reqwest features. TLS and trust policy depend on the platform. |
| WSAA signing | OpenSSL produces attached CMS and handles encrypted keys. Switching HTTPS to Rustls would leave this native dependency in place. The SDK never installs a process-wide provider. |
| Sensitive buffers | [Bytes::from_owner](https://docs.rs/bytes/latest/bytes/struct.Bytes.html#method.from_owner) lets the HTTP stack share a [zeroizing buffer](https://docs.rs/zeroize/latest/zeroize/) until the last reference drops. The locked graph already includes bytes through reqwest and Tokio. The direct dependency enables this ownership transfer without adding a package or feature. |
| Parsing | roxmltree borrows XML text and supplies the positions required by MTOM. JSON numbers and raw documents use serde_json with explicit features. Enforce byte and node limits before trusting response contents. |
| Time | The existing time crate covers date arithmetic, fixed offsets and ticket timestamps. Jiff would be worth reconsidering for named time zones. In isolated manifests Jiff with only std and the current time configuration each resolved 12 external packages. |
| Tests | proptest with std retains the current strategies and shrinking. The suite has no dependency on subprocess isolation or bit sets. |

### Using reqwest in the same application

If another part of your application uses the same version of reqwest as arca-rs, Cargo combines the enabled features. Even a minimal arca-rs build enables `native-tls-no-alpn`. With reqwest 0.13.5, enabling both Rustls and native TLS can change the default for a client that leaves the choice implicit. The SDK explicitly selects native TLS for its own clients.

If your application requires Rustls, enable the appropriate [reqwest TLS feature](https://docs.rs/reqwest/0.13.5/reqwest/tls/index.html) and call [`tls_backend_rustls()`](https://docs.rs/reqwest/0.13.5/reqwest/struct.ClientBuilder.html#method.tls_backend_rustls) on each of your own client builders. Check the combined feature graph with `cargo tree -e features -i reqwest` and test those clients alongside the SDK. Leave your application's existing provider configuration in place when using `rustls-no-provider`.

### Why this signer

[RUSTSEC-2023-0071](https://rustsec.org/advisories/RUSTSEC-2023-0071.html) covers RSA timing leakage. The advisory lists 0.10.0 as the first patched release. The [RustCrypto CMS 0.2.3 builder](https://docs.rs/crate/cms/0.2.3/features) enables a dependency on `rsa ^0.9.6`, which excludes that fix. Neither crate appears in any target or feature of the audited resolution. [Policy](../deny.toml) blocks affected RSA versions independently of the general RustSec gate. Reassess the builder when upstream changes its requirements.

## Native patch verification

Verify the actual linked library separately from the Rust wrapper. Consult the [OpenSSL advisories](https://openssl-library.org/news/vulnerabilities/) and the distribution's security records for backports. For example, the [December 1 bulletin](https://openssl-library.org/news/secadv/20261201.txt) required replacing unpatched upstream 4.1.0 or 3.5.9 with fixed builds. The local verification run used 3.5.10 LTS. Check for newer fixes before building.

For a private prefix with patched static libraries, run the following after setting `OPENSSL_DIR` to its absolute path.

```sh
export OPENSSL_DIR="${OPENSSL_DIR:?select a patched OpenSSL prefix}"
export OPENSSL_STATIC=1
export PATH="$OPENSSL_DIR/bin:$PATH"
openssl version
cargo test --locked --workspace --all-features
```

Check openssl-sys build output for the expected search path, version and static link directives. A CLI version alone cannot identify the library inside an application. Rebuild and redeploy statically linked applications after a patch. Verify dynamically linked libraries again in the deployment image. On macOS and Windows also check the operating system TLS implementation. Keep certificate verification enabled.

## Auditable costs and exceptions

The [0.1.0 lockfile](https://github.com/yhibo/arca-rs/blob/v0.1.0/Cargo.lock) covered 135 external packages across run, build, development and platform-specific edges. Consolidating base64 and disabling unused proptest defaults removed 18 entries. Other HTTP dependencies still enable base64's default features, including `simd-unsafe`. The SDK uses the general-purpose engine. The crate forbids unsafe Rust in its own code. Native code, build scripts, procedural macros and dependencies have separate trust boundaries.

### Workspace changes

The optional document conversion links a pure value and QR crate. The root never depends on rendering, databases or the CLI. `pdf-writer` writes PDF objects and escapes text without an HTML engine. `qrcode` runs without its default image and export features. [The four-module border](https://www.qrcode.com/en/howto/code.html) is included in the shared monochrome image. Each PDF uses the standard Courier fonts. No external resources are fetched.

The PostgreSQL adapter uses `tokio-postgres` and `deadpool-postgres` to let the caller supply a TLS-configured pool. The adapter uses a new transaction for each authorized operation. The protocol depends on a digest implementation for database authentication, independently of the SDK's WSAA provider. Only install a database adapter in an application that uses that store.

One cross-target duplication is intentional. On WASI, `mio` requires Preview 1 bindings and `tokio-postgres → whoami → wasite` requires Preview 2. These APIs have incompatible major lines. Both appear when reviewing every platform, neither was present in the native macOS build. The [policy](../deny.toml) exempts only the exact Preview 2 version 0.14.7 from duplicate checks. Review this entry on every dependency update and remove it when either path changes. All RustSec and license checks still apply to both. There are no advisory exceptions.

The [workflow](../.github/workflows/dependencies.yml) audits locked and fresh resolutions. Matching graphs share results. It checks vulnerability, maintenance, unsoundness, yank, license, source and duplicate findings and rejects unused direct dependencies. The [contributor guide](../CONTRIBUTING.md) describes reproduction and remediation. A successful run only covers known issues and the checked resolution.

### SQLx integration

The optional `arca-rs-sqlx` package uses [SQLx 0.9.1](https://docs.rs/sqlx/0.9.1/sqlx/) on Rust 1.94+. Disabling SQLx defaults avoids macros and unrelated drivers. Applications select their TLS provider. The shared migration and identity mapping come from `arca-rs-postgres` without its default `deadpool` feature. CI checks each adapter separately, including its resolved normal dependencies. The Zlib license exception is limited to foldhash 0.2.0 via hashlink. The two narrowly pinned duplicate-version exceptions for base64 and hashbrown should be removed when the SQLx dependency graph converges.

### Additional tools evaluated

- Cargo-vet could add independent source audits. Introduce it with reviewed trust roots and a plan to audit missing coverage. No blanket exemptions or audit attestations are included.
- Cargo-geiger counts unsafe constructs. Its counts cannot establish reachability, FFI safety or correctness. Native linkage and critical call sites need separate review.
- Cargo-outdated reports available releases. Fresh compatible resolution and Dependabot already check update opportunities. Major changes need manual review.
- Cargo-semver-checks can compare future changes against the public API of 0.1.0 once that release is available.

These four tools were evaluated for fit and were not run as verification gates.
