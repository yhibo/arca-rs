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

Prepare a signed version bump on a release branch. Substitute the intended version in this example.

```sh
version=0.2.1
git switch -c "release/v$version"
python3 -B scripts/test_release.py
python3 scripts/release.py "$version" --workspace --commit-only --dry-run
python3 scripts/release.py "$version" --workspace --commit-only --execute
cargo package --locked --workspace --all-features
cargo publish --locked --workspace --dry-run --registry crates-io
git push --no-follow-tags -u origin HEAD
```

Open a pull request into `main`. After the squash merge, update the checkout and wait for the required checks on the merged SHA. Create the SSH-signed tags on that commit.

```sh
git switch main
git pull --ff-only origin main
python3 scripts/release.py "$version" --tag-only --package arca-rs-documents --execute
git push --no-follow-tags origin "refs/tags/arca-rs-documents-v$version"

# Wait for the documents crate to reach crates.io before pushing the SDK tag.
python3 scripts/release.py "$version" --tag-only --execute
git push --no-follow-tags origin "refs/tags/v$version"
```

For each remaining package on the same commit, follow the order above. For example, once the CLI dependencies are available, run

```sh
python3 scripts/release.py "$version" --tag-only --package arca-rs-cli --execute
git push --no-follow-tags origin "refs/tags/arca-rs-cli-v$version"
```

For a CLI-only patch, prepare the branch with `--commit-only --package arca-rs-cli` and tag the merged commit with `--tag-only --package arca-rs-cli`. Never move or delete a published tag. Fix release defects in a new patch version.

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

The [Pages workflow](../.github/workflows/pages.yml) publishes the [static site](https://github.com/yhibo/arca-rs/tree/main/site) and the SDK logo. Before updating the advertised release, check both translations against the registry package, the [service matrix](services.md), and the versioned Rust API. Update examples, counts and structured data in the SDK pages (`site/index.html` and `site/en/index.html`) and CLI pages (`site/cli/index.html` and `site/en/cli/index.html`). Sync the [repository index](../llms.txt) and [site index](../site/llms.txt). Keep links relative and use `__BASE_URL__` for canonical URLs, language alternates, social cards and the sitemap.

Test the install command against the published CLI. Pages checks the two advertised versions against the crates.io index before deploying. While the release is running, wait for the three required main checks and push the signed tags in dependency order. The guide stays on the previous version until both packages resolve. If publication takes longer than the Pages timeout, rerun the guide workflow after the registry catches up. Check the transcripts, keyboard shortcuts and JSON examples against both recordings. Use fictional data for recordings and keep the [public QR example](../site/assets/examples/sample-a4.pdf) separate from the simulated draft. Distinguish [homologación evidence](verification.md#cli-voucher-verification) from local contract tests.

## Signature and CI requirements

Every annotated tag requires an SSH signature from [release-signers](../.github/release-signers). Update that file through a reviewed change when rotating keys. The tag must directly reference the checked-out commit on `origin/main`. The verifier waits up to 65 minutes for push checks on that SHA.

Maintainer SSH signatures on commits verify offline. For a [GitHub-signed squash](https://docs.github.com/en/authentication/managing-commit-signature-verification/about-commit-signature-verification), the verifier checks the [commit](https://docs.github.com/en/rest/commits/commits#get-a-commit) and [associated pull request](https://docs.github.com/en/rest/commits/commits#list-pull-requests-associated-with-a-commit) through GitHub's REST API. It requires one parent, a matching SHA and PGP signature, `verified=true` with reason `valid`, the `web-flow` committer, and `yhibo` as both commit and PR author. The PR must have merged that exact SHA into `yhibo/arca-rs` on `main`. Account and repository IDs are pinned.

Local checks use public HTTPS with Python. Actions uses `gh` with read permissions for contents, pull requests and workflow runs. Failed lookups block the release. A failed SSH verification never falls back to GitHub.
