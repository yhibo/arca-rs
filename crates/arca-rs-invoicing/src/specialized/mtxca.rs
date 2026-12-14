//! MTXCA ordinary A/B invoices and VAT-only adjustments. The input is
//! the original service record. Explicitly verify permitted units, GTIN
//! registration, buyer status and series against ARCA's catalogs.

use super::{
    Amount, Error, Prepared, Scope, currency, fixed, included_vat, iso, issuer, line_total,
    numeric_code, optional, series, text,
};
use crate::Decision;
use crate::VatRate;
use arca_rs::{Cuit, services::wsmtxca as ws};
use std::collections::BTreeMap;
use time::{Date, PrimitiveDateTime, macros::format_description};

const ADJUSTMENT_GTIN: &str = "7790001001139"; // Rules 522–531.
const UNITS: i16 = 7;
const MAX_PACK_UNITS: i32 = 999_999;
const GOODS_WINDOW: i64 = 5;
const SERVICES_WINDOW: i64 = 10;
const CAEA_REPORT_DAYS: i64 = 8;

/// Check length and GS1 modulo-10 check digit for GTIN-8, -12 or -13.
/// This does not establish ownership or registration.
#[must_use]
pub fn valid_gtin(s: &str) -> bool {
    if !matches!(s.len(), 8 | 12 | 13)
        || !s.bytes().all(|b| b.is_ascii_digit())
        || s.bytes().all(|b| b == b'0')
    {
        return false;
    }
    let sum: u32 = s
        .bytes()
        .rev()
        .enumerate()
        .map(|(i, b)| u32::from(b - b'0') * if i % 2 == 0 { 1 } else { 3 })
        .sum();
    sum.is_multiple_of(10)
}

fn rate(code: i16) -> Result<VatRate, Error> {
    match code {
        3 => Ok(VatRate::Zero),
        4 => Ok(VatRate::Percent10_5),
        5 => Ok(VatRate::Percent21),
        6 => Ok(VatRate::Percent27),
        8 => Ok(VatRate::Percent5),
        9 => Ok(VatRate::Percent2_5),
        _ => Err(Error::new(
            "codigoCondicionIVA",
            "expected a supported VAT rate",
        )),
    }
}

fn line(item: &ws::ItemType, a: bool, adjustment: bool) -> Result<(Amount, Amount), Error> {
    text(Some(&item.descripcion), 4000, "descripcion")?;
    if item.codigo.as_ref().is_some_and(|s| s.chars().count() > 50) {
        return Err(Error::new("codigo", "at most 50 characters"));
    }
    let gross = fixed(&item.importe_item, "importeItem")?;
    let tax = if adjustment {
        if item.unidades_mtx != Some(1)
            || item.codigo_mtx.as_deref() != Some(ADJUSTMENT_GTIN)
            || item.codigo_unidad_medida != UNITS
            || item.precio_unitario.is_some()
            || item.cantidad.is_some()
            || item.importe_bonificacion.is_some()
            || !matches!(item.codigo_condicion_iva, 4..=6)
            || gross.cents() == 0
        {
            return Err(Error::new("item", "522–531 incorrect VAT adjustment item"));
        }
        gross
    } else {
        if !item
            .unidades_mtx
            .is_some_and(|n| (1..=MAX_PACK_UNITS).contains(&n))
            || !item.codigo_mtx.as_deref().is_some_and(valid_gtin)
            || !(1..=98).contains(&item.codigo_unidad_medida)
            || matches!(item.codigo_unidad_medida, 95 | 97)
        {
            return Err(Error::new(
                "codigoMtx",
                "expected pack size, valid GTIN and ordinary unit",
            ));
        }
        let quantity = item
            .cantidad
            .as_ref()
            .ok_or(Error::new("cantidad", "missing quantity"))?;
        let price = item
            .precio_unitario
            .as_ref()
            .ok_or(Error::new("precioUnitario", "missing unit price"))?;
        let discount = item.importe_bonificacion.as_ref();
        let bps = rate(item.codigo_condicion_iva)?.basis_points();
        let (expected, tax) = if a {
            // MTXCA computes each value from the full 12-place product.
            // Rounding the net first can change the tax on a fractional unit.
            let exact = super::extension(quantity, price, discount)?;
            let apply = |factor: u128| {
                let numerator = exact
                    .checked_mul(factor)
                    .ok_or(Error::new("importeItem", "overflow"))?;
                super::rounded(
                    numerator,
                    super::PRODUCT_UNITS_PER_CENT * super::RATE_DENOMINATOR,
                )
            };
            (
                apply(super::RATE_DENOMINATOR + u128::from(bps))?,
                apply(u128::from(bps))?,
            )
        } else {
            let extended = line_total(quantity, price, discount)?;
            (extended, included_vat(extended, bps)?)
        };
        if gross != expected {
            return Err(Error::new(
                "importeItem",
                "incorrect price, quantity, discount or VAT",
            ));
        }
        tax
    };
    if (a
        && item
            .importe_iva
            .as_ref()
            .map(|v| fixed(v, "importeIVA"))
            .transpose()?
            != Some(tax))
        || (!a && item.importe_iva.is_some())
    {
        return Err(Error::new(
            "importeIVA",
            "A needs exact item VAT and B includes it in the price",
        ));
    }
    Ok((Amount::from_cents(gross.cents() - tax.cents())?, tax))
}

