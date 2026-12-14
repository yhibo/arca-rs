//! Match settlement headers and selected original-document references.
//! A returned CAE identifies a candidate for further reconciliation. This
//! module does not validate its legal effect, dates or item amounts.
//! Use [`totals`] separately to reconcile the economic summary.
pub mod totals;
use super::{Cuit, Error, Settlement, id, wslca, wslsp, wsltv, wslum};
use std::collections::BTreeSet;

fn candidate(cae: Option<i64>, expiry: Option<&str>) -> Result<i64, Error> {
    if expiry.is_none_or(|s| s.trim().is_empty()) {
        return Err(Error::Invalid("fechaVencimiento"));
    }
    cae.filter(|n| *n > 0).ok_or(Error::Invalid("cae"))
}

fn decimal(value: Option<&str>) -> Option<i32> {
    let s = value?;
    s.bytes()
        .all(|b| b.is_ascii_digit())
        .then(|| s.parse().ok())
        .flatten()
}

impl Settlement {
    fn matches(self, point: Option<i32>, kind: Option<i32>, number: Option<i32>) -> bool {
        (point, kind, number) == (Some(self.point), Some(self.kind.into()), Some(self.number))
    }

    /// Check WSLUM buyer, farmer, voucher and the original adjustment
    /// reference exactly, including any paper form.
    ///
    /// # Errors
    /// Rejects incomplete replies, service errors and differing participants or keys.
    pub fn dairy_candidate(
        self,
        buyer: &Cuit,
        farmer: &Cuit,
        adjustment: Option<&wslum::LiquidacionAjustadaSolicitud>,
        reply: &wslum::ConsultarLiquidacionPorNroComprobanteResponse,
    ) -> Result<i64, Error> {
        let r = &reply.respuesta;
        let row = r
            .liquidacion
            .as_ref()
            .ok_or(Error::Invalid("liquidacion"))?;
        let head = row
            .encabezado
            .as_ref()
            .ok_or(Error::Invalid("encabezado"))?;
        if r.errores.is_some()
            || head.cuit_comprador.as_deref() != Some(buyer.as_str())
            || row.tambero.as_ref().and_then(|t| t.cuit.as_deref()) != Some(farmer.as_str())
            || row.ajuste.as_ref() != adjustment
            || !self.matches(
                decimal(head.punto_venta.as_deref()),
                decimal(head.tipo_comprobante.as_deref()),
                head.nro_comprobante,
            )
        {
            return Err(Error::Invalid("liquidacion"));
        }
        candidate(head.cae, head.fecha_vencimiento.as_deref())
    }

    /// Check a cane price adjustment against every original voucher and item
    /// in request order, or an ordinary settlement when no adjustment is given.
    /// Physical corrections require separate reconciliation.
    ///
    /// # Errors
    /// Rejects incomplete replies, errors, mismatched parties and omitted or
    /// inconsistent original item references.
    pub fn cane_candidate(
        self,
        receiver: &Cuit,
        adjustment: Option<&wslca::GenerarAjustePrecio>,
        reply: &wslca::ConsultarLiquidacionPorNroComprobanteResponse,
    ) -> Result<i64, Error> {
        let r = &reply.respuesta;
        let key = self.cane().solicitud.comprobante;
        if r.errores.is_some()
            || r.emisor.as_ref().and_then(|e| e.comprobante.as_ref()) != Some(&key)
            || r.receptor.as_ref().and_then(|p| p.cuit) != Some(id(receiver)?)
        {
            return Err(Error::Invalid("comprobante"));
        }
        match (adjustment, &r.ajuste) {
            (None, None) if r.detalle.iter().all(|i| i.detalle_ajuste.is_none()) => {}
            (Some(command), Some(info)) => {
                let q = &command.solicitud;
                if q.emisor.comprobante != key
                    || info.tipo_ajuste != Some(q.emisor.tipo_ajuste)
                    || info.es_devolucion_mercaderia == Some(true)
                    || q.detalle.is_empty()
                    || q.detalle.len() != r.detalle.len()
                    || !q.detalle.iter().zip(&r.detalle).all(|(expected, actual)| {
                        actual.detalle_ajuste.as_ref().is_some_and(|link| {
                            link.comprobante_ajustado.as_ref()
                                == Some(&expected.comprobante_ajustado)
                                && link.nro_orden_ajustado == Some(expected.nro_orden_item_ajustado)
                        })
                    })
                {
                    return Err(Error::Invalid("detalleAjuste"));
                }
            }
            _ => return Err(Error::Invalid("ajuste")),
        }
        let auth = r
            .autorizacion
            .as_ref()
            .ok_or(Error::Invalid("autorizacion"))?;
        candidate(auth.cae, auth.fecha_vencimiento_cae.as_deref())
    }

