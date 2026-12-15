# AGENTS.md

Repository contract for AI coding agents and automated contributors working in `arca-rs`. Human contributors follow the same engineering standards in [CONTRIBUTING.md](CONTRIBUTING.md), [SECURITY.md](SECURITY.md), and [docs/releasing.md](docs/releasing.md).

## Workspace map

| Path | Responsibility |
| --- | --- |
| `src/` | Core `arca-rs` async SDK (WSAA, SOAP/HTTP transport, 65 typed services, crypto providers) |
| `crates/arca-rs-documents/` | Offline invoice structures and ARCA verification QR payloads (zero network dependencies) |
| `crates/arca-rs-invoicing/` | Offline invoice drafts, exact decimal tax calculations, batches, specialized billing workflows |
| `crates/arca-rs-pdf/` | Offline A4, 80 mm, and 58 mm thermal PDF receipt renderer with QR |
| `crates/arca-rs-registry/` | Typed taxpayer registry lookups and offline matching |
| `crates/arca-rs-checks/` | WSCDC voucher verification and reconciliation (CAE/CAEA/CAI) |
| `crates/arca-rs-postgres/` | Shared PostgreSQL encrypted WSAA ticket store + SQL migration |
| `crates/arca-rs-sqlx/` | SQLx PostgreSQL WSAA adapter (MSRV `1.94`) |
| `crates/arca-rs-workflows/` | Sector recovery queries and local compliance helpers |
| `tools/arca-rs-cli/` | `arca` interactive & scriptable CLI, demo mode, loopback sandbox, read-only MCP |
| `site/` | Bilingual static developer guide deployed to `https://arca.yhibo.dev/` |
| `.github/` | CI, dependency security, GitHub Pages, PR checks, and tag-driven release workflows |
| `scripts/release.py` | Local signed release preparation tool (`--dry-run` default) |

## Non-negotiable invariants

- **Safety and lints.** Edition 2024, MSRV `1.90` (`1.94` for `arca-rs-sqlx`). `#![forbid(unsafe_code)]`, `clippy::dbg_macro`, `todo`, and `unimplemented` are denied workspace-wide. Keep `RUSTDOCFLAGS="-D warnings"` clean.
- **No live credentials or real fiscal data.** Default tests MUST remain 100% offline using in-memory synthetic signing material and loopback servers. Never commit real CUITs, certificates, private keys, WSAA tokens, or raw ARCA captures.
- **Production safety gate.** `Environment::Homologation` is always the default. Production endpoints require both the `production` Cargo feature and explicit runtime opt-in. Never auto-retry potentially state-changing SOAP writes.
- **Portable default crypto.** Keep `arca-rs` and `arca-rs-cli` buildable with pure RustCrypto + rustls without requiring OpenSSL or a C compiler.
- **Bilingual and docs parity.** Keep `README.md`, `README.es.md`, `docs/coverage.md`, `docs/services.md`, `llms.txt`, and `site/` synchronized. Any `site/` change must pass `python3 .github/scripts/check_pages.py` and `test_guide.py`.
- **Git and attribution.** Follow Trunk-Based Development with Conventional Commits (`feat:`, `fix:`, `docs:`, `ci:`, `chore:`, etc.). Every commit and release tag must be cryptographically signed. Do not add AI co-author trailers (`Co-Authored-By`) to commits or PRs.

## Verification commands

```sh
cargo fmt --all -- --check
cargo check --frozen --workspace --all-targets
cargo clippy --frozen --workspace --all-targets --all-features -- -D warnings
cargo test --frozen --workspace
cargo test --frozen -p arca-rs --no-default-features
RUSTDOCFLAGS="-D warnings" cargo doc --frozen --workspace --no-deps
python3 .github/scripts/check_features.py
python3 .github/scripts/cli_catalog.py
```

When changing dependencies or workflows:

```sh
cargo audit -D warnings
cargo deny --workspace --locked check -D warnings
cargo machete --skip-target-dir
```
