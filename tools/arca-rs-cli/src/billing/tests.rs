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
fn export_is_limited_to_services_and_correlates_request_id() {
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
            assert!(!contains(&local, CAE.as_bytes()));
            let remote = pdf_for(Environment::Homologation, ISSUER, &req, &state, paper).unwrap();
            assert!(contains(&remote, b"SIN VALIDEZ FISCAL"));
            assert!(contains(&remote, CAE.as_bytes()));
            assert!(contains(&remote, b"/Subtype /Image"));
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
            assert!(contains(&pdf, b"TOTAL DOL 100.00"));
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
