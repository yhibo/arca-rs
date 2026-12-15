## Summary

<!-- Describe what changed and why. Use a Conventional Commit PR title (e.g. feat(invoicing): ..., fix(wsaa): ..., docs: ...). -->

## Verification

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --frozen --workspace --all-targets --all-features -- -D warnings`
- [ ] `cargo test --frozen --workspace`
- [ ] `RUSTDOCFLAGS="-D warnings" cargo doc --frozen --workspace --no-deps`
- [ ] No real CUITs, certificates, keys, tokens, or raw live captures included
- [ ] Updated `README.md` / `README.es.md`, `CHANGELOG.md`, `docs/`, or `site/` where applicable

## Notes on breaking changes or release impact

<!-- Mention any SemVer impact, MSRV impact, or migration notes. -->
