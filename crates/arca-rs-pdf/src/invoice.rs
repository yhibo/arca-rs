//! Structured invoice printing with a separate authorization footer.
//!
//! Render a reviewed draft with [`Status::Draft`]. For an authorized print,
//! first reconcile the underlying transaction and pass its immutable [`Document`].
//! Matching the QR fields cannot establish approval, the recipient's tax status
//! or compliance with a specific regime.

use crate::{Error, Paper};
use arca_rs_documents::{Authorization, Document, DocumentData, Recipient};
use std::fmt;
use time::Date;

mod canvas;
mod sheet;
mod ticket;

/// An individual product or service. Supply ungrouped decimal numbers, using
/// a dot as the decimal separator. The print layer never calculates taxes.
#[derive(Clone, Default)]
pub struct Row {
    /// Product or service description.
    pub description: String,
    /// Number of units.
    pub quantity: String,
    /// Printed unit of measure.
    pub unit: String,
    /// Price per unit before separately itemized taxes.
    pub unit_price: String,
    /// Tax treatment or rate, if applicable.
    pub tax: String,
    /// Extended line amount in the same currency and tax basis as the price.
    pub amount: String,
}

/// Issuer, recipient and commercial details for a single document.
///
/// Enter dates as `YYYYMMDD` or `YYYY-MM-DD`. Use ungrouped decimals as in
/// [`DocumentData`]. Amounts are displayed using Argentine punctuation.
/// Callers are responsible for the prices, disclosures and required fields.
#[derive(Clone, Default)]
pub struct Invoice {
    /// Issuer's legal name.
    pub issuer_name: String,
    /// Issuer's business address.
    pub issuer_address: String,
    /// Issuer's VAT status.
    pub issuer_vat: String,
    /// Provincial gross income registration.
    pub gross_income: String,
    /// Date on which business activities started.
    pub activity_start: String,
    /// Eleven-digit issuer CUIT.
    pub issuer_cuit: String,
    /// Buyer's legal name.
    pub customer_name: String,
    /// Buyer's address.
    pub customer_address: String,
    /// Buyer's VAT status.
    pub customer_vat: String,
    /// Buyer's labeled identification number. For a QR recipient use the
    /// exact result of [`recipient_label`].
    pub customer_id: String,
    /// Commercial payment terms.
    pub payment_terms: String,
    /// Voucher name without its class.
    pub title: String,
    /// Single class letter.
    pub class: String,
    /// ARCA voucher code.
    pub voucher_type: u16,
    /// Issuing point.
    pub point_of_sale: u32,
    /// Voucher number.
    pub number: u32,
    /// Date of issue.
    pub issue_date: String,
    /// ARCA currency code.
    pub currency: String,
    /// Exchange rate in pesos.
    pub exchange_rate: String,
    /// Total amount.
    pub total: String,
    /// Ordered commercial lines.
    pub items: Vec<Row>,
    /// Labeled subtotals and tax amounts, excluding the grand total.
    pub totals: Vec<(String, String)>,
    /// Disclosures such as associated documents, service dates and terms.
    pub notes: Vec<String>,
}

/// Provenance of a document. Drafts cannot carry a verification QR.
#[derive(Clone, Copy)]
#[non_exhaustive]
pub enum Status<'a> {
    /// Unsubmitted local preview.
    Draft,
    /// Public worked example. Marked invalid on every page.
    Sample {
        /// Example QR data.
        document: &'a Document,
        /// Example authorization expiry.
        expires: &'a str,
    },
    /// An authorization in the ARCA test environment.
    Homologation {
        /// Reconciled test document.
        document: &'a Document,
        /// Authorization expiry.
        expires: &'a str,
    },
    /// An authorization in the live environment.
    Production {
        /// Reconciled production document.
        document: &'a Document,
        /// Authorization expiry.
        expires: &'a str,
    },
}

