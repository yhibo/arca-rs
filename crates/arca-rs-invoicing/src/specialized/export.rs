//! WSFEXv1 export invoices and E notes against one prior E invoice.
//! Check destination, currency, permit status and exporter eligibility
//! against the current official catalogs before creating a draft.

use super::{
    Amount, Error, Prepared, Scope, code, compact, currency, fixed, issuer, line_total, micros,
    series, text,
};
use crate::Decision;
use crate::catalog::{Lookup, Snapshot};
use arca_rs::{Nillable, services::wsfexv1 as ws};
use std::{collections::BTreeSet, time::Instant};

const INVOICE: i16 = 19;
const DEBIT: i16 = 20;
const CREDIT: i16 = 21;
const GOODS: i16 = 1;
const SERVICES: i16 = 2;
const OTHER: i16 = 4;
const MAX_ID: i64 = 999_999_999_999_999;
const MAX_COUNTRY: i32 = 999;
const MAX_ITEMS: usize = 9_999; // WSFEX rule 1666.
const WINDOW: i64 = 5;
const PERMIT_LENGTH: usize = 16;

fn permit_code(s: &str) -> bool {
    // Rule 1740. Five digits, two letters, two alphanumerics, six digits, one letter.
    s.len() == PERMIT_LENGTH
        && s.bytes().enumerate().all(|(i, b)| match i {
            5 | 6 | 15 => b.is_ascii_uppercase(),
            7 | 8 => b.is_ascii_uppercase() || b.is_ascii_digit(),
            _ => b.is_ascii_digit(),
        })
}

fn permits(d: &ws::ClsFexRequest) -> Result<(), Error> {
    let bad = Error::new(
        "Permisos",
        "1550 and 1720–1740 require matching goods permit information",
    );
    if d.cbte_tipo != INVOICE || d.tipo_expo != GOODS {
        if d.permisos.is_some()
            || d.permiso_existente
                .as_deref()
                .is_some_and(|s| !s.is_empty())
        {
            return Err(bad);
        }
        return Ok(());
    }
    match (d.permiso_existente.as_deref(), &d.permisos) {
        (Some("N"), None) => Ok(()),
        (Some("S"), Some(items)) if !items.permiso.is_empty() => {
            let mut seen = BTreeSet::new();
            for p in &items.permiso {
                let Nillable::Value(p) = p else {
                    return Err(bad);
                };
                let id = p.id_permiso.as_deref().ok_or(bad)?;
                if !permit_code(id)
                    || !(1..=MAX_COUNTRY).contains(&p.dst_merc)
                    || !seen.insert((id, p.dst_merc))
                {
                    return Err(bad);
                }
            }
            Ok(())
        }
        _ => Err(bad),
    }
}

