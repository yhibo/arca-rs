//! Explicit, authenticated read of non-personal reference catalogs in homologación.
//! Choose a service for which the signing identity has an association (docs/sources.md).
//! With the private sandbox directory already configured, for example:
//! ```sh
//! ARCA_REFERENCE_SERVICE=wscpe cargo test --locked --no-default-features \
//!     --features agriculture --test reference reference_catalog -- --ignored --exact
//! ```
#![cfg(any(feature = "agriculture", feature = "tax", feature = "invoicing"))]

use arca_rs::{Client, Environment, Error, Operation, services};

#[path = "../examples/support/mod.rs"]
mod support;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

// Load credentials only after selecting a fixed, parameterless request.
// Keep the client for both bindings when checking the shared BFE audience.
#[derive(Default)]
struct Sandbox(Option<Client>);

impl Sandbox {
    // The selector never determines an endpoint, WSAA name or taxpayer identifier.
    async fn read<R: Operation>(&mut self, request: R) -> Result<R::Response> {
        let route = R::ROUTE;
        assert!(route.authenticated && !route.write);
        let host = route
            .service
            .sandbox
            .strip_prefix("https://")
            .and_then(|url| url.split_once('/'));
        assert!(matches!(
            host,
            Some((
                "wswhomo.afip.gov.ar"
                    | "fwshomo.afip.gov.ar"
                    | "cpea-ws-qaext.afip.gob.ar"
                    | "stable-middleware-tecno-ext.afip.gob.ar",
                _
            ))
        ));
        let client = match &self.0 {
            Some(client) => client,
            None => self.0.insert(support::sandbox()?),
        };
        assert_eq!(client.environment(), Environment::Homologation);
        // Preserve the retry advice from the WSAA specification without printing
        // the remote fault, the certificate or any service response.
        match client.execute(&request).await {
            Ok(reply) => Ok(reply),
            Err(Error::SoapFault(fault)) if fault.code() == "coe.notAuthorized" => Err(
                "WSAA authorization required. Check the service in WSASS before retrying.".into(),
            ),
            Err(Error::SoapFault(fault)) if fault.code() == "coe.alreadyAuthenticated" => {
                Err("WSAA already issued a ticket. Respect the login wait before retrying.".into())
            }
            Err(error) => Err(error.into()),
        }
    }
}

fn coded(code: &str, description: &str) -> bool {
    !code.trim().is_empty() && !description.trim().is_empty()
}

#[cfg(any(feature = "tax", feature = "invoicing"))]
fn has_entry<T>(
    rows: &[arca_rs::Nillable<T>],
    fields: impl Fn(&T) -> (Option<&str>, Option<&str>),
) -> bool {
    rows.iter().any(|row| match row {
        arca_rs::Nillable::Nil => false,
        arca_rs::Nillable::Value(entry) => {
            let (code, description) = fields(entry);
            code.zip(description).is_some_and(|(c, d)| coded(c, d))
        }
    })
}

// The four .NET currency responses use different prefixes for the same
// three fields. A populated result must not hide a nonzero business error.
#[cfg(feature = "invoicing")]
macro_rules! currencies {
    ($reply:expr, $err:ident, $result:ident, $items:ident) => {{
        let catalog = $reply.ok_or("missing currency catalog")?;
        catalog.$err.is_none_or(|error| error.err_code == 0)
            && catalog.$result.is_some_and(|rows| {
                has_entry(&rows.$items, |row| {
                    (row.mon_id.as_deref(), row.mon_ds.as_deref())
                })
            })
    }};
}

#[cfg(feature = "agriculture")]
macro_rules! provinces {
    ($sandbox:ident, $service:ident) => {{
        let catalog = $sandbox
            .read(services::$service::ConsultarProvincias {})
            .await?
            .respuesta;
        catalog.errores.is_none_or(|errors| errors.error.is_empty())
            && catalog
                .provincia
                .iter()
                .any(|row| coded(&row.codigo, &row.descripcion))
    }};
}

#[cfg(feature = "agriculture")]
macro_rules! dispatch_provinces {
    ($sandbox:ident, $service:ident) => {{
        let catalog = $sandbox
            .read(services::$service::ConsultarProvincias {})
            .await?
            .consultar_provincias_return;
        catalog.array_errores.is_none()
            && catalog.array_errores_formato.is_none()
            && catalog.array_provincias.is_some_and(|rows| {
                rows.codigo_descripcion_string
                    .iter()
                    .any(|row| coded(&row.codigo, &row.descripcion))
            })
    }};
}

