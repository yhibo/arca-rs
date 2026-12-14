# Third-party sources and notices

The [arca-rs 0.1.0 source package](../Cargo.toml) includes Rust bindings, examples, tests and synthetic fixtures. It excludes the original WSDL and XSD files, reference SDKs, dependency source trees and native binaries.

## MTXCA schema

ARCA's [public WSDL](https://fwshomo.afip.gov.ar/wsmtxca/services/MTXCAService?wsdl) provides the service bindings but only a fragment of the payload schema. The generator used a supplemental schema to produce the [Rust payload types](../src/services/wsmtxca.rs). The offline tests use [synthetic messages](../tests/fixtures/wsmtxca.tsv) based on that schema.

The supplemental file is `wsdl/wsmtxca.wsdl` from [arca-sdk-java](https://github.com/fr4ncisx/arca-sdk-java), Maven coordinate [`io.github.fr4ncisx:arca-sdk-wsmtxca:1.3.1`](https://repo.maven.apache.org/maven2/io/github/fr4ncisx/arca-sdk-wsmtxca/1.3.1/). The [module POM](https://repo.maven.apache.org/maven2/io/github/fr4ncisx/arca-sdk-wsmtxca/1.3.1/arca-sdk-wsmtxca-1.3.1.pom) inherits from a [parent POM](https://repo.maven.apache.org/maven2/io/github/fr4ncisx/arca-sdk-java/1.3.1/arca-sdk-java-1.3.1.pom) that declares [Apache-2.0](../LICENSE-APACHE) for the Java project. Neither the binary JAR nor the source JAR contains a separate NOTICE file.

Both JARs contained the same WSDL as the generator input. Its SHA-256 is `d3b8a880be76388f66ab1aa3195586ae7cb9845e323118cfd08f2b29e330d01d`. The [source register](sources.md#contract-differences) identifies the official references. The [comparison results](verification.md#independent-evidence) record the differences that remain between the schema and the manuals.

## Distributing a compiled application

1. Review the application's own lockfile and enabled features for each target. Collect the licenses and applicable notices of the components shipped with that application. The SDK's [lockfile](../Cargo.lock) records the versions used for its own checks.
2. For the development checkout, review the [provider selection](dependencies.md#choosing-a-cryptographic-provider) and the compiled [webpki-roots](https://docs.rs/webpki-roots/latest/webpki_roots/) trust anchors. RustCrypto handles TLS and WSAA signing by default. The `aws-lc-rs` feature adds native AWS-LC. Review its [license and notices](https://github.com/aws/aws-lc/blob/main/LICENSE) when distributing a linked application.
3. If the build includes OpenSSL, identify the actual linked library. The checkout’s `openssl` feature uses [OpenSSL bindings](https://docs.rs/openssl/0.10.82/openssl/) without requesting `vendored`. The published 0.1.0 SDK uses those bindings for WSAA and [native-tls](https://docs.rs/native-tls/0.2.18/native_tls/) for HTTPS. Check the final application for feature unification, static linking and shared libraries bundled with installers or containers. OpenSSL documents [different licenses by release](https://openssl-library.org/source/license/). Follow the [native patch checks](dependencies.md#native-patch-verification) for libraries in the deployment.
