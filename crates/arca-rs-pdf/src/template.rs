//! Local rendering profiles and protected archive handoff.
use crate::{Error, Item};
use arca_rs_documents::{Document, DocumentData};
use std::{fmt, io};

const CLASS_A_TRANSITION: &str = "2025-12-01"; // RG 5762, article 32.
const CUIT: u16 = 80;
const CBU_DIGITS: usize = 22;
const FIELD_LIMIT: usize = 4096;

/// Payment information independently verified for a MiPyME credit invoice.
#[derive(Clone, Copy)]
pub enum Account<'a> {
    /// Registered CBU. Preserve all 22 digits, including leading zeros.
    Cbu(&'a str),
    /// Bank alias supplied by the issuer.
    Alias(&'a str),
}

/// Display profile selected by the caller using the original authorization.
/// The profile supplies headings and a subset of commercial disclosures.
#[derive(Clone, Copy)]
#[non_exhaustive]
pub enum Form<'a> {
    /// Ordinary domestic invoice A, B or C (1, 6, 11).
    Domestic,
    /// Current A invoice with payment to the declared account (1).
    DeclaredAccount,
    /// Current A invoice with withholding (51).
    Withholding,
    /// E invoice (19). Supply the destination and original customer reference.
    Export {
        /// Destination as printed on the invoice.
        destination: &'a str,
        /// Foreign customer identifier.
        customer_id: &'a str,
    },
    /// T invoice (195) with a single, separate negative VAT refund item.
    Tourism {
        /// Country of residence from the original sale.
        residence: &'a str,
        /// Travel document as recorded by the provider.
        travel_document: &'a str,
        /// Zero-based index of the refund in the signed item list.
        refund_index: usize,
    },
    /// MiPyME credit invoice (201, 206 or 211). Verify payment instructions
    /// and the exact wording independently before producing a final print.
    CreditInvoice {
        /// Place of issue.
        place: &'a str,
        /// Payment due date in YYYY-MM-DD or YYYYMMDD.
        due: &'a str,
        /// Confirmed bank details.
        account: Account<'a>,
        /// Original amount in words.
        amount_in_words: &'a str,
    },
    /// A single debit or credit note on an A, B, C, E or MiPyME invoice.
    /// Use the actual approved original, including for export.
    Note {
        /// Verified original invoice in the same currency for the same parties.
        original: &'a Document,
    },
}

/// Original commercial information to pair with a confirmed document.
/// Add addresses, tax disclosures and other required wording with `Print::lines`.
#[derive(Clone, Copy)]
pub struct Details<'a> {
    /// Issuer's business name.
    pub issuer: &'a str,
    /// Recipient's name as recorded for the sale.
    pub customer: &'a str,
    /// Expiry of the authorization in YYYY-MM-DD or WSFE YYYYMMDD.
    pub expires: &'a str,
    /// Nonempty signed item list that sums to the authorized total.
    pub items: &'a [Item<'a>],
    /// Profile and its operation-specific data.
    pub form: Form<'a>,
}

fn required(value: &str, field: &'static str) -> Result<(), Error> {
    if value.len() > FIELD_LIMIT {
        return Err(Error::Limit);
    }
    if value.trim().is_empty() {
        return Err(Error::Field(field));
    }
    Ok(())
}

fn date_on_or_after(doc: &Document, day: &str, field: &'static str) -> Result<(), Error> {
    let original = doc.data();
    // Reuse the portable document crate's calendar checks and ISO normalization.
    let normalized = Document::new(DocumentData {
        issue_date: day,
        ..original
    })
    .map_err(|_| Error::Field(field))?;
    if normalized.data().issue_date < original.issue_date {
        return Err(Error::Field(field));
    }
    Ok(())
}

fn note_title(doc: &Document, original: &Document) -> Result<&'static str, Error> {
    let d = doc.data();
    let source = original.data();
    if d.issuer_cuit != source.issuer_cuit
        || d.recipient != source.recipient
        || d.currency != source.currency
        || d.issue_date < source.issue_date
    {
        return Err(Error::Field("original"));
    }
    match (d.voucher_type, source.voucher_type) {
        (2, 1) => Ok("NOTA DE DÉBITO A"),
        (3, 1) => Ok("NOTA DE CRÉDITO A"),
        (7, 6) => Ok("NOTA DE DÉBITO B"),
        (8, 6) => Ok("NOTA DE CRÉDITO B"),
        (12, 11) => Ok("NOTA DE DÉBITO C"),
        (13, 11) => Ok("NOTA DE CRÉDITO C"),
        (20, 19) => Ok("NOTA DE DÉBITO E"),
        (21, 19) => Ok("NOTA DE CRÉDITO E"),
        (202, 201) => Ok("NOTA DE DÉBITO MiPyME A"),
        (203, 201) => Ok("NOTA DE CRÉDITO MiPyME A"),
        (207, 206) => Ok("NOTA DE DÉBITO MiPyME B"),
        (208, 206) => Ok("NOTA DE CRÉDITO MiPyME B"),
        (212, 211) => Ok("NOTA DE DÉBITO MiPyME C"),
        (213, 211) => Ok("NOTA DE CRÉDITO MiPyME C"),
        _ => Err(Error::Field("original type")),
    }
}

