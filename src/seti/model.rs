use super::{Error, Result};
use crate::{Cuit, domain::CENTAVOS_PER_PESO};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

const MAX_AMOUNT_CENTS: u64 = 999_999_999_999;
const MAX_AMOUNT_WHOLE_DIGITS: usize = 10;
const MAX_VEP_OR_TRANSACTION_ID: u64 = 999_999_999_999;
const MAX_FORM_CODE: u16 = 9_999;
const MAX_PAYMENT_TYPE: u16 = 9_999;
const MAX_TAX_CODE: u16 = 9_999;
const MAX_ESTABLISHMENT_CODE: u8 = 99;
const MAX_DETAIL_FIELD: u8 = 99;
const MAX_CONCEPT_OR_INSTALLMENT: u16 = 999;
const MAX_TEXT_CHARS: usize = 60;
const EXPIRATION_DATE_LENGTH: usize = "YYYY-MM-DD".len();

// SETI encodes periods as YYYYMM, with month 00 for an annual obligation.
const FISCAL_PERIOD_RANGE: std::ops::RangeInclusive<u32> = 100_000..=999_912;
const MONTH_MODULUS: u32 = 100;
const LAST_MONTH: u32 = 12;

/// Two-decimal SETI amount between 0.01 and 9,999,999,999.99 inclusive.
///
/// ```
/// # fn main() -> Result<(), arca_rs::seti::Error> {
/// let fee = arca_rs::seti::Amount::from_cents(12345)?;
/// assert_eq!(fee.cents(), 12345);
/// # Ok(()) }
/// ```
#[derive(Clone, Copy, Eq, PartialEq, Hash, PartialOrd, Ord)]
pub struct Amount(u64);

impl Amount {
    /// Construct an amount without binary floating-point rounding.
    ///
    /// # Errors
    /// Rejects zero or a value above the SETI decimal limit.
    pub fn from_cents(cents: u64) -> Result<Self> {
        if (1..=MAX_AMOUNT_CENTS).contains(&cents) {
            Ok(Self(cents))
        } else {
            Err(Error::Invalid("importe"))
        }
    }

    /// Return the amount in hundredths of a monetary unit.
    pub fn cents(self) -> u64 {
        self.0
    }

    fn parse(s: &str) -> Option<Self> {
        let (whole, fraction) = s.split_once('.').unwrap_or((s, "00"));
        if !whole.bytes().all(|b| b.is_ascii_digit()) || whole.len() > MAX_AMOUNT_WHOLE_DIGITS {
            return None;
        }
        let fraction = match fraction.as_bytes() {
            [a] if a.is_ascii_digit() => (a - b'0') * 10,
            [a, b] if a.is_ascii_digit() && b.is_ascii_digit() => (a - b'0') * 10 + (b - b'0'),
            _ => return None,
        };
        Self::from_cents(whole.parse::<u64>().ok()? * CENTAVOS_PER_PESO + u64::from(fraction)).ok()
    }
}

impl Serialize for Amount {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        let fixed = format!(
            "{}.{:02}",
            self.0 / CENTAVOS_PER_PESO,
            self.0 % CENTAVOS_PER_PESO
        );
        let number: serde_json::Number = fixed.parse().map_err(serde::ser::Error::custom)?;
        number.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Amount {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        // The manual uses both quoted decimals and JSON number literals.
        let raw = <&serde_json::value::RawValue>::deserialize(deserializer)?;
        let lexeme = raw.get();
        let digits = lexeme
            .strip_prefix('"')
            .and_then(|s| s.strip_suffix('"'))
            .unwrap_or(lexeme);
        Self::parse(digits).ok_or_else(|| serde::de::Error::custom("invalid SETI amount"))
    }
}

/// An individual tax line making up the VEP total.
#[derive(Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct Obligation {
    /// Tax code, 1 through 9999.
    #[serde(rename = "impuesto")]
    pub tax: u16,
    /// Amount due for this tax.
    #[serde(rename = "importe")]
    pub amount: Amount,
}

impl Obligation {
    pub(super) fn valid_tax(&self) -> bool {
        (1..=MAX_TAX_CODE).contains(&self.tax)
    }
}

/// A form-specific additional field. Check the agreement for accepted fields.
#[derive(Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct Detail {
    /// Form field number.
    #[serde(rename = "campo")]
    pub field: u8,
    /// Data format.
    #[serde(rename = "campoTipo", default)]
    pub kind: FieldType,
    /// Field value, up to 60 characters.
    #[serde(rename = "contenido")]
    pub value: String,
}

/// Format of a supplementary VEP field.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum FieldType {
    /// Numeric content.
    #[serde(rename = "N")]
    #[default]
    Numeric,
    /// Character content.
    #[serde(rename = "C")]
    Text,
}

