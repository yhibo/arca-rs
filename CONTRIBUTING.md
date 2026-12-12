# Contributing to arca-rs

The default test suite needs **no ARCA account, certificates, or network access to ARCA**. Tests generate temporary signing material in memory and use synthetic fixtures and loopback HTTP servers. Allow local socket binding when running in a sandbox.

## Prepare a checkout

Use stable Rust for development. The minimum supported Rust version is 1.90.0. Install a C toolchain, OpenSSL development headers and pkg-config. On Debian or Ubuntu, the packages are `build-essential`, `libssl-dev` and `pkg-config`.

```sh
rustup toolchain install stable --profile minimal --component rustfmt,clippy
rustup toolchain install 1.90.0 --profile minimal
cargo +stable fetch --locked
```

The fetch step needs network access on a fresh machine. With dependencies and toolchains installed, run these checks from the repository root. `--frozen` keeps Cargo offline and preserves the checked-in lockfile.

```sh
cargo +stable fmt --all -- --check
cargo +stable check --frozen --workspace --all-targets
cargo +stable clippy --frozen --workspace --all-targets --all-features -- -D warnings
cargo +stable test --frozen --workspace
cargo +stable test --frozen --workspace --no-default-features
cargo +stable test --frozen --workspace --all-features
cargo +stable test --frozen --workspace --doc
RUSTDOCFLAGS="-D warnings" cargo +stable doc --frozen --workspace --no-deps
RUSTDOCFLAGS="-D warnings" cargo +stable doc --frozen --workspace --all-features --no-deps
cargo +1.90.0 check --frozen --workspace --all-targets --all-features
```

[CI](.github/workflows/ci.yml) also checks each feature in isolation. To reproduce one of these builds, substitute the feature you changed for `seti`.

```sh
cargo +stable check --frozen --workspace --all-targets --no-default-features --features seti
```

## Change a service

1. Record the public contract URL, version and access date. Check the operation's namespace, field order, authorization service, environment URLs and possible side effects. Keep unknown routes disabled.
2. Update the binding and add a synthetic request and response pair. For generated SOAP bindings, keep the generator and pinned contract inputs in the separate verification workspace. Review the resulting Rust changes, `tests/fixtures` and `src/contract_cases.rs` together. Running the Rust suite needs only this checkout.
3. Exercise failure paths. Include malformed replies and business rejections. For a write, simulate a lost response and show how to reconcile it without automatic resubmission. Include regression tests for monetary precision or credential redaction when affected.
4. Update the [operation inventory](docs/coverage.md). Keep schema checks, offline behavior and observed homologación results separate. A successful status probe only establishes the result of that probe.
5. Document public API changes in rustdoc. Keep user-facing examples and instructions synchronized in the English and Argentine Spanish READMEs.

## Review coverage and dependency changes

Tool installation and the RustSec advisory refresh require internet access. Review the lockfile diff and investigate advisories before merging dependency updates.

```sh
rustup component add llvm-tools-preview --toolchain stable
cargo +stable install --locked --version 0.23.0 cargo-audit
cargo +stable install --locked --version 0.9.4 cargo-llvm-cov
cargo +stable audit
CARGO_NET_OFFLINE=true cargo +stable llvm-cov --locked --workspace --all-features --html
```

Open `target/llvm-cov/html/index.html` to inspect uncovered paths. Prioritize ticket expiry, cancellation, response validation and ambiguous writes. CI prints a coverage summary. For changes to invoice XML handling, compare the offline microbenchmark on the same machine before and after the change.

```sh
cargo +stable test --frozen --release --no-default-features --lib workloads:: -- --ignored --nocapture
```

## Keep live checks separate

The following optional check contacts only the public WSFE status operation in homologación. It uses no credentials. Use an exact test filter because other ignored tests include authenticated probes.

```sh
cargo +stable test --locked --test homologation wsfe_status -- --ignored --exact
```

Keep all live checks local, read-only and restricted to homologación. Never fall back to production. Building with `--all-features` compiles production support without selecting it. Keep credentials and account records outside the checkout, separated by environment. Never include them in CI, logs, fixtures, screenshots, issues or commits. Keep raw captures and comparison tools in the external verification workspace.

## Submit a change

Keep each commit focused. Check `git diff --cached` for unrelated files and sensitive content. Describe the behavior, applicable contract, commands run and remaining verification gaps in the pull request. Report security concerns privately to the maintainers with a synthetic reproduction.
