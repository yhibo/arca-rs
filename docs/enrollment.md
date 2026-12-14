# Enroll a signer and check an issuer’s setup

English | [Español](enrollment.es.md)

Agree on the environment, signer, represented taxpayer and exact service with the account owner. Check existing relationships first. The authorized person handles the portal and keeps their Clave Fiscal and one-time codes private. The [local CLI](../tools/arca-rs-cli/README.md) prepares files offline. The SDK reads the resulting configuration only when your application requests it.

## Prepare the certificate

Follow the [key and trust chain instructions](security.md#enroll-a-dedicated-identity) in a private directory outside the checkout. Use separate encrypted PKCS#8 RSA keys per environment. The CLI takes the passphrase on standard input from a secret manager. Run each command separately, replacing file placeholders locally.

| When | Offline command | What to check |
|---|---|---|
| Before enrollment | `arca csr SUBJECT_JSON ENCRYPTED_KEY > request.csr` | Use a new output path. Submit only the successful CSR to ARCA. |
| After download | `arca doctor encrypted CERT ENCRYPTED_KEY` | Key type, certificate dates and matching pair. Check the [environment’s chain](https://www.arca.gob.ar/ws/documentacion/certificados.asp) and permissions separately. |

In this checkout, build the CLI with the `openssl` feature for chain checks, rotation or PKCS#12. Use `arca doctor --trust ENV ROOTS encrypted CERT ENCRYPTED_KEY` to check the chain against operator-supplied trust roots and `arca rotation ENV ROOTS CURRENT NEXT` to check rollover overlap. Confirm anchor provenance, revocation and service grants independently. See the [CLI guide](../tools/arca-rs-cli/README.md).

### Homologación

1. An individual adds WSASS under **Administrador de Relaciones de Clave Fiscal → Adherir servicio → Servicios interactivos**, then signs in again. Access to WSASS itself is personal and cannot be delegated. [Enrollment guide 19.9.25](https://www.arca.gob.ar/ws/WSASS/WSASS_como_adherirse.pdf).
2. For a new signer, select **Nuevo Certificado**, choose an unused alias and submit a CSR bearing the signed-in individual’s CUIT. Save the issued certificate privately.
3. Under **Crear Autorización a Servicio**, select the alias, represented CUIT and [WSAA service](sources.md) (`wsfe` for `wsfev1`). Review all three in **Autorizaciones**. [WSASS manual 19.10.1, pp. 9–11](https://www.arca.gob.ar/ws/WSASS/WSASS_manual.pdf#page=9).

### Production

If **Administración de Certificados Digitales** is missing, an authorized administrator can use **Nueva Relación** in the relationships administrator to select that service and the intended representative. Review, confirm and sign in again. Check pending designations if access is still missing.

In certificate administration, select the taxpayer who will hold the certificate. For a new signer use **Agregar alias**, submit the production CSR and download the certificate through **Ver**. [ARCA issuance procedure](https://www.arca.gob.ar/ws/WSAA/wsaa_obtener_certificado_produccion.pdf).

## Choose the correct relationship in production

| Need | Action by the authorized party |
|---|---|
| Portal access | In **Aceptación de Designación** check the represented party, recipient and interactive service. Accept only the intended row and keep the receipt private. This enables [interactive access](https://www.arca.gob.ar/LibrodeSueldosDigital/documentos/errores-frecuentes/Servicio_habilitacion.pdf#page=2) only. |
| Own integration | Under **Nueva Relación**, choose the represented issuer and exact **Webservice**. Select the signer’s **Computador Fiscal** by alias as representative. Review and confirm the [association](https://www.arca.gob.ar/ws/WSAA/wsaa_asociar_certificado_a_wsn_produccion.pdf). |
| Delegate a web service | The issuer’s administrator selects the intended third party as representative for that service, confirms and retains the receipt privately. |
| Receive a delegation | The recipient’s administrator accepts the pending designation. Then, in a new relationship, select the original issuer as represented party, the delegated service and the recipient’s own **Computador Fiscal**. Confirm this second association. [Delegation 1.1.0, pp. 7–13](https://www.arca.gob.ar/ws/WSAA/ADMINREL.DelegarWS.pdf#page=7). |

### Review a designation offline

The CLI uses the stage you report and the bundled catalogs. Only `delegate` takes a public service and method name. Omit tax identifiers, secrets and aliases. The output records your selection as `reported_stage` and always returns `unchecked` for `grant`.

| Example | Who acts next and what to check |
|---|---|
| `arca relationship certificates missing` | The administrator verifies the selected holder and looks up **Administración de Certificados Digitales** under **Nueva Relación**. Refer this step to an authorized administrator if required. |
| `arca relationship portal pending` | The recipient checks the entry in **Aceptación de Designación**. Leave a mismatched designation pending and contact the issuer. |
| `arca relationship delegate new wsfev1 FEParamGetTiposMonedas` | The issuer administrator checks the represented party, delegate and production service. The WSAA audience for this example is `wsfe`. |
| `arca relationship delegate accepted wsfev1 FEParamGetTiposMonedas` | The delegate administrator checks the original issuer, delegated service and their own **Computador Fiscal**. |

For `portal` and `certificates`, use `pending` to review a designation, `accepted` to sign back in and `visible` to verify interactive scope. The `delegate` stages are `new`, `pending`, `accepted` and `linked`. At `pending` the delegate administrator reviews the designation. At `linked` the operator needs explicit permission for a diagnostic read. The helper rejects public operations, writes, unconfirmed routes and unknown audiences. Grants cover the entire service. The chosen read narrows the diagnostic.

## Verify without issuing an invoice

`arca status wsfev1 FEParamGetTiposMonedas` shows bundled test evidence. To check actual access, start with the [authorized sandbox checks](security.md#run-the-read-only-checks). A public `FEDummy` reply or WSAA ticket alone cannot establish representation. For WSFE, request `FeParamGetTiposMonedas {}` and require a usable currency list without business errors. Review any events. Keep production checks offline unless the owner separately approves that specific read with matching credentials, feature `production` and builder `.production()`.

## Reconcile points of sale

**Register only with explicit approval.** The issuer first checks existing entries under **Administración de puntos de venta y domicilios**. For a necessary [new entry](https://www.arca.gob.ar/guias/paso-a-paso/Guia-Como-emito-factura-electronica-y-punto-de-venta.pdf#page=18), open **A/B/M → Agregar**, choose an unused number, registered address and [system for the issuer’s tax status and channel](https://www.arca.gob.ar/facturacion/documentos/puntos-de-venta.pdf). The guide illustrates online invoicing. For the API choose the applicable Webservices option. Review before confirming.

**Check only with issuer-read permission.** This WSFE example assumes an authorized client for the same issuer and environment.

```rust
use arca_rs::services::wsfev1::{FeParamGetPtosVenta, FePtoVentaResponse};
use arca_rs::{Client, Error};

pub async fn points(client: &Client) -> Result<Option<FePtoVentaResponse>, Error> {
    let reply = client.execute(&FeParamGetPtosVenta {}).await?;
    Ok(reply.fe_param_get_ptos_venta_result)
}
```

1. Inspect `errors` and `events` before `result_get.pto_venta`. Business errors, missing results, nil entries or empty lists are inconclusive. The [sandbox check](verification.md#issuer-configuration) returned no usable list. Never create a replacement based on a missing result.
2. Compare privately with the same issuer’s portal list or export, filtered to WSFE. Match numeric `nro` ignoring padding and check `emision_tipo` (CAE or CAEA). Flag duplicates, missing or unexpected entries, unknown flags, `bloqueado` of `S` (blocked) instead of `N`, and any `fch_baja` (deregistration date). Resolve discrepancies before use. [WSFE 4.8, pp. 117–119](https://www.arca.gob.ar/ws/documentacion/manuales/manual-desarrollador-ARCA-COMPG.pdf#page=117).
3. Other regimes have [separate queries](coverage.md), including `wsfexv1::FexGetParamPtoVenta`, `wsmtxca::ConsultarPuntosVenta` and `wsct::ConsultarPuntosVenta`. Enable `invoicing` and verify each service’s authorization.

ARCA sources accessed **2026-12-14**. Screen labels in older guides may differ.
