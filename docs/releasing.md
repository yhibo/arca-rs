# Releasing arca-rs

`arca-rs` uses **Trunk-Based Development**, **Semantic Versioning 2.0.0**, **Conventional Commits**, and a **signed-tag release pipeline** ([`.github/workflows/release.yml`](../.github/workflows/release.yml)).

An SSH-signed annotated tag on a verified `main` commit starts the release workflow.

1. The verifier checks both signatures, `main` lineage, manifest and lockfile versions, and passing **Rust SDK**, **Dependency security** and **PR & workflow checks** runs on that exact commit.
2. Root `vX.Y.Z` tags build portable `arca` binaries for `x86_64-unknown-linux-gnu`, `aarch64-apple-darwin` and `x86_64-pc-windows-msvc`. GitHub attaches `SHA256SUMS` and SLSA build provenance attestations.
3. Each tag gets its own GitHub Release with notes from [`cliff.toml`](../cliff.toml). Only stable SDK releases become **Latest**.
4. For an existing crate, the workflow publishes a new stable version via **Trusted Publishing (OIDC)** in the protected `crates-io` environment. It skips published versions and reports `bootstrap` for a new crate.

The companion [publication workflow](../.github/workflows/publish.yml) remains available if a stable GitHub Release is published manually from the GitHub UI without going through `release.yml`.

## Package selection and order

All ten crates have separate signed tags. `v0.2.0` publishes the SDK and carries the prebuilt CLI archives. `arca-rs-cli-v0.2.0` publishes the installable `arca-rs-cli` crate without rebuilding those archives. Other packages use the same `<crate>-vX.Y.Z` convention.

Prerelease tags such as `vX.Y.Z-rc.1` and `<crate>-vX.Y.Z-rc.1` validate the entire workspace together and never publish to crates.io. Stable tags check the selected crate against the registry. Wait for each dependency to be available there, including optional and development dependencies.

| Order | Crates |
| --- | --- |
| 1 | `arca-rs-documents` |
| 2 | `arca-rs`, `arca-rs-pdf` |
| 3 | `arca-rs-invoicing`, `arca-rs-registry`, `arca-rs-postgres`, `arca-rs-workflows`, `arca-rs-checks` |
| 4 | `arca-rs-sqlx`, `arca-rs-cli` |

**Push one tag at a time.** [GitHub skips tag push events](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#push) when a single push creates more than three tags. Use `--no-follow-tags` to override any automatic tag pushing configured locally.

## Prepare a release

Use [`scripts/release.py`](../scripts/release.py) from a clean, up-to-date `main` checkout. Use Python 3.11+, Git with SSH signing and git-cliff 2.14.2. Run `cargo fetch --locked` to populate the offline cache. The default is `--dry-run`.

A root bump updates the CLI, local dependency requirements and citation. A stable SDK bump also updates the CLI manifest generator, bilingual guide, versioned API links, text index and Cargo snippets. A standalone CLI patch preserves the SDK requirement. Review both translations and the README files before updating `main`.

The following example prepares a coordinated patch release. Substitute the intended version. The helper creates the SDK tag locally along with the signed commit.

```sh
version=0.2.1
python3 -B scripts/test_release.py
python3 scripts/release.py "$version" --workspace --dry-run
python3 scripts/release.py "$version" --workspace --execute
cargo package --locked --workspace --all-features
cargo publish --locked --workspace --dry-run --registry crates-io
git push --no-follow-tags origin main

# After CI passes on this commit, start with the first dependency.
python3 scripts/release.py "$version" --tag-only --package arca-rs-documents --execute
git push --no-follow-tags origin "refs/tags/arca-rs-documents-v$version"

# Wait for the documents crate to reach crates.io before pushing the SDK tag.
git push --no-follow-tags origin "refs/tags/v$version"
```

For each remaining package on the same commit, follow the order above. For example, once the CLI dependencies are available, run

```sh
python3 scripts/release.py "$version" --tag-only --package arca-rs-cli --execute
git push --no-follow-tags origin "refs/tags/arca-rs-cli-v$version"
```

For a CLI-only patch, use `--package arca-rs-cli` without `--workspace` or `--tag-only`. For an already versioned SDK commit, use `--tag-only` with the default package. Never move or delete a published tag. Fix release defects in a new patch version.

## First upload of a new crate

For a new crate, follow the [first upload procedure](https://blog.rust-lang.org/2025/07/11/crates-io-development-update-2025-07/#trusted-publishing) after the signed tag workflow reports `bootstrap`.

1. Create a short-lived crates.io token scoped to publish new crates. Keep it out of shell arguments, logs, and version control.
2. Verify the clean, signed checkout and run `cargo publish --locked --dry-run --registry crates-io -p "$package"`.
3. Run `cargo publish --locked --registry crates-io -p "$package"` from that exact commit and confirm the registry checksum.
4. Configure Trusted Publishing for that crate. Retire the temporary credential after the last first upload.

## Subsequent uploads (Trusted Publishing)

After a crate's initial upload, add a [Trusted Publisher](https://crates.io/docs/trusted-publishing) in its crates.io settings with these exact values:

| Field | Value |
| --- | --- |
| Provider | GitHub Actions |
| Repository owner | `yhibo` |
| Repository | `arca-rs` |
| Workflow filename | `release.yml` (and optionally `publish.yml` for manual UI releases) |
| GitHub environment | `crates-io` |

Restrict the `crates-io` GitHub environment to SDK and package tags (`v*.*.*`, `arca-rs-*-v*.*.*`) and review its protection rules. No long-lived `CARGO_REGISTRY_TOKEN` secret is required.

## Verify downloaded CLI binaries

Starting with `v0.2.0`, the SDK release includes `SHA256SUMS` and SLSA build provenance attestations. Check the downloaded archive with

```sh
sha256sum -c SHA256SUMS --ignore-missing
gh attestation verify arca-v0.2.0-aarch64-apple-darwin.tar.gz --repo yhibo/arca-rs
```

## After publication

Check every published version and checksum on [crates.io](https://crates.io/crates/arca-rs), verify the [docs.rs builds](https://docs.rs/crate/arca-rs/latest/builds) for the libraries and test them in a fresh project. Install the released CLI into an empty directory and exercise it offline.

```sh
install_root=$(mktemp -d)
cargo install --locked --root "$install_root" --version "=$version" arca-rs-cli
"$install_root/bin/arca" --json --version
"$install_root/bin/arca" manifest wsfev1
"$install_root/bin/arca" invoice sample --output "$install_root/sample.pdf"
```

## Keep the public guide in sync

The [Pages workflow](../.github/workflows/pages.yml) publishes the [static site](https://github.com/yhibo/arca-rs/tree/main/site) and the SDK logo. Before updating the advertised release, check both translations against the registry package, the [service matrix](services.md), and the versioned Rust API. Update the code examples, service counts, structured data (`site/index.html`, `site/en/index.html`), and [text indexes](../llms.txt) together. Keep claims about live homologación checks separate from offline contract coverage.

## Signature and CI requirements

The workflow verifies both Git objects with the maintainer public key in [release-signers](../.github/release-signers). Update this file through a reviewed change when rotating the key. The annotated tag must name the exact checked-out commit and that commit must be reachable from `origin/main`. The verifier waits up to 65 minutes for push checks on that SHA. When using `--execute --push`, Git pushes the branch and tag atomically. If the signed commit succeeded but tag creation failed, inspect the commit and retry with `--tag-only`. Never push a failed or unverified tag.
