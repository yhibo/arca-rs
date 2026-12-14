//! Synthetic WSCDC reads and replies. No network or credentials.
use arca_rs::{
    Nillable::{Nil, Value},
    services::wscdc,
};
use arca_rs_checks::{Check, Error, Issue, Outcome, Report, Voucher};
use arca_rs_documents::{Authorization, Document, DocumentData, Recipient};

const CODE: &str = "00000000000001";
const IDENTIFIED: Recipient = Recipient {
    document_type: 80,
    document_number: 20_000_000_001,
};

fn manual() -> Voucher<'static> {
    Voucher {
        issuer_cuit: "30000000007",
        issue_date: "2025-02-28",
        point_of_sale: 21,
        voucher_type: 11,
        voucher_number: 42,
        currency: "PES",
        amount: "300.80",
        authorization_code: CODE,
        recipient: Some(IDENTIFIED),
    }
}

fn electronic(authorization: Authorization<'_>) -> DocumentData<'_> {
    DocumentData {
        issue_date: "20250228",
        issuer_cuit: "30000000007",
        point_of_sale: 21,
        voucher_type: 11,
        voucher_number: 42,
        amount: "300.80",
        currency: "PES",
        exchange_rate: "1",
        recipient: Some(IDENTIFIED),
        authorization,
    }
}

fn reply() -> wscdc::CmpResponse {
    wscdc::CmpResponse {
        cmp_resp: Some(wscdc::CmpDatos {
            cbte_modo: Some("CAI".into()),
            cuit_emisor: 30_000_000_007,
            pto_vta: 21,
            cbte_tipo: 11,
            cbte_nro: 42,
            cbte_fch: Some("20250228".into()),
            imp_total: "300.8".parse().expect("valid decimal"),
            cod_autorizacion: Some(CODE.into()),
            doc_tipo_receptor: Some("80".into()),
            doc_nro_receptor: Some("20000000001".into()),
            opcionales: None,
        }),
        resultado: Some("A".into()),
        fch_proceso: Some("20250301184830".into()),
        errors: None,
        observaciones: None,
        events: None,
    }
}

fn resolve(check: &Check, result: wscdc::CmpResponse) -> Result<Report, Error> {
    check.resolve(wscdc::ComprobanteConstatarResponse {
        comprobante_constatar_result: Some(result),
    })
}

#[test]
fn electronic_checks_preserve_authorization_mode_and_all_digits() -> Result<(), Error> {
    for (authorization, expected) in [
        (Authorization::Cae(CODE), "CAE"),
        (Authorization::Caea(CODE), "CAEA"),
    ] {
        let doc = Document::new(electronic(authorization)).expect("valid electronic voucher");
        let query = Check::from_document(&doc)?;
        let data = query.request().cmp_req.as_ref().expect("typed request");
        assert_eq!(data.cbte_modo.as_deref(), Some(expected));
        assert_eq!(data.cod_autorizacion.as_deref(), Some(CODE));
        assert_eq!(data.cbte_fch.as_deref(), Some("20250228"));
        assert_eq!(data.imp_total.as_str(), "300.80");
        let mut response = reply();
        response.cmp_resp.as_mut().expect("echo").cbte_modo = Some(expected.into());
        assert_eq!(resolve(&query, response)?.outcome(), Outcome::Authorized);
    }
    Ok(())
}

#[test]
fn valid_qr_data_can_still_exceed_the_ws_check_contract() {
    let base = electronic(Authorization::Cae(CODE));
    for (fields, expected) in [
        (
            DocumentData {
                currency: "DOL",
                exchange_rate: "1200",
                ..base
            },
            "currency",
        ),
        (
            DocumentData {
                point_of_sale: 99_999,
                ..base
            },
            "PtoVta",
        ),
        (
            DocumentData {
                issue_date: "20121231",
                ..base
            },
            "CbteFch",
        ),
        (
            DocumentData {
                recipient: Some(Recipient {
                    document_type: 94,
                    document_number: 100_000_000_000,
                }),
                ..base
            },
            "DocNroReceptor",
        ),
    ] {
        let doc = Document::new(fields).expect("valid for QR");
        assert!(matches!(Check::from_document(&doc),Err(Error::Invalid(field)) if field==expected));
    }
}

#[test]
fn manual_entry_rejects_invalid_fields_without_rounding_or_panic() -> Result<(), Error> {
    let base = manual();
    for (data, expected) in [
        (
            Voucher {
                issuer_cuit: "30000000008",
                ..base
            },
            "CuitEmisor",
        ),
        (
            Voucher {
                issue_date: "20250229",
                ..base
            },
            "CbteFch",
        ),
        (
            Voucher {
                issue_date: "2025-💻01",
                ..base
            },
            "CbteFch",
        ),
        (
            Voucher {
                point_of_sale: 0,
                ..base
            },
            "PtoVta",
        ),
        (
            Voucher {
                voucher_type: 1000,
                ..base
            },
            "CbteTipo",
        ),
        (
            Voucher {
                voucher_number: 100_000_000,
                ..base
            },
            "CbteNro",
        ),
        (
            Voucher {
                authorization_code: "00000000000000",
                ..base
            },
            "CodAutorizacion",
        ),
        (
            Voucher {
                authorization_code: "0000000000000X",
                ..base
            },
            "CodAutorizacion",
        ),
        (
            Voucher {
                currency: "DOL",
                ..base
            },
            "currency",
        ),
    ] {
        assert!(matches!(Check::cai(data),Err(Error::Invalid(field)) if field==expected));
    }
    for amount in [
        "",
        ".5",
        "1.",
        " 1",
        "+1",
        "-1",
        "0,20",
        "1.234",
        "1e3",
        "1..2",
        "10000000000000",
    ] {
        assert!(matches!(
            Check::cai(Voucher { amount, ..base }),
            Err(Error::Invalid("ImpTotal"))
        ));
    }
    let upper = Check::cai(Voucher {
        amount: "9999999999999.99",
        point_of_sale: 99_998,
        voucher_number: 99_999_999,
        issue_date: "20130101",
        ..base
    })?;
    assert_eq!(
        upper
            .request()
            .cmp_req
            .as_ref()
            .expect("request")
            .imp_total
            .as_str(),
        "9999999999999.99"
    );
    let zero = Check::cai(Voucher {
        amount: "0",
        ..base
    })?;
    assert_eq!(
        zero.request()
            .cmp_req
            .as_ref()
            .expect("request")
            .imp_total
            .as_str(),
        "0.00"
    );
    Ok(())
}

#[test]
fn recipient_rules_observe_class_and_strict_threshold() -> Result<(), Error> {
    let none = Voucher {
        recipient: None,
        ..manual()
    };
    let dni = Some(Recipient {
        document_type: 96,
        document_number: 1234,
    });
    for voucher_type in [1, 2, 3, 51, 52, 53, 201, 206, 211] {
        assert!(matches!(
            Check::cai(Voucher {
                voucher_type,
                ..none
            }),
            Err(Error::Invalid("DocTipoReceptor"))
        ));
        assert!(matches!(
            Check::cai(Voucher {
                voucher_type,
                recipient: dni,
                ..none
            }),
            Err(Error::Invalid("DocTipoReceptor"))
        ));
        Check::cai(Voucher {
            voucher_type,
            ..manual()
        })?;
    }
    for voucher_type in [6, 11, 30, 31, 37, 38, 41, 49, 91] {
        Check::cai(Voucher {
            voucher_type,
            amount: "10000000",
            ..none
        })?;
        assert!(matches!(
            Check::cai(Voucher {
                voucher_type,
                amount: "10000000.01",
                ..none
            }),
            Err(Error::Invalid("DocTipoReceptor"))
        ));
        Check::cai(Voucher {
            voucher_type,
            amount: "10000000.01",
            recipient: dni,
            ..none
        })?;
    }
    for document_type in [91, 94, 96] {
        Check::cai(Voucher {
            voucher_type: 195,
            recipient: Some(Recipient {
                document_type,
                document_number: 123,
            }),
            ..none
        })?;
    }
    assert!(matches!(
        Check::cai(Voucher {
            voucher_type: 197,
            recipient: Some(Recipient {
                document_type: 99,
                document_number: 0
            }),
            ..none
        }),
        Err(Error::Invalid("DocTipoReceptor"))
    ));
    for number in [0, 20_000_000_002] {
        assert!(matches!(
            Check::cai(Voucher {
                recipient: Some(Recipient {
                    document_type: 80,
                    document_number: number
                }),
                ..none
            }),
            Err(Error::Invalid("DocNroReceptor"))
        ));
    }
    Ok(())
}

#[test]
fn approval_requires_a_match_for_every_echoed_field() -> Result<(), Error> {
    let query = Check::cai(manual())?;
    assert_eq!(resolve(&query, reply())?.outcome(), Outcome::Authorized);
    type Mutation = (&'static str, fn(&mut wscdc::CmpDatos));
    let changes: &[Mutation] = &[
        ("CbteModo", |r| r.cbte_modo = Some("CAE".into())),
        ("CuitEmisor", |r| r.cuit_emisor += 1),
        ("PtoVta", |r| r.pto_vta += 1),
        ("CbteTipo", |r| r.cbte_tipo += 1),
        ("CbteNro", |r| r.cbte_nro += 1),
        ("CbteFch", |r| r.cbte_fch = None),
        ("ImpTotal", |r| {
            r.imp_total = "300.79".parse().expect("decimal")
        }),
        ("CodAutorizacion", |r| r.cod_autorizacion = Some("1".into())),
        ("DocTipoReceptor", |r| r.doc_tipo_receptor = None),
        ("DocNroReceptor", |r| r.doc_nro_receptor = Some("0".into())),
        ("Opcionales", |r| {
            r.opcionales = Some(wscdc::ArrayOfOpcional {
                opcional: vec![Nil],
            })
        }),
    ];
    for &(field, change) in changes {
        let mut result = reply();
        change(result.cmp_resp.as_mut().expect("echo"));
        assert_eq!(
            resolve(&query, result)?.outcome(),
            Outcome::Unconfirmed(Issue::Mismatch(field))
        );
    }
    Ok(())
}

#[test]
fn echo_total_uses_exact_decimal_equivalence_including_scientific_notation() -> Result<(), Error> {
    let query = Check::cai(manual())?;
    for (amount, matched) in [
        ("300.80", true),
        ("0300.8000", true),
        ("3.008E2", true),
        ("+30080e-2", true),
        ("300.8000000000000001", false),
        ("3.008E-2", false),
        ("1e2147483647", false),
        ("1e-2147483648", false),
        ("300.81", false),
        ("-300.8", false),
        ("10000000000000000000000", false),
    ] {
        let mut result = reply();
        result.cmp_resp.as_mut().expect("echo").imp_total = amount.parse().expect("wire decimal");
        assert_eq!(
            resolve(&query, result)?.outcome() == Outcome::Authorized,
            matched
        );
    }
    Ok(())
}

#[test]
fn diagnostics_are_preserved_and_never_promoted_to_an_unconditional_approval() -> Result<(), Error>
{
    let doc = Document::new(electronic(Authorization::Caea(CODE))).expect("valid document");
    let query = Check::from_document(&doc)?;
    let mut data = reply();
    data.cmp_resp.as_mut().expect("echo").cbte_modo = Some("CAEA".into());
    data.observaciones = Some(wscdc::ArrayOfObs {
        obs: vec![Value(wscdc::Obs {
            code: 200,
            msg: Some("pending".into()),
        })],
    });
    data.events = Some(wscdc::ArrayOfEvt {
        evt: vec![Value(wscdc::Evt {
            code: 1,
            msg: Some("service notice".into()),
        })],
    });
    let observed = resolve(&query, data.clone())?;
    assert_eq!(observed.outcome(), Outcome::Observed);
    assert!(matches!(observed.observations(),[Value(obs)] if obs.code==200));
    assert_eq!(observed.events().len(), 1);
    data.resultado = Some("R".into());
    data.observaciones = Some(wscdc::ArrayOfObs {
        obs: vec![Value(wscdc::Obs {
            code: 100,
            msg: Some("rejected".into()),
        })],
    });
    assert_eq!(resolve(&query, data.clone())?.outcome(), Outcome::Rejected);
    data.observaciones = None;
    data.errors = Some(wscdc::ArrayOfErr {
        err: vec![Value(wscdc::Err {
            code: 2,
            msg: Some("sensitive".into()),
        })],
    });
    let errors = resolve(&query, data.clone())?;
    assert_eq!(errors.outcome(), Outcome::Errors);
    assert!(matches!(errors.errors(),[Value(err)] if err.code==2));
    data.resultado = Some("A".into());
    assert_eq!(
        resolve(&query, data.clone())?.outcome(),
        Outcome::Unconfirmed(Issue::Diagnostics)
    );
    data.cmp_resp = None;
    data.resultado = None;
    assert_eq!(resolve(&query, data)?.outcome(), Outcome::Errors);
    let debug = format!("{query:?}{errors:?}{:?}{:?}", manual(), errors.response());
    for text in [CODE, "30000000007", "20000000001", "sensitive"] {
        assert!(!debug.contains(text));
    }
    Ok(())
}

#[test]
fn incomplete_and_contradictory_responses_are_inconclusive() -> Result<(), Error> {
    let query = Check::cai(manual())?;
    assert!(matches!(
        query.resolve(wscdc::ComprobanteConstatarResponse {
            comprobante_constatar_result: None
        }),
        Err(Error::MissingResult)
    ));
    for (response, reason) in [
        (
            wscdc::CmpResponse {
                cmp_resp: None,
                ..reply()
            },
            Issue::MissingEcho,
        ),
        (
            wscdc::CmpResponse {
                resultado: Some("R".into()),
                ..reply()
            },
            Issue::Result,
        ),
        (
            wscdc::CmpResponse {
                resultado: Some("O".into()),
                ..reply()
            },
            Issue::Result,
        ),
        (
            wscdc::CmpResponse {
                fch_proceso: None,
                ..reply()
            },
            Issue::Timestamp,
        ),
        (
            wscdc::CmpResponse {
                fch_proceso: Some("20250230010203".into()),
                ..reply()
            },
            Issue::Timestamp,
        ),
        (
            wscdc::CmpResponse {
                observaciones: Some(wscdc::ArrayOfObs { obs: vec![Nil] }),
                ..reply()
            },
            Issue::Diagnostics,
        ),
    ] {
        assert_eq!(
            resolve(&query, response)?.outcome(),
            Outcome::Unconfirmed(reason)
        );
    }
    Ok(())
}

#[test]
fn optional_fields_are_nonempty_bounded_and_unique() -> Result<(), Error> {
    let option = |id: &str, value: &str| wscdc::Opcional {
        id: Some(id.into()),
        valor: Some(value.into()),
    };
    for fields in [
        vec![],
        vec![option("11111", "x")],
        vec![option("1", "a"), option("1", "b")],
        vec![option("1", "")],
        vec![option("1", &"x".repeat(251))],
    ] {
        assert!(Check::cai(manual())?.with_optionals(fields).is_err());
    }
    let query = Check::cai(manual())?.with_optionals(vec![option("1234", &"x".repeat(250))])?;
    assert_eq!(
        resolve(&query, reply())?.outcome(),
        Outcome::Unconfirmed(Issue::Mismatch("Opcionales"))
    );
    Ok(())
}

#[test]
fn foreign_amounts_are_explicit_exact_and_never_compared_to_a_peso_threshold() {
    for authorization in [Authorization::Cae(CODE), Authorization::Caea(CODE)] {
        let data = DocumentData {
            currency: "DOL",
            exchange_rate: "65",
            ..electronic(authorization)
        };
        let doc = Document::new(data).unwrap();
        assert!(matches!(
            Check::from_document(&doc),
            Err(Error::Invalid("currency"))
        ));
        let check = Check::from_original_currency(&doc).unwrap();
        let req = check.request().cmp_req.as_ref().unwrap();
        assert_eq!(req.imp_total.as_str(), "300.80");
        let mut response = reply();
        response.cmp_resp = Some(req.clone());
        assert_eq!(
            resolve(&check, response.clone()).unwrap().outcome(),
            Outcome::Authorized
        );
        response.cmp_resp.as_mut().unwrap().imp_total = "19552".parse().unwrap();
        assert_ne!(
            resolve(&check, response).unwrap().outcome(),
            Outcome::Authorized
        );
        let unidentified = Document::new(DocumentData {
            recipient: None,
            ..data
        })
        .unwrap();
        assert!(matches!(
            Check::from_original_currency(&unidentified),
            Err(Error::Invalid("DocTipoReceptor"))
        ));
    }
    assert!(matches!(
        Check::cai(Voucher {
            currency: "DOL",
            ..manual()
        }),
        Err(Error::Invalid("currency"))
    ));
}
