# Contributing to arca-rs

The default test suite needs **no ARCA account, certificates, or network access to ARCA**. Tests generate temporary signing material in memory and use synthetic fixtures and loopback HTTP servers. Allow local socket binding when running in a sandbox.

## Prepare a checkout

Use stable Rust for development. The SDK and [CLI](https://github.com/yhibo/arca-rs/blob/main/tools/arca-rs-cli/README.md) require Rust 1.90.0 or newer, Cargo and the platform linker. Their default builds use RustCrypto with rustls for TLS and RustCrypto for WSAA signing. Neither a C compiler nor OpenSSL is required for these defaults. The optional SQLx package and full workspace builds require Rust 1.94.0 or newer.

### Pick a provider

The following switches apply to the SDK and CLI starting with 0.2.0. The [published SDK 0.1.0](https://github.com/yhibo/arca-rs/blob/v0.1.0/Cargo.toml) uses native TLS and OpenSSL and predates these switches and the CLI.

| Build | TLS provider and WSAA signer | Additional prerequisites |
|---|---|---|
| Default or `--no-default-features` | RustCrypto | None for the provider |
| `--features aws-lc-rs` | AWS-LC | Native C toolchain and the build tools for the target |
| `--features openssl` | OpenSSL | OpenSSL development headers, libraries and package discovery |
| Both or `--all-features` | OpenSSL takes precedence | Install both sets of native prerequisites |

For native builds on Debian or Ubuntu, start with `build-essential`, `cmake`, `libssl-dev` and `pkg-config`. On macOS, use the Xcode command line tools, `cmake`, `openssl@3` and `pkg-config`. The workflow below includes all-feature checks. If you only need the default SDK and CLI, start with the first two test commands below.

Cargo combines features across dependencies. Confirm the effective provider with `arca_rs::crypto_backend()` or `arca --version`. To exercise the providers separately, follow the [signing checks](docs/dependencies.md#choosing-a-cryptographic-provider). An all-feature pass alone exercises the OpenSSL choice. For TLS migration, review the [bundled trust roots](docs/dependencies.md#using-reqwest-in-the-same-application).

### Fetch and test

```sh
rustup toolchain install stable --profile minimal --component rustfmt,clippy
cargo +stable fetch --locked
cargo +stable test --frozen -p arca-rs
cargo +stable test --frozen -p arca-rs-cli
```

Run the commands from the repository root. The fetch step needs network access on a fresh machine. After fetching, `--frozen` keeps Cargo offline and preserves the checked-in lockfile. To try a local invoice, follow the [CLI demo](README.md#try-a-local-invoice-without-credentials).

For the full checks, install the native prerequisites and the two minimum toolchains used by CI.

```sh
rustup toolchain install 1.90.0 1.94.0 --profile minimal
cargo +stable fmt --all -- --check
cargo +stable check --frozen --workspace --all-targets
cargo +stable clippy --frozen --workspace --all-targets --all-features -- -D warnings
cargo +stable test --frozen --workspace
cargo +stable test --frozen -p arca-rs --no-default-features
cargo +stable test --frozen --workspace --all-features
cargo +stable test --frozen --workspace --doc
RUSTDOCFLAGS="-D warnings" cargo +stable doc --frozen --workspace --no-deps
RUSTDOCFLAGS="-D warnings" cargo +stable doc --frozen --workspace --all-features --no-deps
cargo +1.90.0 check --frozen --workspace --exclude arca-rs-sqlx --all-targets --all-features
cargo +1.94.0 check --frozen -p arca-rs-sqlx --all-targets
```

[CI](.github/workflows/ci.yml) also tests individual service features in isolation. To reproduce one of these builds, substitute the feature you changed for `seti`.

```sh
cargo +stable test --frozen -p arca-rs --no-default-features --features seti
```

## Change a service

1. Record the public contract URL, version and access date. Check the operation's namespace, field order, authorization service, environment URLs and possible side effects. Keep unknown routes disabled.
2. Update the binding and add a synthetic request and response pair. For generated SOAP bindings, keep the generator and pinned contract inputs in the separate verification workspace. Review the resulting Rust changes, `tests/fixtures` and `src/contract_cases.rs` together. Running the Rust suite needs only this checkout.
3. Exercise failure paths. Include malformed replies and business rejections. For a write, simulate a lost response and show how to reconcile it without automatic resubmission. Include regression tests for monetary precision or credential redaction when affected.
4. Update the [operation inventory](docs/coverage.md). Keep schema checks, offline behavior and observed homologación results separate. A successful status probe only establishes the result of that probe.
5. Document public API changes in rustdoc. Keep user-facing examples and instructions synchronized in the English and Argentine Spanish READMEs.

The [dispatch table](tests/fixtures/dispatch.tsv) pins each SOAP operation’s type, envelope version, access, effect and action. The final column uses a dash for an empty action. The [additional XML cases](tests/fixtures/alternatives.tsv) use a dash for an unchanged request or response. Both files are tab-separated. Review changes against the published WSDL and the manual before replacing fixtures. A generated request and response should each round-trip through independent XML examples. A changed action, effect or new case also requires an update to the [operation matrix](docs/coverage.md) and [service results](docs/services.md).

## Review dependency changes

The [dependency workflow](.github/workflows/dependencies.yml) runs on pushes, pull requests, a weekly schedule and manual dispatch. [Dependabot](.github/dependabot.yml) proposes Cargo and GitHub Actions updates for review. Both require a hosted repository with the respective features enabled. The checks need the public package index and RustSec database. No ARCA credentials are involved.

```sh
cargo +stable install --locked --version 0.23.0 cargo-audit
cargo +stable install --locked --version 0.22.3 cargo-deny
cargo +stable install --locked --version 0.10.1 cargo-machete
cargo +stable fetch --locked
cargo +stable tree --frozen --workspace --all-features --target all --duplicates
cargo +stable audit -D warnings
cargo +stable deny --workspace --locked check -D warnings
cargo +stable machete --skip-target-dir
```

Use a disposable checkout for the next step. Run `cargo +stable generate-lockfile` to resolve the newest compatible graph. Compare it against the committed lockfile. Repeat the checks on any changed graph, including the Rust 1.90.0 compatibility check and the all-feature and minimal tests above. CI also runs those tests on the weekly snapshot when the graph matches.

- [RustSec](https://rustsec.org/advisories/) and the [project policy](deny.toml) govern advisory checks. Review vulnerabilities, unsoundness reports, unmaintained crates, notices and yanks separately. Keep failures visible. Use `cargo tree --locked --all-features --target all -e features -i NAME@VERSION` to trace the responsible features and paths. Upgrade, replace or remove the dependency and rerun the checks and affected tests. Record the advisory identifier, applicability, mitigation, deadline and remediation plan for unresolved findings. Do not release with an applicable vulnerability.
- Only crates.io is allowed for third-party packages. Review maintainers, provenance, release history, unsafe code, build scripts, native links, minimum Rust version and transitive cost. Prefer the smallest feature set consistent with safe, correct behavior. Review the impact on binary size and build time for changes to the HTTP, TLS or signing stack.
- The license check covers the SDK and all dependencies, including development packages. It accepts expressions satisfiable with MIT, Apache-2.0 and Unicode-3.0. CI verifies that every dependency has a crates.io source. Review the [third-party notices and native-library terms](docs/third-party.md) separately before distribution.
- CI rejects duplicate versions across all targets and features, including development dependencies, except for the [two WASI binding generations](docs/dependencies.md#workspace-changes). Keep this check enabled when updating the lockfile. Verify reports from cargo-machete against generated bindings and feature-gated uses before removing a dependency.
- For native providers, check the [resolved and linked versions](docs/dependencies.md#native-patch-verification), distribution patch level and upstream advisories. CI refreshes Ubuntu OpenSSL packages for native builds. Review the deployed artifacts separately. For every provider, update bundled trust roots and rebuild the application when those roots change.

## Review coverage

```sh
rustup component add llvm-tools-preview --toolchain stable
cargo +stable install --locked --version 0.9.4 cargo-llvm-cov
CARGO_NET_OFFLINE=true cargo +stable llvm-cov --locked -p arca-rs --lib --all-features --html
```

Open `target/llvm-cov/html/index.html` to inspect uncovered paths. Prioritize ticket expiry, cancellation, response validation and ambiguous writes. The CI coverage job measures the root library separately from the workspace adapters and prints a summary. The quality job runs the full suite with integration tests and doctests. When updating the badges, record the report totals and rerun the complete suite to obtain the test count. For changes to invoice XML handling, compare the offline microbenchmark on the same machine before and after the change.

```sh
cargo +stable test --frozen --release --no-default-features --lib workloads:: -- --ignored --nocapture
```

## Keep live checks separate

The following optional check contacts only the public WSFE status operation in homologación. It uses no credentials. Use an exact test filter because other ignored tests include authenticated probes.

```sh
cargo +stable test --locked --test homologation wsfe_status -- --ignored --exact
```

Keep all live checks local, read-only and restricted to homologación. Never fall back to production. Building with `--all-features` compiles production support without selecting it. Keep credentials and account records outside the checkout, separated by environment. Never include them in CI, logs, fixtures, screenshots, issues or commits. Keep raw captures and comparison tools in the external verification workspace.

## Maintain the READMEs

The [logo](docs/assets/logo.svg), [banner](docs/assets/banner.svg) and [local badges](docs/assets/badges/) render offline. Keep the visible labels and alt text in both languages in sync with [Cargo.toml](Cargo.toml) and the [local verification results](docs/verification.md#quality-gates). Check the layout at phone width and on light and dark backgrounds.

The two GitHub Actions badges show the status of [Rust SDK](https://github.com/yhibo/arca-rs/actions/workflows/ci.yml) and [Dependency security](https://github.com/yhibo/arca-rs/actions/workflows/dependencies.yml) on `main`. The registry, download and documentation badges reflect the public services once a version is available. Check both translations and the [release checklist](docs/releasing.md) before tagging.

## Licensing

The SDK is available under either the [MIT License](LICENSE-MIT) or the [Apache License, Version 2.0](LICENSE-APACHE), at the user’s option. Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this project, as defined in the Apache License, Version 2.0, will be dual licensed under those terms without additional conditions.

## Git workflow and commits

`arca-rs` follows **Trunk-Based Development**:

- Keep `main` always green and releasable.
- Develop on short-lived branches (`feat/...`, `fix/...`, `docs/...`, `chore/...`) and merge via pull request.
- Use [Conventional Commits](https://www.conventionalcommits.org/) for PR titles and commits (`feat:`, `fix:`, `perf:`, `security:`, `docs:`, `refactor:`, `test:`, `build:`, `ci:`, `chore:`). PR titles are validated automatically by [PR & workflow checks](.github/workflows/pr-checks.yml).
- Sign all commits and release tags cryptographically. Do not add AI co-author trailers (`Co-Authored-By`).
- Cut releases from `main` with [`scripts/release.py`](scripts/release.py) and follow the [release guide](docs/releasing.md).

## Submit a change

Keep each commit focused. Check `git diff --cached` for unrelated files and sensitive content. Describe the behavior, applicable contract, commands run and remaining verification gaps in the pull request. Report security concerns privately to the maintainers with a synthetic reproduction.

## Working with the workspace

The root remains the default package. Run `cargo test -p arca-rs` for a consumer using defaults and `cargo test -p arca-rs --no-default-features` for WSAA and WSFEv1. A full workspace build can unify features requested by different members. Run `python3 .github/scripts/check_features.py` after fetching the locked graph. Only the root package selects the production environment, explicitly at runtime and gated by its Cargo feature. Workspace tests use anonymous local fixtures or throwaway local database instances.

The standalone document crate precedes the SDK and PDF crate in release order. Any downstream adapter must use compatible published versions. Install the published CLI with `cargo install arca-rs-cli --locked` or test this checkout with `cargo install --locked --path tools/arca-rs-cli`. Run `cargo package --locked --workspace --all-features` to verify packaging as a group. Check package contents, signatures, docs, MSRV and all release checks before creating a release. Use a signed annotated `vX.Y.Z` tag for the root and `arca-rs-PACKAGE-vX.Y.Z` for an allowed sibling. Confirm ownership and configure Trusted Publishing separately for each new crate after its initial release. Release workflows use explicit package selection and never publish the entire workspace. No production call is part of a release.

For the site, run `python3 .github/scripts/operation_index.py` in a staging copy of the checkout and prepare its final URL as in the Pages workflow. The index is generated solely from the public operation matrix. Do not put local captures or account data under `site/`.
