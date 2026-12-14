//! Direct results and independent lookups for a persisted application request.
//! Both BFE and SEG additional developer guides distinguish A and R from
//! transport failures. Observations are kept separately from error codes.

use super::{Cuit, Error, Reference, fmt, wsbfe, wsbfev1, wsseg};
use arca_rs::Nillable;
use time::{Date, macros::format_description};

/// Assessment of one correlated BFE or SEG response. Preserve the full
/// envelope, including observations, events and the original request.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
#[must_use]
pub enum Decision {
    /// A matched approval has a CAE and a consistent expiry.
    Approved,
    /// A matched approval also carries observations requiring review.
    ApprovedWithObservations,
    /// A matched R carries a reason and no CAE.
    Rejected,
    /// Missing, incomplete or unfamiliar evidence. Do not send again.
    Pending,
    /// Contradictory data. Stop automatic processing.
    Conflict,
}

/// A saved request for one exact service, issuer and catalog date.
/// The caller must verify environment, permissions and current role separately.
pub struct Submission<'a, T> {
    request: &'a T,
    issuer: i64,
    day: Date,
}

impl<T> fmt::Debug for Submission<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Submission([redacted])")
    }
}

fn date(raw: Option<&str>) -> Option<Date> {
    let value = raw?;
    if value.len() != "YYYYMMDD".len() || value.starts_with("0000") {
        return None;
    }
    Date::parse(value, format_description!("[year][month][day]")).ok()
}

fn decision(
    day: Date,
    status: Option<&str>,
    code: Option<&str>,
    expiry: Option<&str>,
    observation: Option<&str>,
) -> Decision {
    const CAE_WIDTH: usize = 14;
    let code = code.unwrap_or_default();
    let observed = observation.is_some_and(|s| !s.trim().is_empty());
    match status {
        Some("R") if !code.trim().is_empty() || expiry.is_some_and(|s| !s.trim().is_empty()) => {
            Decision::Conflict
        }
        Some("R") if observed => Decision::Rejected,
        Some("A")
            if code.len() == CAE_WIDTH
                && code.bytes().all(|b| b.is_ascii_digit())
                && code.bytes().any(|b| b != b'0') =>
        {
            match date(expiry) {
                Some(until) if until < day => Decision::Conflict,
                Some(_) if observed => Decision::ApprovedWithObservations,
                Some(_) => Decision::Approved,
                None => Decision::Pending,
            }
        }
        _ => Decision::Pending,
    }
}

