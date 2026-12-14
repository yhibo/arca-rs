//! Offline MiPyME cases. Every party, account, amount and response is synthetic.
#![cfg(feature = "specialized")]

use arca_rs::{
    Cuit, Environment, FixedDecimal, Nillable,
    services::{wsfecred as ws, wsfecredagente as adc, wsfecredsca as sca, wsfev1 as fe},
};
use arca_rs_invoicing::{
    Associated, Concept, Currency, Draft, Line, Recipient, Reference, Treatment, VatRate,
    VatStatus, Voucher,
    catalog::Scope,
    specialized::credit::{
        AgentDecision, Channel, DeliveryNote, Evidence, InvoiceTerms, Obligation, Outcome, Role,
    },
};
use std::time::{Duration, Instant};

#[path = "credit/movements.rs"]
mod movements;

const OWNER: i64 = 30_000_000_007;
const BUYER: i64 = 20_000_000_001;
const DATE: &str = "2026-12-10";
const ISSUE: &str = "20261210";
const DUE: &str = "2027-01-12";
const TIME: &str = "2026-12-10T13:12:11";
const AUTH: i64 = 12_345_678_901_234;
const CBU: &str = "0000001700000000000017";
const RECORD: i64 = 50;

fn cuit(n: i64) -> Cuit {
    n.to_string().parse().unwrap()
}
fn n(v: &str) -> FixedDecimal {
    v.parse().unwrap()
}
fn scope(role: Role) -> Scope {
    Scope {
        environment: Environment::Homologation,
        issuer: cuit(if role == Role::Buyer { BUYER } else { OWNER }),
        principal: 1,
        revision: 1,
    }
}
fn evidence(role: Role) -> Evidence {
    Evidence::new(
        &scope(role),
        role,
        DATE,
        Instant::now(),
        Duration::from_secs(60),
    )
    .unwrap()
}
fn obligation() -> ws::ConsultarMontoObligadoRecepcionResponse {
    ws::ConsultarMontoObligadoRecepcionResponse {
        consultar_monto_obligado_recepcion_return: ws::ConsultarMontoObligadoRecepcionReturnType {
            obligado: Some("S".into()),
            monto_desde: Some(n("121")),
            array_observacion: None,
            array_errores: None,
            array_errores_formato: None,
        },
    }
}
fn invoice() -> ws::IdComprobanteType {
    ws::IdComprobanteType {
        cuit_emisor: OWNER,
        cod_tipo_cmp: 201,
        pto_vta: 8,
        nro_cmp: 42,
    }
}
fn account_id() -> ws::IdCtaCteType {
    ws::IdCtaCteType {
        cod_cta_cte: Some(RECORD),
        id_factura: None,
    }
}
fn state(status: &str) -> ws::EstadoCtaCteType {
    ws::EstadoCtaCteType {
        estado: status.into(),
        fecha_hora_estado: TIME.into(),
    }
}
fn bill() -> ws::ComprobanteType {
    ws::ComprobanteType {
        cuit_emisor: OWNER,
        razon_social_emi: "Example".into(),
        cod_tipo_cmp: 201,
        ptovta: 8,
        nro_cmp: 42,
        cuit_receptor: BUYER,
        razon_social_recep: "Buyer".into(),
        tipo_cod_auto: "E".into(),
        cod_autorizacion: AUTH,
        fecha_emision: DATE.into(),
        fecha_puesta_dispo: Some(DATE.into()),
        fecha_ven_pago: Some(DUE.into()),
        fecha_ven_acep: Some("2026-12-29".into()),
        importe_total: n("121"),
        cod_moneda: "PES".into(),
        cotizacion_moneda: n("1"),
        cbu_emisor: Some(CBU.into()),
        alias_emisor: None,
        es_anulacion: None,
        es_post_aceptacion: None,
        id_comprobante_asociado: None,
        referencias_comerciales: None,
        array_subtotales_iva: None,
        array_otros_tributos: None,
        array_items: None,
        datos_generales: None,
        datos_comerciales: None,
        leyenda_comercial: None,
        cod_cta_cte: RECORD,
        estado: ws::EstadoCmpType {
            estado: "Recepcionado".into(),
            fecha_hora_estado: TIME.into(),
        },
        tipo_acep: None,
        fecha_hora_acep: None,
        array_motivos_rechazo: None,
        opcion_transferencia: Some("ADC".into()),
        info_transferencia: None,
    }
}
fn ledger() -> ws::CuentaCorrienteType {
    ws::CuentaCorrienteType {
        cod_cta_cte: RECORD,
        estado_cta_cte: state("Modificable"),
        factura: bill(),
        array_notas_dc_asociadas: None,
        array_formas_cancelacion: None,
        array_retenciones: None,
        array_ajustes_operacion: None,
        importe_inicial: n("121"),
        importe_total_notas_dc: None,
        importe_cancelado: None,
        importe_total_ret_pesos: None,
        importe_embargo_pesos: None,
        saldo_aceptado: None,
        saldo: n("121"),
        cod_moneda: "PES".into(),
        cotizacion_moneda_ult: n("1"),
    }
}
fn detail(record: ws::CuentaCorrienteType) -> ws::ConsultarCtaCteResponse {
    ws::ConsultarCtaCteResponse {
        consultar_cta_cte_return: ws::ConsultarCtaCteReturnType {
            cta_cte: Some(record),
            evento: None,
            array_observaciones: None,
            array_errores: None,
            array_errores_formato: None,
        },
    }
}
fn codes() -> ws::ConsultarCodigoDescripcionReturnType {
    ws::ConsultarCodigoDescripcionReturnType {
        array_codigo_descripcion: Some(ws::ArrayCodigosDescripcionesType {
            codigo_descripcion: vec![ws::CodigoDescripcionType {
                codigo: 1,
                descripcion: "Example".into(),
            }],
        }),
        array_errores_formato: None,
    }
}
fn lines() -> [Line; 1] {
    [Line::new(
        "100".parse().unwrap(),
        Treatment::Taxed(VatRate::Percent21),
    )]
}
fn draft<'a>(issuer: &'a Cuit, buyer: &'a Cuit, lines: &'a [Line]) -> Draft<'a> {
    Draft {
        issuer,
        recipient: Recipient::Taxpayer(buyer, VatStatus::Registered),
        voucher: Voucher::InvoiceA,
        point_of_sale: 8,
        issue_date: ISSUE,
        concept: Concept::Goods,
        currency: Currency::Pesos,
        lines,
        taxes: &[],
        associated: None,
    }
}
fn terms(issuer: &Cuit) -> InvoiceTerms<'_> {
    InvoiceTerms {
        due: "20270112",
        registered_owner: issuer,
        registered_cbu: CBU,
        channel: Channel::Sca,
        delivery_notes: &[],
    }
}
fn item(req: &fe::FeCaeSolicitar) -> &fe::FeCaeDetRequest {
    let r = req.fe_cae_req.as_ref().unwrap();
    let [Nillable::Value(item)] = r.fe_det_req.as_ref().unwrap().fe_cae_det_request.as_slice()
    else {
        panic!("one row required")
    };
    item
}

