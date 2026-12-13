//! Shared agricultural reference tables, excluding issuer and settlement data.

use super::{Outcome, Probe, Result, coded};
use arca_rs::services::{wscpe, wslca, wslpg, wslsp, wsltv, wslum};

// ARCA's province list (also the locality example in WSLSP §2.7.3.3).
const BUENOS_AIRES: i16 = 1;
// WSLSP Table 8 and the bovine motives in §2.7.12.3.
const CATTLE: i32 = 1;
const BREEDING: i16 = 3;

fn optional_pair(code: Option<&str>, description: Option<&str>) -> bool {
    code.zip(description)
        .is_some_and(|(code, description)| coded(code, description))
}

// Several services declare separate types with the same respuesta/errores
// convention. WSLSP may return several species in separate arrays.
macro_rules! catalog {
    ($reply:ident, $($field:ident),+ $(,)?) => {
        catalog!($reply, |data| $(data.$field.iter().any(|row| coded(&row.codigo, &row.descripcion)))||+)
    };
    ($reply:ident, |$data:ident| $valid:expr) => {{
        let $data = $reply.respuesta;
        if $data.errores.is_some_and(|errors| !errors.error.is_empty()) {
            return Outcome::ServiceError;
        }
        Outcome::catalog($valid)
    }};
}

// WSLPG distinguishes schema errors from service errors. Never reuse a
// returned reference code as a filter when either collection is present.
macro_rules! lpg {
    ($reply:expr, $field:ident) => {
        lpg!($reply, |data| data.$field.is_some_and(|list| list
            .codigo_descripcion
            .iter()
            .any(lpg_pair)))
    };
    ($reply:expr, |$data:ident| $valid:expr) => {{
        let $data = $reply;
        if $data.errores_formato.is_some() {
            return Outcome::FormatError;
        }
        if $data.errores.is_some() {
            return Outcome::ServiceError;
        }
        Outcome::catalog($valid)
    }};
}

fn lpg_pair(row: &wslpg::LpgCodigoDescripcionType) -> bool {
    coded(&row.codigo, &row.descripcion)
}

fn first_code(list: Option<wslpg::LpgArrCodigoDescripcionType>, maximum: i64) -> Option<i64> {
    list?
        .codigo_descripcion
        .iter()
        .filter(|row| lpg_pair(row))
        .filter_map(|row| row.codigo.trim().parse().ok())
        .find(|code| (1..=maximum).contains(code))
}

async fn grain_settlement(probe: &mut Probe) -> Result<()> {
    // Restrictions of LpgCodigoGranoType and LpgActividadType in the WSDL.
    const MAX_GRAIN_CODE: i64 = 999;
    const MAX_ACTIVITY_CODE: i64 = 999_999;
    probe
        .check(wslpg::CampaniasConsultar {}, |r| {
            lpg!(r.campania_return, campanias)
        })
        .await?;
    probe
        .check(wslpg::CodigoGradoReferenciaConsultar {}, |r| {
            lpg!(r.grado_ref_return, grados_ref)
        })
        .await?;
    probe
        .check(
            wslpg::LocalidadXProvinciaConsultar {
                cod_provincia: BUENOS_AIRES.to_string(),
            },
            |r| lpg!(r.localidades_return, localidades),
        )
        .await?;
    probe
        .check(wslpg::PuertoConsultar {}, |r| {
            lpg!(r.puerto_return, puertos)
        })
        .await?;
    probe
        .check(wslpg::TipoCertificadoDepositoConsultar {}, |r| {
            lpg!(r.tipo_cert_dep_return, tipos_cert_dep)
        })
        .await?;
    probe
        .check(wslpg::TipoDeduccionConsultar {}, |r| {
            lpg!(r.tipo_deduccion_return, tipos_deduccion)
        })
        .await?;
    probe
        .check(wslpg::TipoRetencionConsultar {}, |r| {
            lpg!(r.tipo_retencion_return, tipos_retencion)
        })
        .await?;

    let mut grain = None;
    probe
        .check(wslpg::TipoGranoConsultar {}, |r| {
            lpg!(r.tipo_grano_return, |data| {
                grain = first_code(data.granos, MAX_GRAIN_CODE);
                grain.is_some()
            })
        })
        .await?;
    if let Some(cod_grano) = grain {
        probe
            .check(
                wslpg::CodigoGradoEntregadoXTipoGranoConsultar { cod_grano },
                |r| {
                    lpg!(r.grado_ent_return, |data| data.grado_ent.is_some_and(
                        |list| list
                            .grado_ent
                            .iter()
                            .any(|row| lpg_pair(&row.codigo_descripcion))
                    ))
                },
            )
            .await?;
    }

    let mut activity = None;
    probe
        .check(wslpg::TipoActividadConsultar {}, |r| {
            lpg!(r.tipo_actividad_return, |data| {
                activity = first_code(data.tipos_actividad, MAX_ACTIVITY_CODE);
                activity.is_some()
            })
        })
        .await?;
    if let Some(nro_act_liquida) = activity {
        probe
            .check(
                wslpg::TipoOperacionXActividadConsultar { nro_act_liquida },
                |r| lpg!(r.tipo_operacion_return, tipos_operacion),
            )
            .await?;
    }
    Ok(())
}