/// Prepare `FEXAuthorize` using a caller-reserved request ID and number.
/// Supply an approved original for notes and `None` for invoices.
/// Dates use `YYYYMMDD`. Each ordinary item must match its exact extended
/// amount. Use [`super::line_total`] to calculate it from 12+6 inputs.
/// Verify catalog membership separately using `check_destinations`.
///
/// # Errors
/// Rejects malformed fields, period, permit, payment, note or item conflicts.
/// Special units, remitos and linked sector-specific fields are outside this flow.
pub fn prepare(
    scope: &Scope,
    d: ws::ClsFexRequest,
    submitted: &str,
    original: Option<&ws::ClsFexGetCmpr>,
) -> Result<Prepared<ws::FexAuthorize>, Error> {
    let owner = issuer(scope)?;
    series(d.punto_vta, d.cbte_nro)?;
    if !(1..=MAX_ID).contains(&d.id) {
        return Err(Error::new(
            "Id",
            "expected a positive request ID of up to 15 digits",
        ));
    }
    if !matches!(d.cbte_tipo, INVOICE | DEBIT | CREDIT)
        || !matches!(d.tipo_expo, GOODS | SERVICES | OTHER)
        || !matches!(d.idioma_cbte, 1..=3)
        || !(1..=MAX_COUNTRY).contains(&i32::from(d.dst_cmp))
    {
        return Err(Error::new(
            "Cmp",
            "invalid voucher, export type, language or destination",
        ));
    }
    let issued = compact(d.fecha_cbte.as_deref())?;
    let today = compact(Some(submitted))?;
    if (issued - today).whole_days().abs() > WINDOW
        || (d.tipo_expo == SERVICES
            && (issued.year(), issued.month()) > (today.year(), today.month()))
    {
        return Err(Error::new(
            "Fecha_cbte",
            "1500 outside the export issue window",
        ));
    }
    text(d.cliente.as_deref(), 200, "Cliente")?;
    text(d.domicilio_cliente.as_deref(), 300, "Domicilio_cliente")?;
    if d.id_impositivo.is_some() || d.cuit_pais_cliente == 0 {
        text(d.id_impositivo.as_deref(), 50, "ID_impositivo")?;
    }
    if d.cuit_pais_cliente != 0 && !(10_000_000_000..=99_999_999_999).contains(&d.cuit_pais_cliente)
    {
        return Err(Error::new("Cuit_pais_cliente", "expected eleven digits"));
    }
    currency(
        d.moneda_id.as_deref(),
        d.moneda_ctz.as_ref(),
        d.can_mis_mon_ext.as_deref(),
    )?;
    if (d.moneda_id.as_deref() == Some("PES") || d.cbte_tipo != INVOICE)
        && d.can_mis_mon_ext.is_some()
    {
        return Err(Error::new(
            "CanMisMonExt",
            "1605 omit on peso invoices and notes",
        ));
    }
    if let Some(obs) = d.obs.as_deref() {
        text(Some(obs), 1000, "Obs")?;
    }
    if let Some(obs) = d.obs_comerciales.as_deref() {
        text(Some(obs), 4000, "Obs_comerciales")?;
    }
    if d.incoterms.is_some() || (d.cbte_tipo == INVOICE && d.tipo_expo == GOODS) {
        let terms = d.incoterms.as_deref().ok_or(Error::new(
            "Incoterms",
            "1640 requires a three-letter sale term",
        ))?;
        if terms.len() != 3 || !terms.bytes().all(|b| b.is_ascii_uppercase()) {
            return Err(Error::new("Incoterms", "expected three uppercase letters"));
        }
    }
    if let Some(t) = d.incoterms_ds.as_deref() {
        text(Some(t), 20, "Incoterms_Ds")?;
        if d.incoterms.as_deref().is_none_or(str::is_empty) {
            return Err(Error::new("Incoterms", "1641 missing sale term"));
        }
    }
    if d.opcionales.is_some() || d.actividades.is_some() {
        return Err(Error::new(
            "Cmp",
            "use the raw contract for sector-specific export fields",
        ));
    }
    permits(&d)?;
    if d.cbte_tipo == INVOICE {
        text(d.forma_pago.as_deref(), 50, "Forma_pago")?;
        if d.cmps_asoc.is_some() || original.is_some() {
            return Err(Error::new(
                "Cmps_asoc",
                "1755 ordinary invoices have no associated voucher",
            ));
        }
        if (d.tipo_expo != GOODS || d.fecha_pago.is_some())
            && compact(d.fecha_pago.as_deref())? < issued
        {
            return Err(Error::new("Fecha_pago", "1674 payment precedes issue"));
        }
    } else {
        let bad = Error::new(
            "Cmps_asoc",
            "expected a matching approved original export invoice",
        );
        let original = original.ok_or(bad)?;
        let refs = &d.cmps_asoc.as_ref().ok_or(bad)?.cmp_asoc;
        let [Nillable::Value(r)] = refs.as_slice() else {
            return Err(bad);
        };
        series(r.cbte_punto_vta, r.cbte_nro)?;
        if original.cbte_tipo != INVOICE
            || r.cbte_tipo != INVOICE
            || r.cbte_cuit != owner
            || r.cbte_punto_vta != original.punto_vta
            || r.cbte_nro != original.cbte_nro
            || original.resultado.as_deref() != Some("A")
            || !code(original.cae.as_deref())
            || d.fecha_pago.is_some()
            || original.tipo_expo != d.tipo_expo
            || original.dst_cmp != d.dst_cmp
            || original.moneda_id != d.moneda_id
            || original.id_impositivo != d.id_impositivo
            || original.cuit_pais_cliente != d.cuit_pais_cliente
            || compact(original.fecha_cbte.as_deref())? > issued
            || (d.tipo_expo == SERVICES
                && micros(d.moneda_ctz.as_ref().ok_or(bad)?, 4)?
                    != micros(&original.moneda_ctz, 4)?)
        {
            return Err(bad);
        }
    }
    let rows = d
        .items
        .as_ref()
        .filter(|r| (1..=MAX_ITEMS).contains(&r.item.len()))
        .ok_or(Error::new(
            "Items",
            "1666 requires between 1 and 9999 items",
        ))?;
    let mut total = Amount::default();
    for row in &rows.item {
        let Nillable::Value(row) = row else {
            return Err(Error::new("Items", "nil item"));
        };
        text(row.pro_ds.as_deref(), 4000, "Pro_ds")?;
        if !(1..=98).contains(&row.pro_umed)
            || row.pro_umed == 97
            || row
                .pro_codigo
                .as_ref()
                .is_some_and(|c| c.chars().count() > 50)
        {
            return Err(Error::new(
                "Pro_umed",
                "expected an ordinary unit and product code up to 50 characters",
            ));
        }
        let net = line_total(
            &row.pro_qty,
            &row.pro_precio_uni,
            Some(&row.pro_bonificacion),
        )?;
        if fixed(&row.pro_total_item, "Pro_total_item")? != net {
            return Err(Error::new(
                "Pro_total_item",
                "1815 inconsistent extended amount",
            ));
        }
        total = total.add(net)?;
    }
    if fixed(&d.imp_total, "Imp_total")? != total {
        return Err(Error::new("Imp_total", "1610 item total mismatch"));
    }
    Ok(Prepared::new(scope, ws::FexAuthorize { cmp: Some(d) }))
}