#[test]
fn stale_evidence_and_cross_role_requests_are_blocked() {
    let s = scope(Role::Issuer);
    let now = Instant::now();
    assert!(Evidence::new(&s, Role::Issuer, DATE, now, Duration::ZERO).is_err());
    assert!(
        Evidence::new(
            &s,
            Role::Issuer,
            DATE,
            now + Duration::from_secs(120),
            Duration::from_secs(1)
        )
        .is_err()
    );
    let issuer = evidence(Role::Issuer);
    let p = issuer.threshold(&cuit(BUYER), DATE).unwrap();
    assert_eq!(p.request(&s, DATE).unwrap().fecha_emision, DATE);
    assert!(p.request(&s, "2026-12-11").is_err());
    assert!(p.request(&Scope { revision: 2, ..s }, DATE).is_err());
    assert_eq!(format!("{p:?}"), "Plan([redacted])");
    assert!(evidence(Role::Buyer).threshold(&cuit(OWNER), DATE).is_err());
    assert!(evidence(Role::OpenCirculation).account(&invoice()).is_err());
}

#[test]
fn dated_limit_is_inclusive_and_missing_amount_is_inconclusive() {
    let issuer = evidence(Role::Issuer);
    let p = issuer.threshold(&cuit(BUYER), DATE).unwrap();
    let mut reply = obligation();
    for (total, result) in [
        ("120.99", Obligation::BelowThreshold),
        ("121", Obligation::AtOrAboveThreshold),
    ] {
        assert_eq!(
            p.obligation(&reply, total.parse().unwrap()).unwrap(),
            result
        );
    }
    let amount = "121".parse().unwrap();
    reply.consultar_monto_obligado_recepcion_return.monto_desde = None;
    assert!(p.obligation(&reply, amount).is_err());
    reply.consultar_monto_obligado_recepcion_return.obligado = Some("N".into());
    assert_eq!(
        p.obligation(&reply, amount).unwrap(),
        Obligation::NotObligated
    );
    reply.consultar_monto_obligado_recepcion_return.obligado = None;
    assert!(p.obligation(&reply, amount).is_err());
}

#[test]
fn credit_invoice_uses_verified_cbu_single_row_and_confirmed_delivery_notes() {
    let s = scope(Role::Issuer);
    let e = evidence(Role::Issuer);
    let buyer = cuit(BUYER);
    let lines = lines();
    let d = draft(&s.issuer, &buyer, &lines).validate().unwrap();
    let p = e.threshold(&buyer, DATE).unwrap();
    let mut terms = terms(&s.issuer);
    let key = ws::IdComprobanteType {
        cod_tipo_cmp: 91,
        ..invoice()
    };
    let delivery = || DeliveryNote {
        id: &key,
        buyer: &buyer,
        issued: ISSUE,
    };
    let notes = [delivery()];
    terms.delivery_notes = &notes;
    let planned = p.invoice(&obligation(), &d, 42, &terms).unwrap();
    let req = planned.request(&s, DATE).unwrap();
    let header = req
        .fe_cae_req
        .as_ref()
        .unwrap()
        .fe_cab_req
        .as_ref()
        .unwrap();
    assert_eq!((header.cbte_tipo, header.cant_reg), (201, 1));
    assert_eq!(item(req).fch_vto_pago.as_deref(), Some("20270112"));
    assert_eq!(item(req).cbtes_asoc.as_ref().unwrap().cbte_asoc.len(), 1);
    let [Nillable::Value(bank), Nillable::Value(channel)] =
        item(req).opcionales.as_ref().unwrap().opcional.as_slice()
    else {
        panic!("expected FCE options")
    };
    assert_eq!(bank.id.as_deref(), Some("2101"));
    assert_eq!(bank.valor.as_deref(), Some(CBU));
    assert_eq!(channel.valor.as_deref(), Some("SCA"));
    assert_eq!(
        planned
            .lookup()
            .unwrap()
            .request(&s, DATE)
            .unwrap()
            .fe_comp_cons_req
            .as_ref()
            .unwrap()
            .cbte_nro,
        42
    );
    let duplicates = [delivery(), delivery()];
    terms.delivery_notes = &duplicates;
    assert!(p.invoice(&obligation(), &d, 42, &terms).is_err());
    terms.delivery_notes = &[];
    terms.registered_cbu = "short";
    assert!(p.invoice(&obligation(), &d, 42, &terms).is_err());
    terms.registered_cbu = CBU;
    terms.registered_owner = &buyer;
    assert!(p.invoice(&obligation(), &d, 42, &terms).is_err());
}

