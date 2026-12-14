//! WSFEv1 4.8, CAEA controls 1426, 1432, 1444 and 1517–1526.
use super::*;
use arca_rs_invoicing::{Validated, caea::Grant};

const STAMP: &str = "20261210123456";

fn grant(f: &Fixture) -> Grant {
    Period::containing(DATE)
        .unwrap()
        .grant(&f.scope, &grant_reply())
        .unwrap()
}

fn accepted(f: &Fixture, invoice: &Validated<'_>) -> fe::FeCaeaDetRequest {
    let grant = grant(f);
    let mut journal = grant.journal(8).unwrap();
    let request = journal
        .prepare_usage(&f.scope, invoice, 1, STAMP, DATE)
        .unwrap();
    assert_eq!(journal.pending(), 1);
    value(
        request
            .fe_caea_reg_inf_req
            .unwrap()
            .fe_det_req
            .unwrap()
            .fe_caea_det_request
            .remove(0),
    )
}

fn rejected(f: &Fixture, invoice: &Validated<'_>, voucher: Voucher, field: &str, rule: &str) {
    // A CAE payload remains constructible, but cannot be silently downgraded.
    invoice.request(1, DATE).unwrap();
    let grant = grant(f);
    let mut journal = grant.journal(8).unwrap();
    let err = journal
        .prepare_usage(&f.scope, invoice, 1, STAMP, DATE)
        .unwrap_err();
    assert_eq!(err.field, field);
    assert!(err.rule.contains(rule));
    assert_eq!(journal.pending(), 0);
    assert_eq!(journal.status(voucher, 1), None);
}

fn rental<'a>(f: &'a Fixture, buyer: &'a Buyer, voucher: Voucher) -> Draft<'a> {
    Draft {
        voucher,
        recipient: Recipient::Consumer(buyer),
        concept: Concept::Services(ServicePeriod {
            start: DATE,
            end: DATE,
            payment_due: DATE,
        }),
        associated: matches!(
            voucher,
            Voucher::CreditB | Voucher::DebitB | Voucher::CreditC | Voucher::DebitC
        )
        .then_some(Associated::Period {
            start: DATE,
            end: DATE,
        }),
        ..f.draft()
    }
}

#[test]
fn class_b_rental_preserves_the_complete_ordered_group_on_invoices_and_notes() {
    let f = Fixture::new();
    let buyer = Buyer::dni(12_345_678).unwrap();
    let other = "20123456786".parse().unwrap();
    let owners = [
        Landlord {
            cuit: &f.customer,
            name: "Persona de prueba",
        },
        Landlord {
            cuit: &other,
            name: "Otra persona",
        },
    ];
    let catalog = options(&[17, 1801, 1802]);
    for voucher in [Voucher::InvoiceB, Voucher::DebitB, Voucher::CreditB] {
        let draft = rental(&f, &buyer, voucher);
        for (mode, count, code) in [
            (RentalBilling::Intermediary, 2, "1"),
            (RentalBilling::Direct, 1, "2"),
            (RentalBilling::Direct, 0, "2"),
        ] {
            let invoice = draft
                .validate()
                .unwrap()
                .with_residential_rental(&catalog, mode, &owners[..count])
                .unwrap();
            let item = accepted(&f, &invoice);
            assert!(item.compradores.is_none());
            let rows: Vec<_> = item
                .opcionales
                .unwrap()
                .opcional
                .into_iter()
                .map(value)
                .collect();
            assert_eq!(rows.len(), 1 + count * 2);
            assert_eq!(rows[0].id.as_deref(), Some("17"));
            assert_eq!(rows[0].valor.as_deref(), Some(code));
            let (pairs, tail) = rows[1..].as_chunks::<2>();
            assert!(tail.is_empty());
            for (pair, owner) in pairs.iter().zip(owners) {
                assert_eq!(pair[0].id.as_deref(), Some("1801"));
                assert_eq!(pair[0].valor.as_deref(), Some(owner.cuit.as_str()));
                assert_eq!(pair[1].id.as_deref(), Some("1802"));
                assert_eq!(pair[1].valor.as_deref(), Some(owner.name));
            }
        }
    }
}

