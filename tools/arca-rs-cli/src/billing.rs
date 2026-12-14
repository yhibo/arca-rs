//! Homologation only. The controller owns the issuer-bound client, durable
//! reservation and write-ahead journal. Reading a number never reserves it.
//! Network failures after submit are ambiguous. Only consult, never resubmit.

use arca_rs::{Client, Environment, Nillable, services::wsfev1 as fe};
use arca_rs_invoicing::{Amount, catalog::Scope};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    fmt,
    time::{Duration, Instant},
};
use time::{Date, macros::format_description};

mod domestic;
mod export;
mod print;
mod response;
#[cfg(test)]
mod tests;

pub use export::last_export_id;
pub use print::{draft, pdf};

type Result<T> = std::result::Result<T, &'static str>;

const INVALID: &str = "Comprobante inválido. Revisá tipo, concepto, receptor, fechas e importes.";
const INVALID_KEY: &str = "Tipo, punto de venta o número fuera del alcance del emisor.";
const INVALID_AMOUNT: &str =
    "Usá cantidades enteras positivas y precios netos positivos con hasta dos decimales.";
const READ_ERROR: &str = "No se pudo confirmar la consulta en homologación.";
const LAST_ERROR: &str = "No se pudo verificar el último autorizado de la serie.";
const WRONG_NUMBER: &str = "El número debe ser el siguiente al último autorizado de la serie.";
const MAX_NUMBER: u32 = 99_999_999;
const MAX_POINT: u32 = 99_998;
// Local UI, PDF and network fan-out budgets. These are not fiscal thresholds.
const MAX_LINES: usize = 256;
const MAX_ORIGINALS: usize = 32;
const PREFLIGHT_LIFETIME: Duration = Duration::from_secs(60);

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub voucher_type: u16,
    pub point_of_sale: u32,
    pub number: u32,
    pub issue_date: String,
    pub issuer_name: String,
    pub customer_name: String,
    pub document_type: u16,
    pub document_number: i64,
    pub vat_status: i32,
    #[serde(default = "goods")]
    pub concept: u8,
    pub lines: Vec<Line>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service: Option<Service>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub originals: Vec<Original>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<Period>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit: Option<Credit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit_note: Option<CreditNote>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub export: Option<Export>,
}

