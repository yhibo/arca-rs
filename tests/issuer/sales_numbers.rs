//! Last authorized numbers only. The synthetic point of sale is fixed and may
//! be unassigned. Never use the returned number for a subsequent request.

use super::{Outcome, Probe, Result};
use arca_rs::services::{wsbfe, wsbfev1, wsct, wsfev1, wsfexv1, wsmtxca, wsseg};

const SAMPLE_POINT: i16 = 1;
// BFE and BFEv1 §2.1, SEG rule 1014, FEv1 Factura A example and
// MTXCA consultarUltimoComprobanteAutorizado example.
const FACTURA_A: i16 = 1;
// FEXv1 §2.4.4, validation 1606.
const FACTURA_E: i16 = 19;
// WSCT 1.6.4, Factura T validation and pp. 54–58.
const FACTURA_T: i16 = 195;

fn valid_number(number: i64) -> bool {
    // WSCT and MTXCA NumeroComprobanteSimpleType, BFE and SEG rule 1014,
    // FEXv1 §2.4 and FEv1 FECompUltimoAutorizado (eight digits).
    const MAX_VOUCHER_NUMBER: i64 = 99_999_999;
    (1..=MAX_VOUCHER_NUMBER).contains(&number)
}

macro_rules! last_cmp {
    ($reply:expr, $error:ident, $data:ident) => {
        match $reply {
            Some(body) if body.$error.as_ref().is_some_and(|e| e.err_code != 0) => {
                Outcome::ServiceError
            }
            Some(body) => {
                Outcome::catalog(body.$data.is_some_and(|row| valid_number(row.cbte_nro)))
            }
            None => Outcome::NoData,
        }
    };
}

pub(super) async fn run(probe: &mut Probe, service: &str) -> Result<()> {
    // The four LastCMP Auth wrappers only take the two public selectors.
    // The SDK adds its normal WSAA context when serializing the envelope.
    match service {
        "wsbfe" => {
            probe
                .check(
                    wsbfe::BfeGetLastCmp {
                        auth: wsbfe::ClsBfeLastCmp {
                            pto_venta: SAMPLE_POINT.into(),
                            tipo_cbte: FACTURA_A,
                        },
                    },
                    |r| last_cmp!(r.bfe_get_last_cmp_result, bfe_err, bfe_result_last_cmp),
                )
                .await
        }
        "wsbfev1" => {
            probe
                .check(
                    wsbfev1::BfeGetLastCmp {
                        auth: wsbfev1::ClsBfeLastCmp {
                            pto_venta: SAMPLE_POINT.into(),
                            tipo_cbte: FACTURA_A,
                        },
                    },
                    |r| last_cmp!(r.bfe_get_last_cmp_result, bfe_err, bfe_result_last_cmp),
                )
                .await
        }
        "wsseg" => {
            probe
                .check(
                    wsseg::SegGetLastCmp {
                        auth: wsseg::ClsSegLastCmp {
                            pto_venta: SAMPLE_POINT.into(),
                            tipo_cbte: FACTURA_A,
                        },
                    },
                    |r| last_cmp!(r.seg_get_last_cmp_result, seg_err, seg_result_last_cmp),
                )
                .await
        }
        "wsfexv1" => {
            probe
                .check(
                    wsfexv1::FexGetLastCmp {
                        auth: wsfexv1::ClsFexLastCmp {
                            pto_venta: SAMPLE_POINT.into(),
                            cbte_tipo: FACTURA_E,
                        },
                    },
                    |r| last_cmp!(r.fex_get_last_cmp_result, fex_err, fex_result_last_cmp),
                )
                .await
        }
        "wsct" => {
            probe
                .check(
                    wsct::ConsultarUltimoComprobanteAutorizado {
                        codigo_tipo_comprobante: FACTURA_T,
                        numero_punto_venta: SAMPLE_POINT,
                    },
                    |r| {
                        let data = r.consultar_ultimo_comprobante_autorizado_return;
                        if data.array_errores_formato.is_some() {
                            return Outcome::FormatError;
                        }
                        if data.array_errores.is_some() {
                            return Outcome::ServiceError;
                        }
                        Outcome::catalog(data.numero_comprobante.is_some_and(valid_number))
                    },
                )
                .await
        }
        "wsmtxca" => {
            probe
                .check(
                    wsmtxca::ConsultarUltimoComprobanteAutorizado {
                        consulta_ultimo_comprobante_autorizado_request:
                            wsmtxca::ConsultaUltimoComprobanteAutorizadoRequestType {
                                codigo_tipo_comprobante: FACTURA_A,
                                numero_punto_venta: SAMPLE_POINT.into(),
                            },
                    },
                    |r| {
                        if r.array_errores.is_some() {
                            return Outcome::ServiceError;
                        }
                        Outcome::catalog(r.numero_comprobante.is_some_and(valid_number))
                    },
                )
                .await
        }
        "wsfev1" => {
            probe
                .check(
                    wsfev1::FeCompUltimoAutorizado {
                        pto_vta: SAMPLE_POINT.into(),
                        cbte_tipo: FACTURA_A.into(),
                    },
                    |r| {
                        let Some(data) = r.fe_comp_ultimo_autorizado_result else {
                            return Outcome::NoData;
                        };
                        if data.errors.is_some_and(|errors| !errors.err.is_empty()) {
                            return Outcome::ServiceError;
                        }
                        Outcome::catalog(
                            data.pto_vta == i32::from(SAMPLE_POINT)
                                && data.cbte_tipo == i32::from(FACTURA_A)
                                && valid_number(data.cbte_nro.into()),
                        )
                    },
                )
                .await
        }
        _ => Err("unsupported issuer numbering service".into()),
    }
}