impl Details<'_> {
    pub(super) fn title(self, doc: &Document, items: &[Item<'_>]) -> Result<&'static str, Error> {
        required(self.customer, "customer")?;
        date_on_or_after(doc, self.expires, "expiry")?;
        if items.is_empty() {
            return Err(Error::Field("items"));
        }
        let d = doc.data();
        let current = d.issue_date >= CLASS_A_TRANSITION;
        match (self.form, d.voucher_type) {
            (Form::Domestic, 1) => Ok("FACTURA A"),
            (Form::Domestic, 6) => Ok("FACTURA B"),
            (Form::Domestic, 11) => Ok("FACTURA C"),
            (Form::DeclaredAccount, 1) if current => Ok("FACTURA A - PAGO EN CBU INFORMADA"),
            (Form::Withholding, 51) if current => Ok("FACTURA A - OPERACIÓN SUJETA A RETENCIÓN"),
            (
                Form::Export {
                    destination,
                    customer_id,
                },
                19,
            ) => {
                required(destination, "destination")?;
                required(customer_id, "customer ID")?;
                Ok("FACTURA E")
            }
            (
                Form::Tourism {
                    residence,
                    travel_document,
                    refund_index,
                },
                195,
            ) => {
                required(residence, "residence")?;
                required(travel_document, "travel document")?;
                if items
                    .get(refund_index)
                    .is_none_or(|row| row.hundredths >= 0)
                {
                    return Err(Error::Field("VAT refund"));
                }
                Ok("FACTURA T")
            }
            (
                Form::CreditInvoice {
                    place,
                    due,
                    account,
                    amount_in_words,
                },
                201 | 206 | 211,
            ) => {
                required(place, "place")?;
                date_on_or_after(doc, due, "payment due")?;
                required(amount_in_words, "amount in words")?;
                if d.recipient.is_none_or(|r| r.document_type != CUIT) {
                    return Err(Error::Field("recipient CUIT"));
                }
                match account {
                    Account::Alias(value) => required(value, "alias")?,
                    Account::Cbu(value)
                        if value.len() == CBU_DIGITS
                            && value.bytes().all(|b| b.is_ascii_digit())
                            && value.bytes().any(|b| b != b'0') => {}
                    Account::Cbu(_) => return Err(Error::Field("CBU")),
                }
                Ok(match d.voucher_type {
                    201 => "FACTURA DE CRÉDITO ELECTRÓNICA MiPyME A",
                    206 => "FACTURA DE CRÉDITO ELECTRÓNICA MiPyME B",
                    _ => "FACTURA DE CRÉDITO ELECTRÓNICA MiPyME C",
                })
            }
            (Form::Note { original }, _) => note_title(doc, original),
            _ => Err(Error::Field("form")),
        }
    }

    pub(super) fn disclosures(
        self,
        mut line: impl FnMut(&str) -> Result<(), Error>,
    ) -> Result<(), Error> {
        line(&format!("Cliente {}", self.customer))?;
        line(&format!("Vencimiento de autorización {}", self.expires))?;
        match self.form {
            Form::Export {
                destination,
                customer_id,
            } => {
                line(&format!("Destino {destination}"))?;
                line(&format!("ID del cliente {customer_id}"))?;
            }
            Form::Tourism {
                residence,
                travel_document,
                ..
            } => {
                line(&format!("Residencia {residence}"))?;
                line(&format!("Documento de viaje {travel_document}"))?;
            }
            Form::CreditInvoice {
                place,
                due,
                account,
                amount_in_words,
            } => {
                line(&format!("Lugar de emisión {place}"))?;
                line(&format!("Vencimiento de pago {due}"))?;
                match account {
                    Account::Cbu(id) => line(&format!("CBU {id}"))?,
                    Account::Alias(id) => line(&format!("Alias {id}"))?,
                }
                line(&format!("Son {amount_in_words}"))?;
            }
            Form::Note { original } => {
                let source = original.data();
                line(&format!(
                    "Asociado {:03} {:05}-{:08}",
                    source.voucher_type, source.point_of_sale, source.voucher_number
                ))?;
                line(&format!("Fecha original {}", source.issue_date))?;
            }
            Form::Domestic | Form::DeclaredAccount | Form::Withholding => {}
        }
        Ok(())
    }
}

/// A verified archive record, including historical electronic M documents.
/// The host must authenticate the reader and verify file integrity, provenance
/// and the original metadata binding before constructing this view.
#[derive(Clone, Copy)]
pub struct ArchivedPdf<'a> {
    document: &'a Document,
    bytes: &'a [u8],
}

impl<'a> ArchivedPdf<'a> {
    /// Borrow the exact original bytes after the host's verification.
    ///
    /// # Errors
    /// Rejects missing PDF header or final marker. This is a framing check only.
    pub fn from_trusted(document: &'a Document, bytes: &'a [u8]) -> Result<Self, Error> {
        if !bytes.starts_with(b"%PDF-") || !bytes.trim_ascii_end().ends_with(b"%%EOF") {
            return Err(Error::Archive);
        }
        Ok(Self { document, bytes })
    }

    /// Write the stored bytes without generating a QR, layout or authorization.
    ///
    /// # Errors
    /// Rejects different expected document data before writing. A destination
    /// error may leave partial output, which the caller must discard.
    pub fn reprint_to(&self, expected: &Document, mut sink: impl io::Write) -> Result<(), Error> {
        if expected != self.document {
            return Err(Error::Archive);
        }
        sink.write_all(self.bytes)
            .map_err(|e| Error::Write(e.kind()))
    }
}

macro_rules! redacted {
    ($($t:ident),*) => {$(
        impl fmt::Debug for $t<'_> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(concat!(stringify!($t), "([redacted])"))
            }
        }
    )*};
}
redacted!(Account, Form, Details, ArchivedPdf);
