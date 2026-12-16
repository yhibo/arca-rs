use super::*;
use arca_rs::services::wsfexv1 as ws;
use arca_rs_pdf::Paper;
use serde_json::json;

// Synthetic checksummed values used by the SDK's own fixtures.
pub(super) const ISSUER: i64 = 30_000_000_007;
pub(super) const CUSTOMER: i64 = 20_000_000_001;
pub(super) const ISSUE: &str = "20261214";
const EXPIRY: &str = "20261224";
const CAE: &str = "00000000000001";
pub(super) const CBU: &str = "0000001700000000000017";

pub(super) fn request(kind: u16) -> Request {
    let registered = matches!(kind, 1..=4 | 201 | 206 | 211);
    let class_c = matches!(kind, 11..=13 | 15 | 211);
    let mut data = json!({
        "voucher_type":kind,"point_of_sale":2,"number":4,"issue_date":ISSUE,
        "issuer_name":"Empresa ficticia","customer_name":"Cliente ficticio",
        "document_type":if registered {80} else {96},
        "document_number":if registered {CUSTOMER} else {12_345_678},
        "vat_status":if kind==206 {4} else if registered {1} else {5},
        "lines":[{"description":"Demostración","unit_price":"100.00","vat":if class_c {"class_c"} else {"21"}}]
    });
    if matches!(kind, 201 | 206 | 211) {
        data["credit"] = json!({"due":"20261231","channel":"ADC","cbu":CBU,"owner_verified":true,"no_delivery_notes":true});
    }
    if kind == 19 {
        data["concept"] = json!(2);
        data["document_type"] = json!(0);
        data["document_number"] = json!(0);
        data["vat_status"] = json!(0);
        data["lines"][0]["vat"] = json!("export");
        data["export"] = json!({"id":11,"destination":212,"language":1,"customer_id":"FICTICIO",
            "address":"Simulada","payment":"Transferencia","payment_date":"20261220",
            "currency":"DOL","rate":"1000.00","unit":7});
    }
    serde_json::from_value(data).unwrap()
}

pub(super) fn payload(req: &Request) -> fe::FeCaeSolicitar {
    domestic::build(
        &scope(Environment::Homologation, ISSUER).unwrap(),
        req,
        ISSUE,
        None,
    )
    .unwrap()
    .0
}

fn authorized(req: &Request) -> Outcome {
    Outcome::authorized(CAE.into(), EXPIRY.into(), false, vec![])
        .bound(response::fingerprint(Environment::Homologation, ISSUER, req).unwrap())
}

#[test]
fn contracts_are_strict_and_debug_is_redacted() {
    let req = request(11);
    assert_eq!((req.concept, req.lines[0].quantity), (1, 1));
    let data = serde_json::to_value(&req).unwrap();
    let mut other = data.clone();
    other["new_option"] = json!(true);
    assert!(serde_json::from_value::<Request>(other).is_err());
    let mut other = data.clone();
    other["lines"][0]["price"] = json!("99");
    assert!(serde_json::from_value::<Request>(other).is_err());
    let mut other = data;
    other["lines"][0]["unit_price"] = json!(12.30);
    assert!(serde_json::from_value::<Request>(other).is_err());
    assert_eq!(format!("{req:?}"), "Request([redacted])");
    assert_eq!(format!("{:?}", authorized(&req)), "Outcome([redacted])");
    let mut req = req;
    req.customer_name = "Cliente\nCAE".into();
    assert!(validate(ISSUER, &req).is_err());
}

#[test]
fn validates_classes_vat_precision_and_receipt_codes() {
    for kind in [1, 4, 6, 9, 11, 15] {
        let req = request(kind);
        assert_eq!(
            validate(ISSUER, &req).unwrap().total,
            if kind < 11 { "121.00" } else { "100.00" }
        );
        let p = payload(&req);
        let (header, row) = response::expected(&p).unwrap();
        assert_eq!(header.cbte_tipo, i32::from(kind));
        assert_eq!(row.doc_nro, req.document_number);
    }
    let mut req = request(6);
    req.lines[0].quantity = 3;
    req.lines[0].unit_price = "0.10".into();
    let mut extra = req.lines[0].clone();
    extra.vat = "10.5".into();
    extra.unit_price = "100".into();
    req.lines.push(extra);
    assert_eq!(validate(ISSUER, &req).unwrap().total, "331.86");
    let p = payload(&req);
    assert_eq!(
        response::expected(&p)
            .unwrap()
            .1
            .iva
            .as_ref()
            .unwrap()
            .alic_iva
            .len(),
        2
    );
    for bad in ["-2", "1.999", "0", "1e3", "1,50", "9999999999999.99"] {
        req.lines[0].unit_price = bad.into();
        assert!(validate(ISSUER, &req).is_err());
    }
    req.lines[0].unit_price = "1.00".into();
    req.lines[0].quantity = 0;
    assert!(validate(ISSUER, &req).is_err());
}

#[test]
fn restricts_consumer_and_customer_identities() {
    let mut req = request(11);
    req.document_type = 99;
    req.document_number = 0;
    assert_eq!(validate(ISSUER, &req).unwrap().total, "100.00");
    assert!(domestic::anonymous(&req, "20261220").is_err());
    req.document_number = 1;
    assert!(validate(ISSUER, &req).is_err());
    req.document_number = 0;
    for kind in [1, 6, 12, 15] {
        req.voucher_type = kind;
        assert!(validate(ISSUER, &req).is_err());
    }
    let mut req = request(1);
    req.document_number = ISSUER;
    assert!(validate(ISSUER, &req).is_err());
    req.document_number = CUSTOMER + 1;
    assert!(validate(ISSUER, &req).is_err());
    req.document_number = CUSTOMER;
    req.vat_status = 5;
    assert!(validate(ISSUER, &req).is_err());
    for kind in [80, 86, 87] {
        req.document_type = kind;
        req.voucher_type = 6;
        assert!(validate(ISSUER, &req).is_ok());
    }
    assert!(validate(ISSUER + 1, &req).is_err());
}

#[test]
fn notes_link_originals_or_a_period_never_both() {
    for (note, invoice) in [(2, 1), (3, 1), (7, 6), (8, 6), (12, 11), (13, 11)] {
        let mut req = request(note);
        assert!(validate(ISSUER, &req).is_err());
        req.period = Some(Period {
            start: "20261201".into(),
            end: ISSUE.into(),
        });
        assert!(validate(ISSUER, &req).is_ok());
        req.originals.push(Original {
            voucher_type: invoice,
            point_of_sale: 2,
            number: 4,
            issue_date: ISSUE.into(),
        });
        assert!(validate(ISSUER, &req).is_err());
        req.period = None;
        let mut reply = lookup_reply(&payload(&request(invoice)));
        let check = |r| {
            domestic::build(
                &scope(Environment::Homologation, ISSUER).unwrap(),
                &req,
                ISSUE,
                Some(&[r]),
            )
        };
        assert!(check(reply.clone()).is_ok());
        lookup_row(&mut reply).doc_nro += 1;
        assert!(check(reply).is_err());
        req.originals.push(req.originals[0].clone());
        assert!(validate(ISSUER, &req).is_err());
        req.originals.pop();
        req.originals[0].voucher_type = note;
        assert!(validate(ISSUER, &req).is_err());
        req.originals[0].voucher_type = if invoice == 1 { 6 } else { 1 };
        assert!(validate(ISSUER, &req).is_err());
    }
}

