//! General dispatch and tax catalogs. No remitos, messages or taxpayer records.

use super::{Outcome, Probe, Result, coded};
use arca_rs::{
    Nillable,
    services::{wsagr, wsccomu, wsicdb, wsremazucar, wsremcarne, wsremharina, wstabaco},
};

// Flour and sugar use distinct Rust types for the same error fields.
// Sugar permits an empty error container. A populated one takes precedence
// over data even if a valid entry is present alongside it.
macro_rules! dispatch_data {
    ($reply:expr) => {{
        let data = $reply;
        if data.array_errores_formato.is_some() {
            return Outcome::FormatError;
        }
        if data
            .array_errores
            .as_ref()
            .is_some_and(|e| !e.codigo_descripcion.is_empty())
        {
            return Outcome::ServiceError;
        }
        data
    }};
}

macro_rules! dispatch_codes {
    ($data:expr) => {{
        let data = dispatch_data!($data);
        Outcome::catalog(data.array_codigo_descripcion.is_some_and(|items| {
            items
                .codigo_descripcion
                .iter()
                .any(|row| !row.descripcion.trim().is_empty())
        }))
    }};
}

fn tobacco_codes(items: wstabaco::ArrayCodigoDescripcionType) -> Outcome {
    Outcome::catalog(
        items
            .codigo_descripcion
            .iter()
            .any(|row| coded(&row.codigo, &row.descripcion)),
    )
}

fn meat_codes(
    errors: Option<wsremcarne::ArrayCodigosDescripcionesStringType>,
    items: Option<wsremcarne::ArrayCodigosDescripcionesStringType>,
) -> Outcome {
    if errors.is_some() {
        return Outcome::FormatError;
    }
    Outcome::catalog(items.is_some_and(|rows| {
        rows.codigo_descripcion_string
            .iter()
            .any(|row| coded(&row.codigo, &row.descripcion))
    }))
}

fn meat_numbers(
    errors: Option<wsremcarne::ArrayCodigosDescripcionesStringType>,
    items: Option<wsremcarne::ArrayCodigosDescripcionesType>,
) -> Outcome {
    if errors.is_some() {
        return Outcome::FormatError;
    }
    Outcome::catalog(items.is_some_and(|rows| {
        rows.codigo_descripcion
            .iter()
            .any(|row| !row.descripcion.trim().is_empty())
    }))
}

