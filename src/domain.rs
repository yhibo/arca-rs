use std::{fmt, str::FromStr};
use zeroize::Zeroize;

pub(crate) const CENTAVOS_PER_PESO: u64 = 100;
const CUIT_WEIGHTS: [u32; 11] = [5, 4, 3, 2, 7, 6, 5, 4, 3, 2, 1];
const CUIT_MODULUS: u32 = 11;

/// Network and credential boundary. A client never switches environments.
#[derive(Debug, Copy, Clone, Default, Eq, PartialEq, Hash)]
pub enum Environment {
    /// ARCA's external testing environment.
    #[default]
    Homologation,
    /// Live fiscal services. Client creation also requires the `production` feature.
    Production,
}

/// An eleven-digit taxpayer identifier with a verified modulo-11 check digit.
///
/// Syntax and checksum do not establish registration or representation rights.
/// ```
/// # fn main() -> Result<(), arca_rs::InvalidValue> {
/// let id: arca_rs::Cuit = "20123456786".parse()?;
/// assert_eq!(id.as_str(), "20123456786");
/// # Ok(()) }
/// ```
#[derive(Clone, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct Cuit(Box<str>);

impl Drop for Cuit {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

impl Cuit {
    /// Returns the unmasked digits. Treat this value as sensitive.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

// CUIT, CUIL and CDI use the same length and modulo-11 checksum.
pub(crate) fn valid_tax_number(input: &str) -> bool {
    if input.len() != CUIT_WEIGHTS.len()
        || !input.bytes().all(|b| b.is_ascii_digit())
        || input.bytes().all(|b| b == b'0')
    {
        return false;
    }
    let sum: u32 = input
        .bytes()
        .zip(CUIT_WEIGHTS)
        .map(|(b, weight)| u32::from(b - b'0') * weight)
        .sum();
    sum.is_multiple_of(CUIT_MODULUS)
}

impl FromStr for Cuit {
    type Err = InvalidValue;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        if !valid_tax_number(input) {
            return Err(InvalidValue::Cuit);
        }
        Ok(Self(input.into()))
    }
}

/// A finite XML numeric value with the original decimal digits and scale.
///
/// No conversion through machine floating point occurs. Exponents are accepted
/// for float and double fields only. Use fixed-point notation for decimal fields.
#[derive(Clone, Eq, PartialEq, Hash)]
pub struct Decimal(Box<str>);

impl Decimal {
    /// Returns the exact wire representation, including any trailing zeros.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for Decimal {
    type Err = InvalidValue;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let unsigned = input.strip_prefix(['+', '-']).unwrap_or(input);
        let mantissa = if let Some((m, exp)) = unsigned.split_once(['e', 'E']) {
            if exp.parse::<i32>().is_err() {
                return Err(InvalidValue::Decimal);
            }
            m
        } else {
            unsigned
        };
        let (a, b) = mantissa.split_once('.').unwrap_or((mantissa, ""));
        if a.is_empty() && b.is_empty() || !a.bytes().chain(b.bytes()).all(|b| b.is_ascii_digit()) {
            return Err(InvalidValue::Decimal);
        }
        Ok(Self(input.into()))
    }
}

impl From<i64> for Decimal {
    fn from(value: i64) -> Self {
        Self(value.to_string().into())
    }
}

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

macro_rules! masked {
    ($name:ident) => {
        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(concat!(stringify!($name), "([redacted])"))
            }
        }
    };
}
masked!(Cuit);
masked!(Decimal);

/// Input validation failed before transmission.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum InvalidValue {
    /// Expected eleven digits including a valid check digit.
    #[error("invalid CUIT format or checksum")]
    Cuit,
    /// Expected a finite base-ten number.
    #[error("invalid decimal literal")]
    Decimal,
    /// A field cannot be represented as required by the service.
    #[error("value violates the contract for {0}")]
    Field(&'static str),
}
