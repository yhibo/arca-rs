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
