//! Offline contract checks with synthetic transactions only.
use arca_rs::{Cuit, Nillable, invoice::Buyer, services::wsfev1 as fe};
use arca_rs_invoicing::{
    Amount, Associated, Concept, Currency, Draft, Line, Recipient, Reference, ServicePeriod, Tax,
    Treatment, VatRate, VatStatus, Voucher,
};
use proptest::prelude::*;

const DATE: &str = "20261210";

fn parties() -> (Cuit, Cuit) {
    (
        "30000000007".parse().unwrap(),
        "20000000001".parse().unwrap(),
    )
}

fn draft<'a>(issuer: &'a Cuit, recipient: &'a Cuit, lines: &'a [Line]) -> Draft<'a> {
    Draft {
        issuer,
        recipient: Recipient::Taxpayer(recipient, VatStatus::Registered),
        voucher: Voucher::InvoiceA,
        point_of_sale: 8,
        issue_date: DATE,
        concept: Concept::Goods,
        currency: Currency::Pesos,
        lines,
        taxes: &[],
        associated: None,
    }
}

fn amount(value: &str) -> Amount {
    value.parse().unwrap()
}

fn line(value: &str, rate: VatRate) -> Line {
    Line::new(amount(value), Treatment::Taxed(rate))
}

fn value<T>(item: Nillable<T>) -> T {
    match item {
        Nillable::Value(value) => value,
        Nillable::Nil => panic!("unexpected xsi:nil in an invoice request"),
    }
}

fn detail(draft: Draft<'_>) -> fe::FeCaeDetRequest {
    let request = draft
        .validate()
        .unwrap()
        .request(42, DATE)
        .unwrap()
        .fe_cae_req
        .unwrap();
    let header = request.fe_cab_req.unwrap();
    assert_eq!(header.cant_reg, 1);
    assert_eq!(header.pto_vta, 8);
    let mut details = request.fe_det_req.unwrap().fe_cae_det_request;
    assert_eq!(details.len(), 1);
    let item = value(details.pop().unwrap());
    assert_eq!((item.cbte_desde, item.cbte_hasta), (42, 42));
    item
}

#[test]
fn preserves_cents_across_the_entire_supported_width() {
    assert_eq!(amount("0").cents(), 0);
    assert_eq!(amount("01.2").cents(), 120);
    let maximum = amount("9999999999999.99");
    assert_eq!(maximum.cents(), 999_999_999_999_999);
    assert_eq!(maximum.to_string(), "9999999999999.99");
    assert_eq!(maximum.percentage(10_000).unwrap(), maximum);
    assert!(maximum.percentage(10_001).is_err());
    assert!(maximum.percentage(u32::MAX).is_err());
    assert!(maximum.times(2).is_err());
    assert!(maximum.times(u32::MAX).is_err());
    assert!(Amount::from_cents(1_000_000_000_000_000).is_err());
    for bad in [
        "",
        " ",
        "-1",
        "+1",
        ".3",
        "3.",
        "3.123",
        "1,000",
        "١.٢",
        "1e2",
        "10000000000000",
    ] {
        assert!(bad.parse::<Amount>().is_err(), "{bad}");
    }
}

#[test]
fn rounds_half_even_on_rate_totals_after_discounts() {
    // 0.50 * 21% = 10.5 cents. 1.50 * 21% = 31.5 cents.
    assert_eq!(amount("0.50").percentage(2100).unwrap().cents(), 10);
    assert_eq!(amount("1.50").percentage(2100).unwrap().cents(), 32);
    let (issuer, customer) = parties();
    let lines = [
        line("0.50", VatRate::Percent21),
        line("1.00", VatRate::Percent21).with_discount(amount("0.50")),
    ];
    let d = draft(&issuer, &customer, &lines);
    let validated = d.validate().unwrap();
    assert_eq!(validated.totals().vat_breakdown.len(), 1);
    assert_eq!(validated.totals().total.cents(), 121);
    let item = detail(d);
    assert_eq!(item.imp_iva.as_str(), "0.21");
    let vat = value(item.iva.unwrap().alic_iva.remove(0));
    assert_eq!(vat.id, 5);
    assert_eq!(vat.base_imp.as_str(), "1.00");
    assert_eq!(vat.importe.as_str(), "0.21");
}