fn check(
    scope: &Scope,
    d: &ws::ComprobanteType,
    adjustment: bool,
    generated: Date,
) -> Result<(), Error> {
    series(d.numero_punto_venta, d.numero_comprobante)?;
    if let Some(obs) = d.observaciones.as_deref() {
        text(Some(obs), 2000, "observaciones")?;
    }
    let a = match (adjustment, d.codigo_tipo_comprobante) {
        (false, 1) | (true, 2 | 3) => true,
        (false, 6) | (true, 7 | 8) => false,
        _ => {
            return Err(Error::new(
                "codigoTipoComprobante",
                "expected ordinary A/B invoice or adjustment",
            ));
        }
    };
    let issued = iso(d.fecha_emision.as_deref())?;
    let window = match d.codigo_concepto {
        1 if d.fecha_servicio_desde.is_none()
            && d.fecha_servicio_hasta.is_none()
            && d.fecha_vencimiento_pago.is_none()
            && issued.month() == generated.month() =>
        {
            GOODS_WINDOW
        }
        2 | 3
            if iso(d.fecha_servicio_desde.as_deref())?
                <= iso(d.fecha_servicio_hasta.as_deref())?
                && iso(d.fecha_vencimiento_pago.as_deref())? >= issued =>
        {
            SERVICES_WINDOW
        }
        _ => {
            return Err(Error::new(
                "codigoConcepto",
                "invalid concept or service dates",
            ));
        }
    };
    if (issued - generated).whole_days().abs() > window {
        return Err(Error::new("fechaEmision", "103 issue window"));
    }
    let bad = Error::new("numeroDocumento", "invalid recipient or VAT condition");
    let document = d.numero_documento.ok_or(bad)?;
    let owner = issuer(scope)?;
    if document == owner || document <= 0 {
        return Err(bad);
    }
    match d.codigo_tipo_documento {
        Some(80) => {
            document.to_string().parse::<Cuit>().map_err(|_| bad)?;
        }
        Some(96) if !a && document <= 99_999_999 => {}
        _ => return Err(bad),
    }
    if !matches!(
        (a, d.condicion_iva_receptor),
        (true, Some(1 | 6 | 13 | 16)) | (false, Some(4 | 5 | 7 | 8 | 9 | 10 | 15))
    ) {
        return Err(bad);
    }
    currency(
        Some(&d.codigo_moneda),
        d.cotizacion_moneda.as_ref(),
        d.cancela_en_misma_moneda_extranjera.as_deref(),
    )?;
    if d.array_datos_adicionales.is_some()
        || d.array_actividades.is_some()
        || d.array_compradores.is_some()
        || d.periodo_comprobantes_asociados.is_some()
        || d.array_otros_tributos.is_some()
        || optional(d.importe_otros_tributos.as_ref(), "importeOtrosTributos")?.cents() != 0
        || optional(d.importe_no_gravado.as_ref(), "importeNoGravado")?.cents() != 0
        || optional(d.importe_exento.as_ref(), "importeExento")?.cents() != 0
    {
        return Err(Error::new(
            "comprobante",
            "use raw MTXCA for additional taxes, exempt lines or special groups",
        ));
    }
    if adjustment {
        let bad = Error::new(
            "comprobanteAsociado",
            "expected a single original in the same class",
        );
        let [r] = d
            .array_comprobantes_asociados
            .as_ref()
            .ok_or(bad)?
            .comprobante_asociado
            .as_slice()
        else {
            return Err(bad);
        };
        series(r.numero_punto_venta, r.numero_comprobante)?;
        if r.codigo_tipo_comprobante != if a { 1 } else { 6 }
            || r.cuit.is_some_and(|id| id != owner)
            || r.fecha_emision
                .as_deref()
                .is_some_and(|s| iso(Some(s)).map_or(true, |v| v > issued))
        {
            return Err(bad);
        }
    } else if d.array_comprobantes_asociados.is_some() {
        return Err(Error::new(
            "comprobanteAsociado",
            "unexpected associated invoice",
        ));
    }
    if d.array_items.item.is_empty() {
        return Err(Error::new("arrayItems", "at least one item is required"));
    }
    let mut bases = Amount::default();
    let mut tax = Amount::default();
    let mut groups = BTreeMap::<i16, Amount>::new();
    for item in &d.array_items.item {
        let (net, vat) = line(item, a, adjustment)?;
        bases = bases.add(net)?;
        tax = tax.add(vat)?;
        let group = groups.entry(item.codigo_condicion_iva).or_default();
        *group = group.add(vat)?;
    }
    let invalid = Error::new("arraySubtotalesIVA", "incorrect or duplicate VAT subtotal");
    for entry in &d.array_subtotales_iva.as_ref().ok_or(invalid)?.subtotal_iva {
        if groups.remove(&entry.codigo) != Some(fixed(&entry.importe, "subtotalIVA")?) {
            return Err(invalid);
        }
    }
    if !groups.is_empty() {
        return Err(invalid);
    }
    if optional(d.importe_gravado.as_ref(), "importeGravado")? != bases
        || fixed(&d.importe_subtotal, "importeSubtotal")? != bases
        || fixed(&d.importe_total, "importeTotal")? != bases.add(tax)?
    {
        return Err(Error::new(
            "importeTotal",
            "MTXCA subtotal or total mismatch",
        ));
    }
    Ok(())
}