/// Required form information for a new *volante electrónico de pago*.
///
/// The client supplies `ownerCuit` from the represented identity and computes
/// the total in cents from the tax lines. Keep the transaction ID unique
/// within that identity. Reuse it only for the same intended transaction.
#[derive(Clone, Eq, PartialEq)]
pub struct Vep {
    /// Owner-assigned transaction ID of up to twelve digits.
    pub transaction_id: u64,
    /// ARCA form code.
    pub form: u16,
    /// Payment type for this form.
    pub payment_type: u16,
    /// Taxpayer whose obligation is being recorded.
    pub taxpayer: Cuit,
    /// YYYYMM. Month 00 represents an annual period.
    pub period: u32,
    /// At least one tax line.
    pub obligations: Vec<Obligation>,
    /// Additional information, dependent on the form.
    pub options: Options,
}

/// Optional fields for a new VEP. Absent fields use server defaults.
#[derive(Clone, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Options {
    /// ISO calendar date, YYYY-MM-DD.
    #[serde(rename = "fechaExpiracion", skip_serializing_if = "Option::is_none")]
    pub expires: Option<String>,
    /// Collecting agency description.
    #[serde(rename = "orgRecaudDesc", skip_serializing_if = "Option::is_none")]
    pub agency: Option<String>,
    /// Office or establishment code.
    #[serde(rename = "establecimiento", skip_serializing_if = "Option::is_none")]
    pub establishment: Option<u8>,
    /// Revenue concept code.
    #[serde(rename = "concepto", skip_serializing_if = "Option::is_none")]
    pub concept: Option<u16>,
    /// Revenue sub-concept code.
    #[serde(rename = "subConcepto", skip_serializing_if = "Option::is_none")]
    pub sub_concept: Option<u16>,
    /// Advance or installment number.
    #[serde(rename = "anticipoCuota", skip_serializing_if = "Option::is_none")]
    pub installment: Option<u16>,
    /// Additional form fields.
    #[serde(rename = "detalles", skip_serializing_if = "Vec::is_empty")]
    pub details: Vec<Detail>,
    /// Payment origin description.
    #[serde(rename = "origenPago", skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    /// Originating user, if different from the default.
    #[serde(
        rename = "usuarioCUIT",
        skip_serializing_if = "Option::is_none",
        serialize_with = "optional_cuit"
    )]
    pub user: Option<Cuit>,
    /// Optional paying party.
    #[serde(
        rename = "pagadorCuit",
        skip_serializing_if = "Option::is_none",
        serialize_with = "optional_cuit"
    )]
    pub payer: Option<Cuit>,
}

// A numeric JSON field cannot preserve an eleven-digit CUIT with a leading zero.
fn numeric_cuit(value: &Cuit, field: &'static str) -> Result<u64> {
    if value.as_str().starts_with('0') {
        return Err(Error::Invalid(field));
    }
    value.as_str().parse().map_err(|_| Error::Invalid(field))
}

fn optional_cuit<S: Serializer>(
    value: &Option<Cuit>,
    s: S,
) -> std::result::Result<S::Ok, S::Error> {
    value
        .as_ref()
        .map(|c| numeric_cuit(c, "CUIT"))
        .transpose()
        .map_err(serde::ser::Error::custom)?
        .serialize(s)
}

#[derive(Serialize)]
pub(super) struct Form<'a> {
    #[serde(rename = "ownerCuit")]
    owner: u64,
    #[serde(rename = "ownerTransactionId")]
    transaction: u64,
    #[serde(rename = "nroFormulario")]
    form: u16,
    #[serde(rename = "codTipoPago")]
    kind: u16,
    #[serde(rename = "contribuyenteCUIT")]
    taxpayer: u64,
    #[serde(rename = "periodoFiscal")]
    period: u32,
    #[serde(rename = "obligaciones")]
    obligations: &'a [Obligation],
    #[serde(rename = "importe")]
    amount: Amount,
    #[serde(flatten)]
    options: &'a Options,
}

pub(super) fn valid_id(id: u64) -> Result<()> {
    if (1..=MAX_VEP_OR_TRANSACTION_ID).contains(&id) {
        Ok(())
    } else {
        Err(Error::Invalid("VEP or transaction identifier"))
    }
}

fn obligations_total(lines: &[Obligation]) -> Result<Amount> {
    if lines.is_empty() {
        return Err(Error::Invalid("obligaciones"));
    }
    let total = lines.iter().try_fold(0_u64, |sum, line| {
        if !line.valid_tax() {
            return Err(Error::Invalid("impuesto"));
        }
        sum.checked_add(line.amount.cents())
            .ok_or(Error::Invalid("importe"))
    })?;
    Amount::from_cents(total)
}