#[test]
fn matches_arca_multi_rate_arithmetic_for_an_ordinary_cae_request() {
    // The WSFEv1 v4.8 multi-rate CAEA example has the same tax arithmetic.
    // Use its public amounts only. This request does not report CAEA usage.
    let (issuer, customer) = parties();
    let lines = [
        line("100", VatRate::Percent21),
        line("100", VatRate::Percent27),
        line("100", VatRate::Zero),
        Line::new(amount("100"), Treatment::Exempt),
        Line::new(amount("100"), Treatment::NonTaxable),
    ];
    let taxes = [Tax {
        id: 2,
        description: Some("IIBB"),
        base: amount("100"),
        basis_points: 100,
    }];
    let d = Draft {
        taxes: &taxes,
        ..draft(&issuer, &customer, &lines)
    };
    let item = detail(d);
    assert_eq!(item.imp_total.as_str(), "549.00");
    assert_eq!(item.imp_neto.as_str(), "300.00");
    assert_eq!(item.imp_tot_conc.as_str(), "100.00");
    assert_eq!(item.imp_op_ex.as_str(), "100.00");
    assert_eq!(item.imp_iva.as_str(), "48.00");
    assert_eq!(item.imp_trib.as_str(), "1.00");
    let tax = value(item.tributos.unwrap().tributo.remove(0));
    assert_eq!(tax.id, 2);
    assert_eq!(tax.alic.as_str(), "1.00");
    assert_eq!(tax.importe.as_str(), "1.00");
    assert_eq!(tax.desc.as_deref(), Some("IIBB"));
    let vat = item
        .iva
        .unwrap()
        .alic_iva
        .into_iter()
        .map(value)
        .map(|v| (v.id, v.importe.to_string()))
        .collect::<Vec<_>>();
    assert_eq!(
        vat,
        [(3, "0.00".into()), (5, "21.00".into()), (6, "27.00".into())]
    );
}

#[test]
fn covers_the_remaining_rates_and_class_c_subtotal() {
    let (issuer, customer) = parties();
    let lines = [
        line("100", VatRate::Percent10_5),
        line("100", VatRate::Percent5),
        line("100", VatRate::Percent2_5),
    ];
    let item = detail(draft(&issuer, &customer, &lines));
    let vat = item
        .iva
        .unwrap()
        .alic_iva
        .into_iter()
        .map(value)
        .map(|v| (v.id, v.importe.to_string()))
        .collect::<Vec<_>>();
    assert_eq!(
        vat,
        [(4, "10.50".into()), (8, "5.00".into()), (9, "2.50".into())]
    );

    let subtotal = amount("3.50").times(4).unwrap();
    let lines = [Line::new(subtotal, Treatment::ClassC)];
    let taxes = [Tax {
        id: 99,
        description: Some("Otro"),
        base: subtotal,
        basis_points: 150,
    }];
    let d = Draft {
        voucher: Voucher::InvoiceC,
        taxes: &taxes,
        ..draft(&issuer, &customer, &lines)
    };
    let item = detail(d);
    assert_eq!(item.imp_neto.as_str(), "14.00");
    assert_eq!(item.imp_total.as_str(), "14.21");
    assert_eq!(item.imp_iva.as_str(), "0.00");
    assert!(item.iva.is_none());
    assert_eq!(item.imp_tot_conc.as_str(), "0.00");
    assert_eq!(item.imp_op_ex.as_str(), "0.00");
    assert_eq!(item.mon_id.as_deref(), Some("PES"));
    assert_eq!(item.mon_cotiz.unwrap().as_str(), "1");
    assert!(item.can_mis_mon_ext.is_none());
}