macro_rules! redacted {
    ($($t:ty),+) => {$(
        impl fmt::Debug for $t {
            fn fmt(&self, f: &mut fmt::Formatter<'_>)->fmt::Result {
                f.write_str(concat!(stringify!($t),"([redacted])"))
            }
        }
    )+};
}
redacted!(Invoice, Row, Status<'_>);

impl<'a> Status<'a> {
    fn approval(self) -> Option<(&'a Document, &'a str)> {
        match self {
            Self::Draft => None,
            Self::Sample { document, expires }
            | Self::Homologation { document, expires }
            | Self::Production { document, expires } => Some((document, expires)),
        }
    }
    fn banner(self) -> &'static str {
        match self {
            Self::Draft => "BORRADOR",
            Self::Sample { .. } => "EJEMPLO",
            Self::Homologation { .. } => "HOMOLOGACIÓN",
            Self::Production { .. } => "ORIGINAL",
        }
    }
    fn live(self) -> bool {
        matches!(self, Self::Production { .. })
    }
}

const MAX_ENTRIES: usize = 4096;
const MAX_BYTES: usize = 128 * 1024;

impl Invoice {
    /// Render a complete PDF without network or disk access.
    ///
    /// # Errors
    /// Returns an error if required fields are absent, QR data conflicts
    /// with printed fields, text exceeds Latin-1, or layout limits are exceeded.
    pub fn render(&self, paper: Paper, status: Status<'_>) -> Result<Vec<u8>, Error> {
        self.validate(status)?;
        let pages = match paper {
            Paper::A4 => sheet::layout(self, status)?,
            Paper::Roll58 | Paper::Roll80 => ticket::layout(self, status, paper)?,
        };
        canvas::finish(pages, status)
    }

    fn validate(&self, status: Status<'_>) -> Result<(), Error> {
        if self.items.is_empty()
            || self.issuer_name.trim().is_empty()
            || self.title.trim().is_empty()
            || self.class.len() != 1
            || !self.class.as_bytes()[0].is_ascii_uppercase()
            || !(1..=999).contains(&self.voucher_type)
            || !(1..=99999).contains(&self.point_of_sale)
            || !(1..=99_999_999).contains(&self.number)
            || self.issuer_cuit.len() != 11
            || !self.issuer_cuit.bytes().all(|b| b.is_ascii_digit())
            || self.currency.len() != 3
            || !self
                .currency
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        {
            return Err(Error::Field("invoice"));
        }
        if self.items.len() > MAX_ENTRIES
            || self.notes.len() > MAX_ENTRIES
            || self.totals.len() > 32
        {
            return Err(Error::Limit);
        }
        let expected = match self.voucher_type {
            1..=5 | 201..=203 => "A",
            6..=10 | 206..=208 => "B",
            11..=13 | 15 | 211..=213 => "C",
            19..=21 => "E",
            51..=54 => "M",
            195..=197 => "T",
            _ => return Err(Error::Field("voucher_type")),
        };
        if self.class != expected {
            return Err(Error::Field("class"));
        }
        let mut budget = MAX_BYTES;
        let mut check = |s: &str| {
            budget = budget.checked_sub(s.len()).ok_or(Error::Limit)?;
            if s.len() > 4096 {
                return Err(Error::Limit);
            }
            if !s.chars().all(|c| matches!(c,' '..='~'|'\u{a0}'..='ÿ')) {
                return Err(Error::Text);
            }
            Ok(())
        };
        for s in [
            &self.issuer_name,
            &self.issuer_address,
            &self.issuer_vat,
            &self.activity_start,
            &self.gross_income,
            &self.customer_name,
            &self.customer_id,
            &self.customer_address,
            &self.customer_vat,
            &self.payment_terms,
            &self.title,
        ] {
            check(s)?;
        }
        for s in &self.notes {
            check(s)?;
        }
        for row in &self.items {
            if row.description.trim().is_empty() {
                return Err(Error::Field("description"));
            }
            for s in [&row.description, &row.unit, &row.tax] {
                check(s)?;
            }
            for n in [&row.quantity, &row.unit_price, &row.amount] {
                number(n, 6)?;
            }
        }
        for (label, value) in &self.totals {
            check(label)?;
            number(value, 2)?;
        }
        number(&self.total, 2)?;
        number(&self.exchange_rate, 6)?;
        let issued = calendar_date(&self.issue_date)?;
        if !self.activity_start.is_empty() && calendar_date(&self.activity_start)? > issued {
            return Err(Error::Field("activity_start"));
        }
        if let Some((document, expiry)) = status.approval() {
            if calendar_date(expiry)? < issued {
                return Err(Error::Field("expiry"));
            }
            let data = document.data();
            if let Some(id) = data.recipient {
                if self.customer_id != recipient_label(id) {
                    return Err(Error::Field("customer_id"));
                }
            } else if self.class != "E"
                && !self.customer_id.is_empty()
                && self.customer_id != UNIDENTIFIED
            {
                return Err(Error::Field("customer_id"));
            }
            let printed = Document::new(DocumentData {
                issuer_cuit: &self.issuer_cuit,
                point_of_sale: self.point_of_sale,
                voucher_type: self.voucher_type,
                voucher_number: self.number,
                issue_date: &self.issue_date,
                currency: &self.currency,
                amount: &self.total,
                exchange_rate: &self.exchange_rate,
                ..data
            })
            .map_err(|_| Error::Field("authorization"))?;
            if &printed != document {
                return Err(Error::Field("authorization"));
            }
        }
        Ok(())
    }

