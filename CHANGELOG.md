# Changelog

## 0.1.0

First release of the async Rust SDK for Argentina’s ARCA web services, formerly AFIP.

### What you can use

- Call 805 typed operations across 65 services. Electronic invoicing and taxpayer registries are enabled by default. Enable `agriculture`, `customs`, `tax` or `seti` as needed.
- Authenticate with WSAA using local signing credentials. Cloned clients share connections and cached tickets.
- Build and validate domestic Factura C requests, inspect business results and reconcile uncertain writes before trying again.
- Start with the public WSFE status example in homologación. Production requires both the `production` feature and an explicit environment selection.

### Requirements and verification

Use Rust 1.90 or later, Tokio, a C toolchain, OpenSSL development headers and `pkg-config`. See the [installation guide](README.md#get-started) or the [Spanish README](README.es.md).

Local tests cover all 805 implemented operations. The [verification snapshot](docs/verification.md) records 233 distinct operations that passed in homologación. No production calls or live fiscal writes were tested. Review [results by service](docs/services.md) and the [operation matrix](docs/coverage.md) before enabling a workflow.

The SDK is available under either [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). See [third-party sources and notices](docs/third-party.md).
