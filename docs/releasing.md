# Releasing arca-rs

The [publication workflow](../.github/workflows/publish.yml) runs only when a stable GitHub Release is published. Pushing a tag, editing a draft and publishing a prerelease do not upload a crate. The workflow excludes the initial 0.1.0 tags. Each new crate needs its own first upload and publisher configuration.

## Package selection

Use one signed tag and one release per package. The SDK uses `vX.Y.Z`. Siblings use their full crate name followed by `-vX.Y.Z`, for example `arca-rs-pdf-v0.1.1`. The CLI is local only. Review the allowlist in the workflow and the environment's permitted tag patterns before releasing a new member.

Start with `arca-rs-documents`, then publish any needed SDK update and the PDF renderer. Publish adapters against compatible registry versions of their dependencies. Release `arca-rs-postgres` before `arca-rs-sqlx` so SQLx can reuse its migration without enabling the default driver. A successful workspace package build can use the local registry created by Cargo. Repeat the individual dry run against crates.io after upstream versions are available. A new SDK version is required for changes to the published root.


## Prepare a version

1. Set the version in the selected package manifest, refresh its entry in [Cargo.lock](../Cargo.lock) and update both READMEs and the [changelog](../CHANGELOG.md). Keep the release notes clear about the scope of live verification.
2. Follow the [contributor checks](../CONTRIBUTING.md). Check [third-party notices](third-party.md) and the distribution file list. Never put local ARCA records, credentials or raw responses in a package.
3. Push signed commits to `main`. Wait for **Rust SDK** and **Dependency security** on that exact commit. From a clean checkout, run the following checks.

```sh
package=arca-rs
cargo package --locked --workspace --exclude arca-rs-cli --all-features
cargo package --locked --list -p "$package"
cargo publish --locked --dry-run --registry crates-io -p "$package"
```

4. Create an annotated, signed tag using the package convention above and its exact version. Verify it with the maintainer’s trusted signing key. Push just that tag and check its Actions runs. Prepare a GitHub Release draft against the existing tag. Do not move a published tag.

## First upload only

The crate owner needs a [crates.io account with a verified email address](https://doc.rust-lang.org/cargo/reference/publishing.html). Use a short-lived token authorized to publish a new crate. Use the interactive Cargo prompt or an approved credential provider. Keep the token out of shell arguments, logs and version control.

Verify that the clean checkout is the signed initial release commit for the selected package, then do a final dry run. Only after approving the actual upload, run `cargo publish --locked --registry crates-io -p "$package"`. Confirm that the registry checksum matches the SHA-256 of the uploaded archive. Revoke the temporary token and remove any temporary local login. Publish the prepared GitHub Release after confirming the registry entry.

## Subsequent uploads

After the first upload of each package, add a [Trusted Publisher](https://crates.io/docs/trusted-publishing) in the crate’s settings. Match these values exactly.

| Field | Value |
| --- | --- |
| Provider | GitHub Actions |
| Repository owner | `yhibo` |
| Repository | `arca-rs` |
| Workflow filename | `publish.yml` |
| GitHub environment | `crates-io` |

Restrict the GitHub environment to release tags and review its protection rules. No long-lived crates.io secret is needed. Publishing a stable GitHub Release requests an upload. The verification job checks the version, the signed annotated tag and signed commit, membership in the history of `main`, successful push workflows for that commit on `main`, and a fresh dry run. Only the upload job can request an OpenID Connect token. Both jobs check out the same commit.

## After publication

Check the version and downloads on [crates.io](https://crates.io/crates/arca-rs), the [docs.rs build](https://docs.rs/crate/arca-rs/latest/builds) and installation in a fresh project. A version cannot be overwritten. If a workflow fails after upload, check the registry before retrying. Correct a released package in a new patch version. Consider [yanking](https://doc.rust-lang.org/cargo/commands/cargo-yank.html) an affected version if new users should avoid it.

## Keep the public guide in sync

The [Pages workflow](../.github/workflows/pages.yml) publishes just the [static site](https://github.com/yhibo/arca-rs/tree/main/site) and the SDK logo. Before updating the advertised release, check both translations against the registry package, the [service matrix](services.md) and the versioned Rust API. Update the two code examples, service counts, structured data and [text index](https://github.com/yhibo/arca-rs/blob/main/site/llms.txt) together. Keep claims about sandbox checks separate from local test coverage.

To move the guide, configure the new domain in GitHub Pages, update DNS, check HTTPS and rerun **Developer guide** on main. It obtains the canonical base URL from Pages at build time. Verify both languages and the sitemap on the new host, update the homepage in `Cargo.toml` and both README links, and check the repository’s website link. Preserve the old paths with permanent redirects, including `/en/` and `/sitemap.xml`.