pub(super) async fn run(probe: &mut Probe, service: &str) -> Result<()> {
    match service {
        "wsremcarne" => {
            probe
                .check(wsremcarne::ConsultarGruposCarne {}, |r| {
                    let data = r.consultar_grupos_carne_return;
                    meat_codes(data.array_errores_formato, data.array_grupos_carne)
                })
                .await?;
            // WSREMCARNE 3.6, product table 1 and section 2.5.24.
            const BONE_IN_BEEF_SIDE: &str = "1";
            probe
                .check(
                    wsremcarne::ConsultarTiposCarne {
                        cod_grupo_carne: BONE_IN_BEEF_SIDE.into(),
                    },
                    |r| {
                        let data = r.consultar_tipos_carne_return;
                        if data.array_errores.is_some() {
                            return Outcome::ServiceError;
                        }
                        meat_codes(data.array_errores_formato, data.array_tipos_carne)
                    },
                )
                .await?;
            probe
                .check(wsremcarne::ConsultarTiposCategoriaEmisor {}, |r| {
                    let data = r.consultar_categorias_emisor_return;
                    meat_codes(data.array_errores_formato, data.array_categorias_emisor)
                })
                .await?;
            probe
                .check(wsremcarne::ConsultarTiposCategoriaReceptor {}, |r| {
                    let data = r.consultar_categorias_receptor_return;
                    meat_codes(data.array_errores_formato, data.array_categorias_receptor)
                })
                .await?;
            probe
                .check(wsremcarne::ConsultarTiposComprobante {}, |r| {
                    let data = r.consultar_tipos_comprobante_return;
                    meat_numbers(data.array_errores_formato, data.array_tipos_comprobante)
                })
                .await?;
            probe
                .check(wsremcarne::ConsultarTiposContingencia {}, |r| {
                    let data = r.consultar_tipos_contingencia_return;
                    meat_numbers(data.array_errores_formato, data.array_tipos_contingencia)
                })
                .await?;
            probe
                .check(wsremcarne::ConsultarTiposEstado {}, |r| {
                    let Some(data) = r.consultar_tipos_estado_return else {
                        return Outcome::NoData;
                    };
                    meat_codes(data.array_errores_formato, data.array_tipos_estado)
                })
                .await?;
        }
        "wsremharina" => {
            probe
                .check(wsremharina::ConsultarAduanas {}, |r| {
                    dispatch_codes!(r.codigo_descripcion_return)
                })
                .await?;
            probe
                .check(wsremharina::ConsultarTiposComprobante {}, |r| {
                    dispatch_codes!(r.codigo_descripcion_return)
                })
                .await?;
            probe
                .check(wsremharina::ConsultarTiposContingencia {}, |r| {
                    dispatch_codes!(r.codigo_descripcion_return)
                })
                .await?;
            probe
                .check(wsremharina::ConsultarTiposEmbalaje {}, |r| {
                    dispatch_codes!(r.codigo_descripcion_return)
                })
                .await?;
            probe
                .check(wsremharina::ConsultarTiposMercaderia {}, |r| {
                    dispatch_codes!(r.codigo_descripcion_return)
                })
                .await?;
            probe
                .check(wsremharina::ConsultarUnidadesVenta {}, |r| {
                    dispatch_codes!(r.codigo_descripcion_return)
                })
                .await?;
            probe
                .check(wsremharina::ConsultarTiposEstado {}, |r| {
                    let data = dispatch_data!(r.codigo_descripcion_return);
                    Outcome::catalog(data.array_codigo_descripcion.is_some_and(|items| {
                        items
                            .codigo_descripcion_string
                            .iter()
                            .any(|row| coded(&row.codigo, &row.descripcion))
                    }))
                })
                .await?;
            probe
                .check(wsremharina::ConsultarPaises {}, |r| {
                    let data = dispatch_data!(r.consultar_codigos_pais_return);
                    Outcome::catalog(data.array_paises.is_some_and(|items| {
                        items
                            .pais
                            .iter()
                            .any(|row| row.codigo > 0 && !row.nombre.trim().is_empty())
                    }))
                })
                .await?;
        }
        "wsremazucar" => {
            probe
                .check(wsremazucar::ConsultarAduanas {}, |r| {
                    dispatch_codes!(r.codigo_descripcion_return)
                })
                .await?;
            probe
                .check(wsremazucar::ConsultarTiposContingencia {}, |r| {
                    dispatch_codes!(r.codigo_descripcion_return)
                })
                .await?;
            probe
                .check(wsremazucar::ConsultarTiposMercaderia {}, |r| {
                    dispatch_codes!(r.codigo_descripcion_return)
                })
                .await?;
            probe
                .check(wsremazucar::ConsultarTiposTitular {}, |r| {
                    dispatch_codes!(r.codigo_descripcion_return)
                })
                .await?;
            probe
                .check(wsremazucar::ConsultarUnidadesMedida {}, |r| {
                    dispatch_codes!(r.codigo_descripcion_return)
                })
                .await?;
            probe
                .check(wsremazucar::ConsultarTiposComprobante {}, |r| {
                    let data = dispatch_data!(r.consultar_tipos_comprobante_return);
                    Outcome::catalog(data.array_tipos_comprobante.is_some_and(|items| {
                        items
                            .codigo_descripcion
                            .iter()
                            .any(|row| !row.descripcion.trim().is_empty())
                    }))
                })
                .await?;
            probe
                .check(wsremazucar::ConsultarRedesOperativasTrenes {}, |r| {
                    let data = dispatch_data!(r.codigo_descripcion_return);
                    Outcome::catalog(data.array_codigo_descripcion.is_some_and(|items| {
                        items
                            .codigo_descripcion_string
                            .iter()
                            .any(|row| coded(&row.codigo, &row.descripcion))
                    }))
                })
                .await?;
            probe
                .check(wsremazucar::ConsultarTiposEstado {}, |r| {
                    let Some(data) = r.consultar_tipos_estado_return else {
                        return Outcome::NoData;
                    };
                    let data = dispatch_data!(data);
                    Outcome::catalog(data.array_tipos_estado.is_some_and(|items| {
                        items
                            .codigo_descripcion_string
                            .iter()
                            .any(|row| coded(&row.codigo, &row.descripcion))
                    }))
                })
                .await?;
            probe
                .check(wsremazucar::ConsultarPaises {}, |r| {
                    let data = dispatch_data!(r.consultar_codigos_pais_return);
                    Outcome::catalog(data.array_paises.is_some_and(|items| {
                        items
                            .pais
                            .iter()
                            .any(|row| row.codigo > 0 && !row.nombre.trim().is_empty())
                    }))
                })
                .await?;
        }
        "wstabaco" => {
            probe
                .check(wstabaco::ConsultarTiposComprobante {}, |r| {
                    tobacco_codes(r.array_tipos_comprobante)
                })
                .await?;
            probe
                .check(wstabaco::ConsultarTiposEstadoCathe {}, |r| {
                    tobacco_codes(r.array_tipos_estado)
                })
                .await?;
            probe
                .check(
                    wstabaco::ConsultarTiposEstadoSolicitudCambioTitular {},
                    |r| tobacco_codes(r.array_tipos_estados),
                )
                .await?;
            probe
                .check(wstabaco::ConsultarTiposProductoElaborado {}, |r| {
                    tobacco_codes(r.array_tipos_producto_elaborado)
                })
                .await?;
            probe
                .check(wstabaco::ConsultarTiposResultadoDesnaturalizacion {}, |r| {
                    tobacco_codes(r.array_tipos_resultado)
                })
                .await?;
        }
        "wsagr" => {
            // WSAGR 1.0 §2.8 returns the batch size limit, never a list of taxpayers.
            probe
                .check(wsagr::ConsultaCantCuit {}, |r| {
                    let Some(data) = r.respuesta else {
                        return Outcome::NoData;
                    };
                    if data.err.is_some_and(|e| e.code != 0) {
                        return Outcome::ServiceError;
                    }
                    Outcome::catalog(data.cantidad > 0)
                })
                .await?;
            probe
                .check(wsagr::ConsultaObs {}, |r| {
                    let Some(data) = r.respuesta else {
                        return Outcome::NoData;
                    };
                    if let Some(error) = data.err.filter(|e| e.code != 0) {
                        // WSAGR §1.3, common errors.
                        if matches!(error.code, 103 | 112 | 500) {
                            super::diagnostic(error.code.into());
                        }
                        return Outcome::ServiceError;
                    }
                    Outcome::catalog(data.obs.is_some_and(|rows| {
                        rows.ws_obs.iter().any(|item| match item {
                            Nillable::Value(row) => row
                                .code
                                .as_deref()
                                .zip(row.msg.as_deref())
                                .is_some_and(|(c, d)| coded(c, d)),
                            Nillable::Nil => false,
                        })
                    }))
                })
                .await?;
        }
        "wsicdb" => {
            probe
                .check(wsicdb::ConsultarBeneficios {}, |r| {
                    let data = r.respuesta;
                    if data.errores.is_some_and(|e| !e.error.is_empty()) {
                        return Outcome::ServiceError;
                    }
                    Outcome::catalog(data.beneficio.iter().any(|row| {
                        row.codigo_descripcion
                            .as_ref()
                            .is_some_and(|entry| coded(&entry.codigo, &entry.descripcion))
                    }))
                })
                .await?;
        }
        "wsccomu" => {
            // WSCComu 1.4.0, table 1. Omitting the filter requests the publisher directory.
            probe
                .check(
                    wsccomu::ConsultarSistemasPublicadores {
                        id_sistema_publicador: None,
                    },
                    |r| {
                        Outcome::catalog(r.sistemas.is_some_and(|rows| {
                            rows.sistema
                                .iter()
                                .any(|row| row.id > 0 && !row.descripcion.trim().is_empty())
                        }))
                    },
                )
                .await?;
        }
        _ => return Err("unsupported service".into()),
    }
    Ok(())
}