#[test]
fn enforces_service_period_and_submission_window() {
    let mut req = request(6);
    req.concept = 2;
    assert!(validate(ISSUER, &req).is_err());
    req.service = Some(Service {
        start: "20261201".into(),
        end: ISSUE.into(),
        due: EXPIRY.into(),
    });
    for concept in [2, 3] {
        req.concept = concept;
        let p = payload(&req);
        assert_eq!(
            response::expected(&p).unwrap().1.concepto,
            i32::from(concept)
        );
    }
    assert!(
        domestic::build(
            &scope(Environment::Homologation, ISSUER).unwrap(),
            &req,
            "20261230",
            None
        )
        .is_err()
    );
    req.service.as_mut().unwrap().due = "20261213".into();
    assert!(validate(ISSUER, &req).is_err());
    req.concept = 1;
    assert!(validate(ISSUER, &req).is_err());
}

#[test]
fn sequence_checks_echoed_scope_and_errors() {
    let query = fe::FeCompUltimoAutorizado {
        pto_vta: 2,
        cbte_tipo: 11,
    };
    let row = fe::FeRecuperaLastCbteResponse {
        pto_vta: 2,
        cbte_tipo: 11,
        cbte_nro: 3,
        errors: None,
        events: None,
    };
    let check = |r| {
        domestic::last_number(
            &query,
            fe::FeCompUltimoAutorizadoResponse {
                fe_comp_ultimo_autorizado_result: Some(r),
            },
        )
    };
    assert_eq!(check(row.clone()), Ok(3));
    assert_eq!(
        check(fe::FeRecuperaLastCbteResponse {
            cbte_nro: 0,
            ..row.clone()
        }),
        Ok(0)
    );
    assert!(
        check(fe::FeRecuperaLastCbteResponse {
            cbte_tipo: 1,
            ..row.clone()
        })
        .is_err()
    );
    assert!(
        check(fe::FeRecuperaLastCbteResponse {
            pto_vta: 4,
            ..row.clone()
        })
        .is_err()
    );
    assert!(
        check(fe::FeRecuperaLastCbteResponse {
            cbte_nro: -1,
            ..row.clone()
        })
        .is_err()
    );
    assert!(
        check(fe::FeRecuperaLastCbteResponse {
            errors: Some(fe::ArrayOfErr {
                err: vec![Nillable::Nil]
            }),
            ..row
        })
        .is_err()
    );
    let req = request(11);
    assert!(next(&req, 3).is_ok());
    for other in [1, 4, u32::MAX] {
        assert!(next(&req, other).is_err());
    }
    for bad in [0, 99_999, u32::MAX] {
        assert!(series(bad, 11).is_err());
    }
    assert!(key(1, 11, MAX_NUMBER + 1).is_err());
    assert!(key(1, 11, 0).is_err());
    assert!(series(1, 51).is_err());
}

#[test]
fn receipts_require_exclusive_current_catalog_evidence() {
    for kind in [4, 9, 15] {
        let req = request(kind);
        let row = fe::CbteTipo {
            id: kind.into(),
            desc: Some("Recibo".into()),
            fch_desde: Some("20260101".into()),
            fch_hasta: None,
        };
        let check = |rows| {
            domestic::receipt(
                &req,
                &fe::FeParamGetTiposCbteResponse {
                    fe_param_get_tipos_cbte_result: Some(fe::CbteTipoResponse {
                        result_get: Some(fe::ArrayOfCbteTipo { cbte_tipo: rows }),
                        errors: None,
                        events: None,
                    }),
                },
            )
        };
        assert!(check(vec![row.clone().into()]).is_ok());
        assert!(check(vec![]).is_err());
        assert!(check(vec![row.clone().into(), row.clone().into()]).is_err());
        assert!(
            check(vec![
                fe::CbteTipo {
                    fch_hasta: Some("20261213".into()),
                    ..row
                }
                .into()
            ])
            .is_err()
        );
    }
}

#[test]
fn credit_requires_explicit_evidence_and_validates_both_cbu_blocks() {
    for kind in [201, 206, 211] {
        let mut req = request(kind);
        let p = payload(&req);
        let (header, row) = response::expected(&p).unwrap();
        assert_eq!(header.cbte_tipo, i32::from(kind));
        assert_eq!(row.opcionales.as_ref().unwrap().opcional.len(), 2);
        for cbu in [
            "1000001700000000000017",
            "0000001700000000000016",
            "0000000000000000000000",
        ] {
            req.credit.as_mut().unwrap().cbu = cbu.into();
            assert!(validate(ISSUER, &req).is_err());
        }
        req.credit.as_mut().unwrap().cbu = CBU.into();
        req.credit.as_mut().unwrap().owner_verified = false;
        assert!(validate(ISSUER, &req).is_err());
        req.credit.as_mut().unwrap().owner_verified = true;
        req.credit.as_mut().unwrap().no_delivery_notes = false;
        assert!(validate(ISSUER, &req).is_err());
        req.credit = None;
        assert!(validate(ISSUER, &req).is_err());
    }
    let req = request(201);
    assert!(
        domestic::build(
            &scope(Environment::Homologation, ISSUER).unwrap(),
            &req,
            "20261212",
            None
        )
        .is_err()
    );
}

#[test]
fn service_exports_require_matching_concept_dates_and_request_id() {
    let mut req = request(19);
    let s = scope(Environment::Homologation, ISSUER).unwrap();
    let summary = validate(ISSUER, &req).unwrap();
    assert_eq!(
        (summary.total.as_str(), summary.currency.as_str()),
        ("100.00", "DOL")
    );
    let plan = export::fixture_plan(&s, &req, None).unwrap();
    let reply = |id| ws::FexAuthorizeResponse {
        fex_authorize_result: Some(ws::FexResponseAuthorize {
            fex_result_auth: Some(ws::ClsFexOutAuthorize {
                id,
                cuit: ISSUER,
                cbte_tipo: 19,
                punto_vta: 2,
                cbte_nro: 4,
                cae: Some(CAE.into()),
                fch_venc_cae: Some(EXPIRY.into()),
                fch_cbte: Some(ISSUE.into()),
                resultado: Some("A".into()),
                reproceso: Some("N".into()),
                motivos_obs: Some("Ejemplo".into()),
            }),
            fex_err: None,
            fex_events: None,
        }),
    };
    assert_eq!(
        export::submitted(&s, &plan, &reply(11)).state,
        State::Observed
    );
    assert_eq!(
        export::submitted(&s, &plan, &reply(12)).state,
        State::Pending
    );
    let check = |last| {
        export::extract_id(ws::FexGetLastIdResponse {
            fex_get_last_id_result: Some(ws::FexResponseLastId {
                fex_result_get: Some(ws::ClsFexResponseLastId { id: last }),
                fex_err: None,
                fex_events: None,
            }),
        })
        .and_then(|id| export::check_id(11, id))
    };
    assert!(check(10).is_ok());
    assert!(check(11).is_err());
    assert!(check(i64::MAX).is_err());
    req.concept = 1;
    assert!(validate(ISSUER, &req).is_err());
    req.concept = 2;
    req.export.as_mut().unwrap().payment_date = Some("20261210".into());
    assert!(validate(ISSUER, &req).is_err());
}

fn approval_reply(p: &fe::FeCaeSolicitar) -> fe::FeCaeSolicitarResponse {
    let (h, r) = response::expected(p).unwrap();
    fe::FeCaeSolicitarResponse {
        fe_cae_solicitar_result: Some(fe::FeCaeResponse {
            fe_cab_resp: Some(fe::FeCaeCabResponse {
                cuit: ISSUER,
                pto_vta: h.pto_vta,
                cbte_tipo: h.cbte_tipo,
                fch_proceso: Some("20261214093000".into()),
                cant_reg: 1,
                resultado: Some("A".into()),
                reproceso: Some("N".into()),
            }),
            fe_det_resp: Some(fe::ArrayOfFecaeDetResponse {
                fe_cae_det_response: vec![
                    fe::FeCaeDetResponse {
                        concepto: r.concepto,
                        doc_tipo: r.doc_tipo,
                        doc_nro: r.doc_nro,
                        cbte_desde: r.cbte_desde,
                        cbte_hasta: r.cbte_hasta,
                        cbte_fch: r.cbte_fch.clone(),
                        resultado: Some("A".into()),
                        observaciones: None,
                        cae: Some(CAE.into()),
                        cae_fch_vto: Some(EXPIRY.into()),
                    }
                    .into(),
                ],
            }),
            events: None,
            errors: None,
        }),
    }
}

