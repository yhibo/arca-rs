//! Build and read the verification URL encoded in an ARCA invoice QR.
//!
//! Use the original monetary values and the authorization supplied by ARCA.
//! This library checks the [version 1 format](https://www.arca.gob.ar/fe/qr/documentos/QRespecificaciones.pdf)
//! offline. A well-formed QR alone cannot prove that an invoice was authorized.
//!
//! ```
//! use arca_rs_documents::{Authorization, Document, DocumentData, Recipient};
//!
//! # fn main() -> Result<(), arca_rs_documents::Error> {
//! // Public example from the ARCA specification.
//! let document = Document::new(DocumentData {
//!     issue_date: "2020-10-13",
//!     issuer_cuit: "30000000007",
//!     point_of_sale: 10,
//!     voucher_type: 1,
//!     voucher_number: 94,
//!     amount: "12100.00",
//!     currency: "DOL",
//!     exchange_rate: "65",
//!     recipient: Some(Recipient { document_type: 80, document_number: 20_000_000_001 }),
//!     authorization: Authorization::Cae("70417054367476"),
//! })?;
//! let url = document.qr_url();
//! assert_eq!(Document::from_qr_url(&url)?, document);
//! # Ok(()) }
//! ```
//!
//! `Debug` and errors redact invoice details. Treat the URL, JSON, printed QR,
//! and individual fields as sensitive. Anyone can decode Base64.

use std::fmt;

mod qr;
mod validate;

/// Fields that a printer or QR encoder needs from a single authorized invoice.
///
/// Pass this borrowed view to [`Document::new`] to validate and own the data.
/// Use [`Document::data`] to read the canonical values for printing.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct DocumentData<'a> {
    /// Calendar date in `YYYY-MM-DD` or WSFE `YYYYMMDD` format.
    pub issue_date: &'a str,
    /// Issuer's eleven-digit CUIT with check digit, without punctuation.
    pub issuer_cuit: &'a str,
    /// Point of sale, 1 to 99,999 in the QR format.
    pub point_of_sale: u32,
    /// ARCA voucher code, 1 to 999.
    pub voucher_type: u16,
    /// Sequential invoice number, 1 to 99,999,999.
    pub voucher_number: u32,
    /// Total in the original currency. Use up to 13 integer and 2 fractional
    /// digits, with a decimal point and no sign or grouping separators.
    pub amount: &'a str,
    /// Three-character ARCA currency code such as `PES` or `DOL`.
    pub currency: &'a str,
    /// Positive ARS rate, up to 13 integer and 6 fractional digits. Use
    /// `"1"` for `PES`. The same decimal syntax applies as for `amount`.
    pub exchange_rate: &'a str,
    /// Both recipient fields together, or `None` when they do not apply.
    pub recipient: Option<Recipient>,
    /// Authorization associated with this specific voucher.
    pub authorization: Authorization<'a>,
}

/// Recipient identification, with enough precision for the full QR v1 range.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Recipient {
    /// Up to two digits from ARCA's document type table.
    pub document_type: u16,
    /// Up to 20 digits. Use zero only for the unidentified type 99.
    pub document_number: u128,
}

/// A fourteen-digit authorization, including any leading zeros.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Authorization<'a> {
    /// Electronic authorization code (CAE).
    Cae(&'a str),
    /// Advance electronic authorization code (CAEA).
    Caea(&'a str),
}

impl<'a> Authorization<'a> {
    /// Unmasked digits for printing. Treat this value as sensitive.
    #[must_use]
    pub fn code(self) -> &'a str {
        match self {
            Self::Cae(code) | Self::Caea(code) => code,
        }
    }

    /// ARCA's `tipoCodAut` value, `E` for CAE or `A` for CAEA.
    #[must_use]
    pub fn kind(self) -> &'static str {
        match self {
            Self::Cae(_) => "E",
            Self::Caea(_) => "A",
        }
    }
}

/// Validated invoice fields for printing and verification QR generation.
///
/// The fields are immutable. If you need to correct an input, pass a copy
/// of [`Self::data`] with the desired changes through [`Self::new`] again.
#[derive(Clone, PartialEq, Eq)]
pub struct Document {
    issue_date: Box<str>,
    issuer_cuit: Box<str>,
    point_of_sale: u32,
    voucher_type: u16,
    voucher_number: u32,
    amount: Box<str>,
    currency: Box<str>,
    exchange_rate: Box<str>,
    recipient: Option<Recipient>,
    authorization: OwnedAuthorization,
}

#[derive(Clone, PartialEq, Eq)]
enum OwnedAuthorization {
    Cae(Box<str>),
    Caea(Box<str>),
}

impl Document {
    /// Check and retain the fields from a confirmed authorization.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Invalid`] with the QR field name for invalid dates,
    /// check digits, ranges, precision, currency or authorization syntax.
    /// The issuing service determines which catalog codes are available
    /// and whether they are appropriate for a given transaction.
    pub fn new(data: DocumentData<'_>) -> Result<Self, Error> {
        validate::document(data)
    }

    /// Return a borrowed view of the invoice. The date uses `YYYY-MM-DD`,
    /// the total has two decimal places, and the rate omits insignificant
    /// fractional zeros. Authorization codes retain all fourteen digits.
    #[must_use]
    pub fn data(&self) -> DocumentData<'_> {
        DocumentData {
            issue_date: &self.issue_date,
            issuer_cuit: &self.issuer_cuit,
            point_of_sale: self.point_of_sale,
            voucher_type: self.voucher_type,
            voucher_number: self.voucher_number,
            amount: &self.amount,
            currency: &self.currency,
            exchange_rate: &self.exchange_rate,
            recipient: self.recipient,
            authorization: match &self.authorization {
                OwnedAuthorization::Cae(code) => Authorization::Cae(code),
                OwnedAuthorization::Caea(code) => Authorization::Caea(code),
            },
        }
    }
}

macro_rules! redacted {
    ($name:ty) => {
        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(concat!(stringify!($name), "([redacted])"))
            }
        }
    };
}

redacted!(Document);
redacted!(DocumentData<'_>);
redacted!(Recipient);
redacted!(Authorization<'_>);

/// A validation or decoding problem. Errors never include invoice data.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// Name of the invalid field in the ARCA QR schema.
    #[error("invalid invoice QR field {0}")]
    Invalid(&'static str),
    /// Unrecognized HTTPS origin, path or query parameter.
    #[error("expected an ARCA invoice verification URL")]
    Url,
    /// Input exceeds the decoder's size limit.
    #[error("invoice QR payload too large")]
    TooLarge,
    /// Invalid standard Base64 or padding.
    #[error("invalid Base64 in invoice QR")]
    Base64,
    /// Invalid JSON or fields that disagree with the QR schema.
    #[error("invalid invoice QR JSON structure")]
    Json,
    /// Unsupported value of the `ver` field.
    #[error("unsupported invoice QR version")]
    Version,
}