macro_rules! contract {
    ($ws:ident, $bind:ident, $request:ident, $catalog:ident, $catalog_field:ident, $rows:ident,
     $issue:ident, $issued:ident, $result:ident, $lookup:ident, $looked_up:ident, $get:ident,
     $error:ident, $($extra:ident),*) => {
        impl Reference {
            /// Bind the exact stored request and a complete voucher type
            /// catalog to the authorized represented issuer. The strict
            /// profile requires an explicit issue date, rate and priced rows.
            ///
            /// # Errors
            /// Rejects inconsistent keys and missing, ambiguous or expired codes.
            pub fn $bind<'a>(&self, issuer: &Cuit, request: &'a $ws::$request, catalog: &$ws::$catalog)
                -> Result<Submission<'a, $ws::$request>, Error> {
                let day = date(request.fecha_cbte.as_deref()).ok_or(Error::Invalid("fechaCbte"))?;
                if crate::numeric_cuit(issuer)? != self.issuer
                    || request.id <= 0
                    || (request.tipo_cbte, request.punto_vta, request.cbte_nro) != (self.kind, self.point, self.number)
                    || request.imp_moneda_id.as_ref() != Some(&self.currency)
                    || request.imp_total != self.total || request.imp_moneda_ctz.is_none()
                    || request.items.as_ref().is_none_or(|list| list.item.is_empty()
                        || list.item.iter().any(|i| matches!(i, Nillable::Nil))) {
                    return Err(Error::Invalid("request"));
                }
                let bad = Error::Catalog("tipoCbte");
                let response = catalog.$catalog_field.as_ref().ok_or(bad)?;
                if response.$error.as_ref().is_none_or(|e| e.err_code != 0) {
                    return Err(bad);
                }
                let rows = &response.$get.as_ref().ok_or(bad)?.$rows;
                let mut found = false;
                for row in rows {
                    let Nillable::Value(row) = row else { return Err(bad) };
                    if row.cbte_id == self.kind {
                        if found || date(row.cbte_vig_desde.as_deref()).is_none_or(|start| start > day)
                            || row.cbte_vig_hasta.as_deref().filter(|s| !s.is_empty())
                                .is_some_and(|end| date(Some(end)).is_none_or(|until| until < day)) {
                            return Err(bad);
                        }
                        found = true;
                    }
                }
                if !found { return Err(bad); }
                Ok(Submission { request, day, issuer: self.issuer })
            }
        }

        impl Submission<'_, $ws::$request> {
            /// Classify a direct response after checking the request ID, issuer,
            /// date and service error block. The direct reply omits most fields.
            pub fn review(&self, reply: &$ws::$issue) -> Decision {
                let Some(result) = &reply.$issued else { return Decision::Pending };
                if result.$error.as_ref().is_none_or(|e| e.err_code != 0) { return Decision::Pending; }
                let Some(row) = &result.$result else { return Decision::Pending };
                if (row.id, row.cuit) != (self.request.id, self.issuer)
                    || row.fch_cbte != self.request.fecha_cbte { return Decision::Conflict; }
                if !matches!(row.reproceso.as_deref(), Some("S" | "N")) { return Decision::Pending; }
                decision(self.day, row.resultado.as_deref(), row.cae.as_deref(),
                    row.fch_venc_cae.as_deref(), row.obs.as_deref())
            }

            /// Match a fresh lookup including recipient, all echoed amounts,
            /// exchange rate, items and service-specific fields. A different
            /// decimal spelling needs manual review. The BFE zone is not echoed.
            pub fn recover(&self, reply: &$ws::$lookup) -> Decision {
                let Some(result) = &reply.$looked_up else { return Decision::Pending };
                if result.$error.as_ref().is_none_or(|e| e.err_code != 0) { return Decision::Pending; }
                let Some(row) = &result.$get else { return Decision::Pending };
                let original = self.request;
                if row.cuit != self.issuer || row.id != original.id || row.tipo_doc != original.tipo_doc
                    || row.nro_doc != original.nro_doc || row.tipo_cbte != original.tipo_cbte
                    || row.punto_vta != original.punto_vta || row.cbte_nro != original.cbte_nro
                    || row.imp_total != original.imp_total || row.imp_tot_conc != original.imp_tot_conc
                    || row.imp_neto != original.imp_neto || row.impto_liq != original.impto_liq
                    || row.impto_liq_rni != original.impto_liq_rni || row.imp_op_ex != original.imp_op_ex
                    || row.imp_perc != original.imp_perc || row.imp_iibb != original.imp_iibb
                    || row.imp_perc_mun != original.imp_perc_mun || row.imp_internos != original.imp_internos
                    || row.imp_moneda_id != original.imp_moneda_id
                    || Some(&row.imp_moneda_ctz) != original.imp_moneda_ctz.as_ref()
                    || row.fecha_cbte_orig != original.fecha_cbte
                    || row.fecha_cbte_cae.as_deref().filter(|s| !s.is_empty())
                        .is_some_and(|s| Some(s) != original.fecha_cbte.as_deref())
                    || row.condicion_iva_receptor_id != original.condicion_iva_receptor_id
                    || row.can_mis_mon_ext != original.can_mis_mon_ext || row.items != original.items
                    $(|| row.$extra != original.$extra)* { return Decision::Conflict; }
                decision(self.day, row.resultado.as_deref(), row.cae.as_deref(),
                    row.fch_venc_cae.as_deref(), row.obs.as_deref())
            }
        }
    };
}

macro_rules! bond {
    ($service:ident, $method:ident $(, $extra:ident)*) => {
        contract!($service, $method, ClsBfeRequest, BfeGetParamTipoCbteResponse,
            bfe_get_param_tipo_cbte_result, cls_bfe_response_tipo_cbte, BfeAuthorizeResponse,
            bfe_authorize_result, bfe_result_auth, BfeGetCmpResponse, bfe_get_cmp_result,
            bfe_result_get, bfe_err, cbtes_asoc $(, $extra)*);
    }
}
bond!(wsbfev1, bind_bond, fecha_vto_pago, opcionales);
bond!(wsbfe, bind_legacy_bond);
contract!(
    wsseg,
    bind_surety,
    ClsSegRequest,
    SegGetParamTipoCbteResponse,
    seg_get_param_tipo_cbte_result,
    cls_seg_response_tipo_cbte,
    SegAuthorizeResponse,
    seg_authorize_result,
    seg_result_auth,
    SegGetCmpResponse,
    seg_get_cmp_result,
    seg_result_get,
    seg_err,
    imp_otrib_prov
);
