//! Offline QR contract tests. Only public reference and synthetic data.
use arca_rs_documents::{Authorization, Document, DocumentData, Error, Recipient};
use proptest::prelude::*;

// ARCA, "Especificaciones del QR incluido en las facturas electrónicas", v1, p. 2.
// https://www.arca.gob.ar/fe/qr/documentos/QRespecificaciones.pdf
const EXAMPLE: DocumentData<'static> = DocumentData {
    issue_date: "2020-10-13",
    issuer_cuit: "30000000007",
    point_of_sale: 10,
    voucher_type: 1,
    voucher_number: 94,
    amount: "12100.00",
    currency: "DOL",
    exchange_rate: "65",
    recipient: Some(Recipient {
        document_type: 80,
        document_number: 20_000_000_001,
    }),
    authorization: Authorization::Cae("70417054367476"),
};

const EXAMPLE_JSON: &str = concat!(
    r#"{"ver":1,"fecha":"2020-10-13","cuit":30000000007,"ptoVta":10,"tipoCmp":1,"nroCmp":94,"#,
    r#""importe":12100,"moneda":"DOL","ctz":65,"tipoDocRec":80,"nroDocRec":20000000001,"#,
    r#""tipoCodAut":"E","codAut":70417054367476}"#,
);
const EXAMPLE_BASE64: &str = concat!(
    "eyJ2ZXIiOjEsImZlY2hhIjoiMjAyMC0xMC0xMyIsImN1",
    "aXQiOjMwMDAwMDAwMDA3LCJwdG9WdGEiOjEwLCJ0aXBvQ21wIjoxLCJucm9DbXAiO",
    "jk0LCJpbXBvcnRlIjoxMjEwMCwibW9uZWRhIjoiRE9MIiwiY3R6Ijo2NSwidGlwb0RvY1JlYyI",
    "6ODAsIm5yb0RvY1JlYyI6MjAwMDAwMDAwMDEsInRpcG9Db2RBdXQiOiJFIiwiY29kQXV",
    "0Ijo3MDQxNzA1NDM2NzQ3Nn0=",
);
const PREFIX: &str = "https://www.arca.gob.ar/fe/qr/?p=";

#[test]
fn matches_public_vector_byte_for_byte_and_updates_legacy_host() {
    let legacy = format!("https://www.afip.gob.ar/fe/qr/?p={EXAMPLE_BASE64}");
    let current = format!("{PREFIX}{EXAMPLE_BASE64}");
    let invoice = Document::new(EXAMPLE).unwrap();
    assert_eq!(invoice.qr_json(), EXAMPLE_JSON);
    assert_eq!(invoice.qr_url(), current);
    for qr in [&current, &legacy] {
        let parsed = Document::from_qr_url(qr).unwrap();
        assert_eq!(parsed.data(), EXAMPLE);
        assert_eq!(parsed.qr_url(), current);
    }
}

#[test]
fn maximum_width_decimals_and_twenty_digit_passport_preserve_every_digit() {
    // Independently encoded with Python's base64 and checked with decimal.Decimal.
    let qr = concat!(
        "https://www.arca.gob.ar/fe/qr/?p=",
        "eyJ2ZXIiOjEsImZlY2hhIjoiMjAyNC0wMi0yOSIsImN1aXQiOjMwMDAwMDAwMDA3LCJwdG9W",
        "dGEiOjk5OTk5LCJ0aXBvQ21wIjo5OTksIm5yb0NtcCI6OTk5OTk5OTksImltcG9ydGUiOjk5",
        "OTk5OTk5OTk5OTkuOTksIm1vbmVkYSI6IkRPTCIsImN0eiI6OTk5OTk5OTk5OTk5OS45OTk5",
        "OTksInRpcG9Eb2NSZWMiOjk0LCJucm9Eb2NSZWMiOjk5OTk5OTk5OTk5OTk5OTk5OTk5LCJ0",
        "aXBvQ29kQXV0IjoiQSIsImNvZEF1dCI6MTIzNDU2Nzg5MDEyM30=",
    );
    let input = DocumentData {
        issue_date: "2024-02-29",
        point_of_sale: 99_999,
        voucher_type: 999,
        voucher_number: 99_999_999,
        amount: "9999999999999.99",
        exchange_rate: "9999999999999.999999",
        recipient: Some(Recipient {
            document_type: 94,
            document_number: 99_999_999_999_999_999_999,
        }),
        authorization: Authorization::Caea("01234567890123"),
        ..EXAMPLE
    };
    let invoice = Document::new(input).unwrap();
    assert_eq!(invoice.qr_url(), qr);
    assert_eq!(Document::from_qr_url(qr).unwrap().data(), input);
}