fn approval_row(reply: &mut fe::FeCaeSolicitarResponse) -> &mut fe::FeCaeDetResponse {
    let Nillable::Value(row) = &mut reply
        .fe_cae_solicitar_result
        .as_mut()
        .unwrap()
        .fe_det_resp
        .as_mut()
        .unwrap()
        .fe_cae_det_response[0]
    else {
        panic!("fixture")
    };
    row
}

pub(super) fn lookup_reply(p: &fe::FeCaeSolicitar) -> fe::FeCompConsultarResponse {
    let (h, r) = response::expected(p).unwrap();
    fe::FeCompConsultarResponse {
        fe_comp_consultar_result: Some(fe::FeCompConsultaResponse {
            errors: None,
            events: None,
            result_get: Some(fe::FeCompConsResponse {
                concepto: r.concepto,
                doc_tipo: r.doc_tipo,
                doc_nro: r.doc_nro,
                cbte_desde: r.cbte_desde,
                cbte_hasta: r.cbte_hasta,
                cbte_fch: r.cbte_fch.clone(),
                imp_total: r.imp_total.clone(),
                imp_tot_conc: r.imp_tot_conc.clone(),
                imp_neto: r.imp_neto.clone(),
                imp_op_ex: r.imp_op_ex.clone(),
                imp_trib: r.imp_trib.clone(),
                imp_iva: r.imp_iva.clone(),
                fch_serv_desde: r.fch_serv_desde.clone(),
                fch_serv_hasta: r.fch_serv_hasta.clone(),
                fch_vto_pago: r.fch_vto_pago.clone(),
                mon_id: r.mon_id.clone(),
                mon_cotiz: r.mon_cotiz.clone(),
                can_mis_mon_ext: r.can_mis_mon_ext.clone(),
                condicion_iva_receptor_id: r.condicion_iva_receptor_id,
                cbtes_asoc: r.cbtes_asoc.clone(),
                tributos: None,
                iva: r.iva.clone(),
                opcionales: r.opcionales.clone(),
                compradores: None,
                periodo_asoc: r.periodo_asoc.clone(),
                actividades: None,
                resultado: Some("A".into()),
                cod_autorizacion: Some(CAE.into()),
                emision_tipo: Some("CAE".into()),
                fch_vto: Some(EXPIRY.into()),
                fch_proceso: Some("20261214093000".into()),
                observaciones: None,
                pto_vta: h.pto_vta,
                cbte_tipo: h.cbte_tipo,
            }),
        }),
    }
}

pub(super) fn lookup_row(reply: &mut fe::FeCompConsultarResponse) -> &mut fe::FeCompConsResponse {
    reply
        .fe_comp_consultar_result
        .as_mut()
        .unwrap()
        .result_get
        .as_mut()
        .unwrap()
}

#[test]
fn submission_correlates_issuer_row_and_status_and_masks_messages() {
    let p = payload(&request(1));
    let check = |reply: &fe::FeCaeSolicitarResponse| {
        response::submitted(
            &scope(Environment::Homologation, ISSUER).unwrap(),
            &p,
            reply,
        )
    };
    let mut reply = approval_reply(&p);
    assert_eq!(check(&reply).state, State::Approved);
    approval_row(&mut reply).observaciones = Some(fe::ArrayOfObs {
        obs: vec![
            fe::Obs {
                code: 77,
                msg: Some("privado".into()),
            }
            .into(),
        ],
    });
    let observed = check(&reply);
    assert_eq!(observed.state, State::Observed);
    assert_eq!(observed.codes, vec![77]);
    assert_eq!(observed.cae.as_deref(), Some(CAE));
    assert!(
        !serde_json::to_string(&observed)
            .unwrap()
            .contains("privado")
    );
    approval_row(&mut reply).doc_nro += 1;
    assert_eq!(check(&reply).state, State::Pending);
    let mut reply = approval_reply(&p);
    reply
        .fe_cae_solicitar_result
        .as_mut()
        .unwrap()
        .fe_cab_resp
        .as_mut()
        .unwrap()
        .cuit = CUSTOMER;
    assert_eq!(check(&reply).state, State::Pending);
    let mut reply = approval_reply(&p);
    reply
        .fe_cae_solicitar_result
        .as_mut()
        .unwrap()
        .fe_cab_resp
        .as_mut()
        .unwrap()
        .reproceso = Some("S".into());
    assert_eq!(check(&reply).state, State::Pending);
    let mut reply = approval_reply(&p);
    approval_row(&mut reply).resultado = Some("R".into());
    assert_eq!(check(&reply).state, State::Pending);
    reply
        .fe_cae_solicitar_result
        .as_mut()
        .unwrap()
        .fe_cab_resp
        .as_mut()
        .unwrap()
        .resultado = Some("R".into());
    assert_eq!(check(&reply).state, State::Pending);
    approval_row(&mut reply).cae = None;
    approval_row(&mut reply).cae_fch_vto = None;
    assert_eq!(check(&reply).state, State::Rejected);
    let mut reply = approval_reply(&p);
    reply
        .fe_cae_solicitar_result
        .as_mut()
        .unwrap()
        .fe_det_resp
        .as_mut()
        .unwrap()
        .fe_cae_det_response
        .push(Nillable::Nil);
    assert_eq!(check(&reply).state, State::Pending);
    reply.fe_cae_solicitar_result = None;
    assert_eq!(check(&reply).state, State::Pending);
}

#[test]
fn recovery_requires_the_actual_business_detail() {
    let p = payload(&request(6));
    let mut reply = lookup_reply(&p);
    let state = |r: &fe::FeCompConsultarResponse| response::recovered(&p, r).state;
    lookup_row(&mut reply).imp_neto = "1E2".parse().unwrap();
    lookup_row(&mut reply).imp_total = "121".parse().unwrap();
    assert_eq!(state(&reply), State::Approved);
    lookup_row(&mut reply).imp_total = "121.001".parse().unwrap();
    assert_eq!(state(&reply), State::Conflict);
    let mut reply = lookup_reply(&p);
    lookup_row(&mut reply).iva = None;
    assert_eq!(state(&reply), State::Conflict);
    lookup_row(&mut reply).pto_vta = 99;
    assert_eq!(state(&reply), State::Pending);
    let mut reply = lookup_reply(&p);
    lookup_row(&mut reply).cod_autorizacion = Some("00000000000000".into());
    assert_eq!(state(&reply), State::Pending);
    let mut reply = lookup_reply(&p);
    lookup_row(&mut reply).fch_vto = Some("20261213".into());
    assert_eq!(state(&reply), State::Pending);
    reply.fe_comp_consultar_result.as_mut().unwrap().result_get = None;
    assert_eq!(state(&reply), State::Pending);
    let credit = payload(&request(206));
    let mut reply = lookup_reply(&credit);
    lookup_row(&mut reply).opcionales = None;
    assert_eq!(response::recovered(&credit, &reply).state, State::Conflict);
}

