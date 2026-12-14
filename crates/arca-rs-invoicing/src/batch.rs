//! Split a numbered sequence into CAE requests and classify each returned
//! position. An unconfirmed position always needs reconciliation.

use crate::{Error, Validated, catalog::Scope, request, validation};
use arca_rs::{Nillable, services::wsfev1 as fe};
use std::{collections::BTreeMap, fmt};

const MAX_ROWS: usize = 9_998; // FECAESolicitar rule 10001.
const CAE_WIDTH: usize = 14;

/// Current maximum from `FECompTotXRequest`, capped by rule 10001.
#[derive(Clone, Copy, Debug)]
pub struct Limit(usize);

impl Limit {
    /// Read the current maximum. Do this for the applicable environment.
    ///
    /// # Errors
    /// Rejects missing, failed or nonpositive results.
    pub fn from_response(response: &fe::FeCompTotXRequestResponse) -> Result<Self, Error> {
        let rows = response
            .fe_comp_tot_x_request_result
            .as_ref()
            .filter(|r| r.errors.as_ref().is_none_or(|e| e.err.is_empty()))
            .and_then(|r| usize::try_from(r.reg_x_req).ok())
            .filter(|&n| n > 0)
            .ok_or(Error::new(
                "RegXReq",
                "10003 requires a positive current batch limit",
            ))?;
        Ok(Self(rows.min(MAX_ROWS)))
    }
}

/// One request position after matching a reply against the submitted data.
#[derive(Debug, Clone, Copy)]
#[must_use]
pub enum Outcome<'a> {
    /// Matching approval, with its original CAE, expiration and observations.
    Approved(&'a fe::FeCaeDetResponse),
    /// Explicit rejection of this position. Inspect the original observations.
    Rejected(&'a fe::FeCaeDetResponse),
    /// Missing, inconsistent or unprocessed. Reconcile before resubmission.
    Unresolved,
}

/// One immutable request for an issuer, point of sale and voucher type.
pub struct Batch {
    scope: Scope,
    request: fe::FeCaeSolicitar,
    first: i64,
    count: usize,
}

impl fmt::Debug for Batch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Batch([redacted])")
    }
}