#[test]
fn both_cbu_blocks_must_pass_independent_checks_before_issuing_or_recovering() {
    let s = scope(Role::Issuer);
    let e = evidence(Role::Issuer);
    let buyer = cuit(BUYER);
    let lines = lines();
    let d = draft(&s.issuer, &buyer, &lines).validate().unwrap();
    let p = e.threshold(&buyer, DATE).unwrap();
    let mut terms = terms(&s.issuer);
    let account = e.account(&invoice()).unwrap();
    // Synthetic institution 000. The second vector uses BCRA's example
    // second block from SNP3016 p. 23. The last has a zero check digit.
    for cbu in [CBU, "0001234202051342910056", "0003210800000000000130"] {
        terms.registered_cbu = cbu;
        let mut data = ledger();
        data.factura.cbu_emisor = Some(cbu.into());
        p.invoice(&obligation(), &d, 42, &terms).unwrap();
        account.recover(&detail(data)).unwrap();
    }
    for cbu in [
        "0000001600000000000017", // wrong bank check digit
        "0000001700000000000016", // wrong account check digit
        "0000002700000000000017", // changed branch
        "0000001700000000000027", // changed account
        "0000000000000000000000",
        "000000170000000000001X",
    ] {
        terms.registered_cbu = cbu;
        let mut data = ledger();
        data.factura.cbu_emisor = Some(cbu.into());
        let error = p.invoice(&obligation(), &d, 42, &terms).unwrap_err();
        assert_eq!(error.field, "2101");
        assert!(!format!("{error:?}").contains(cbu));
        assert!(account.recover(&detail(data)).is_err());
    }
}

#[test]
fn issue_guard_checks_request_date_payment_terms_and_supported_classes() {
    let s = scope(Role::Issuer);
    let buyer = cuit(BUYER);
    let e = evidence(Role::Issuer);
    let lines = lines();
    let mut terms = terms(&s.issuer);
    let base = draft(&s.issuer, &buyer, &lines);
    let p = e.threshold(&buyer, DATE).unwrap();
    for (date, iso, allowed) in [
        ("20261211", "2026-12-11", true),
        ("20261212", "2026-12-12", false),
        ("20261204", "2026-12-04", false),
    ] {
        let d = Draft {
            issue_date: date,
            ..base
        }
        .validate()
        .unwrap();
        assert!(p.invoice(&obligation(), &d, 1, &terms).is_err());
        assert_eq!(
            e.threshold(&buyer, iso)
                .unwrap()
                .invoice(&obligation(), &d, 1, &terms)
                .is_ok(),
            allowed
        );
    }
    let d = Draft {
        voucher: Voucher::InvoiceB,
        recipient: Recipient::Taxpayer(&buyer, VatStatus::Exempt),
        ..base
    }
    .validate()
    .unwrap();
    p.invoice(&obligation(), &d, 1, &terms).unwrap();
    let c = [Line::new("121".parse().unwrap(), Treatment::ClassC)];
    let d = Draft {
        voucher: Voucher::InvoiceC,
        lines: &c,
        ..base
    }
    .validate()
    .unwrap();
    p.invoice(&obligation(), &d, 1, &terms).unwrap();
    terms.due = "20261209";
    assert!(p.invoice(&obligation(), &d, 1, &terms).is_err());
}

#[test]
fn note_direction_tracks_registry_rejection_and_uses_no_bank_data() {
    let s = scope(Role::Issuer);
    let e = evidence(Role::Issuer);
    let buyer = cuit(BUYER);
    let lines = lines();
    let reference = [Reference {
        issuer: &s.issuer,
        voucher: Voucher::InvoiceA,
        point_of_sale: 8,
        number: 42,
        issue_date: ISSUE,
        currency: "PES",
    }];
    let note = Draft {
        voucher: Voucher::CreditA,
        associated: Some(Associated::Vouchers(&reference)),
        ..draft(&s.issuer, &buyer, &lines)
    };
    for (account_state, invoice_state, expected) in [
        ("Modificable", "Recepcionado", "N"),
        ("Rechazada", "Rechazado", "S"),
    ] {
        let mut data = ledger();
        data.estado_cta_cte = state(account_state);
        data.factura.estado.estado = invoice_state.into();
        let reply = detail(data);
        let account = e.account(&invoice()).unwrap().recover(&reply).unwrap();
        let plan = account.note(&note.validate().unwrap(), 8).unwrap();
        let row = item(plan.request(&s, DATE).unwrap());
        let [Nillable::Value(opt)] = row.opcionales.as_ref().unwrap().opcional.as_slice() else {
            panic!("one note option required")
        };
        assert_eq!(
            (opt.id.as_deref(), opt.valor.as_deref()),
            (Some("22"), Some(expected))
        );
        let [Nillable::Value(link)] = row.cbtes_asoc.as_ref().unwrap().cbte_asoc.as_slice() else {
            panic!("one reference required")
        };
        assert_eq!(link.tipo, 201);
        assert!(row.fch_vto_pago.is_none());
        let debit = Draft {
            voucher: Voucher::DebitA,
            ..note
        }
        .validate()
        .unwrap();
        assert_eq!(account.note(&debit, 8).is_ok(), expected == "N");
    }
}

