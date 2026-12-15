# Releasing arca-rs

`arca-rs` uses **Trunk-Based Development**, **Semantic Versioning 2.0.0**, **Conventional Commits**, and a **signed-tag release pipeline** ([`.github/workflows/release.yml`](../.github/workflows/release.yml)).

Pushing an SSH-signed annotated tag from a verified commit on `main` automatically:

1. Verifies the signed tag, signed commit, `main` lineage, manifest version, and passing **Rust SDK**, **Dependency security** and **PR & workflow checks** runs on that exact commit.
2. Builds portable `arca` CLI release binaries (`x86_64-unknown-linux-gnu`, `aarch64-apple-darwin`, `x86_64-pc-windows-msvc`), generates `SHA256SUMS`, and attaches GitHub **SLSA Build Provenance** attestations (`actions/attest-build-provenance`) for root `vX.Y.Z` releases.
3. Generates grouped release notes from [`cliff.toml`](../cliff.toml) and publishes the GitHub Release (automatically marking `-rc` / `-alpha` / `-beta` tags as prereleases).
4. Publishes stable crates to crates.io via **Trusted Publishing (OIDC)** inside the protected `crates-io` environment (idempotently skipping versions already on crates.io and printing bootstrap instructions for brand-new crates that still require an initial manual publish).

The companion [publication workflow](../.github/workflows/publish.yml) remains available if a stable GitHub Release is published manually from the GitHub UI without going through `release.yml`.

## Package selection and order

Use one signed tag and one release per package. The root SDK (and `arca` CLI release assets) uses `vX.Y.Z`. Publishable workspace siblings use `<crate>-vX.Y.Z`, for example `arca-rs-pdf-v0.1.1`. Prereleases use `vX.Y.Z-rc.1` (or `<crate>-vX.Y.Z-rc.1`) and never publish to crates.io. The prerelease check packages all publishable siblings together so it can resolve local dependencies that have no registry release yet. Stable tags check the selected crate against crates.io. Wait for each required dependency to become available there before pushing a dependent stable tag.

Publish in topological dependency order:

1. `arca-rs-documents`
2. `arca-rs` and `arca-rs-pdf`
3. `arca-rs-invoicing`, `arca-rs-registry`, `arca-rs-postgres`, `arca-rs-workflows`, `arca-rs-checks`
4. `arca-rs-sqlx` (depends on `arca-rs-postgres`)

## Prepare a release

Use [`scripts/release.py`](../scripts/release.py) from a clean, up-to-date `main` checkout. Use Python 3.11+, Git with SSH signing and git-cliff 2.14.2. Run `cargo fetch --locked` to populate the offline cache. The default is `--dry-run`.

A root bump also updates the CLI, local dependency requirements and citation. Stable bumps update the bilingual guide, versioned API links, text index and Cargo snippet generator. Prereleases leave the stable guide alone. Verify the guide on both languages before updating `main`. For a coordinated bump, push the commit first, then use `--tag-only --package arca-rs-documents` for the first dependency and wait for its registry upload before pushing the SDK tag. Release each later sibling in the order above.

```sh
# 1. Preview a root SDK release (updates Cargo.toml, Cargo.lock, CHANGELOG.md, CITATION.cff)
python3 scripts/release.py 0.2.0 --dry-run

# 2. Preview a single sibling crate release
python3 scripts/release.py 0.1.1 --package arca-rs-pdf

# 3. Preview a coordinated workspace version bump
python3 scripts/release.py 0.2.0 --workspace

# 4. Run contributor & packaging checks before executing
cargo package --locked --workspace --exclude arca-rs-cli --all-features
cargo publish --locked --dry-run --registry crates-io -p arca-rs

# 5. Execute locally (creates signed commit + signed annotated tag, does NOT push)
python3 scripts/release.py 0.2.0 --execute

# 6. Push main first, verify CI is green on that commit, then push the signed tag
git push origin main
# After all required main workflows succeed:
git push origin v0.2.0
```

If a commit on `main` already carries the target version, create only the signed tag with:

```sh
python3 scripts/release.py 0.2.0 --tag-only --execute
git push origin v0.2.0
```

Never move or delete a published tag. Fix any release defect in a new patch version.

## First upload of a new crate

crates.io Trusted Publishing (OIDC) only applies to crates that already exist in the registry. For the initial upload of any brand-new sibling crate:

1. Create a short-lived crates.io token scoped to publish new crates. Keep it out of shell arguments, logs, and version control.
2. Verify the clean, signed checkout and run `cargo publish --locked --dry-run --registry crates-io -p "$package"`.
3. Run `cargo publish --locked --registry crates-io -p "$package"`, confirm the registry checksum, revoke the temporary token, and remove any temporary local login.
4. Configure Trusted Publishing on crates.io before cutting the next version.

## Subsequent uploads (Trusted Publishing)

After a crate's initial upload, add a [Trusted Publisher](https://crates.io/docs/trusted-publishing) in its crates.io settings with these exact values:

| Field | Value |
| --- | --- |
| Provider | GitHub Actions |
| Repository owner | `yhibo` |
| Repository | `arca-rs` |
| Workflow filename | `release.yml` (and optionally `publish.yml` for manual UI releases) |
| GitHub environment | `crates-io` |

Restrict the `crates-io` GitHub environment to release tags (`v*`, `arca-rs-*-v*`) and review its protection rules. No long-lived `CARGO_REGISTRY_TOKEN` secret is required.

## Verify downloaded CLI binaries

Every `vX.Y.Z` GitHub Release includes `SHA256SUMS` and SLSA build provenance attestations:

```sh
sha256sum -c SHA256SUMS --ignore-missing
gh attestation verify arca-v0.2.0-aarch64-apple-darwin.tar.gz --repo yhibo/arca-rs
```

## After publication

Check the published version on [crates.io](https://crates.io/crates/arca-rs), verify the [docs.rs build](https://docs.rs/crate/arca-rs/latest/builds), and test installation in a fresh project. If an affected version should not be used by new consumers, run `cargo yank`.

## Keep the public guide in sync

The [Pages workflow](../.github/workflows/pages.yml) publishes the [static site](https://github.com/yhibo/arca-rs/tree/main/site) and the SDK logo. Before updating the advertised release, check both translations against the registry package, the [service matrix](services.md), and the versioned Rust API. Update the code examples, service counts, structured data (`site/index.html`, `site/en/index.html`), and [text indexes](../llms.txt) together. Keep claims about live homologación checks separate from offline contract coverage.

## Signature and CI requirements

The workflow verifies both Git objects with the maintainer public key in [release-signers](../.github/release-signers). Update this file through a reviewed change when rotating the key. The annotated tag must name the exact checked-out commit and that commit must be reachable from `origin/main`. The verifier waits up to 65 minutes for push checks on that SHA. When using `--execute --push`, Git pushes the branch and tag atomically. If the signed commit succeeded but tag creation failed, inspect the commit and retry with `--tag-only`. Never push a failed or unverified tag.
