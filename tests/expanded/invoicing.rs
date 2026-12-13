//! Fixed requests for general invoice catalogs. No voucher numbers, parties,
//! points of sale or issuer-specific activity lists enter the probes.

use super::{Outcome, Probe, Result};
use arca_rs::Nillable;
use arca_rs::services::{wsbfe, wsbfev1, wscdc, wsfecred, wsfexv1, wsmtxca, wsseg};

// MTXCA's consultarCondicionesIVAReceptor example uses Factura A (1).
// BFE and SEG take its class letter instead of the voucher type.
const FACTURA_A: i16 = 1;
const CLASS_A: &str = "A";
const USD: &str = "DOL";
// Fixed historical Wednesday so the query doesn't depend on today's trading
// calendar. SEG §2.7 and FEX §2.19 use YYYYMMDD. MTXCA uses an XML date.
const RATE_DAY: &str = "20250604";
const RATE_DAY_ISO: &str = "2025-06-04";

fn compact_day(date: &str) -> bool {
    date.len() == "YYYYMMDD".len() && date.bytes().all(|b| b.is_ascii_digit())
}

fn present(value: Option<&str>) -> bool {
    value.is_some_and(|s| !s.trim().is_empty())
}

// Only for values already validated as Decimal or FixedDecimal. A nonzero
// exponent cannot turn a zero significand into a positive exchange rate.
fn positive(amount: &str) -> bool {
    let significand = amount.split_once(['e', 'E']).map_or(amount, |(s, _)| s);
    !significand.starts_with('-') && significand.bytes().any(|b| matches!(b, b'1'..=b'9'))
}

fn has_row<T>(items: &[Nillable<T>], valid: impl Fn(&T) -> bool) -> bool {
    items
        .iter()
        .any(|item| matches!(item, Nillable::Value(row) if valid(row)))
}

// The three .NET families have structurally equivalent error and data
// wrappers, but distinct types. The error field takes priority over data.
macro_rules! result {
    ($reply:expr, $error:ident, $data:ident, |$value:ident| $test:expr) => {{
        match $reply {
            Some(body) if body.$error.as_ref().is_some_and(|e| e.err_code != 0) => {
                Outcome::ServiceError
            }
            Some(body) => Outcome::catalog(body.$data.is_some_and(|$value| $test)),
            None => Outcome::catalog(false),
        }
    }};
}

macro_rules! rows {
    (bfe, $reply:expr, $field:ident, $test:expr) => {
        result!($reply, bfe_err, bfe_result_get, |data| has_row(
            &data.$field,
            $test
        ))
    };
    (seg, $reply:expr, $field:ident, $test:expr) => {
        result!($reply, seg_err, seg_result_get, |data| has_row(
            &data.$field,
            $test
        ))
    };
    (fex, $reply:expr, $field:ident, $test:expr) => {
        result!($reply, fex_err, fex_result_get, |data| has_row(
            &data.$field,
            $test
        ))
    };
    (cdc, $reply:expr, $field:ident, $test:expr) => {{
        match $reply {
            Some(body) if body.errors.as_ref().is_some_and(|e| !e.err.is_empty()) => {
                Outcome::ServiceError
            }
            Some(body) => Outcome::catalog(
                body.result_get
                    .is_some_and(|data| has_row(&data.$field, $test)),
            ),
            None => Outcome::catalog(false),
        }
    }};
}

fn mtxca(list: wsmtxca::ArrayCodigosDescripcionesType) -> Outcome {
    Outcome::catalog(
        list.codigo_descripcion
            .iter()
            .any(|row| !row.descripcion.trim().is_empty()),
    )
}

fn credit(list: wsfecred::ConsultarCodigoDescripcionReturnType) -> Outcome {
    if list.array_errores_formato.is_some() {
        return Outcome::FormatError;
    }
    Outcome::catalog(list.array_codigo_descripcion.is_some_and(|items| {
        items
            .codigo_descripcion
            .iter()
            .any(|row| !row.descripcion.trim().is_empty())
    }))
}