#[test]
fn normalizes_wsfe_input_and_omits_inapplicable_recipient_fields() {
    let invoice = Document::new(DocumentData {
        issue_date: "20240229",
        amount: "00010.5",
        currency: "PES",
        exchange_rate: "01.000000",
        recipient: None,
        ..EXAMPLE
    })
    .unwrap();
    let expected = concat!(
        r#"{"ver":1,"fecha":"2024-02-29","cuit":30000000007,"ptoVta":10,"tipoCmp":1,"#,
        r#""nroCmp":94,"importe":10.5,"moneda":"PES","ctz":1,"tipoCodAut":"E","codAut":70417054367476}"#,
    );
    assert_eq!(invoice.qr_json(), expected);
    let parsed = Document::from_qr_json(expected).unwrap();
    assert_eq!(parsed.data().amount, "10.50");
    assert_eq!(parsed.data().exchange_rate, "1");
    assert_eq!(parsed, invoice);
}

#[test]
fn explicit_unidentified_recipient_survives_round_trip() {
    let input = DocumentData {
        recipient: Some(Recipient {
            document_type: 99,
            document_number: 0,
        }),
        ..EXAMPLE
    };
    let qr = Document::new(input).unwrap().qr_url();
    assert_eq!(Document::from_qr_url(&qr).unwrap().data(), input);
}

