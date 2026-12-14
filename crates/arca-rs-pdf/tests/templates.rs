//! Synthetic checks for the local document profiles.

use arca_rs_documents::{Authorization, Document, DocumentData, Recipient};
use arca_rs_pdf::{Account, ArchivedPdf, Copies, Details, Error, Form, Item, Paper, Print};

const MEDIA: [Paper; 3] = [Paper::A4, Paper::Roll58, Paper::Roll80];
const ITEMS: &[Item<'static>] = &[
    Item {
        description: "Subtotal",
        hundredths: 12_100,
    },
    Item {
        description: "Descuento",
        hundredths: -2_100,
    },
];

fn document(code: u16) -> Document {
    Document::new(DocumentData {
        issuer_cuit: "30000000007",
        issue_date: "2026-12-01",
        point_of_sale: 1,
        voucher_type: code,
        voucher_number: 42,
        amount: "100",
        currency: "PES",
        exchange_rate: "1",
        recipient: Some(Recipient {
            document_type: 80,
            document_number: 20_000_000_001,
        }),
        authorization: Authorization::Cae("00000000000001"),
    })
    .unwrap()
}

fn details(form: Form<'_>) -> Details<'_> {
    Details {
        issuer: "Synthetic seller",
        customer: "Synthetic buyer",
        items: ITEMS,
        expires: "2026-12-11",
        form,
    }
}

fn count(bytes: &[u8], value: &[u8]) -> usize {
    bytes.windows(value.len()).filter(|w| *w == value).count()
}

fn credit(account: Account<'_>) -> Form<'_> {
    Form::CreditInvoice {
        place: "Lugar de prueba",
        due: "2027-01-05",
        account,
        amount_in_words: "Cien pesos",
    }
}

#[test]
fn form_specific_labels_and_signed_totals_survive_all_media() {
    for (code, form, label) in [
        (1, Form::DeclaredAccount, "PAGO EN"),
        (6, Form::Domestic, "FACTURA B"),
        (11, Form::Domestic, "FACTURA C"),
        (
            19,
            Form::Export {
                destination: "Example",
                customer_id: "TEST",
            },
            "Destino Example",
        ),
        (
            195,
            Form::Tourism {
                residence: "Example",
                travel_document: "TEST",
                refund_index: 1,
            },
            "REINTEGRO IVA",
        ),
        (
            201,
            credit(Account::Alias("DEMO.ALIAS")),
            "Alias DEMO.ALIAS",
        ),
        (206, credit(Account::Alias("DEMO.ALIAS")), "Son Cien pesos"),
        (211, credit(Account::Alias("DEMO.ALIAS")), "2027-01-05"),
    ] {
        let doc = document(code);
        for paper in MEDIA {
            let job = Print::from_approval(&doc, details(form)).copies(Copies::Triplicate);
            let bytes = job.render(paper).unwrap();
            assert_eq!(count(&bytes, label.as_bytes()), 3, "{paper:?} code {code}");
            assert_eq!(count(&bytes, b"/QR Do"), 3);
            assert_eq!(count(&bytes, b"TOTAL PES 100.00"), 3);
            let mut out = Vec::new();
            job.write_to(paper, &mut out).unwrap();
            assert_eq!(out, bytes);
        }
    }
}

#[test]
fn credit_and_debit_notes_bind_the_original_class_currency_date_and_parties() {
    for (source, debit, credit) in [
        (1, 2, 3),
        (6, 7, 8),
        (11, 12, 13),
        (19, 20, 21),
        (201, 202, 203),
        (206, 207, 208),
        (211, 212, 213),
    ] {
        let original = document(source);
        for kind in [debit, credit] {
            let doc = document(kind);
            let bytes = Print::from_approval(
                &doc,
                details(Form::Note {
                    original: &original,
                }),
            )
            .render(Paper::A4)
            .unwrap();
            assert_eq!(count(&bytes, format!("Asociado {source:03}").as_bytes()), 1);
        }
    }
    let d = document(3);
    let original = document(1);
    for wrong in [
        document(6),
        Document::new(DocumentData {
            issue_date: "2026-12-02",
            ..original.data()
        })
        .unwrap(),
        Document::new(DocumentData {
            currency: "DOL",
            ..original.data()
        })
        .unwrap(),
        Document::new(DocumentData {
            recipient: None,
            ..original.data()
        })
        .unwrap(),
    ] {
        assert!(
            Print::from_approval(&d, details(Form::Note { original: &wrong }))
                .render(Paper::A4)
                .is_err()
        );
    }
}

#[test]
fn wsfe_expiry_can_be_supplied_directly_and_must_cover_the_issue_date() {
    let doc = document(11);
    for (expires, accepted) in [("20261211", true), ("20261130", false), ("20261232", false)] {
        let result = Print::from_approval(
            &doc,
            Details {
                expires,
                ..details(Form::Domestic)
            },
        )
        .render(Paper::Roll58);
        assert_eq!(result.is_ok(), accepted);
    }
}

#[test]
fn incomplete_details_and_mismatched_forms_cannot_write_anything() {
    let doc = document(1);
    for invalid in [
        Details {
            expires: "2026-11-30",
            ..details(Form::Domestic)
        },
        Details {
            expires: "2026-12-32",
            ..details(Form::Domestic)
        },
        Details {
            customer: "  ",
            ..details(Form::Domestic)
        },
        Details {
            items: &[],
            ..details(Form::Domestic)
        },
        Details {
            items: &ITEMS[..1],
            ..details(Form::Domestic)
        },
        details(Form::Withholding),
    ] {
        let mut out = Vec::new();
        assert!(
            Print::from_approval(&doc, invalid)
                .write_to(Paper::Roll58, &mut out)
                .is_err()
        );
        assert!(out.is_empty());
    }
    for (code, form) in [
        (
            19,
            Form::Export {
                destination: "",
                customer_id: "X",
            },
        ),
        (
            195,
            Form::Tourism {
                residence: "X",
                travel_document: "Y",
                refund_index: 0,
            },
        ),
        (201, credit(Account::Cbu("123"))),
        (201, credit(Account::Alias(""))),
    ] {
        assert!(
            Print::from_approval(&document(code), details(form))
                .render(Paper::A4)
                .is_err()
        );
    }
}

#[test]
fn historical_m_is_preserved_through_the_archive_path_only() {
    let current = document(51);
    let old = Document::new(DocumentData {
        issue_date: "2025-11-30",
        ..current.data()
    })
    .unwrap();
    let profile = details(Form::Withholding);
    Print::from_approval(&current, profile)
        .render(Paper::A4)
        .unwrap();
    assert_eq!(
        Print::from_approval(&old, profile).render(Paper::A4),
        Err(Error::Field("form"))
    );
    let stored = Print::new(&old, "Synthetic seller")
        .lines(&["FACTURA M"])
        .render(Paper::A4)
        .unwrap();
    let archive = ArchivedPdf::from_trusted(&old, &stored).unwrap();
    let mut out = Vec::new();
    assert_eq!(archive.reprint_to(&current, &mut out), Err(Error::Archive));
    assert!(out.is_empty());
    archive.reprint_to(&old, &mut out).unwrap();
    assert_eq!(out, stored);
    assert_eq!(count(&out, b"FACTURA M"), 1);
    assert!(ArchivedPdf::from_trusted(&old, &stored[..stored.len() / 2]).is_err());
    assert!(!format!("{archive:?} {profile:?}").contains("Synthetic"));
}

#[test]
fn a_short_footer_never_strands_the_qr_on_its_own_page() {
    let doc = document(11);
    // A4 holds 32 wrapped rows. Five header rows, 24 disclosures and
    // three authorization rows fill the page before a one-row footer.
    let pdf = Print::new(&doc, "Seller")
        .lines(&["Text"; 24])
        .footer("End")
        .render(Paper::A4)
        .unwrap();
    let total = pdf.windows(9).position(|w| w == b"TOTAL PES").unwrap();
    let qr = pdf.windows(6).position(|w| w == b"/QR Do").unwrap();
    let last_page = &pdf[total..qr];
    assert_eq!(count(last_page, b"endstream"), 0);
    assert_eq!(count(last_page, b"CAE 00000000000001"), 1);
    assert_eq!(count(last_page, b"(End)"), 1);
    assert_eq!(count(&pdf, b"Hoja "), 2);
}

#[test]
fn margins_and_long_discounts_reflow_without_splitting_the_final_amounts() {
    let doc = document(6);
    let description = "Descuento por ajuste de cantidad y precio ".repeat(75);
    let items = [
        ITEMS[0],
        Item {
            description: &description,
            ..ITEMS[1]
        },
    ];
    for (paper, minimum, maximum) in [
        (Paper::Roll58, 5, 8),
        (Paper::Roll80, 4, 14),
        (Paper::A4, 12, 20),
    ] {
        let job = Print::from_approval(
            &doc,
            Details {
                items: &items,
                ..details(Form::Domestic)
            },
        );
        for margin in [minimum, maximum] {
            let bytes = job.clone().margin_mm(margin).render(paper).unwrap();
            assert!(count(&bytes, b"Hoja ") > 1);
            assert_eq!(count(&bytes, b"-21.00"), 1);
            assert_eq!(count(&bytes, b"/QR Do"), 1);
            assert_eq!(count(&bytes, b"/Subtype /Image"), 1);
            assert_eq!(count(&bytes, b"/BaseFont /Courier"), 2);
            assert!(bytes.len() < 64 * 1024);
        }
        for margin in [minimum - 1, maximum + 1] {
            assert_eq!(
                job.clone().margin_mm(margin).render(paper),
                Err(Error::Margin)
            );
        }
    }
}

#[test]
fn class_a_notes_receipts_and_settlements_keep_their_authorized_legend() {
    use arca_rs_pdf::Legend::{DeclaredAccount, Ordinary, Withholding};
    let sale = document(60);
    let withheld = document(51);
    for (code, form, expected) in [
        (
            4,
            Form::Receipt {
                legend: DeclaredAccount,
            },
            "PAGO EN CBU",
        ),
        (9, Form::Receipt { legend: Ordinary }, "RECIBO B"),
        (15, Form::Receipt { legend: Ordinary }, "RECIBO C"),
        (
            54,
            Form::Receipt {
                legend: Withholding,
            },
            "RECIBO A",
        ),
        (
            60,
            Form::Settlement {
                legend: Ordinary,
                reference: "TEST",
            },
            "Referencia TEST",
        ),
        (
            61,
            Form::Settlement {
                legend: Ordinary,
                reference: "TEST",
            },
            "Referencia TEST",
        ),
        (
            63,
            Form::Settlement {
                legend: DeclaredAccount,
                reference: "TEST",
            },
            "PAGO EN CBU",
        ),
        (
            64,
            Form::Settlement {
                legend: Ordinary,
                reference: "TEST",
            },
            "Referencia TEST",
        ),
        (
            2,
            Form::ClassANote {
                legend: DeclaredAccount,
                original: &sale,
            },
            "PAGO EN CBU",
        ),
        (
            3,
            Form::ClassANote {
                legend: Ordinary,
                original: &sale,
            },
            "Asociado 060",
        ),
        (
            52,
            Form::ClassANote {
                legend: Withholding,
                original: &withheld,
            },
            "Asociado 051",
        ),
        (
            53,
            Form::ClassANote {
                legend: Withholding,
                original: &withheld,
            },
            "SUJETA A",
        ),
    ] {
        let pdf = Print::from_approval(&document(code), details(form))
            .render(Paper::A4)
            .unwrap();
        // pdf-writer uses hex strings for WinAnsi rows with accented letters.
        use std::fmt::Write;
        let hex = expected.bytes().fold(String::new(), |mut encoded, byte| {
            write!(encoded, "{byte:02X}").unwrap();
            encoded
        });
        assert_eq!(
            count(&pdf, expected.as_bytes()) + count(&pdf, hex.as_bytes()),
            1,
            "code {code}"
        );
        assert_eq!(count(&pdf, b"/QR Do"), 1);
    }
    let old = Document::new(DocumentData {
        issue_date: "20251130",
        ..withheld.data()
    })
    .unwrap();
    for (code, form) in [
        (54, Form::Receipt { legend: Ordinary }),
        (
            61,
            Form::Settlement {
                legend: DeclaredAccount,
                reference: "X",
            },
        ),
        (
            60,
            Form::Settlement {
                legend: Ordinary,
                reference: " ",
            },
        ),
        (
            53,
            Form::ClassANote {
                legend: Withholding,
                original: &old,
            },
        ),
        (
            53,
            Form::ClassANote {
                legend: Withholding,
                original: &sale,
            },
        ),
        (
            3,
            Form::ClassANote {
                legend: DeclaredAccount,
                original: &withheld,
            },
        ),
    ] {
        assert!(
            Print::from_approval(&document(code), details(form))
                .render(Paper::A4)
                .is_err()
        );
    }
    let note = document(3);
    assert!(
        Print::from_approval(&note, details(Form::Note { original: &note }))
            .render(Paper::A4)
            .is_err()
    );
}

#[test]
fn e_and_t_notes_include_their_commercial_identity_and_verified_link() {
    let export = document(19);
    let tourism = document(195);
    for (code, form, label) in [
        (
            20,
            Form::ExportNote {
                original: &export,
                destination: "Example",
                customer_id: "TEST",
            },
            "Destino Example",
        ),
        (
            21,
            Form::ExportNote {
                original: &export,
                destination: "Example",
                customer_id: "TEST",
            },
            "ID del cliente TEST",
        ),
        (
            196,
            Form::TourismNote {
                original: &tourism,
                residence: "Example",
                travel_document: "TEST",
                refund_index: Some(1),
            },
            "REINTEGRO IVA",
        ),
        (
            197,
            Form::TourismNote {
                original: &tourism,
                residence: "Example",
                travel_document: "TEST",
                refund_index: None,
            },
            "Residencia Example",
        ),
    ] {
        for paper in MEDIA {
            let excess = [Item {
                description: "Excedente",
                hundredths: 10000,
            }];
            let mut details = details(form);
            if code == 197 {
                details.items = &excess;
            }
            let pdf = Print::from_approval(&document(code), details)
                .render(paper)
                .unwrap();
            assert_eq!(count(&pdf, label.as_bytes()), 1);
            assert_eq!(count(&pdf, b"Asociado"), 1);
            assert_eq!(count(&pdf, b"REINTEGRO IVA"), usize::from(code == 196));
        }
    }
    let invalid = Form::TourismNote {
        original: &tourism,
        residence: "Example",
        travel_document: "TEST",
        refund_index: Some(3),
    };
    assert!(
        Print::from_approval(&document(196), details(invalid))
            .render(Paper::A4)
            .is_err()
    );
}

#[test]
fn payment_checks_preserve_leading_zeros_and_fail_before_writing() {
    let d = document(201);
    let bank = Account::Cbu("0000001700000000000017");
    let bytes = Print::from_approval(&d, details(credit(bank)))
        .render(Paper::A4)
        .unwrap();
    assert_eq!(count(&bytes, b"0000001700000000000017"), 1);
    for invalid in [
        Account::Cbu("0000001600000000000017"),
        Account::Cbu("0000001700000000000016"),
        Account::Cbu("0000000000000000000000"),
        Account::Alias("SHORT"),
        Account::Alias("DEMO ALIAS"),
        Account::Alias("...................."),
        Account::Alias("TOO.LONG.TO.USE.THIS.ALIAS"),
    ] {
        let mut out = Vec::new();
        assert!(
            Print::from_approval(&d, details(credit(invalid)))
                .write_to(Paper::A4, &mut out)
                .is_err()
        );
        assert!(out.is_empty());
    }
    let buyer_missing = Document::new(DocumentData {
        recipient: None,
        ..d.data()
    })
    .unwrap();
    let credit_note = Document::new(DocumentData {
        recipient: None,
        ..document(203).data()
    })
    .unwrap();
    assert!(
        Print::from_approval(
            &credit_note,
            details(Form::Note {
                original: &buyer_missing
            })
        )
        .render(Paper::A4)
        .is_err()
    );
}

#[test]
fn credit_invoice_adjustments_distinguish_ordinary_notes_from_full_annulment() {
    use arca_rs_pdf::Adjustment;
    for (source, debit, credit) in [(201, 202, 203), (206, 207, 208), (211, 212, 213)] {
        let original = document(source);
        let form = |adjustment| Form::CreditInvoiceNote {
            original: &original,
            adjustment,
        };
        let partial = Document::new(DocumentData {
            amount: "50",
            ..document(credit).data()
        })
        .unwrap();
        let annulment = details(form(Adjustment::FullAnnulment));
        let pdf = Print::from_approval(&document(credit), annulment)
            .render(Paper::A4)
            .unwrap();
        assert_eq!(count(&pdf, b"Asociado"), 1);
        let pdf = Print::from_approval(&document(debit), details(form(Adjustment::Ordinary)))
            .render(Paper::A4)
            .unwrap();
        assert_eq!(count(&pdf, b"Ajuste ordinario"), 1);
        for wrong in [document(debit), partial] {
            assert_eq!(
                Print::from_approval(&wrong, annulment).render(Paper::A4),
                Err(Error::Field("full annulment"))
            );
        }
    }
}

#[test]
fn domestic_notes_keep_each_reference_and_date_together_on_every_copy() {
    use arca_rs_pdf::{Association, Legend};
    let original = document(1);
    let originals = (1..=42)
        .map(|number| {
            Document::new(DocumentData {
                voucher_number: number,
                ..original.data()
            })
            .unwrap()
        })
        .collect::<Vec<_>>();
    let doc = document(3);
    let association = Association::Originals(&originals);
    assert_eq!(format!("{association:?}"), "Association([redacted])");
    let form = Form::DomesticNote {
        legend: Legend::DeclaredAccount,
        association,
    };
    for paper in MEDIA {
        let pdf = Print::from_approval(&doc, details(form))
            .copies(Copies::Duplicate)
            .render(paper)
            .unwrap();
        assert_eq!(count(&pdf, b"Asociado 001"), 84);
        assert_eq!(count(&pdf, b"Fecha original 2026-12-01"), 84);
        assert_eq!(count(&pdf, b"/QR Do"), 2);
        assert!(count(&pdf, b"Hoja ") > 2);
        let mut last = 0;
        for index in 1..=42 {
            let key = format!("Asociado 001 00001-{index:08}");
            let start = pdf
                .windows(key.len())
                .position(|w| w == key.as_bytes())
                .unwrap();
            assert!(start > last);
            last = start;
            let tail = &pdf[start..];
            let date = tail
                .windows(b"Fecha original".len())
                .position(|w| w == b"Fecha original")
                .unwrap();
            assert_eq!(count(&tail[..date], b"endstream"), 0);
        }
    }
}

#[test]
fn all_domestic_originals_must_be_unique_eligible_and_bound_to_the_authorized_note() {
    use arca_rs_pdf::{Association, Legend};
    let d = document(2);
    let first = document(1);
    let validate = |originals: &[Document]| {
        let form = Form::DomesticNote {
            legend: Legend::Ordinary,
            association: Association::Originals(originals),
        };
        let mut output = Vec::new();
        let result = Print::from_approval(&d, details(form)).write_to(Paper::Roll58, &mut output);
        if result.is_err() {
            assert!(output.is_empty());
        }
        result
    };
    validate(&[document(1), document(60), document(63)]).unwrap();
    assert!(validate(&[]).is_err());
    for wrong in [
        document(1),
        document(2),
        document(6),
        document(51),
        Document::new(DocumentData {
            authorization: Authorization::Cae("00000000000002"),
            ..first.data()
        })
        .unwrap(),
        Document::new(DocumentData {
            voucher_number: 8,
            recipient: None,
            ..first.data()
        })
        .unwrap(),
        Document::new(DocumentData {
            voucher_number: 8,
            currency: "DOL",
            ..first.data()
        })
        .unwrap(),
        Document::new(DocumentData {
            voucher_number: 8,
            issue_date: "20261202",
            ..first.data()
        })
        .unwrap(),
    ] {
        assert!(validate(&[document(1), wrong]).is_err());
    }
    let old = Document::new(DocumentData {
        issue_date: "20251130",
        ..document(51).data()
    })
    .unwrap();
    for (source, ok) in [(old, false), (document(51), true)] {
        let form = Form::DomesticNote {
            legend: Legend::Withholding,
            association: Association::Originals(std::slice::from_ref(&source)),
        };
        assert_eq!(
            Print::from_approval(&document(52), details(form))
                .render(Paper::A4)
                .is_ok(),
            ok
        );
    }
}

#[test]
fn wsfe_period_is_inclusive_and_cannot_replace_specialized_note_references() {
    use arca_rs_pdf::{Association, Legend};
    let render = |code, legend, start, end| {
        let form = Form::DomesticNote {
            legend,
            association: Association::Period { start, end },
        };
        Print::from_approval(&document(code), details(form)).render(Paper::Roll58)
    };
    for code in [2, 3, 7, 8, 12, 13, 52, 53] {
        let legend = if code >= 52 {
            Legend::Withholding
        } else {
            Legend::Ordinary
        };
        let pdf = render(code, legend, "2024-02-29", "20261201").unwrap();
        assert_eq!(count(&pdf, b"Desde 2024-02-29"), 1);
        assert_eq!(count(&pdf, b"Hasta 2026-12-01"), 1);
        assert_eq!(count(&pdf, b"Asociado "), 0);
        assert_eq!(count(&pdf, b"/QR Do"), 1);
    }
    render(2, Legend::DeclaredAccount, "20060102", "20060102").unwrap();
    for (start, end) in [
        ("20060101", "20060102"),
        ("20260229", "20260401"),
        ("20261201", "20261130"),
        ("20261201", "20261202"),
        ("", "20261201"),
    ] {
        assert!(render(8, Legend::Ordinary, start, end).is_err());
    }
    for code in [
        1, 6, 11, 19, 20, 21, 52, 53, 195, 196, 197, 201, 202, 203, 207, 208, 212, 213,
    ] {
        assert!(render(code, Legend::Ordinary, "20261101", "20261130").is_err());
    }
    assert!(render(7, Legend::DeclaredAccount, "20261101", "20261130").is_err());
}
