use time::Date;

use crate::{Authorization, Document, DocumentData, Error, OwnedAuthorization, Recipient};

// QR specification v1, pages 1–2. Individual services can have narrower ranges.
pub(super) const AUTHORIZATION_DIGITS: usize = 14;
const MAX_POINT_OF_SALE: u32 = 99_999;
const MAX_VOUCHER_TYPE: u16 = 999;
const MAX_VOUCHER_NUMBER: u32 = 99_999_999;
const MAX_DOCUMENT_TYPE: u16 = 99;
const MAX_DOCUMENT_NUMBER: u128 = 99_999_999_999_999_999_999;
const MAX_INTEGER_DIGITS: usize = 13;
const AMOUNT_SCALE: usize = 2;
const RATE_SCALE: usize = 6;
const CURRENCY_LENGTH: usize = 3;
const PESOS: &str = "PES";

// The issuing service supplies these codes. CUIT, CUIL and CDI use the
// same eleven-digit checksum. The final weight includes the check digit.
const CUIT: u16 = 80;
const CUIL: u16 = 86;
const CDI: u16 = 87;
const UNIDENTIFIED: u16 = 99;
const TAX_ID_WEIGHTS: [u32; 11] = [5, 4, 3, 2, 7, 6, 5, 4, 3, 2, 1];
const TAX_ID_MODULUS: u32 = 11;

pub(super) fn document(data: DocumentData<'_>) -> Result<Document, Error> {
    let date = parse_date(data.issue_date).ok_or(Error::Invalid("fecha"))?;
    if !valid_tax_id(data.issuer_cuit) {
        return Err(Error::Invalid("cuit"));
    }
    if !(1..=MAX_POINT_OF_SALE).contains(&data.point_of_sale) {
        return Err(Error::Invalid("ptoVta"));
    }
    if !(1..=MAX_VOUCHER_TYPE).contains(&data.voucher_type) {
        return Err(Error::Invalid("tipoCmp"));
    }
    if !(1..=MAX_VOUCHER_NUMBER).contains(&data.voucher_number) {
        return Err(Error::Invalid("nroCmp"));
    }
    if let Some(recipient) = data.recipient {
        validate_recipient(recipient)?;
    }
    if data.currency.len() != CURRENCY_LENGTH
        || !data
            .currency
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
    {
        return Err(Error::Invalid("moneda"));
    }
    let code = data.authorization.code();
    if code.len() != AUTHORIZATION_DIGITS || !digits(code) || code.bytes().all(|b| b == b'0') {
        return Err(Error::Invalid("codAut"));
    }

    let (whole, fraction) =
        decimal_parts(data.amount, AMOUNT_SCALE).ok_or(Error::Invalid("importe"))?;
    let (units, subunits) =
        decimal_parts(data.exchange_rate, RATE_SCALE).ok_or(Error::Invalid("ctz"))?;
    let subunits = subunits.trim_end_matches('0');
    if (units == "0" && subunits.is_empty())
        || (data.currency == PESOS && (units != "1" || !subunits.is_empty()))
    {
        return Err(Error::Invalid("ctz"));
    }
    Ok(Document {
        issue_date: date.to_string().into_boxed_str(),
        issuer_cuit: data.issuer_cuit.into(),
        point_of_sale: data.point_of_sale,
        voucher_type: data.voucher_type,
        voucher_number: data.voucher_number,
        amount: format!("{whole}.{fraction:0<AMOUNT_SCALE$}").into_boxed_str(),
        currency: data.currency.into(),
        exchange_rate: if subunits.is_empty() {
            units.into()
        } else {
            format!("{units}.{subunits}").into_boxed_str()
        },
        recipient: data.recipient,
        authorization: match data.authorization {
            Authorization::Cae(code) => OwnedAuthorization::Cae(code.into()),
            Authorization::Caea(code) => OwnedAuthorization::Caea(code.into()),
        },
    })
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn valid_tax_id(id: &str) -> bool {
    // JSON numbers cannot represent an identifier with a leading zero.
    if id.len() != TAX_ID_WEIGHTS.len() || id.starts_with('0') || !digits(id) {
        return false;
    }
    let sum: u32 = id
        .bytes()
        .zip(TAX_ID_WEIGHTS)
        .map(|(digit, weight)| u32::from(digit - b'0') * weight)
        .sum();
    sum.is_multiple_of(TAX_ID_MODULUS)
}

fn validate_recipient(recipient: Recipient) -> Result<(), Error> {
    let Recipient {
        document_type,
        document_number,
    } = recipient;
    if document_type > MAX_DOCUMENT_TYPE {
        return Err(Error::Invalid("tipoDocRec"));
    }
    if document_number > MAX_DOCUMENT_NUMBER
        || (document_type == UNIDENTIFIED) != (document_number == 0)
        || (matches!(document_type, CUIT | CUIL | CDI)
            && !valid_tax_id(&document_number.to_string()))
    {
        return Err(Error::Invalid("nroDocRec"));
    }
    Ok(())
}

fn parse_date(s: &str) -> Option<Date> {
    // A UTF-8 string can have the expected byte length but contain a multibyte
    // character straddling a date separator. Check before slicing.
    if !s.is_ascii() {
        return None;
    }
    let (year, month, day) = match s.as_bytes() {
        [_, _, _, _, b'-', _, _, b'-', _, _] => (&s[..4], &s[5..7], &s[8..]),
        [_, _, _, _, _, _, _, _] => (&s[..4], &s[4..6], &s[6..]),
        _ => return None,
    };
    if !digits(year) || !digits(month) || !digits(day) || year == "0000" {
        return None;
    }
    Date::from_calendar_date(
        year.parse().ok()?,
        month.parse::<u8>().ok()?.try_into().ok()?,
        day.parse().ok()?,
    )
    .ok()
}

// Split exact decimal text before formatting. Never round over-precise inputs.
fn decimal_parts(s: &str, scale: usize) -> Option<(&str, &str)> {
    if s.len() > MAX_INTEGER_DIGITS + 1 + scale {
        return None;
    }
    let (whole, fraction) = match s.split_once('.') {
        Some((whole, fraction)) if fraction.len() <= scale && digits(fraction) => (whole, fraction),
        Some(_) => return None,
        None => (s, ""),
    };
    if whole.len() > MAX_INTEGER_DIGITS || !digits(whole) {
        return None;
    }
    let whole = whole.trim_start_matches('0');
    Some((if whole.is_empty() { "0" } else { whole }, fraction))
}