#[test]
fn decimal_wire_values_are_exact_including_exponents() {
    let cents = |s: &str| response::amount(&s.parse().unwrap()).map(Amount::cents);
    for equal in [
        "100",
        "100.00",
        "000100.000",
        "1e2",
        "10000000000000000000000000000e-26",
        "+1.00E+2",
    ] {
        assert_eq!(cents(equal), Some(10000));
    }
    assert_eq!(cents(".01"), Some(1));
    assert_eq!(cents("0.0"), Some(0));
    for bad in [
        "1e2147483647",
        "1e-2147483648",
        "-1.00",
        "1.0001",
        "10000000000000",
        "99999999999999999999999999",
    ] {
        assert_eq!(cents(bad), None);
    }
}

fn contains(pdf: &[u8], needle: &[u8]) -> bool {
    pdf.windows(needle.len()).any(|s| s == needle)
}

#[test]
fn invoice_breakdown_uses_exact_wsfe_groups_and_preserves_line_roles() {
    let mut req = request(6);
    req.customer_name = "TOTAL 0.00".into();
    let line = |vat: &str, unit_price: &str| Line {
        description: "IVA 21%".into(),
        quantity: 1,
        unit_price: unit_price.into(),
        vat: vat.into(),
    };
    // Two 0.02 lines taxed together have 0.01 VAT. Per-line rounding would yield 0.
    req.lines = vec![
        line("21", "0.02"),
        line("21", "0.02"),
        line("10.5", "300"),
        line("non_taxable", "0.40"),
        line("exempt", "0.05"),
    ];
    let invoice = print::invoice(Environment::Homologation, ISSUER, &req).unwrap();
    assert_eq!(invoice.title, "Factura");
    assert_eq!(invoice.class, "B");
    assert_eq!(invoice.customer_name, "TOTAL 0.00");
    assert_eq!(invoice.customer_id, "DNI 12345678");
    assert_eq!(invoice.items.len(), 5);
    assert_eq!(invoice.items[0].description, "IVA 21%");
    assert_eq!(invoice.items[0].amount, "0.02");
    assert_eq!(invoice.items[2].tax, "10,5 %");
    assert_eq!(invoice.items[3].tax, "No gravado");
    assert_eq!(invoice.items[4].tax, "Exento");
    assert_eq!(invoice.total, "332.00");
    assert_eq!(invoice.totals.len(), 5);
    for (label, amount) in [
        ("Importe neto gravado", "300.04"),
        ("Importe exento", "0.05"),
        ("Importe no gravado", "0.40"),
        ("IVA 21%", "0.01"),
        ("IVA 10,5%", "31.50"),
    ] {
        assert!(
            invoice
                .totals
                .iter()
                .any(|(l, a)| l == label && a == amount)
        );
    }
    assert!(
        invoice
            .notes
            .iter()
            .any(|s| s.contains("IVA Contenido") && s.ends_with("31,51"))
    );
    assert!(
        invoice
            .notes
            .iter()
            .any(|s| s.contains("Otros Impuestos Nacionales Indirectos") && s.ends_with("0,00"))
    );
}

#[test]
fn invoice_classes_keep_distinct_tax_treatment_and_export_terms() {
    let render = |kind| print::invoice(Environment::Homologation, ISSUER, &request(kind)).unwrap();
    let domestic = render(1);
    assert_eq!(domestic.class, "A");
    assert_eq!(domestic.customer_id, "CUIT 20-00000000-1");
    assert_eq!(domestic.items[0].tax, "21 %");
    assert!(!domestic.notes.iter().any(|s| s.contains("IVA Contenido")));
    let credit = render(201);
    assert!(credit.title.contains("MiPyME"));
    assert!(
        credit
            .notes
            .iter()
            .any(|s| s.contains("ADC") && s.contains("31/12/2026"))
    );
    assert!(!credit.notes.iter().any(|s| s.contains(CBU)));
    let receipt = render(15);
    assert_eq!(receipt.title, "Recibo");
    assert_eq!(receipt.class, "C");
    assert!(receipt.totals.is_empty());
    assert!(receipt.items[0].tax.is_empty());
    let export = render(19);
    assert_eq!(export.class, "E");
    assert_eq!(export.customer_address, "Simulada");
    assert_eq!(export.payment_terms, "Transferencia");
    assert_eq!(export.customer_id, "ID impositivo FICTICIO");
    assert!(export.notes.iter().any(|s| s.contains("20/12/2026")));
    assert!(export.totals.is_empty());
    assert!(export.items[0].tax.is_empty());
}

#[test]
fn print_details_survive_reprints_without_changing_the_fiscal_qr() {
    let env = Environment::Production;
    let approved = |req: &Request| {
        Outcome::authorized(CAE.into(), EXPIRY.into(), false, vec![])
            .bound(response::fingerprint(env, ISSUER, req).unwrap())
    };
    let mut req = request(11);
    assert!(serde_json::to_value(&req).unwrap().get("print").is_none());
    let original = approved(&req);
    let (document, _, _) = print::approved_document(env, ISSUER, &req, &original).unwrap();
    let info = PrintDetails {
        issuer_address: Some("Local-42".into()),
        issuer_vat: Some("Monotributo".into()),
        gross_income: Some("Ejemplo-12".into()),
        activity_start: Some("20240229".into()),
        customer_address: Some("Taller-9".into()),
        payment_terms: Some("Contado".into()),
        note: Some("Retiro por caja".into()),
    };
    assert_eq!(format!("{info:?}"), "PrintDetails([redacted])");
    req.print = Some(info);
    let stored: Request = serde_json::from_slice(&serde_json::to_vec(&req).unwrap()).unwrap();
    assert_eq!(stored.print, req.print);
    assert!(original.verify(env, ISSUER, &stored).is_err());
    let outcome = approved(&stored);
    let (printed, invoice, expiry) =
        print::approved_document(env, ISSUER, &stored, &outcome).unwrap();
    assert_eq!(printed.qr_json(), document.qr_json());
    assert_eq!(expiry, EXPIRY);
    assert_eq!(invoice.issuer_address, "Local-42");
    assert_eq!(invoice.issuer_vat, "Monotributo");
    assert_eq!(invoice.gross_income, "Ejemplo-12");
    assert_eq!(invoice.activity_start, "20240229");
    assert_eq!(invoice.customer_address, "Taller-9");
    assert_eq!(invoice.payment_terms, "Contado");
    assert_eq!(
        invoice
            .notes
            .iter()
            .filter(|s| s.contains("Retiro por caja"))
            .count(),
        1
    );
    for paper in [Paper::A4, Paper::Roll58, Paper::Roll80] {
        let draft = draft(ISSUER, &stored, paper).unwrap();
        let print = pdf_for(env, ISSUER, &stored, &outcome, paper).unwrap();
        for pdf in [&draft, &print] {
            assert!(contains(pdf, b"Local-42"));
            assert!(contains(pdf, b"Taller-9"));
            assert!(contains(pdf, b"Retiro por caja"));
        }
        assert!(!contains(&draft, CAE.as_bytes()));
        assert!(contains(&print, CAE.as_bytes()));
    }
    req.print.as_mut().unwrap().note = None;
    assert!(pdf_for(env, ISSUER, &req, &outcome, Paper::A4).is_err());
}

#[test]
fn accepted_full_length_issuer_details_survive_printing_on_all_papers() {
    fn field(limit: usize, tail: &str) -> String {
        let sentence = "Palabra de ejemplo para factura local ";
        let mut value = sentence.repeat(limit.div_ceil(sentence.len()));
        value.truncate(limit - tail.len() - 1);
        value.push(' ');
        value.push_str(tail);
        assert_eq!(value.len(), limit);
        value
    }
    let mut req = request(11);
    req.issuer_name = field(ISSUER_NAME_LIMIT, "Nombre-1");
    req.print = Some(PrintDetails {
        issuer_address: Some(field(CUSTOMER_TEXT_LIMIT, "Local-2")),
        issuer_vat: Some(field(print::TERM_LIMIT, "IVA-3")),
        gross_income: Some(field(print::REGISTRATION_LIMIT, "IIBB-4")),
        ..PrintDetails::default()
    });
    validate(ISSUER, &req).unwrap();
    let outcome = authorized(&req);
    for paper in [Paper::A4, Paper::Roll80, Paper::Roll58] {
        let bytes = pdf_for(Environment::Homologation, ISSUER, &req, &outcome, paper).unwrap();
        for marker in ["Nombre-1", "Local-2", "IVA-3", "IIBB-4", "/QR Do"] {
            assert!(contains(&bytes, marker.as_bytes()), "missing {marker}");
        }
    }
}

