//! Opt-in checks for service-specific records. Prepare and inspect the SDK's
//! original typed requests without submitting them. Always retain both the
//! input and the complete response, including observations.
//!
//! Read the scope and limitations of each workflow before choosing it.
//! The caller supplies catalog values, eligibility and the actual submission
//! date in Argentina. An inconclusive result requires manual reconciliation.

use arca_rs::FixedDecimal;
use std::fmt;
use time::{Date, macros::format_description};

use crate::{Amount, Error, amounts::decimal_parts, catalog::Scope, validation};

pub mod credit;
pub mod export;
pub mod mtxca;
pub mod tourism;

const MICROS: u128 = 1_000_000;
const PRODUCT_UNITS_PER_CENT: u128 = MICROS * MICROS / 100;
const RATE_DENOMINATOR: u128 = 10_000;
const MAX_POINT: i32 = 99_998;
const MAX_NUMBER: i64 = 99_999_999;
const AUTHORIZATION_WIDTH: usize = 14;

/// A checked request bound to one issuer and authorization scope.
pub struct Prepared<T> {
    scope: Scope,
    request: T,
}

impl<T> Prepared<T> {
    fn new(scope: &Scope, request: T) -> Self {
        Self {
            scope: scope.clone(),
            request,
        }
    }

    /// Borrow the original service request, ready for the matching client.
    ///
    /// # Errors
    /// Rejects any authorization scope change since preparation.
    pub fn request(&self, scope: &Scope) -> Result<&T, Error> {
        if scope != &self.scope {
            return Err(Error::new("scope", "authorization scope changed"));
        }
        Ok(&self.request)
    }
}

impl<T> fmt::Debug for Prepared<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Prepared([redacted])")
    }
}

fn text(s: Option<&str>, max: usize, field: &'static str) -> Result<(), Error> {
    if s.is_none_or(|s| {
        s.trim().is_empty()
            || s.chars().count() > max
            || s.chars()
                .any(|c| c.is_control() || matches!(c, '\u{fffe}' | '\u{ffff}'))
    }) {
        return Err(Error::new(field, "missing, invalid or overlong text"));
    }
    Ok(())
}

fn check_codes<'a>(
    catalog: impl IntoIterator<Item = (i16, &'a str)>,
    requested: impl IntoIterator<Item = i16>,
    field: &'static str,
) -> Result<(), Error> {
    let invalid = Error::new(field, "missing or ambiguous catalog evidence");
    let mut codes = std::collections::BTreeSet::new();
    for (id, description) in catalog {
        if description.trim().is_empty() || !codes.insert(id) {
            return Err(invalid);
        }
    }
    if requested.into_iter().all(|id| codes.contains(&id)) {
        Ok(())
    } else {
        Err(invalid)
    }
}

const CONFLICT: Error = Error::new(
    "comprobante",
    "authorized record at the same key has different data",
);

fn lookup_decision<T>(
    result: Result<T, Error>,
    observed: impl FnOnce(T) -> bool,
) -> crate::Decision {
    match result {
        Ok(row) => crate::Decision::authorized(observed(row)),
        Err(CONFLICT) => crate::Decision::Conflict,
        Err(_) => crate::Decision::Pending,
    }
}

fn series(point: i32, number: i64) -> Result<(), Error> {
    if !(1..=MAX_POINT).contains(&point) || !(1..=MAX_NUMBER).contains(&number) {
        return Err(Error::new("voucher", "invalid point of sale or number"));
    }
    Ok(())
}

fn issuer(scope: &Scope) -> Result<i64, Error> {
    scope
        .issuer
        .as_str()
        .parse::<i64>()
        .ok()
        .filter(|_| !scope.issuer.as_str().starts_with('0'))
        .ok_or(Error::new("Cuit", "expected a numeric issuer CUIT"))
}

fn iso(raw: Option<&str>) -> Result<Date, Error> {
    let bad = Error::new("fechaEmision", "expected an ISO calendar date");
    let s = raw.ok_or(bad)?;
    if s.len() != "YYYY-MM-DD".len() || s.starts_with("0000") || !s.is_ascii() {
        return Err(bad);
    }
    Date::parse(s, format_description!("[year]-[month]-[day]")).map_err(|_| bad)
}

