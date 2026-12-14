//! Split a numbered sequence into CAE requests and classify each returned
//! position. An unconfirmed position always needs reconciliation.

use crate::{Decision, Error, Validated, catalog::Scope, recovery, request};
use arca_rs::{Nillable, services::wsfev1 as fe};
use std::{collections::BTreeMap, fmt};

const MAX_ROWS: usize = 9_998; // FECAESolicitar rule 10001.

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
            result[index] = recovery::correlate(
                origin,
                row,
                returned.resultado.as_deref().unwrap_or_default(),
            );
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

    fn entry(
        &self,
        scope: &Scope,
        number: u32,
    ) -> Result<(&fe::FeCaeCabRequest, &fe::FeCaeDetRequest), Error> {
        let bad = Error::new("CbteNro", "voucher does not belong to this batch");
        let request = self.request(scope)?.fe_cae_req.as_ref().ok_or(bad)?;
        let index = usize::try_from(i64::from(number) - self.first).map_err(|_| bad)?;
        let Some(Nillable::Value(row)) = request
            .fe_det_req
            .as_ref()
            .ok_or(bad)?
            .fe_cae_det_request
            .get(index)
        else {
            return Err(bad);
        };
        Ok((request.fe_cab_req.as_ref().ok_or(bad)?, row))
    }

    /// Build a read-only consultation for one reserved voucher number.
    /// Bind the response to this exact request and issuer in the calling application.
    ///
    /// # Errors
    /// Rejects changes of scope and numbers outside this batch.
    pub fn lookup(&self, scope: &Scope, number: u32) -> Result<fe::FeCompConsultar, Error> {
        let (h, r) = self.entry(scope, number)?;
        Ok(fe::FeCompConsultar {
            fe_comp_cons_req: Some(fe::FeCompConsultaReq {
                pto_vta: h.pto_vta,
                cbte_tipo: h.cbte_tipo,
                cbte_nro: r.cbte_desde,
            }),
        })
    }

    /// Compare the complete payload at this reserved number, including nested
    /// arrays and decimal spelling. A different key is inconclusive.
    pub fn recovery_status(
        &self,
        scope: &Scope,
        number: u32,
        reply: &fe::FeCompConsultarResponse,
    ) -> Decision {
        let Ok((h, r)) = self.entry(scope, number) else {
            return Decision::Pending;
        };
        recovery::status(h, r, reply)
    }

    /// Borrow the matching record, including any observations, from the reply.
    ///
    /// # Errors
    /// Rejects unconfirmed or conflicting authorizations. Inspect
    /// [the decision](Self::recovery_status) before taking any further action.
    pub fn recover<'a>(
        &self,
        scope: &Scope,
        number: u32,
        reply: &'a fe::FeCompConsultarResponse,
    ) -> Result<&'a fe::FeCompConsResponse, Error> {
        let (h, r) = self.entry(scope, number)?;
        recovery::confirmed(h, r, reply).ok_or(Error::new(
            "FECompConsultar",
            "unconfirmed or inconsistent lookup",
        ))
    }
}
