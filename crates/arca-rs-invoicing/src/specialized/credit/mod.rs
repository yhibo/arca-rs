//! Local MiPyME credit invoices, registry queries and circulation.
//!
//! Start with [`Evidence`] for the actual actor. Each [`Plan`] borrows that
//! short-lived evidence. Supply only fresh, authorized responses from the
//! indicated request and scope. Scope checks cannot authenticate a SOAP reply.
//! This module does not make requests, reserve numbers or retry mutations.
//!
//! Issuance covers ordinary domestic peso transactions. Registry paging and
//! matching are separate from the limited, explicit lifecycle actions in
//! [`Account`]. Intermediary confirmations only use pending records.

use super::{Amount, Error, Scope, fixed, iso, issuer, numeric_code, series, text};
use arca_rs::{Cuit, services::wsfecred as ws};
use std::{
    fmt,
    time::{Duration, Instant},
};
use time::Date;

mod accounts;
mod circulation;
mod history;
mod issue;
mod paging;

pub use accounts::Account;
pub use circulation::AgentDecision;
pub use issue::{DeliveryNote, InvoiceTerms, Obligation};
pub use paging::Page;

/// The role verified for the principal and represented party in this scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// MiPyME seller.
    Issuer,
    /// Authorized buyer.
    Buyer,
    /// Agente de Depósito Colectivo (ADC) operator.
    Depository,
    /// Sistema de Circulación Abierta (SCA) operator.
    OpenCirculation,
}

/// The issuer's chosen circulation channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    /// Agente de Depósito Colectivo.
    Adc,
    /// Sistema de Circulación Abierta.
    Sca,
}

impl Channel {
    fn code(self) -> &'static str {
        match self {
            Self::Adc => "ADC",
            Self::Sca => "SCA",
        }
    }

    fn parse(raw: Option<&str>) -> Result<Self, Error> {
        match raw {
            Some("ADC") => Ok(Self::Adc),
            Some("SCA") => Ok(Self::Sca),
            _ => Err(Error::new("opcionTransferencia", "expected ADC or SCA")),
        }
    }
}

/// A caller attestation to current role, actor and eligibility checks.
///
/// Confirm the represented party's role, applicable activity, registration,
/// legal calendar and electronic tax domicile before constructing it. Use
/// a separate instance for each counterparty and operation. The lifetime must
/// not exceed the earliest expiry of any evidence used with this instance.
pub struct Evidence {
    scope: Scope,
    role: Role,
    today: Date,
    checked_at: Instant,
    expires: Instant,
}

impl Evidence {
    /// Bind checks to the Argentine business date (`YYYY-MM-DD`) and monotonic
    /// collection time. For several sources use the oldest relevant check.
    ///
    /// # Errors
    /// Rejects malformed dates, future checks, expiration and time overflow.
    pub fn new(
        scope: &Scope,
        role: Role,
        today: &str,
        checked_at: Instant,
        ttl: Duration,
    ) -> Result<Self, Error> {
        issuer(scope)?;
        let evidence = Self {
            scope: scope.clone(),
            role,
            today: iso(Some(today))?,
            checked_at,
            expires: checked_at.checked_add(ttl).ok_or(STALE)?,
        };
        evidence.current()?;
        Ok(evidence)
    }

    fn current(&self) -> Result<(), Error> {
        if !(self.checked_at..self.expires).contains(&Instant::now()) {
            return Err(STALE);
        }
        Ok(())
    }

    fn role(&self, expected: Role) -> Result<(), Error> {
        self.current()?;
        if self.role != expected {
            return Err(WRONG_ROLE);
        }
        Ok(())
    }

    fn party(&self) -> Result<&'static str, Error> {
        self.current()?;
        match self.role {
            Role::Issuer => Ok("Emisor"),
            Role::Buyer => Ok("Receptor"),
            _ => Err(WRONG_ROLE),
        }
    }

    fn plan<T>(&self, request: T) -> Plan<'_, T> {
        Plan {
            evidence: self,
            request,
        }
    }
}

impl fmt::Debug for Evidence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Evidence([redacted])")
    }
}

/// A typed request with a fixed role, scope, business date and expiration.
/// Borrowing a request does not send it. Never resend an unresolved operation.
pub struct Plan<'e, T> {
    evidence: &'e Evidence,
    request: T,
}

impl<T> Plan<'_, T> {
    /// Recheck current authorization scope and local business date (`YYYY-MM-DD`)
    /// immediately before borrowing the typed payload.
    ///
    /// # Errors
    /// Rejects stale evidence, date changes and authorization scope changes.
    pub fn request(&self, scope: &Scope, today: &str) -> Result<&T, Error> {
        self.evidence.current()?;
        if &self.evidence.scope != scope || iso(Some(today))? != self.evidence.today {
            return Err(STALE);
        }
        Ok(&self.request)
    }
}