fn compact(raw: Option<&str>) -> Result<Date, Error> {
    validation::date(raw.unwrap_or_default(), "Fecha_cbte")
}

fn code(value: Option<&str>) -> bool {
    value.is_some_and(|s| {
        s.len() == AUTHORIZATION_WIDTH
            && s.bytes().all(|b| b.is_ascii_digit())
            && s.bytes().any(|b| b != b'0')
    })
}

fn numeric_code(value: i64) -> bool {
    (10_000_000_000_000..=99_999_999_999_999).contains(&value)
}

fn fixed(value: &FixedDecimal, field: &'static str) -> Result<Amount, Error> {
    value
        .as_str()
        .parse()
        .map_err(|_| Error::new(field, "expected an unsigned 13+2 amount"))
}

fn optional(value: Option<&FixedDecimal>, field: &'static str) -> Result<Amount, Error> {
    value
        .map(|v| fixed(v, field))
        .transpose()
        .map(Option::unwrap_or_default)
}

fn micros(value: &FixedDecimal, width: usize) -> Result<u128, Error> {
    let invalid = Error::new("decimal", "invalid width or precision for this field");
    let (whole, fraction) = decimal_parts(value.as_str(), width, 6).ok_or(invalid)?;
    let integral = whole.parse::<u128>().map_err(|_| invalid)?;
    let fractional = format!("{fraction:0<6}")
        .parse::<u128>()
        .map_err(|_| invalid)?;
    Ok(integral * MICROS + fractional)
}

fn currency(
    name: Option<&str>,
    rate: Option<&FixedDecimal>,
    same: Option<&str>,
) -> Result<(), Error> {
    let bad = Error::new(
        "currency",
        "invalid currency code, quote or settlement instruction",
    );
    let name = name.ok_or(bad)?;
    if name.len() != 3
        || !name
            .bytes()
            .all(|b| b.is_ascii_digit() || b.is_ascii_uppercase())
        || !matches!(same, None | Some("S" | "N"))
    {
        return Err(bad);
    }
    let quote = rate.map(|v| micros(v, 4)).transpose()?;
    if quote == Some(0)
        || (quote.is_none() && same != Some("S"))
        || (name == "PES" && (quote != Some(MICROS) || same == Some("S")))
    {
        return Err(bad);
    }
    Ok(())
}

fn rounded(numerator: u128, denominator: u128) -> Result<Amount, Error> {
    let whole = numerator / denominator;
    let remainder = numerator % denominator;
    let up = remainder > denominator / 2
        || (remainder == denominator / 2
            && denominator.is_multiple_of(2)
            && !whole.is_multiple_of(2));
    Amount::from_cents(
        u64::try_from(whole + u128::from(up)).map_err(|_| Error::new("amount", "overflow"))?,
    )
}

/// Compute an extended amount with exact 12+6 unit price, quantity and
/// discount. Subtract the discount before the single half-even rounding.
///
/// # Errors
/// Rejects zero quantity, unsigned decimal violations, excess discount and
/// totals above the 13+2 amount limit.
pub fn line_total(
    quantity: &FixedDecimal,
    price: &FixedDecimal,
    discount: Option<&FixedDecimal>,
) -> Result<Amount, Error> {
    rounded(
        extension(quantity, price, discount)?,
        PRODUCT_UNITS_PER_CENT,
    )
}

fn extension(
    quantity: &FixedDecimal,
    price: &FixedDecimal,
    discount: Option<&FixedDecimal>,
) -> Result<u128, Error> {
    let qty = micros(quantity, 12)?;
    if qty == 0 {
        return Err(Error::new("quantity", "expected a positive quantity"));
    }
    let price = micros(price, 12)?;
    let discount = discount
        .map(|v| micros(v, 12))
        .transpose()?
        .unwrap_or_default();
    // Two values of at most 18 digits fit in a 36-digit product in u128.
    (qty * price)
        .checked_sub(discount * MICROS)
        .ok_or(Error::new("discount", "exceeds the extended amount"))
}

fn included_vat(gross: Amount, basis_points: u32) -> Result<Amount, Error> {
    let bps = u128::from(basis_points);
    rounded(u128::from(gross.cents()) * bps, RATE_DENOMINATOR + bps)
}
