//! Local rendering profiles and protected archive handoff.
use crate::{Error, Item};
use arca_rs_documents::{Document, DocumentData};
use std::{collections::BTreeSet, fmt, io};

const CLASS_A_TRANSITION: &str = "2025-12-01"; // RG 5762, article 32.
const CUIT: u16 = 80;
const FIELD_LIMIT: usize = 4096;
const PERIOD_BOUNDARY: &str = "2006-01-01"; // WSFE 10206, exclusive.
const MAX_ORIGINALS: usize = crate::layout::MAX_LINES / 2; // Key and date per original.

/// Payment information independently verified for a MiPyME credit invoice.
#[derive(Clone, Copy)]
pub enum Account<'a> {
    /// Registered CBU. Preserve all 22 digits, including leading zeros.
    Cbu(&'a str),
    /// Bank alias supplied by the issuer.
    Alias(&'a str),
}

/// Class A authorization variant. The host checks the current issuer profile.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Legend {
    /// No additional class A wording. Also used on B and C.
    Ordinary,
    /// A with payment to a declared account.
    DeclaredAccount,
    /// A subject to withholding from December 2025.
    Withholding,
}

/// Meaning of the original MiPyME optional field 22, verified by the issuer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Adjustment {
    /// N, ordinary debit or credit.
    Ordinary,
    /// S, full credit against a buyer-rejected invoice in this workflow.
    FullAnnulment,
}

