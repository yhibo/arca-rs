//! Pure transition tests. Never construct an authenticated client.
use super::*;

fn profile(point: u32) -> Profile {
    Profile {
        alias: format!("Demo {point}"),
        environment: "homologation".into(),
        issuer: EXAMPLE_ISSUER,
        point_of_sale: point,
        class: "C".into(),
        ..Profile::default()
    }
}

fn request(kind: &str, point: u32, amount: &str) -> Request {
    let mut req: Request = serde_json::from_value(example(kind).unwrap()).unwrap();
    req.point_of_sale = point;
    req.lines[0].unit_price = amount.into();
    req
}

fn rejection(entry: &mut Entry) {
    entry.state = "rejected".into();
    entry.outcome = Some(
        serde_json::from_value(json!({"state":"rejected","cae":null,"expires":null,"codes":[100]}))
            .unwrap(),
    );
}

fn rejected() -> (Profile, String) {
    let mut p = profile(1);
    let mut entry = prepare(&p, request("C", 1, "100.00")).unwrap();
    rejection(&mut entry);
    let id = allocate(&mut p, entry).unwrap();
    (p, id)
}

#[test]
fn correction_requires_explicit_scope_and_exact_confirmation() {
    let (mut p, id) = rejected();
    let flags = ["--correct-rejected", "--submit", "--confirm", id.as_str()];
    assert_eq!(Intent::parse(&p, &id, &flags).unwrap(), Intent::Correct);
    assert!(Intent::parse(&p, "0001-00000002", &flags).is_err());
    assert!(Intent::parse(&p, &id, &flags[..3]).is_err());
    let req = request("C", 1, "101.00");
    assert!(journal::previous(&p, &id, &req, Intent::Submit).is_err());
    assert!(
        journal::previous(&p, &id, &req, Intent::Correct)
            .unwrap()
            .is_none()
    );
    assert!(journal::previous(&profile(1), &id, &req, Intent::Correct).is_err());
    let mut other = req.clone();
    other.number += 1;
    assert!(journal::previous(&p, &id, &other, Intent::Correct).is_err());
    p.environment = "sandbox".into();
    assert!(Intent::parse(&p, &id, &flags).is_err());
    assert!(journal::previous(&p, &id, &req, Intent::Correct).is_err());
}

#[test]
fn correction_cannot_replay_the_same_fiscal_data() {
    let (p, id) = rejected();
    let mut req = request("C", 1, "100");
    assert!(journal::previous(&p, &id, &req, Intent::Correct).is_err());
    req.customer_name = "Otro nombre impreso".into();
    req.issuer_name = "Otro emisor impreso".into();
    req.lines[0].description = "Texto de impresión".into();
    req.lines[0].unit_price = "50.00".into();
    req.lines[0].quantity = 2;
    assert!(journal::previous(&p, &id, &req, Intent::Correct).is_err());
    req.document_number += 1;
    assert!(journal::previous(&p, &id, &req, Intent::Correct).is_ok());
}

#[test]
fn reserve_preserves_all_rejections_and_never_revives_an_old_payload() {
    let (mut p, id) = rejected();
    for amount in ["101.00", "102.00"] {
        let req = request("C", 1, amount);
        let entry = prepare(&p, req).unwrap();
        journal::reserve(&mut p, entry, Intent::Correct).unwrap();
        assert_eq!(p.invoices[&id].state, "pending");
        assert!(p.invoices[&id].outcome.is_none());
        rejection(p.invoices.get_mut(&id).unwrap());
    }
    let restored: Profile = serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
    assert_eq!(restored.rejected_attempts.len(), 2);
    assert_eq!(restored.rejected_attempts[0].previous.total, "100.00");
    assert_eq!(restored.rejected_attempts[1].previous.total, "101.00");
    let history = journal::history(&restored, &id);
    assert_eq!(history[0]["codes"], json!([100]));
    assert!(history[0].get("invoice").is_none());
    for amount in ["100.00", "101.00", "102.00"] {
        let req = request("C", 1, amount);
        assert!(journal::previous(&restored, &id, &req, Intent::Correct).is_err());
    }
}