fn cae(
    scope: &Scope,
    d: &ws::ComprobanteType,
    submitted: &str,
    adjustment: bool,
) -> Result<(), Error> {
    if d.codigo_tipo_autorizacion.is_some()
        || d.codigo_autorizacion.is_some()
        || d.fecha_vencimiento.is_some()
        || d.fecha_hora_gen.is_some()
    {
        return Err(Error::new(
            "codigoAutorizacion",
            "105–107 omit authorization data on CAE requests",
        ));
    }
    check(scope, d, adjustment, iso(Some(submitted))?)
}

/// Prepare an A/B CAE request. Use ISO dates and ordinary taxable items.
/// A unit prices exclude VAT and B prices include it.
///
/// # Errors
/// Rejects invalid GTIN, unit, rate, totals, dates or party details.
pub fn prepare(
    scope: &Scope,
    d: ws::ComprobanteType,
    submitted: &str,
) -> Result<Prepared<ws::AutorizarComprobante>, Error> {
    cae(scope, &d, submitted, false)?;
    Ok(Prepared::new(
        scope,
        ws::AutorizarComprobante {
            comprobante_cae_request: d,
        },
    ))
}

/// Prepare a VAT-only note associated with one original A/B invoice.
///
/// # Errors
/// Rejects incorrect adjustment item codes, rates, amounts or references.
pub fn adjustment(
    scope: &Scope,
    d: ws::ComprobanteType,
    submitted: &str,
) -> Result<Prepared<ws::AutorizarAjusteIva>, Error> {
    cae(scope, &d, submitted, true)?;
    Ok(Prepared::new(
        scope,
        ws::AutorizarAjusteIva {
            comprobante_cae_request: d,
        },
    ))
}