#[test]
fn recovering_the_authorized_wsfe_invoice_requires_an_exact_business_match() {
    let s = scope(Role::Issuer);
    let e = evidence(Role::Issuer);
    let buyer = cuit(BUYER);
    let lines = lines();
    let d = draft(&s.issuer, &buyer, &lines).validate().unwrap();
    let p = e
        .threshold(&buyer, DATE)
        .unwrap()
        .invoice(&obligation(), &d, 42, &terms(&s.issuer))
        .unwrap();
    let row = item(p.request(&s, DATE).unwrap()).clone();
    let mut reply = fe::FeCompConsultarResponse {
        fe_comp_consultar_result: Some(fe::FeCompConsultaResponse {
            events: None,
            errors: None,
            result_get: Some(fe::FeCompConsResponse {
                concepto: row.concepto,
                doc_tipo: row.doc_tipo,
                doc_nro: row.doc_nro,
                cbte_desde: row.cbte_desde,
                cbte_hasta: row.cbte_hasta,
                cbte_fch: row.cbte_fch,
                imp_total: row.imp_total,
                imp_tot_conc: row.imp_tot_conc,
                imp_neto: row.imp_neto,
                imp_op_ex: row.imp_op_ex,
                imp_trib: row.imp_trib,
                imp_iva: row.imp_iva,
                fch_serv_desde: row.fch_serv_desde,
                fch_serv_hasta: row.fch_serv_hasta,
                fch_vto_pago: row.fch_vto_pago,
                mon_id: row.mon_id,
                mon_cotiz: row.mon_cotiz,
                can_mis_mon_ext: row.can_mis_mon_ext,
                condicion_iva_receptor_id: row.condicion_iva_receptor_id,
                cbtes_asoc: row.cbtes_asoc,
                tributos: row.tributos,
                iva: row.iva,
                opcionales: row.opcionales,
                compradores: row.compradores,
                periodo_asoc: row.periodo_asoc,
                actividades: row.actividades,
                resultado: Some("A".into()),
                cod_autorizacion: Some(AUTH.to_string()),
                emision_tipo: Some("CAE".into()),
                fch_vto: Some("20261220".into()),
                fch_proceso: None,
                observaciones: None,
                pto_vta: 8,
                cbte_tipo: 201,
            }),
        }),
    };
    use arca_rs_invoicing::Decision;
    assert_eq!(p.recovery_status(&reply), Decision::Approved);
    let mut response = fe::FeCaeSolicitarResponse {
        fe_cae_solicitar_result: Some(fe::FeCaeResponse {
            fe_cab_resp: Some(fe::FeCaeCabResponse {
                cuit: OWNER,
                pto_vta: 8,
                cbte_tipo: 201,
                cant_reg: 1,
                resultado: Some("A".into()),
                reproceso: None,
                fch_proceso: None,
            }),
            fe_det_resp: Some(fe::ArrayOfFecaeDetResponse {
                fe_cae_det_response: vec![
                    fe::FeCaeDetResponse {
                        concepto: row.concepto,
                        doc_tipo: row.doc_tipo,
                        doc_nro: row.doc_nro,
                        cbte_desde: 42,
                        cbte_hasta: 42,
                        cbte_fch: Some(DATE.replace('-', "")),
                        resultado: Some("A".into()),
                        observaciones: None,
                        cae: Some(AUTH.to_string()),
                        cae_fch_vto: Some("20261220".into()),
                    }
                    .into(),
                ],
            }),
            errors: None,
            events: None,
        }),
    };
    assert_eq!(p.decision(&response), Decision::Approved);
    response
        .fe_cae_solicitar_result
        .as_mut()
        .unwrap()
        .fe_cab_resp
        .as_mut()
        .unwrap()
        .cbte_tipo = 1;
    assert_eq!(p.decision(&response), Decision::Pending);
    assert_eq!(p.recover(&reply).unwrap().cbte_tipo, 201);
    reply
        .fe_comp_consultar_result
        .as_mut()
        .unwrap()
        .result_get
        .as_mut()
        .unwrap()
        .opcionales = None;
    assert_eq!(p.recovery_status(&reply), Decision::Conflict);
    assert!(p.recover(&reply).is_err());
}

