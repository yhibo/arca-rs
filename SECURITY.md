# Security Policy

## Supported versions

Security fixes are applied to `main` and released on the latest minor version line.

| Version | Supported |
| --- | --- |
| Latest `0.x` | Yes |
| Older `0.x` releases | Upgrade to latest minor/patch |

## Reporting a vulnerability

Please **do not** open a public GitHub issue for security vulnerabilities.

Report vulnerabilities privately through [GitHub Private Security Advisories](https://github.com/yhibo/arca-rs/security/advisories/new). Include:

- Affected crate(s), version, and Cargo features enabled (including cryptographic provider: default RustCrypto, `aws-lc-rs`, or `openssl`).
- A minimal, synthetic reproduction using dummy certificates and loopback fixtures (never include real CUITs, production certificates, private keys, or live WSAA tokens).
- Impact assessment and any suggested mitigation.

## Scope & operational security

- **In scope:** memory or parsing bugs, XML/SOAP injection or response spoofing, credential/key redaction leaks, TLS verification bypasses, unsafe retry of fiscal write operations, and supply-chain issues in CI/release workflows.
- **Operational guidance:** For certificate enrollment, PKCS#8 encryption, environment separation (`homologación` vs `production`), and recovery procedures, see [docs/security.md](docs/security.md).
- **Release provenance:** Official CLI release archives ship with `SHA256SUMS` and GitHub SLSA build provenance attestations verifiable via `gh attestation verify`. Crate uploads use crates.io Trusted Publishing (OIDC) from signed tags on `main`.
