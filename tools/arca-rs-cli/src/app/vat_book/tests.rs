//! Synthetic, environment-bound sales. No credentials or network clients.
use super::*;
use crate::billing::{Line, Request};

const MONTH: &str = "202511";

fn profile(point: u32) -> Profile {
    Profile {
        alias: format!("Taller {point}"),
        environment: "production".into(),
        issuer: invoice::EXAMPLE_ISSUER,
        class: "A".into(),
        point_of_sale: point,
        ..Profile::default()
    }
}

fn request(kind: &str) -> Request {
    let mut req: Request = serde_json::from_value(invoice::example(kind).unwrap()).unwrap();
    req.issue_date = "20251110".into();
    req.customer_name = "Peña y Cía.".into();
    if let Some(credit) = &mut req.credit {
        credit.due = "20251127".into();
    }
    if let Some(info) = &mut req.export {
        info.payment_date = Some("20251127".into());
    }
    req
}

fn insert(p: &mut Profile, mut req: Request, observed: bool) {
    req.point_of_sale = p.point_of_sale;
    let summary = billing::validate_for(Environment::Production, p.issuer, &req).unwrap();
    let entry = Entry {
        outcome: Some(billing::sales_fixture(p.issuer, &req, observed)),
        state: if observed { "observed" } else { "approved" }.into(),
        invoice: req,
        total: summary.total,
        currency: summary.currency,
    };
    let key = invoice::identifier(p, &entry.invoice);
    assert!(p.invoices.insert(key, entry).is_none());
}

fn build(p: Profile) -> Result<Book> {
    let profiles = BTreeMap::from([(p.alias.clone(), p)]);
    collect(profiles.values().next().unwrap(), &profiles, MONTH)
}

#[test]
fn month_is_a_closed_argentine_calendar_month() {
    assert_eq!(period("2025-12", "20260101").unwrap(), "202512");
    assert_eq!(period("2024-02", "20240301").unwrap(), "202402");
    for date in [
        "2026-01", "2026-02", "2025-00", "2025-13", "2025-1", "2025-٠", "202512", "0000-01",
    ] {
        assert!(period(date, "20260101").is_err());
    }
}

#[test]
fn exact_sales_positions_encode_ansi_and_use_the_wsfe_rate_groups_once() {
    let mut p = profile(3);
    let mut req = request("A");
    let product = |vat: &str, price: &str| Line {
        description: "Papel".into(),
        quantity: 1,
        unit_price: price.into(),
        vat: vat.into(),
    };
    req.lines = vec![
        product("21", "0.02"),
        product("21", "0.02"),
        product("10.5", "300.00"),
        product("non_taxable", "0.40"),
        product("exempt", "0.05"),
    ];
    insert(&mut p, req, false);
    let book = build(p).unwrap();
    let head = &book.headers;
    assert_eq!(head.len(), 268);
    assert_eq!(&head[..16], b"2025111000100003");
    assert_eq!(&head[16..36], b"00000000000000000001");
    assert_eq!(&head[36..56], &head[16..36]);
    assert_eq!(&head[56..58], b"80");
    assert_eq!(&head[58..78], b"00000000020000000001");
    assert_eq!(&head[78..89], b"Pe\xf1a y C\xeda.");
    assert_eq!(&head[89..108], &[b' '; 19]);
    assert_eq!(&head[108..123], b"000000000033200");
    assert_eq!(&head[123..138], b"000000000000040");
    assert_eq!(&head[138..153], &[b'0'; 15]);
    assert_eq!(&head[153..168], b"000000000000005");
    assert_eq!(&head[168..228], &[b'0'; 60]);
    assert_eq!(&head[228..243], b"PES00010000002 ");
    assert_eq!(&head[243..266], &[b'0'; 23]);
    assert_eq!(&head[266..], b"\r\n");
    assert_eq!(book.rates.len(), 128);
    let (low, standard) = book.rates.split_at(RATE_BYTES + END.len());
    assert_eq!(&low[..28], &head[8..36]);
    assert_eq!(&standard[..28], &head[8..36]);
    assert_eq!(&low[28..], b"0000000000300000004000000000003150\r\n");
    assert_eq!(&standard[28..], b"0000000000000040005000000000000001\r\n");
}

#[test]
fn original_currency_fce_and_unambiguous_exempt_or_non_taxable_sales() {
    let mut p = profile(1);
    insert(&mut p, request("B-foreign"), true);
    insert(&mut p, request("FCE"), false);
    let book = build(p).unwrap();
    assert_eq!(&book.headers[228..243], b"DOL10001234561 ");
    assert_eq!(&book.headers[268 + 8..268 + 11], b"201");
    assert_eq!(&book.headers[268 + 258..268 + 266], b"00000000");
    assert_eq!(book.observed, 1);
    for (vat, op) in [("exempt", b'E'), ("non_taxable", b'N')] {
        let mut req = request("A");
        req.lines[0].vat = vat.into();
        let mut p = profile(3);
        insert(&mut p, req, false);
        let book = build(p).unwrap();
        assert_eq!(&book.headers[241..243], &[b'1', op]);
        assert_eq!(&book.rates[28..43], &[b'0'; 15]);
        assert_eq!(&book.rates[43..47], b"0003");
        assert_eq!(&book.rates[47..62], &[b'0'; 15]);
    }
    assert_eq!(currency("060", "0.5").unwrap(), "0600000500000");
    assert!(currency("999", "1").is_err());
    assert!(currency("DOL", "1.0000001").is_err());
}

