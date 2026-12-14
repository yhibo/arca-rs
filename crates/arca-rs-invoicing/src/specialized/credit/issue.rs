//! Convert the ordinary draft's amounts and class into one MiPyME CAE request.

use super::super::{code, compact};
use super::{
    Amount, Channel, Error, Evidence, Plan, Role, UNRESOLVED, fixed, iso, issuer, series, ws,
};
use crate::{Concept, Currency, Recipient, Validated, VatStatus, Voucher, request};
use arca_rs::{Cuit, Nillable, services::wsfev1 as fe};
use std::collections::BTreeSet;

const CBU_ID: &str = "2101";
const CHANNEL_ID: &str = "27";
const ANNULMENT_ID: &str = "22";
const CBU_LENGTH: usize = 22;
pub(super) const DELIVERY_NOTE: i16 = 91;
// WSFEv1 10016 and 10152. Notes cannot be future-dated.
const MAX_AGE: i64 = 5;
const MAX_ADVANCE: i64 = 1;

/// Result of the dated buyer query. Other eligibility rules remain external.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Obligation {
    /// The registry expressly reported N for this buyer and date.
    NotObligated,
    /// The registry reported S, but the amount is below the threshold.
    BelowThreshold,
    /// The peso amount meets or exceeds the returned threshold.
    AtOrAboveThreshold,
}

/// An ordinary registered, confirmed and unused delivery note. Check those
/// conditions externally for this exact identity before supplying the row.
pub struct DeliveryNote<'a> {
    /// Original delivery note, code 91, issued by the seller.
    pub id: &'a ws::IdComprobanteType,
    /// Recipient verified against the original delivery note.
    pub buyer: &'a Cuit,
    /// Date on the original, `YYYYMMDD`.
    pub issued: &'a str,
}

/// Current seller instructions for this invoice. Keep these fields private.
pub struct InvoiceTerms<'a> {
    /// Payment due date in WSFE format (`YYYYMMDD`).
    pub due: &'a str,
    /// Owner of the active CBU verified with ARCA.
    pub registered_owner: &'a Cuit,
    /// Verified CBU, retaining all leading zeros.
    pub registered_cbu: &'a str,
    /// Chosen circulation route.
    pub channel: Channel,
    /// All confirmed ordinary remitos for this sale. Use an empty slice only
    /// when the operation requires none.
    pub delivery_notes: &'a [DeliveryNote<'a>],
}

impl Evidence {
    /// Prepare the dated buyer query in ISO format, without a fixed threshold.
    ///
    /// # Errors
    /// Rejects an ineligible role, self-billing or a malformed issue date.
    pub fn threshold(
        &self,
        buyer: &Cuit,
        issued: &str,
    ) -> Result<Plan<'_, ws::ConsultarMontoObligadoRecepcion>, Error> {
        self.role(Role::Issuer)?;
        if buyer == &self.scope.issuer || buyer.as_str().starts_with('0') {
            return Err(Error::new(
                "cuitConsultada",
                "expected a separate registered buyer",
            ));
        }
        iso(Some(issued))?;
        Ok(self.plan(ws::ConsultarMontoObligadoRecepcion {
            cuit_consultada: buyer.as_str().parse().map_err(|_| super::BAD_ID)?,
            fecha_emision: issued.to_owned(),
        }))
    }
}

fn option(id: &str, value: &str) -> Nillable<fe::Opcional> {
    fe::Opcional {
        id: Some(id.into()),
        valor: Some(value.into()),
    }
    .into()
}

fn delivery_notes(
    terms: &InvoiceTerms<'_>,
    owner: i64,
    buyer: i64,
    date: time::Date,
) -> Result<Option<fe::ArrayOfCbteAsoc>, Error> {
    if terms.delivery_notes.is_empty() {
        return Ok(None);
    }
    let mut seen = BTreeSet::new();
    let mut rows = Vec::with_capacity(terms.delivery_notes.len());
    for note in terms.delivery_notes {
        let id = note.id;
        series(id.pto_vta, id.nro_cmp)?;
        if id.cod_tipo_cmp != DELIVERY_NOTE
            || id.cuit_emisor != owner
            || note.buyer.as_str().parse::<i64>().ok() != Some(buyer)
            || compact(Some(note.issued))? > date
            || !seen.insert((id.pto_vta, id.nro_cmp))
        {
            return Err(Error::new(
                "CbtesAsoc",
                "invalid or duplicate confirmed delivery note",
            ));
        }
        rows.push(
            fe::CbteAsoc {
                tipo: i32::from(DELIVERY_NOTE),
                pto_vta: id.pto_vta,
                nro: id.nro_cmp,
                cuit: Some(owner.to_string()),
                cbte_fch: Some(note.issued.to_owned()),
            }
            .into(),
        );
    }
    Ok(Some(fe::ArrayOfCbteAsoc { cbte_asoc: rows }))
}