#[test]
fn print_details_reject_unsupported_or_conflicting_values_before_submission() {
    assert!(serde_json::from_value::<PrintDetails>(json!({"unknown":true})).is_err());
    let mut req = request(11);
    for fields in [
        json!({"issuer_address":"\n"}),
        json!({"issuer_vat":"IVA\u{7f}"}),
        json!({"gross_income":"a".repeat(65)}),
        json!({"activity_start":"20260229"}),
        json!({"activity_start":"20261215"}),
        json!({"customer_address":"á".repeat(101)}),
        json!({"payment_terms":"  "}),
        json!({"note":"€"}),
    ] {
        req.print = Some(serde_json::from_value(fields).unwrap());
        assert!(validate(ISSUER, &req).is_err());
        assert!(draft(ISSUER, &req, Paper::A4).is_err());
    }
    let mut export = request(19);
    for fields in [
        json!({"payment_terms":"Contado"}),
        json!({"customer_address":"Otro domicilio"}),
    ] {
        export.print = Some(serde_json::from_value(fields).unwrap());
        assert!(validate(ISSUER, &export).is_err());
    }
    export.print = Some(PrintDetails {
        activity_start: Some(ISSUE.into()),
        ..Default::default()
    });
    assert!(draft(ISSUER, &export, Paper::A4).is_ok());
}

#[test]
fn catalog_examples_bind_approval_and_printing_to_the_right_environment() {
    use Environment::{Homologation, Production};
    for &(code, _, _) in VOUCHERS {
        let sample = crate::app::example_invoice(&code.to_string()).unwrap();
        let mut req: Request = serde_json::from_value(sample).unwrap();
        // Anchor the moving tutorial dates to the synthetic authorization.
        req.issue_date = ISSUE.into();
        for original in &mut req.originals {
            original.issue_date = ISSUE.into();
        }
        if let Some(credit) = &mut req.credit {
            credit.due = "20261231".into();
        }
        if let Some(details) = &mut req.export
            && details.payment_date.is_some()
        {
            details.payment_date = Some("20261220".into());
        }
        for (env, other) in [(Homologation, Production), (Production, Homologation)] {
            validate_for(env, ISSUER, &req).unwrap_or_else(|e| panic!("{code}: {e}"));
            let hash = response::fingerprint(env, ISSUER, &req).unwrap();
            let approval =
                Outcome::authorized(CAE.into(), EXPIRY.into(), false, vec![]).bound(hash);
            assert!(pdf_for(other, ISSUER, &req, &approval, Paper::A4).is_err());
            for paper in [Paper::A4, Paper::Roll58, Paper::Roll80] {
                let pdf = pdf_for(env, ISSUER, &req, &approval, paper)
                    .unwrap_or_else(|e| panic!("{code}: {e}"));
                assert!(contains(&pdf, CAE.as_bytes()));
                assert!(contains(&pdf, b"/QR Do"));
                assert!(!contains(&pdf, b"BORRADOR"));
                assert_eq!(contains(&pdf, b"SIN VALIDEZ FISCAL"), env == Homologation);
                assert!(!contains(&pdf, CBU.as_bytes()));
            }
        }
        if !req.originals.is_empty() {
            req.originals.clear();
        } else if req.credit.is_some() {
            req.credit = None;
        } else if req.export.is_some() {
            req.export = None;
        } else {
            req.lines.clear();
        }
        assert!(validate(ISSUER, &req).is_err(), "missing fields in {code}");
    }
}

#[test]
fn drafts_never_contain_fiscal_qr_and_approvals_roundtrip() {
    for kind in [1, 6, 11, 19, 201] {
        let req = request(kind);
        let state: Outcome =
            serde_json::from_slice(&serde_json::to_vec(&authorized(&req)).unwrap()).unwrap();
        for paper in [Paper::A4, Paper::Roll58, Paper::Roll80] {
            let local = draft(ISSUER, &req, paper).unwrap();
            assert!(local.starts_with(b"%PDF-"));
            assert!(contains(&local, b"BORRADOR"));
            assert!(!contains(&local, b"/Subtype /Image"));
            assert!(!contains(&local, b"/QR Do"));
            assert!(!contains(&local, CAE.as_bytes()));
            let remote = pdf_for(Environment::Homologation, ISSUER, &req, &state, paper).unwrap();
            assert!(contains(&remote, b"SIN VALIDEZ FISCAL"));
            assert!(contains(&remote, CAE.as_bytes()));
            assert!(contains(&remote, b"/Subtype /Image"));
            assert!(contains(&remote, b"/QR Do"));
            if kind == 201 {
                assert!(!contains(&remote, CBU.as_bytes()));
            }
        }
    }
}

#[test]
fn printing_rejects_mixed_or_modified_records() {
    let mut req = request(11);
    let outcome = authorized(&req);
    assert!(
        pdf_for(
            Environment::Homologation,
            CUSTOMER,
            &req,
            &outcome,
            Paper::A4
        )
        .is_err()
    );
    for state in [
        State::Pending,
        State::Rejected,
        State::Conflict,
        State::Observed,
    ] {
        let mut changed = outcome.clone();
        changed.state = state;
        assert!(pdf_for(Environment::Homologation, ISSUER, &req, &changed, Paper::A4).is_err());
    }
    let mut changed = outcome.clone();
    changed.cae = Some("00000000000002".into());
    assert!(pdf_for(Environment::Homologation, ISSUER, &req, &changed, Paper::A4).is_err());
    let changed = Outcome::authorized(CAE.into(), "20260231".into(), false, vec![])
        .bound(response::fingerprint(Environment::Homologation, ISSUER, &req).unwrap());
    assert!(pdf_for(Environment::Homologation, ISSUER, &req, &changed, Paper::A4).is_err());
    req.lines[0].description = "Otra operación".into();
    assert!(pdf_for(Environment::Homologation, ISSUER, &req, &outcome, Paper::A4).is_err());
}

#[test]
fn live_credit_plan_must_match_the_local_lookup_shape_and_dated_limit() {
    use arca_rs::services::wsfecred as cred;
    use arca_rs_invoicing::specialized::credit::{Evidence, Role};
    let on = "2026-12-14";
    let scope = scope(Environment::Homologation, ISSUER).unwrap();
    let evidence =
        Evidence::new(&scope, Role::Issuer, on, Instant::now(), PREFLIGHT_LIFETIME).unwrap();
    let buyer = CUSTOMER.to_string().parse().unwrap();
    let plan = evidence.threshold(&buyer, on).unwrap();
    for kind in [201, 206, 211] {
        let req = request(kind);
        let threshold = |limit: &str| {
            let reply = cred::ConsultarMontoObligadoRecepcionResponse {
                consultar_monto_obligado_recepcion_return:
                    cred::ConsultarMontoObligadoRecepcionReturnType {
                        obligado: Some("S".into()),
                        monto_desde: Some(limit.parse().unwrap()),
                        array_observacion: None,
                        array_errores: None,
                        array_errores_formato: None,
                    },
            };
            domestic::confirmed_credit(
                &scope,
                &req,
                on,
                req.credit.as_ref().unwrap(),
                &plan,
                &reply,
            )
        };
        let total = validate(ISSUER, &req).unwrap().total;
        assert_eq!(threshold(&total).unwrap(), payload(&req));
        assert!(threshold("121.01").is_err());
    }
}