impl Vep {
    /// Verify the field ranges and calculate the exact total before submission.
    ///
    /// # Errors
    /// Returns the first invalid field, including an overflowing sum.
    pub fn validate(&self) -> Result<Amount> {
        valid_id(self.transaction_id)?;
        if self.form > MAX_FORM_CODE || self.payment_type > MAX_PAYMENT_TYPE {
            return Err(Error::Invalid("form or payment type"));
        }
        if !FISCAL_PERIOD_RANGE.contains(&self.period) || self.period % MONTH_MODULUS > LAST_MONTH {
            return Err(Error::Invalid("periodoFiscal"));
        }
        let options = &self.options;
        if let Some(s) = &options.expires {
            let fmt = time::macros::format_description!("[year]-[month]-[day]");
            if s.len() != EXPIRATION_DATE_LENGTH || time::Date::parse(s, fmt).is_err() {
                return Err(Error::Invalid("fechaExpiracion"));
            }
        }
        if options
            .establishment
            .is_some_and(|x| x > MAX_ESTABLISHMENT_CODE)
            || [options.concept, options.sub_concept, options.installment]
                .into_iter()
                .flatten()
                .any(|x| x > MAX_CONCEPT_OR_INSTALLMENT)
            || [options.agency.as_ref(), options.origin.as_ref()]
                .into_iter()
                .flatten()
                .any(|s| s.chars().count() > MAX_TEXT_CHARS)
            || options.details.iter().any(|d| {
                d.field > MAX_DETAIL_FIELD
                    || !(1..=MAX_TEXT_CHARS).contains(&d.value.chars().count())
            })
        {
            return Err(Error::Invalid("optional VEP field"));
        }
        obligations_total(&self.obligations)
    }

    pub(super) fn wire(&self, owner: &Cuit) -> Result<Form<'_>> {
        Ok(Form {
            owner: numeric_cuit(owner, "ownerCuit")?,
            transaction: self.transaction_id,
            form: self.form,
            kind: self.payment_type,
            taxpayer: numeric_cuit(&self.taxpayer, "contribuyenteCUIT")?,
            period: self.period,
            obligations: &self.obligations,
            amount: self.validate()?,
            options: &self.options,
        })
    }
}

/// Health of a SETI dependency.
#[derive(Debug, Deserialize, Clone, Copy, Eq, PartialEq)]
pub enum Health {
    /// The component is operating normally.
    #[serde(rename = "OK")]
    Ok,
    /// The component reports an error.
    #[serde(rename = "ERROR")]
    Error,
}

/// SETI availability, independent of caller authorization.
#[derive(Debug, Deserialize, Clone, Copy, Eq, PartialEq)]
pub struct Status {
    /// Application service.
    pub appserver: Health,
    /// Database.
    pub dbserver: Health,
}

/// The VEP created or recovered by an idempotent v1 submission.
#[derive(Deserialize)]
#[non_exhaustive]
pub struct Created {
    /// VEP number. The OpenAPI contract calls this field `vepId`.
    #[serde(rename = "nroVEP", alias = "vepId")]
    pub number: u64,
    /// Expiration date or timestamp, as returned by the service.
    #[serde(rename = "fechaExpiracion")]
    pub expires: Option<String>,
    /// Payment image. Treat as untrusted, sensitive data.
    #[serde(rename = "qrBase64")]
    pub qr: Option<String>,
    /// Untrusted payment URL. The SDK never follows it.
    #[serde(rename = "entidadDePagoUrl")]
    pub payment_url: Option<String>,
}

fn response_cuit<'de, D: Deserializer<'de>>(d: D) -> std::result::Result<Option<Cuit>, D::Error> {
    Option::<u64>::deserialize(d)?
        .map(|id| id.to_string().parse().map_err(serde::de::Error::custom))
        .transpose()
}

/// A returned payment order. The original response preserves any extra form information.
#[derive(Deserialize)]
#[non_exhaustive]
pub struct Order {
    /// Owner returned by SETI, if present.
    #[serde(rename = "ownerCuit", default, deserialize_with = "response_cuit")]
    pub owner: Option<Cuit>,
    /// Assigned VEP number.
    #[serde(rename = "nroVEP")]
    pub number: u64,
    /// External organization's transaction identifier.
    #[serde(rename = "ownerTransactionId")]
    pub transaction_id: Option<u64>,
    /// Total amount due.
    #[serde(rename = "importe")]
    pub amount: Amount,
    /// Tax lines.
    #[serde(rename = "obligaciones")]
    pub obligations: Vec<Obligation>,
    /// Additional fields.
    #[serde(rename = "detalles", default)]
    pub details: Vec<Detail>,
}