#[test]
fn registry_pages_preserve_counterparty_range_and_require_continuation_evidence() {
    let s = scope(Role::Buyer);
    let e = evidence(Role::Buyer);
    let q = e.vouchers(&cuit(OWNER), DATE, DATE).unwrap();
    let mut reply = ws::ConsultarComprobantesResponse {
        consultar_cmp_return: ws::ConsultarCmpReturnType {
            array_comprobantes: Some(ws::ArrayComprobantesType {
                comprobante: vec![bill()],
            }),
            nro_pagina: Some(1),
            hay_mas: Some("S".into()),
            evento: None,
            array_observaciones: None,
            array_errores: None,
            array_errores_formato: None,
        },
    };
    let second = q.page(&reply).unwrap().next.unwrap();
    let mut contradicted = reply.clone();
    contradicted
        .consultar_cmp_return
        .array_comprobantes
        .as_mut()
        .unwrap()
        .comprobante[0]
        .tipo_cod_auto = "X".into();
    assert!(q.page(&contradicted).is_err());
    assert_eq!(second.request(&s, DATE).unwrap().nro_pagina, Some(2));
    assert_eq!(
        second.request(&s, DATE).unwrap().fecha,
        q.request(&s, DATE).unwrap().fecha
    );
    assert!(second.page(&reply).is_err());
    reply.consultar_cmp_return.nro_pagina = Some(2);
    reply.consultar_cmp_return.hay_mas = None;
    assert!(second.page(&reply).is_err());
    reply.consultar_cmp_return.hay_mas = Some("N".into());
    assert!(second.page(&reply).unwrap().next.is_none());
    reply
        .consultar_cmp_return
        .array_comprobantes
        .as_mut()
        .unwrap()
        .comprobante
        .push(bill());
    assert!(second.page(&reply).is_err());
}

fn account_page(page: i16, more: &str, record: i64, number: i64) -> ws::ConsultarCtasCtesResponse {
    ws::ConsultarCtasCtesResponse {
        consultar_ctas_ctes_return: ws::ConsultarCtasCtesReturnType {
            array_infos_cta_cte: Some(ws::ArrayInfosCtaCteType {
                info_cta_cte: vec![ws::InfoCtaCteType {
                    cod_cta_cte: record,
                    estado_cta_cte: state("Modificable"),
                    id_factura_credito: ws::IdComprobanteType {
                        nro_cmp: number,
                        ..invoice()
                    },
                    importe_total_fc: n("121"),
                    saldo: n("121"),
                    saldo_aceptado: None,
                    cod_moneda: "PES".into(),
                    opcion_transferencia: "ADC".into(),
                }],
            }),
            nro_pagina: Some(page),
            hay_mas: Some(more.into()),
            evento: None,
            array_observaciones: None,
            array_errores: None,
            array_errores_formato: None,
        },
    }
}

#[test]
fn two_account_pages_keep_the_same_role_party_and_filters_then_recover_the_second() {
    let s = scope(Role::Buyer);
    let e = evidence(Role::Buyer);
    let query = e.accounts(&cuit(OWNER), "2026-12-01", DATE).unwrap();
    let first = account_page(1, "S", RECORD, 42);
    let page = query.page(&first).unwrap();
    assert_eq!(page.rows[0].cod_cta_cte, RECORD);
    let second = page.next.unwrap();
    let mut expected = query.request(&s, DATE).unwrap().clone();
    assert_eq!(expected.nro_pagina, Some(1));
    expected.nro_pagina = Some(2);
    assert_eq!(second.request(&s, DATE).unwrap(), &expected);
    assert!(second.page(&first).is_err());
    let mut reply = account_page(2, "N", RECORD + 1, 43);
    assert!(query.page(&reply).is_err());
    let page = second.page(&reply).unwrap();
    assert!(page.next.is_none());
    let [summary] = page.rows else {
        panic!("expected exactly one account")
    };
    assert_eq!(summary.cod_cta_cte, RECORD + 1);
    assert_eq!(summary.id_factura_credito.nro_cmp, 43);
    let lookup = e.account(&summary.id_factura_credito).unwrap();
    assert!(lookup.recover(&detail(ledger())).is_err());
    let mut updated = ledger();
    updated.factura.nro_cmp = 43;
    updated.cod_cta_cte = RECORD + 1;
    updated.factura.cod_cta_cte = RECORD + 1;
    let full = detail(updated);
    let recovered = lookup.recover(&full).unwrap();
    assert_eq!(recovered.detail().cod_cta_cte, summary.cod_cta_cte);
    reply.consultar_ctas_ctes_return.hay_mas = None;
    assert!(second.page(&reply).is_err());
    reply.consultar_ctas_ctes_return.hay_mas = Some("N".into());
    reply.consultar_ctas_ctes_return.array_infos_cta_cte = None;
    assert!(second.page(&reply).is_err());
}

#[test]
fn acceptance_and_rejection_check_scope_amount_and_result_identity() {
    let s = scope(Role::Buyer);
    let buyer = evidence(Role::Buyer);
    let issuer = evidence(Role::Issuer);
    let query = buyer.account(&invoice()).unwrap();
    let mut data = ledger();
    data.factura.opcion_transferencia = Some("SCA".into());
    let reply = detail(data);
    let a = query.recover(&reply).unwrap();
    let net = "121".parse().unwrap();
    let p = a.accept(net).unwrap();
    assert_eq!(
        p.request(&s, DATE).unwrap().informa_cbu.as_deref(),
        Some("N")
    );
    assert!(a.accept("120".parse().unwrap()).is_err());
    let seller = issuer.account(&invoice()).unwrap().recover(&reply).unwrap();
    assert!(seller.accept(net).is_err());
    assert!(a.change_channel(Channel::Adc).is_err());
    assert!(seller.change_channel(Channel::Sca).is_err());
    seller.change_channel(Channel::Adc).unwrap();
    let mut reply = ws::AceptarFeCredResponse {
        operacion_fe_cred_return: ws::OperacionFeCredReturnType {
            resultado: "A".into(),
            id_cta_cte: account_id(),
            evento: None,
            array_observaciones: None,
            array_errores: None,
            array_errores_formato: None,
        },
    };
    assert_eq!(p.review(&reply).unwrap(), Outcome::Approved);
    reply.operacion_fe_cred_return.resultado = "O".into();
    assert_eq!(p.review(&reply).unwrap(), Outcome::Observed);
    reply.operacion_fe_cred_return.resultado = "R".into();
    assert!(p.review(&reply).is_err());
    reply.operacion_fe_cred_return.array_errores = codes().array_codigo_descripcion;
    assert_eq!(p.review(&reply).unwrap(), Outcome::Rejected);
    reply.operacion_fe_cred_return.id_cta_cte.cod_cta_cte = Some(RECORD + 1);
    assert!(p.review(&reply).is_err());
    let reasons = ws::ConsultarTiposMotivosRechazoResponse {
        codigo_descripcion_return: codes(),
    };
    a.reject(&reasons, 1, "Example").unwrap();
    assert!(a.reject(&reasons, 1, " ").is_err());
    assert!(a.reject(&reasons, 2, "Example").is_err());
}