fn kind(v: Voucher) -> i32 {
    match v {
        Voucher::InvoiceA => 201,
        Voucher::DebitA => 202,
        Voucher::CreditA => 203,
        Voucher::InvoiceB => 206,
        Voucher::DebitB => 207,
        Voucher::CreditB => 208,
        Voucher::InvoiceC => 211,
        Voucher::DebitC => 212,
        Voucher::CreditC => 213,
    }
}

fn detail(
    e: &Evidence,
    d: &Validated<'_>,
    number: u32,
    note: bool,
) -> Result<fe::FeCaeDetRequest, Error> {
    e.role(Role::Issuer)?;
    let delta = (d.date - e.today).whole_days();
    if delta < -MAX_AGE
        || delta > if note { 0 } else { MAX_ADVANCE }
        || (delta > 0 && d.date.month() != e.today.month())
    {
        return Err(Error::new("CbteFch", "outside the MiPyME issue window"));
    }
    if d.draft.issuer != &e.scope.issuer
        || !matches!(d.draft.recipient, Recipient::Taxpayer(..))
        || !matches!(
            d.status,
            VatStatus::Registered | VatStatus::Monotributo | VatStatus::Exempt
        )
        || !matches!(d.draft.currency, Currency::Pesos)
        || d.options.is_some()
        || d.activities.is_some()
        || d.buyers.is_some()
    {
        return Err(Error::new(
            "draft",
            "expected a single registered buyer and ordinary peso sale",
        ));
    }
    // The narrower FCE issue window above replaces the ordinary goods month rule.
    request::detail(d, number, d.draft.issue_date)
}

fn submit<'e>(
    e: &'e Evidence,
    d: &Validated<'_>,
    row: fe::FeCaeDetRequest,
) -> Result<Plan<'e, fe::FeCaeSolicitar>, Error> {
    let header = fe::FeCaeCabRequest {
        cant_reg: 1,
        pto_vta: i32::try_from(d.draft.point_of_sale).map_err(|_| super::BAD_ID)?,
        cbte_tipo: kind(d.draft.voucher),
    };
    Ok(e.plan(fe::FeCaeSolicitar {
        fe_cae_req: Some(fe::FeCaeRequest {
            fe_cab_req: Some(header),
            fe_det_req: Some(fe::ArrayOfFecaeDetRequest {
                fe_cae_det_request: vec![row.into()],
            }),
        }),
    }))
}

impl<'e> Plan<'e, ws::ConsultarMontoObligadoRecepcion> {
    /// Interpret the response to this exact request. It does not echo the
    /// buyer or date. Persist their association in your application.
    ///
    /// # Errors
    /// Missing, observed, inconsistent or failed responses are inconclusive.
    pub fn obligation(
        &self,
        reply: &ws::ConsultarMontoObligadoRecepcionResponse,
        pesos: Amount,
    ) -> Result<Obligation, Error> {
        self.evidence.current()?;
        let r = &reply.consultar_monto_obligado_recepcion_return;
        if r.array_errores.is_some()
            || r.array_errores_formato.is_some()
            || r.array_observacion.is_some()
        {
            return Err(UNRESOLVED);
        }
        match (r.obligado.as_deref(), r.monto_desde.as_ref()) {
            (Some("N"), None) => Ok(Obligation::NotObligated),
            (Some("S"), Some(limit)) => {
                let threshold = fixed(limit, "montoDesde")?;
                if threshold.cents() == 0 {
                    return Err(UNRESOLVED);
                }
                Ok(if pesos.cents() >= threshold.cents() {
                    Obligation::AtOrAboveThreshold
                } else {
                    Obligation::BelowThreshold
                })
            }
            _ => Err(UNRESOLVED),
        }
    }

