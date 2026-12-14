//! The XML vectors alone cannot detect a changed SOAP action or write policy.
use std::{collections::HashMap, sync::OnceLock};

use crate::client::Route;

type Key = (&'static str, &'static str);
const DISPATCH: &str = include_str!("../../tests/fixtures/dispatch.tsv");

struct Policy {
    request: &'static str,
    soap: &'static str,
    access: &'static str,
    effect: &'static str,
    action: &'static str,
}

fn policies() -> &'static HashMap<Key, Policy> {
    static INDEX: OnceLock<HashMap<Key, Policy>> = OnceLock::new();
    INDEX.get_or_init(|| {
        let mut entries = HashMap::new();
        for line in DISPATCH.lines().skip(1) {
            let mut fields = line.split('\t');
            let [service, operation, request, soap, access, effect, action] =
                std::array::from_fn(|_| fields.next().expect("incomplete dispatch record"));
            assert!(fields.next().is_none());
            let policy = Policy {
                request,
                soap,
                access,
                effect,
                action,
            };
            assert!(
                entries.insert((service, operation), policy).is_none(),
                "duplicate {service}::{operation}"
            );
        }
        entries
    })
}

pub(super) fn check(route: Route, operation: &'static str, request: &str) {
    let key = (route.service.id, operation);
    let record = &policies()[&key];
    assert_eq!(request.rsplit("::").next(), Some(record.request), "{key:?}");
    assert_eq!(
        record.soap,
        if route.service.soap12 { "1.2" } else { "1.1" },
        "{key:?}"
    );
    assert_eq!(
        record.access,
        if route.authenticated {
            "wsaa"
        } else {
            "public"
        },
        "{key:?}"
    );
    assert_eq!(
        record.effect,
        if route.write { "write" } else { "read" },
        "{key:?}"
    );
    assert_eq!(
        record.action,
        if route.action.is_empty() {
            "-"
        } else {
            route.action
        },
        "{key:?}"
    );
}

#[test]
fn every_documented_soap_binding_has_a_named_case_and_a_dispatch_policy() {
    // Compare the published index in both directions so dropping a test, a
    // service or an operation cannot silently leave a green coverage claim.
    let matrix = include_str!("../../docs/coverage.md");
    let cases = include_str!("../contract_cases.rs");
    let manual = include_str!("business.rs");
    let mut documented = std::collections::HashSet::new();
    for line in matrix.lines().filter(|line| line.starts_with("| ")) {
        let mut columns = line.trim_matches('|').split('|').map(str::trim);
        let [service, operation, implemented, evidence, _, _, origin] =
            std::array::from_fn(|_| columns.next().expect("expected seven matrix columns"));
        if implemented != "Typed" || matches!(service, "wsaa" | "setiws-pago-api") {
            continue;
        }
        assert!(documented.insert((service, operation)));
        let policy = &policies()[&(service, operation)];
        assert_eq!(
            evidence.rsplit(" · ").next(),
            Some(policy.effect),
            "effect mismatch for {service}::{operation}"
        );
        let ty = policy.request;
        assert!(
            origin.starts_with(&format!("[{ty}](")),
            "type mismatch for {service}::{operation}"
        );
        if service == "sud_restricciones" {
            assert!(evidence.starts_with("Manual"));
            assert!(manual.contains(&format!("super::verify::<{ty}>(")));
        } else {
            assert!(evidence.starts_with("XSD"));
            assert_eq!(
                cases
                    .matches(&format!("super::verify::<{service}::{ty}>("))
                    .count(),
                1,
                "missing or duplicate case for {service}::{operation}"
            );
        }
    }
    assert_eq!(documented, policies().keys().copied().collect());
}

type Pair = (&'static str, &'static str);

pub(super) fn alternatives(service: &'static str, operation: &'static str) -> &'static [Pair] {
    static INDEX: OnceLock<HashMap<Key, Vec<Pair>>> = OnceLock::new();
    let variants = INDEX.get_or_init(|| {
        let mut groups = HashMap::new();
        for row in include_str!("../../tests/fixtures/alternatives.tsv").lines() {
            let mut columns = row.split('\t');
            let [service, operation, input, output] =
                std::array::from_fn(|_| columns.next().expect("incomplete XML variant"));
            assert!(columns.next().is_none());
            assert!(input != "-" || output != "-");
            let key = (service, operation);
            assert!(policies().contains_key(&key), "orphan XML variant: {key:?}");
            groups
                .entry(key)
                .or_insert_with(Vec::new)
                .push((input, output));
        }
        groups
    });
    if service == "sud_restricciones" {
        return &[];
    }
    &variants[&(service, operation)]
}