async fn livestock(probe: &mut Probe) -> Result<()> {
    probe
        .check(wslsp::ConsultarCaracteresParticipante {}, |r| {
            catalog!(r, caracter, caracter_porcino, caracter_avicola)
        })
        .await?;
    probe
        .check(wslsp::ConsultarCategorias {}, |r| {
            catalog!(r, categoria, categoria_porcina, categoria_avicola)
        })
        .await?;
    probe
        .check(
            wslsp::ConsultarCategoriasPorMotivo {
                solicitud: wslsp::ConsultarCategoriasPorMotivoSolicitud {
                    especie: CATTLE,
                    motivo: BREEDING,
                },
            },
            |r| catalog!(r, categoria),
        )
        .await?;
    probe
        .check(wslsp::ConsultarConceptosAvicola {}, |r| {
            catalog!(r, |data| data.concepto.iter().any(|row| row
                .codigo
                .is_some()
                && row
                    .descripcion
                    .as_deref()
                    .is_some_and(|text| !text.trim().is_empty())))
        })
        .await?;
    probe
        .check(wslsp::ConsultarCortes {}, |r| {
            catalog!(r, corte, corte_porcino)
        })
        .await?;
    probe
        .check(wslsp::ConsultarGastos {}, |r| catalog!(r, gasto))
        .await?;
    probe
        .check(
            wslsp::ConsultarLocalidadesPorProvincia {
                solicitud: wslsp::ConsultarLocalidadesPorProvinciaSolicitud {
                    cod_provincia: BUENOS_AIRES,
                },
            },
            |r| catalog!(r, localidad),
        )
        .await?;
    probe
        .check(wslsp::ConsultarMotivos {}, |r| {
            catalog!(r, motivo, motivo_porcino, motivo_avicola)
        })
        .await?;
    probe
        .check(wslsp::ConsultarOperaciones {}, |r| {
            catalog!(r, operacion, operacion_porcina, operacion_avicola)
        })
        .await?;
    probe
        .check(wslsp::ConsultarRazas {}, |r| {
            catalog!(r, raza, raza_porcina)
        })
        .await?;
    probe
        .check(wslsp::ConsultarTiposComprobante {}, |r| {
            catalog!(r, tipo_comprobante)
        })
        .await?;
    probe
        .check(wslsp::ConsultarTiposLiquidacion {}, |r| {
            catalog!(r, tipo_liquidacion)
        })
        .await?;
    probe
        .check(wslsp::ConsultarTributos {}, |r| {
            catalog!(r, tributo, tributo_porcino, tributo_avicola)
        })
        .await?;
    Ok(())
}