pub(super) async fn run(probe: &mut Probe, service: &str) -> Result<()> {
    match service {
        "wsbfe" => {
            probe
                .check(wsbfe::BfeGetParamTipoDoc {}, |r| {
                    rows!(
                        bfe,
                        r.bfe_get_param_tipo_doc_result,
                        cls_bfe_response_tipo_doc,
                        |row| row.doc_id >= 0 && present(row.doc_ds.as_deref())
                    )
                })
                .await?;
            probe
                .check(wsbfe::BfeGetParamTipoIva {}, |r| {
                    rows!(
                        bfe,
                        r.bfe_get_param_tipo_iva_result,
                        cls_bfe_response_tipo_iva,
                        |row| row.iva_id >= 0 && present(row.iva_ds.as_deref())
                    )
                })
                .await?;
            probe
                .check(wsbfe::BfeGetParamTipoCbte {}, |r| {
                    rows!(
                        bfe,
                        r.bfe_get_param_tipo_cbte_result,
                        cls_bfe_response_tipo_cbte,
                        |row| row.cbte_id >= 0 && present(row.cbte_ds.as_deref())
                    )
                })
                .await?;
            probe
                .check(wsbfe::BfeGetParamZonas {}, |r| {
                    rows!(
                        bfe,
                        r.bfe_get_param_zonas_result,
                        cls_bfe_response_zon,
                        |row| row.zon_id >= 0 && present(row.zon_ds.as_deref())
                    )
                })
                .await?;
            probe
                .check(wsbfe::BfeGetParamUMed {}, |r| {
                    rows!(
                        bfe,
                        r.bfe_get_param_u_med_result,
                        cls_bfe_response_u_med,
                        |row| row.umed_id >= 0 && present(row.umed_ds.as_deref())
                    )
                })
                .await?;
            probe
                .check(wsbfe::BfeGetParamNcm {}, |r| {
                    rows!(
                        bfe,
                        r.bfe_get_param_ncm_result,
                        cls_bfe_response_ncm,
                        |row| present(row.ncm_codigo.as_deref()) && present(row.ncm_ds.as_deref())
                    )
                })
                .await?;
            probe
                .check(
                    wsbfe::BfeGetParamCondicionIvaReceptor {
                        clase_cmp: Some(CLASS_A.into()),
                    },
                    |r| {
                        rows!(
                            bfe,
                            r.bfe_get_param_condicion_iva_receptor_result,
                            cls_bfe_response_condicion_iva_receptor,
                            |row| row.id > 0 && present(row.desc.as_deref())
                        )
                    },
                )
                .await?;
            probe
                .check(
                    wsbfe::BfeGetCotizacion {
                        mon_id: Some(USD.into()),
                        fch_cotiz: None,
                    },
                    |r| {
                        let result = r.bfe_get_cotizacion_result;
                        if let Some(err) = result.as_ref().and_then(|v| v.bfe_err.as_ref())
                            && matches!(err.err_code, 500..=502)
                        {
                            super::diagnostic(err.err_code.into());
                        }
                        result!(result, bfe_err, bfe_result_get, |quote| quote
                            .mon_id
                            .as_deref()
                            == Some(USD)
                            && positive(quote.mon_cotiz.as_str())
                            && quote.fch_cotiz.as_deref().is_some_and(compact_day))
                    },
                )
                .await?;
        }
        "wsbfev1" => {
            probe
                .check(wsbfev1::BfeGetParamTipoDoc {}, |r| {
                    rows!(
                        bfe,
                        r.bfe_get_param_tipo_doc_result,
                        cls_bfe_response_tipo_doc,
                        |row| row.doc_id >= 0 && present(row.doc_ds.as_deref())
                    )
                })
                .await?;
            probe
                .check(wsbfev1::BfeGetParamTipoIva {}, |r| {
                    rows!(
                        bfe,
                        r.bfe_get_param_tipo_iva_result,
                        cls_bfe_response_tipo_iva,
                        |row| row.iva_id >= 0 && present(row.iva_ds.as_deref())
                    )
                })
                .await?;
            probe
                .check(wsbfev1::BfeGetParamTipoCbte {}, |r| {
                    rows!(
                        bfe,
                        r.bfe_get_param_tipo_cbte_result,
                        cls_bfe_response_tipo_cbte,
                        |row| row.cbte_id >= 0 && present(row.cbte_ds.as_deref())
                    )
                })
                .await?;
            probe
                .check(wsbfev1::BfeGetParamZonas {}, |r| {
                    rows!(
                        bfe,
                        r.bfe_get_param_zonas_result,
                        cls_bfe_response_zon,
                        |row| row.zon_id >= 0 && present(row.zon_ds.as_deref())
                    )
                })
                .await?;
            probe
                .check(wsbfev1::BfeGetParamUMed {}, |r| {
                    rows!(
                        bfe,
                        r.bfe_get_param_u_med_result,
                        cls_bfe_response_u_med,
                        |row| row.umed_id >= 0 && present(row.umed_ds.as_deref())
                    )
                })
                .await?;
            probe
                .check(wsbfev1::BfeGetParamNcm {}, |r| {
                    rows!(
                        bfe,
                        r.bfe_get_param_ncm_result,
                        cls_bfe_response_ncm,
                        |row| present(row.ncm_codigo.as_deref()) && present(row.ncm_ds.as_deref())
                    )
                })
                .await?;
            probe
                .check(wsbfev1::BfeGetParamTipoOpc {}, |r| {
                    rows!(
                        bfe,
                        r.bfe_get_param_tipo_opc_result,
                        cls_bfe_response_opc,
                        |row| present(row.opc_id.as_deref()) && present(row.opc_ds.as_deref())
                    )
                })
                .await?;
            probe
                .check(
                    wsbfev1::BfeGetParamCondicionIvaReceptor {
                        clase_cmp: Some(CLASS_A.into()),
                    },
                    |r| {
                        rows!(
                            bfe,
                            r.bfe_get_param_condicion_iva_receptor_result,
                            cls_bfe_response_condicion_iva_receptor,
                            |row| row.id > 0 && present(row.desc.as_deref())
                        )
                    },
                )
                .await?;
            probe
                .check(
                    wsbfev1::BfeGetCotizacion {
                        mon_id: Some(USD.into()),
                        fch_cotiz: Some(RATE_DAY.into()),
                    },
                    |r| {
                        result!(
                            r.bfe_get_cotizacion_result,
                            bfe_err,
                            bfe_result_get,
                            |quote| quote.mon_id.as_deref() == Some(USD)
                                && positive(quote.mon_cotiz.as_str())
                                && quote.fch_cotiz.as_deref() == Some(RATE_DAY)
                        )
                    },
                )
                .await?;
        }
        "wsseg" => {
            probe
                .check(wsseg::SegGetParamTipoDoc {}, |r| {
                    rows!(
                        seg,
                        r.seg_get_param_tipo_doc_result,
                        cls_seg_response_tipo_doc,
                        |row| row.doc_id >= 0 && present(row.doc_ds.as_deref())
                    )
                })
                .await?;
            probe
                .check(wsseg::SegGetParamTipoIva {}, |r| {
                    rows!(
                        seg,
                        r.seg_get_param_tipo_iva_result,
                        cls_seg_response_tipo_iva,
                        |row| row.iva_id >= 0 && present(row.iva_ds.as_deref())
                    )
                })
                .await?;
            probe
                .check(wsseg::SegGetParamTipoCbte {}, |r| {
                    rows!(
                        seg,
                        r.seg_get_param_tipo_cbte_result,
                        cls_seg_response_tipo_cbte,
                        |row| row.cbte_id >= 0 && present(row.cbte_ds.as_deref())
                    )
                })
                .await?;
            probe
                .check(
                    wsseg::SegGetCondicionIvaReceptor {
                        clase_cmp: Some(CLASS_A.into()),
                    },
                    |r| {
                        rows!(
                            seg,
                            r.seg_get_condicion_iva_receptor_result,
                            cls_seg_response_condicion_iva_receptor,
                            |row| row.id > 0 && present(row.desc.as_deref())
                        )
                    },
                )
                .await?;
            probe
                .check(
                    wsseg::SegGetParamCtz {
                        mon_id: Some(USD.into()),
                        fch_cotiz: Some(RATE_DAY.into()),
                    },
                    |r| {
                        result!(
                            r.seg_get_param_ctz_result,
                            seg_err,
                            seg_result_get,
                            |quote| quote.mon_id.as_deref() == Some(USD)
                                && positive(quote.mon_cotiz.as_str())
                                && quote.fch_cotiz.as_deref() == Some(RATE_DAY)
                        )
                    },
                )
                .await?;
        }
        "wsfexv1" => {
            probe
                .check(wsfexv1::FexGetParamCbteTipo {}, |r| {
                    rows!(
                        fex,
                        r.fex_get_param_cbte_tipo_result,
                        cls_fex_response_cbte_tipo,
                        |row| row.cbte_id >= 0 && present(row.cbte_ds.as_deref())
                    )
                })
                .await?;
            probe
                .check(wsfexv1::FexGetParamTipoExpo {}, |r| {
                    rows!(
                        fex,
                        r.fex_get_param_tipo_expo_result,
                        cls_fex_response_tex,
                        |row| row.tex_id >= 0 && present(row.tex_ds.as_deref())
                    )
                })
                .await?;
            probe
                .check(wsfexv1::FexGetParamIdiomas {}, |r| {
                    rows!(
                        fex,
                        r.fex_get_param_idiomas_result,
                        cls_fex_response_idi,
                        |row| row.idi_id >= 0 && present(row.idi_ds.as_deref())
                    )
                })
                .await?;
            probe
                .check(wsfexv1::FexGetParamUMed {}, |r| {
                    rows!(
                        fex,
                        r.fex_get_param_u_med_result,
                        cls_fex_response_u_med,
                        |row| row.umed_id >= 0 && present(row.umed_ds.as_deref())
                    )
                })
                .await?;
            probe
                .check(wsfexv1::FexGetParamOpcionales {}, |r| {
                    rows!(
                        fex,
                        r.fex_get_param_opcionales_result,
                        cls_fex_response_opc,
                        |row| row.opc_id >= 0 && present(row.opc_ds.as_deref())
                    )
                })
                .await?;
            probe
                .check(wsfexv1::FexGetParamIncoterms {}, |r| {
                    rows!(
                        fex,
                        r.fex_get_param_incoterms_result,
                        cls_fex_response_inc,
                        |row| present(row.inc_id.as_deref()) && present(row.inc_ds.as_deref())
                    )
                })
                .await?;
            probe
                .check(wsfexv1::FexGetParamDstPais {}, |r| {
                    rows!(
                        fex,
                        r.fex_get_param_dst_pais_result,
                        cls_fex_response_dst_pais,
                        |row| present(row.dst_codigo.as_deref()) && present(row.dst_ds.as_deref())
                    )
                })
                .await?;
            // FEX §2.12 returns country reference codes. No taxpayer is queried.
            probe
                .check(wsfexv1::FexGetParamDstCuit {}, |r| {
                    rows!(
                        fex,
                        r.fex_get_param_dst_cuit_result,
                        cls_fex_response_dst_cuit,
                        |row| row.dst_cuit > 0 && present(row.dst_ds.as_deref())
                    )
                })
                .await?;
            probe
                .check(
                    wsfexv1::FexGetParamCtz {
                        mon_id: Some(USD.into()),
                        fch_cotiz: None,
                    },
                    |r| {
                        result!(
                            r.fex_get_param_ctz_result,
                            fex_err,
                            fex_result_get,
                            |quote| positive(quote.mon_ctz.as_str())
                                && present(quote.mon_fecha.as_deref())
                        )
                    },
                )
                .await?;
            // This route exposes the decimal quote as a string in the WSDL.
            const FEX_DAY: &str = "20261209";
            probe
                .check(
                    wsfexv1::FexGetParamMonConCotizacion {
                        fecha_ctz: Some(FEX_DAY.into()),
                    },
                    |r| {
                        rows!(
                            fex,
                            r.fex_get_param_mon_con_cotizacion_result,
                            cls_fex_response_mon_con_cotizacion,
                            |row| {
                                let currency = present(row.mon_id.as_deref());
                                let date = row.fecha_ctz.as_deref() == Some(FEX_DAY);
                                let amount = row.mon_ctz.as_deref().is_some_and(|v| {
                                    v.parse::<arca_rs::FixedDecimal>()
                                        .is_ok_and(|rate| positive(rate.as_str()))
                                });
                                if std::env::var("ARCA_SHOW_CATALOG_CODES").as_deref() == Ok("1") {
                                    let comma =
                                        row.mon_ctz.as_deref().is_some_and(|v| v.contains(','));
                                    eprintln!("quote-check {currency} {date} {amount} {comma}");
                                }
                                currency && date && amount
                            }
                        )
                    },
                )
                .await?;
        }
        "wscdc" => {
            probe
                .check(wscdc::ComprobantesTipoConsultar {}, |r| {
                    rows!(
                        cdc,
                        r.comprobantes_tipo_consultar_result,
                        cbte_tipo,
                        |row| row.id > 0 && present(row.desc.as_deref())
                    )
                })
                .await?;
            probe
                .check(wscdc::ComprobantesModalidadConsultar {}, |r| {
                    rows!(
                        cdc,
                        r.comprobantes_modalidad_consultar_result,
                        fac_mod_tipo,
                        |row| present(row.cod.as_deref()) && present(row.desc.as_deref())
                    )
                })
                .await?;
            probe
                .check(wscdc::OpcionalesTipoConsultar {}, |r| {
                    let result = r.opcionales_tipo_consultar_result;
                    if let Some(errors) = result.as_ref().and_then(|v| v.errors.as_ref()) {
                        for entry in &errors.err {
                            if let Nillable::Value(row) = entry
                                && matches!(row.code, 500..=503)
                            {
                                super::diagnostic(row.code.into());
                            }
                        }
                    }
                    rows!(cdc, result, opcional_tipo, |row| present(row.id.as_deref())
                        && present(row.desc.as_deref()))
                })
                .await?;
        }
        "wsmtxca" => {
            probe
                .check(wsmtxca::ConsultarTiposComprobante {}, |r| {
                    mtxca(r.array_tipos_comprobante)
                })
                .await?;
            probe
                .check(wsmtxca::ConsultarTiposDocumento {}, |r| {
                    mtxca(r.array_tipos_documento)
                })
                .await?;
            probe
                .check(wsmtxca::ConsultarAlicuotasIva {}, |r| {
                    mtxca(r.array_alicuotas_iva)
                })
                .await?;
            probe
                .check(wsmtxca::ConsultarCondicionesIva {}, |r| {
                    mtxca(r.array_condiciones_iva)
                })
                .await?;
            probe
                .check(wsmtxca::ConsultarUnidadesMedida {}, |r| {
                    mtxca(r.array_unidades_medida)
                })
                .await?;
            probe
                .check(wsmtxca::ConsultarTiposTributo {}, |r| {
                    mtxca(r.array_tipos_tributo)
                })
                .await?;
            probe
                .check(wsmtxca::ConsultarTiposDatosAdicionales {}, |r| {
                    mtxca(r.array_tipos_datos_adicionales)
                })
                .await?;
            probe
                .check(
                    wsmtxca::ConsultarCondicionesIvaReceptor {
                        consulta_condiciones_iva_receptor_request:
                            wsmtxca::ConsultaCondicionesIvaRequestType {
                                codigo_tipo_comprobante: FACTURA_A,
                            },
                    },
                    |r| {
                        if r.array_errores.is_some() {
                            return Outcome::ServiceError;
                        }
                        r.array_condiciones_iva_receptor
                            .map_or_else(|| Outcome::catalog(false), mtxca)
                    },
                )
                .await?;
            probe
                .check(
                    wsmtxca::ConsultarCotizacionMoneda {
                        codigo_moneda: USD.into(),
                        fecha_cotizacion: RATE_DAY_ISO.into(),
                    },
                    |r| {
                        if r.array_errores.is_some() {
                            return Outcome::ServiceError;
                        }
                        Outcome::catalog(
                            r.cotizacion_moneda
                                .is_some_and(|rate| positive(rate.as_str())),
                        )
                    },
                )
                .await?;
        }
        "wsfecred" => {
            probe
                .check(wsfecred::ConsultarTiposAjustesOperacion {}, |r| {
                    credit(r.codigo_descripcion_return)
                })
                .await?;
            probe
                .check(wsfecred::ConsultarTiposFormasCancelacion {}, |r| {
                    credit(r.codigo_descripcion_return)
                })
                .await?;
            probe
                .check(wsfecred::ConsultarTiposRetenciones {}, |r| {
                    let list = r.consultar_tipos_retenciones_return;
                    if list.array_errores_formato.is_some() {
                        return Outcome::FormatError;
                    }
                    Outcome::catalog(list.array_tipos_retenciones.is_some_and(|items| {
                        items
                            .tipo_retencion
                            .iter()
                            .any(|row| !row.descripcion_jurisdiccion.trim().is_empty())
                    }))
                })
                .await?;
        }
        _ => return Err("unsupported invoicing service".into()),
    }
    Ok(())
}