#[test]
fn rejects_invalid_subtotals_treatments_or_totals() {
    let (issuer, customer) = parties();
    let invalid = [
        vec![],
        vec![line("1", VatRate::Zero).with_discount(amount("1"))],
        vec![line("1", VatRate::Zero).with_discount(amount("1.01"))],
        vec![line("0.01", VatRate::Percent21)],
        vec![Line::new(amount("10"), Treatment::ClassC)],
        vec![line("9999999999999.99", VatRate::Percent21)],
        vec![
            line("9999999999999.99", VatRate::Zero),
            line("0.01", VatRate::Zero),
        ],
    ];
    for lines in &invalid {
        assert!(draft(&issuer, &customer, lines).validate().is_err());
    }
    for treatment in [
        Treatment::Exempt,
        Treatment::NonTaxable,
        Treatment::Taxed(VatRate::Zero),
    ] {
        let lines = [Line::new(amount("1"), treatment)];
        let d = Draft {
            voucher: Voucher::InvoiceC,
            ..draft(&issuer, &customer, &lines)
        };
        assert_eq!(d.validate().unwrap_err().field, "ImpNeto");
    }
}

#[test]
fn validates_percentage_taxes_and_required_descriptions() {
    let (issuer, customer) = parties();
    let lines = [line("2", VatRate::Zero)];
    let d = draft(&issuer, &customer, &lines);
    let tax = Tax {
        id: 99,
        description: Some("Percepción"),
        base: amount("100"),
        basis_points: 250,
    };
    let long = "é".repeat(81);
    for bad in [
        Tax { id: 100, ..tax },
        Tax { id: 0, ..tax },
        Tax {
            description: None,
            ..tax
        },
        Tax {
            description: Some(&long),
            ..tax
        },
        Tax {
            description: Some("  "),
            ..tax
        },
        Tax {
            description: Some("text\0"),
            ..tax
        },
        Tax {
            basis_points: 100_000,
            ..tax
        },
        Tax {
            base: amount("0.01"),
            ..tax
        },
    ] {
        assert!(Draft { taxes: &[bad], ..d }.validate().is_err());
    }
}

#[test]
fn checks_vat_class_compatibility_for_identified_recipients() {
    let (issuer, customer) = parties();
    let ab = [line("100", VatRate::Percent21)];
    let c = [Line::new(amount("100"), Treatment::ClassC)];
    let cases = [
        (VatStatus::Registered, true),
        (VatStatus::Monotributo, true),
        (VatStatus::SocialMonotributo, true),
        (VatStatus::PromotedWorker, true),
        (VatStatus::Exempt, false),
        (VatStatus::Consumer, false),
        (VatStatus::Uncategorized, false),
        (VatStatus::ForeignSupplier, false),
        (VatStatus::ForeignCustomer, false),
        (VatStatus::Released, false),
        (VatStatus::OutsideScope, false),
    ];
    for (status, class_a) in cases {
        let d = Draft {
            recipient: Recipient::Taxpayer(&customer, status),
            ..draft(&issuer, &customer, &ab)
        };
        assert_eq!(d.validate().is_ok(), class_a);
        assert_eq!(
            Draft {
                voucher: Voucher::InvoiceB,
                ..d
            }
            .validate()
            .is_ok(),
            !class_a
        );
        let item = detail(Draft {
            voucher: Voucher::InvoiceC,
            lines: &c,
            ..d
        });
        assert_eq!(item.condicion_iva_receptor_id, Some(status as i32));
        assert_eq!(item.doc_tipo, 80);
    }
    let d = draft(&issuer, &issuer, &ab);
    assert_eq!(d.validate().unwrap_err().field, "DocNro");
    let buyer = Buyer::dni(12_345_678).unwrap();
    let d = Draft {
        recipient: Recipient::Consumer(&buyer),
        ..d
    };
    assert_eq!(d.validate().unwrap_err().field, "DocTipo");
    let d = Draft {
        voucher: Voucher::InvoiceB,
        ..d
    };
    let item = detail(d);
    assert_eq!(
        (item.doc_tipo, item.doc_nro, item.condicion_iva_receptor_id),
        (96, 12_345_678, Some(5))
    );
    assert!(
        Draft {
            recipient: Recipient::Consumer(&Buyer::unidentified()),
            ..d
        }
        .validate()
        .is_err()
    );
}

