//! CAEA contingency coordination under ARCA RG 5782/2025, articles 4–6.
//! Build requests only. The caller verifies eligibility, authorizes the
//! specific point of sale and persists the complete journal across restarts.

pub mod replay;
use crate::{Currency, Decision, Error, Validated, catalog::Scope, request, validation::date};
use arca_rs::{Nillable, services::wsfev1 as fe};
use std::{collections::BTreeMap, fmt};
use time::{Date, Duration, PrimitiveDateTime, macros::format_description};

const ADVANCE_DAYS: i64 = 5;
const REPORT_DAYS: i64 = 8;
const CODE_WIDTH: usize = 14;
const MAX_POINT: u32 = 99_998;

/// A calendar half-month. The first covers days 1–15, the second the rest.
#[derive(Clone, Copy, Eq, PartialEq, Debug)]
pub struct Period {
    month: i32,
    order: i16,
    start: Date,
    end: Date,
}

impl Period {
    /// Find the half-month containing an Argentine calendar date.
    ///
    /// # Errors
    /// Rejects malformed dates or an unsupported year.
    pub fn containing(day: &str) -> Result<Self, Error> {
        Self::on(date(day, "Periodo")?)
    }

    fn on(day: Date) -> Result<Self, Error> {
        let month = day.year() * 100 + i32::from(u8::from(day.month()));
        Self::new(month, if day.day() <= 15 { 1 } else { 2 })
    }

    /// Following half-month, including month, leap-year and year boundaries.
    ///
    /// # Errors
    /// Rejects overflow beyond the supported calendar.
    pub fn following(self) -> Result<Self, Error> {
        Self::on(
            self.end
                .next_day()
                .ok_or(Error::new("Periodo", "calendar overflow"))?,
        )
    }

    /// Select a period using `YYYYMM` and order 1 or 2.
    ///
    /// # Errors
    /// Rejects invalid months, years or orders (15004–15005).
    pub fn new(month: i32, order: i16) -> Result<Self, Error> {
        if !(100001..=999912).contains(&month) || !matches!(order, 1 | 2) {
            return Err(Error::new("Periodo", "expected YYYYMM and order 1 or 2"));
        }
        let first = date(&format!("{month}01"), "Periodo")?;
        let middle = first
            .replace_day(15)
            .map_err(|_| Error::new("Periodo", "invalid midpoint"))?;
        let (start, end) = if order == 1 {
            (first, middle)
        } else {
            let start = middle
                .next_day()
                .ok_or(Error::new("Periodo", "invalid second half"))?;
            let end = first
                .replace_day(first.month().length(first.year()))
                .map_err(|_| Error::new("Periodo", "invalid final date"))?;
            (start, end)
        };
        Ok(Self {
            month,
            order,
            start,
            end,
        })
    }

    /// Prepare a request for a single grant for this taxpayer and half-month.
    /// Check for an existing grant with [`Self::query`] before requesting one.
    ///
    /// # Errors
    /// Rejects submission outside the period and its five-day advance window.
    pub fn request(self, submitted: &str) -> Result<fe::FeCaeaSolicitar, Error> {
        let today = date(submitted, "submission_date")?;
        if today > self.end || (self.start - today).whole_days() > ADVANCE_DAYS {
            return Err(Error::new(
                "Periodo",
                "15006 outside the CAEA request window",
            ));
        }
        Ok(fe::FeCaeaSolicitar {
            periodo: self.month,
            orden: self.order,
        })
    }

    /// Prepare a lookup, including for reconciliation after an uncertain request.
    #[must_use]
    pub fn query(self) -> fe::FeCaeaConsultar {
        fe::FeCaeaConsultar {
            periodo: self.month,
            orden: self.order,
        }
    }