impl Order {
    /// Check that valid tax lines add up to the reported total, in exact cents.
    /// This does not confirm payment or match the order to your original intent.
    #[must_use]
    pub fn matches_obligations(&self) -> bool {
        obligations_total(&self.obligations).is_ok_and(|amount| amount == self.amount)
    }
}

/// Payment record, including cancelled payments. Receipt presence alone
/// does not establish settlement. Check cancellation, amount and currency.
#[derive(Deserialize)]
#[non_exhaustive]
pub struct Receipt {
    /// Corresponding VEP.
    #[serde(rename = "nroVEP")]
    pub number: u64,
    /// Amount paid.
    #[serde(rename = "importe")]
    pub amount: Amount,
    /// Currency code. The v1 manual specifies 1 for ARS and 4 for USD.
    /// Its example omits this required field. The SDK never infers a missing currency.
    #[serde(rename = "moneda")]
    pub currency: u8,
    /// Original cancellation date, when ARCA reports an annulment.
    #[serde(rename = "fechaAnulacion")]
    pub cancelled_on: Option<String>,
    /// Payment time as supplied by ARCA.
    #[serde(rename = "fechaHoraPago")]
    pub paid_at: String,
    /// Payment transaction number.
    #[serde(rename = "nroTransaccion")]
    pub transaction_id: u64,
}

/// A v1 query result, including a receipt only when available.
#[derive(Deserialize)]
#[non_exhaustive]
pub struct Record {
    /// Issued order.
    #[serde(rename = "VEP")]
    pub order: Order,
    /// Payment receipt.
    #[serde(rename = "CP")]
    pub receipt: Option<Receipt>,
    /// Optional payment image.
    #[serde(rename = "qrBase64")]
    pub qr: Option<String>,
    /// Untrusted payment URL.
    #[serde(rename = "entidadDePagoUrl")]
    pub payment_url: Option<String>,
}

/// VEP identifier in a batch.
#[derive(Deserialize)]
#[non_exhaustive]
pub struct Reference {
    /// Owner transaction.
    #[serde(rename = "ownerTransactionId")]
    pub transaction_id: Option<u64>,
    /// VEP number.
    #[serde(rename = "nroVEP")]
    pub number: u64,
}

/// A v2 order, consolidated order or group of orders.
#[derive(Deserialize)]
#[non_exhaustive]
pub struct Batch {
    /// Owner returned by SETI, if present.
    #[serde(rename = "ownerCuit", default, deserialize_with = "response_cuit")]
    pub owner: Option<Cuit>,
    /// External transaction ID.
    #[serde(rename = "ownerTransaccionId", alias = "ownerTransactionId")]
    pub transaction_id: Option<u64>,
    /// VEP type.
    #[serde(rename = "tipoVEP")]
    pub kind: Option<String>,
    /// Consolidated order reference.
    #[serde(rename = "VEPConsolidado")]
    pub consolidated: Option<Reference>,
    /// Single VEP, if present.
    #[serde(rename = "vep")]
    pub order: Option<Order>,
    /// Individual orders in the batch.
    #[serde(rename = "subVEPs")]
    pub orders: Option<Vec<Reference>>,
    /// Receipts for paid orders.
    #[serde(rename = "CPs")]
    pub receipts: Option<Vec<Receipt>>,
    /// Optional payment image.
    #[serde(rename = "qrBase64")]
    pub qr: Option<String>,
    /// Untrusted payment URL.
    #[serde(rename = "entidadDePagoUrl")]
    pub payment_url: Option<String>,
}

impl Batch {
    pub(super) fn numbers(&self) -> impl Iterator<Item = u64> {
        self.consolidated
            .iter()
            .chain(self.orders.iter().flatten())
            .map(|r| r.number)
            .chain(self.order.iter().map(|o| o.number))
    }

    /// Whether a VEP number appears in the returned order or batch references.
    /// Check each receipt against these references and your original records.
    /// A partial response may contain insufficient evidence to settle a payment.
    #[must_use]
    pub fn references(&self, number: u64) -> bool {
        self.numbers().any(|n| n == number)
    }
}

macro_rules! redact {
    ($($ty:ty),+ $(,)?) => {$(
        impl fmt::Debug for $ty {
            fn fmt(&self, f:&mut fmt::Formatter<'_>)->fmt::Result {
                f.write_str(concat!(stringify!($ty),"([redacted])"))
            }
        }
    )+};
}

redact!(
    Amount, Obligation, Detail, Vep, Options, Created, Record, Order, Receipt, Reference, Batch
);