const PERIOD: ServicePeriod<'static> = ServicePeriod {
    start: "20261101",
    end: "20261130",
    payment_due: DATE,
};

#[test]
fn covers_all_service_concepts_and_issue_windows() {
    let (issuer, customer) = parties();
    let lines = [line("100", VatRate::Percent21)];
    let d = draft(&issuer, &customer, &lines);
    let goods = detail(d);
    assert_eq!(goods.concepto, 1);
    assert!(
        goods.fch_serv_desde.is_none()
            && goods.fch_serv_hasta.is_none()
            && goods.fch_vto_pago.is_none()
    );
    let validated = d.validate().unwrap();
    for date in ["20261205", "20261215"] {
        assert!(validated.request(1, date).is_ok());
    }
    for date in ["20261204", "20261216", "20261232", "2026-12-10"] {
        assert!(validated.request(1, date).is_err());
    }
    assert!(
        Draft {
            issue_date: "20261201",
            ..d
        }
        .validate()
        .unwrap()
        .request(1, "20261130")
        .is_err()
    );
    for (concept, id) in [(Concept::Services(PERIOD), 2), (Concept::Mixed(PERIOD), 3)] {
        let d = Draft { concept, ..d };
        let item = detail(d);
        assert_eq!(item.concepto, id);
        assert_eq!(item.fch_serv_desde.as_deref(), Some(PERIOD.start));
        assert_eq!(item.fch_serv_hasta.as_deref(), Some(PERIOD.end));
        assert_eq!(item.fch_vto_pago.as_deref(), Some(PERIOD.payment_due));
        let validated = d.validate().unwrap();
        assert!(validated.request(1, "20261130").is_ok());
        assert!(validated.request(1, "20261129").is_err());
        assert!(validated.request(1, "20261220").is_ok());
        assert!(validated.request(1, "20261221").is_err());
    }
    for period in [
        ServicePeriod {
            start: "20261201",
            ..PERIOD
        },
        ServicePeriod {
            start: "20260229",
            ..PERIOD
        },
        ServicePeriod { end: "", ..PERIOD },
        ServicePeriod {
            payment_due: "20261209",
            ..PERIOD
        },
    ] {
        assert!(
            Draft {
                concept: Concept::Services(period),
                ..d
            }
            .validate()
            .is_err()
        );
    }
}

#[test]
fn enforces_number_ranges_without_reserving_anything() {
    let (issuer, customer) = parties();
    let lines = [line("10", VatRate::Zero)];
    let d = draft(&issuer, &customer, &lines);
    for point_of_sale in [0, 99_999, u32::MAX] {
        assert!(Draft { point_of_sale, ..d }.validate().is_err());
    }
    let invoice = Draft {
        point_of_sale: 99_998,
        ..d
    }
    .validate()
    .unwrap();
    for bad in [0, 100_000_000, u32::MAX] {
        assert!(invoice.request(bad, DATE).is_err());
    }
    assert!(invoice.request(99_999_999, DATE).is_ok());
    for bad in ["00000101", "2026-12-10", "2026é11", "20260229"] {
        assert!(
            Draft {
                issue_date: bad,
                ..d
            }
            .validate()
            .is_err()
        );
    }
}

