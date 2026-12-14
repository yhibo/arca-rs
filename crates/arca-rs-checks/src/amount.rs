use crate::Error;

// WSCDC manual §2.2.4, rule 7. Input uses at most 13 whole and 2 fractional digits.
const WHOLE_DIGITS: usize = 13;
const SCALE: usize = 2;
const CENTS_PER_PESO: u64 = 100;

pub(crate) fn parse(input: &str) -> Result<u64, Error> {
    let invalid = Error::Invalid("ImpTotal");
    let (whole, fraction) = input.split_once('.').unwrap_or((input, ""));
    if whole.is_empty()
        || whole.len() > WHOLE_DIGITS
        || fraction.len() > SCALE
        || input.ends_with('.')
        || !whole
            .bytes()
            .chain(fraction.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return Err(invalid);
    }
    cents(input).ok_or(invalid)
}

pub(crate) fn canonical(value: u64) -> String {
    format!("{}.{:02}", value / CENTS_PER_PESO, value % CENTS_PER_PESO)
}

// The SOAP type is double. Compare the exact decimal value in cents, allowing
// insignificant zeros and scientific notation, without rounding through f64.
// The caller supplies either validated input or an SDK Decimal.
pub(crate) fn cents(raw: &str) -> Option<u64> {
    let raw = raw.strip_prefix('+').unwrap_or(raw);
    if raw.starts_with('-') {
        return None;
    }
    let (mantissa, exponent) = match raw.split_once(['e', 'E']) {
        Some((m, e)) => (m, e.parse::<i32>().ok()?),
        None => (raw, 0),
    };
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let mut coefficient = 0_u64;
    let mut zeros = 0_i64;
    for digit in whole.bytes().chain(fraction.bytes()) {
        if digit == b'0' {
            zeros += 1;
        } else {
            if coefficient != 0 {
                let shift = u32::try_from(zeros + 1).ok()?;
                coefficient = coefficient.checked_mul(10_u64.checked_pow(shift)?)?;
            }
            coefficient = coefficient.checked_add(u64::from(digit - b'0'))?;
            zeros = 0;
        }
    }
    if coefficient == 0 {
        return Some(0);
    }
    let shift = i64::from(exponent) + zeros + i64::try_from(SCALE).ok()?
        - i64::try_from(fraction.len()).ok()?;
    coefficient.checked_mul(10_u64.checked_pow(u32::try_from(shift).ok()?)?)
}