fn caea(
    scope: &Scope,
    d: &ws::ComprobanteType,
    grant: &ws::CaeaResponseType,
    submitted: &str,
    adjustment: bool,
) -> Result<(), Error> {
    let start = iso(Some(&grant.fecha_desde))?;
    let end = iso(Some(&grant.fecha_hasta))?;
    let issued = iso(d.fecha_emision.as_deref())?;
    let today = iso(Some(submitted))?;
    let invalid = Error::new(
        "CAEA",
        "invalid grant, contingency timestamp or reporting window",
    );
    let generated = PrimitiveDateTime::parse(
        d.fecha_hora_gen.as_deref().ok_or(invalid)?,
        format_description!("[year]-[month]-[day]T[hour]:[minute]:[second]"),
    )
    .map_err(|_| invalid)?;
    let expected_period = start.year() * 100 + i32::from(start.month() as u8);
    let deadline = iso(Some(&grant.fecha_tope_informe))?;
    let half = match grant.orden {
        1 => (1, 15),
        2 => (16, start.month().length(start.year())),
        _ => return Err(invalid),
    };
    if !numeric_code(grant.caea)
        || d.codigo_tipo_autorizacion.as_deref() != Some("A")
        || d.codigo_autorizacion != Some(grant.caea)
        || d.fecha_vencimiento.as_deref() != Some(grant.fecha_hasta.as_str())
        || grant.periodo != expected_period
        || start.month() != end.month()
        || start.year() != end.year()
        || (start.day(), end.day()) != half
        || !(start..=end).contains(&issued)
        || generated.date() != issued
        || today < issued
        || today <= start
        || deadline < end
        || today > deadline
        || (today - end).whole_days() > CAEA_REPORT_DAYS
    {
        return Err(invalid);
    }
    check(scope, d, adjustment, issued)
}

/// Prepare a contingency use report with a same-day ISO generation timestamp.
/// Verify that the supplied grant came from this issuer and environment.
///
/// # Errors
/// Rejects mismatched grant data, dates or ordinary invoice fields.
pub fn report(
    scope: &Scope,
    d: ws::ComprobanteType,
    grant: &ws::CaeaResponseType,
    submitted: &str,
) -> Result<Prepared<ws::InformarComprobanteCaea>, Error> {
    caea(scope, &d, grant, submitted, false)?;
    Ok(Prepared::new(
        scope,
        ws::InformarComprobanteCaea {
            comprobante_caea_request: d,
        },
    ))
}

/// Prepare a VAT adjustment report for a confirmed contingency grant.
///
/// # Errors
/// Rejects mismatched grant data, dates or VAT adjustment fields.
pub fn report_adjustment(
    scope: &Scope,
    d: ws::ComprobanteType,
    grant: &ws::CaeaResponseType,
    submitted: &str,
) -> Result<Prepared<ws::InformarAjusteIvacaea>, Error> {
    caea(scope, &d, grant, submitted, true)?;
    Ok(Prepared::new(
        scope,
        ws::InformarAjusteIvacaea {
            comprobante_caea_request: d,
        },
    ))
}