#[test]
fn distinguishes_supplied_quotes_from_same_currency_settlement() {
    let (issuer, customer) = parties();
    let lines = [line("10", VatRate::Zero)];
    let d = draft(&issuer, &customer, &lines);
    for rate in [
        "0",
        "-1",
        "0.000000",
        "10000",
        "1e2",
        "",
        "0.0000001",
        ".1",
        "1.",
    ] {
        assert!(
            Draft {
                currency: Currency::Foreign { code: "DOL", rate },
                ..d
            }
            .validate()
            .is_err()
        );
    }
    for code in ["PES", "US", "dOl", "€", "D OL"] {
        assert!(
            Draft {
                currency: Currency::SameForeignCurrency(code),
                ..d
            }
            .validate()
            .is_err()
        );
    }
    let item = detail(Draft {
        currency: Currency::Foreign {
            code: "DOL",
            rate: "9999.999999",
        },
        ..d
    });
    assert_eq!(item.mon_cotiz.unwrap().as_str(), "9999.999999");
    assert_eq!(item.can_mis_mon_ext.as_deref(), Some("N"));
    let item = detail(Draft {
        currency: Currency::SameForeignCurrency("DOL"),
        ..d
    });
    assert_eq!(item.mon_id.as_deref(), Some("DOL"));
    assert_eq!(item.can_mis_mon_ext.as_deref(), Some("S"));
    assert!(item.mon_cotiz.is_none());
}

fn reference(issuer: &Cuit) -> Reference<'_> {
    Reference {
        issuer,
        voucher: Voucher::InvoiceA,
        point_of_sale: 7,
        number: 30,
        issue_date: "20261201",
        currency: "PES",
    }
}

#[test]
fn supports_both_note_kinds_across_three_classes() {
    let (issuer, customer) = parties();
    let cases = [
        (Voucher::InvoiceA, Voucher::DebitA, Voucher::CreditA, 2, 3),
        (Voucher::InvoiceB, Voucher::DebitB, Voucher::CreditB, 7, 8),
        (Voucher::InvoiceC, Voucher::DebitC, Voucher::CreditC, 12, 13),
    ];
    for (original, debit, credit, debit_code, credit_code) in cases {
        let lines = [if original == Voucher::InvoiceC {
            Line::new(amount("100"), Treatment::ClassC)
        } else {
            line("100", VatRate::Percent21)
        }];
        let status = if original == Voucher::InvoiceA {
            VatStatus::Registered
        } else {
            VatStatus::Consumer
        };
        let refs = [Reference {
            voucher: original,
            ..reference(&issuer)
        }];
        for (voucher, code) in [(debit, debit_code), (credit, credit_code)] {
            let d = Draft {
                voucher,
                recipient: Recipient::Taxpayer(&customer, status),
                associated: Some(Associated::Vouchers(&refs)),
                ..draft(&issuer, &customer, &lines)
            };
            let request = d
                .validate()
                .unwrap()
                .request(42, DATE)
                .unwrap()
                .fe_cae_req
                .unwrap();
            assert_eq!(request.fe_cab_req.unwrap().cbte_tipo, code);
            let item = detail(d);
            assert!(item.periodo_asoc.is_none());
            let assoc = value(item.cbtes_asoc.unwrap().cbte_asoc.remove(0));
            assert_eq!(
                (assoc.tipo, assoc.pto_vta, assoc.nro),
                (original as i32, 7, 30)
            );
            assert_eq!(assoc.cuit.as_deref(), Some(issuer.as_str()));
            assert_eq!(assoc.cbte_fch.as_deref(), Some("20261201"));
        }
    }
}