#[test]
fn printing_supports_anonymous_goods_and_multiple_originals() {
    let mut req = request(11);
    req.document_type = 99;
    req.document_number = 0;
    let image = pdf_for(
        Environment::Homologation,
        ISSUER,
        &req,
        &authorized(&req),
        Paper::Roll58,
    )
    .unwrap();
    assert!(contains(&image, b"99 / 0"));
    let mut req = request(13);
    req.originals = (1..=2)
        .map(|number| Original {
            voucher_type: 11,
            point_of_sale: req.point_of_sale,
            number,
            issue_date: ISSUE.into(),
        })
        .collect();
    let image = pdf_for(
        Environment::Homologation,
        ISSUER,
        &req,
        &authorized(&req),
        Paper::A4,
    )
    .unwrap();
    assert!(contains(&image, b"Asociado 011 00002-00000001"));
    assert!(contains(&image, b"Asociado 011 00002-00000002"));
}

fn export_record(s: &Scope, plan: &export::Plan) -> ws::ClsFexGetCmpr {
    let d = plan.request(s).unwrap().cmp.clone().unwrap();
    ws::ClsFexGetCmpr {
        id: d.id,
        fecha_cbte: d.fecha_cbte,
        cbte_tipo: d.cbte_tipo,
        punto_vta: d.punto_vta,
        cbte_nro: d.cbte_nro,
        tipo_expo: d.tipo_expo,
        permiso_existente: d.permiso_existente,
        permisos: d.permisos,
        dst_cmp: d.dst_cmp,
        cliente: d.cliente,
        cuit_pais_cliente: d.cuit_pais_cliente,
        domicilio_cliente: d.domicilio_cliente,
        id_impositivo: d.id_impositivo,
        moneda_id: d.moneda_id,
        moneda_ctz: d.moneda_ctz.unwrap(),
        can_mis_mon_ext: d.can_mis_mon_ext,
        obs_comerciales: d.obs_comerciales,
        imp_total: d.imp_total,
        obs: d.obs,
        cmps_asoc: d.cmps_asoc,
        forma_pago: d.forma_pago,
        incoterms: d.incoterms,
        incoterms_ds: d.incoterms_ds,
        idioma_cbte: d.idioma_cbte,
        items: d.items,
        fecha_cbte_cae: Some(ISSUE.into()),
        fch_venc_cae: Some(EXPIRY.into()),
        cae: Some(CAE.into()),
        resultado: Some("A".into()),
        motivos_obs: None,
        opcionales: d.opcionales,
        fecha_pago: d.fecha_pago,
        actividades: d.actividades,
    }
}

fn export_note(kind: u16) -> Request {
    let mut req = request(19);
    req.voucher_type = kind;
    let info = req.export.as_mut().unwrap();
    info.id += 1;
    info.payment_date = None;
    req.originals.push(Original {
        voucher_type: 19,
        point_of_sale: 2,
        number: 4,
        issue_date: ISSUE.into(),
    });
    req
}

#[test]
fn export_notes_require_an_actual_invoice_and_match_the_original_service_terms() {
    let s = scope(Environment::Homologation, ISSUER).unwrap();
    let invoice = export::fixture_plan(&s, &request(19), None).unwrap();
    let source = export_record(&s, &invoice);
    for kind in [20, 21] {
        let req = export_note(kind);
        assert_eq!(validate(ISSUER, &req).unwrap().total, "100.00");
        assert!(draft(ISSUER, &req, Paper::Roll58).is_ok());
        assert!(export::fixture_plan(&s, &req, None).is_err());
        let plan = export::fixture_plan(&s, &req, Some(&source)).unwrap();
        let row = export_record(&s, &plan);
        assert_eq!(row.cbte_tipo, i16::try_from(kind).unwrap());
        assert!(row.fecha_pago.is_none());
        let recovery = |r| {
            plan.recovery_status(
                &s,
                &ws::FexGetCmpResponse {
                    fex_get_cmp_result: Some(ws::FexGetCmpResponseData {
                        fex_result_get: Some(r),
                        fex_err: None,
                        fex_events: None,
                    }),
                },
            )
        };
        assert_eq!(recovery(row.clone()), arca_rs_invoicing::Decision::Approved);
        assert_eq!(
            recovery(ws::ClsFexGetCmpr {
                cmps_asoc: None,
                ..row
            }),
            arca_rs_invoicing::Decision::Conflict
        );
        for wrong in [
            ws::ClsFexGetCmpr {
                fecha_cbte: Some("20261213".into()),
                ..source.clone()
            },
            ws::ClsFexGetCmpr {
                moneda_ctz: 999.into(),
                ..source.clone()
            },
            ws::ClsFexGetCmpr {
                id_impositivo: Some("OTRO".into()),
                ..source.clone()
            },
            ws::ClsFexGetCmpr {
                cae: None,
                ..source.clone()
            },
        ] {
            assert!(export::fixture_plan(&s, &req, Some(&wrong)).is_err());
        }
    }
}

#[test]
fn export_notes_deny_ambiguous_references_and_invalid_request_ids() {
    let mut req = export_note(21);
    req.export.as_mut().unwrap().payment_date = Some(EXPIRY.into());
    assert!(validate(ISSUER, &req).is_err());
    req.export.as_mut().unwrap().payment_date = None;
    req.export.as_mut().unwrap().id = 0;
    assert!(validate(ISSUER, &req).is_err());
    req.export.as_mut().unwrap().id = 12;
    req.originals[0].voucher_type = 20;
    assert!(validate(ISSUER, &req).is_err());
    req.originals[0].voucher_type = 19;
    req.originals.push(req.originals[0].clone());
    assert!(validate(ISSUER, &req).is_err());
    req.originals.clear();
    assert!(validate(ISSUER, &req).is_err());
}

#[test]
fn issuer_scope_fails_closed_before_authentication_or_network() {
    for client in [
        Client::builder().build().unwrap(),
        Client::builder().production().build().unwrap(),
    ] {
        assert!(client_scope(&client, ISSUER).is_err());
    }
    let training = scope(Environment::Homologation, ISSUER).unwrap();
    let live = scope(Environment::Production, ISSUER).unwrap();
    assert_ne!(training, live);
    let export = export::fixture_plan(&training, &request(19), None).unwrap();
    assert!(export.request(&live).is_err());
    assert!(export.lookup(&live).is_err());
}

#[test]
fn production_approval_and_recovery_require_environment_bound_receipts() {
    use Environment::{Homologation, Production};
    let live = scope(Production, ISSUER).unwrap();
    for kind in [1, 4, 6, 9, 11, 15, 201, 206, 211] {
        let req = request(kind);
        let (p, _) = domestic::build(&live, &req, ISSUE, None).unwrap();
        let hash = response::fingerprint(Production, ISSUER, &req).unwrap();
        let issued = response::submitted(&live, &p, &approval_reply(&p)).bound(hash);
        let recovered = response::recovered(&p, &lookup_reply(&p)).bound(hash);
        let test = authorized(&req);
        assert!(pdf_for(Production, ISSUER, &req, &test, Paper::A4).is_err());
        for approval in [&issued, &recovered] {
            assert_eq!(approval.state, State::Approved);
            assert_eq!(approval.verify(Production, ISSUER, &req), Ok((CAE, EXPIRY)));
            assert!(approval.verify(Production, CUSTOMER, &req).is_err());
            assert!(pdf_for(Homologation, ISSUER, &req, approval, Paper::A4).is_err());
            let image = pdf_for(Production, ISSUER, &req, approval, Paper::A4).unwrap();
            assert!(contains(&image, CAE.as_bytes()));
            assert!(contains(&image, b"/Subtype /Image"));
            assert!(!contains(&image, b"HOMOLOGA"));
            assert!(!contains(&image, b"SIN VALIDEZ"));
            assert!(!contains(&image, b"BORRADOR"));
            assert!(!contains(&image, CBU.as_bytes()));
        }
        let mut changed = req.clone();
        changed.lines[0].description.push('!');
        assert!(issued.verify(Production, ISSUER, &changed).is_err());
    }
}

