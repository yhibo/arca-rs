//! Construct documents only after matching the invoice and its response.
use super::{CENTAVOS_PER_PESO, FACTURA_C, InvoiceC, PESO_CODE, Receipt, UNIDENTIFIED};
use arca_rs_documents::{Authorization, Document, DocumentData, Error, Recipient};

impl Receipt {
    /// Borrow the printable data associated with this exact approval or reconciliation.
    ///
    /// Available with the `documents` feature. The QR data is sensitive and does
    /// not encode the environment. Keep test receipts separate from real ones.
    /// Save the approval before rendering or delivering any files.
    ///
    /// # Errors
    /// A representation error does not invalidate this approval. Never repeat
    /// an authorization because a QR or PDF could not be produced.
    pub fn document(&self) -> Result<&Document, Error> {
        self.document.as_deref().map_err(|error| *error)
    }
}

impl InvoiceC {
    pub(super) fn document(&self, cae: &str) -> Result<Box<Document>, Error> {
        let issuer = self
            .client
            .represented_cuit()
            .ok_or(Error::Invalid("cuit"))?;
        let cents = self.total.centavos();
        let amount = format!(
            "{}.{:02}",
            cents / CENTAVOS_PER_PESO,
            cents % CENTAVOS_PER_PESO
        );
        let recipient = if self.buyer.document_type == UNIDENTIFIED {
            None
        } else {
            Some(Recipient {
                document_type: self
                    .buyer
                    .document_type
                    .try_into()
                    .map_err(|_| Error::Invalid("tipoDocRec"))?,
                document_number: self
                    .buyer
                    .document_number
                    .try_into()
                    .map_err(|_| Error::Invalid("nroDocRec"))?,
            })
        };
        Document::new(DocumentData {
            issue_date: &self.issued.to_string(),
            issuer_cuit: issuer.as_str(),
            point_of_sale: self
                .point
                .try_into()
                .map_err(|_| Error::Invalid("ptoVta"))?,
            voucher_type: FACTURA_C as u16,
            voucher_number: self
                .number
                .try_into()
                .map_err(|_| Error::Invalid("nroCmp"))?,
            amount: &amount,
            currency: PESO_CODE,
            exchange_rate: "1",
            recipient,
            authorization: Authorization::Cae(cae),
        })
        .map(Box::new)
    }
}