impl<T> fmt::Debug for Plan<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Plan([redacted])")
    }
}

/// Result of a structurally correlated operation. Inspect the original
/// response and reconcile current state separately, including observations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Matched approval with no reported errors.
    Approved,
    /// Observations require review before assuming the intended effect.
    Observed,
    /// Explicit rejection with correlated business errors.
    Rejected,
}

fn outcome(result: &str, errors: bool, format_errors: bool) -> Result<Outcome, Error> {
    match (result, errors, format_errors) {
        ("A", false, false) => Ok(Outcome::Approved),
        ("O", false, false) => Ok(Outcome::Observed),
        ("R", true, false) => Ok(Outcome::Rejected),
        _ => Err(UNRESOLVED),
    }
}

const STALE: Error = Error::new(
    "evidence",
    "fresh, same-day and same-scope evidence required",
);
const WRONG_ROLE: Error = Error::new("role", "operation not permitted for this actor");
const UNRESOLVED: Error = Error::new(
    "response",
    "inconclusive credit operation, reconcile before proceeding",
);
const BAD_ID: Error = Error::new("idComprobante", "invalid credit voucher identity");
const PESOS: &str = "PES";
// WSFEv1 rules 10153–10158 and 10163.
const INVOICES: [i16; 3] = [201, 206, 211];
const DEBITS: [i16; 3] = [202, 207, 212];
const CREDITS: [i16; 3] = [203, 208, 213];

fn party_cuit(value: i64) -> Result<(), Error> {
    value.to_string().parse::<Cuit>().map_err(|_| BAD_ID)?;
    Ok(())
}

fn invoice_id(owner: i64, kind: i16, point: i32, number: i64) -> Result<(), Error> {
    party_cuit(owner)?;
    series(point, number)?;
    if !INVOICES.contains(&kind) {
        return Err(BAD_ID);
    }
    Ok(())
}

// BCRA SNP, section 1.1 and SNP3016, page 23. The rightmost data digit
// has weight 3. Each block starts its own cycle and ends in a check digit.
fn valid_cbu(value: &str) -> bool {
    const BANK_BLOCK: usize = 8;
    const ACCOUNT_BLOCK: usize = 14;
    const MODULUS: u16 = 10;
    const WEIGHTS_FROM_RIGHT: [u16; 4] = [3, 1, 7, 9];
    let bytes = value.as_bytes();
    if bytes.len() != BANK_BLOCK + ACCOUNT_BLOCK
        || !bytes.iter().all(u8::is_ascii_digit)
        || bytes.iter().all(|&b| b == b'0')
    {
        return false;
    }
    let (bank, account) = bytes.split_at(BANK_BLOCK);
    [bank, account].into_iter().all(|block| {
        let Some((&check, data)) = block.split_last() else {
            return false;
        };
        let sum: u16 = data
            .iter()
            .rev()
            .zip(WEIGHTS_FROM_RIGHT.into_iter().cycle())
            .map(|(&b, weight)| u16::from(b - b'0') * weight)
            .sum();
        (sum + u16::from(check - b'0')).is_multiple_of(MODULUS)
    })
}

fn check_registry_row(row: &ws::ComprobanteType) -> Result<(), Error> {
    series(row.ptovta, row.nro_cmp)?;
    if !matches!(row.tipo_cod_auto.as_str(), "E" | "A")
        || !numeric_code(row.cod_autorizacion)
        || row.cbu_emisor.as_deref().is_some_and(|cbu| !valid_cbu(cbu))
    {
        return Err(UNRESOLVED);
    }
    super::currency(Some(&row.cod_moneda), Some(&row.cotizacion_moneda), None)
}

fn id(row: &ws::ComprobanteType) -> ws::IdComprobanteType {
    ws::IdComprobanteType {
        cuit_emisor: row.cuit_emisor,
        cod_tipo_cmp: row.cod_tipo_cmp,
        pto_vta: row.ptovta,
        nro_cmp: row.nro_cmp,
    }
}

fn code_id(code: i64) -> ws::IdCtaCteType {
    ws::IdCtaCteType {
        cod_cta_cte: Some(code),
        id_factura: None,
    }
}

fn known_state(state: &str) -> bool {
    matches!(
        state,
        "Modificable" | "Aceptada" | "Rechazada" | "CanceladaTotal" | "InformadaAgDpto"
    )
}