#[tokio::test]
#[ignore = "requires an explicitly selected and authorized ARCA homologación service"]
async fn reference_catalog() -> Result<()> {
    let service = std::env::var("ARCA_REFERENCE_SERVICE")
        .map_err(|_| "select one authorized reference service with ARCA_REFERENCE_SERVICE")?;
    let mut sandbox = Sandbox::default();
    #[cfg(feature = "invoicing")]
    if service == "wsbfe-pair" {
        // One login. Stop on the first failure instead of retrying a rejected login.
        check_catalog(&mut sandbox, "wsbfev1").await?;
        eprintln!("checked wsbfev1");
        return check_catalog(&mut sandbox, "wsbfe").await;
    }
    check_catalog(&mut sandbox, &service).await
}

async fn check_catalog(sandbox: &mut Sandbox, service: &str) -> Result<()> {
    let usable = match service {
        #[cfg(feature = "invoicing")]
        "wsfexv1" => currencies!(
            sandbox
                .read(services::wsfexv1::FexGetParamMon {})
                .await?
                .fex_get_param_mon_result,
            fex_err,
            fex_result_get,
            cls_fex_response_mon
        ),
        #[cfg(feature = "invoicing")]
        "wsseg" => currencies!(
            sandbox
                .read(services::wsseg::SegGetParamMon {})
                .await?
                .seg_get_param_mon_result,
            seg_err,
            seg_result_get,
            cls_seg_response_mon
        ),
        #[cfg(feature = "invoicing")]
        "wsbfev1" => currencies!(
            sandbox
                .read(services::wsbfev1::BfeGetParamMon {})
                .await?
                .bfe_get_param_mon_result,
            bfe_err,
            bfe_result_get,
            cls_bfe_response_mon
        ),
        #[cfg(feature = "invoicing")]
        "wsbfe" => currencies!(
            sandbox
                .read(services::wsbfe::BfeGetParamMon {})
                .await?
                .bfe_get_param_mon_result,
            bfe_err,
            bfe_result_get,
            cls_bfe_response_mon
        ),
        #[cfg(feature = "invoicing")]
        "wsmtxca" => sandbox
            .read(services::wsmtxca::ConsultarMonedas {})
            .await?
            .array_monedas
            .codigo_descripcion
            .iter()
            .any(|row| coded(&row.codigo, &row.descripcion)),
        #[cfg(feature = "invoicing")]
        "wsct" => {
            let catalog = sandbox
                .read(services::wsct::ConsultarMonedas {})
                .await?
                .consultar_monedas_return;
            if catalog.array_errores_formato.is_some() {
                return Err("catalog format errors".into());
            }
            if catalog.array_errores.is_some() {
                return Err("catalog service errors".into());
            }
            catalog
                .array_tipos_moneda
                .ok_or("missing currency catalog")?
                .codigo_descripcion_string
                .iter()
                .any(|row| coded(&row.codigo, &row.descripcion))
        }
        #[cfg(feature = "invoicing")]
        "wscdc" => {
            let catalog = sandbox
                .read(services::wscdc::DocumentosTipoConsultar {})
                .await?
                .documentos_tipo_consultar_result
                .ok_or("missing document types")?;
            catalog.errors.is_none_or(|errors| errors.err.is_empty())
                && catalog.result_get.is_some_and(|rows| {
                    has_entry(&rows.doc_tipo, |row| {
                        (row.id.as_deref(), row.desc.as_deref())
                    })
                })
        }
        #[cfg(feature = "invoicing")]
        "wsfecred" => {
            let catalog = sandbox
                .read(services::wsfecred::ConsultarTiposMotivosRechazo {})
                .await?
                .codigo_descripcion_return;
            catalog.array_errores_formato.is_none()
                && catalog.array_codigo_descripcion.is_some_and(|rows| {
                    rows.codigo_descripcion
                        .iter()
                        .any(|row| !row.descripcion.trim().is_empty())
                })
        }
        #[cfg(feature = "invoicing")]
        "wsfecredagente" => {
            let catalog = sandbox
                .read(services::wsfecredagente::ObtenerMotivosRechazo {})
                .await?
                .resultado;
            // Manual 1.1.0 §2.4.6 permits numeric or string codes, both with descriptions.
            if catalog.errores_formato.is_some() {
                return Err("catalog format errors".into());
            }
            if catalog.errores.is_some() {
                return Err("catalog service errors".into());
            }
            let p = catalog.parametros.ok_or("missing rejection catalog")?;
            if p.parametros_tipo_codigos.is_some() || p.parametros_tipo_codigos_string.is_some() {
                return Err("codes without descriptions".into());
            }
            p.parametros_tipo_codigos_descripciones.is_some_and(|rows| {
                rows.codigo_descripcion
                    .iter()
                    .any(|row| !row.descripcion.trim().is_empty())
            }) || p
                .parametros_tipo_codigos_descripciones_string
                .is_some_and(|rows| {
                    rows.codigo_descripcion_string
                        .iter()
                        .any(|row| coded(&row.codigo, &row.descripcion))
                })
        }
        #[cfg(feature = "agriculture")]
        "wscpe" => provinces!(sandbox, wscpe),
        #[cfg(feature = "agriculture")]
        "wslca" => provinces!(sandbox, wslca),
        #[cfg(feature = "agriculture")]
        "wslsp" => provinces!(sandbox, wslsp),
        #[cfg(feature = "agriculture")]
        "wsltv" => provinces!(sandbox, wsltv),
        #[cfg(feature = "agriculture")]
        "wslum" => provinces!(sandbox, wslum),
        #[cfg(feature = "agriculture")]
        "wsremharina" => dispatch_provinces!(sandbox, wsremharina),
        #[cfg(feature = "agriculture")]
        "wsremcarne" => dispatch_provinces!(sandbox, wsremcarne),
        #[cfg(feature = "agriculture")]
        "wslpg" => {
            let catalog = sandbox
                .read(services::wslpg::ProvinciasConsultar {})
                .await?
                .provincias_return;
            catalog.errores.is_none()
                && catalog.errores_formato.is_none()
                && catalog.provincias.is_some_and(|rows| {
                    rows.codigo_descripcion
                        .iter()
                        .any(|row| coded(&row.codigo, &row.descripcion))
                })
        }
        #[cfg(feature = "agriculture")]
        "wsremazucar" => {
            let catalog = sandbox
                .read(services::wsremazucar::ConsultarTiposEmbalaje {})
                .await?
                .codigo_descripcion_return;
            catalog
                .array_errores
                .is_none_or(|errors| errors.codigo_descripcion.is_empty())
                && catalog.array_errores_formato.is_none()
                && catalog.array_codigo_descripcion.is_some_and(|rows| {
                    rows.codigo_descripcion
                        .iter()
                        .any(|row| !row.descripcion.trim().is_empty())
                })
        }
        #[cfg(feature = "agriculture")]
        "wstabaco" => sandbox
            .read(services::wstabaco::ConsultarTiposMercaderia {})
            .await?
            .array_tipos_mercaderia
            .codigo_descripcion
            .iter()
            .any(|row| coded(&row.codigo, &row.descripcion)),
        #[cfg(feature = "tax")]
        "wsagr" => {
            let catalog = sandbox
                .read(services::wsagr::ConsultaCodResp {})
                .await?
                .respuesta
                .ok_or("missing code catalog")?;
            catalog.err.is_none_or(|error| error.code == 0)
                && catalog.rsp.is_some_and(|rows| {
                    has_entry(&rows.ws_resp, |row| {
                        (row.code.as_deref(), row.msg.as_deref())
                    })
                })
        }
        #[cfg(feature = "tax")]
        "wsccomu" => sandbox
            .read(services::wsccomu::ConsultarEstados {})
            .await?
            .estados
            .is_some_and(|rows| {
                rows.estado
                    .iter()
                    .any(|row| !row.descripcion.trim().is_empty())
            }),
        #[cfg(feature = "tax")]
        "wsicdb" => {
            let catalog = sandbox
                .read(services::wsicdb::ConsultarEstados {})
                .await?
                .respuesta;
            catalog.errores.is_none_or(|errors| errors.error.is_empty())
                && catalog.estado.iter().any(|row| {
                    row.codigo_descripcion
                        .as_ref()
                        .is_some_and(|entry| coded(&entry.codigo, &entry.descripcion))
                })
        }
        _ => return Err("unsupported reference service or missing Cargo feature".into()),
    };
    assert!(usable, "catalog rejected or no usable reference data");
    Ok(())
}
