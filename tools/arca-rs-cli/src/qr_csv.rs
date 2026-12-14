//! Narrow, lossless CSV profile of the QR v1 fields, independent of spreadsheets.
//! Every valid field excludes commas, embedded quotes and line breaks.
use super::{Failure, Result};
use arca_rs_documents::{Authorization, Document, DocumentData, Recipient};
use std::str::FromStr;

pub(super) const HEADER: &str = "ver,fecha,cuit,ptoVta,tipoCmp,nroCmp,importe,moneda,ctz,tipoDocRec,nroDocRec,tipoCodAut,codAut";

fn integer<T: FromStr>(value: &str) -> Result<T> {
    if !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Failure::Input);
    }
    value.parse().map_err(|_| Failure::Input)
}

pub(super) fn parse(line: &str) -> Result<Document> {
    let mut fields = line.split(',');
    let mut next = || {
        let field = fields.next().ok_or(Failure::Input)?;
        let value = match field.strip_prefix('"') {
            Some(rest) => rest.strip_suffix('"').ok_or(Failure::Input)?,
            None => field,
        };
        if value.contains('"') {
            return Err(Failure::Input);
        }
        Ok(value)
    };
    if next()? != "1" {
        return Err(Failure::Input);
    }
    let issue_date = next()?;
    let issuer_cuit = next()?;
    let point_of_sale = integer(next()?)?;
    let voucher_type = integer(next()?)?;
    let voucher_number = integer(next()?)?;
    let amount = next()?;
    let currency = next()?;
    let exchange_rate = next()?;
    let recipient = match (next()?, next()?) {
        ("", "") => None,
        (kind, id) => Some(Recipient {
            document_type: integer(kind)?,
            document_number: integer(id)?,
        }),
    };
    let authorization = match next()? {
        "E" => Authorization::Cae(next()?),
        "A" => Authorization::Caea(next()?),
        _ => return Err(Failure::Input),
    };
    if fields.next().is_some() {
        return Err(Failure::Input);
    }
    Document::new(DocumentData {
        issue_date,
        issuer_cuit,
        point_of_sale,
        voucher_type,
        voucher_number,
        amount,
        currency,
        exchange_rate,
        recipient,
        authorization,
    })
    .map_err(|_| Failure::Input)
}