#[test]
fn uncertain_and_inconsistent_replies_cannot_be_corrected() {
    let (mut p, id) = rejected();
    let req = request("C", 1, "101.00");
    for state in ["pending", "conflict", "approved", "observed", "simulated"] {
        p.invoices.get_mut(&id).unwrap().state = state.into();
        assert!(journal::previous(&p, &id, &req, Intent::Correct).is_err());
    }
    let entry = p.invoices.get_mut(&id).unwrap();
    entry.state = "rejected".into();
    entry.outcome.as_mut().unwrap().cae = Some("00000000000001".into());
    assert!(journal::previous(&p, &id, &req, Intent::Correct).is_err());
    p.invoices.get_mut(&id).unwrap().outcome = None;
    assert!(journal::previous(&p, &id, &req, Intent::Correct).is_err());
    assert!(p.rejected_attempts.is_empty());
}

#[test]
fn unresolved_export_blocks_the_issuer_across_points_only_within_one_environment() {
    let target = profile(1);
    for state in ["pending", "conflict"] {
        let mut other = profile(2);
        let mut export = prepare(&other, request("E", 2, "100")).unwrap();
        export.state = state.into();
        allocate(&mut other, export).unwrap();
        let name = other.alias.clone();
        let mut profiles = BTreeMap::from([(name.clone(), other)]);
        for kind in [19, 20, 21] {
            assert!(journal::clear(&profiles, &target, kind).is_err());
        }
        assert!(journal::clear(&profiles, &target, 11).is_ok());
        profiles.get_mut(&name).unwrap().issuer = EXAMPLE_BUYER;
        assert!(journal::clear(&profiles, &target, 19).is_ok());
        let other = profiles.get_mut(&name).unwrap();
        other.issuer = EXAMPLE_ISSUER;
        other.environment = "sandbox".into();
        assert!(journal::clear(&profiles, &target, 19).is_ok());
    }
}

#[test]
fn encrypted_key_and_invoice_cannot_both_use_stdin_for_submission() {
    let mut p = profile(1);
    p.login = Some(home::Files {
        signer: None,
        cert: "demo.pem".into(),
        key: "demo.key".into(),
        ticket_key: "demo.ticket".into(),
        encrypted: true,
    });
    let args = ["--submit", "--confirm", "0001-00000001"];
    assert!(input_source(&p, "-", &args).is_err());
    assert!(input_source(&p, "invoice.json", &args).is_ok());
    assert!(input_source(&p, "-", &[]).is_ok());
    p.login.as_mut().unwrap().encrypted = false;
    assert!(input_source(&p, "-", &args).is_ok());
}

#[test]
fn empty_and_exhausted_series_have_distinct_results() {
    assert_eq!(next_number(0), Some(1));
    assert_eq!(next_number(MAX_NUMBER - 1), Some(MAX_NUMBER));
    assert_eq!(next_number(MAX_NUMBER), None);
    assert_eq!(next_number(u32::MAX), None);
    assert!(billing::series(1, 0).is_err());
    assert!(billing::series(1, 19).is_ok());
}

#[test]
fn generated_examples_cover_each_supported_specialized_family() {
    for kind in [19u16, 20, 21, 201, 202, 203, 206, 207, 208, 211, 212, 213] {
        let req: Request = serde_json::from_value(example(&kind.to_string()).unwrap()).unwrap();
        assert_eq!(req.voucher_type, kind);
        assert!(billing::validate(EXAMPLE_ISSUER, &req).is_ok());
        if matches!(kind, 202 | 203 | 207 | 208 | 212 | 213) {
            assert!(req.credit.is_none());
            assert!(!req.credit_note.as_ref().unwrap().annulment);
        }
        if matches!(kind, 20 | 21) {
            assert!(req.export.as_ref().unwrap().payment_date.is_none());
            assert_eq!(req.originals[0].voucher_type, 19);
        }
    }
}
