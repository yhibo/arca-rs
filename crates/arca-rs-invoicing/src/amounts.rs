use std::{collections::BTreeMap, fmt, str::FromStr};

use arca_rs::Decimal;

use crate::{Class, Draft, Error};

const WHOLE_DIGITS: usize = 13;
const MAX_CENTS: u64 = 999_999_999_999_999;
const CENTS: u64 = 100;
const BASIS_POINTS: u128 = 10_000;
const MAX_TAX_BPS: u32 = 99_999; // Tributo.Alic is a 3+2 percentage.
const MAX_DESCRIPTION: usize = 80;
const OTHER_TAX: u8 = 99;

/// An unsigned amount in the invoice currency, at most 13+2 digits.
/// `Debug` redacts the value. `Display` prints the exact amount.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Amount(u64);

impl Amount {
    /// Create an amount from hundredths of a unit.
    ///
    /// # Errors
    /// Rejects amounts larger than 9,999,999,999,999.99.
    pub fn from_cents(cents: u64) -> Result<Self, Error> {
        if cents > MAX_CENTS {
            return Err(Error::new("amount", "exceeds the WSFE 13+2 digit limit"));
        }
        Ok(Self(cents))
    }

    /// Return the exact amount in hundredths of a currency unit.
    #[must_use]
    pub fn cents(self) -> u64 {
        self.0
    }

    /// Multiply by an integer count without rounding.
    ///
    /// # Errors
    /// Returns an error on overflow or if the product exceeds 13+2 digits.
    pub fn times(self, count: u32) -> Result<Self, Error> {
        let cents = self
            .0
            .checked_mul(u64::from(count))
            .ok_or(Error::new("amount", "quantity multiplication overflow"))?;
        Self::from_cents(cents)
    }

    /// Compute a percentage in basis points, where 100 means 1%. Round
    /// once to whole cents with ties to even, as specified by WSFEv1.
    ///
    /// # Errors
    /// Returns an error if the result exceeds 13+2 digits.
    pub fn percentage(self, basis_points: u32) -> Result<Self, Error> {
        // A u64 times a u32 always fits in a u128.
        let numerator = u128::from(self.0) * u128::from(basis_points);
        let quotient = numerator / BASIS_POINTS;
        let remainder = numerator % BASIS_POINTS;
        let round_up = remainder > BASIS_POINTS / 2
            || (remainder == BASIS_POINTS / 2 && !quotient.is_multiple_of(2));
        let cents = u64::try_from(quotient + u128::from(round_up))
            .map_err(|_| Error::new("amount", "percentage overflow"))?;
        Self::from_cents(cents)
    }

    pub(super) fn add(self, other: Self) -> Result<Self, Error> {
        // Both operands are bounded by MAX_CENTS, well under u64::MAX / 2.
        Self::from_cents(self.0 + other.0)
    }

    pub(super) fn decimal(self) -> Result<Decimal, Error> {
        self.to_string()
            .parse()
            .map_err(|_| Error::new("amount", "invalid decimal"))
    }
}

impl FromStr for Amount {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Error> {
        let invalid = Error::new(
            "amount",
            "expected unsigned digits and at most two decimal places",
        );
        let (whole, fraction) = decimal_parts(s, WHOLE_DIGITS, 2).ok_or(invalid)?;
        let whole: u64 = whole.parse().map_err(|_| invalid)?;
        let fraction = match fraction.as_bytes() {
            [] => 0,
            [tens] => u64::from(tens - b'0') * 10,
            [tens, units] => u64::from(tens - b'0') * 10 + u64::from(units - b'0'),
            _ => return Err(invalid),
        };
        Self::from_cents(whole * CENTS + fraction)
    }
}

impl fmt::Display for Amount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / CENTS, self.0 % CENTS)
    }
}

pub(super) fn decimal_parts(s: &str, width: usize, scale: usize) -> Option<(&str, &str)> {
    if s.len() > width + 1 + scale {
        return None;
    }
    let (whole, fraction) = match s.split_once('.') {
        Some((whole, fraction)) if !fraction.is_empty() && fraction.len() <= scale => {
            (whole, fraction)
        }
        Some(_) => return None,
        None => (s, ""),
    };
    (!whole.is_empty()
        && whole.len() <= width
        && whole
            .bytes()
            .chain(fraction.bytes())
            .all(|b| b.is_ascii_digit()))
    .then_some((whole, fraction))
}

/// ARCA VAT codes. Each rate generates at most one `AlicIva` record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(i32)]
pub enum VatRate {
    /// Taxable at 0%. Exempt sales have their own treatment.
    Zero = 3,
    /// 10.5%.
    Percent10_5 = 4,
    /// 21%.
    Percent21 = 5,
    /// 27%.
    Percent27 = 6,
    /// 5%.
    Percent5 = 8,
    /// 2.5%.
    Percent2_5 = 9,
}

impl VatRate {
    /// The rate in hundredths of one percent.
    #[must_use]
    pub fn basis_points(self) -> u32 {
        match self {
            Self::Zero => 0,
            Self::Percent10_5 => 1050,
            Self::Percent21 => 2100,
            Self::Percent27 => 2700,
            Self::Percent5 => 500,
            Self::Percent2_5 => 250,
        }
    }
}

/// Which total receives a discounted line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Treatment {
    /// Taxable base at a given VAT rate, including zero.
    Taxed(VatRate),
    /// VAT-exempt sale, reported in `ImpOpEx`.
    Exempt,
    /// Outside VAT, reported in `ImpTotConc`.
    NonTaxable,
    /// Class C subtotal, with no VAT breakdown.
    ClassC,
}

