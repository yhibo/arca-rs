//! Validate one ordinary A, B or C invoice or linked note before WSFEv1.
//! Enable `specialized` for selected MTXCA, export E, tourism T and MiPyME requests
//! and for offline correlation of approval and lookup responses.
//!
//! [`Draft::validate`] works without a client, credentials or an assigned number.
//! [`Validated::request`] constructs the typed request using a caller-reserved
//! number and the submission date in Argentina. Neither step contacts ARCA.
//!
//! ```
//! use arca_rs::invoice::Buyer;
//! use arca_rs_invoicing::{Concept, Currency, Draft, Line, Recipient, Treatment, VatRate, Voucher};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let issuer = "30000000007".parse()?;
//! let customer = Buyer::dni(12_345_678)?;
//! let lines = [Line::new("100.00".parse()?, Treatment::Taxed(VatRate::Percent21))];
//! let draft = Draft {
//!     issuer: &issuer,
//!     recipient: Recipient::Consumer(&customer),
//!     voucher: Voucher::InvoiceB,
//!     point_of_sale: 1,
//!     issue_date: "20261210",
//!     concept: Concept::Goods,
//!     currency: Currency::Pesos,
//!     lines: &lines,
//!     taxes: &[],
//!     associated: None,
//! };
//! let validated = draft.validate()?;
//! assert_eq!(validated.totals().total.cents(), 12_100);
//! let request = validated.request(42, "20261210")?;
//! assert!(request.fe_cae_req.is_some());
//! # Ok(()) }
//! ```
//!
//! Issuer status, applicable rules, customer registration, catalog availability,
//! point of sale, exchange quotes and sequence checks still belong to the
//! caller and ARCA. Ensure that the client represents the same issuer. Keep
//! the request and its outcome together and reconcile any uncertain submission.

use std::fmt;

use arca_rs::{Cuit, Decimal, invoice::Buyer, services::wsfev1 as fe};
use time::Date;

mod amounts;
pub mod batch;
pub mod caea;
pub mod catalog;
mod exchange;
mod extras;
pub mod regimes;
pub use exchange::QuotePlan;
#[cfg(feature = "specialized")]
pub mod specialized;
pub use extras::{BuyerShare, Landlord, OptionalField, RentalBilling, SuretyPoint, SuretyPolicy};
mod recovery;
pub use recovery::Decision;
mod request;
mod validation;

pub use amounts::{Amount, Line, Tax, Totals, Treatment, VatRate, VatSubtotal};

/// A rejected input. Field names and rules are static and contain no input data.
#[derive(Clone, Copy, Eq, PartialEq, Debug, thiserror::Error)]
#[non_exhaustive]
#[error("invalid {field} ({rule})")]
pub struct Error {
    /// WSFE field or local input that caused the error.
    pub field: &'static str,
    /// Rule or expected format, including the WSFE number where applicable.
    pub rule: &'static str,
}

impl Error {
    const fn new(field: &'static str, rule: &'static str) -> Self {
        Self { field, rule }
    }
}

/// Ordinary WSFEv1 invoice and note codes supported by this workflow.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[repr(i32)]
pub enum Voucher {
    /// Factura A.
    InvoiceA = 1,
    /// Nota de débito A.
    DebitA = 2,
    /// Nota de crédito A.
    CreditA = 3,
    /// Factura B.
    InvoiceB = 6,
    /// Nota de débito B.
    DebitB = 7,
    /// Nota de crédito B.
    CreditB = 8,
    /// Factura C.
    InvoiceC = 11,
    /// Nota de débito C.
    DebitC = 12,
    /// Nota de crédito C.
    CreditC = 13,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    A,
    B,
    C,
}

impl Voucher {
    fn class(self) -> Class {
        match self {
            Self::InvoiceA | Self::DebitA | Self::CreditA => Class::A,
            Self::InvoiceB | Self::DebitB | Self::CreditB => Class::B,
            Self::InvoiceC | Self::DebitC | Self::CreditC => Class::C,
        }
    }

    fn is_note(self) -> bool {
        !matches!(self, Self::InvoiceA | Self::InvoiceB | Self::InvoiceC)
    }
}

/// Recipient VAT status from the WSFEv1 v4.8 class table.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(i32)]
pub enum VatStatus {
    /// IVA Responsable Inscripto.
    Registered = 1,
    /// IVA Sujeto Exento.
    Exempt = 4,
    /// Consumidor Final.
    Consumer = 5,
    /// Responsable Monotributo.
    Monotributo = 6,
    /// Sujeto No Categorizado.
    Uncategorized = 7,
    /// Proveedor del Exterior.
    ForeignSupplier = 8,
    /// Cliente del Exterior.
    ForeignCustomer = 9,
    /// IVA Liberado under Law 19,640.
    Released = 10,
    /// Monotributista Social.
    SocialMonotributo = 13,
    /// IVA No Alcanzado.
    OutsideScope = 15,
    /// Monotributo Trabajador Independiente Promovido.
    PromotedWorker = 16,
}

/// An identified recipient. Anonymous sales require separate eligibility checks
/// and are outside the scope of this workflow.
#[derive(Clone, Copy)]
pub enum Recipient<'a> {
    /// A recipient identified by CUIT and VAT status.
    Taxpayer(&'a Cuit, VatStatus),
    /// An identified final consumer using the SDK's DNI, CUIT, CUIL or CDI checks.
    Consumer(&'a Buyer),
}

/// Service coverage and payment dates in `YYYYMMDD` format.
#[derive(Clone, Copy)]
pub struct ServicePeriod<'a> {
    /// First service date, inclusive.
    pub start: &'a str,
    /// Last service date, inclusive.
    pub end: &'a str,
    /// Due date, on or after the invoice date.
    pub payment_due: &'a str,
}