impl Prepared<ws::FexAuthorize> {
    fn draft(&self, scope: &Scope) -> Result<&ws::ClsFexRequest, Error> {
        self.request(scope)?
            .cmp
            .as_ref()
            .ok_or(Error::new("Cmp", "missing invoice"))
    }

    /// Verify invoice and permit destination codes against a current
    /// `FEXGetPARAM_DST_pais` snapshot indexed by numeric country code.
    ///
    /// # Errors
    /// A missing country in a complete snapshot reports the affected field.
    /// Stale, inconsistent or insufficient evidence reports `catalog`.
    pub fn check_destinations(
        &self,
        scope: &Scope,
        countries: &Snapshot<ws::ClsFexResponseDstPais>,
        now: Instant,
    ) -> Result<(), Error> {
        let d = self.draft(scope)?;
        let check = |country: i64, field: &'static str| match countries.lookup(scope, now, country)
        {
            Lookup::Found(row)
                if row
                    .dst_codigo
                    .as_deref()
                    .and_then(|s| s.parse::<i64>().ok())
                    == Some(country) =>
            {
                Ok(())
            }
            Lookup::Absent => Err(Error::new(field, "country absent from complete catalog")),
            _ => Err(Error::new(
                "catalog",
                "missing, stale or inconsistent country evidence",
            )),
        };
        check(i64::from(d.dst_cmp), "Dst_cmp")?;
        if let Some(permits) = &d.permisos {
            for permit in &permits.permiso {
                let Nillable::Value(p) = permit else {
                    return Err(Error::new("Permisos", "nil permit"));
                };
                check(i64::from(p.dst_merc), "Dst_merc")?;
            }
        }
        Ok(())
    }

    /// Check the invoice language against a fresh, dated `FEXGetPARAM_Idiomas` response.
    ///
    /// # Errors
    /// Rejects changes in scope, business errors, expired or ambiguous codes.
    pub fn check_language(
        &self,
        scope: &Scope,
        response: &ws::FexGetParamIdiomasResponse,
    ) -> Result<(), Error> {
        let d = self.draft(scope)?;
        let invalid = Error::new("Idioma_cbte", "expected a unique current language");
        let result = response
            .fex_get_param_idiomas_result
            .as_ref()
            .ok_or(invalid)?;
        if result.fex_err.as_ref().is_some_and(|e| e.err_code != 0) {
            return Err(invalid);
        }
        let mut matches = result
            .fex_result_get
            .as_ref()
            .ok_or(invalid)?
            .cls_fex_response_idi
            .iter()
            .filter_map(|entry| match entry {
                Nillable::Value(row) if row.idi_id == d.idioma_cbte => Some(row),
                _ => None,
            });
        let row = matches.next().ok_or(invalid)?;
        if matches.next().is_some() {
            return Err(invalid);
        }
        crate::validation::active(
            row.idi_vig_desde.as_deref(),
            row.idi_vig_hasta.as_deref(),
            compact(d.fecha_cbte.as_deref())?,
        )
    }

