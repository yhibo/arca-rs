# Alta del firmante y verificación del emisor

[English](enrollment.md) | Español

Acordá con el titular el ambiente, el firmante, el contribuyente representado y el servicio exacto. Revisá primero las relaciones existentes. La persona autorizada opera el portal y mantiene en privado su clave fiscal y los códigos de un solo uso. La [CLI local](../tools/arca-rs-cli/README.es.md) prepara archivos sin conexión. El SDK consulta la configuración solo cuando tu aplicación lo solicita.

## Preparar el certificado

Seguí la [guía de claves y cadenas de confianza](security.md#enroll-a-dedicated-identity) en un directorio privado fuera del repositorio. Usá una clave RSA cifrada en PKCS#8 distinta por ambiente. Pasá la contraseña desde un gestor de secretos por entrada estándar. Ejecutá cada comando por separado y reemplazá los nombres de archivo localmente.

| Momento | Comando local | Control |
|---|---|---|
| Antes del alta | `arca csr SUBJECT_JSON ENCRYPTED_KEY > request.csr` | Usá una ruta de salida nueva. Si el comando terminó bien, enviá a ARCA solo el CSR. |
| Después de la descarga | `arca doctor encrypted CERT ENCRYPTED_KEY` | Tipo de clave, vigencia y coincidencia del par. Verificá aparte la [cadena del ambiente](https://www.arca.gob.ar/ws/documentacion/certificados.asp) y los permisos. |

En esta versión de desarrollo, compilá la CLI con la feature `openssl` para revisar cadenas, rotación o archivos PKCS#12. Podés usar `arca doctor --trust ENV ROOTS encrypted CERT ENCRYPTED_KEY` para comprobar la cadena local contra raíces de confianza provistas por el operador y `arca rotation ENV ROOTS CURRENT NEXT` para revisar el solapamiento. Confirmá la fuente de las raíces, la revocación y los permisos por separado. Ver la [guía de la CLI](../tools/arca-rs-cli/README.es.md).

### Homologación

1. La persona humana adhiere WSASS desde **Administrador de Relaciones de Clave Fiscal → Adherir servicio → Servicios interactivos** y vuelve a iniciar sesión. El acceso a WSASS es personal e indelegable. [Guía de adhesión 19.9.25](https://www.arca.gob.ar/ws/WSASS/WSASS_como_adherirse.pdf).
2. Para un firmante nuevo, elegí **Nuevo Certificado**, indicá un alias disponible y presentá el CSR con la CUIT de quien inició sesión. Guardá el certificado emitido en privado.
3. En **Crear Autorización a Servicio**, elegí el alias, la CUIT representada y el [servicio de WSAA](sources.md) (`wsfe` para `wsfev1`). Revisá los tres datos en **Autorizaciones**. [Manual WSASS 19.10.1, págs. 9–11](https://www.arca.gob.ar/ws/WSASS/WSASS_manual.pdf#page=9).

### Producción

Si falta **Administración de Certificados Digitales**, quien tenga facultades de administración puede entrar en **Nueva Relación** desde el Administrador de Relaciones y elegir ese servicio y el representante previsto. Revisá, confirmá y volvé a iniciar sesión. Si el acceso sigue sin aparecer, revisá las designaciones pendientes.

En la administración de certificados, elegí al contribuyente titular del certificado. Para un firmante nuevo, usá **Agregar alias**, presentá el CSR de producción y descargá el certificado desde **Ver**. [Procedimiento de emisión de ARCA](https://www.arca.gob.ar/ws/WSAA/wsaa_obtener_certificado_produccion.pdf).

## Elegir la relación correcta en producción

| Necesidad | Qué hace la persona autorizada |
|---|---|
| Acceder al portal | En **Aceptación de Designación** revisa representado, destinatario y servicio interactivo. Acepta solo la fila prevista y guarda la constancia en privado. Esto habilita únicamente el [acceso interactivo](https://www.arca.gob.ar/LibrodeSueldosDigital/documentos/errores-frecuentes/Servicio_habilitacion.pdf#page=2). |
| Integración propia | En **Nueva Relación** elige al emisor representado y el **Webservice** exacto. Selecciona como representante al **Computador Fiscal** del firmante por su alias. Revisa y confirma la [asociación](https://www.arca.gob.ar/ws/WSAA/wsaa_asociar_certificado_a_wsn_produccion.pdf). |
| Delegar un servicio web | El administrador del emisor elige al tercero acordado como representante para ese servicio, confirma y resguarda la constancia. |
| Recibir una delegación | El administrador del destinatario acepta la designación pendiente. Después crea otra relación, elige al emisor original como representado, el servicio delegado y un **Computador Fiscal** propio del destinatario. Confirma esta segunda asociación. [Delegación 1.1.0, págs. 7–13](https://www.arca.gob.ar/ws/WSAA/ADMINREL.DelegarWS.pdf#page=7). |

### Revisar una designación sin abrir el portal

La CLI solo usa la etapa que indicás y la copia local de los catálogos. Requiere el nombre público del servicio y del método únicamente para `delegate`. No pases identificadores fiscales, claves ni alias. El campo `reported_stage` registra lo que declaraste y `grant` siempre queda en `unchecked`.

| Ejemplo | Quién continúa y qué revisa |
|---|---|
| `arca relationship certificates missing` | El administrador verifica el titular seleccionado y busca **Administración de Certificados Digitales** en **Nueva Relación**. Si carece de facultades, deriva el trámite al responsable. |
| `arca relationship portal pending` | El destinatario revisa la fila en **Aceptación de Designación**. Ante diferencias de identidad o servicio deja la relación pendiente y consulta al emisor. |
| `arca relationship delegate new wsfev1 FEParamGetTiposMonedas` | El administrador del emisor coteja el representado, el tercero y el servicio de producción. La audiencia WSAA del ejemplo es `wsfe`. |
| `arca relationship delegate accepted wsfev1 FEParamGetTiposMonedas` | El administrador del tercero busca al emisor original, el servicio delegado y su propio **Computador Fiscal**. |

Para `portal` y `certificates` usá `pending` si hay una designación por revisar, `accepted` para volver a entrar y `visible` para comprobar el alcance interactivo. En `delegate` las etapas son `new`, `pending`, `accepted` y `linked`. En `pending` le toca decidir al administrador del destinatario. En `linked` el operador debe obtener autorización para la lectura de diagnóstico. Se descartan operaciones públicas, escrituras, rutas sin confirmar y audiencias desconocidas. El permiso se concede por servicio. Elegir una lectura acota el diagnóstico.

## Comprobar el acceso sin emitir comprobantes

`arca status wsfev1 FEParamGetTiposMonedas` muestra la evidencia incluida al compilar la CLI. Para comprobar el acceso real, empezá por las [pruebas autorizadas en homologación](security.md#run-the-read-only-checks). Ni la respuesta pública de `FEDummy` ni el ticket de WSAA acreditan por sí solos la representación. En WSFE, consultá `FeParamGetTiposMonedas {}` y exigí una lista de monedas utilizable sin errores de negocio. Revisá los eventos. En producción limitate a controles locales salvo autorización expresa del titular para esa lectura, con credenciales del ambiente, feature `production` y `.production()` en el constructor.

## Conciliar los puntos de venta

**El alta requiere autorización específica.** El emisor revisa primero los puntos existentes en **Administración de puntos de venta y domicilios**. Si hace falta [dar uno de alta](https://www.arca.gob.ar/guias/paso-a-paso/Guia-Como-emito-factura-electronica-y-punto-de-venta.pdf#page=18), entrá en **A/B/M → Agregar** y elegí un número libre, el domicilio registrado y el [sistema según condición fiscal y canal](https://www.arca.gob.ar/facturacion/documentos/puntos-de-venta.pdf). La guía ilustra la facturación en línea. Para la API elegí la opción de Webservices que corresponda. Revisá antes de confirmar.

**La consulta requiere permiso para leer la configuración del emisor.** Este ejemplo de WSFE presupone un cliente autorizado para el mismo emisor y ambiente.

```rust
use arca_rs::services::wsfev1::{FeParamGetPtosVenta, FePtoVentaResponse};
use arca_rs::{Client, Error};

pub async fn points(client: &Client) -> Result<Option<FePtoVentaResponse>, Error> {
    let reply = client.execute(&FeParamGetPtosVenta {}).await?;
    Ok(reply.fe_param_get_ptos_venta_result)
}
```

1. Revisá `errors` y `events` antes de `result_get.pto_venta`. Los errores de negocio, resultados ausentes, elementos nulos o listas vacías dejan la consulta inconclusa. La [prueba de homologación](verification.md#issuer-configuration) no obtuvo una lista utilizable. Nunca des de alta otro punto solo porque falte un resultado.
2. Compará en privado con la lista o exportación del portal para el mismo emisor, filtrada a WSFE. Cotejá `nro` como número sin ceros de relleno y verificá `emision_tipo` (CAE o CAEA). Marcá duplicados, faltantes, sobrantes, valores desconocidos, `bloqueado` en `S` (bloqueado) en vez de `N` y toda `fch_baja` (fecha de baja). Resolvé las diferencias antes de operar. [WSFE 4.8, págs. 117–119](https://www.arca.gob.ar/ws/documentacion/manuales/manual-desarrollador-ARCA-COMPG.pdf#page=117).
3. Otros regímenes tienen [consultas propias](coverage.md), entre ellas `wsfexv1::FexGetParamPtoVenta`, `wsmtxca::ConsultarPuntosVenta` y `wsct::ConsultarPuntosVenta`. Activá `invoicing` y verificá la autorización de cada servicio.

Fuentes de ARCA consultadas el **14/12/2026**. Los nombres de las pantallas de guías anteriores pueden variar.