#[test]
fn export_pdf_accepts_only_verified_approval_or_observation_in_the_same_environment() {
    let env = Environment::Production;
    let req = request(19);
    let hash = response::fingerprint(env, ISSUER, &req).unwrap();
    for observed in [true, false] {
        let receipt = Outcome::authorized(CAE.into(), EXPIRY.into(), observed, vec![]).bound(hash);
        let restored = serde_json::from_slice(&serde_json::to_vec(&receipt).unwrap()).unwrap();
        for paper in [Paper::A4, Paper::Roll58, Paper::Roll80] {
            let pdf = pdf_for(env, ISSUER, &req, &restored, paper).unwrap();
            if paper == Paper::A4 {
                assert!(contains(&pdf, b"USD 100,00"));
            } else {
                assert!(contains(&pdf, b"TOTAL USD"));
                assert!(contains(&pdf, b"100,00"));
            }
            assert!(contains(&pdf, b"/Subtype /Image"));
            assert!(!contains(&pdf, b"SIN VALIDEZ"));
        }
    }
    for receipt in [
        Outcome::pending(),
        Outcome::unresolved(State::Conflict, vec![]),
        Outcome::unresolved(State::Rejected, vec![]),
        Outcome::authorized(CAE.into(), EXPIRY.into(), false, vec![]),
        Outcome::authorized("00000000000000".into(), EXPIRY.into(), false, vec![]).bound(hash),
        Outcome::authorized(CAE.into(), "20261213".into(), false, vec![]).bound(hash),
    ] {
        assert!(pdf_for(env, ISSUER, &req, &receipt, Paper::A4).is_err());
    }
}

#[test]
fn unidentified_goods_require_explicit_dated_evidence_for_the_whole_sale() {
    let mut req = request(11);
    let live = Environment::Production;
    let validate = |req: &Request| validate_for(live, ISSUER, req);
    assert!(
        serde_json::to_value(&req)
            .unwrap()
            .get("identification_not_required")
            .is_none()
    );
    req.identification_not_required = true;
    assert!(validate(&req).is_err());
    req.identification_not_required = false;
    req.document_type = 99;
    req.document_number = 0;
    assert!(validate_for(Environment::Homologation, ISSUER, &req).is_ok());
    assert!(validate(&req).is_err());
    req.identification_not_required = true;
    req.issue_date = "20260630".into();
    assert!(validate(&req).is_err());
    req.issue_date = ISSUE.into();
    req.lines[0].unit_price = "9999999.99".into();
    assert_eq!(validate(&req).unwrap().total, "9999999.99");
    let hash = response::fingerprint(live, ISSUER, &req).unwrap();
    let receipt = Outcome::authorized(CAE.into(), EXPIRY.into(), false, vec![]).bound(hash);
    let image = pdf_for(live, ISSUER, &req, &receipt, Paper::Roll58).unwrap();
    assert!(contains(&image, b"A CONSUMIDOR FINAL"));
    assert!(!contains(&image, b"SIN VALIDEZ"));
    req.lines.push(Line {
        description: "Adicional".into(),
        quantity: 1,
        unit_price: "0.01".into(),
        vat: "class_c".into(),
    });
    assert!(validate(&req).is_err());
    req.lines[0].unit_price = "5000000".into();
    req.lines[0].quantity = 2;
    assert!(validate(&req).is_err());
}

#[test]
fn recent_reads_stop_at_one_and_include_the_latest_authorization() {
    assert_eq!(recent_numbers(0, 50).next(), None);
    assert_eq!(recent_numbers(2, 50).collect::<Vec<_>>(), [2, 1]);
    assert_eq!(recent_numbers(11, 3).collect::<Vec<_>>(), [11, 10, 9]);
    assert_eq!(recent_numbers(MAX_NUMBER, 1).next(), Some(MAX_NUMBER));
}

fn foreign_request(kind: u16, same_currency: bool) -> Request {
    let mut req = request(kind);
    req.foreign = Some(Foreign {
        currency: "DOL".into(),
        rate: "1000.123456".into(),
        same_currency,
        closures: vec!["20261211".into()],
    });
    req
}

fn dollars() -> fe::FeParamGetTiposMonedasResponse {
    fe::FeParamGetTiposMonedasResponse {
        fe_param_get_tipos_monedas_result: Some(fe::MonedaResponse {
            result_get: Some(fe::ArrayOfMoneda {
                moneda: vec![
                    fe::Moneda {
                        id: Some("DOL".into()),
                        desc: None,
                        fch_desde: Some("20000101".into()),
                        fch_hasta: None,
                    }
                    .into(),
                ],
            }),
            errors: None,
            events: None,
        }),
    }
}

fn quote(date: &str, rate: &str) -> fe::FeParamGetCotizacionResponse {
    fe::FeParamGetCotizacionResponse {
        fe_param_get_cotizacion_result: Some(fe::FeCotizacionResponse {
            result_get: Some(fe::Cotizacion {
                mon_id: Some("DOL".into()),
                mon_cotiz: rate.parse().unwrap(),
                fch_cotiz: Some(date.into()),
            }),
            errors: None,
            events: None,
        }),
    }
}

#[test]
fn wsfe_foreign_quote_and_recovery_keep_all_six_decimal_places() {
    let env = Environment::Production;
    let scope = scope(env, ISSUER).unwrap();
    let catalog = dollars();
    for (kind, same) in [
        (1, false),
        (6, true),
        (11, true),
        (4, false),
        (9, true),
        (15, false),
    ] {
        let req = foreign_request(kind, same);
        let summary = validate_for(env, ISSUER, &req).unwrap();
        assert_eq!(summary.currency, "DOL");
        // Monday issue, with Friday explicitly marked as a market closure.
        let query = domestic::quote_request(&scope, &req, ISSUE, &catalog).unwrap();
        assert_eq!(query.fch_cotiz.as_deref(), Some("20261210"));
        assert_eq!(query.mon_id.as_deref(), Some("DOL"));
        let build = |day, rate| {
            domestic::quoted_request(&scope, &req, ISSUE, &catalog, &query, &quote(day, rate))
        };
        assert!(build("20261211", "1000.123456").is_err());
        assert!(build("20261210", "1000.123455").is_err());
        let prepared = build("20261210", "1000.123456").unwrap();
        let local = domestic::build(&scope, &req, ISSUE, None).unwrap().0;
        assert_eq!(prepared, local);
        let (header, detail) = response::expected(&prepared).unwrap();
        assert_eq!(header.cbte_tipo, i32::from(kind));
        assert_eq!(detail.mon_id.as_deref(), Some("DOL"));
        assert_eq!(
            detail.can_mis_mon_ext.as_deref(),
            Some(if same { "S" } else { "N" })
        );
        let mut reply = lookup_reply(&prepared);
        lookup_row(&mut reply).mon_cotiz = Some("1.000123456E3".parse().unwrap());
        let recovered = response::recovered(&local, &reply)
            .bound(response::fingerprint(env, ISSUER, &req).unwrap());
        assert_eq!(recovered.state, State::Approved);
        let bytes = pdf_for(env, ISSUER, &req, &recovered, Paper::A4).unwrap();
        assert!(contains(&bytes, b"USD"));
        let (document, _, _) = print::approved_document(env, ISSUER, &req, &recovered).unwrap();
        let decoded = arca_rs_documents::Document::from_qr_url(&document.qr_url()).unwrap();
        assert_eq!(decoded.data().exchange_rate, "1000.123456");
        assert_eq!(decoded.data().amount, summary.total);
        assert_eq!(decoded.data().currency, "DOL");
        for bad in ["1000.123457", "1000.1234561", "0", "1e90"] {
            lookup_row(&mut reply).mon_cotiz = Some(bad.parse().unwrap());
            assert_eq!(response::recovered(&local, &reply).state, State::Conflict);
        }
    }
}