    /// Prepare one lookup for every declared shipment permit and destination.
    /// Keep each request with its own response. The response omits both keys.
    ///
    /// # Errors
    /// Rejects changes of scope and missing permit details.
    pub fn permit_checks(
        &self,
        scope: &Scope,
    ) -> Result<Vec<Prepared<ws::FexCheckPermiso>>, Error> {
        let d = self.draft(scope)?;
        let Some(permits) = &d.permisos else {
            return Ok(Vec::new());
        };
        permits
            .permiso
            .iter()
            .map(|p| {
                let Nillable::Value(row) = p else {
                    return Err(Error::new("Permisos", "nil permit"));
                };
                Ok(Prepared::new(
                    scope,
                    ws::FexCheckPermiso {
                        id_permiso: row.id_permiso.clone(),
                        dst_merc: row.dst_merc,
                    },
                ))
            })
            .collect()
    }

    /// Prepare an exact voucher lookup for reconciliation.
    ///
    /// # Errors
    /// Rejects authorization scope changes.
    pub fn lookup(&self, scope: &Scope) -> Result<ws::FexGetCmp, Error> {
        let d = self.draft(scope)?;
        Ok(ws::FexGetCmp {
            cmp: Some(ws::ClsFexGetCmp {
                cbte_tipo: d.cbte_tipo,
                punto_vta: d.punto_vta,
                cbte_nro: d.cbte_nro,
            }),
        })
    }

    /// Classify a correlated export reply, preserving approval observations.
    /// Business rejection requires the exact operation ID, key and issuer.
    pub fn decision(&self, scope: &Scope, reply: &ws::FexAuthorizeResponse) -> Decision {
        let Ok(d) = self.draft(scope) else {
            return Decision::Pending;
        };
        let Some(result) = &reply.fex_authorize_result else {
            return Decision::Pending;
        };
        let Some(row) = &result.fex_result_auth else {
            return Decision::Pending;
        };
        let reasons = row
            .motivos_obs
            .as_deref()
            .is_some_and(|v| !v.trim().is_empty());
        if row.resultado.as_deref() == Some("R")
            && reasons
            && row.cae.as_deref().is_none_or(str::is_empty)
            && row.fch_venc_cae.as_deref().is_none_or(str::is_empty)
            && result.fex_err.as_ref().is_none_or(|e| e.err_code == 0)
            && row.id == d.id
            && issuer(scope).ok() == Some(row.cuit)
            && row.cbte_tipo == d.cbte_tipo
            && row.punto_vta == d.punto_vta
            && row.cbte_nro == d.cbte_nro
            && row.fch_cbte == d.fecha_cbte
        {
            return Decision::Rejected;
        }
        if self.approval(scope, reply).is_err() {
            return Decision::Pending;
        }
        Decision::authorized(reasons)
    }

    /// Classify a read-back of the reserved export number.
    pub fn recovery_status(&self, scope: &Scope, reply: &ws::FexGetCmpResponse) -> Decision {
        super::lookup_decision(self.recover(scope, reply), |r| {
            r.motivos_obs
                .as_deref()
                .is_some_and(|v| !v.trim().is_empty())
        })
    }

