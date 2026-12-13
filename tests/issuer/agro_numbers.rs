//! Only sequence counters. A last-dispatch lookup would return a document.

use super::{Outcome, Probe, Result};
use arca_rs::services::{wscpe, wslca, wslpg, wslsp, wsltv, wslum};

// Synthetic selectors, independent of the issuer's actual configuration.
// One falls within NumeroSucursal, PuntoVenta and WSLPG's LpgPtoEmision.
const SAMPLE_POINT: i32 = 1;
const SAMPLE_BRANCH: i32 = 1;
// WSCPE §2.10.5 and TipoCPE, p. 212.
const ROAD_CONSIGNMENT: i16 = 74;
// Voucher examples in WSLCA §1.3, WSLSP §2.7.5, WSLTV §2.6.6 and WSLUM §2.6.10.
const SUGAR_CANE: i32 = 171;
const LIVESTOCK: i16 = 180;
const TOBACCO: &str = "150";
const MILK: i16 = 27;

// NumeroOrden (WSCPE) and NroComprobante (settlement services) use eight
// digits. An uninitialized series does not establish a previous number.
const MAX_NUMBER: i64 = 99_999_999;

fn issued(number: impl Into<i64>) -> bool {
    (1..=MAX_NUMBER).contains(&number.into())
}

macro_rules! counter {
    ($reply:ident, |$data:ident| $valid:expr) => {{
        let $data = $reply.respuesta;
        if $data.errores.is_some_and(|errors| !errors.error.is_empty()) {
            return Outcome::ServiceError;
        }
        Outcome::catalog($valid)
    }};
}

// The three WSLPG operations use the same xsd:long response field.
fn grain_counter(data: wslpg::LpgLiqUltNroOrdenReturnType) -> Outcome {
    if data.errores_formato.is_some() {
        return Outcome::FormatError;
    }
    if data.errores.is_some() {
        return Outcome::ServiceError;
    }
    Outcome::catalog(data.nro_orden.is_some_and(|number| number > 0))
}

pub(super) async fn run(probe: &mut Probe, service: &str) -> Result<()> {
    match service {
        "wscpe" => {
            probe
                .check(
                    wscpe::ConsultarUltNroOrden {
                        solicitud: wscpe::ConsultarUltNroOrdenSolicitud {
                            sucursal: SAMPLE_BRANCH,
                            tipo_cpe: ROAD_CONSIGNMENT,
                        },
                    },
                    |r| counter!(r, |data| data.nro_orden.is_some_and(issued)),
                )
                .await?;
        }
        "wslca" => {
            probe
                .check(
                    wslca::ConsultarUltimoNroComprobantePorPtoVta {
                        solicitud: wslca::ConsultarUltNroComprobantePorPtoVtaSolicitud {
                            punto_venta: SAMPLE_POINT,
                            tipo_comprobante: SUGAR_CANE,
                        },
                    },
                    |r| counter!(r, |data| issued(data.nro_comprobante)),
                )
                .await?;
        }
        "wslpg" => {
            let pto_emision = i64::from(SAMPLE_POINT);
            probe
                .check(wslpg::CgConsultarUltimoNroOrden { pto_emision }, |r| {
                    grain_counter(r.liq_ult_nro_orden_return)
                })
                .await?;
            probe
                .check(
                    wslpg::LiquidacionUltimoNroOrdenConsultar { pto_emision },
                    |r| grain_counter(r.liq_ult_nro_orden_return),
                )
                .await?;
            probe
                .check(wslpg::LsgConsultarUltimoNroOrden { pto_emision }, |r| {
                    grain_counter(r.liq_ult_nro_orden_return)
                })
                .await?;
        }
        "wslsp" => {
            probe
                .check(
                    wslsp::ConsultarUltimoNroComprobantePorPtoVta {
                        solicitud: wslsp::ConsultarUltNroComprobantePorPtoVtaSolicitud {
                            punto_venta: SAMPLE_POINT,
                            tipo_comprobante: LIVESTOCK,
                        },
                    },
                    |r| counter!(r, |data| issued(data.nro_comprobante)),
                )
                .await?;
        }
        "wsltv" => {
            probe
                .check(
                    wsltv::ConsultarUltimoComprobanteXPuntoVenta {
                        solicitud: wsltv::ConsultarUltCompXPtoVtaSolicitud {
                            punto_venta: SAMPLE_POINT,
                            tipo_comprobante: TOBACCO.into(),
                        },
                    },
                    |r| counter!(r, |data| data.nro_comprobante.is_some_and(issued)),
                )
                .await?;
        }
        "wslum" => {
            probe
                .check(
                    wslum::ConsultarUltimoNroComprobantePorPtoVta {
                        solicitud: wslum::ConsultarUltNroComprobantePorPtoVtaSolicitud {
                            punto_venta: SAMPLE_POINT,
                            tipo_comprobante: MILK,
                        },
                    },
                    |r| counter!(r, |data| issued(data.nro_comprobante)),
                )
                .await?;
        }
        _ => return Err("unsupported agricultural counter service".into()),
    }
    Ok(())
}
