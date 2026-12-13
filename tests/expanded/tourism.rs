//! WSCT and the collective deposit agent's single reference catalog.
use super::{Outcome, Probe, Result};
use arca_rs::services::{wsct, wsfecredagente};

// The manuals publish numeric categories. Only show recognized codes when
// requested locally. Server descriptions may contain identifying details.
fn diagnostic(code: i64) {
    if std::env::var("ARCA_SHOW_CATALOG_CODES").as_deref() == Ok("1") {
        eprintln!("catalog-code {code}");
    }
}

fn tourism_error(errors: wsct::ArrayCodigosDescripcionesType) -> Outcome {
    // WSCT manual 1.6.4, pp. 14, 18 and the validation for card types.
    for row in errors.codigo_descripcion {
        if matches!(row.codigo, 100..=104 | 1200 | 5000) {
            diagnostic(row.codigo.into());
        }
    }
    Outcome::ServiceError
}

// WSCT uses the same two error arrays for all catalog replies.
macro_rules! check_list {
    ($result:expr, $field:ident, $validate:ident) => {{
        let value = $result;
        if value.array_errores_formato.is_some() {
            Outcome::FormatError
        } else if let Some(errors) = value.array_errores {
            tourism_error(errors)
        } else {
            Outcome::catalog(value.$field.is_some_and($validate))
        }
    }};
}

fn numeric(rows: wsct::ArrayCodigosDescripcionesType) -> bool {
    rows.codigo_descripcion
        .iter()
        .any(|r| !r.descripcion.trim().is_empty())
}
fn text(rows: wsct::ArrayCodigosDescripcionesStringType) -> bool {
    rows.codigo_descripcion_string
        .iter()
        .any(|r| !r.codigo.trim().is_empty() && !r.descripcion.trim().is_empty())
}

pub(super) async fn run(probe: &mut Probe, service: &str) -> Result<()> {
    if service == "wsfecredagente" {
        return probe
            .check(wsfecredagente::ObtenerMotivosRechazo {}, |r| {
                let data = r.resultado;
                if data.errores_formato.is_some() {
                    return Outcome::FormatError;
                }
                if let Some(errors) = data.errores {
                    // Agent manual 1.1.0, authentication and common validations.
                    for row in errors.codigo_descripcion {
                        if matches!(row.codigo, 500..=516 | 4001..=4009) {
                            diagnostic(row.codigo);
                        }
                    }
                    return Outcome::ServiceError;
                }
                Outcome::catalog(data.parametros.is_some_and(|p| {
                    p.parametros_tipo_codigos_descripciones.is_some_and(|rows| {
                        rows.codigo_descripcion
                            .iter()
                            .any(|r| !r.descripcion.trim().is_empty())
                    }) || p
                        .parametros_tipo_codigos_descripciones_string
                        .is_some_and(|rows| {
                            rows.codigo_descripcion_string.iter().any(|r| {
                                !r.codigo.trim().is_empty() && !r.descripcion.trim().is_empty()
                            })
                        })
                }))
            })
            .await;
    }
    if service != "wsct" {
        return Err("unsupported tourism service".into());
    }
    probe
        .check(wsct::ConsultarMonedas {}, |r| {
            check_list!(r.consultar_monedas_return, array_tipos_moneda, text)
        })
        .await?;
    probe
        .check(wsct::ConsultarPaises {}, |r| {
            check_list!(r.consultar_paises_return, array_paises, text)
        })
        .await?;
    probe
        .check(wsct::ConsultarTiposComprobantes {}, |r| {
            check_list!(
                r.consultar_tipos_comprobantes_return,
                array_tipos_comprobantes,
                numeric
            )
        })
        .await?;
    probe
        .check(wsct::ConsultarTiposDocumento {}, |r| {
            check_list!(
                r.consultar_tipos_documento_return,
                array_tipos_documento,
                numeric
            )
        })
        .await?;
    probe
        .check(wsct::ConsultarCuiTsPaises {}, |r| {
            check_list!(r.consultar_cui_ts_paises_return, array_cuit_paises, text)
        })
        .await?;
    probe
        .check(wsct::ConsultarTiposIva {}, |r| {
            check_list!(r.consultar_tipos_iva_return, array_tipos_iva, text)
        })
        .await?;
    probe
        .check(wsct::ConsultarTiposDatosAdicionales {}, |r| {
            check_list!(
                r.consultar_tipos_datos_adicionales_return,
                array_tipos_datos_adicionales,
                text
            )
        })
        .await?;
    probe
        .check(wsct::ConsultarTiposTributo {}, |r| {
            check_list!(r.consultar_tipos_tributo_return, array_tipos_tributo, text)
        })
        .await?;
    probe
        .check(wsct::ConsultarCondicionesIva {}, |r| {
            check_list!(
                r.consultar_condiciones_iva_return,
                array_condiciones_iva,
                text
            )
        })
        .await?;
    probe
        .check(wsct::ConsultarNovedades {}, |r| {
            check_list!(r.consultar_novedades_return, array_novedades, text)
        })
        .await?;
    probe
        .check(wsct::ConsultarFormasPago {}, |r| {
            check_list!(r.consultar_formas_pago_return, array_formas_pago, numeric)
        })
        .await?;
    probe
        .check(wsct::ConsultarTiposItem {}, |r| {
            check_list!(r.consultar_tipos_item_return, array_tipos_item, numeric)
        })
        .await?;
    probe
        .check(wsct::ConsultarCodigosItemTurismo {}, |r| {
            check_list!(
                r.consultar_codigos_item_turismo_return,
                array_codigos_item,
                numeric
            )
        })
        .await?;
    probe
        .check(wsct::ConsultarRelacionEmisorReceptor {}, |r| {
            check_list!(
                r.consultar_relacion_emisor_receptor_return,
                array_relaciones_emisor_receptor,
                numeric
            )
        })
        .await?;
    probe
        .check(wsct::ConsultarTiposCuenta {}, |r| {
            check_list!(r.consultar_tipos_cuenta_return, array_tipos_cuenta, numeric)
        })
        .await?;
    // WSCT manual, validation 1200.
    const DEBIT: i16 = 1;
    probe
        .check(wsct::ConsultarTiposTarjeta { forma_pago: DEBIT }, |r| {
            check_list!(
                r.consultar_tipos_tarjeta_return,
                array_tipos_tarjeta,
                numeric
            )
        })
        .await?;
    const US_DOLLAR: &str = "DOL";
    const HISTORICAL_QUOTE_DATE: &str = "2025-06-18";
    probe
        .check(
            wsct::ConsultarCotizacion {
                codigo_moneda: US_DOLLAR.into(),
                fecha_cotizacion: HISTORICAL_QUOTE_DATE.into(),
            },
            |r| {
                let data = r.consultar_cotizacion_return;
                if data.array_errores_formato.is_some() {
                    return Outcome::FormatError;
                }
                if let Some(errors) = data.array_errores {
                    return tourism_error(errors);
                }
                Outcome::catalog(data.cotizacion_moneda.is_some_and(|v| {
                    let quote = v.as_str();
                    !quote.starts_with('-') && quote.bytes().any(|b| matches!(b, b'1'..=b'9'))
                }))
            },
        )
        .await
}