#[test]
fn separate_display_and_wire_forms_for_authorization_and_exact_decimals() {
    let input = DocumentData {
        authorization: Authorization::Cae("00000000000001"),
        amount: "0.01",
        currency: "060",
        exchange_rate: "0.000001",
        ..EXAMPLE
    };
    let invoice = Document::new(input).unwrap();
    let json = invoice.qr_json();
    assert!(json.ends_with(r#""tipoCodAut":"E","codAut":1}"#));
    assert!(json.contains(r#""importe":0.01,"moneda":"060","ctz":0.000001"#));
    assert_eq!(Document::from_qr_json(&json).unwrap().data(), input);
}

#[test]
fn rejects_malformed_or_impossible_dates_and_non_ascii_digits_without_panicking() {
    for issue_date in [
        "",
        "20230229",
        "2024-02-30",
        "2024-13-01",
        "2024-00-01",
        "2024-01-00",
        "0000-01-01",
        "24-01-01",
        "+0240101",
        "2024/01/01",
        "202é010",
        "202é01-01",
        "2024-01-01Z",
        "2024-01-01 ",
    ] {
        assert_eq!(
            Document::new(DocumentData {
                issue_date,
                ..EXAMPLE
            }),
            Err(Error::Invalid("fecha"))
        );
    }
}

#[test]
fn checks_tax_id_checksum_code_width_and_number_ranges() {
    for issuer_cuit in [
        "30000000000",
        "3000000007",
        "03000000007",
        "00000000000",
        "30-00000000-7",
        "3000000000a",
    ] {
        assert_eq!(
            Document::new(DocumentData {
                issuer_cuit,
                ..EXAMPLE
            }),
            Err(Error::Invalid("cuit"))
        );
    }
    for code in [
        "",
        "00000000000000",
        "0123456789012",
        "012345678901234",
        "01234567A90123",
    ] {
        for authorization in [Authorization::Cae(code), Authorization::Caea(code)] {
            assert_eq!(
                Document::new(DocumentData {
                    authorization,
                    ..EXAMPLE
                }),
                Err(Error::Invalid("codAut"))
            );
        }
    }
    for point_of_sale in [0, 100_000] {
        assert_eq!(
            Document::new(DocumentData {
                point_of_sale,
                ..EXAMPLE
            }),
            Err(Error::Invalid("ptoVta"))
        );
    }
    for voucher_type in [0, 1000] {
        assert_eq!(
            Document::new(DocumentData {
                voucher_type,
                ..EXAMPLE
            }),
            Err(Error::Invalid("tipoCmp"))
        );
    }
    for voucher_number in [0, 100_000_000] {
        assert_eq!(
            Document::new(DocumentData {
                voucher_number,
                ..EXAMPLE
            }),
            Err(Error::Invalid("nroCmp"))
        );
    }
}

#[test]
fn validates_numbers_by_document_type() {
    for (document_type, document_number) in [
        (80, 20_000_000_002),
        (86, 20_000_000_002),
        (87, 1234),
        (99, 1),
        (96, 0),
        (94, 100_000_000_000_000_000_000),
        (94, u128::MAX),
    ] {
        let recipient = Some(Recipient {
            document_type,
            document_number,
        });
        assert_eq!(
            Document::new(DocumentData {
                recipient,
                ..EXAMPLE
            }),
            Err(Error::Invalid("nroDocRec"))
        );
    }
    let recipient = Some(Recipient {
        document_type: 100,
        document_number: 1,
    });
    assert_eq!(
        Document::new(DocumentData {
            recipient,
            ..EXAMPLE
        }),
        Err(Error::Invalid("tipoDocRec"))
    );
}

#[test]
fn rejects_overflow_rounding_ambiguous_syntax_and_invalid_rates() {
    for value in [
        "",
        "+1",
        "-1",
        "1e3",
        "1,00",
        ".2",
        "1.",
        " 1",
        "1 000",
        "١",
        "NaN",
        "1.1.1",
        "10000000000000",
    ] {
        assert_eq!(
            Document::new(DocumentData {
                amount: value,
                ..EXAMPLE
            }),
            Err(Error::Invalid("importe"))
        );
        assert_eq!(
            Document::new(DocumentData {
                exchange_rate: value,
                ..EXAMPLE
            }),
            Err(Error::Invalid("ctz"))
        );
    }
    for amount in ["0.001", "1.000"] {
        assert_eq!(
            Document::new(DocumentData { amount, ..EXAMPLE }),
            Err(Error::Invalid("importe"))
        );
    }
    for exchange_rate in ["0", "0.000000", "0.0000001", "1.0000000"] {
        assert_eq!(
            Document::new(DocumentData {
                exchange_rate,
                ..EXAMPLE
            }),
            Err(Error::Invalid("ctz"))
        );
    }
    for currency in ["PE", "PESO", "PÉ", "pes", "P S", "D\"L", "P\\S"] {
        assert_eq!(
            Document::new(DocumentData {
                currency,
                ..EXAMPLE
            }),
            Err(Error::Invalid("moneda"))
        );
    }
    for exchange_rate in ["1.000001", "0.999999"] {
        assert_eq!(
            Document::new(DocumentData {
                currency: "PES",
                exchange_rate,
                ..EXAMPLE
            }),
            Err(Error::Invalid("ctz"))
        );
    }
}

#[test]
fn refuses_unknown_or_ambiguous_json_fields_and_wrong_types() {
    for (before, after) in [
        (r#""ver":1"#, r#""ver":2"#),
        (r#""ver":1"#, r#""ver":1,"ver":1"#),
        (r#""ver":1"#, r#""ver":1,"other":1"#),
        (r#""ver":1,"#, ""),
        ("2020-10-13", "20201013"),
        ("30000000007", r#""30000000007""#),
        ("12100", r#""12100""#),
        ("12100", "12100.0001"),
        ("12100", "1.21e4"),
        ("12100", "null"),
        ("12100", "{}"),
        (r#""ctz":65"#, r#""ctz":"65""#),
        (r#""tipoDocRec":80,"#, ""),
        (r#""nroDocRec":20000000001,"#, ""),
        (r#""tipoDocRec":80"#, r#""tipoDocRec":null"#),
        ("20000000001", "null"),
        (
            r#""tipoDocRec":80,"nroDocRec":20000000001"#,
            r#""tipoDocRec":null,"nroDocRec":null"#,
        ),
        (r#""E""#, r#""CAE""#),
        ("70417054367476", "0"),
        ("70417054367476", "170417054367476"),
        ("70417054367476", r#""70417054367476""#),
    ] {
        let input = EXAMPLE_JSON.replacen(before, after, 1);
        assert!(Document::from_qr_json(&input).is_err(), "accepted {after}");
    }
    let positional =
        r#"[1,"2020-10-13",30000000007,10,1,94,12100,"DOL",65,80,20000000001,"E",70417054367476]"#;
    for json in [positional, "", "{}", "[]", &format!("{EXAMPLE_JSON}{{}}")] {
        assert_eq!(Document::from_qr_json(json), Err(Error::Json));
    }
}

#[test]
fn rejects_other_origins_bad_encoding_trailing_parameters_and_oversized_inputs() {
    for origin in [
        "http://www.arca.gob.ar/fe/qr/?p=",
        "https://www.arca.gob.ar.invalid/fe/qr/?p=",
        "https://www.arca.gob.ar@invalid.example/fe/qr/?p=",
        "https://www.arca.gob.ar/fe/qr?p=",
    ] {
        assert_eq!(
            Document::from_qr_url(&format!("{origin}{EXAMPLE_BASE64}")),
            Err(Error::Url)
        );
    }
    for payload in [
        "%%%=",
        "/w==",
        "e30=",
        EXAMPLE_BASE64.trim_end_matches('='),
        &format!("{EXAMPLE_BASE64}&x=1"),
        &format!("{EXAMPLE_BASE64}#extra"),
    ] {
        assert!(Document::from_qr_url(&format!("{PREFIX}{payload}")).is_err());
    }
    assert_eq!(
        Document::from_qr_json(&" ".repeat(2049)),
        Err(Error::TooLarge)
    );
    assert_eq!(
        Document::from_qr_url(&format!("{PREFIX}{}", "A".repeat(4096))),
        Err(Error::TooLarge)
    );
}

#[test]
fn protects_details_in_debug_and_errors() {
    let invoice = Document::new(EXAMPLE).unwrap();
    let json = EXAMPLE_JSON.replace("12100", r#""untrusted input""#);
    let error = Document::from_qr_json(&json).unwrap_err();
    let output = format!(
        "{invoice:?} {EXAMPLE:?} {:?} {:?} {error:?} {error}",
        EXAMPLE.recipient, EXAMPLE.authorization
    );
    for value in [
        "untrusted input",
        "30000000007",
        "20000000001",
        "70417054367476",
        "12100",
        "2020-10-13",
    ] {
        assert!(!output.contains(value));
    }
}

proptest! {
    #[test]
    fn preserves_digits_across_full_numeric_ranges(
        cents in 0..=999_999_999_999_999u64,
        millionths in 1..=9_999_999_999_999_999_999u64,
        number in 1..=99_999_999_999_999_999_999u128,
        code in 1..=99_999_999_999_999u64,
    ) {
        let amount = format!("{}.{:02}", cents / 100, cents % 100);
        let rate = format!("{}.{:06}", millionths / 1_000_000, millionths % 1_000_000);
        let authorization = format!("{code:014}");
        let invoice = Document::new(DocumentData {
            amount: &amount,
            exchange_rate: &rate,
            recipient: Some(Recipient { document_type: 94, document_number: number }),
            authorization: Authorization::Caea(&authorization),
            ..EXAMPLE
        }).unwrap();
        let received = Document::from_qr_url(&invoice.qr_url()).unwrap();
        let data = received.data();
        prop_assert_eq!(data.amount, &amount);
        prop_assert_eq!(data.exchange_rate, rate.trim_end_matches('0').trim_end_matches('.'));
        prop_assert_eq!(data.recipient.unwrap().document_number, number);
        prop_assert_eq!(data.authorization, Authorization::Caea(&authorization));
    }
}