pub(super) async fn run(probe: &mut Probe, service: &str) -> Result<()> {
    match service {
        "wscpe" => {
            probe
                .check(wscpe::ConsultarCategoriasSemillas {}, |r| {
                    catalog!(r, categoria)
                })
                .await?;
            probe
                .check(wscpe::ConsultarDerivadosGranarios {}, |r| {
                    catalog!(r, |data| data
                        .derivado_granario
                        .iter()
                        .any(|row| row.codigo > 0 && !row.descripcion.trim().is_empty()))
                })
                .await?;
            probe
                .check(
                    wscpe::ConsultarLocalidadesPorProvincia {
                        solicitud: wscpe::ConsultarLocalidadesPorProvinciaSolicitud {
                            cod_provincia: BUENOS_AIRES.into(),
                        },
                    },
                    |r| catalog!(r, localidad),
                )
                .await?;
            probe
                .check(wscpe::ConsultarTiposEmbalaje {}, |r| {
                    catalog!(r, tipo_embalaje)
                })
                .await?;
            probe
                .check(wscpe::ConsultarTiposGrano {}, |r| catalog!(r, grano))
                .await?;
            probe
                .check(wscpe::ConsultarUnidadesMedida {}, |r| {
                    catalog!(r, unidad_medida)
                })
                .await?;
            probe
                .check(
                    wscpe::ConsultarVariedadesSemillas { cod_grano: None },
                    |r| catalog!(r, variedad),
                )
                .await?;
        }
        "wslca" => {
            probe
                .check(wslca::ConsultarCondicionesVenta {}, |r| {
                    catalog!(r, condicion_venta)
                })
                .await?;
            probe
                .check(
                    wslca::ConsultarLocalidadesPorProvincia {
                        solicitud: wslca::ConsultarLocalidadesPorProvinciaSolicitud {
                            cod_provincia: BUENOS_AIRES.into(),
                        },
                    },
                    |r| catalog!(r, localidad),
                )
                .await?;
            probe
                .check(wslca::ConsultarMediosPago {}, |r| catalog!(r, medio_pago))
                .await?;
            probe
                .check(wslca::ConsultarOtrosConceptos {}, |r| catalog!(r, concepto))
                .await?;
            probe
                .check(wslca::ConsultarTiposComprobante {}, |r| {
                    catalog!(r, tipo_comprobante)
                })
                .await?;
            probe
                .check(wslca::ConsultarTributos {}, |r| catalog!(r, tributo))
                .await?;
        }
        "wslpg" => grain_settlement(probe).await?,
        "wslsp" => livestock(probe).await?,
        "wsltv" => {
            probe
                .check(wsltv::ConsultarCondicionesVenta {}, |r| {
                    catalog!(r, condicion_venta)
                })
                .await?;
            probe
                .check(wsltv::ConsultarRetencionesTabacaleras {}, |r| {
                    catalog!(r, retencion)
                })
                .await?;
            probe
                .check(wsltv::ConsultarTributos {}, |r| {
                    catalog!(r, |data| data.tributo.iter().any(|row| optional_pair(
                        row.codigo.as_deref(),
                        row.descripcion.as_deref()
                    )))
                })
                .await?;
            probe
                .check(wsltv::ConsultarVariedadesClasesTabaco {}, |r| {
                    catalog!(r, |data| data.variedad.iter().any(|row| optional_pair(
                        row.codigo.as_deref(),
                        row.descripcion.as_deref()
                    ) && row
                        .clase
                        .iter()
                        .any(|class| coded(&class.codigo, &class.descripcion))))
                })
                .await?;
        }
        "wslum" => {
            probe
                .check(wslum::ConsultarBonificacionesPenalizaciones {}, |r| {
                    catalog!(r, |data| data.tipo.iter().any(|row| optional_pair(
                        row.codigo.as_deref(),
                        row.descripcion.as_deref()
                    )))
                })
                .await?;
            probe
                .check(
                    wslum::ConsultarLocalidadesPorProvincia {
                        solicitud: wslum::ConsultarLocalidadesPorProvinciaSolicitud {
                            cod_provincia: BUENOS_AIRES,
                        },
                    },
                    |r| catalog!(r, localidad),
                )
                .await?;
            probe
                .check(wslum::ConsultarOtrosImpuestos {}, |r| {
                    catalog!(r, otro_impuesto)
                })
                .await?;
        }
        _ => return Err("unsupported grain service".into()),
    }
    Ok(())
}