    /// Prepare one WSFEv1 FCE A/B/C using the dated registry response,
    /// independently verified account, remitos and a reserved voucher number.
    ///
    /// # Errors
    /// Rejects unmet thresholds, different buyers or dates, missing CBU,
    /// invalid due dates and unsupported special regimes.
    pub fn invoice(
        &self,
        reply: &ws::ConsultarMontoObligadoRecepcionResponse,
        d: &Validated<'_>,
        number: u32,
        terms: &InvoiceTerms<'_>,
    ) -> Result<Plan<'e, fe::FeCaeSolicitar>, Error> {
        let e = self.evidence;
        let mut row = detail(e, d, number, false)?;
        if !matches!(
            d.draft.voucher,
            Voucher::InvoiceA | Voucher::InvoiceB | Voucher::InvoiceC
        ) || row.doc_nro != self.request.cuit_consultada
            || d.date != iso(Some(&self.request.fecha_emision))?
            || self.obligation(reply, d.totals.total)? != Obligation::AtOrAboveThreshold
        {
            return Err(Error::new(
                "obligado",
                "invoice must match the dated buyer and meet the threshold",
            ));
        }
        if terms.registered_owner != d.draft.issuer
            || terms.registered_cbu.len() != CBU_LENGTH
            || !terms.registered_cbu.bytes().all(|b| b.is_ascii_digit())
            || terms.registered_cbu.bytes().all(|b| b == b'0')
        {
            return Err(Error::new(
                "2101",
                "expected a registered 22-digit CBU owned by the issuer",
            ));
        }
        if compact(Some(terms.due))? < d.date.max(e.today)
            || row
                .fch_vto_pago
                .as_deref()
                .is_some_and(|date| date != terms.due)
        {
            return Err(Error::new("FchVtoPago", "10164 payment due date conflict"));
        }
        row.fch_vto_pago = Some(terms.due.to_owned());
        row.cbtes_asoc = delivery_notes(terms, issuer(&e.scope)?, row.doc_nro, d.date)?;
        row.opcionales = Some(fe::ArrayOfOpcional {
            opcional: vec![
                option(CBU_ID, terms.registered_cbu),
                option(CHANNEL_ID, terms.channel.code()),
            ],
        });
        submit(e, d, row)
    }
}

impl<'e> super::Account<'e, '_> {
    /// Prepare a goods note against this account's original invoice. Use an
    /// ordinary note draft with exactly one same-class invoice reference.
    /// Rejected invoices allow only a full credit annulment.
    ///
    /// # Errors
    /// Rejects mismatched references, amounts, expired acceptance windows,
    /// existing adjustments and unsupported account states.
    pub fn note(
        &self,
        d: &Validated<'_>,
        number: u32,
    ) -> Result<Plan<'e, fe::FeCaeSolicitar>, Error> {
        let e = self.evidence;
        let mut row = detail(e, d, number, true)?;
        let original = &self.data.factura;
        let kind = kind(d.draft.voucher);
        let bad = Error::new(
            "CbtesAsoc",
            "expected one matching goods invoice eligible for this note",
        );
        let [Nillable::Value(reference)] =
            row.cbtes_asoc.as_mut().ok_or(bad)?.cbte_asoc.as_mut_slice()
        else {
            return Err(bad);
        };
        let class = super::INVOICES
            .iter()
            .position(|&v| v == original.cod_tipo_cmp)
            .ok_or(bad)?;
        let credit = kind == i32::from(super::CREDITS[class]);
        if !matches!(d.draft.concept, Concept::Goods)
            || self.data.array_notas_dc_asociadas.is_some()
            || original.cod_moneda != super::PESOS
            || row.doc_nro != original.cuit_receptor
            || (!credit && kind != i32::from(super::DEBITS[class]))
            || reference.tipo
                != [
                    Voucher::InvoiceA as i32,
                    Voucher::InvoiceB as i32,
                    Voucher::InvoiceC as i32,
                ][class]
            || reference.pto_vta != original.ptovta
            || reference.nro != original.nro_cmp
            || compact(reference.cbte_fch.as_deref())? != iso(Some(&original.fecha_emision))?
        {
            return Err(bad);
        }
        let total = fixed(&original.importe_total, "importeTotal")?;
        let annul = match (
            self.data.estado_cta_cte.estado.as_str(),
            original.estado.estado.as_str(),
        ) {
            ("Rechazada", "Rechazado") if credit && d.totals.total == total => "S",
            ("Modificable", "Recepcionado" | "PendienteRecepcion")
                if !credit || d.totals.total.cents() <= total.cents() =>
            {
                self.open_window()?;
                "N"
            }
            _ => return Err(bad),
        };
        reference.tipo = original.cod_tipo_cmp.into();
        row.opcionales = Some(fe::ArrayOfOpcional {
            opcional: vec![option(ANNULMENT_ID, annul)],
        });
        submit(e, d, row)
    }
}