#[test]
fn rejects_missing_duplicate_self_and_incompatible_references() {
    let (issuer, customer) = parties();
    let lines = [line("10", VatRate::Percent21)];
    let d = Draft {
        voucher: Voucher::CreditA,
        ..draft(&issuer, &customer, &lines)
    };
    assert!(d.validate().is_err());
    let original = reference(&issuer);
    for refs in [
        vec![],
        vec![original, original],
        vec![Reference {
            issuer: &customer,
            ..original
        }],
        vec![Reference {
            point_of_sale: 0,
            ..original
        }],
        vec![Reference {
            point_of_sale: 99_999,
            ..original
        }],
        vec![Reference {
            number: 0,
            ..original
        }],
        vec![Reference {
            number: 99_999_999,
            ..original
        }],
        vec![Reference {
            voucher: Voucher::InvoiceB,
            ..original
        }],
        vec![Reference {
            currency: "DOL",
            ..original
        }],
        vec![Reference {
            issue_date: "20261211",
            ..original
        }],
    ] {
        assert!(
            Draft {
                associated: Some(Associated::Vouchers(&refs)),
                ..d
            }
            .validate()
            .is_err()
        );
    }
    let refs = [Reference {
        voucher: Voucher::CreditA,
        point_of_sale: 8,
        number: 42,
        ..original
    }];
    let validated = Draft {
        associated: Some(Associated::Vouchers(&refs)),
        ..d
    }
    .validate()
    .unwrap();
    assert_eq!(validated.request(42, DATE).unwrap_err().field, "CbtesAsoc");
    assert!(validated.request(43, DATE).is_ok());
}

#[test]
fn period_is_an_alternative_to_individual_vouchers_only_on_notes() {
    let (issuer, customer) = parties();
    let lines = [line("10", VatRate::Zero)];
    let d = Draft {
        voucher: Voucher::DebitA,
        ..draft(&issuer, &customer, &lines)
    };
    for (start, end) in [
        ("20060101", DATE),
        ("20261102", "20261101"),
        ("20261201", "20261211"),
        ("", ""),
    ] {
        assert!(
            Draft {
                associated: Some(Associated::Period { start, end }),
                ..d
            }
            .validate()
            .is_err()
        );
    }
    let d = Draft {
        associated: Some(Associated::Period {
            start: "20261101",
            end: DATE,
        }),
        ..d
    };
    let item = detail(d);
    assert!(item.cbtes_asoc.is_none());
    let period = item.periodo_asoc.unwrap();
    assert_eq!(period.fch_desde.as_deref(), Some("20261101"));
    assert_eq!(period.fch_hasta.as_deref(), Some(DATE));
    assert!(
        Draft {
            voucher: Voucher::InvoiceA,
            ..d
        }
        .validate()
        .is_err()
    );
}

#[test]
fn redacts_business_data_and_errors() {
    let (issuer, customer) = parties();
    let lines = [line("1234.56", VatRate::Percent21)];
    let d = draft(&issuer, &customer, &lines);
    let validated = d.validate().unwrap();
    let e = validated.request(42, "not-a-date").unwrap_err();
    let debug = format!(
        "{d:?} {lines:?} {validated:?} {:?} {e} {e:?}",
        validated.totals()
    );
    for value in [
        issuer.as_str(),
        customer.as_str(),
        "1234",
        DATE,
        "not-a-date",
    ] {
        assert!(!debug.contains(value));
    }
}

proptest! {
    #[test]
    fn amount_round_trips_without_binary_floating_point(cents in 0..=999_999_999_999_999u64) {
        let amount = Amount::from_cents(cents).unwrap();
        prop_assert_eq!(amount.to_string().parse::<Amount>().unwrap().cents(), cents);
    }

    #[test]
    fn splitting_a_taxable_base_does_not_change_rounded_vat(
        left in 100..=999_999_999u64, right in 100..=999_999_999u64
    ) {
        let (issuer, customer) = parties();
        let treatment = Treatment::Taxed(VatRate::Percent10_5);
        let full = [Line::new(Amount::from_cents(left + right).unwrap(), treatment)];
        let split = [Line::new(Amount::from_cents(left).unwrap(), treatment),
            Line::new(Amount::from_cents(right).unwrap(), treatment)];
        let one = detail(draft(&issuer, &customer, &full));
        let two = detail(draft(&issuer, &customer, &split));
        prop_assert_eq!(one, two);
    }
}
