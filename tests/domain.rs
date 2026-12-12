//! Check privacy and numeric invariants at the public boundary.
use arca_rs::{Cuit, Decimal, Nillable};
use proptest::prelude::*;

#[test]
fn invalid_tax_ids_and_private_debug_output() {
    for value in [
        "00000000000",
        "20-12345678-6",
        "2012345678",
        "20123456787",
        "２０１２３４５６７８６",
    ] {
        assert!(value.parse::<Cuit>().is_err());
    }
    let cuit = "20123456786".parse::<Cuit>().unwrap();
    assert!(!format!("{cuit:?}").contains(cuit.as_str()));

    // Some service contracts expose identifiers as nullable numbers or text.
    // Inspecting an extracted field must not undo the parent record's masking.
    let ids = [
        Nillable::Nil,
        Nillable::Value(cuit.as_str().parse::<i64>().unwrap()),
    ];
    let field = Some(Nillable::Value(cuit.as_str()));
    for view in [format!("{ids:?} {field:?}"), format!("{ids:#?} {field:#?}")] {
        assert!(!view.contains(cuit.as_str()));
        assert!(view.contains("Nil") && view.contains("[redacted]"));
    }
}

#[test]
fn rejects_ambiguous_or_non_finite_numbers() {
    for value in [
        "", ".", "+", "1,2", "1..2", "NaN", "-INF", " 4", "1e", "1.0e+3.4", "3e-1e2", "€",
    ] {
        assert!(value.parse::<Decimal>().is_err(), "{value}");
    }
}

proptest! {
    #[test]
    fn decimal_preserves_precision(s in "-?[0-9]{1,35}\\.[0-9]{1,20}") {
        let value = s.parse::<Decimal>().unwrap();
        prop_assert_eq!(value.as_str(), s);
    }

    #[test]
    fn changing_one_digit_invalidates_tax_id(pos in 0..11usize, delta in 1..10u8) {
        let mut digits = *b"20123456786";
        digits[pos] = b'0' + (digits[pos] - b'0' + delta) % 10;
        prop_assert!(std::str::from_utf8(&digits).unwrap().parse::<Cuit>().is_err());
    }
}