/// Goods omit service dates. Both other concepts require all three dates.
#[derive(Clone, Copy)]
pub enum Concept<'a> {
    /// Productos, concept 1.
    Goods,
    /// Servicios, concept 2.
    Services(ServicePeriod<'a>),
    /// Productos y servicios, concept 3.
    Mixed(ServicePeriod<'a>),
}

/// Invoice currency and settlement instructions.
#[derive(Clone, Copy)]
pub enum Currency<'a> {
    /// Argentine pesos with exchange rate 1.
    Pesos,
    /// Foreign invoice settled in another currency. Supply a positive ARS
    /// quote of up to four integer and six fractional digits.
    Foreign {
        /// Three-character ARCA currency code, such as `DOL`.
        code: &'a str,
        /// Exact decimal exchange rate using a point.
        rate: &'a str,
    },
    /// Invoice settled in the same foreign currency. Send `CanMisMonExt=S`
    /// and leave the official quote to ARCA under rule 10038.
    SameForeignCurrency(&'a str),
}

impl<'a> Currency<'a> {
    /// ARCA currency code, including `PES` for Argentine pesos.
    #[must_use]
    pub fn code(self) -> &'a str {
        match self {
            Self::Pesos => "PES",
            Self::Foreign { code, .. } | Self::SameForeignCurrency(code) => code,
        }
    }
}

/// An existing voucher referenced by a credit or debit note.
#[derive(Clone, Copy)]
pub struct Reference<'a> {
    /// Original issuer. Must match the note issuer in this workflow.
    pub issuer: &'a Cuit,
    /// Original invoice or note in the same class.
    pub voucher: Voucher,
    /// Original point of sale.
    pub point_of_sale: u32,
    /// Original voucher number.
    pub number: u32,
    /// Original date in `YYYYMMDD` format.
    pub issue_date: &'a str,
    /// Original currency code. Local check only, omitted on the wire.
    pub currency: &'a str,
}

/// Choose exactly one way to associate a credit or debit note.
#[derive(Clone, Copy)]
pub enum Associated<'a> {
    /// One or more previously issued vouchers.
    Vouchers(&'a [Reference<'a>]),
    /// Inclusive reference period in `YYYYMMDD` format.
    Period {
        /// First associated date.
        start: &'a str,
        /// Last associated date.
        end: &'a str,
    },
}

/// Borrowed business inputs. Numbering is deliberately separate from validation.
#[derive(Clone, Copy)]
pub struct Draft<'a> {
    /// CUIT expected for the client submitting the eventual request.
    pub issuer: &'a Cuit,
    /// Identified customer and VAT status.
    pub recipient: Recipient<'a>,
    /// Invoice or note code.
    pub voucher: Voucher,
    /// Point of sale, from 1 to 99,998.
    pub point_of_sale: u32,
    /// Issue date in `YYYYMMDD` format.
    pub issue_date: &'a str,
    /// Nature of the supply and applicable service dates.
    pub concept: Concept<'a>,
    /// Currency applying to all lines, discounts and additional taxes.
    pub currency: Currency<'a>,
    /// Pre-tax amounts to aggregate. WSFE sends totals only.
    pub lines: &'a [Line],
    /// Additional percentage taxes and perceptions.
    pub taxes: &'a [Tax<'a>],
    /// Required for a note. Omit for ordinary invoices.
    pub associated: Option<Associated<'a>>,
}

/// Validated snapshot with exact, immutable totals. This does not establish
/// approval, assign an invoice number or reserve it at ARCA.
pub struct Validated<'a> {
    draft: Draft<'a>,
    date: Date,
    buyer: Buyer,
    status: VatStatus,
    quote: Option<Decimal>,
    quote_cutoff: Option<Date>,
    totals: Totals,
    buyers: Option<fe::ArrayOfComprador>,
    options: Option<extras::OptionalGroup>,
    activities: Option<fe::ArrayOfActividad>,
}

impl<'a> Draft<'a> {
    /// Validate business inputs and compute totals before allocating a number.
    ///
    /// # Errors
    /// Returns [`Error`] for an incompatible customer, class, line treatment,
    /// quote, period, reference or date, or a monetary calculation outside WSFE limits.
    pub fn validate(self) -> Result<Validated<'a>, Error> {
        validation::validate(self)
    }
}

impl Validated<'_> {
    /// Exact amounts and VAT breakdown that will be sent to WSFE.
    #[must_use]
    pub fn totals(&self) -> &Totals {
        &self.totals
    }

    /// Prepare one `FECAESolicitar` request for a caller-reserved number.
    /// Supply the local submission date in Argentina as `YYYYMMDD`.
    /// This method never sends the request or retries a submission.
    ///
    /// # Errors
    /// Rejects invalid numbers, self references and dates outside the issue
    /// window. The caller checks the last authorized date and number.
    pub fn request(&self, number: u32, submission_date: &str) -> Result<fe::FeCaeSolicitar, Error> {
        request::build(self, number, submission_date)
    }
}

macro_rules! redacted {
    ($($ty:ty),+) => {$(
        impl fmt::Debug for $ty {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(concat!(stringify!($ty), "([redacted])"))
            }
        }
    )+};
}

redacted!(
    BuyerShare<'_>,
    Landlord<'_>,
    SuretyPoint<'_>,
    SuretyPolicy<'_>,
    OptionalField<'_>,
    Amount,
    Line,
    Tax<'_>,
    VatSubtotal,
    Totals,
    Recipient<'_>,
    ServicePeriod<'_>,
    Concept<'_>,
    Currency<'_>,
    Reference<'_>,
    Associated<'_>,
    Draft<'_>,
    Validated<'_>
);
