use std::fmt;

use arca_rs::{Nillable, services::wscdc};
use time::{PrimitiveDateTime, macros::format_description};

use crate::{Check, Error, amount};

/// Outcome of WSCDC's verification, distinct from a new authorization.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[non_exhaustive]
pub enum Outcome {
    /// ARCA returned A without observations and all check fields matched.
    Authorized,
    /// ARCA returned A with observations. Review them before relying on the result.
    Observed,
    /// ARCA returned R with functional observations and a matching echo.
    Rejected,
    /// An Errors array reports a format, access or service problem.
    Errors,
    /// No reliable decision can be derived. Keep the diagnostics for review.
    Unconfirmed(Issue),
}

/// A discrepancy preventing a reliable decision even when the reply says A.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[non_exhaustive]
pub enum Issue {
    /// No voucher was echoed.
    MissingEcho,
    /// An echoed field differed from the request. Only the field name is shown.
    Mismatch(&'static str),
    /// Missing or invalid YYYYMMDDhhmmss processing timestamp.
    Timestamp,
    /// Missing or unknown result, or a rejection without a documented reason.
    Result,
    /// A diagnostic entry was nil, or errors contradicted an approval.
    Diagnostics,
}

/// Correlated WSCDC result. The returned texts may contain sensitive information.
pub struct Report {
    outcome: Outcome,
    response: wscdc::CmpResponse,
}

impl fmt::Debug for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Report([redacted])")
    }
}

impl Report {
    /// Decision after checking the echoed fields, processing time and diagnostics.
    pub fn outcome(&self) -> Outcome {
        self.outcome
    }

    /// Original response, including any discrepancies. Keep private.
    pub fn response(&self) -> &wscdc::CmpResponse {
        &self.response
    }

    /// Format, authorization and infrastructure errors.
    pub fn errors(&self) -> &[Nillable<wscdc::Err>] {
        errors(&self.response)
    }

    /// Functional rejections or non-blocking observations, including CAEA code 200.
    pub fn observations(&self) -> &[Nillable<wscdc::Obs>] {
        observations(&self.response)
    }

    /// Informational service notices.
    pub fn events(&self) -> &[Nillable<wscdc::Evt>] {
        events(&self.response)
    }
}

fn errors(response: &wscdc::CmpResponse) -> &[Nillable<wscdc::Err>] {
    response.errors.as_ref().map_or(&[], |v| &v.err)
}

fn observations(response: &wscdc::CmpResponse) -> &[Nillable<wscdc::Obs>] {
    response.observaciones.as_ref().map_or(&[], |v| &v.obs)
}

fn events(response: &wscdc::CmpResponse) -> &[Nillable<wscdc::Evt>] {
    response.events.as_ref().map_or(&[], |v| &v.evt)
}

impl Check {
    /// Match an existing reply offline. Numeric totals are compared exactly,
    /// ignoring scale and allowing equivalent scientific notation.
    ///
    /// # Errors
    /// Returns [`Error::MissingResult`] for a missing result container. Other
    /// discrepancies are preserved as [`Outcome::Unconfirmed`] with diagnostics.
    pub fn resolve(&self, reply: wscdc::ComprobanteConstatarResponse) -> Result<Report, Error> {
        let response = reply
            .comprobante_constatar_result
            .ok_or(Error::MissingResult)?;
        let outcome = self
            .classify(&response)
            .unwrap_or_else(Outcome::Unconfirmed);
        Ok(Report { response, outcome })
    }

    fn classify(&self, response: &wscdc::CmpResponse) -> Result<Outcome, Issue> {
        let result = response.resultado.as_deref();
        if let Some(echo) = &response.cmp_resp {
            self.match_fields(echo)?;
        }
        if has_nil(errors(response)) || has_nil(observations(response)) || has_nil(events(response))
        {
            return Err(Issue::Diagnostics);
        }
        if !errors(response).is_empty() {
            return if result == Some("A") {
                Err(Issue::Diagnostics)
            } else {
                Ok(Outcome::Errors)
            };
        }
        if response.cmp_resp.is_none() {
            return Err(Issue::MissingEcho);
        }
        let timestamp = response.fch_proceso.as_deref().ok_or(Issue::Timestamp)?;
        if !timestamp.bytes().all(|b| b.is_ascii_digit())
            || PrimitiveDateTime::parse(
                timestamp,
                format_description!("[year][month][day][hour][minute][second]"),
            )
            .is_err()
        {
            return Err(Issue::Timestamp);
        }
        match (result, observations(response).is_empty()) {
            (Some("A"), true) => Ok(Outcome::Authorized),
            (Some("A"), false) => Ok(Outcome::Observed),
            (Some("R"), false) => Ok(Outcome::Rejected),
            _ => Err(Issue::Result),
        }
    }

    fn match_fields(&self, echo: &wscdc::CmpDatos) -> Result<(), Issue> {
        let sent = self.request().cmp_req.as_ref().ok_or(Issue::MissingEcho)?;
        let fields = [
            (echo.cbte_modo == sent.cbte_modo, "CbteModo"),
            (echo.cuit_emisor == sent.cuit_emisor, "CuitEmisor"),
            (echo.pto_vta == sent.pto_vta, "PtoVta"),
            (echo.cbte_tipo == sent.cbte_tipo, "CbteTipo"),
            (echo.cbte_nro == sent.cbte_nro, "CbteNro"),
            (echo.cbte_fch == sent.cbte_fch, "CbteFch"),
            (
                amount::cents(echo.imp_total.as_str()) == Some(self.cents),
                "ImpTotal",
            ),
            (
                echo.cod_autorizacion == sent.cod_autorizacion,
                "CodAutorizacion",
            ),
            (
                echo.doc_tipo_receptor == sent.doc_tipo_receptor,
                "DocTipoReceptor",
            ),
            (
                echo.doc_nro_receptor == sent.doc_nro_receptor,
                "DocNroReceptor",
            ),
            (echo.opcionales == sent.opcionales, "Opcionales"),
        ];
        for (matches, name) in fields {
            if !matches {
                return Err(Issue::Mismatch(name));
            }
        }
        Ok(())
    }
}

fn has_nil<T>(fields: &[Nillable<T>]) -> bool {
    fields.iter().any(|field| matches!(field, Nillable::Nil))
}