#[test]
fn reject_only_a_received_note_in_this_open_account() {
    let e = evidence(Role::Buyer);
    let query = e.account(&invoice()).unwrap();
    let mut record = ledger();
    record.array_notas_dc_asociadas = Some(ws::ArrayComprobantesType {
        comprobante: vec![ws::ComprobanteType {
            cod_tipo_cmp: 203,
            es_anulacion: Some("N".into()),
            es_post_aceptacion: Some("N".into()),
            cbu_emisor: None,
            id_comprobante_asociado: Some(invoice()),
            ..bill()
        }],
    });
    let reply = detail(record.clone());
    let account = query.recover(&reply).unwrap();
    let reasons = ws::ConsultarTiposMotivosRechazoResponse {
        codigo_descripcion_return: codes(),
    };
    let note = ws::IdComprobanteType {
        cod_tipo_cmp: 203,
        ..invoice()
    };
    account.reject_note(&note, &reasons, 1, "Example").unwrap();
    assert!(
        account
            .reject_note(&invoice(), &reasons, 1, "Example")
            .is_err()
    );
    assert!(account.accept("121".parse().unwrap()).is_err());
    record
        .array_notas_dc_asociadas
        .as_mut()
        .unwrap()
        .comprobante[0]
        .cod_cta_cte += 1;
    assert!(query.recover(&detail(record)).is_err());
    let mut expired = ledger();
    expired.factura.fecha_ven_acep = Some("2026-12-09".into());
    let reply = detail(expired);
    assert!(
        query
            .recover(&reply)
            .unwrap()
            .reject(&reasons, 1, "Example")
            .is_err()
    );
}

#[test]
fn accepted_adc_allows_full_payment_or_reporting_and_sca_allows_neither() {
    let buyer = evidence(Role::Buyer);
    let seller = evidence(Role::Issuer);
    let mut data = ledger();
    data.estado_cta_cte = state("Aceptada");
    data.factura.estado.estado = "Aceptado".into();
    data.saldo_aceptado = Some(n("121"));
    let forms = ws::ConsultarTiposFormasCancelacionResponse {
        codigo_descripcion_return: codes(),
    };
    let agent = cuit(BUYER);
    let accounts = ws::ConsultarCuentasEnAgtDptoCltvResponse {
        consultar_cuentas_en_agt_dpto_cltv_return: ws::ConsultarCuentasEnAgtDptoCltvReturnType {
            array_cuentas_en_agente: Some(ws::ArrayCuentasEnAgenteType {
                cuenta_en_agente: vec![ws::CuentaEnAgenteType {
                    cuit_agente: BUYER,
                    razon_social_agente: None,
                    id_cuenta: "Example".into(),
                    denominacion: None,
                }],
            }),
            array_observacion: None,
            array_errores: None,
            array_errores_formato: None,
        },
    };
    for channel in ["ADC", "SCA"] {
        data.factura.opcion_transferencia = Some(channel.into());
        let reply = detail(data.clone());
        let b = buyer.account(&invoice()).unwrap().recover(&reply).unwrap();
        let s = seller.account(&invoice()).unwrap().recover(&reply).unwrap();
        assert_eq!(
            b.settle("121".parse().unwrap(), &forms, 1).is_ok(),
            channel == "ADC"
        );
        assert!(b.settle("120".parse().unwrap(), &forms, 1).is_err());
        assert_eq!(
            s.report_to_agent(&accounts, &agent, "Example").is_ok(),
            channel == "ADC"
        );
        assert!(s.report_to_agent(&accounts, &agent, "Different").is_err());
        assert!(s.change_channel(Channel::Sca).is_err());
    }
}