#[test]
fn production_scope_is_issuer_wide_and_ordered_across_points() {
    let mut a = profile(9);
    insert(&mut a, request("B"), true);
    let mut b = profile(2);
    insert(&mut b, request("A"), false);
    let mut last = request("C");
    last.issue_date = "20251001".into();
    insert(&mut b, last, false);
    let mut test = profile(1);
    test.environment = "homologation".into();
    let mut other = profile(7);
    other.issuer = 20_000_000_001;
    let all = [a, b, test, other]
        .into_iter()
        .map(|p| (p.alias.clone(), p))
        .collect();
    let book = collect(&profile(9), &all, MONTH).unwrap();
    assert_eq!(book.profiles, 2);
    assert_eq!(book.headers.len(), 2 * 268);
    assert_eq!(&book.headers[11..16], b"00002");
    assert_eq!(&book.headers[268 + 11..268 + 16], b"00009");
    assert_eq!(&book.rates[..28], &book.headers[8..36]);
    assert_eq!(&book.rates[64..64 + 28], &book.headers[268 + 8..268 + 36]);
    let report = book.report("2025-11", false);
    assert_eq!(report["vouchers"], 2);
    assert_eq!(report["observed"], 1);
    assert_eq!(report["saved"], false);
    assert_eq!(report["submitted"], false);
    assert!(!report.to_string().contains("Peña"));
    assert!(
        !report
            .to_string()
            .contains(&invoice::EXAMPLE_ISSUER.to_string())
    );
}

#[test]
fn no_partial_book_for_unsupported_or_ambiguous_documents() {
    for kind in ["C", "E"] {
        let mut p = profile(1);
        insert(&mut p, request("A"), false);
        insert(&mut p, request(kind), false);
        assert_eq!(build(p).err().as_deref(), Some(UNSUPPORTED));
    }
    for treatments in [vec!["0"], vec!["exempt", "non_taxable"]] {
        let mut req = request("B");
        req.lines = treatments
            .into_iter()
            .map(|vat| Line {
                description: "Prueba".into(),
                quantity: 1,
                unit_price: "10.00".into(),
                vat: vat.into(),
            })
            .collect();
        let mut p = profile(1);
        insert(&mut p, req, false);
        assert_eq!(build(p).err().as_deref(), Some(TAX));
    }
    let mut p = profile(9_998);
    insert(&mut p, request("B"), false);
    assert!(build(p).is_err());
    assert_eq!(buyer(&"ñ".repeat(30)).unwrap(), [0xf1; 30]);
    assert!(buyer(&"ñ".repeat(31)).is_err());
    assert!(buyer("Cliente €").is_err());
    assert!(build(profile(1)).is_err());
}

#[test]
fn checks_binding_dates_totals_and_states_before_export() {
    for mode in [
        "pending",
        "conflict",
        "no-evidence",
        "date",
        "name",
        "status",
        "amount",
        "currency",
        "sandbox",
        "homologation",
        "gap",
    ] {
        let mut p = profile(1);
        insert(&mut p, request("A"), false);
        let entry = p.invoices.values_mut().next().unwrap();
        match mode {
            "pending" | "conflict" => {
                entry.state = mode.into();
                entry.outcome = None;
            }
            "no-evidence" => entry.outcome = None,
            "date" => entry.invoice.issue_date = "20251010".into(),
            "name" => entry.invoice.customer_name = "Another name".into(),
            "status" => entry.state = "observed".into(),
            "amount" => entry.total = "123.45".into(),
            "currency" => entry.currency = "DOL".into(),
            "sandbox" | "homologation" => p.environment = mode.into(),
            _ => {
                let mut req = request("A");
                req.number = 3;
                insert(&mut p, req, false);
            }
        }
        assert!(build(p).is_err(), "{mode}");
    }
}

#[test]
fn output_is_a_new_private_directory_and_never_replaces_files() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("sales");
    let mut p = profile(4);
    insert(&mut p, request("A"), false);
    let book = build(p).unwrap();
    book.save(&path).unwrap();
    assert_eq!(fs::read_dir(&path).unwrap().count(), 2);
    assert_eq!(fs::read(path.join(HEADER)).unwrap(), book.headers);
    assert_eq!(fs::read(path.join(RATES)).unwrap(), book.rates);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for file in [path.clone(), path.join(HEADER), path.join(RATES)] {
            assert_eq!(fs::metadata(file).unwrap().permissions().mode() & 0o077, 0);
        }
    }
    fs::write(path.join(HEADER), b"keep").unwrap();
    assert!(book.save(&path).is_err());
    assert_eq!(fs::read(path.join(HEADER)).unwrap(), b"keep");
    assert!(book.save(temp.path()).is_err());
}
