//! Issuer configuration only. No settlement, dispatch or counterparty lookups.

use super::{Outcome, Probe, Result};
use arca_rs::services::{wslca, wslpg, wslsp, wsltv, wslum, wsremazucar, wsremcarne, wsremharina};

// These services share the same fields but have separate generated types.
// A point's description can contain an address. Validate it only in memory.
macro_rules! sales_points {
    ($reply:expr) => {{
        let data = $reply.respuesta;
        if data.errores.is_some_and(|errors| !errors.error.is_empty()) {
            return Outcome::ServiceError;
        }
        Outcome::catalog(data.punto_venta.iter().any(|point| {
            point.codigo.trim().parse::<u32>().is_ok_and(|id| id > 0)
                && !point.descripcion.trim().is_empty()
        }))
    }};
}

macro_rules! dispatch_points {
    ($reply:expr) => {{
        let data = $reply.consultar_puntos_emision_return;
        if data.array_errores_formato.is_some() {
            return Outcome::FormatError;
        }
        // WSREMAZUCAR allows an empty service error container.
        if data
            .array_errores
            .is_some_and(|errors| !errors.codigo_descripcion.is_empty())
        {
            return Outcome::ServiceError;
        }
        Outcome::catalog(data.array_puntos_emision.is_some_and(|points| {
            points
                .codigo_descripcion
                .iter()
                .any(|point| point.codigo > 0 && !point.descripcion.trim().is_empty())
        }))
    }};
}

pub(super) async fn run(probe: &mut Probe, service: &str) -> Result<()> {
    match service {
        "wslca" => {
            probe
                .check(wslca::ConsultarPuntosVenta {}, |r| sales_points!(r))
                .await?;
        }
        "wslpg" => {
            probe
                .check(wslpg::TipoActividadRepresentadoConsultar {}, |r| {
                    let data = r.tipo_actividad_return;
                    if data.errores_formato.is_some() {
                        return Outcome::FormatError;
                    }
                    if data.errores.is_some() {
                        return Outcome::ServiceError;
                    }
                    Outcome::catalog(data.tipos_actividad.is_some_and(|activities| {
                        activities.codigo_descripcion.iter().any(|activity| {
                            !activity.codigo.trim().is_empty()
                                && !activity.descripcion.trim().is_empty()
                        })
                    }))
                })
                .await?;
        }
        "wslsp" => {
            probe
                .check(wslsp::ConsultarPuntosVenta {}, |r| sales_points!(r))
                .await?;
        }
        "wsltv" => {
            probe
                .check(wsltv::ConsultarPuntosVentas {}, |r| sales_points!(r))
                .await?;
        }
        "wslum" => {
            probe
                .check(wslum::ConsultarPuntosVenta {}, |r| sales_points!(r))
                .await?;
        }
        "wsremazucar" => {
            probe
                .check(wsremazucar::ConsultarPuntosEmision {}, |r| {
                    dispatch_points!(r)
                })
                .await?;
        }
        "wsremcarne" => {
            probe
                .check(wsremcarne::ConsultarPuntosEmision {}, |r| {
                    dispatch_points!(r)
                })
                .await?;
        }
        "wsremharina" => {
            probe
                .check(wsremharina::ConsultarPuntosEmision {}, |r| {
                    dispatch_points!(r)
                })
                .await?;
        }
        _ => return Err("unsupported agricultural issuer service".into()),
    }
    Ok(())
}
