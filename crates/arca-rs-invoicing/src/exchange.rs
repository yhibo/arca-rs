use crate::{
    Currency, Error, Validated,
    catalog::Scope,
    validation::{active, date, rate_parts},
};
use arca_rs::{Nillable, services::wsfev1 as fe};
use std::{collections::BTreeSet, fmt};
use time::{Date, Weekday};

/// A dated WSFE reference request bound to a draft and an authorization scope.
/// The service rate is indicative. Verify the applicable rate independently.
pub struct QuotePlan<'a> {
    invoice: Validated<'a>,
    scope: Scope,
    cutoff: Date,
    request: fe::FeParamGetCotizacion,
}

impl fmt::Debug for QuotePlan<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QuotePlan([redacted])")
    }
}

fn preceding_day(mut day: Date, closed: &[&str]) -> Result<String, Error> {
    let closures: BTreeSet<_> = closed
        .iter()
        .map(|s| date(s, "exchange_holiday"))
        .collect::<Result<_, _>>()?;
    loop {
        day = day
            .previous_day()
            .filter(|d| d.year() > 0)
            .ok_or(Error::new("FchCotiz", "no prior calendar day"))?;
        if !matches!(day.weekday(), Weekday::Saturday | Weekday::Sunday) && !closures.contains(&day)
        {
            return Ok(format!(
                "{:04}{:02}{:02}",
                day.year(),
                u8::from(day.month()),
                day.day()
            ));
        }
    }
}

impl<'a> Validated<'a> {
    /// Check the WSFE currency catalog and prepare an exact-date reference lookup.
    ///
    /// Supply the Argentine submission date and **all** additional weekday
    /// exchange closures as `YYYYMMDD`. Under rule 10038 the reference day
    /// precedes the earlier of submission and issue. For CAEA use the issue
    /// date, with the report submitted on or after issuance. The caller must
    /// verify that the supplied calendar and catalog are current and in scope.
    ///
    /// # Errors
    /// Rejects pesos, changed issuer, missing or ambiguous catalog entries,
    /// business errors, inactive currency or invalid dates.
    pub fn quote_plan(
        self,
        scope: &Scope,
        submitted: &str,
        closed: &[&str],
        catalog: &fe::FeParamGetTiposMonedasResponse,
    ) -> Result<QuotePlan<'a>, Error> {
        let invalid = Error::new("MonId", "expected a unique active foreign currency");
        if self.draft.issuer != &scope.issuer || matches!(self.draft.currency, Currency::Pesos) {
            return Err(invalid);
        }
        let code = self.draft.currency.code();
        let result = catalog
            .fe_param_get_tipos_monedas_result
            .as_ref()
            .ok_or(invalid)?;
        if result
            .errors
            .as_ref()
            .is_some_and(|errors| !errors.err.is_empty())
        {
            return Err(Error::new(
                "FEParamGetTiposMonedas",
                "currency catalog rejected",
            ));
        }
        let mut matches = result
            .result_get
            .as_ref()
            .ok_or(invalid)?
            .moneda
            .iter()
            .filter_map(|row| match row {
                Nillable::Value(row) if row.id.as_deref() == Some(code) => Some(row),
                _ => None,
            });
        let row = matches.next().ok_or(invalid)?;
        if matches.next().is_some() {
            return Err(invalid);
        }
        active(
            row.fch_desde.as_deref(),
            row.fch_hasta.as_deref(),
            self.date,
        )?;
        let cutoff = self.date.min(date(submitted, "submission_date")?);
        let request = fe::FeParamGetCotizacion {
            mon_id: Some(code.to_owned()),
            fch_cotiz: Some(preceding_day(cutoff, closed)?),
        };
        Ok(QuotePlan {
            invoice: self,
            scope: scope.clone(),
            cutoff,
            request,
        })
    }
}

impl<'a> QuotePlan<'a> {
    /// Borrow the exact request for the matching authorized client.
    ///
    /// # Errors
    /// Rejects any change of scope.
    pub fn request(&self, scope: &Scope) -> Result<&fe::FeParamGetCotizacion, Error> {
        if scope != &self.scope {
            return Err(Error::new("scope", "quote authorization changed"));
        }
        Ok(&self.request)
    }

    /// Attach a verified rate, retaining the original settlement instruction.
    ///
    /// Supply the independently confirmed rate as a positive fixed-point string.
    /// For other-currency payment, use this optional check only when the agreed
    /// rate should also match the reference. Inspect events on the full reply.
    ///
    /// # Errors
    /// Rejects a changed scope, business errors, missing evidence, a different
    /// date or currency and any rate disagreement. Never falls back to the latest rate.
    pub fn confirm(
        mut self,
        scope: &Scope,
        expected: &str,
        reply: &fe::FeParamGetCotizacionResponse,
    ) -> Result<Validated<'a>, Error> {
        self.request(scope)?;
        let missing = Error::new("ResultGet", "missing exchange rate");
        let result = reply
            .fe_param_get_cotizacion_result
            .as_ref()
            .ok_or(missing)?;
        if result
            .errors
            .as_ref()
            .is_some_and(|errors| !errors.err.is_empty())
        {
            return Err(Error::new("FEParamGetCotizacion", "quote rejected"));
        }
        let row = result.result_get.as_ref().ok_or(missing)?;
        if row.mon_id != self.request.mon_id || row.fch_cotiz != self.request.fch_cotiz {
            return Err(Error::new("FchCotiz", "currency or quote date mismatch"));
        }
        let expected = rate_parts(expected)?;
        if rate_parts(row.mon_cotiz.as_str())? != expected
            || self
                .invoice
                .quote
                .as_ref()
                .is_some_and(|v| rate_parts(v.as_str()) != Ok(expected))
        {
            return Err(Error::new(
                "MonCotiz",
                "reference differs from the verified rate",
            ));
        }
        self.invoice
            .quote
            .get_or_insert_with(|| row.mon_cotiz.clone());
        self.invoice.quote_cutoff = Some(self.cutoff);
        Ok(self.invoice)
    }
}