/// One extended line amount before VAT, additional taxes and discount.
#[derive(Clone, Copy)]
pub struct Line {
    /// Quantity times price, before discount.
    pub amount: Amount,
    /// Absolute discount in the same currency.
    pub discount: Amount,
    /// VAT classification or class C subtotal.
    pub treatment: Treatment,
}

impl Line {
    /// Create a line without a discount.
    #[must_use]
    pub fn new(amount: Amount, treatment: Treatment) -> Self {
        Self {
            amount,
            treatment,
            discount: Amount::default(),
        }
    }

    /// Set an absolute discount. Validation requires a positive balance.
    #[must_use]
    pub fn with_discount(mut self, amount: Amount) -> Self {
        self.discount = amount;
        self
    }
}

/// An additional percentage tax or perception. The caller chooses its base.
#[derive(Clone, Copy)]
pub struct Tax<'a> {
    /// Code supplied by `FEParamGetTiposTributos`.
    pub id: u8,
    /// Up to 80 characters, required for ID 99.
    pub description: Option<&'a str>,
    /// Taxable amount in the invoice currency.
    pub base: Amount,
    /// Hundredths of a percent. For 1.50%, use 150.
    pub basis_points: u32,
}

impl Tax<'_> {
    fn calculate(self) -> Result<Amount, Error> {
        if !(1..=OTHER_TAX).contains(&self.id) {
            return Err(Error::new(
                "Tributo.Id",
                "10025 requires a two-digit tax code",
            ));
        }
        if (self.id == OTHER_TAX && self.description.is_none())
            || self.description.is_some_and(|v| {
                v.trim().is_empty()
                    || v.chars().count() > MAX_DESCRIPTION
                    || v.chars()
                        .any(|c| c.is_control() || matches!(c, '\u{fffe}' | '\u{ffff}'))
            })
        {
            return Err(Error::new(
                "Tributo.Desc",
                "10042 requires a printable description for ID 99, up to 80 characters",
            ));
        }
        if self.basis_points > MAX_TAX_BPS {
            return Err(Error::new(
                "Tributo.Alic",
                "expected a 3+2 digit percentage",
            ));
        }
        let amount = self.base.percentage(self.basis_points)?;
        if amount.0 == 0 {
            return Err(Error::new(
                "Tributo.Importe",
                "omit taxes that round to zero",
            ));
        }
        Ok(amount)
    }
}

/// A single grouped taxable base and the VAT rounded on that base.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct VatSubtotal {
    /// VAT category.
    pub rate: VatRate,
    /// Sum of all discounted bases for this rate.
    pub base: Amount,
    /// VAT on the entire base, rounded once.
    pub amount: Amount,
}

/// Exact WSFE totals for a validated draft.
pub struct Totals {
    /// Taxable net or class C subtotal.
    pub net: Amount,
    /// VAT-exempt total.
    pub exempt: Amount,
    /// Non-taxable total.
    pub non_taxable: Amount,
    /// VAT across all rate groups.
    pub vat: Amount,
    /// Sum of other taxes and perceptions.
    pub taxes: Amount,
    /// Amount payable in the invoice currency.
    pub total: Amount,
    /// Taxable bases sorted by ARCA code.
    pub vat_breakdown: Vec<VatSubtotal>,
    /// Other tax amounts in the same order as [`Draft::taxes`].
    pub tax_amounts: Vec<Amount>,
}

pub(super) fn calculate(draft: Draft<'_>) -> Result<Totals, Error> {
    if draft.lines.is_empty() {
        return Err(Error::new("lines", "at least one line is required"));
    }
    let mut bases = BTreeMap::<VatRate, Amount>::new();
    let mut net = Amount::default();
    let mut exempt = Amount::default();
    let mut non_taxable = Amount::default();
    for line in draft.lines {
        if line.amount <= line.discount {
            return Err(Error::new(
                "discount",
                "each line must have a positive balance",
            ));
        }
        let balance = Amount(line.amount.0 - line.discount.0);
        match (draft.voucher.class(), line.treatment) {
            (Class::C, Treatment::ClassC) => net = net.add(balance)?,
            (Class::C, _) | (_, Treatment::ClassC) => {
                return Err(Error::new(
                    "ImpNeto",
                    "10043–10048 require the class C subtotal treatment only for C",
                ));
            }
            (_, Treatment::Taxed(rate)) => {
                net = net.add(balance)?;
                let base = bases.entry(rate).or_default();
                *base = base.add(balance)?;
            }
            (_, Treatment::Exempt) => exempt = exempt.add(balance)?,
            (_, Treatment::NonTaxable) => non_taxable = non_taxable.add(balance)?,
        }
    }

    let mut vat = Amount::default();
    let mut vat_breakdown = Vec::with_capacity(bases.len());
    for (rate, base) in bases {
        let amount = base.percentage(rate.basis_points())?;
        vat = vat.add(amount)?;
        vat_breakdown.push(VatSubtotal { rate, base, amount });
    }
    if vat.0 == 0 && vat_breakdown.iter().any(|v| v.rate != VatRate::Zero) {
        return Err(Error::new(
            "ImpIVA",
            "10018 allows only rate ID 3 at zero total VAT",
        ));
    }
    let mut taxes = Amount::default();
    let mut tax_amounts = Vec::with_capacity(draft.taxes.len());
    for tax in draft.taxes {
        let amount = tax.calculate()?;
        taxes = taxes.add(amount)?;
        tax_amounts.push(amount);
    }
    let total = net.add(exempt)?.add(non_taxable)?.add(vat)?.add(taxes)?;
    Ok(Totals {
        net,
        exempt,
        non_taxable,
        vat,
        taxes,
        total,
        vat_breakdown,
        tax_amounts,
    })
}