impl<'e> Plan<'e, fe::FeCaeSolicitar> {
    fn parts(&self) -> Result<(&fe::FeCaeCabRequest, &fe::FeCaeDetRequest), Error> {
        self.evidence.current()?;
        let req = self.request.fe_cae_req.as_ref().ok_or(UNRESOLVED)?;
        let [Nillable::Value(row)] = req
            .fe_det_req
            .as_ref()
            .ok_or(UNRESOLVED)?
            .fe_cae_det_request
            .as_slice()
        else {
            return Err(UNRESOLVED);
        };
        Ok((req.fe_cab_req.as_ref().ok_or(UNRESOLVED)?, row))
    }

    /// Prepare the exact WSFE consultation after an uncertain submission.
    ///
    /// # Errors
    /// Rejects stale evidence.
    pub fn lookup(&self) -> Result<Plan<'e, fe::FeCompConsultar>, Error> {
        let (h, r) = self.parts()?;
        Ok(self.evidence.plan(fe::FeCompConsultar {
            fe_comp_cons_req: Some(fe::FeCompConsultaReq {
                cbte_tipo: h.cbte_tipo,
                pto_vta: h.pto_vta,
                cbte_nro: r.cbte_desde,
            }),
        }))
    }

    /// Match a CAE lookup against the complete original business payload.
    /// Decimal spelling or optional-field differences remain inconclusive.
    ///
    /// # Errors
    /// Rejects stale evidence, faults, missing approvals and any difference.
    pub fn recover<'r>(
        &self,
        reply: &'r fe::FeCompConsultarResponse,
    ) -> Result<&'r fe::FeCompConsResponse, Error> {
        let (h, r) = self.parts()?;
        let result = reply.fe_comp_consultar_result.as_ref().ok_or(UNRESOLVED)?;
        let v = result.result_get.as_ref().ok_or(UNRESOLVED)?;
        if result.errors.is_some()
            || v.resultado.as_deref() != Some("A")
            || v.emision_tipo.as_deref() != Some("CAE")
            || !code(v.cod_autorizacion.as_deref())
            || compact(v.fch_vto.as_deref())? < compact(v.cbte_fch.as_deref())?
            || v.pto_vta != h.pto_vta
            || v.cbte_tipo != h.cbte_tipo
            || v.cbte_desde != r.cbte_desde
            || v.cbte_hasta != r.cbte_hasta
            || v.doc_nro != r.doc_nro
            || v.doc_tipo != r.doc_tipo
            || v.concepto != r.concepto
            || v.cbte_fch != r.cbte_fch
            || v.imp_total != r.imp_total
            || v.imp_tot_conc != r.imp_tot_conc
            || v.imp_neto != r.imp_neto
            || v.imp_op_ex != r.imp_op_ex
            || v.imp_trib != r.imp_trib
            || v.imp_iva != r.imp_iva
            || v.fch_serv_desde != r.fch_serv_desde
            || v.fch_serv_hasta != r.fch_serv_hasta
            || v.fch_vto_pago != r.fch_vto_pago
            || v.mon_id != r.mon_id
            || v.mon_cotiz != r.mon_cotiz
            || v.can_mis_mon_ext != r.can_mis_mon_ext
            || v.condicion_iva_receptor_id != r.condicion_iva_receptor_id
            || v.cbtes_asoc != r.cbtes_asoc
            || v.tributos != r.tributos
            || v.iva != r.iva
            || v.opcionales != r.opcionales
            || v.compradores != r.compradores
            || v.periodo_asoc != r.periodo_asoc
            || v.actividades != r.actividades
        {
            return Err(UNRESOLVED);
        }
        Ok(v)
    }
}