#[test]
fn changed_rental_owner_blocks_reconciliation_until_the_exact_lookup_arrives() {
    let f = Fixture::new();
    let buyer = Buyer::dni(12_345_678).unwrap();
    let invoice = rental(&f, &buyer, Voucher::InvoiceB)
        .validate()
        .unwrap()
        .with_residential_rental(
            &options(&[17, 1801, 1802]),
            RentalBilling::Intermediary,
            &[Landlord {
                cuit: &f.customer,
                name: "Persona de prueba",
            }],
        )
        .unwrap();
    let grant = grant(&f);
    let mut journal = grant.journal(8).unwrap();
    journal
        .prepare_usage(&f.scope, &invoice, 1, STAMP, DATE)
        .unwrap();
    let mut read = consultation(value(
        invoice
            .request(1, DATE)
            .unwrap()
            .fe_cae_req
            .unwrap()
            .fe_det_req
            .unwrap()
            .fe_cae_det_request
            .remove(0),
    ));
    let row = read
        .fe_comp_consultar_result
        .as_mut()
        .unwrap()
        .result_get
        .as_mut()
        .unwrap();
    row.cbte_tipo = Voucher::InvoiceB as i32;
    row.emision_tipo = Some("CAEA".into());
    row.fch_vto = Some("20261215".into());
    let exact = read.clone();
    let row = read
        .fe_comp_consultar_result
        .as_mut()
        .unwrap()
        .result_get
        .as_mut()
        .unwrap();
    let Nillable::Value(owner) = &mut row.opcionales.as_mut().unwrap().opcional[2] else {
        panic!("missing owner")
    };
    owner.valor = Some("Otra persona".into());
    assert_eq!(
        journal.recover_usage(&f.scope, Voucher::InvoiceB, 1, &read),
        Decision::Conflict
    );
    assert_eq!(journal.pending(), 1);
    assert_eq!(
        journal.recover_usage(&f.scope, Voucher::InvoiceB, 1, &exact),
        Decision::Approved
    );
    assert_eq!(journal.pending(), 0);
}

#[test]
fn even_registered_buyers_are_cae_only() {
    let f = Fixture::new();
    let recipient = Buyer::cuit(&f.customer).unwrap();
    let other = Buyer::cuil("20123456786").unwrap();
    let shares = [
        BuyerShare {
            buyer: &recipient,
            basis_points: 6000,
        },
        BuyerShare {
            buyer: &other,
            basis_points: 4000,
        },
    ];
    for invoice in [
        f.draft().validate().unwrap().with_buyers(&shares).unwrap(),
        f.draft()
            .validate()
            .unwrap()
            .with_registered_buyers(&shares, |_| Some(VatStatus::Registered))
            .unwrap(),
    ] {
        rejected(&f, &invoice, Voucher::InvoiceA, "Compradores", "1432");
    }
}

#[test]
fn surety_belongs_to_segws_and_cannot_be_reported_through_a_contingency_point() {
    let f = Fixture::new();
    let b = Draft {
        voucher: Voucher::InvoiceB,
        recipient: Recipient::Taxpayer(&f.customer, VatStatus::Exempt),
        ..f.draft()
    };
    for draft in [f.draft(), b] {
        let invoice = draft
            .validate()
            .unwrap()
            .with_surety(
                &options(&[2901, 2902]),
                SuretyPoint {
                    issuer: &f.scope.issuer,
                    number: 8,
                },
                &[SuretyPolicy {
                    policy: "001",
                    endorsement: "002",
                }],
            )
            .unwrap();
        rejected(&f, &invoice, draft.voucher, "Opcionales", "1444");
    }
}

#[test]
fn ordinary_c_disallows_every_optional_group_but_still_accepts_a_plain_report() {
    let f = Fixture::new();
    let buyer = Buyer::dni(12_345_678).unwrap();
    let lines = [Line::new("100".parse().unwrap(), Treatment::ClassC)];
    let project = OptionalField {
        id: 2,
        value: "00001234",
    };
    for voucher in [Voucher::InvoiceC, Voucher::CreditC, Voucher::DebitC] {
        let draft = Draft {
            lines: &lines,
            ..rental(&f, &buyer, voucher)
        };
        let direct = draft
            .validate()
            .unwrap()
            .with_residential_rental(&options(&[17]), RentalBilling::Direct, &[])
            .unwrap();
        let ordinary = draft
            .validate()
            .unwrap()
            .with_optional_fields(&[2], &[project])
            .unwrap();
        for invoice in [direct, ordinary] {
            rejected(&f, &invoice, voucher, "Opcionales", "1426");
        }
        assert!(
            accepted(&f, &draft.validate().unwrap())
                .opcionales
                .is_none()
        );
    }
    let invoice = f
        .draft()
        .validate()
        .unwrap()
        .with_catalog_options(&[2], &options(&[2]), &[project])
        .unwrap();
    let row = value(
        accepted(&f, &invoice)
            .opcionales
            .unwrap()
            .opcional
            .remove(0),
    );
    assert_eq!(row.id.as_deref(), Some("2"));
    assert_eq!(row.valor.as_deref(), Some(project.value));
}
