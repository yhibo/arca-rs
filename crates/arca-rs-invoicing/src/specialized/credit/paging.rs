//! Explicit, bounded registry pages. Filters are preserved when advancing.

use super::{
    Channel, Error, Evidence, Plan, Role, UNRESOLVED, invoice_id, iso, issuer, known_state,
    numeric_code, series, ws,
};
use arca_rs::Cuit;
use std::collections::BTreeSet;

/// One checked page. Read the full service response for events and notices.
/// The caller must deduplicate across pages if the remote dataset changes.
pub struct Page<'e, 'r, T, Q> {
    /// Rows in response order, tied to the original reply.
    pub rows: &'r [T],
    /// Same filters and the next page number, only for explicit `hayMas=S`.
    pub next: Option<Plan<'e, Q>>,
}

fn advance(
    sent: Option<i16>,
    received: Option<i16>,
    more: Option<&str>,
) -> Result<Option<i16>, Error> {
    let page = sent.filter(|&n| n > 0).ok_or(UNRESOLVED)?;
    if received != Some(page) {
        return Err(UNRESOLVED);
    }
    match more {
        Some("S") => page.checked_add(1).map(Some).ok_or(UNRESOLVED),
        Some("N") => Ok(None),
        _ => Err(UNRESOLVED),
    }
}

impl Evidence {
    fn filter(
        &self,
        other: &Cuit,
        from: &str,
        to: &str,
    ) -> Result<(i64, ws::FiltroFechaType), Error> {
        self.party()?;
        if other == &self.scope.issuer
            || other.as_str().starts_with('0')
            || iso(Some(from))? > iso(Some(to))?
        {
            return Err(Error::new(
                "fecha",
                "expected distinct parties and an ordered issue range",
            ));
        }
        let id = other.as_str().parse().map_err(|_| super::BAD_ID)?;
        Ok((
            id,
            ws::FiltroFechaType {
                tipo: "Emision".into(),
                desde: from.into(),
                hasta: to.into(),
            },
        ))
    }

    /// First voucher page for one counterparty and ISO issue date range.
    ///
    /// # Errors
    /// Rejects stale evidence, wrong roles, self queries or invalid ranges.
    pub fn vouchers(
        &self,
        other: &Cuit,
        from: &str,
        to: &str,
    ) -> Result<Plan<'_, ws::ConsultarComprobantes>, Error> {
        let (other, date) = self.filter(other, from, to)?;
        Ok(self.plan(ws::ConsultarComprobantes {
            rol_cuit_representada: self.party()?.into(),
            cuit_contraparte: Some(other),
            cod_tipo_cmp: None,
            estado_cmp: None,
            fecha: Some(date),
            cod_cta_cte: None,
            estado_cta_cte: None,
            nro_pagina: Some(1),
        }))
    }

    /// First account summary page for one counterparty and ISO issue range.
    ///
    /// # Errors
    /// Rejects stale evidence, wrong roles, self queries or invalid ranges.
    pub fn accounts(
        &self,
        other: &Cuit,
        from: &str,
        to: &str,
    ) -> Result<Plan<'_, ws::ConsultarCtasCtes>, Error> {
        let (other, date) = self.filter(other, from, to)?;
        Ok(self.plan(ws::ConsultarCtasCtes {
            rol_cuit_representada: self.party()?.into(),
            cuit_contraparte: Some(other),
            fecha: Some(date),
            estado_cta_cte: None,
            nro_pagina: Some(1),
            opcion_transferencia: None,
        }))
    }

    fn parties(&self, other: Option<i64>) -> Result<(i64, i64), Error> {
        self.party()?;
        let owner = issuer(&self.scope)?;
        let counterparty = other.ok_or(UNRESOLVED)?;
        if self.role == Role::Issuer {
            Ok((owner, counterparty))
        } else {
            Ok((counterparty, owner))
        }
    }
}

