use std::{fmt, str::FromStr};

use crate::{
    Decimal, Error, InvalidValue,
    wire::{Wire, Writer},
};

/// A fixed-point XML Schema `decimal` value with the original digits and scale.
///
/// Exponent notation is invalid for this type. Individual fields may impose
/// additional limits on scale, precision or range.
/// ```
/// # fn main() -> Result<(), arca_rs::InvalidValue> {
/// let price = "12.30".parse::<arca_rs::FixedDecimal>()?;
/// assert_eq!(price.as_str(), "12.30");
/// assert!("123e-1".parse::<arca_rs::FixedDecimal>().is_err());
/// # Ok(()) }
/// ```
#[derive(Clone, Eq, PartialEq, Hash)]
pub struct FixedDecimal(Decimal);

impl FixedDecimal {
    /// Returns the exact decimal literal. Treat financial values as sensitive.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl TryFrom<Decimal> for FixedDecimal {
    type Error = InvalidValue;

    fn try_from(value: Decimal) -> Result<Self, Self::Error> {
        if value.as_str().contains(['e', 'E']) {
            return Err(InvalidValue::Decimal);
        }
        Ok(Self(value))
    }
}

impl FromStr for FixedDecimal {
    type Err = InvalidValue;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.parse::<Decimal>()?.try_into()
    }
}

impl From<i64> for FixedDecimal {
    fn from(value: i64) -> Self {
        Self(value.into())
    }
}

impl From<FixedDecimal> for Decimal {
    fn from(value: FixedDecimal) -> Self {
        value.0
    }
}

impl fmt::Display for FixedDecimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

impl fmt::Debug for FixedDecimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FixedDecimal([redacted])")
    }
}

impl Wire for FixedDecimal {
    fn read(node: roxmltree::Node<'_, '_>, ns: &str) -> Result<Self, Error> {
        Decimal::read(node, ns)?
            .try_into()
            .map_err(|_| Error::Malformed("decimal"))
    }

    fn write(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
        self.0.write(writer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_literals_survive_conversions_and_serialization() {
        for text in ["+000.1234500", "-0.", ".005", "12345678901234567890.01"] {
            let value: FixedDecimal = text.parse().unwrap();
            assert_eq!(value.as_str(), text);
            assert_eq!(value.to_string(), text);
            assert_eq!(format!("{value:?}"), "FixedDecimal([redacted])");
            let mut writer = Writer {
                xml: String::new().into(),
                session: None,
            };
            value.write(&mut writer).unwrap();
            assert_eq!(writer.xml.as_str(), text);
            assert_eq!(Decimal::from(value).as_str(), text);
        }
        assert_eq!(FixedDecimal::from(i64::MIN).as_str(), i64::MIN.to_string());
    }

    #[test]
    fn decimal_rejects_exponents_on_both_sides_of_the_wire() {
        for text in ["1e-3", "1.0E+4"] {
            assert_eq!(text.parse::<FixedDecimal>(), Err(InvalidValue::Decimal));
            let xml = format!("<value>{text}</value>");
            let doc = crate::http::document(&xml).unwrap();
            let node = doc.root_element();
            let float = Decimal::read(node, "").unwrap();
            assert_eq!(float.as_str(), text);
            assert_eq!(FixedDecimal::try_from(float), Err(InvalidValue::Decimal));
            assert!(matches!(
                FixedDecimal::read(node, ""),
                Err(Error::Malformed(_))
            ));
        }
        for text in ["", "NaN", "0.0.0", "..", "1,25"] {
            assert!(text.parse::<FixedDecimal>().is_err());
        }
    }
}