#[test]
fn domestic_fx_blocks_invalid_rules_and_mismatched_originals() {
    let s = scope(Environment::Production, ISSUER).unwrap();
    let bad = |r: &Request| assert!(validate_for(s.environment, ISSUER, r).is_err());
    for kind in [19, 201, 206, 211] {
        bad(&foreign_request(kind, true));
    }
    let mut anon = foreign_request(11, true);
    anon.document_type = 99;
    anon.document_number = 0;
    anon.identification_not_required = true;
    bad(&anon);
    let mut req = foreign_request(6, true);
    req.foreign.as_mut().unwrap().closures = vec!["20261232".into()];
    bad(&req);
    req.foreign.as_mut().unwrap().closures.clear();
    assert!(validate_for(s.environment, ISSUER, &req).is_ok());
    for currency in ["PES", "usd", "DOLX"] {
        req.foreign.as_mut().unwrap().currency = currency.into();
        bad(&req);
    }
    req.foreign.as_mut().unwrap().currency = "DOL".into();
    for rate in ["0", "1.2345678", "12345", "1e2", "-1"] {
        req.foreign.as_mut().unwrap().rate = rate.into();
        bad(&req);
    }
    let mut note = foreign_request(8, true);
    note.originals.push(Original {
        voucher_type: 6,
        point_of_sale: 2,
        number: 4,
        issue_date: ISSUE.into(),
    });
    let same = lookup_reply(&payload(&foreign_request(6, true)));
    let other = lookup_reply(&payload(&request(6)));
    assert!(domestic::build(&s, &note, ISSUE, Some(&[same])).is_ok());
    assert!(domestic::build(&s, &note, ISSUE, Some(&[other])).is_err());
}

fn goods_export() -> Request {
    let mut req = request(19);
    req.concept = 1;
    let info = req.export.as_mut().unwrap();
    info.export_type = Some(1);
    info.payment_date = None;
    info.incoterms = Some("FOB".into());
    info.incoterms_description = Some("Puerto de prueba".into());
    info.permits = Some(vec![]);
    req
}

#[test]
fn goods_exports_bind_permit_status_destinations_and_incoterms_to_the_document() {
    let env = Environment::Production;
    let s = scope(env, ISSUER).unwrap();
    let mut req = goods_export();
    assert!(validate_for(env, ISSUER, &req).is_ok());
    let base = export::fixture_plan(&s, &req, None).unwrap();
    assert!(base.permit_checks(&s).unwrap().is_empty());
    assert_eq!(
        export_record(&s, &base).permiso_existente.as_deref(),
        Some("N")
    );
    let permit = Permit {
        id: "12345ABCD123456E".into(),
        destination: 212,
    };
    req.export.as_mut().unwrap().permits = Some(vec![permit.clone()]);
    let plan = export::fixture_plan(&s, &req, None).unwrap();
    let mut row = export_record(&s, &plan);
    assert_eq!(row.tipo_expo, 1);
    assert_eq!(row.permiso_existente.as_deref(), Some("S"));
    assert_eq!(row.incoterms.as_deref(), Some("FOB"));
    let checks = plan.permit_checks(&s).unwrap();
    assert_eq!(checks.len(), 1);
    let check = checks[0].request(&s).unwrap();
    assert_eq!(check.dst_merc, 212);
    assert_eq!(check.id_permiso.as_deref(), Some("12345ABCD123456E"));
    let recover = |item| {
        plan.recovery_status(
            &s,
            &ws::FexGetCmpResponse {
                fex_get_cmp_result: Some(ws::FexGetCmpResponseData {
                    fex_result_get: Some(item),
                    fex_err: None,
                    fex_events: None,
                }),
            },
        )
    };
    assert_eq!(recover(row.clone()), arca_rs_invoicing::Decision::Approved);
    row.permisos = None;
    assert_eq!(recover(row), arca_rs_invoicing::Decision::Conflict);
    let receipt = Outcome::authorized(CAE.into(), EXPIRY.into(), false, vec![])
        .bound(response::fingerprint(env, ISSUER, &req).unwrap());
    let bytes = pdf_for(env, ISSUER, &req, &receipt, Paper::A4).unwrap();
    assert!(contains(&bytes, b"Incoterm: FOB"));
    assert!(contains(&bytes, b"12345ABCD123456E"));
    req.export.as_mut().unwrap().permits = Some(vec![permit.clone(), permit]);
    assert!(validate(ISSUER, &req).is_err());
    for field in ["permits", "incoterms"] {
        let mut data = serde_json::to_value(goods_export()).unwrap();
        data["export"].as_object_mut().unwrap().remove(field);
        let invalid = serde_json::from_value(data).unwrap();
        assert!(validate(ISSUER, &invalid).is_err());
    }
}

#[test]
fn other_exports_and_goods_notes_require_matching_original_type_and_payment_fields() {
    let scope = scope(Environment::Production, ISSUER).unwrap();
    let mut other = request(19);
    other.concept = 4;
    other.export.as_mut().unwrap().export_type = Some(4);
    assert!(validate_for(scope.environment, ISSUER, &other).is_ok());
    let original = export_record(&scope, &export::fixture_plan(&scope, &other, None).unwrap());
    assert_eq!(original.tipo_expo, 4);
    other.export.as_mut().unwrap().payment_date = None;
    assert!(validate(ISSUER, &other).is_err());
    let goods = export_record(
        &scope,
        &export::fixture_plan(&scope, &goods_export(), None).unwrap(),
    );
    for (kind, source, mismatch) in [(1, &goods, &original), (4, &original, &goods)] {
        for note_kind in [20, 21] {
            let mut note = export_note(note_kind);
            note.concept = kind;
            note.export.as_mut().unwrap().export_type = Some(kind.into());
            assert!(validate(ISSUER, &note).is_ok());
            assert!(export::fixture_plan(&scope, &note, Some(source)).is_ok());
            assert!(export::fixture_plan(&scope, &note, Some(mismatch)).is_err());
            note.export.as_mut().unwrap().permits = Some(vec![]);
            assert!(validate(ISSUER, &note).is_err());
        }
    }
}

#[test]
fn incoterms_require_a_unique_active_catalog_code() {
    let row = ws::ClsFexResponseInc {
        inc_id: Some("FOB".into()),
        inc_ds: None,
        inc_vig_desde: Some(ISSUE.into()),
        inc_vig_hasta: Some(EXPIRY.into()),
    };
    let catalog = |rows| ws::FexGetParamIncotermsResponse {
        fex_get_param_incoterms_result: Some(ws::FexResponseInc {
            fex_result_get: Some(ws::ArrayOfClsFexResponseInc {
                cls_fex_response_inc: rows,
            }),
            fex_err: None,
            fex_events: None,
        }),
    };
    let valid = catalog(vec![row.clone().into()]);
    assert!(export::check_terms(&valid, "FOB", ISSUE).is_ok());
    assert!(export::check_terms(&valid, "FOB", EXPIRY).is_ok());
    assert!(export::check_terms(&valid, "FOB", "20261225").is_err());
    assert!(export::check_terms(&valid, "CIF", ISSUE).is_err());
    let duplicate = catalog(vec![row.clone().into(), row.into()]);
    assert!(export::check_terms(&duplicate, "FOB", ISSUE).is_err());
}