/// Link from a domestic WSFE note to previous operations. Use the exact
/// association approved by ARCA. A period and a list are mutually exclusive.
#[derive(Clone, Copy)]
pub enum Association<'a> {
    /// Nonempty, ordered list of previously confirmed electronic vouchers.
    Originals(&'a [Document]),
    /// Inclusive dates from PeriodoAsoc, in YYYYMMDD or YYYY-MM-DD format.
    /// This is distinct from the invoiced service period.
    Period {
        /// First day, strictly after 2006-01-01.
        start: &'a str,
        /// Last day, no later than the note's issue date.
        end: &'a str,
    },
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
    /// Receipt 004, 009, 015 or 054 with authorized class A wording.
    Receipt {
        /// Original class wording. Only A permits a special legend.
        legend: Legend,
    },
    /// Sales account 060/061 or settlement 063/064. The host provides
    /// sector-specific data and determines the applicable disclosure rules.
    Settlement {
        /// Only ordinary and declared-account A or ordinary B are supported.
        legend: Legend,
        /// Reference identifying the underlying operation.
        reference: &'a str,
    },
    /// WSFE A, B or C debit or credit note with an explicit list or period.
    /// Use separate profiles for export, tourism and MiPyME.
    DomesticNote {
        /// Authorized legend. B and C require the ordinary profile.
        legend: Legend,
        /// Exact references or inclusive dates from the approved note.
        association: Association<'a>,
    },
    /// Current A note (002/003 or 052/053) against an approved original.
    ClassANote {
        /// Verified original in the same class and regime.
        original: &'a Document,
        /// Current authorized class wording.
        legend: Legend,
    },
    /// E note with the original commercial references.
    ExportNote {
        /// Verified original E invoice.
        original: &'a Document,
        /// Destination from the original sale.
        destination: &'a str,
        /// Verified foreign customer identifier.
        customer_id: &'a str,
    },
    /// T note against one T invoice with the verified tourist identity.
    TourismNote {
        /// Verified original T invoice.
        original: &'a Document,
        /// Country of residence from the original sale.
        residence: &'a str,
        /// Travel document of the same tourist.
        travel_document: &'a str,
        /// Index of the negative refund row. Omit for excess-only adjustments.
        refund_index: Option<usize>,
    },
    /// MiPyME adjustment to a single credit invoice. The calling application
    /// verifies the buyer response, remaining balance and original optional 22.
    CreditInvoiceNote {
        /// Original confirmed MiPyME invoice.
        original: &'a Document,
        /// Disposition on the approved note.
        adjustment: Adjustment,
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

fn normalized_date(doc: &Document, day: &str, field: &'static str) -> Result<Document, Error> {
    // Reuse the portable document crate's calendar checks and ISO normalization.
    Document::new(DocumentData {
        issue_date: day,
        ..doc.data()
    })
    .map_err(|_| Error::Field(field))
}

fn date_on_or_after(doc: &Document, day: &str, field: &'static str) -> Result<(), Error> {
    if normalized_date(doc, day, field)?.data().issue_date < doc.data().issue_date {
        return Err(Error::Field(field));
    }
    Ok(())
}

fn check_original(doc: &Document, original: &Document) -> Result<(), Error> {
    let d = doc.data();
    let source = original.data();
    if d.issuer_cuit != source.issuer_cuit
        || d.recipient != source.recipient
        || d.currency != source.currency
        || d.issue_date < source.issue_date
        || (d.voucher_type, d.point_of_sale, d.voucher_number)
            == (
                source.voucher_type,
                source.point_of_sale,
                source.voucher_number,
            )
    {
        return Err(Error::Field("original"));
    }
    Ok(())
}

fn domestic_title(doc: &Document, legend: Legend) -> Result<&'static str, Error> {
    let d = doc.data();
    if legend != Legend::Ordinary && d.issue_date < CLASS_A_TRANSITION {
        return Err(Error::Field("form"));
    }
    match (d.voucher_type, legend) {
        (2, Legend::Ordinary) => Ok("NOTA DE DÉBITO A"),
        (3, Legend::Ordinary) => Ok("NOTA DE CRÉDITO A"),
        (7, Legend::Ordinary) => Ok("NOTA DE DÉBITO B"),
        (8, Legend::Ordinary) => Ok("NOTA DE CRÉDITO B"),
        (12, Legend::Ordinary) => Ok("NOTA DE DÉBITO C"),
        (13, Legend::Ordinary) => Ok("NOTA DE CRÉDITO C"),
        (2, Legend::DeclaredAccount) => Ok("NOTA DE DÉBITO A - PAGO EN CBU INFORMADA"),
        (3, Legend::DeclaredAccount) => Ok("NOTA DE CRÉDITO A - PAGO EN CBU INFORMADA"),
        (52, Legend::Withholding) => Ok("NOTA DE DÉBITO A - OPERACIÓN SUJETA A RETENCIÓN"),
        (53, Legend::Withholding) => Ok("NOTA DE CRÉDITO A - OPERACIÓN SUJETA A RETENCIÓN"),
        _ => Err(Error::Field("form")),
    }
}

// WSFEv1 10040, restricted to the electronic originals this profile supports.
fn domestic_original(doc: &Document, legend: Legend, original: &Document) -> Result<(), Error> {
    check_original(doc, original)?;
    let source = original.data();
    if (legend != Legend::Ordinary && source.issue_date < CLASS_A_TRANSITION)
        || !matches!(
            (doc.data().voucher_type, source.voucher_type),
            (2 | 3, 1..=4 | 60 | 63)
                | (7 | 8, 6..=9 | 61 | 64)
                | (12 | 13, 11..=13 | 15)
                | (52 | 53, 51..=54)
        )
    {
        return Err(Error::Field("original type"));
    }
    Ok(())
}

fn note_title(doc: &Document, original: &Document) -> Result<&'static str, Error> {
    if matches!(doc.data().voucher_type, 2 | 3 | 7 | 8 | 12 | 13) {
        domestic_original(doc, Legend::Ordinary, original)?;
        return domestic_title(doc, Legend::Ordinary);
    }
    check_original(doc, original)?;
    let d = doc.data();
    let source = original.data();
    if matches!(d.voucher_type, 202 | 203 | 207 | 208 | 212 | 213)
        && d.recipient.is_none_or(|r| r.document_type != CUIT)
    {
        return Err(Error::Field("recipient CUIT"));
    }
    match (d.voucher_type, source.voucher_type) {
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

// BCRA Communication A 8303, section 1.1. The two blocks are independent.
fn valid_cbu(value: &str) -> bool {
    const BANK: usize = 8;
    const ACCOUNT: usize = 14;
    const RIGHT_WEIGHTS: [u16; 4] = [3, 1, 7, 9];
    let digits = value.as_bytes();
    if digits.len() != BANK + ACCOUNT
        || !digits.iter().all(u8::is_ascii_digit)
        || digits.iter().all(|b| *b == b'0')
    {
        return false;
    }
    let (bank, account) = digits.split_at(BANK);
    [bank, account].into_iter().all(|block| {
        let weights = std::iter::once(1).chain(RIGHT_WEIGHTS.into_iter().cycle());
        block
            .iter()
            .rev()
            .zip(weights)
            .map(|(d, w)| u16::from(*d - b'0') * w)
            .sum::<u16>()
            .is_multiple_of(10)
    })
}

fn check_refund(items: &[Item<'_>], index: usize) -> Result<(), Error> {
    if items.get(index).is_none_or(|row| row.hundredths >= 0) {
        return Err(Error::Field("VAT refund"));
    }
    Ok(())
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
                check_refund(items, refund_index)?;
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
                    Account::Alias(value)
                        if (6..=20).contains(&value.len())
                            && value
                                .bytes()
                                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-'))
                            && value.bytes().any(|b| b.is_ascii_alphanumeric()) => {}
                    Account::Alias(_) => return Err(Error::Field("alias")),
                    Account::Cbu(value) if valid_cbu(value) => {}
                    Account::Cbu(_) => return Err(Error::Field("CBU")),
                }
                Ok(match d.voucher_type {
                    201 => "FACTURA DE CRÉDITO ELECTRÓNICA MiPyME A",
                    206 => "FACTURA DE CRÉDITO ELECTRÓNICA MiPyME B",
                    _ => "FACTURA DE CRÉDITO ELECTRÓNICA MiPyME C",
                })
            }
            (Form::Receipt { legend }, kind) if current => match (kind, legend) {
                (4, Legend::Ordinary) => Ok("RECIBO A"),
                (4, Legend::DeclaredAccount) => Ok("RECIBO A - PAGO EN CBU INFORMADA"),
                (54, Legend::Withholding) => Ok("RECIBO A - OPERACIÓN SUJETA A RETENCIÓN"),
                (9, Legend::Ordinary) => Ok("RECIBO B"),
                (15, Legend::Ordinary) => Ok("RECIBO C"),
                _ => Err(Error::Field("form")),
            },
            (Form::Settlement { legend, reference }, kind) if current => {
                required(reference, "reference")?;
                match (kind, legend) {
                    (60, Legend::Ordinary) => Ok("CUENTA DE VENTA Y LÍQUIDO PRODUCTO A"),
                    (60, Legend::DeclaredAccount) => {
                        Ok("CUENTA DE VENTA Y LÍQUIDO PRODUCTO A - PAGO EN CBU INFORMADA")
                    }
                    (61, Legend::Ordinary) => Ok("CUENTA DE VENTA Y LÍQUIDO PRODUCTO B"),
                    (63, Legend::Ordinary) => Ok("LIQUIDACIÓN A"),
                    (63, Legend::DeclaredAccount) => Ok("LIQUIDACIÓN A - PAGO EN CBU INFORMADA"),
                    (64, Legend::Ordinary) => Ok("LIQUIDACIÓN B"),
                    _ => Err(Error::Field("form")),
                }
            }
            (Form::DomesticNote { legend, .. }, _) => domestic_title(doc, legend),
            (Form::ClassANote { legend, original }, 2 | 3 | 52 | 53)
                if current && original.data().issue_date >= CLASS_A_TRANSITION =>
            {
                domestic_original(doc, legend, original)?;
                domestic_title(doc, legend)
            }
            (
                Form::ExportNote {
                    original,
                    destination,
                    customer_id,
                },
                20 | 21,
            ) => {
                required(destination, "destination")?;
                required(customer_id, "customer ID")?;
                note_title(doc, original)
            }
            (
                Form::TourismNote {
                    original,
                    residence,
                    travel_document,
                    refund_index,
                },
                196 | 197,
            ) => {
                check_original(doc, original)?;
                if original.data().voucher_type != 195 {
                    return Err(Error::Field("original type"));
                }
                required(residence, "residence")?;
                required(travel_document, "travel document")?;
                if let Some(index) = refund_index {
                    check_refund(items, index)?;
                }
                Ok(if d.voucher_type == 196 {
                    "NOTA DE DÉBITO T"
                } else {
                    "NOTA DE CRÉDITO T"
                })
            }
            (
                Form::CreditInvoiceNote {
                    original,
                    adjustment,
                },
                202 | 203 | 207 | 208 | 212 | 213,
            ) => {
                let title = note_title(doc, original)?;
                if adjustment == Adjustment::FullAnnulment
                    && (!matches!(d.voucher_type, 203 | 208 | 213)
                        || d.amount != original.data().amount)
                {
                    return Err(Error::Field("full annulment"));
                }
                Ok(title)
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
            Form::ExportNote {
                destination,
                customer_id,
                ..
            }
            | Form::Export {
                destination,
                customer_id,
            } => {
                line(&format!("Destino {destination}"))?;
                line(&format!("ID del cliente {customer_id}"))?;
            }
            Form::TourismNote {
                residence,
                travel_document,
                ..
            }
            | Form::Tourism {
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
            Form::CreditInvoiceNote { adjustment, .. } => line(match adjustment {
                Adjustment::Ordinary => "MiPyME - Ajuste ordinario",
                Adjustment::FullAnnulment => "MiPyME - Anulación total",
            })?,
            Form::Settlement { reference, .. } => line(&format!("Referencia {reference}"))?,
            _ => {}
        }
        Ok(())
    }

    /// Keep each reference and its date on the same page.
    pub(super) fn associations(
        self,
        doc: &Document,
        mut group: impl FnMut(&[&str]) -> Result<(), Error>,
    ) -> Result<(), Error> {
        let originals = match self.form {
            Form::Note { original }
            | Form::CreditInvoiceNote { original, .. }
            | Form::ClassANote { original, .. }
            | Form::ExportNote { original, .. }
            | Form::TourismNote { original, .. } => std::slice::from_ref(original),
            Form::DomesticNote {
                association: Association::Period { start, end },
                ..
            } => {
                let first = normalized_date(doc, start, "period start")?;
                let last = normalized_date(doc, end, "period end")?;
                let first = first.data().issue_date;
                let last = last.data().issue_date;
                if first <= PERIOD_BOUNDARY || first > last || last > doc.data().issue_date {
                    return Err(Error::Field("period"));
                }
                return group(&[
                    "Período asociado",
                    &format!("Desde {first}"),
                    &format!("Hasta {last}"),
                ]);
            }
            Form::DomesticNote {
                association: Association::Originals(values),
                legend,
            } => {
                if values.is_empty() {
                    return Err(Error::Field("originals"));
                }
                if values.len() > MAX_ORIGINALS {
                    return Err(Error::Limit);
                }
                let mut seen = BTreeSet::new();
                for original in values {
                    domestic_original(doc, legend, original)?;
                    let source = original.data();
                    if !seen.insert((
                        source.voucher_type,
                        source.point_of_sale,
                        source.voucher_number,
                    )) {
                        return Err(Error::Field("duplicate original"));
                    }
                }
                values
            }
            _ => return Ok(()),
        };
        for original in originals {
            let source = original.data();
            group(&[
                &format!(
                    "Asociado {:03} {:05}-{:08}",
                    source.voucher_type, source.point_of_sale, source.voucher_number
                ),
                &format!("Fecha original {}", source.issue_date),
            ])?;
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
redacted!(Account, Association, Form, Details, ArchivedPdf);
