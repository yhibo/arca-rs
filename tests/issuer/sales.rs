//! Issuer configuration and last request identifiers in homologación.
//! A listed point of sale can be blocked or inactive. Never reuse its number.

use super::{Outcome, Probe, Result};
use arca_rs::Nillable;
use arca_rs::services::{wsbfe, wsbfev1, wsct, wsfexv1, wsmtxca, wsseg};

// The .NET bindings use distinct response types with the same error semantics.
// An error invalidates any accompanying data, even a well-formed identifier.
macro_rules! inspect {
    ($reply:expr, $error:ident, $data:ident, $valid:expr) => {
        match $reply {
            Some(body) if body.$error.as_ref().is_some_and(|e| e.err_code != 0) => {
                Outcome::ServiceError
            }
            Some(body) => Outcome::catalog(body.$data.is_some_and($valid)),
            None => Outcome::NoData,
        }
    };
}

// The WSCT and MTXCA SiNoSimpleType tables specify S/N. The point-of-sale
// descriptions and MTXCA examples also show Si/No.
fn valid_point(number: i32, blocked: &str) -> bool {
    number > 0 && matches!(blocked, "S" | "N" | "Si" | "No")
}

fn mtxca_points(list: wsmtxca::ArrayPuntosVentaType) -> Outcome {
    Outcome::catalog(
        list.punto_venta
            .iter()
            .any(|p| valid_point(p.numero_punto_venta, &p.bloqueado)),
    )
}

pub(super) async fn run(probe: &mut Probe, service: &str) -> Result<()> {
    // Validation 1014 requires positive request IDs in BFE, BFEv1 and SEG.
    // The FEXv1 manual explicitly permits zero for the same field.
    match service {
        "wsbfe" => {
            probe
                .check(wsbfe::BfeGetLastId {}, |r| {
                    inspect!(r.bfe_get_last_id_result, bfe_err, bfe_result_get, |item| {
                        item.id > 0
                    })
                })
                .await?;
        }
        "wsbfev1" => {
            probe
                .check(wsbfev1::BfeGetLastId {}, |r| {
                    inspect!(r.bfe_get_last_id_result, bfe_err, bfe_result_get, |item| {
                        item.id > 0
                    })
                })
                .await?;
        }
        "wsseg" => {
            probe
                .check(wsseg::SegGetLastId {}, |r| {
                    inspect!(r.seg_get_last_id_result, seg_err, seg_result_get, |item| {
                        item.id > 0
                    })
                })
                .await?;
        }
        "wsfexv1" => {
            probe
                .check(wsfexv1::FexGetLastId {}, |r| {
                    inspect!(r.fex_get_last_id_result, fex_err, fex_result_get, |item| {
                        item.id >= 0
                    })
                })
                .await?;
            probe
                .check(wsfexv1::FexGetParamActividades {}, |r| {
                    inspect!(
                        r.fex_get_param_actividades_result,
                        fex_err,
                        fex_result_get,
                        |list| {
                            list.cls_fex_response_actividad_tipo.iter().any(|item| {
                                matches!(item, Nillable::Value(row)
                                    if row.id > 0
                                    && row.desc.as_deref().is_some_and(|s| !s.trim().is_empty()))
                            })
                        }
                    )
                })
                .await?;
            probe
                .check(wsfexv1::FexGetParamPtoVenta {}, |r| {
                    inspect!(
                        r.fex_get_param_pto_venta_result,
                        fex_err,
                        fex_result_get,
                        |list| {
                            list.cls_fex_response_pto_venta.iter().any(|item| {
                                matches!(item, Nillable::Value(row)
                                    if row.pve_nro > 0
                                    && matches!(row.pve_bloqueado.as_deref(), Some("S" | "N")))
                            })
                        }
                    )
                })
                .await?;
        }
        "wsct" => {
            probe
                .check(wsct::ConsultarPuntosVenta {}, |r| {
                    let data = r.consultar_puntos_venta_return;
                    if data.array_errores_formato.is_some() {
                        return Outcome::FormatError;
                    }
                    if data.array_errores.is_some() {
                        return Outcome::ServiceError;
                    }
                    Outcome::catalog(data.array_puntos_venta.is_some_and(|list| {
                        list.punto_venta
                            .iter()
                            .any(|p| valid_point(p.numero_punto_venta.into(), &p.bloqueado))
                    }))
                })
                .await?;
        }
        "wsmtxca" => {
            probe
                .check(wsmtxca::ConsultarPuntosVenta {}, |r| {
                    mtxca_points(r.array_puntos_venta)
                })
                .await?;
            probe
                .check(wsmtxca::ConsultarPuntosVentaCae {}, |r| {
                    mtxca_points(r.array_puntos_venta)
                })
                .await?;
            probe
                .check(wsmtxca::ConsultarPuntosVentaCaea {}, |r| {
                    mtxca_points(r.array_puntos_venta)
                })
                .await?;
            probe
                .check(wsmtxca::ConsultarActividadesVigentes {}, |r| {
                    if r.array_errores.is_some() {
                        return Outcome::ServiceError;
                    }
                    Outcome::catalog(r.array_actividades.is_some_and(|list| {
                        list.actividad
                            .iter()
                            .any(|row| row.codigo > 0 && !row.descripcion.trim().is_empty())
                    }))
                })
                .await?;
        }
        _ => return Err("unsupported issuer sales service".into()),
    }
    Ok(())
}