macro_rules! recovery {
    ($request:ty,$field:ident,$kind:literal) => {
        impl Prepared<$request> {
            /// Check every requested unit against a fresh `consultarUnidadesMedida`
            /// response fetched for this scope. Verify GTIN registration separately.
            ///
            /// # Errors
            /// Rejects scope changes, duplicate or undescribed codes and missing units.
            pub fn check_units(
                &self,
                scope: &Scope,
                response: &ws::ConsultarUnidadesMedidaResponse,
            ) -> Result<(), Error> {
                let items = &self.request(scope)?.$field.array_items.item;
                super::check_codes(
                    response
                        .array_unidades_medida
                        .codigo_descripcion
                        .iter()
                        .map(|row| (row.codigo, row.descripcion.as_str())),
                    items.iter().map(|item| item.codigo_unidad_medida),
                    "codigoUnidadMedida",
                )
            }

            /// Prepare a lookup using the original type, point and number.
            ///
            /// # Errors
            /// Rejects scope changes.
            pub fn lookup(&self, scope: &Scope) -> Result<ws::ConsultarComprobante, Error> {
                let d = &self.request(scope)?.$field;
                Ok(ws::ConsultarComprobante {
                    consulta_comprobante_request: ws::ConsultaComprobanteRequestType {
                        codigo_tipo_comprobante: d.codigo_tipo_comprobante,
                        numero_punto_venta: d.numero_punto_venta,
                        numero_comprobante: d.numero_comprobante,
                    },
                })
            }

            /// Classify a read-back paired with this issuer and reserved number.
            /// A failed or missing lookup never establishes rejection.
            pub fn recovery_status(
                &self,
                scope: &Scope,
                reply: &ws::ConsultarComprobanteResponse,
            ) -> Decision {
                let result = reply;
                super::lookup_decision(self.recover(scope, reply), |_| {
                    result
                        .array_observaciones
                        .as_ref()
                        .is_some_and(|a| !a.codigo_descripcion.is_empty())
                })
            }

            /// Read back the full record only on an exact business-data match.
            ///
            /// # Errors
            /// Reconciliation stays inconclusive for faults or any mismatch,
            /// including differences in decimal representation.
            pub fn recover<'a>(
                &self,
                scope: &Scope,
                reply: &'a ws::ConsultarComprobanteResponse,
            ) -> Result<&'a ws::ComprobanteType, Error> {
                let d = &self.request(scope)?.$field;
                let bad = Error::new("comprobante", "inconclusive MTXCA lookup");
                let row = reply.comprobante.as_ref().ok_or(bad)?;
                if reply.array_errores.is_some()
                    || row.codigo_tipo_autorizacion.as_deref() != Some($kind)
                    || row.codigo_tipo_comprobante != d.codigo_tipo_comprobante
                    || row.numero_punto_venta != d.numero_punto_venta
                    || row.numero_comprobante != d.numero_comprobante
                    || !row.codigo_autorizacion.is_some_and(numeric_code)
                    || iso(row.fecha_vencimiento.as_deref())? < iso(row.fecha_emision.as_deref())?
                {
                    return Err(bad);
                }
                let mut original = row.clone();
                if $kind == "E" {
                    original.codigo_tipo_autorizacion = None;
                    original.codigo_autorizacion = None;
                    original.fecha_vencimiento = None;
                }
                if &original != d {
                    return Err(super::CONFLICT);
                }
                Ok(row)
            }
        }
    };
}
recovery!(ws::AutorizarComprobante, comprobante_cae_request, "E");
recovery!(ws::AutorizarAjusteIva, comprobante_cae_request, "E");
recovery!(ws::InformarComprobanteCaea, comprobante_caea_request, "A");
recovery!(ws::InformarAjusteIvacaea, comprobante_caea_request, "A");

