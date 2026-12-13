//! Explicit, authenticated read of a single non-personal reference catalog in homologación.
//! Choose a service for which the signing identity has an association (docs/sources.md).
//! With the private sandbox directory already configured, for example:
//! ```sh
//! ARCA_REFERENCE_SERVICE=wscpe cargo test --locked --no-default-features \
//!     --features agriculture --test reference reference_catalog -- --ignored --exact
//! ```
#![cfg(any(feature = "agriculture", feature = "tax"))]

use arca_rs::{Environment, Operation, services};

#[path = "../examples/support/mod.rs"]
mod support;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

// The caller selects a fixed, parameterless request before we touch credentials.
// The selector never determines an endpoint, WSAA name or taxpayer identifier.
async fn read<R: Operation>(request: R) -> Result<R::Response> {
    let client = support::sandbox()?;
    assert_eq!(client.environment(), Environment::Homologation);
    Ok(client.execute(&request).await?)
}

fn coded(code: &str, description: &str) -> bool {
    !code.trim().is_empty() && !description.trim().is_empty()
}

#[cfg(feature = "agriculture")]
macro_rules! provinces {
    ($service:ident) => {{
        let catalog = read(services::$service::ConsultarProvincias {})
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
    ($service:ident) => {{
        let catalog = read(services::$service::ConsultarProvincias {})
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
    let usable = match service.as_str() {
        #[cfg(feature = "agriculture")]
        "wscpe" => provinces!(wscpe),
        #[cfg(feature = "agriculture")]
        "wslca" => provinces!(wslca),
        #[cfg(feature = "agriculture")]
        "wslsp" => provinces!(wslsp),
        #[cfg(feature = "agriculture")]
        "wsltv" => provinces!(wsltv),
        #[cfg(feature = "agriculture")]
        "wslum" => provinces!(wslum),
        #[cfg(feature = "agriculture")]
        "wsremharina" => dispatch_provinces!(wsremharina),
        #[cfg(feature = "agriculture")]
        "wsremcarne" => dispatch_provinces!(wsremcarne),
        #[cfg(feature = "agriculture")]
        "wslpg" => {
            let catalog = read(services::wslpg::ProvinciasConsultar {})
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
            let catalog = read(services::wsremazucar::ConsultarTiposEmbalaje {})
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
        "wstabaco" => read(services::wstabaco::ConsultarTiposMercaderia {})
            .await?
            .array_tipos_mercaderia
            .codigo_descripcion
            .iter()
            .any(|row| coded(&row.codigo, &row.descripcion)),
        #[cfg(feature = "tax")]
        "wsagr" => {
            let catalog = read(services::wsagr::ConsultaCodResp {})
                .await?
                .respuesta
                .ok_or("missing code catalog")?;
            catalog.err.is_none_or(|error| error.code == 0)
                && catalog.rsp.is_some_and(|rows| rows.ws_resp.iter().any(|row| {
                    matches!(row, arca_rs::Nillable::Value(entry)
                        if coded(entry.code.as_deref().unwrap_or_default(), entry.msg.as_deref().unwrap_or_default()))
                }))
        }
        #[cfg(feature = "tax")]
        "wsccomu" => read(services::wsccomu::ConsultarEstados {})
            .await?
            .estados
            .is_some_and(|rows| {
                rows.estado
                    .iter()
                    .any(|row| !row.descripcion.trim().is_empty())
            }),
        #[cfg(feature = "tax")]
        "wsicdb" => {
            let catalog = read(services::wsicdb::ConsultarEstados {}).await?.respuesta;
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