    fn currency_label(&self) -> &str {
        match self.currency.as_str() {
            "DOL" => "USD",
            "PES" => "ARS",
            other => other,
        }
    }
    fn tax_columns(&self) -> bool {
        self.items.iter().any(|r| !r.tax.is_empty())
    }
    fn cuit(&self) -> String {
        let s = &self.issuer_cuit;
        format!("{}-{}-{}", &s[..2], &s[2..10], &s[10..])
    }
    fn serial(&self) -> String {
        format!("{:05}-{:08}", self.point_of_sale, self.number)
    }
}

const UNIDENTIFIED: &str = "Sin identificar (99 / 0)";

/// Format a QR recipient as it must appear in [`Invoice::customer_id`].
pub fn recipient_label(id: Recipient) -> String {
    let digits = id.document_number.to_string();
    let label = match id.document_type {
        80 => "CUIT",
        86 => "CUIL",
        87 => "CDI",
        96 => return format!("DNI {digits}"),
        99 if id.document_number == 0 => return UNIDENTIFIED.to_owned(),
        kind => return format!("Doc. {kind} / {digits}"),
    };
    if digits.len() == 11 {
        format!(
            "{label} {}-{}-{}",
            &digits[..2],
            &digits[2..10],
            &digits[10..]
        )
    } else {
        format!("{label} {digits}")
    }
}

fn calendar_date(s: &str) -> Result<Date, Error> {
    if !s.is_ascii() {
        return Err(Error::Field("date"));
    }
    let (year, month, day) = match s.as_bytes() {
        [_, _, _, _, b'-', _, _, b'-', _, _] => (&s[..4], &s[5..7], &s[8..]),
        [_, _, _, _, _, _, _, _] => (&s[..4], &s[4..6], &s[6..]),
        _ => return Err(Error::Field("date")),
    };
    if ![year, month, day]
        .iter()
        .all(|n| n.bytes().all(|b| b.is_ascii_digit()))
        || year == "0000"
    {
        return Err(Error::Field("date"));
    }
    let error = || Error::Field("date");
    let month = month
        .parse::<u8>()
        .ok()
        .and_then(|m| m.try_into().ok())
        .ok_or_else(error)?;
    Date::from_calendar_date(
        year.parse().map_err(|_| error())?,
        month,
        day.parse().map_err(|_| error())?,
    )
    .map_err(|_| error())
}

fn date(s: &str) -> Result<String, Error> {
    let (year, month, day) = calendar_date(s)?.to_calendar_date();
    Ok(format!("{day:02}/{:02}/{year:04}", u8::from(month)))
}

fn number(s: &str, scale: usize) -> Result<(), Error> {
    let (whole, fraction) = s.split_once('.').unwrap_or((s, ""));
    if whole.is_empty()
        || whole.len() > 20
        || fraction.len() > scale
        || s.ends_with('.')
        || !whole
            .bytes()
            .chain(fraction.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return Err(Error::Field("decimal"));
    }
    Ok(())
}

fn decimal(s: &str, precision: usize) -> String {
    let (whole, fraction) = s.split_once('.').unwrap_or((s, ""));
    let mut out = String::new();
    for (i, ch) in whole.char_indices() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(ch);
    }
    if fraction.is_empty() && precision == 0 {
        out
    } else {
        format!("{out},{fraction:0<precision$}")
    }
}

fn money(s: &str) -> String {
    decimal(s, 2)
}

fn kind(a: Authorization<'_>) -> &'static str {
    match a {
        Authorization::Cae(_) => "CAE",
        Authorization::Caea(_) => "CAEA",
    }
}