#[test]
fn registry_history_and_delivery_notes_reconcile_against_original_keys() {
    let e = evidence(Role::Issuer);
    let reply = detail(ledger());
    let account = e.account(&invoice()).unwrap().recover(&reply).unwrap();
    let history = account.history().unwrap();
    let mut states = ws::ConsultarHistorialEstadosCtaCteResponse {
        consultar_historial_estados_cta_cte_return: ws::ConsultarHistorialEstadosCtaCteReturnType {
            id_cta_cte: account_id(),
            array_historial_estados: ws::ArrayHistorialEstadosCtaCteType {
                estado_historico: vec![state("Modificable")],
            },
            array_errores: None,
            array_errores_formato: None,
        },
    };
    assert_eq!(history.review(&states).unwrap().len(), 1);
    states
        .consultar_historial_estados_cta_cte_return
        .array_historial_estados
        .estado_historico
        .clear();
    assert!(history.review(&states).is_err());
    let notes = account.delivery_notes().unwrap();
    let key = ws::IdComprobanteType {
        cod_tipo_cmp: 91,
        ..invoice()
    };
    let reply = ws::ObtenerRemitosResponse {
        obtener_remitos_return: ws::ObtenerRemitosReturnType {
            array_ids_remitos: Some(ws::ArrayIdsComprobantesType {
                ids_comprobantes: vec![key.clone()],
            }),
            array_errores: None,
            array_errores_formato: None,
        },
    };
    notes.review(&reply, &[key]).unwrap();
    assert!(notes.review(&reply, &[invoice()]).is_err());
    let mut invalid = reply.clone();
    invalid
        .obtener_remitos_return
        .array_ids_remitos
        .as_mut()
        .unwrap()
        .ids_comprobantes[0] = invoice();
    assert!(notes.review(&invalid, &[invoice()]).is_err());
}

#[test]
fn reconcile_account_and_invoice_histories_against_a_fresh_detail_in_either_order() {
    let e = evidence(Role::Issuer);
    let s = scope(Role::Issuer);
    let mut data = ledger();
    data.estado_cta_cte = state("Aceptada");
    data.factura.estado.estado = "Aceptado".into();
    data.factura.estado.fecha_hora_estado = "2026-12-10T13:12:11-03:00".into();
    data.saldo_aceptado = Some(n("121"));
    let reply = detail(data);
    let account = e.account(&invoice()).unwrap().recover(&reply).unwrap();
    let plan = account.invoice_history().unwrap();
    assert_eq!(plan.request(&s, DATE).unwrap().id_comprobante, invoice());
    let mut accounts = ws::ConsultarHistorialEstadosCtaCteResponse {
        consultar_historial_estados_cta_cte_return: ws::ConsultarHistorialEstadosCtaCteReturnType {
            id_cta_cte: account_id(),
            array_historial_estados: ws::ArrayHistorialEstadosCtaCteType {
                estado_historico: vec![
                    state("Aceptada"),
                    ws::EstadoCtaCteType {
                        estado: "Modificable".into(),
                        fecha_hora_estado: "2026-12-10T13:12:10.999".into(),
                    },
                ],
            },
            array_errores: None,
            array_errores_formato: None,
        },
    };
    let states = ws::ConsultarHistorialEstadosComprobanteResponse {
        consultar_historial_estados_comprobante_return:
            ws::ConsultarHistorialEstadosComprobanteReturnType {
                id_comprobante: invoice(),
                array_historial_estados: ws::ArrayHistorialEstadosComprobanteType {
                    estado_historico: vec![
                        ws::EstadoCmpType {
                            estado: "Recepcionado".into(),
                            fecha_hora_estado: "2026-12-10T16:12:10Z".into(),
                        },
                        ws::EstadoCmpType {
                            estado: "Aceptado".into(),
                            fecha_hora_estado: "2026-12-10T16:12:11Z".into(),
                        },
                    ],
                },
                array_errores: None,
                array_errores_formato: None,
            },
    };
    assert_eq!(plan.review(&states).unwrap().len(), 2);
    account.reconcile_histories(&accounts, &states).unwrap();
    let changed = |status: &str, time: &str| {
        let mut copy = states.clone();
        let row = &mut copy
            .consultar_historial_estados_comprobante_return
            .array_historial_estados
            .estado_historico[1];
        row.estado = status.into();
        row.fecha_hora_estado = time.into();
        copy
    };
    for conflict in [
        changed("Rechazado", "2026-12-10T16:12:11Z"),
        changed("Aceptado", "2026-12-10T16:12:12Z"),
        changed("Aceptado", "2026-12-10T16:12:09Z"),
        changed("Aceptado", TIME),
        changed("Aceptado", "2026-12-10T16:12:11.0000000001Z"),
        changed("Aceptado", "invalid"),
        changed("Unknown", "2026-12-10T16:12:11Z"),
    ] {
        assert!(account.reconcile_histories(&accounts, &conflict).is_err());
    }
    let mut wrong = states.clone();
    wrong
        .consultar_historial_estados_comprobante_return
        .id_comprobante
        .nro_cmp += 1;
    assert!(plan.review(&wrong).is_err());
    let mut rejected = states.clone();
    rejected
        .consultar_historial_estados_comprobante_return
        .array_errores = codes().array_codigo_descripcion;
    assert!(plan.review(&rejected).is_err());
    let rows = &mut accounts
        .consultar_historial_estados_cta_cte_return
        .array_historial_estados
        .estado_historico;
    rows.push(state("Aceptada"));
    assert!(account.reconcile_histories(&accounts, &states).is_err());
    accounts
        .consultar_historial_estados_cta_cte_return
        .id_cta_cte
        .cod_cta_cte = Some(RECORD + 1);
    assert!(account.history().unwrap().review(&accounts).is_err());
}

#[test]
fn conflicting_registry_rates_block_circulation_before_any_decision() {
    let e = evidence(Role::Buyer);
    let q = e.account(&invoice()).unwrap();
    let mut row = ledger();
    row.cotizacion_moneda_ult = n("1.001");
    assert!(q.recover(&detail(row)).is_err());
    let mut row = ledger();
    row.factura.cotizacion_moneda = n("0");
    assert!(q.recover(&detail(row)).is_err());
}