    /// Bind a successful request or lookup result to its original authorization
    /// scope. WSFE does not echo the issuer in this response.
    ///
    /// # Errors
    /// Rejects incomplete, mismatched, failed or inconsistent results.
    pub fn grant(self, scope: &Scope, response: &fe::FeCaeaGetResponse) -> Result<Grant, Error> {
        let invalid = Error::new("CAEA", "missing, failed or mismatched grant");
        let row = response.result_get.as_ref().ok_or(invalid)?;
        if response.errors.as_ref().is_some_and(|e| !e.err.is_empty())
            || row.periodo != self.month
            || row.orden != self.order
            || date(row.fch_vig_desde.as_deref().ok_or(invalid)?, "FchVigDesde")? != self.start
            || date(row.fch_vig_hasta.as_deref().ok_or(invalid)?, "FchVigHasta")? != self.end
        {
            return Err(invalid);
        }
        let code = row
            .caea
            .as_deref()
            .filter(|v| {
                v.len() == CODE_WIDTH
                    && v.bytes().all(|b| b.is_ascii_digit())
                    && v.bytes().any(|b| b != b'0')
            })
            .ok_or(invalid)?;
        let due = date(row.fch_tope_inf.as_deref().ok_or(invalid)?, "FchTopeInf")?;
        if due < self.end {
            return Err(Error::new(
                "FchTopeInf",
                "deadline precedes the end of the grant",
            ));
        }
        let limit = self
            .end
            .checked_add(Duration::days(REPORT_DAYS))
            .ok_or(Error::new("FchTopeInf", "deadline overflow"))?;
        Ok(Grant {
            scope: scope.clone(),
            period: self,
            code: code.into(),
            deadline: due.min(limit),
        })
    }
}

/// A validated grant for one issuer and half-month.
pub struct Grant {
    scope: Scope,
    period: Period,
    code: Box<str>,
    deadline: Date,
}

impl Grant {
    /// Check whether a date lies inside this grant's validity window.
    ///
    /// # Errors
    /// Rejects malformed calendar dates.
    pub fn covers(&self, day: &str) -> Result<bool, Error> {
        Ok((self.period.start..=self.period.end).contains(&date(day, "CbteFch")?))
    }

    /// Start a local journal for a dedicated CAEA point. Open exactly one
    /// journal per scope, period and point under the application's own lock.
    ///
    /// # Errors
    /// Rejects invalid point numbers. Check eligibility against ARCA separately.
    pub fn journal(&self, point: u32) -> Result<Journal<'_>, Error> {
        if !(1..=MAX_POINT).contains(&point) {
            return Err(Error::new(
                "PtoVta",
                "expected a dedicated point from 1 to 99998",
            ));
        }
        Ok(Journal {
            grant: self,
            point: i32::try_from(point).map_err(|_| Error::new("PtoVta", "out of range"))?,
            usage: BTreeMap::new(),
            unused: None,
            advanced: false,
        })
    }
}

/// Reporting state. Any inconclusive response leaves the item pending.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    /// Prepared locally, awaiting a matching approval.
    Pending,
    /// Matched an affirmative response.
    Confirmed,
}

/// Local work remaining for one point and grant. This is not server state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reporting {
    /// The period has not ended. Additional vouchers may still be issued.
    Open,
    /// Period closed without tracked activity. Verify the complete external history.
    CheckUnused,
    /// One or more reports await reconciliation. Do not automatically replay.
    Pending,
    /// The deadline passed with missing or inconclusive evidence.
    Overdue,
    /// All tracked reports were confirmed after or before closure.
    Confirmed,
}

struct Entry {
    // The complete original row is needed for a safe CAEA read-back.
    original: Box<fe::FeCaeDetRequest>,
    state: Status,
}

/// In-memory report tracking. Persist the original requests and replies
/// externally. A fresh instance cannot infer activity in another process.
pub struct Journal<'a> {
    grant: &'a Grant,
    point: i32,
    usage: BTreeMap<(i32, i64), Entry>,
    unused: Option<Status>,
    advanced: bool,
}

impl fmt::Debug for Journal<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Journal([redacted])")
    }
}
impl fmt::Debug for Grant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Grant([redacted])")
    }
}