impl Batch {
    /// Partition in input order whenever the series changes or reaches the
    /// current limit. Numbers must already be reserved for this issuer.
    ///
    /// # Errors
    /// Rejects empty batches, mismatched issuers, numbering gaps, backwards
    /// dates or any invalid single-item request.
    pub fn plan<'a>(
        scope: &Scope,
        limit: Limit,
        submission_date: &str,
        entries: impl IntoIterator<Item = (u32, &'a Validated<'a>)>,
    ) -> Result<Vec<Self>, Error> {
        let mut batches = Vec::new();
        let mut previous = BTreeMap::new();
        let mut current = None;
        let mut items = Vec::new();
        for (number, invoice) in entries {
            if invoice.draft.issuer != &scope.issuer {
                return Err(Error::new("Cuit", "batch includes another issuer"));
            }
            let point = i32::try_from(invoice.draft.point_of_sale)
                .map_err(|_| Error::new("PtoVta", "out of range"))?;
            let key = (point, invoice.draft.voucher as i32);
            let detail = request::detail(invoice, number, submission_date)?;
            if let Some((last, date)) = previous.insert(key, (number, invoice.date))
                && (last + 1 != number || date > invoice.date)
            {
                return Err(Error::new(
                    "CbteDesde",
                    "10016 requires consecutive numbers and nondecreasing dates in each series",
                ));
            }
            if let Some(series) = current
                && (key != series || items.len() == limit.0)
            {
                batches.push(Self::group(scope, series, std::mem::take(&mut items))?);
            }
            items.push(detail);
            current = Some(key);
        }
        let series = current.ok_or(Error::new("CantReg", "10001 requires at least one voucher"))?;
        batches.push(Self::group(scope, series, items)?);
        Ok(batches)
    }

    fn group(
        scope: &Scope,
        (pto_vta, cbte_tipo): (i32, i32),
        items: Vec<fe::FeCaeDetRequest>,
    ) -> Result<Self, Error> {
        let first = items
            .first()
            .ok_or(Error::new("CantReg", "empty batch"))?
            .cbte_desde;
        let count = items.len();
        let cant_reg = i32::try_from(count).map_err(|_| Error::new("CantReg", "too many rows"))?;
        let request = fe::FeCaeSolicitar {
            fe_cae_req: Some(fe::FeCaeRequest {
                fe_cab_req: Some(fe::FeCaeCabRequest {
                    cant_reg,
                    pto_vta,
                    cbte_tipo,
                }),
                fe_det_req: Some(fe::ArrayOfFecaeDetRequest {
                    fe_cae_det_request: items.into_iter().map(Nillable::Value).collect(),
                }),
            }),
        };
        Ok(Self {
            scope: scope.clone(),
            request,
            first,
            count,
        })
    }

    /// Access the exact request for this scope. Persist it before submission.
    ///
    /// # Errors
    /// Rejects a change of environment, issuer, principal or grant revision.
    pub fn request(&self, scope: &Scope) -> Result<&fe::FeCaeSolicitar, Error> {
        if &self.scope != scope {
            return Err(Error::new("scope", "batch authorization changed"));
        }
        Ok(&self.request)
    }

    /// Match by voucher number, independent of response order. Preserve the
    /// confirmed prefix and its first explicit rejection. Reconcile the rest
    /// before considering another submission. Global errors or a contradictory
    /// summary make the batch unresolved. Retain the raw reply for recovery.
    /// See the [WSFEv1 manual, p. 77](https://www.arca.gob.ar/ws/documentacion/manuales/manual-desarrollador-ARCA-COMPG.pdf#page=77).
    #[must_use]
    pub fn review<'a>(
        &self,
        scope: &Scope,
        response: &'a fe::FeCaeSolicitarResponse,
    ) -> Vec<Outcome<'a>> {
        let mut result = vec![Outcome::Unresolved; self.count];
        let Some(sent) = self.request.fe_cae_req.as_ref() else {
            return result;
        };
        let Some(reply) = response.fe_cae_solicitar_result.as_ref() else {
            return result;
        };
        if reply
            .errors
            .as_ref()
            .is_some_and(|errors| !errors.err.is_empty())
        {
            return result;
        }
        let (Some(header), Some(expected), Some(returned), Some(rows)) = (
            &sent.fe_cab_req,
            &sent.fe_det_req,
            &reply.fe_cab_resp,
            &reply.fe_det_resp,
        ) else {
            return result;
        };
        if &self.scope != scope
            || scope.issuer.as_str().parse::<i64>().ok() != Some(returned.cuit)
            || header.pto_vta != returned.pto_vta
            || header.cbte_tipo != returned.cbte_tipo
            || header.cant_reg != returned.cant_reg
            || !matches!(returned.resultado.as_deref(), Some("A" | "P" | "R"))
        {
            return result;
        }
        let mut seen = vec![false; self.count];
        for row in &rows.fe_cae_det_response {
            let Nillable::Value(row) = row else { continue };
            let Some(index) = row
                .cbte_desde
                .checked_sub(self.first)
                .and_then(|n| usize::try_from(n).ok())
                .filter(|&n| n < self.count)
            else {
                continue;
            };
            if std::mem::replace(&mut seen[index], true) {
                result[index] = Outcome::Unresolved;
                continue;
            }
            let Nillable::Value(origin) = &expected.fe_cae_det_request[index] else {
                continue;
            };
            if row.cbte_hasta != origin.cbte_hasta
                || row.concepto != origin.concepto
                || row.doc_tipo != origin.doc_tipo
                || row.doc_nro != origin.doc_nro
                || row.cbte_fch != origin.cbte_fch
            {
                continue;
            }
            result[index] = match row.resultado.as_deref() {
                Some("A") if returned.resultado.as_deref() != Some("R") && valid_approval(row) => {
                    Outcome::Approved(row)
                }
                Some("R")
                    if returned.resultado.as_deref() != Some("A")
                        && row.cae.as_deref().is_none_or(str::is_empty)
                        && row.cae_fch_vto.as_deref().is_none_or(str::is_empty) =>
                {
                    Outcome::Rejected(row)
                }
                _ => Outcome::Unresolved,
            };
        }
        // WSFE stops processing the series at the first rejection. Later
        // rows may also carry R, but are not independent rejections.
        if let Some(stop) = result
            .iter()
            .position(|item| !matches!(item, Outcome::Approved(_)))
        {
            result[stop + 1..].fill(Outcome::Unresolved);
        } else if returned.resultado.as_deref() == Some("P") {
            result.fill(Outcome::Unresolved);
        }
        result
    }
}

fn valid_approval(row: &fe::FeCaeDetResponse) -> bool {
    let Some(code) = row.cae.as_deref() else {
        return false;
    };
    let Some(expires) = row.cae_fch_vto.as_deref() else {
        return false;
    };
    code.len() == CAE_WIDTH
        && code.bytes().all(|b| b.is_ascii_digit())
        && code.bytes().any(|b| b != b'0')
        && validation::date(expires, "CAEFchVto").is_ok()
        && row
            .cbte_fch
            .as_deref()
            .is_some_and(|issued| issued <= expires)
}
