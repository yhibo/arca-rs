//! Conservative decisions for explicitly paired, same-scope replies.
#[cfg(feature = "specialized")]
use crate::catalog::Scope;
use crate::{batch::Outcome, validation};
#[cfg(feature = "specialized")]
use arca_rs::Nillable;
use arca_rs::services::wsfev1 as fe;

/// Fiscal decision for one submission or its exact read-back. None of these
/// variants authorizes a retry. Preserve the original request and reply.
#[must_use]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Decision {
    /// Correlated approval without reported observations.
    Approved,
    /// Correlated approval with observations. Inspect the original messages.
    Observed,
    /// Explicit rejection of this request, never inferred from a missing lookup.
    Rejected,
    /// A valid authorization at the requested key contains different detail.
    /// Inspect wire formatting and omitted fields before assuming another sale.
    Conflict,
    /// Missing, stale, failed, uncorrelated or otherwise insufficient evidence.
    Pending,
}

impl Decision {
    pub(crate) fn authorized(observed: bool) -> Self {
        if observed {
            Self::Observed
        } else {
            Self::Approved
        }
    }
}

fn observed(notes: &Option<fe::ArrayOfObs>) -> bool {
    notes.as_ref().is_some_and(|v| !v.obs.is_empty())
}

impl Outcome<'_> {
    /// Preserve the distinction between a clean approval and one with observations.
    pub fn decision(self) -> Decision {
        match self {
            Self::Approved(row) => Decision::authorized(observed(&row.observaciones)),
            Self::Rejected(_) => Decision::Rejected,
            Self::Unresolved => Decision::Pending,
        }
    }
}

pub(crate) fn valid_cae(code: Option<&str>, issued: Option<&str>, expiry: Option<&str>) -> bool {
    const WIDTH: usize = 14;
    let (Some(code), Some(issued), Some(expiry)) = (code, issued, expiry) else {
        return false;
    };
    code.len() == WIDTH
        && code.bytes().all(|b| b.is_ascii_digit())
        && code.bytes().any(|b| b != b'0')
        && validation::date(issued, "CbteFch").is_ok()
        && validation::date(expiry, "CAEFchVto").is_ok()
        && issued <= expiry
}

pub(crate) fn correlate<'a>(
    origin: &fe::FeCaeDetRequest,
    row: &'a fe::FeCaeDetResponse,
    summary: &str,
) -> Outcome<'a> {
    if row.cbte_desde != origin.cbte_desde
        || row.cbte_hasta != origin.cbte_hasta
        || row.concepto != origin.concepto
        || row.doc_tipo != origin.doc_tipo
        || row.doc_nro != origin.doc_nro
        || row.cbte_fch != origin.cbte_fch
    {
        return Outcome::Unresolved;
    }
    match row.resultado.as_deref() {
        Some("A")
            if matches!(summary, "A" | "P")
                && valid_cae(
                    row.cae.as_deref(),
                    row.cbte_fch.as_deref(),
                    row.cae_fch_vto.as_deref(),
                ) =>
        {
            Outcome::Approved(row)
        }
        Some("R")
            if matches!(summary, "R" | "P")
                && row.cae.as_deref().is_none_or(str::is_empty)
                && row.cae_fch_vto.as_deref().is_none_or(str::is_empty) =>
        {
            Outcome::Rejected(row)
        }
        _ => Outcome::Unresolved,
    }
}

#[cfg(feature = "specialized")]
pub(crate) fn single(
    scope: &Scope,
    h: &fe::FeCaeCabRequest,
    r: &fe::FeCaeDetRequest,
    reply: &fe::FeCaeSolicitarResponse,
) -> Decision {
    let Some(result) = &reply.fe_cae_solicitar_result else {
        return Decision::Pending;
    };
    let (Some(header), Some(details)) = (&result.fe_cab_resp, &result.fe_det_resp) else {
        return Decision::Pending;
    };
    let [Nillable::Value(row)] = details.fe_cae_det_response.as_slice() else {
        return Decision::Pending;
    };
    if result.errors.as_ref().is_some_and(|e| !e.err.is_empty())
        || header.cant_reg != 1
        || h.cant_reg != 1
        || scope.issuer.as_str().parse::<i64>().ok() != Some(header.cuit)
        || header.pto_vta != h.pto_vta
        || header.cbte_tipo != h.cbte_tipo
        || !matches!(header.resultado.as_deref(), Some("A" | "R"))
    {
        return Decision::Pending;
    }
    correlate(r, row, header.resultado.as_deref().unwrap_or_default()).decision()
}

/// Consultations return authorized rows, never infer rejection from absence.
pub(crate) fn status(
    h: &fe::FeCaeCabRequest,
    r: &fe::FeCaeDetRequest,
    reply: &fe::FeCompConsultarResponse,
) -> Decision {
    let Some(result) = &reply.fe_comp_consultar_result else {
        return Decision::Pending;
    };
    let Some(v) = &result.result_get else {
        return Decision::Pending;
    };
    if result.errors.is_some()
        || v.resultado.as_deref() != Some("A")
        || v.emision_tipo.as_deref() != Some("CAE")
        || !valid_cae(
            v.cod_autorizacion.as_deref(),
            v.cbte_fch.as_deref(),
            v.fch_vto.as_deref(),
        )
        || v.pto_vta != h.pto_vta
        || v.cbte_tipo != h.cbte_tipo
        || v.cbte_desde != r.cbte_desde
        || v.cbte_hasta != r.cbte_hasta
    {
        return Decision::Pending;
    }
    compare(r, v)
}

pub(crate) fn compare(r: &fe::FeCaeDetRequest, v: &fe::FeCompConsResponse) -> Decision {
    if v.doc_nro != r.doc_nro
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
        return Decision::Conflict;
    }
    Decision::authorized(observed(&v.observaciones))
}

pub(crate) fn confirmed<'a>(
    h: &fe::FeCaeCabRequest,
    r: &fe::FeCaeDetRequest,
    reply: &'a fe::FeCompConsultarResponse,
) -> Option<&'a fe::FeCompConsResponse> {
    match status(h, r, reply) {
        Decision::Approved | Decision::Observed => {
            reply.fe_comp_consultar_result.as_ref()?.result_get.as_ref()
        }
        _ => None,
    }
}
