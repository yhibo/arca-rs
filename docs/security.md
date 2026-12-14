# Certificates, environments and recovery

[Getting started](../README.md) · [Enrollment and delegation](enrollment.md) · [Service associations](sources.md) · [Test evidence](verification.md)

A key pair, an issued certificate, a service association and a successful business call are four separate checks. A public status response establishes none of them.

## Choose the identity first

| Boundary | Homologación | Production |
|---|---|---|
| Purpose | Development and controlled tests | Real operations |
| Enrollment | WSASS | Administración de Certificados Digitales |
| Authorization | WSASS association for the service and represented CUIT | Administrador de Relaciones de Clave Fiscal |
| SOAP selection | Default client and `Environment::Homologation` | Cargo feature `production`, builder `.production()` and matching credentials |
| Verification here | Certificate, chain and key checked offline. WSAA login, WSFE queries and [156 other reference catalogs](verification.md#expanded-catalog-results) passed. | Offline checks only. No service changes or production calls. |

Use [ARCA’s certificate directory](https://www.arca.gob.ar/ws/documentacion/certificados.asp) for current prerequisites, enrollment applications and separate trust chains. Sign in personally through the [official portal](https://www.arca.gob.ar/clavefiscal/). Never send your password or one-time code to an integrator.

Before issuing anything, confirm the represented person or organization, signing identity, service name, environment and delegated rights. A developer’s identity can differ from the represented CUIT. Resolve ambiguity with the account owner. Check for an existing suitable certificate and corresponding locally controlled key. Preserve existing keys, relationships and integrations.

## Enroll a dedicated identity

1. Create separate private directories in access-controlled storage outside the repository, CI and cloud-synced folders. On Unix, use a restrictive umask such as `077`, mode `700` for directories and `600` for files. Never reuse a private key between environments.
2. When a key is needed, generate an RSA key locally with at least 2048 bits. Follow [ARCA’s CSR instructions](https://www.arca.gob.ar/ws/WSASS/html/generarcsr.html) for the organization, system name and CUIT. Keep personalized subjects out of shell history and logs. Use a restricted OpenSSL configuration or interactive input. Submit only the CSR and required enrollment information to ARCA.
3. **Homologación** — ARCA describes WSASS enrollment through the relationships administrator under an individual’s Clave Fiscal. Use [WSASS](https://www.arca.gob.ar/ws/WSASS/WSASS_manual.pdf) to register the signing identity, retrieve its certificate and associate the represented identity with the correct web service. For the catalog example, the service is `wsfe`.
4. **Production** — use the separate [certificate issuance procedure](https://www.arca.gob.ar/ws/WSAA/wsaa_obtener_certificado_produccion.pdf). Confirm any required [service association](https://www.arca.gob.ar/ws/WSAA/wsaa_asociar_certificado_a_wsn_produccion.pdf) with the account owner. Avoid changes to existing authorizations. A production certificate can be checked entirely offline.
5. Verify the leaf against the correct ARCA chain, check the validity dates and confirm the subject and issuer privately. Compare its public key with the key derived from the local private key. Keep the certificate and CSR private too. Retain only the expiry and a non-sensitive readiness status in operational records.

If you have the OpenSSL command-line tool, run these independent local checks in the private directory. The development checkout’s default SDK build does not require that tool. Keep terminal output private, including failures that can print a certificate subject. Replace the chain files with the correct files obtained from ARCA. Omit the `-untrusted intermediates.pem` option for a directly issued leaf. OpenSSL can prompt on the terminal for an encrypted key. No network requests are involved.

```sh
openssl verify -CAfile roots.pem -untrusted intermediates.pem cert.pem
openssl x509 -in cert.pem -checkend 0 -noout
openssl pkey -in key.pem -check -noout
```

In the **development checkout**, use encrypted PKCS#8 PEM with PBES2, AES and PBKDF2 or scrypt. A traditional encrypted PEM with `Proc-Type` headers requires conversion to encrypted PKCS#8 before use. The loader limits PBKDF2 to 10 million iterations and scrypt to a 256 MiB work budget (128 × N × r × p). Load keys from trusted storage outside request handlers. All [signing providers](dependencies.md#choosing-a-cryptographic-provider) use these checks.

Use `Credentials::from_encrypted_pem` with an encrypted key and a nonempty passphrase. Plaintext input now returns `AuthError::InvalidPrivateKey` even if the passphrase is valid for another file. For deliberately unencrypted keys use `Credentials::from_pem` explicitly. Never retry automatically with the other constructor.

Both constructors check the RSA type, key strength, matching public key and current validity window. The leaf comes first. Inspect `expires_at()` locally to plan renewal. These constructors trust the caller’s environment label. They do not validate ARCA’s chain, revocation status, represented identity or authorization. Never relabel a certificate to bypass an environment mismatch.

## Run the read-only checks

Use the [sandbox loader](../examples/support/mod.rs) only with a private absolute directory outside this checkout. Set `ARCA_HOMO_DIR` to that directory. Store the homologación leaf as `cert.pem`, matching unencrypted key as `key.pem` and represented CUIT as `represented.txt`. The loader rejects symbolic links for these files and applies a 64 KiB size cap per file. On Unix, it checks group and other permission bits, compares the opened file's device and inode and rejects multiple hard links. Keep the entire directory hierarchy under trusted control. Check ownership and ACLs yourself. Use a secret store and encrypted keys for deployed applications.

```sh
cargo test --test homologation wsfe_status -- --ignored --exact
cargo test --locked --no-default-features --test homologation authenticated_catalogs -- --ignored --exact
```

The second command performs a WSAA login and 12 read-only WSFE requests. It checks nine catalogs, the permitted batch size and two exchange-rate replies, including an expected business rejection. See the [evidence](verification.md#authenticated-homologación). It has no write path. Run it once with the correct association and a synchronized clock. Do not start multiple login processes with the same certificate and service. If a previous run obtained a ticket, wait for the applicable WSAA duplicate-ticket window before starting another process.

The [additional catalog checks](verification.md#additional-read-only-checks) each require their own service association. Match the sandbox WSAA name in the [source register](sources.md) to the intended test certificate and represented identity. Both BFE versions use the same association. Grant only the services you need. The test restricts the request to a read even when the service permission also covers writes. The [grouped catalog checks](verification.md#expanded-catalog-results) use a separate selector from [issuer setup and numbering](verification.md#issuer-configuration). Run issuer checks only with permission to read the represented test issuer’s configuration. Keep all logs outside the checkout.

## Ticket lifecycle

- Build one long-lived client per environment, credential and represented CUIT. The pool and in-memory ticket slots are shared by clones. A slot is keyed by the WSAA audience. When the [register](sources.md) says **supply ID** for your environment, pass your confirmed association through `ticket_service`. This applies to 2 bindings in homologación and 19 in production. A profile setting overrides a directory-only default. A fixed contract mapping takes precedence. Supplying a name cannot enable a disabled route.
- Each service serializes its own login attempts. A cancelled waiter does not cancel the in-flight login. Signing runs off the async worker. An expired certificate prevents further use. Ticket reuse checks both a wall-clock expiration and a monotonic deadline. The next request after expiration triggers renewal.
- Transient failures impose a 60-second delay. A duplicate-login fault imposes a 600-second wait in homologación or 120 seconds in production. Honor `AuthError::CoolingDown`. For a terminal `AuthError::Blocked`, repair the cause before rebuilding a memory-only client. A shared block also requires an operator to review and reset the affected row. Never retry by changing the selected environment.
- The default cache is memory-only. To share tickets across processes, opt in with `ClientBuilder::shared_tickets` and implement [durable storage and representation checks](replicas.md). A fresh reservation is committed before login. A lost reply or failed publication can leave a pending row. A pending login never authorizes a business call or an automatic takeover.
- The SDK encrypts each row with [AES-256-GCM](https://csrc.nist.gov/pubs/sp/800/38/d/final) via [RustCrypto](https://docs.rs/aes-gcm/0.11.1/aes_gcm/) in this checkout. The row format remains nonce, tag and ciphertext with the scope key as associated data. Use a separate high-entropy key from a secret manager. The certificate fingerprint, environment and service bind the record. A WSAA login does not include the represented CUIT. Validate its association on each use and revoke the old generation before changing keys. Keep the store restricted to trusted server code. Authenticated encryption cannot detect deletion or restoration of an older, valid row. Protect backups and reconcile state before resuming workers.
- SETI uses a separately issued WSAUTH JWT and a represented CUIT. Supply them with `seti::Client::with_token`. Verify audience, owner, expiry and environment when acquiring the token. The SDK neither issues nor renews it. No WSAA ticket can substitute for it.

## Failure and disclosure boundaries

Use operation identifiers, elapsed time and local error categories for telemetry. Keep raw JSON, XML, business messages, fault codes, headers and complete URLs out of logs. Some SETI routes include an identifier in the path itself. Disable HTTP body tracing and filter middleware logs before exporting them. Redacted debug implementations cover records and `Nillable` fields. Extracted strings, individual scalars and errors from your storage layer can still reveal data.

The SDK clears the backing storage for CUIT values, cached ticket credentials, serialized request bodies, SETI authentication headers and raw response buffers when their final owner drops. Clear your own source buffers too. Reallocation, parsed fields, transport, operating system and TLS copies can remain in memory. Keep crash dumps and binary artifacts private.

The SOAP and SETI clients disable redirects, automatic retries and proxy discovery. Bound total and connection timeouts independently from your end-to-end application deadline. SOAP authentication and the business exchange each have their own deadline. An interrupted write may already have taken effect. Persist the original intent and coordinate reconciliation as described in the [invoice workflow](../README.md#handle-an-invoice-safely). Never infer rejection from a dropped connection or an unsuccessful read.