impl Journal<'_> {
    /// Report pending work for this point, even after expiration.
    /// `Confirmed` assumes the caller has tracked every issued voucher.
    ///
    /// # Errors
    /// Rejects an invalid date or a change in authorization scope.
    pub fn reporting(&self, scope: &Scope, day: &str) -> Result<Reporting, Error> {
        if scope != &self.grant.scope {
            return Err(Error::new("scope", "CAEA authorization changed"));
        }
        let today = date(day, "report_date")?;
        let pending = self.unused == Some(Status::Pending) || self.pending() != 0;
        let missing = self.unused.is_none() && self.usage.is_empty();
        Ok(if today > self.grant.deadline && (pending || missing) {
            Reporting::Overdue
        } else if pending {
            Reporting::Pending
        } else if today <= self.grant.period.end {
            Reporting::Open
        } else if missing {
            Reporting::CheckUnused
        } else {
            Reporting::Confirmed
        })
    }

    /// Open the same point for the immediately following grant, once.
    /// Keep this journal alive for reconciliation during the overlapping
    /// reporting window. The caller persists both under the same point lock.
    ///
    /// # Errors
    /// Rejects an early transition, skipped half-month, changed scope,
    /// reused CAEA, expired successor or a second handoff.
    pub fn advance<'b>(
        &mut self,
        scope: &Scope,
        next: &'b Grant,
        day: &str,
    ) -> Result<Journal<'b>, Error> {
        let invalid = Error::new("CAEA", "expected the next active grant for this point");
        if self.advanced
            || scope != &self.grant.scope
            || scope != &next.scope
            || next.period != self.grant.period.following()?
            || next.code == self.grant.code
            || !next.covers(day)?
        {
            return Err(invalid);
        }
        let journal = next.journal(u32::try_from(self.point).map_err(|_| invalid)?)?;
        self.advanced = true;
        Ok(journal)
    }

    fn check(&self, scope: &Scope, submission: &str) -> Result<Date, Error> {
        let today = date(submission, "submission_date")?;
        if scope != &self.grant.scope
            || today <= self.grant.period.start
            || today > self.grant.deadline
        {
            return Err(Error::new(
                "CAEA",
                "wrong scope or outside the reporting window",
            ));
        }
        Ok(today)
    }

    /// Number of prepared voucher reports still lacking confirmation.
    #[must_use]
    pub fn pending(&self) -> usize {
        self.usage
            .values()
            .filter(|entry| entry.state == Status::Pending)
            .count()
    }

    /// Status for one voucher, or `None` if not tracked here.
    #[must_use]
    pub fn status(&self, voucher: crate::Voucher, number: u32) -> Option<Status> {
        self.usage
            .get(&(voucher as i32, number.into()))
            .map(|row| row.state)
    }

    /// Prepare one use report for a voucher already issued in contingency.
    /// Supply its local generation timestamp as `YYYYMMDDhhmmss`. Keep the
    /// returned request intact and save it before submitting. For class B
    /// rentals, use [`Validated::with_residential_rental`] and independently
    /// verify landlord registrations and point eligibility.
    ///
    /// # Errors
    /// Rejects mismatched scope or point, expired grants, inconsistent dates,
    /// duplicate vouchers or an existing no-activity declaration. Also rejects
    /// buyer arrays (1432), ordinary C optional fields (1426) and SEGWS surety
    /// groups (1444, 10279). This workflow requires same-day generation and a
    /// known quote for foreign notes.
    pub fn prepare_usage(
        &mut self,
        scope: &Scope,
        invoice: &Validated<'_>,
        number: u32,
        generated: &str,
        submission: &str,
    ) -> Result<fe::FeCaeaRegInformativo, Error> {
        let today = self.check(scope, submission)?;
        let draft = invoice.draft;
        let key = (draft.voucher as i32, i64::from(number));
        if draft.issuer != &scope.issuer
            || i32::try_from(draft.point_of_sale).ok() != Some(self.point)
            || self.unused.is_some()
            || self.usage.contains_key(&key)
        {
            return Err(Error::new(
                "CAEA",
                "point, issuer or journal state conflicts with usage",
            ));
        }
        invoice.check_caea_extras()?;
        if !self.grant.covers(draft.issue_date)? || invoice.date > today {
            return Err(Error::new(
                "CbteFch",
                "702 outside the valid issuance period",
            ));
        }
        if draft.voucher.is_note()
            && invoice.quote.is_none()
            && matches!(draft.currency, Currency::SameForeignCurrency(_))
        {
            return Err(Error::new(
                "MonCotiz",
                "726 does not allow an omitted rate for a CAEA note",
            ));
        }
        let invalid = Error::new(
            "CbteFchHsGen",
            "1440–1441 require the actual generation timestamp",
        );
        if generated.len() != "YYYYMMDDhhmmss".len()
            || !generated.bytes().all(|b| b.is_ascii_digit())
        {
            return Err(invalid);
        }
        let stamp = PrimitiveDateTime::parse(
            generated,
            format_description!("[year][month][day][hour][minute][second]"),
        )
        .map_err(|_| invalid)?;
        if stamp.date() != invoice.date {
            return Err(invalid);
        }
        // CAEA has its own reporting window. Reuse the validated detail shape
        // without applying the ordinary CAE send-date limit to a later report.
        let item = request::detail(invoice, number, draft.issue_date)?;
        let row = Entry {
            original: Box::new(item.clone()),
            state: Status::Pending,
        };
        let detail = fe::FeCaeaDetRequest {
            concepto: item.concepto,
            doc_tipo: item.doc_tipo,
            doc_nro: item.doc_nro,
            cbte_desde: item.cbte_desde,
            cbte_hasta: item.cbte_hasta,
            cbte_fch: item.cbte_fch,
            imp_total: item.imp_total,
            imp_tot_conc: item.imp_tot_conc,
            imp_neto: item.imp_neto,
            imp_op_ex: item.imp_op_ex,
            imp_trib: item.imp_trib,
            imp_iva: item.imp_iva,
            fch_serv_desde: item.fch_serv_desde,
            fch_serv_hasta: item.fch_serv_hasta,
            fch_vto_pago: item.fch_vto_pago,
            mon_id: item.mon_id,
            mon_cotiz: item.mon_cotiz,
            can_mis_mon_ext: item.can_mis_mon_ext,
            condicion_iva_receptor_id: item.condicion_iva_receptor_id,
            cbtes_asoc: item.cbtes_asoc,
            tributos: item.tributos,
            iva: item.iva,
            opcionales: item.opcionales,
            compradores: item.compradores,
            periodo_asoc: item.periodo_asoc,
            actividades: item.actividades,
            caea: Some(self.grant.code.to_string()),
            cbte_fch_hs_gen: Some(generated.to_owned()),
        };
        self.usage.insert(key, row);
        Ok(fe::FeCaeaRegInformativo {
            fe_caea_reg_inf_req: Some(fe::FeCaeaRequest {
                fe_cab_req: Some(fe::FeCaeaCabRequest {
                    cant_reg: 1,
                    pto_vta: self.point,
                    cbte_tipo: key.0,
                }),
                fe_det_req: Some(fe::ArrayOfFecaeaDetRequest {
                    fe_caea_det_request: vec![detail.into()],
                }),
            }),
        })
    }

    fn inspect_usage(
        &self,
        scope: &Scope,
        response: &fe::FeCaeaRegInformativoResponse,
    ) -> Result<((i32, i64), Decision), Error> {
        let invalid = Error::new("FECAEARegInformativo", "unconfirmed usage report");
        let result = response
            .fe_caea_reg_informativo_result
            .as_ref()
            .ok_or(invalid)?;
        let head = result.fe_cab_resp.as_ref().ok_or(invalid)?;
        let items = &result
            .fe_det_resp
            .as_ref()
            .ok_or(invalid)?
            .fe_caea_det_response;
        let [Nillable::Value(item)] = items.as_slice() else {
            return Err(invalid);
        };
        let entry = self
            .usage
            .get(&(head.cbte_tipo, item.cbte_desde))
            .ok_or(invalid)?;
        if scope != &self.grant.scope
            || result.errors.as_ref().is_some_and(|e| !e.err.is_empty())
            || scope.issuer.as_str().parse::<i64>().ok() != Some(head.cuit)
            || head.pto_vta != self.point
            || head.cant_reg != 1
            || head.resultado != item.resultado
            || item.caea.as_deref() != Some(&self.grant.code)
            || item.cbte_desde != item.cbte_hasta
            || item.concepto != entry.original.concepto
            || item.doc_tipo != entry.original.doc_tipo
            || item.doc_nro != entry.original.doc_nro
            || item.cbte_fch != entry.original.cbte_fch
        {
            return Err(invalid);
        }
        let status = match item.resultado.as_deref() {
            Some("A") => Decision::authorized(
                item.observaciones
                    .as_ref()
                    .is_some_and(|v| !v.obs.is_empty()),
            ),
            Some("R") if entry.state == Status::Pending => Decision::Rejected,
            _ => return Err(invalid),
        };
        Ok(((head.cbte_tipo, item.cbte_desde), status))
    }

    /// Classify one correlated report without changing the journal. Rejection
    /// of the report does not cancel the voucher already issued in contingency.
    pub fn usage_decision(
        &self,
        scope: &Scope,
        response: &fe::FeCaeaRegInformativoResponse,
    ) -> Decision {
        self.inspect_usage(scope, response)
            .map_or(Decision::Pending, |(_, decision)| decision)
    }

    /// Mark an exact one-row usage response as confirmed. Inspect observations
    /// on the original response separately, including for approved reports.
    ///
    /// # Errors
    /// Rejected, malformed or unmatched results leave local state unchanged.
    pub fn confirm_usage(
        &mut self,
        scope: &Scope,
        response: &fe::FeCaeaRegInformativoResponse,
    ) -> Result<(), Error> {
        let (key, decision) = self.inspect_usage(scope, response)?;
        let invalid = Error::new("FECAEARegInformativo", "unconfirmed usage report");
        if !matches!(decision, Decision::Approved | Decision::Observed) {
            return Err(invalid);
        }
        self.usage.get_mut(&key).ok_or(invalid)?.state = Status::Confirmed;
        Ok(())
    }

    /// Prepare a read-only consultation for an already tracked CAEA report.
    /// Pair its reply with the original issuer, grant and voucher number.
    ///
    /// # Errors
    /// Rejects a changed authorization scope or an unknown voucher.
    pub fn usage_lookup(
        &self,
        scope: &Scope,
        voucher: crate::Voucher,
        number: u32,
    ) -> Result<fe::FeCompConsultar, Error> {
        if scope != &self.grant.scope || self.status(voucher, number).is_none() {
            return Err(Error::new(
                "CAEA",
                "unknown report or changed authorization",
            ));
        }
        Ok(fe::FeCompConsultar {
            fe_comp_cons_req: Some(fe::FeCompConsultaReq {
                pto_vta: self.point,
                cbte_tipo: voucher as i32,
                cbte_nro: number.into(),
            }),
        })
    }

    /// Match a CAEA lookup to the complete business row and the grant's
    /// validity end. Mark only exact approvals as confirmed. FECompConsultar
    /// does not return the local generation timestamp. Preserve it separately.
    pub fn recover_usage(
        &mut self,
        scope: &Scope,
        voucher: crate::Voucher,
        number: u32,
        reply: &fe::FeCompConsultarResponse,
    ) -> Decision {
        let key = (voucher as i32, i64::from(number));
        let Some(entry) = self.usage.get_mut(&key) else {
            return Decision::Pending;
        };
        let Some(result) = reply
            .fe_comp_consultar_result
            .as_ref()
            .filter(|r| r.errors.is_none())
        else {
            return Decision::Pending;
        };
        let Some(v) = result.result_get.as_ref() else {
            return Decision::Pending;
        };
        if scope != &self.grant.scope
            || v.resultado.as_deref() != Some("A")
            || v.emision_tipo.as_deref() != Some("CAEA")
            || (v.cbte_tipo, v.cbte_desde) != key
            || v.pto_vta != self.point
            || v.cbte_hasta != key.1
            || !crate::recovery::valid_cae(
                v.cod_autorizacion.as_deref(),
                v.cbte_fch.as_deref(),
                v.fch_vto.as_deref(),
            )
        {
            return Decision::Pending;
        }
        if v.cod_autorizacion.as_deref() != Some(&self.grant.code)
            || date(v.fch_vto.as_deref().unwrap_or_default(), "FchVto").ok()
                != Some(self.grant.period.end)
        {
            return Decision::Conflict;
        }
        let decision = crate::recovery::compare(&entry.original, v);
        if matches!(decision, Decision::Approved | Decision::Observed) {
            entry.state = Status::Confirmed;
        }
        decision
    }

    /// Prepare a no-activity report only after independently verifying the
    /// complete point history. This workflow waits for the half-month to end.
    ///
    /// # Errors
    /// Rejects scope changes, any recorded activity, repeated declarations
    /// and attempts before closure or past the applicable deadline.
    pub fn prepare_unused(
        &mut self,
        scope: &Scope,
        submission: &str,
    ) -> Result<fe::FeCaeaSinMovimientoInformar, Error> {
        let today = self.check(scope, submission)?;
        if today <= self.grant.period.end || !self.usage.is_empty() || self.unused.is_some() {
            return Err(Error::new(
                "CAEA",
                "expected a closed period with no prior activity",
            ));
        }
        self.unused = Some(Status::Pending);
        Ok(fe::FeCaeaSinMovimientoInformar {
            pto_vta: self.point,
            caea: Some(self.grant.code.to_string()),
        })
    }

    /// Look up a no-activity declaration before making a decision on an
    /// uncertain outcome.
    #[must_use]
    pub fn query_unused(&self) -> fe::FeCaeaSinMovimientoConsultar {
        fe::FeCaeaSinMovimientoConsultar {
            pto_vta: self.point,
            caea: Some(self.grant.code.to_string()),
        }
    }

    /// Reconcile a pending no-activity report with a point-specific lookup.
    /// An empty response never establishes that a report can safely be repeated.
    ///
    /// # Errors
    /// Rejects changed scope, business errors, missing or duplicate rows,
    /// a different CAEA or point and a declaration not tracked as pending.
    pub fn recover_unused(
        &mut self,
        scope: &Scope,
        response: &fe::FeCaeaSinMovimientoConsultarResponse,
    ) -> Result<(), Error> {
        let invalid = Error::new(
            "FECAEASinMovimientoConsultar",
            "inconclusive no-activity lookup",
        );
        let result = response
            .fe_caea_sin_movimiento_consultar_result
            .as_ref()
            .ok_or(invalid)?;
        let rows = &result.result_get.as_ref().ok_or(invalid)?.fe_caea_sin_mov;
        let [Nillable::Value(row)] = rows.as_slice() else {
            return Err(invalid);
        };
        if scope != &self.grant.scope
            || self.unused != Some(Status::Pending)
            || result.errors.as_ref().is_some_and(|e| !e.err.is_empty())
            || row.pto_vta != self.point
            || row.caea.as_deref() != Some(&self.grant.code)
        {
            return Err(invalid);
        }
        self.unused = Some(Status::Confirmed);
        Ok(())
    }

    /// Local state of a no-activity declaration, if prepared.
    #[must_use]
    pub fn unused_status(&self) -> Option<Status> {
        self.unused
    }

    /// Confirm an exact no-activity response for this point and grant.
    ///
    /// # Errors
    /// Missing, mismatched and rejected declarations stay unconfirmed.
    pub fn confirm_unused(
        &mut self,
        scope: &Scope,
        response: &fe::FeCaeaSinMovimientoInformarResponse,
    ) -> Result<(), Error> {
        let invalid = Error::new(
            "FECAEASinMovimientoInformar",
            "unconfirmed no-activity report",
        );
        let result = response
            .fe_caea_sin_movimiento_informar_result
            .as_ref()
            .ok_or(invalid)?;
        if scope != &self.grant.scope
            || self.unused.is_none()
            || result.pto_vta != self.point
            || result.caea.as_deref() != Some(&self.grant.code)
            || result.resultado.as_deref() != Some("A")
            || result.errors.as_ref().is_some_and(|e| !e.err.is_empty())
        {
            return Err(invalid);
        }
        self.unused = Some(Status::Confirmed);
        Ok(())
    }
}
