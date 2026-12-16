//! Offline print contracts. Identification is from ARCA's public QR v1 example.
use arca_rs_documents::{Authorization, Document, DocumentData, Recipient};
use arca_rs_pdf::{
    Paper,
    invoice::{Invoice, Row, Status, recipient_label},
};

const MEDIA: [Paper; 3] = [Paper::A4, Paper::Roll58, Paper::Roll80];
const CUSTOMER: Recipient = Recipient {
    document_type: 80,
    document_number: 20_000_000_001,
};
const EXPIRES: &str = "20201023";

fn document() -> Document {
    Document::new(DocumentData {
        issuer_cuit: "30000000007",
        issue_date: "2020-10-13",
        point_of_sale: 10,
        voucher_type: 1,
        voucher_number: 94,
        amount: "12100",
        currency: "DOL",
        exchange_rate: "65",
        recipient: Some(CUSTOMER),
        authorization: Authorization::Cae("70417054367476"),
    })
    .unwrap()
}

fn invoice() -> Invoice {
    Invoice {
        issuer_cuit: "30000000007".into(),
        issuer_name: "Imprenta".into(),
        issue_date: "20201013".into(),
        point_of_sale: 10,
        title: "Factura".into(),
        class: "A".into(),
        voucher_type: 1,
        number: 94,
        customer_id: recipient_label(CUSTOMER),
        customer_name: "Comprador".into(),
        total: "12100.00".into(),
        currency: "DOL".into(),
        exchange_rate: "65.0000".into(),
        items: vec![Row {
            description: "Papel".into(),
            quantity: "2500".into(),
            unit: "u.".into(),
            unit_price: "4".into(),
            tax: "21 %".into(),
            amount: "10000".into(),
        }],
        totals: vec![
            ("Neto".into(), "10000".into()),
            ("IVA 21 %".into(), "2100".into()),
        ],
        ..Invoice::default()
    }
}

fn count(bytes: &[u8], needle: &[u8]) -> usize {
    bytes.windows(needle.len()).filter(|w| *w == needle).count()
}

#[test]
fn drafts_cannot_show_an_authorization_and_only_production_is_an_original() {
    let doc = document();
    let i = invoice();
    for paper in MEDIA {
        let draft = i.render(paper, Status::Draft).unwrap();
        assert_eq!(count(&draft, b"/QR"), 0);
        assert!(count(&draft, b"BORRADOR") >= 1);
        for state in [
            Status::Sample {
                document: &doc,
                expires: EXPIRES,
            },
            Status::Homologation {
                document: &doc,
                expires: EXPIRES,
            },
            Status::Production {
                document: &doc,
                expires: EXPIRES,
            },
        ] {
            let pdf = i.render(paper, state).unwrap();
            let live = matches!(state, Status::Production { .. });
            assert_eq!(count(&pdf, b"ORIGINAL") > 0, live);
            assert_eq!(count(&pdf, b"SIN VALIDEZ FISCAL") > 0, !live);
            for marker in [
                b"/QR Do".as_slice(),
                b"70417054367476",
                b"23/10/2020",
                b"12.100,00",
                b"2.500",
            ] {
                assert_eq!(count(&pdf, marker), 1, "missing {marker:?} on {paper:?}");
            }
            assert!(!format!("{state:?} {i:?} {:?}", i.items).contains("Papel"));
            assert!(!format!("{state:?} {i:?}").contains("70417054367476"));
        }
    }
}

#[test]
fn reject_mismatched_qr_identity_amount_or_dates() {
    let doc = document();
    let state = Status::Sample {
        document: &doc,
        expires: EXPIRES,
    };
    for bad in [
        Invoice {
            total: "12100.01".into(),
            ..invoice()
        },
        Invoice {
            number: 95,
            ..invoice()
        },
        Invoice {
            customer_id: "CUIL 20-00000000-1".into(),
            ..invoice()
        },
        Invoice {
            customer_id: "".into(),
            ..invoice()
        },
        Invoice {
            class: "C".into(),
            ..invoice()
        },
        Invoice {
            exchange_rate: "65.01".into(),
            ..invoice()
        },
        Invoice {
            issue_date: "20201012".into(),
            ..invoice()
        },
        Invoice {
            activity_start: "20201014".into(),
            ..invoice()
        },
    ] {
        assert!(bad.render(Paper::A4, state).is_err());
    }
    for expires in ["20201012", "20210229", "20200431", "2020ñ912"] {
        assert!(
            invoice()
                .render(
                    Paper::Roll58,
                    Status::Homologation {
                        document: &doc,
                        expires
                    }
                )
                .is_err()
        );
    }
    let mut draft = invoice();
    draft.issue_date = "20200229".into();
    assert!(draft.render(Paper::A4, Status::Draft).is_ok());
    draft.items[0].description = "No imprimible\n".into();
    assert!(draft.render(Paper::A4, Status::Draft).is_err());
}

#[test]
fn pagination_repeats_identity_and_keeps_a_single_legible_footer() {
    let doc = document();
    let mut i = invoice();
    i.items = vec![
        Row {
            description: "Papel satinado de gran formato con acabado brillante".into(),
            amount: "100".into(),
            quantity: "25".into(),
            ..i.items[0].clone()
        };
        100
    ];
    i.notes = vec!["X".repeat(420)];
    for paper in MEDIA {
        let result = i
            .render(
                paper,
                Status::Sample {
                    document: &doc,
                    expires: EXPIRES,
                },
            )
            .unwrap();
        let pages = count(&result, b"/Type /Page\n");
        assert!(pages > 1);
        assert_eq!(count(&result, b"Papel"), 100);
        assert!(count(&result, b"EJEMPLO") >= pages);
        if paper == Paper::A4 {
            assert_eq!(count(&result, b"Imprenta"), pages);
        }
        assert_eq!(count(&result, b"/QR Do"), 1);
        let last = result
            .windows(b"/Type /Page\n".len())
            .rposition(|s| s == b"/Type /Page\n")
            .expect("last page object");
        assert_eq!(count(&result[last..], b"70417054367476"), 1);
    }
}
