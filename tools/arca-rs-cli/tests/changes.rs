//! Rehearse local safeguards for each possible side effect. These are
//! synthetic authorization scopes, not claims about a taxpayer's real roles.
use arca_rs_workflows::transition::{Change, Grant, State};
use std::{collections::BTreeSet, num::NonZeroU64};

fn exercise(service: &str, operation: &str) {
    // Pin the exact environment, issuer, actor, method, business key and revision.
    let key = ("test", 1, 2, service, operation, 42);
    let grant = Grant {
        key,
        revision: NonZeroU64::MIN,
    };
    let expected = (42, 3);
    let mut attempts = Change::begin(grant, Some(&grant), expected).unwrap();
    let other = Grant {
        revision: NonZeroU64::new(2).unwrap(),
        ..grant
    };
    assert!(attempts.reconcile(None, &[expected]).is_err());
    assert!(attempts.reconcile(Some(&other), &[expected]).is_err());
    for invalid in [
        ("other", 1, 2, service, operation, 42),
        ("test", 3, 2, service, operation, 42),
        ("test", 1, 4, service, operation, 42),
        ("test", 1, 2, "different", operation, 42),
        ("test", 1, 2, service, "different", 42),
        ("test", 1, 2, service, operation, 41),
    ] {
        let other = Grant {
            key: invalid,
            ..grant
        };
        assert!(Change::begin(grant, Some(&other), expected).is_err());
        assert!(attempts.reject(Some(&other)).is_err());
    }
    assert_eq!(
        attempts.reconcile(Some(&grant), &[]).unwrap(),
        State::Pending
    );
    assert_eq!(
        attempts.reconcile(Some(&grant), &[expected]).unwrap(),
        State::Matched
    );
    assert!(attempts.reject(Some(&grant)).is_err());
    assert!(attempts.reconcile(Some(&grant), &[expected]).is_err());
    assert!(!format!("{attempts:?}").contains("42"));
    let mut denied = Change::begin(grant, Some(&grant), expected).unwrap();
    denied.reject(Some(&grant)).unwrap();
    assert_eq!(denied.state(), State::Rejected);
    for rows in [&[(42, 1)][..], &[expected, expected]] {
        let mut conflict = Change::begin(grant, Some(&grant), expected).unwrap();
        assert_eq!(
            conflict.reconcile(Some(&grant), rows).unwrap(),
            State::Review
        );
        assert!(conflict.reconcile(Some(&grant), &[expected]).is_err());
    }
}

#[test]
fn every_documented_possible_write_preserves_uncertainty_and_scope() {
    let mut exercises = BTreeSet::new();
    for row in include_str!("../../../docs/coverage.md").lines() {
        let fields: Vec<_> = row.split('|').map(str::trim).collect();
        if fields.len() == 9 && fields[3] == "Typed" && fields[4].ends_with("write") {
            assert!(exercises.insert((fields[1], fields[2])));
            exercise(fields[1], fields[2]);
        }
    }
    assert_eq!(exercises.len(), 234);
    assert_eq!(exercises.iter().filter(|(s, _)| *s == "wscpe").count(), 49);
    assert_eq!(
        exercises
            .iter()
            .filter(|(s, _)| *s == "setiws-pago-api")
            .count(),
        2
    );
}