fn goods() -> u8 {
    1
}
fn one() -> u32 {
    1
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Line {
    pub description: String,
    #[serde(default = "one")]
    pub quantity: u32,
    pub unit_price: String,
    pub vat: String,
}

impl Line {
    fn amount(&self) -> Result<Amount> {
        let price = self
            .unit_price
            .parse::<Amount>()
            .map_err(|_| INVALID_AMOUNT)?;
        if self.quantity == 0 || price.cents() == 0 {
            return Err(INVALID_AMOUNT);
        }
        price.times(self.quantity).map_err(|_| INVALID_AMOUNT)
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Service {
    pub start: String,
    pub end: String,
    pub due: String,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Period {
    pub start: String,
    pub end: String,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Original {
    pub voucher_type: u16,
    pub point_of_sale: u32,
    pub number: u32,
    pub issue_date: String,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Credit {
    pub due: String,
    pub cbu: String,
    pub channel: String,
    pub owner_verified: bool,
    pub no_delivery_notes: bool,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreditNote {
    pub annulment: bool,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Export {
    pub id: i64,
    pub destination: i16,
    pub language: i16,
    pub customer_id: String,
    pub address: String,
    pub payment: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_date: Option<String>,
    pub currency: String,
    pub rate: String,
    pub unit: i32,
}

#[derive(Clone, Serialize)]
pub struct Summary {
    pub total: String,
    pub currency: String,
    pub service: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Approved,
    Observed,
    Rejected,
    Conflict,
    Pending,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Outcome {
    pub state: State,
    pub cae: Option<String>,
    pub expires: Option<String>,
    pub codes: Vec<i32>,
    // Detects accidental mixing of records, not hostile edits to trusted storage.
    #[serde(skip_serializing_if = "Option::is_none")]
    binding: Option<[u8; 32]>,
}

macro_rules! redacted {
    ($($name:ty),+) => {$(
        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(concat!(stringify!($name), "([redacted])"))
            }
        }
    )+};
}
redacted!(Request, Summary, Outcome, Prepared<'_>);

fn date(s: &str) -> Result<Date> {
    if s.len() != 8 || !s.bytes().all(|b| b.is_ascii_digit()) || s.starts_with("0000") {
        return Err(INVALID);
    }
    Date::parse(s, format_description!("[year][month][day]")).map_err(|_| INVALID)
}

fn text(s: &str, max: usize) -> bool {
    !s.trim().is_empty() && s.len() <= max && s.chars().all(|c| !c.is_control() && c <= 'ÿ')
}

pub(crate) fn export_kind(kind: u16) -> bool {
    matches!(kind, 19..=21)
}

pub(crate) fn series(point: u32, kind: u16) -> Result<i32> {
    if !(1..=MAX_POINT).contains(&point)
        || !matches!(kind, 1..=4 | 6..=9 | 11..=13 | 15 | 19..=21 | 201..=203 | 206..=208 | 211..=213)
    {
        return Err(INVALID_KEY);
    }
    i32::try_from(point).map_err(|_| INVALID_KEY)
}

fn key(point: u32, kind: u16, number: u32) -> Result<i32> {
    if !(1..=MAX_NUMBER).contains(&number) {
        return Err(INVALID_KEY);
    }
    series(point, kind)
}

fn homologation(client: &Client) -> Result<()> {
    if client.environment() == Environment::Homologation {
        Ok(())
    } else {
        Err("La emisión y consulta están restringidas a homologación.")
    }
}

fn scope(issuer: i64) -> Result<Scope> {
    // No snapshot, plan or credential is shared across clients or invocations.
    Ok(Scope {
        issuer: issuer
            .to_string()
            .parse()
            .map_err(|_| "CUIT del emisor inválida.")?,
        environment: Environment::Homologation,
        principal: u128::try_from(issuer).map_err(|_| INVALID)?,
        revision: 1,
    })
}

fn common(issuer: i64, req: &Request) -> Result<Scope> {
    key(req.point_of_sale, req.voucher_type, req.number)?;
    date(&req.issue_date)?;
    if !(1..=MAX_LINES).contains(&req.lines.len())
        || req.originals.len() > MAX_ORIGINALS
        || !text(&req.issuer_name, 120)
        || !text(&req.customer_name, 200)
        || req.lines.iter().any(|line| !text(&line.description, 200))
        || req.export.is_some() != export_kind(req.voucher_type)
        || req.credit.is_some() != matches!(req.voucher_type, 201 | 206 | 211)
        || req.credit_note.is_some()
            != matches!(req.voucher_type, 202 | 203 | 207 | 208 | 212 | 213)
    {
        return Err(INVALID);
    }
    scope(issuer)
}

fn subtotal(req: &Request, vat: &str) -> Result<Amount> {
    let cents = req.lines.iter().try_fold(0_u64, |total, line| {
        if line.vat != vat {
            return Err(INVALID);
        }
        total
            .checked_add(line.amount()?.cents())
            .ok_or(INVALID_AMOUNT)
    })?;
    Amount::from_cents(cents).map_err(|_| INVALID_AMOUNT)
}

/// Structural validation only. No assumption about today's issue window,
/// available numbers, current registry evidence or rights to issue.
pub fn validate(issuer: i64, req: &Request) -> Result<Summary> {
    let scope = common(issuer, req)?;
    if let Some(info) = &req.export {
        let amount = export::validate(&scope, req, info)?;
        Ok(Summary {
            total: amount.to_string(),
            currency: info.currency.clone(),
            service: "wsfexv1".into(),
        })
    } else {
        let total = if req.document_type == 99 {
            domestic::anonymous(req, &req.issue_date)?.to_string()
        } else {
            domestic::build(&scope, req, &req.issue_date, None)?
                .1
                .to_string()
        };
        Ok(Summary {
            total,
            currency: "PES".into(),
            service: "wsfev1".into(),
        })
    }
}

pub async fn last(client: &Client, point_of_sale: u32, voucher_type: u16) -> Result<u32> {
    homologation(client)?;
    let point = series(point_of_sale, voucher_type)?;
    if export_kind(voucher_type) {
        return export::last(client, point, voucher_type).await;
    }
    let query = fe::FeCompUltimoAutorizado {
        pto_vta: point,
        cbte_tipo: voucher_type.into(),
    };
    let reply = client.execute(&query).await.map_err(|_| LAST_ERROR)?;
    domestic::last_number(&query, reply)
}

/// A read-only, minimal summary. This path cannot authorize a PDF or clear
/// an uncertain submission because the original request is not available.
pub async fn lookup(
    client: &Client,
    issuer: i64,
    point_of_sale: u32,
    voucher_type: u16,
    number: u32,
) -> Result<Value> {
    homologation(client)?;
    scope(issuer)?;
    let point = key(point_of_sale, voucher_type, number)?;
    if export_kind(voucher_type) {
        export::lookup(client, point, voucher_type, number).await
    } else {
        response::lookup(client, point, voucher_type, number).await
    }
}

enum Payload {
    Domestic(Box<fe::FeCaeSolicitar>),
    Anonymous(Box<arca_rs::invoice::InvoiceC>),
    Export(Box<export::Plan>),
}

/// Bound to a single client. Consuming submit prevents a retry on this plan.
pub struct Prepared<'a> {
    client: &'a Client,
    scope: Scope,
    request_hash: [u8; 32],
    payload: Payload,
    checked_at: Instant,
}

fn next(req: &Request, previous: u32) -> Result<()> {
    if previous.checked_add(1) != Some(req.number) {
        return Err(WRONG_NUMBER);
    }
    Ok(())
}

pub async fn prepare<'a>(
    client: &'a Client,
    issuer: i64,
    req: &Request,
    today: &str,
) -> Result<Prepared<'a>> {
    homologation(client)?;
    let scope = common(issuer, req)?;
    let checked_at = Instant::now();
    let payload = if let Some(info) = &req.export {
        let plan = export::verified(client, &scope, req, info, today).await?;
        export::preflight(client, &scope, &plan, info).await?;
        Payload::Export(Box::new(plan))
    } else if req.document_type == 99 {
        Payload::Anonymous(Box::new(domestic::anonymous_invoice(client, req, today)?))
    } else {
        Payload::Domestic(Box::new(
            domestic::preflight(client, &scope, req, today).await?,
        ))
    };
    let previous = last(client, req.point_of_sale, req.voucher_type).await?;
    next(req, previous)?;
    if previous > 0 {
        let prior = lookup(
            client,
            issuer,
            req.point_of_sale,
            req.voucher_type,
            previous,
        )
        .await?;
        if prior["issue_date"]
            .as_str()
            .is_none_or(|s| s > req.issue_date.as_str())
        {
            return Err("La fecha es anterior a la del último autorizado o no pudo comprobarse.");
        }
    }
    if checked_at.elapsed() >= PREFLIGHT_LIFETIME {
        return Err(LAST_ERROR);
    }
    Ok(Prepared {
        client,
        scope,
        request_hash: response::fingerprint(issuer, req)?,
        payload,
        checked_at,
    })
}

impl Prepared<'_> {
    pub async fn submit(self) -> Outcome {
        if self.checked_at.elapsed() >= PREFLIGHT_LIFETIME {
            return Outcome::pending();
        }
        let result = match self.payload {
            Payload::Domestic(payload) => match self.client.execute(&*payload).await {
                Ok(reply) => response::submitted(&self.scope, &payload, &reply),
                Err(_) => Outcome::pending(),
            },
            Payload::Anonymous(mut invoice) => {
                response::anonymous_result(invoice.authorize().await)
            }
            Payload::Export(plan) => export::submit(self.client, &self.scope, &plan).await,
        };
        result.bound(self.request_hash)
    }
}

/// Read-back is deliberately independent of the current issue window.
pub async fn consult(client: &Client, issuer: i64, req: &Request) -> Result<Outcome> {
    homologation(client)?;
    let scope = common(issuer, req)?;
    let result = if let Some(info) = &req.export {
        let plan = export::verified(client, &scope, req, info, &req.issue_date).await?;
        export::consult(client, &scope, &plan).await?
    } else if req.document_type == 99 {
        let mut invoice = domestic::anonymous_invoice(client, req, &req.issue_date)?;
        response::anonymous_lookup(invoice.reconcile().await.map_err(|_| READ_ERROR)?)
    } else {
        let (payload, _) = domestic::build(&scope, req, &req.issue_date, None)?;
        let reply =
            domestic::query(client, req.point_of_sale, req.voucher_type, req.number).await?;
        response::recovered(&payload, &reply)
    };
    Ok(result.bound(response::fingerprint(issuer, req)?))
}