impl<'e> Plan<'e, ws::ConsultarComprobantes> {
    /// Check page number, parties, voucher keys, dates and continuation.
    ///
    /// # Errors
    /// An empty, malformed or observed result remains unresolved.
    pub fn page<'r>(
        &self,
        reply: &'r ws::ConsultarComprobantesResponse,
    ) -> Result<Page<'e, 'r, ws::ComprobanteType, ws::ConsultarComprobantes>, Error> {
        let r = &reply.consultar_cmp_return;
        let parties = self.evidence.parties(self.request.cuit_contraparte)?;
        let rows = &r.array_comprobantes.as_ref().ok_or(UNRESOLVED)?.comprobante;
        if rows.is_empty()
            || r.array_errores.is_some()
            || r.array_errores_formato.is_some()
            || r.array_observaciones.is_some()
        {
            return Err(UNRESOLVED);
        }
        let filter = self.request.fecha.as_ref().ok_or(UNRESOLVED)?;
        let window = iso(Some(&filter.desde))?..=iso(Some(&filter.hasta))?;
        let mut ids = BTreeSet::new();
        for row in rows {
            series(row.ptovta, row.nro_cmp)?;
            if (row.cuit_emisor, row.cuit_receptor) != parties
                || row.cod_cta_cte <= 0
                || ![super::INVOICES, super::DEBITS, super::CREDITS]
                    .iter()
                    .any(|group| group.contains(&row.cod_tipo_cmp))
                || !window.contains(&iso(Some(&row.fecha_emision))?)
                || !numeric_code(row.cod_autorizacion)
                || !ids.insert((row.cod_tipo_cmp, row.ptovta, row.nro_cmp))
            {
                return Err(UNRESOLVED);
            }
        }
        let next = advance(self.request.nro_pagina, r.nro_pagina, r.hay_mas.as_deref())?.map(|n| {
            self.evidence.plan(ws::ConsultarComprobantes {
                nro_pagina: Some(n),
                ..self.request.clone()
            })
        });
        Ok(Page { rows, next })
    }
}

impl<'e> Plan<'e, ws::ConsultarCtasCtes> {
    /// Validate pagination, invoice identities, channels and account codes.
    /// Summaries omit buyer and issue date. Fetch `Evidence::account`
    /// before using a row for decisions.
    ///
    /// # Errors
    /// An empty, malformed or observed result remains unresolved.
    pub fn page<'r>(
        &self,
        reply: &'r ws::ConsultarCtasCtesResponse,
    ) -> Result<Page<'e, 'r, ws::InfoCtaCteType, ws::ConsultarCtasCtes>, Error> {
        let r = &reply.consultar_ctas_ctes_return;
        let (seller, _) = self.evidence.parties(self.request.cuit_contraparte)?;
        let rows = &r
            .array_infos_cta_cte
            .as_ref()
            .ok_or(UNRESOLVED)?
            .info_cta_cte;
        if rows.is_empty()
            || r.array_errores.is_some()
            || r.array_errores_formato.is_some()
            || r.array_observaciones.is_some()
        {
            return Err(UNRESOLVED);
        }
        let mut codes = BTreeSet::new();
        let mut keys = BTreeSet::new();
        for row in rows {
            let id = &row.id_factura_credito;
            invoice_id(id.cuit_emisor, id.cod_tipo_cmp, id.pto_vta, id.nro_cmp)?;
            Channel::parse(Some(&row.opcion_transferencia))?;
            if id.cuit_emisor != seller
                || !known_state(&row.estado_cta_cte.estado)
                || row.cod_cta_cte <= 0
                || !codes.insert(row.cod_cta_cte)
                || !keys.insert((id.cod_tipo_cmp, id.pto_vta, id.nro_cmp))
            {
                return Err(UNRESOLVED);
            }
        }
        let next = advance(self.request.nro_pagina, r.nro_pagina, r.hay_mas.as_deref())?.map(|n| {
            self.evidence.plan(ws::ConsultarCtasCtes {
                nro_pagina: Some(n),
                ..self.request.clone()
            })
        });
        Ok(Page { rows, next })
    }
}
