//! Input via a private file keeps document numbers out of shell history.
use super::Result;
use arca_rs_checks::{Check, Voucher};
use arca_rs_documents::{Authorization, Document, DocumentData, Recipient};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input<'a> {
    issuer_cuit: &'a str,
    issue_date: &'a str,
    point_of_sale: u32,
    voucher_type: u16,
    voucher_number: u32,
    amount: &'a str,
    authorization: &'a str,
    authorization_code: &'a str,
    document_type: Option<u16>,
    document_number: Option<u128>,
}

const BAD: &str = "Datos incompletos o inválidos para WSCDC. Revisá arca help verify.";
pub(super) fn parse(data: &[u8]) -> Result<Check> {
    let v: Input<'_> = serde_json::from_slice(data).map_err(|_| BAD)?;
    let recipient = match (v.document_type, v.document_number) {
        (Some(document_type), Some(document_number)) => Some(Recipient {
            document_type,
            document_number,
        }),
        (None, None) => None,
        _ => return Err(BAD.into()),
    };
    let authorization = match v.authorization {
        "CAI" => {
            return Check::cai(Voucher {
                issuer_cuit: v.issuer_cuit,
                issue_date: v.issue_date,
                point_of_sale: v.point_of_sale,
                voucher_type: v.voucher_type,
                voucher_number: v.voucher_number,
                currency: "PES",
                amount: v.amount,
                authorization_code: v.authorization_code,
                recipient,
            })
            .map_err(|_| BAD.into());
        }
        "CAE" => Authorization::Cae(v.authorization_code),
        "CAEA" => Authorization::Caea(v.authorization_code),
        _ => return Err(BAD.into()),
    };
    let document = Document::new(DocumentData {
        issuer_cuit: v.issuer_cuit,
        issue_date: v.issue_date,
        point_of_sale: v.point_of_sale,
        voucher_type: v.voucher_type,
        voucher_number: v.voucher_number,
        currency: "PES",
        amount: v.amount,
        exchange_rate: "1",
        recipient,
        authorization,
    })
    .map_err(|_| BAD)?;
    Check::from_document(&document).map_err(|_| BAD.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn precise_manual_checks_require_consistent_fields() {
        for kind in ["CAI", "CAE", "CAEA"] {
            let mut v = json!({"issuer_cuit":"30000000007","issue_date":"20250115","point_of_sale":1,"voucher_type":11,"voucher_number":42,"amount":"125.60","authorization":kind,"authorization_code":"00000000000001"});
            assert!(parse(&serde_json::to_vec(&v).unwrap()).is_ok(), "{kind}");
            v["document_type"] = 96.into();
            assert!(parse(&serde_json::to_vec(&v).unwrap()).is_err());
            v["document_number"] = 12345678.into();
            v["amount"] = 125.60.into();
            assert!(parse(&serde_json::to_vec(&v).unwrap()).is_err());
        }
    }
}