fn sca_item() -> sca::FacturaType {
    sca::FacturaType {
        id_factura: sca::IdComprobanteType {
            cuit_emisor: OWNER,
            tipo_cmp: 201,
            pto_vta: 8,
            nro_cmp: 42,
        },
        tipo_aceptacion: "Expresa".into(),
        razon_social_emisor: "Example".into(),
        cbu_emisor: None,
        alias_cbu_emisor: None,
        cuit_comprador: BUYER,
        razon_social_comprador: "Buyer".into(),
        informa_cbu_comprador: "N".into(),
        cbu_validada: None,
        cbu_comprador: None,
        error_validacion_cbu: None,
        fecha_emision: DATE.into(),
        fecha_vencimiento_pago: DUE.into(),
        saldo_aceptado: n("121"),
        cod_moneda: "PES".into(),
        estado_factura: "D".into(),
        fecha_hora_disponible: TIME.into(),
        fecha_hora_lectura_sca: Some(TIME.into()),
        fecha_hora_confirmacion_sca: None,
    }
}

fn sca_reply() -> sca::ConfirmarRecepcionFacturasResponse {
    sca::ConfirmarRecepcionFacturasResponse {
        resultado: sca::ConfirmarFacturasRecibidasReturnType {
            evento: None,
            errores: None,
            errores_formato: None,
            resultados: sca::ArrayResultadosConfirmacionFacturasType {
                resultado: vec![sca::ConfirmacionFacturaResultadoType {
                    id_factura: sca_item().id_factura,
                    resultado: "A".into(),
                    errores: None,
                }],
            },
        },
    }
}

#[test]
fn sca_receipt_needs_a_pending_item_and_a_matching_single_result() {
    let e = evidence(Role::OpenCirculation);
    let mut row = sca_item();
    assert!(e.receive_sca(&row).is_err());
    row.estado_factura = "P".into();
    assert!(evidence(Role::Issuer).receive_sca(&row).is_err());
    let p = e.receive_sca(&row).unwrap();
    let mut reply = sca_reply();
    assert_eq!(p.review(&reply).unwrap(), Outcome::Approved);
    reply.resultado.resultados.resultado[0].id_factura.nro_cmp += 1;
    assert!(p.review(&reply).is_err());
    reply.resultado.resultados.resultado.clear();
    assert!(p.review(&reply).is_err());
}

fn adc_item() -> adc::FacturaInformadaType {
    adc::FacturaInformadaType {
        id_factura: adc::IdComprobanteType {
            cuit_emisor: OWNER,
            tipo_cmp: 201,
            pto_vta: 8,
            nro_cmp: 42,
        },
        cuit_comprador: BUYER,
        razon_social_comprador: "Buyer".into(),
        fecha_emision: DATE.into(),
        fecha_vencimiento_pago: DUE.into(),
        saldo_negociable: n("121"),
        cod_moneda: "PES".into(),
        cuenta_agente: adc::CuentaAgenteType {
            cuit_titular: OWNER,
            cuenta_id: "Example".into(),
            denominacion: None,
        },
        estado_informe: "P".into(),
        fecha_hora_disponible: TIME.into(),
        fecha_hora_lectura_agente: Some(TIME.into()),
        fecha_hora_confirmacion_agente: None,
    }
}

#[test]
fn adc_decision_requires_account_ownership_and_catalog_for_rejection() {
    let s = scope(Role::Depository);
    let e = evidence(Role::Depository);
    let mut row = adc_item();
    let p = e.confirm_agent(&row, AgentDecision::Accept).unwrap();
    assert_eq!(
        p.request(&s, DATE).unwrap().facturas.factura[0].aceptada,
        "S"
    );
    let catalog = adc::ObtenerMotivosRechazoResponse {
        resultado: adc::ConsultaParametricaReturnType {
            parametros: Some(adc::ArrayParametrosType {
                parametros_tipo_codigos_descripciones: None,
                parametros_tipo_codigos_descripciones_string: None,
                parametros_tipo_codigos: Some(adc::ArrayCodigosType { codigo: vec![1] }),
                parametros_tipo_codigos_string: None,
            }),
            evento: None,
            errores: None,
            errores_formato: None,
        },
    };
    assert!(
        e.confirm_agent(
            &row,
            AgentDecision::Reject {
                code: 2,
                catalog: &catalog
            }
        )
        .is_err()
    );
    let p = e
        .confirm_agent(
            &row,
            AgentDecision::Reject {
                code: 1,
                catalog: &catalog,
            },
        )
        .unwrap();
    assert_eq!(
        p.request(&s, DATE).unwrap().facturas.factura[0].cod_rechazo,
        Some(1)
    );
    assert_eq!(p.review(&adc_reply()).unwrap(), Outcome::Approved);
    row.cuenta_agente.cuit_titular = BUYER;
    assert!(e.confirm_agent(&row, AgentDecision::Accept).is_err());
}

fn adc_reply() -> adc::ConfirmarFacturasInformadasResponse {
    adc::ConfirmarFacturasInformadasResponse {
        resultado: adc::ConfirmarFacturaInformadaAgenteReturnType {
            evento: None,
            errores: None,
            errores_formato: None,
            resultados: adc::ArrayResultadosConfirmacionFacturasType {
                resultado: vec![adc::ConfirmacionFacturaResultadoType {
                    id_factura: adc_item().id_factura,
                    resultado: "A".into(),
                    errores: None,
                }],
            },
        },
    }
}