    /// Check issuer, request ID, voucher identity, issue date and CAE.
    ///
    /// # Errors
    /// Rejects any incomplete, mismatched or unapproved reply.
    pub fn approval<'a>(
        &self,
        scope: &Scope,
        reply: &'a ws::FexAuthorizeResponse,
    ) -> Result<&'a ws::ClsFexOutAuthorize, Error> {
        let d = self.draft(scope)?;
        let bad = Error::new("FEXResultAuth", "approval could not be correlated");
        let result = reply.fex_authorize_result.as_ref().ok_or(bad)?;
        let row = result.fex_result_auth.as_ref().ok_or(bad)?;
        if result.fex_err.as_ref().is_some_and(|e| e.err_code != 0)
            || row.id != d.id
            || row.cuit != issuer(scope)?
            || row.cbte_tipo != d.cbte_tipo
            || row.punto_vta != d.punto_vta
            || row.cbte_nro != d.cbte_nro
            || row.fch_cbte != d.fecha_cbte
            || row.resultado.as_deref() != Some("A")
            || !code(row.cae.as_deref())
            || compact(row.fch_venc_cae.as_deref())? < compact(row.fch_cbte.as_deref())?
        {
            return Err(bad);
        }
        Ok(row)
    }

    /// Recover the detail only when the original request ID, key, customer,
    /// amounts, items and associations match. Keep the full response for audit.
    ///
    /// # Errors
    /// Inconclusive results include item representation differences.
    pub fn recover<'a>(
        &self,
        scope: &Scope,
        reply: &'a ws::FexGetCmpResponse,
    ) -> Result<&'a ws::ClsFexGetCmpr, Error> {
        let d = self.draft(scope)?;
        let bad = Error::new("FEXResultGet", "lookup could not be correlated");
        let result = reply.fex_get_cmp_result.as_ref().ok_or(bad)?;
        let row = result.fex_result_get.as_ref().ok_or(bad)?;
        let quote = micros(&row.moneda_ctz, 4)?;
        if result.fex_err.as_ref().is_some_and(|e| e.err_code != 0)
            || row.cbte_tipo != d.cbte_tipo
            || row.punto_vta != d.punto_vta
            || row.cbte_nro != d.cbte_nro
            || row.resultado.as_deref() != Some("A")
            || !code(row.cae.as_deref())
            || compact(row.fch_venc_cae.as_deref())? < compact(row.fecha_cbte.as_deref())?
            || quote == 0
        {
            return Err(bad);
        }
        if row.id != d.id
            || row.fecha_cbte != d.fecha_cbte
            || row.cliente != d.cliente
            || row.domicilio_cliente != d.domicilio_cliente
            || row.forma_pago != d.forma_pago
            || row.fecha_pago != d.fecha_pago
            || row.idioma_cbte != d.idioma_cbte
            || row.obs != d.obs
            || row.obs_comerciales != d.obs_comerciales
            || row.incoterms != d.incoterms
            || row.incoterms_ds != d.incoterms_ds
            || row.can_mis_mon_ext != d.can_mis_mon_ext
            || row.permiso_existente != d.permiso_existente
            || row.opcionales != d.opcionales
            || row.actividades != d.actividades
            || row.dst_cmp != d.dst_cmp
            || row.id_impositivo != d.id_impositivo
            || row.cuit_pais_cliente != d.cuit_pais_cliente
            || row.tipo_expo != d.tipo_expo
            || row.moneda_id != d.moneda_id
            || row.items != d.items
            || row.cmps_asoc != d.cmps_asoc
            || row.permisos != d.permisos
            || fixed(&row.imp_total, "Imp_total")? != fixed(&d.imp_total, "Imp_total")?
            || d.moneda_ctz
                .as_ref()
                .map(|q| micros(q, 4))
                .transpose()?
                .is_some_and(|n| n != quote)
        {
            return Err(super::CONFLICT);
        }
        Ok(row)
    }
}

impl Prepared<ws::FexCheckPermiso> {
    /// Return the checked permit and destination for an affirmative reply.
    /// Pair this response with its original call because ARCA only echoes status.
    ///
    /// # Errors
    /// Rejects changed scope, business errors or any status other than `OK`.
    pub fn confirm_permit(
        &self,
        scope: &Scope,
        reply: &ws::FexCheckPermisoResponse,
    ) -> Result<&ws::FexCheckPermiso, Error> {
        let request = self.request(scope)?;
        let invalid = Error::new("Permisos", "unconfirmed permit and destination");
        let result = reply.fex_check_permiso_result.as_ref().ok_or(invalid)?;
        if result.fex_err.as_ref().is_some_and(|err| err.err_code != 0)
            || result
                .fex_result_get
                .as_ref()
                .and_then(|row| row.status.as_deref())
                != Some("OK")
        {
            return Err(invalid);
        }
        Ok(request)
    }
}
