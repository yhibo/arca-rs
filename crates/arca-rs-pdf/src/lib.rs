//! Local PDF receipts from [ARCA document data](arca_rs_documents::Document).
//!
//! This renderer never contacts ARCA. Its input must come from a confirmed
//! authorization or a trusted archive. A QR payload cannot prove approval.
//! Supply the additional issuer, item and tax disclosures required by your
//! regime. This layout does not determine legal completeness.
//!
//! ```
//! use arca_rs_pdf::{Paper, Print};
//! # fn main() -> Result<(), arca_rs_pdf::Error> {
//! let bytes = Print::draft("Tienda de prueba")
//!     .lines(&["Prueba de impresión", "2 unidades"])
//!     .render(Paper::Roll80)?;
//! assert!(bytes.starts_with(b"%PDF-"));
//! # Ok(()) }
//! ```

use std::{fmt, io};

use arca_rs_documents::Document;

pub mod invoice;
mod layout;
mod render;
mod template;
pub use template::{Account, Adjustment, ArchivedPdf, Association, Details, Form, Legend};

/// Physical media. Thermal media reserve space for the printer's margins.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Paper {
    /// ISO A4, portrait.
    #[default]
    A4,
    /// 58 mm receipt roll, 48 mm printable area.
    Roll58,
    /// 80 mm receipt roll, 72 mm printable area.
    Roll80,
}

/// Copies share one document and QR image, with individual page labels.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Copies {
    /// One original.
    #[default]
    Original,
    /// Original and duplicate.
    Duplicate,
    /// Original, duplicate and triplicate.
    Triplicate,
}

/// A signed adjustment or extended item price in hundredths of the document currency.
/// Print quantity, unit price and any required tax treatment in the description.
#[derive(Clone, Copy)]
pub struct Item<'a> {
    /// A non-empty item description.
    pub description: &'a str,
    /// Amount included in the total. Discounts are negative.
    pub hundredths: i64,
}

impl fmt::Debug for Item<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Item([redacted])")
    }
}

/// A raw grayscale logo. Each pixel is one byte from black (0) to white (255).
/// The dimensions must be nonzero and no larger than 1024 pixels per axis.
#[derive(Clone, Copy)]
pub struct Logo<'a> {
    /// Width in pixels.
    pub width: u16,
    /// Height in pixels.
    pub height: u16,
    /// Rows in top-to-bottom order, without padding.
    pub pixels: &'a [u8],
}

/// A bounded, deterministic print job. Debug output always redacts the input.
#[derive(Clone)]
#[must_use]
pub struct Print<'a> {
    document: Option<&'a Document>,
    details: Option<Details<'a>>,
    issuer: &'a str,
    lines: &'a [&'a str],
    emphasis: &'a [usize],
    items: &'a [Item<'a>],
    footer: &'a str,
    copies: Copies,
    logo: Option<Logo<'a>>,
    margin_mm: Option<u8>,
}

impl fmt::Debug for Print<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Print([redacted])")
    }
}

impl<'a> Print<'a> {
    /// Create a test print. Drafts have a visible warning on every page,
    /// a single copy and no authorization fields or QR.
    pub fn draft(issuer: &'a str) -> Self {
        Self {
            document: None,
            details: None,
            issuer,
            lines: &[],
            emphasis: &[],
            items: &[],
            footer: "",
            copies: Copies::Original,
            logo: None,
            margin_mm: None,
        }
    }

    /// Print data that the caller has already reconciled. No network access occurs.
    pub fn new(document: &'a Document, issuer: &'a str) -> Self {
        Self {
            document: Some(document),
            ..Self::draft(issuer)
        }
    }

    /// Bind commercial details to an already approved or reconciled document.
    /// This requires signed item totals, named parties and a compatible form.
    /// Validation runs on the final job, before writing any bytes.
    pub fn from_approval(document: &'a Document, details: Details<'a>) -> Self {
        Self {
            details: Some(details),
            items: details.items,
            ..Self::new(document, details.issuer)
        }
    }

    /// Set a symmetric print margin in whole millimeters. Safe ranges are
    /// 12–20 on A4, 5–8 on 58 mm and 4–14 on 80 mm rolls. The renderer
    /// checks the range against the selected paper and reflows the text.
    pub fn margin_mm(mut self, millimeters: u8) -> Self {
        self.margin_mm = Some(millimeters);
        self
    }

    /// Set additional disclosures, address, receiver and tax information.
    /// Each line is wrapped independently. Use printable Latin-1, without control codes.
    pub fn lines(mut self, lines: &'a [&'a str]) -> Self {
        self.lines = lines;
        self
    }

    /// Highlight selected [custom lines](Self::lines) as section headings on A4.
    ///
    /// Indexes start at zero and refer to the original lines before wrapping.
    /// Repeated indexes have no extra effect. Rendering rejects indexes outside
    /// the final set of lines. Valid selections leave thermal output unchanged.
    pub fn emphasize_lines(mut self, indexes: &'a [usize]) -> Self {
        self.emphasis = indexes;
        self
    }

    /// Set priced items. If present on a confirmed document, their signed sum
    /// must agree exactly with the QR amount. Monetary math uses integers.
    pub fn items(mut self, items: &'a [Item<'a>]) -> Self {
        self.items = items;
        self
    }

    /// Set a final message, wrapped onto as many lines as needed.
    pub fn footer(mut self, footer: &'a str) -> Self {
        self.footer = footer;
        self
    }

    /// Request labelled copies of a confirmed document. Drafts always print once.
    pub fn copies(mut self, copies: Copies) -> Self {
        self.copies = copies;
        self
    }

    /// Include a local grayscale logo on the first page of each copy.
    pub fn logo(mut self, logo: Logo<'a>) -> Self {
        self.logo = Some(logo);
        self
    }

    /// Produce a complete PDF with no filesystem access.
    ///
    /// # Errors
    /// Returns an error on unsupported text, excessive input, invalid images,
    /// mismatched totals or an unencodable QR.
    pub fn render(&self, paper: Paper) -> Result<Vec<u8>, Error> {
        render::render(self, paper)
    }

    /// Render before handing bytes to a writer, so layout errors leave it untouched.
    /// This buffers the complete file. The caller handles flushing and partial I/O.
    ///
    /// # Errors
    /// Returns a rendering error or a redacted write failure.
    pub fn write_to(&self, paper: Paper, mut writer: impl io::Write) -> Result<(), Error> {
        writer
            .write_all(&self.render(paper)?)
            .map_err(|e| Error::Write(e.kind()))
    }
}

/// Input and output errors never include document contents.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// Missing issuer or item description, control byte or unsupported character.
    #[error("expected printable Latin-1 text")]
    Text,
    /// Exceeds a size limit documented in the package README.
    #[error("print job exceeds size limits")]
    Limit,
    /// Invalid logo dimensions or pixel count.
    #[error("invalid grayscale image")]
    Logo,
    /// Priced items do not add up to the authorized amount.
    #[error("item sum differs from document total")]
    Total,
    /// The selected margin is outside the supported printable area.
    #[error("unsupported margin for this paper")]
    Margin,
    /// The document and the supplied commercial details cannot be reconciled.
    #[error("missing or incompatible print field: {0}")]
    Field(&'static str),
    /// The archive is incomplete or belongs to a different document.
    #[error("unmatched archived document")]
    Archive,
    /// Unable to produce a QR code for the given input.
    #[error("cannot encode the document QR")]
    Qr,
    /// Destination I/O failure.
    #[error("PDF output failed ({0})")]
    Write(io::ErrorKind),
}