    /// Compare a livestock settlement with the receiver and any adjustment
    /// request, including the adjusted voucher and adjustment type.
    ///
    /// # Errors
    /// Rejects errors, missing evidence or mismatched references.
    pub fn livestock_candidate(
        self,
        receiver: &Cuit,
        adjustment: Option<&wslsp::GenerarAjuste>,
        reply: &wslsp::ConsultarLiquidacionPorNroComprobanteResponse,
    ) -> Result<i64, Error> {
        let r = &reply.respuesta;
        let issuer = r.emisor.as_ref().ok_or(Error::Invalid("emisor"))?;
        if r.errores.is_some()
            || !self.matches(
                issuer.punto_venta,
                issuer.tipo_comprobante,
                issuer.nro_comprobante,
            )
            || r.receptor.as_ref().and_then(|p| p.cuit) != Some(id(receiver)?)
        {
            return Err(Error::Invalid("liquidacion"));
        }
        match (adjustment, &r.ajuste) {
            (None, None) => {}
            (Some(command), Some(row))
                if row.tipo_ajuste.as_ref() == Some(&command.solicitud.tipo_ajuste)
                    && row.comprobante_ajustado.as_ref()
                        == Some(&command.solicitud.emisor.comprobante_a_ajustar)
                    && command.solicitud.emisor.punto_venta == self.point
                    && command.solicitud.emisor.nro_comprobante == self.number => {}
            _ => return Err(Error::Invalid("ajuste")),
        }
        livestock_header(&r.cabecera)
    }

    /// Compare a poultry settlement against the expected document type and
    /// number. The response does not expose the adjusted voucher reference.
    ///
    /// # Errors
    /// Rejects errors, missing evidence or inconsistent documents.
    pub fn poultry_candidate(
        self,
        document_type: &str,
        number: i64,
        reply: &wslsp::ConsultarLiquidacionAvicolaPorNroCompResponse,
    ) -> Result<i64, Error> {
        let r = &reply.respuesta;
        let issuer = r.emisor.as_ref().ok_or(Error::Invalid("emisor"))?;
        let receiver = r.receptor.as_ref().ok_or(Error::Invalid("receptor"))?;
        if r.errores.is_some()
            || !self.matches(
                issuer.punto_venta,
                issuer.tipo_comprobante,
                issuer.nro_comprobante,
            )
            || document_type.trim().is_empty()
            || number <= 0
            || receiver.tipo_doc.as_deref() != Some(document_type)
            || receiver.nro_doc != Some(number)
        {
            return Err(Error::Invalid("documento"));
        }
        livestock_header(&r.cabecera)
    }
}

fn livestock_header(row: &Option<wslsp::CabeceraLiquidacionRespuesta>) -> Result<i64, Error> {
    let h = row.as_ref().ok_or(Error::Invalid("cabecera"))?;
    candidate(h.cae, h.fecha_vencimiento_cae.as_deref())
}

/// Compare both parties, the exact text type, the voucher key and the
/// ordered, distinct list of CAEs adjusted by this tobacco settlement.
///
/// # Errors
/// Rejects missing evidence, repeated or unrelated CAEs, errors and mismatches.
pub fn tobacco_candidate(
    query: &wsltv::ConsultarLiquidacionXNroComprobante,
    issuer: &Cuit,
    receiver: &Cuit,
    adjusted: &[i64],
    reply: &wsltv::ConsultarLiquidacionXNroComprobanteResponse,
) -> Result<i64, Error> {
    let q = &query.solicitud;
    let r = &reply.respuesta;
    let row = r
        .liquidacion
        .as_ref()
        .ok_or(Error::Invalid("liquidacion"))?;
    let h = row.cabecera.as_ref().ok_or(Error::Invalid("cabecera"))?;
    if r.errores.is_some()
        || q.punto_venta <= 0
        || q.nro_comprobante <= 0
        || q.tipo_comprobante.trim().is_empty()
        || h.punto_venta.map(i32::from) != Some(q.punto_venta)
        || h.nro_comprobante != Some(q.nro_comprobante)
        || h.tipo_comprobante.as_ref() != Some(&q.tipo_comprobante)
        || row.emisor.as_ref().and_then(|p| p.cuit) != Some(id(issuer)?)
        || row.receptor.as_ref().and_then(|p| p.cuit) != Some(id(receiver)?)
    {
        return Err(Error::Invalid("liquidacion"));
    }
    let cae = candidate(h.cae, h.fecha_vencimiento.as_deref())?;
    let mut seen = BTreeSet::new();
    if row.cae_ajustado != adjusted
        || adjusted
            .iter()
            .any(|&n| n <= 0 || n == cae || !seen.insert(n))
    {
        return Err(Error::Invalid("caeAjustado"));
    }
    Ok(cae)
}