macro_rules! cae_approval {
    ($request:ty,$reply:ty) => {
        impl Prepared<$request> {
            /// Classify the reply to this exact call. A business rejection has no
            /// echoed voucher key. The host must bind it to the original transport.
            pub fn decision(&self, scope: &Scope, reply: &$reply) -> Decision {
                let result = reply;
                if result.resultado == "R"
                    && self.request(scope).is_ok()
                    && result.comprobante_response.is_none()
                    && result
                        .array_errores
                        .as_ref()
                        .is_some_and(|a| !a.codigo_descripcion.is_empty())
                {
                    return Decision::Rejected;
                }
                if self.approval(scope, reply).is_err() {
                    return Decision::Pending;
                }
                Decision::authorized(
                    result.resultado == "O"
                        || result
                            .array_observaciones
                            .as_ref()
                            .is_some_and(|a| !a.codigo_descripcion.is_empty()),
                )
            }

            /// Match the WSMTXCA approval against issuer, series, number and issue date.
            ///
            /// # Errors
            /// Rejects missing, mismatched or unapproved results.
            pub fn approval<'a>(
                &self,
                scope: &Scope,
                reply: &'a $reply,
            ) -> Result<&'a ws::ComprobanteCaeResponseType, Error> {
                let d = &self.request(scope)?.comprobante_cae_request;
                let bad = Error::new("comprobanteResponse", "unconfirmed MTXCA approval");
                let row = reply.comprobante_response.as_ref().ok_or(bad)?;
                if !matches!(reply.resultado.as_str(), "A" | "O")
                    || (reply.resultado == "O"
                        && reply
                            .array_observaciones
                            .as_ref()
                            .is_none_or(|rows| rows.codigo_descripcion.is_empty()))
                    || reply.array_errores.is_some()
                    || row.cuit != issuer(scope)?
                    || row.codigo_tipo_comprobante != d.codigo_tipo_comprobante
                    || row.numero_punto_venta != d.numero_punto_venta
                    || row.numero_comprobante != d.numero_comprobante
                    || d.fecha_emision.as_deref() != Some(row.fecha_emision.as_str())
                    || !numeric_code(row.cae)
                    || iso(Some(&row.fecha_vencimiento_cae))? < iso(Some(&row.fecha_emision))?
                {
                    return Err(bad);
                }
                Ok(row)
            }
        }
    };
}
cae_approval!(ws::AutorizarComprobante, ws::AutorizarComprobanteResponse);
cae_approval!(ws::AutorizarAjusteIva, ws::AutorizarAjusteIvaResponse);

macro_rules! caea_acknowledgment {
    ($request:ty,$reply:ty) => {
        impl Prepared<$request> {
            /// Classify the reply to this exact call. A business rejection has no
            /// echoed voucher key. The host must bind it to the original transport.
            pub fn decision(&self, scope: &Scope, reply: &$reply) -> Decision {
                let result = reply;
                if result.resultado == "R"
                    && self.request(scope).is_ok()
                    && result.comprobante_caea_response.is_none()
                    && result
                        .array_errores
                        .as_ref()
                        .is_some_and(|a| !a.codigo_descripcion.is_empty())
                {
                    return Decision::Rejected;
                }
                if self.acknowledgment(scope, reply).is_err() {
                    return Decision::Pending;
                }
                Decision::authorized(
                    result.resultado == "O"
                        || result
                            .array_observaciones
                            .as_ref()
                            .is_some_and(|a| !a.codigo_descripcion.is_empty()),
                )
            }

            /// Match the contingency report's grant and voucher identity.
            ///
            /// # Errors
            /// Rejects missing, mismatched or unapproved results.
            pub fn acknowledgment<'a>(
                &self,
                scope: &Scope,
                reply: &'a $reply,
            ) -> Result<&'a ws::ComprobanteCaeaResponseType, Error> {
                let d = &self.request(scope)?.comprobante_caea_request;
                let bad = Error::new("comprobanteCAEAResponse", "unconfirmed MTXCA report");
                let row = reply.comprobante_caea_response.as_ref().ok_or(bad)?;
                if !matches!(reply.resultado.as_str(), "A" | "O")
                    || (reply.resultado == "O"
                        && reply
                            .array_observaciones
                            .as_ref()
                            .is_none_or(|rows| rows.codigo_descripcion.is_empty()))
                    || reply.array_errores.is_some()
                    || Some(row.caea) != d.codigo_autorizacion
                    || row.codigo_tipo_comprobante != d.codigo_tipo_comprobante
                    || row.numero_punto_venta != d.numero_punto_venta
                    || row.numero_comprobante != d.numero_comprobante
                {
                    return Err(bad);
                }
                Ok(row)
            }
        }
    };
}
caea_acknowledgment!(
    ws::InformarComprobanteCaea,
    ws::InformarComprobanteCaeaResponse
);
caea_acknowledgment!(ws::InformarAjusteIvacaea, ws::InformarAjusteIvacaeaResponse);
