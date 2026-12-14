//! Local reconciliation for operations whose remote outcome is uncertain.
//!
//! Retain the original input in durable storage before submitting it. Compare
//! independent status reads in the same environment, issuer and service.
//! A mismatch or an empty read never authorizes a second submission.
//!
//! ```
//! use arca_rs_workflows::{Comparison, compare_unique};
//! assert_eq!(compare_unique(&42, &[42, 42]), Comparison::Ambiguous);
//! assert_eq!(compare_unique(&42, &[]), Comparison::Missing);
//! ```

#[cfg(feature = "agriculture")]
pub mod agriculture;
#[cfg(feature = "invoicing")]
pub mod invoicing;
#[cfg(feature = "tax")]
pub mod sire;
#[cfg(feature = "tax")]
pub mod tax;
pub mod transition;
/// Local field validation failed. Values are intentionally omitted.
#[derive(Clone, Copy, Debug, thiserror::Error, Eq, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// A mandatory field is absent, out of range or inconsistent.
    #[error("invalid or inconsistent field {0}")]
    Invalid(&'static str),
    /// An identifier does not appear in the caller's approved catalog.
    #[error("missing catalog entry for {0}")]
    Catalog(&'static str),
    /// The current record or actor does not permit this transition.
    #[error("transition unavailable")]
    Transition,
}

#[cfg(any(feature = "agriculture", feature = "invoicing", feature = "tax"))]
fn numeric_cuit(cuit: &arca_rs::Cuit) -> Result<i64, Error> {
    let digits = cuit.as_str();
    if digits.starts_with('0') {
        return Err(Error::Invalid("cuit"));
    }
    digits.parse().map_err(|_| Error::Invalid("cuit"))
}

/// Evidence obtained by comparing a complete, scoped read to the original data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[must_use]
pub enum Comparison {
    /// No candidate. A pending operation may still appear later.
    Missing,
    /// More than one candidate, including repeated identical entries.
    Ambiguous,
    /// One candidate with different data.
    Conflict,
    /// One exact match. Check business status separately.
    Exact,
}

/// Compare all fields without discarding duplicate candidates or rounding.
/// Supply the complete set for one business key, including every page.
/// An incomplete response or error must be handled before calling this helper.
pub fn compare_unique<T: Eq>(original: &T, candidates: &[T]) -> Comparison {
    match candidates {
        [] => Comparison::Missing,
        [one] if one == original => Comparison::Exact,
        [_] => Comparison::Conflict,
        _ => Comparison::Ambiguous,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicates_and_absence_never_confirm_an_operation() {
        assert_eq!(compare_unique(&1, &[]), Comparison::Missing);
        assert_eq!(compare_unique(&1, &[1]), Comparison::Exact);
        assert_eq!(compare_unique(&1, &[2]), Comparison::Conflict);
        assert_eq!(compare_unique(&1, &[1, 1]), Comparison::Ambiguous);
        assert_eq!(compare_unique(&1, &[2, 1]), Comparison::Ambiguous);
    }
}
