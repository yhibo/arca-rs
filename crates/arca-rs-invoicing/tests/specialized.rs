//! Synthetic contract examples for the opt-in, offline workflows.
#![cfg(feature = "specialized")]

use arca_rs::{
    Environment, FixedDecimal, Nillable,
    services::{wsct as t, wsfexv1 as x, wsmtxca as m},
};
use arca_rs_invoicing::{
    Decision,
    catalog::{Coverage, Scope, Snapshot},
    specialized::{export, line_total, mtxca, tourism},
};
use std::time::{Duration, Instant};

const DATE: &str = "2026-12-10";
const COMPACT: &str = "20261210";
const OWNER: i64 = 30_000_000_007;
const AUTH: i64 = 12_345_678_901_234;

fn scope() -> Scope {
    Scope {
        environment: Environment::Homologation,
        issuer: OWNER.to_string().parse().unwrap(),
        principal: 1,
        revision: 2,
    }
}

fn n(s: &str) -> FixedDecimal {
    s.parse().unwrap()
}

#[test]
fn line_totals_keep_twelve_decimal_places_through_discount() {
    for (qty, price, discount, cents) in [
        ("1", "1.005", "0", 100),
        ("1", "1.015", "0", 102),
        ("2.5", "0.006001", "0.010002", 1),
        ("0.000001", "999999999999.999999", "0", 100_000_000),
        ("2", "10", "20", 0),
    ] {
        assert_eq!(
            line_total(&n(qty), &n(price), Some(&n(discount)))
                .unwrap()
                .cents(),
            cents
        );
    }
    for (qty, price, discount) in [
        ("0", "1", "0"),
        ("-1", "1", "0"),
        ("1", "0.0000001", "0"),
        ("1", "2", "2.000001"),
        ("999999999999", "999999999999", "0"),
    ] {
        assert!(line_total(&n(qty), &n(price), Some(&n(discount))).is_err());
    }
}

fn matrix() -> m::ComprobanteType {
    m::ComprobanteType {
        codigo_tipo_comprobante: 1,
        numero_punto_venta: 8,
        numero_comprobante: 42,
        fecha_emision: Some(DATE.into()),
        codigo_tipo_autorizacion: None,
        codigo_autorizacion: None,
        fecha_vencimiento: None,
        codigo_tipo_documento: Some(80),
        numero_documento: Some(20_000_000_001),
        condicion_iva_receptor: Some(1),
        importe_gravado: Some(n("100")),
        importe_no_gravado: None,
        importe_exento: None,
        importe_subtotal: n("100"),
        importe_otros_tributos: None,
        importe_total: n("121"),
        codigo_moneda: "PES".into(),
        cotizacion_moneda: Some(n("1")),
        cancela_en_misma_moneda_extranjera: None,
        observaciones: None,
        codigo_concepto: 1,
        fecha_servicio_desde: None,
        fecha_servicio_hasta: None,
        fecha_vencimiento_pago: None,
        fecha_hora_gen: None,
        array_comprobantes_asociados: None,
        periodo_comprobantes_asociados: None,
        array_otros_tributos: None,
        array_items: m::ArrayItemsType {
            item: vec![m::ItemType {
                unidades_mtx: Some(1),
                codigo_mtx: Some("4006381333931".into()),
                codigo: None,
                descripcion: "Example".into(),
                cantidad: Some(n("2")),
                codigo_unidad_medida: 7,
                precio_unitario: Some(n("55")),
                importe_bonificacion: Some(n("10")),
                codigo_condicion_iva: 5,
                importe_iva: Some(n("21")),
                importe_item: n("121"),
            }],
        },
        array_subtotales_iva: Some(m::ArraySubtotalesIvaType {
            subtotal_iva: vec![m::SubtotalIvaType {
                codigo: 5,
                importe: n("21"),
            }],
        }),
        array_datos_adicionales: None,
        array_compradores: None,
        array_actividades: None,
    }
}

#[test]
fn matrix_units_require_fresh_unambiguous_catalog_evidence() {
    let s = scope();
    let prepared = mtxca::prepare(&s, matrix(), DATE).unwrap();
    let units = |codes: &[i16]| m::ConsultarUnidadesMedidaResponse {
        array_unidades_medida: m::ArrayCodigosDescripcionesType {
            codigo_descripcion: codes
                .iter()
                .map(|&codigo| m::CodigoDescripcionType {
                    codigo,
                    descripcion: "Example".into(),
                })
                .collect(),
        },
        evento: None,
    };
    prepared.check_units(&s, &units(&[7, 8])).unwrap();
    for bad in [units(&[]), units(&[8]), units(&[7, 7])] {
        assert!(prepared.check_units(&s, &bad).is_err());
    }
}

#[test]
fn matrix_checks_gtin_lines_and_the_submission_date() {
    for code in ["96385074", "036000291452", "4006381333931"] {
        assert!(mtxca::valid_gtin(code));
    }
    for code in [
        "00000000",
        "4006381333930",
        "4006381333931 ",
        "03600029145A",
    ] {
        assert!(!mtxca::valid_gtin(code));
    }
    let s = scope();
    let mut d = matrix();
    assert!(mtxca::prepare(&s, d.clone(), "2026-12-15").is_ok());
    assert!(mtxca::prepare(&s, d.clone(), "2026-12-16").is_err());
    d.array_items.item[0].codigo_mtx = Some("4006381333930".into());
    assert_eq!(mtxca::prepare(&s, d, DATE).unwrap_err().field, "codigoMtx");
    let mut d = matrix();
    d.array_items.item[0].importe_iva = Some(n("20"));
    assert_eq!(mtxca::prepare(&s, d, DATE).unwrap_err().field, "importeIVA");
    let mut d = matrix();
    let group = d.array_subtotales_iva.as_mut().unwrap();
    group.subtotal_iva.push(group.subtotal_iva[0].clone());
    assert_eq!(
        mtxca::prepare(&s, d, DATE).unwrap_err().field,
        "arraySubtotalesIVA"
    );
}

#[test]
fn matrix_uses_unrounded_exclusive_prices_on_a_and_inclusive_prices_on_b() {
    let s = scope();
    let mut d = matrix();
    let item = &mut d.array_items.item[0];
    item.cantidad = Some(n("1"));
    item.precio_unitario = Some(n("0.024"));
    item.importe_bonificacion = None;
    item.importe_item = n("0.03");
    item.importe_iva = Some(n("0.01"));
    d.importe_gravado = Some(n("0.02"));
    d.importe_subtotal = n("0.02");
    d.importe_total = n("0.03");
    d.array_subtotales_iva.as_mut().unwrap().subtotal_iva[0].importe = n("0.01");
    mtxca::prepare(&s, d, DATE).unwrap();

    let mut d = matrix();
    d.codigo_tipo_comprobante = 6;
    d.codigo_tipo_documento = Some(96);
    d.numero_documento = Some(12_345_678);
    d.condicion_iva_receptor = Some(5);
    let item = &mut d.array_items.item[0];
    item.cantidad = Some(n("1"));
    item.precio_unitario = Some(n("121"));
    item.importe_bonificacion = None;
    assert!(mtxca::prepare(&s, d.clone(), DATE).is_err());
    d.array_items.item[0].importe_iva = None;
    mtxca::prepare(&s, d, DATE).unwrap();
}

#[test]
fn matrix_reconciles_the_issuer_key_and_full_details() {
    let s = scope();
    let mut d = matrix();
    let prepared = mtxca::prepare(&s, d.clone(), DATE).unwrap();
    assert_eq!(
        prepared
            .lookup(&s)
            .unwrap()
            .consulta_comprobante_request
            .numero_comprobante,
        42
    );
    assert_eq!(format!("{prepared:?}"), "Prepared([redacted])");
    let wrong = Scope {
        revision: 3,
        ..s.clone()
    };
    assert!(prepared.lookup(&wrong).is_err());
    let mut reply = m::AutorizarComprobanteResponse {
        resultado: "A".into(),
        array_errores: None,
        array_observaciones: None,
        evento: None,
        comprobante_response: Some(m::ComprobanteCaeResponseType {
            cuit: OWNER,
            codigo_tipo_comprobante: 1,
            numero_punto_venta: 8,
            numero_comprobante: 42,
            fecha_emision: DATE.into(),
            cae: AUTH,
            fecha_vencimiento_cae: "2026-12-20".into(),
        }),
    };
    assert_eq!(prepared.approval(&s, &reply).unwrap().cae, AUTH);
    assert_eq!(prepared.decision(&s, &reply), Decision::Approved);
    reply.resultado = "O".into();
    assert_eq!(prepared.decision(&s, &reply), Decision::Pending);
    reply.array_observaciones = Some(m::ArrayCodigosDescripcionesType {
        codigo_descripcion: vec![m::CodigoDescripcionType {
            codigo: 504,
            descripcion: "Synthetic".into(),
        }],
    });
    assert_eq!(prepared.decision(&s, &reply), Decision::Observed);
    let mut rejected = reply.clone();
    rejected.resultado = "R".into();
    rejected.comprobante_response = None;
    rejected.array_errores = rejected.array_observaciones.take();
    assert_eq!(prepared.decision(&s, &rejected), Decision::Rejected);
    assert_eq!(prepared.decision(&wrong, &rejected), Decision::Pending);
    reply.comprobante_response.as_mut().unwrap().cuit = 20_000_000_001;
    assert_eq!(prepared.decision(&s, &reply), Decision::Pending);
    assert!(prepared.approval(&s, &reply).is_err());
    d.codigo_tipo_autorizacion = Some("E".into());
    d.codigo_autorizacion = Some(AUTH);
    d.fecha_vencimiento = Some("2026-12-20".into());
    let mut read = m::ConsultarComprobanteResponse {
        comprobante: Some(d),
        array_observaciones: None,
        array_errores: None,
        evento: None,
    };
    assert_eq!(
        prepared.recover(&s, &read).unwrap().codigo_autorizacion,
        Some(AUTH)
    );
    read.comprobante.as_mut().unwrap().array_items.item[0].descripcion = "Changed".into();
    assert_eq!(prepared.recovery_status(&s, &read), Decision::Conflict);
    read.comprobante.as_mut().unwrap().numero_comprobante += 1;
    assert_eq!(prepared.recovery_status(&s, &read), Decision::Pending);
    assert!(prepared.recover(&s, &read).is_err());
}

fn adjustment() -> m::ComprobanteType {
    let mut d = matrix();
    d.codigo_tipo_comprobante = 3;
    d.array_comprobantes_asociados = Some(m::ArrayComprobantesAsociadosType {
        comprobante_asociado: vec![m::ComprobanteAsociadoType {
            codigo_tipo_comprobante: 1,
            numero_punto_venta: 7,
            numero_comprobante: 10,
            cuit: None,
            fecha_emision: None,
        }],
    });
    d.importe_gravado = None;
    d.importe_subtotal = n("0");
    d.importe_total = n("21");
    let item = &mut d.array_items.item[0];
    item.codigo_mtx = Some("7790001001139".into());
    item.cantidad = None;
    item.precio_unitario = None;
    item.importe_bonificacion = None;
    item.importe_item = n("21");
    d
}

#[test]
fn matrix_adjustment_requires_original_and_designated_item() {
    let s = scope();
    let mut d = adjustment();
    mtxca::adjustment(&s, d.clone(), DATE).unwrap();
    assert!(mtxca::prepare(&s, d.clone(), DATE).is_err());
    d.array_items.item[0].precio_unitario = Some(n("0"));
    assert!(mtxca::adjustment(&s, d, DATE).is_err());
    let mut d = adjustment();
    d.array_comprobantes_asociados = None;
    assert!(mtxca::adjustment(&s, d, DATE).is_err());
}

fn contingency(mut d: m::ComprobanteType) -> m::ComprobanteType {
    d.codigo_tipo_autorizacion = Some("A".into());
    d.codigo_autorizacion = Some(AUTH);
    d.fecha_vencimiento = Some("2026-12-15".into());
    d.fecha_hora_gen = Some("2026-12-10T12:34:56".into());
    d
}

#[test]
fn matrix_contingency_checks_grant_period_and_report_deadline() {
    let s = scope();
    let grant = m::CaeaResponseType {
        fecha_proceso: "2026-11-30".into(),
        caea: AUTH,
        periodo: 202612,
        orden: 1,
        fecha_desde: "2026-12-01".into(),
        fecha_hasta: "2026-12-15".into(),
        fecha_tope_informe: "2026-12-23".into(),
        array_observaciones: None,
    };
    let d = contingency(matrix());
    let impossible = m::CaeaResponseType {
        fecha_tope_informe: "2026-12-12".into(),
        ..grant.clone()
    };
    assert!(mtxca::report(&s, d.clone(), &impossible, DATE).is_err());
    assert!(mtxca::prepare(&s, d.clone(), DATE).is_err());
    assert!(mtxca::report(&s, d.clone(), &grant, "2026-12-24").is_err());
    let p = mtxca::report(&s, d.clone(), &grant, "2026-12-23").unwrap();
    let mut reply = m::InformarComprobanteCaeaResponse {
        resultado: "A".into(),
        fecha_proceso: "2026-12-23".into(),
        array_errores: None,
        array_observaciones: None,
        evento: None,
        comprobante_caea_response: Some(m::ComprobanteCaeaResponseType {
            caea: AUTH,
            codigo_tipo_comprobante: 1,
            numero_punto_venta: 8,
            numero_comprobante: 42,
        }),
    };
    assert_eq!(p.acknowledgment(&s, &reply).unwrap().caea, AUTH);
    assert_eq!(p.decision(&s, &reply), Decision::Approved);
    reply.resultado = "O".into();
    reply.array_observaciones = Some(m::ArrayCodigosDescripcionesType {
        codigo_descripcion: vec![m::CodigoDescripcionType {
            codigo: 1104,
            descripcion: "Synthetic".into(),
        }],
    });
    assert_eq!(p.decision(&s, &reply), Decision::Observed);
    reply.comprobante_caea_response.as_mut().unwrap().caea += 1;
    assert_eq!(p.decision(&s, &reply), Decision::Pending);
    assert!(p.acknowledgment(&s, &reply).is_err());
    mtxca::report_adjustment(&s, contingency(adjustment()), &grant, "2026-12-20").unwrap();
    let wrong = m::CaeaResponseType { orden: 2, ..grant };
    assert!(mtxca::report(&s, d, &wrong, "2026-12-20").is_err());
}

fn invoice_e() -> x::ClsFexRequest {
    x::ClsFexRequest {
        id: 89,
        fecha_cbte: Some(COMPACT.into()),
        cbte_tipo: 19,
        punto_vta: 8,
        cbte_nro: 42,
        tipo_expo: 2,
        permiso_existente: None,
        permisos: None,
        dst_cmp: 212,
        cliente: Some("Example".into()),
        cuit_pais_cliente: 0,
        domicilio_cliente: Some("Example address".into()),
        id_impositivo: Some("SYNTHETIC".into()),
        moneda_id: Some("DOL".into()),
        moneda_ctz: Some(n("1000.123456")),
        can_mis_mon_ext: None,
        obs_comerciales: None,
        imp_total: n("100"),
        obs: None,
        cmps_asoc: None,
        forma_pago: Some("Transferencia".into()),
        incoterms: None,
        incoterms_ds: None,
        idioma_cbte: 1,
        items: Some(x::ArrayOfItem {
            item: vec![Nillable::Value(x::Item {
                pro_codigo: None,
                pro_ds: Some("Example".into()),
                pro_qty: n("2"),
                pro_umed: 7,
                pro_precio_uni: n("55"),
                pro_bonificacion: n("10"),
                pro_total_item: n("100"),
            })],
        }),
        opcionales: None,
        fecha_pago: Some("20261211".into()),
        actividades: None,
    }
}

fn original_e() -> x::ClsFexGetCmpr {
    let d = invoice_e();
    x::ClsFexGetCmpr {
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
        fecha_cbte_cae: Some(COMPACT.into()),
        fch_venc_cae: Some("20261220".into()),
        cae: Some(AUTH.to_string()),
        resultado: Some("A".into()),
        motivos_obs: None,
        opcionales: d.opcionales,
        fecha_pago: d.fecha_pago,
        actividades: d.actividades,
    }
}

#[test]
fn export_checks_payment_dates_item_arithmetic_and_nullable_members() {
    let s = scope();
    let d = invoice_e();
    export::prepare(&s, d.clone(), COMPACT, None).unwrap();
    for case in [
        x::ClsFexRequest {
            fecha_pago: None,
            ..d.clone()
        },
        x::ClsFexRequest {
            fecha_pago: Some("20261209".into()),
            ..d.clone()
        },
        x::ClsFexRequest {
            imp_total: n("100.01"),
            ..d.clone()
        },
        x::ClsFexRequest { id: 0, ..d.clone() },
        x::ClsFexRequest {
            moneda_ctz: None,
            ..d.clone()
        },
        x::ClsFexRequest {
            items: Some(x::ArrayOfItem {
                item: vec![Nillable::Nil],
            }),
            ..d.clone()
        },
    ] {
        assert!(export::prepare(&s, case, COMPACT, None).is_err());
    }
    let same = x::ClsFexRequest {
        moneda_ctz: None,
        can_mis_mon_ext: Some("S".into()),
        ..d
    };
    export::prepare(&s, same, COMPACT, None).unwrap();
}

#[test]
fn export_goods_require_matching_permit_evidence() {
    let s = scope();
    let mut d = x::ClsFexRequest {
        tipo_expo: 1,
        fecha_pago: None,
        incoterms: Some("FOB".into()),
        permiso_existente: Some("N".into()),
        ..invoice_e()
    };
    export::prepare(&s, d.clone(), COMPACT, None).unwrap();
    d.permiso_existente = Some("S".into());
    assert!(export::prepare(&s, d.clone(), COMPACT, None).is_err());
    let p = Nillable::Value(x::Permiso {
        id_permiso: Some("12345ABCD123456E".into()),
        dst_merc: 212,
    });
    d.permisos = Some(x::ArrayOfPermiso {
        permiso: vec![p.clone()],
    });
    let prepared = export::prepare(&s, d.clone(), COMPACT, None).unwrap();
    let checks = prepared.permit_checks(&s).unwrap();
    assert_eq!(checks.len(), 1);
    let reply = |status: &str, code| x::FexCheckPermisoResponse {
        fex_check_permiso_result: Some(x::FexResponseCheckPermiso {
            fex_result_get: Some(x::ClsFexResponseCheckPermiso {
                status: Some(status.into()),
            }),
            fex_err: Some(x::ClsFexErr {
                err_code: code,
                err_msg: None,
            }),
            fex_events: None,
        }),
    };
    let valid = checks[0].confirm_permit(&s, &reply("OK", 0)).unwrap();
    assert_eq!(valid.dst_merc, 212);
    assert_eq!(valid.id_permiso.as_deref(), Some("12345ABCD123456E"));
    assert!(checks[0].confirm_permit(&s, &reply("OK", 1)).is_err());
    assert!(checks[0].confirm_permit(&s, &reply("NO", 0)).is_err());
    d.permisos.as_mut().unwrap().permiso.push(p);
    assert!(export::prepare(&s, d, COMPACT, None).is_err());
}

#[test]
fn export_requires_a_supported_language_on_the_issue_date() {
    let s = scope();
    let plan = export::prepare(&s, invoice_e(), COMPACT, None).unwrap();
    assert!(plan.permit_checks(&s).unwrap().is_empty());
    let reply = |idi_id, end: &str| x::FexGetParamIdiomasResponse {
        fex_get_param_idiomas_result: Some(x::FexResponseIdi {
            fex_result_get: Some(x::ArrayOfClsFexResponseIdi {
                cls_fex_response_idi: vec![
                    x::ClsFexResponseIdi {
                        idi_id,
                        idi_ds: None,
                        idi_vig_desde: Some("20010101".into()),
                        idi_vig_hasta: Some(end.into()),
                    }
                    .into(),
                ],
            }),
            fex_err: None,
            fex_events: None,
        }),
    };
    plan.check_language(&s, &reply(1, COMPACT)).unwrap();
    assert!(plan.check_language(&s, &reply(2, COMPACT)).is_err());
    assert!(plan.check_language(&s, &reply(1, "20261209")).is_err());
}

#[test]
fn export_notes_bind_the_original_issuer_and_service_quote() {
    let s = scope();
    let original = original_e();
    for kind in [20, 21] {
        let mut d = x::ClsFexRequest {
            id: 90,
            cbte_tipo: kind,
            cbte_nro: 2,
            fecha_pago: None,
            cmps_asoc: Some(x::ArrayOfCmpAsoc {
                cmp_asoc: vec![Nillable::Value(x::CmpAsoc {
                    cbte_tipo: 19,
                    cbte_punto_vta: 8,
                    cbte_nro: 42,
                    cbte_cuit: OWNER,
                })],
            }),
            ..invoice_e()
        };
        assert!(export::prepare(&s, d.clone(), COMPACT, None).is_err());
        export::prepare(&s, d.clone(), COMPACT, Some(&original)).unwrap();
        let other = Scope {
            issuer: "20000000001".parse().unwrap(),
            ..s.clone()
        };
        assert!(export::prepare(&other, d.clone(), COMPACT, Some(&original)).is_err());
        d.moneda_ctz = Some(n("1000.123455"));
        assert!(export::prepare(&s, d, COMPACT, Some(&original)).is_err());
    }
}

#[test]
fn export_response_and_lookup_check_id_and_details() {
    let s = scope();
    let p = export::prepare(&s, invoice_e(), COMPACT, None).unwrap();
    assert_eq!(p.lookup(&s).unwrap().cmp.unwrap().cbte_nro, 42);
    let mut response = x::FexAuthorizeResponse {
        fex_authorize_result: Some(x::FexResponseAuthorize {
            fex_err: None,
            fex_events: None,
            fex_result_auth: Some(x::ClsFexOutAuthorize {
                id: 89,
                cuit: OWNER,
                cbte_tipo: 19,
                punto_vta: 8,
                cbte_nro: 42,
                cae: Some(AUTH.to_string()),
                fch_venc_cae: Some("20261220".into()),
                fch_cbte: Some(COMPACT.into()),
                resultado: Some("A".into()),
                reproceso: None,
                motivos_obs: None,
            }),
        }),
    };
    assert_eq!(p.approval(&s, &response).unwrap().id, 89);
    assert_eq!(p.decision(&s, &response), Decision::Approved);
    response
        .fex_authorize_result
        .as_mut()
        .unwrap()
        .fex_result_auth
        .as_mut()
        .unwrap()
        .motivos_obs = Some("Test".into());
    assert_eq!(p.decision(&s, &response), Decision::Observed);
    let mut rejected = response.clone();
    let row = rejected
        .fex_authorize_result
        .as_mut()
        .unwrap()
        .fex_result_auth
        .as_mut()
        .unwrap();
    row.resultado = Some("R".into());
    row.cae = None;
    row.fch_venc_cae = None;
    assert_eq!(p.decision(&s, &rejected), Decision::Rejected);
    response
        .fex_authorize_result
        .as_mut()
        .unwrap()
        .fex_result_auth
        .as_mut()
        .unwrap()
        .id += 1;
    assert!(p.approval(&s, &response).is_err());
    assert_eq!(p.decision(&s, &response), Decision::Pending);
    let mut read = x::FexGetCmpResponse {
        fex_get_cmp_result: Some(x::FexGetCmpResponseData {
            fex_err: None,
            fex_events: None,
            fex_result_get: Some(original_e()),
        }),
    };
    p.recover(&s, &read).unwrap();
    read.fex_get_cmp_result
        .as_mut()
        .unwrap()
        .fex_result_get
        .as_mut()
        .unwrap()
        .fecha_pago = None;
    assert!(p.recover(&s, &read).is_err());
    assert_eq!(p.recovery_status(&s, &read), Decision::Conflict);
}

fn tourist() -> t::ComprobanteType {
    let item = |code| t::ItemType {
        tipo: 0,
        codigo_turismo: Some(code),
        codigo: None,
        descripcion: "Example".into(),
        codigo_alicuota_iva: 5,
        importe_iva: n("21"),
        importe_item: n("121"),
    };
    t::ComprobanteType {
        codigo_tipo_comprobante: 195,
        numero_punto_venta: 8,
        numero_comprobante: 42,
        fecha_emision: Some(DATE.into()),
        codigo_tipo_autorizacion: Some("E".into()),
        codigo_autorizacion: None,
        fecha_vencimiento: None,
        codigo_tipo_documento: 94,
        numero_documento: "SYN123".into(),
        id_impositivo: "CF".into(),
        codigo_pais: Some(212),
        domicilio_receptor: Some("Example address".into()),
        codigo_relacion_emisor_receptor: 1,
        importe_gravado: Some(n("200")),
        importe_no_gravado: None,
        importe_exento: None,
        importe_otros_tributos: None,
        importe_reintegro: Some(n("-21")),
        importe_total: n("221"),
        codigo_moneda: "PES".into(),
        cotizacion_moneda: Some(n("1")),
        cancela_en_misma_moneda_extranjera: None,
        observaciones: None,
        array_items: t::ArrayItemsType {
            item: vec![item(1), item(5)],
        },
        array_comprobantes_asociados: None,
        array_otros_tributos: None,
        array_subtotales_iva: Some(t::ArraySubtotalesIvaType {
            subtotal_iva: vec![t::SubtotalIvaType {
                codigo: 5,
                importe: n("42"),
            }],
        }),
        array_datos_adicionales: None,
        array_formas_pago: None,
    }
}

fn countries(scope: &Scope, now: Instant) -> Snapshot<t::CodigoDescripcionStringType> {
    Snapshot::new(
        scope,
        now,
        Duration::from_secs(60),
        Coverage::Complete,
        [(
            212,
            t::CodigoDescripcionStringType {
                codigo: "212".into(),
                descripcion: "Example".into(),
            },
        )],
    )
    .unwrap()
}

fn evidence(
    countries: &Snapshot<t::CodigoDescripcionStringType>,
    now: Instant,
) -> tourism::Evidence<'_> {
    tourism::Evidence {
        provider: Some(tourism::Provider::Accommodation),
        countries,
        now,
        customer_statuses: &["CF"],
    }
}

#[test]
fn tourism_requires_supported_document_catalog_even_for_valid_passports() {
    let s = scope();
    let now = Instant::now();
    let countries = countries(&s, now);
    let plan = tourism::prepare(&s, tourist(), DATE, &evidence(&countries, now)).unwrap();
    let mut reply = t::ConsultarTiposDocumentoResponse {
        consultar_tipos_documento_return: t::ConsultarTiposDocumentoReturnType {
            array_tipos_documento: Some(t::ArrayCodigosDescripcionesType {
                codigo_descripcion: vec![t::CodigoDescripcionType {
                    codigo: 94,
                    descripcion: "Passport".into(),
                }],
            }),
            array_errores: None,
            array_errores_formato: None,
        },
    };
    plan.check_document_type(&s, &reply).unwrap();
    reply
        .consultar_tipos_documento_return
        .array_tipos_documento
        .as_mut()
        .unwrap()
        .codigo_descripcion[0]
        .codigo = 96;
    assert!(plan.check_document_type(&s, &reply).is_err());
    reply.consultar_tipos_documento_return.array_tipos_documento = None;
    assert!(plan.check_document_type(&s, &reply).is_err());
}

#[test]
fn tourism_checks_provider_and_live_country_evidence() {
    let s = scope();
    let now = Instant::now();
    let countries = countries(&s, now);
    let mut context = evidence(&countries, now);
    let mut d = tourist();
    tourism::prepare(&s, d.clone(), DATE, &context).unwrap();
    for invalid in [200, 250, 265, 295, 296, 213] {
        d.codigo_pais = Some(invalid);
        assert_eq!(
            tourism::prepare(&s, d.clone(), DATE, &context)
                .unwrap_err()
                .field,
            "codigoPais"
        );
    }
    d.codigo_pais = Some(212);
    context.provider = None;
    assert!(tourism::prepare(&s, d.clone(), DATE, &context).is_err());
    context.provider = Some(tourism::Provider::TravelAgency);
    assert!(tourism::prepare(&s, d.clone(), DATE, &context).is_err());
    d.codigo_relacion_emisor_receptor = 5;
    tourism::prepare(&s, d.clone(), DATE, &context).unwrap();
    context.now += Duration::from_secs(60);
    assert_eq!(
        tourism::prepare(&s, d, DATE, &context).unwrap_err().field,
        "catalog"
    );
}

#[test]
fn tourism_refunds_only_lodging_vat_and_validates_the_sign() {
    let s = scope();
    let now = Instant::now();
    let countries = countries(&s, now);
    let context = evidence(&countries, now);
    let mut d = tourist();
    for wrong in ["21", "-42", "0", "-20.99"] {
        d.importe_reintegro = Some(n(wrong));
        assert_eq!(
            tourism::prepare(&s, d.clone(), DATE, &context)
                .unwrap_err()
                .field,
            "importeReintegro"
        );
    }
    d.array_items.item[1].codigo_turismo = Some(2);
    d.importe_reintegro = Some(n("-42"));
    d.importe_total = n("200");
    tourism::prepare(&s, d.clone(), DATE, &context).unwrap();
    d.array_items.item[1].importe_iva = n("42");
    assert_eq!(
        tourism::prepare(&s, d, DATE, &context).unwrap_err().field,
        "importeIVA"
    );
}

#[test]
fn tourism_recovers_only_the_expected_nonresident_and_amounts() {
    let s = scope();
    let now = Instant::now();
    let countries = countries(&s, now);
    let context = evidence(&countries, now);
    let mut d = tourist();
    let p = tourism::prepare(&s, d.clone(), DATE, &context).unwrap();
    assert_eq!(p.lookup(&s).unwrap().codigo_tipo_comprobante, 195);
    let mut reply = t::AutorizarComprobanteResponse {
        autorizar_comprobante_return: t::AutorizarComprobanteReturnType {
            comprobante_response: Some(t::ComprobanteResponseType {
                cuit: OWNER,
                codigo_tipo_comprobante: 195,
                numero_punto_venta: 8,
                numero_comprobante: 42,
                fecha_emision: DATE.into(),
                cae: AUTH,
                fecha_vencimiento_cae: "2026-12-20".into(),
            }),
            array_observaciones: None,
            array_errores: None,
            array_errores_formato: None,
            resultado: "A".into(),
        },
    };
    p.approval(&s, &reply).unwrap();
    assert_eq!(p.decision(&s, &reply), Decision::Approved);
    reply.autorizar_comprobante_return.resultado = "O".into();
    reply.autorizar_comprobante_return.array_observaciones =
        Some(t::ArrayCodigosDescripcionesType {
            codigo_descripcion: vec![t::CodigoDescripcionType {
                codigo: 807,
                descripcion: "Test".into(),
            }],
        });
    assert_eq!(p.decision(&s, &reply), Decision::Observed);
    reply.autorizar_comprobante_return.resultado = "R".into();
    assert_eq!(p.decision(&s, &reply), Decision::Pending);
    let row = &mut reply.autorizar_comprobante_return;
    row.comprobante_response = None;
    row.array_errores = row.array_observaciones.take();
    assert_eq!(p.decision(&s, &reply), Decision::Rejected);
    assert!(p.approval(&s, &reply).is_err());
    d.codigo_autorizacion = Some(AUTH);
    d.fecha_vencimiento = Some("2026-12-20".into());
    let mut read = t::ConsultarComprobanteTipoPVentaNroResponse {
        consultar_comprobante_return: t::ConsultarComprobanteReturnType {
            comprobante: Some(d),
            array_observaciones: None,
            array_errores: None,
            array_errores_formato: None,
        },
    };
    p.recover(&s, &read).unwrap();
    read.consultar_comprobante_return
        .comprobante
        .as_mut()
        .unwrap()
        .numero_documento = "OTHER".into();
    assert!(p.recover(&s, &read).is_err());
    assert_eq!(p.recovery_status(&s, &read), Decision::Conflict);
}

#[test]
fn export_checks_destinations_for_both_invoice_and_shipment() {
    let s = scope();
    let d = x::ClsFexRequest {
        tipo_expo: 1,
        fecha_pago: None,
        incoterms: Some("FOB".into()),
        permiso_existente: Some("S".into()),
        permisos: Some(x::ArrayOfPermiso {
            permiso: vec![Nillable::Value(x::Permiso {
                id_permiso: Some("12345ABCD123456E".into()),
                dst_merc: 213,
            })],
        }),
        ..invoice_e()
    };
    let p = export::prepare(&s, d, COMPACT, None).unwrap();
    let now = Instant::now();
    let country = |code: &str| x::ClsFexResponseDstPais {
        dst_codigo: Some(code.into()),
        dst_ds: None,
    };
    let ttl = Duration::from_secs(60);
    let countries =
        Snapshot::new(&s, now, ttl, Coverage::Complete, [(212, country("212"))]).unwrap();
    assert_eq!(
        p.check_destinations(&s, &countries, now).unwrap_err().field,
        "Dst_merc"
    );
    let countries = Snapshot::new(
        &s,
        now,
        ttl,
        Coverage::Complete,
        [(212, country("212")), (213, country("213"))],
    )
    .unwrap();
    p.check_destinations(&s, &countries, now).unwrap();
    assert_eq!(
        p.check_destinations(&s, &countries, now + ttl)
            .unwrap_err()
            .field,
        "catalog"
    );
}

#[test]
fn record_boundaries_differ_by_service() {
    let s = scope();
    let now = Instant::now();
    let countries = countries(&s, now);
    let context = evidence(&countries, now);
    let mut d = tourist();
    d.numero_punto_venta = 10_000;
    assert_eq!(
        tourism::prepare(&s, d, DATE, &context).unwrap_err().field,
        "numeroPuntoVenta"
    );
    let mut m = matrix();
    m.numero_punto_venta = 10_000;
    m.observaciones = Some("á".repeat(2_000));
    mtxca::prepare(&s, m.clone(), DATE).unwrap();
    m.observaciones.as_mut().unwrap().push('a');
    assert_eq!(
        mtxca::prepare(&s, m, DATE).unwrap_err().field,
        "observaciones"
    );
    let mut e = invoice_e();
    e.items = Some(x::ArrayOfItem {
        item: vec![Nillable::Nil; 10_000],
    });
    assert_eq!(
        export::prepare(&s, e, COMPACT, None).unwrap_err().field,
        "Items"
    );
}

#[test]
fn tourism_notes_require_verified_invoice_matching_tourist_and_catalog() {
    let s = scope();
    let now = Instant::now();
    let countries = countries(&s, now);
    let context = evidence(&countries, now);
    let original = tourism::prepare(&s, tourist(), DATE, &context).unwrap();
    let mut row = tourist();
    row.codigo_autorizacion = Some(AUTH);
    row.fecha_vencimiento = Some("2026-12-20".into());
    let read = t::ConsultarComprobanteTipoPVentaNroResponse {
        consultar_comprobante_return: t::ConsultarComprobanteReturnType {
            comprobante: Some(row),
            array_observaciones: None,
            array_errores: None,
            array_errores_formato: None,
        },
    };
    let catalog = |types: &[i16]| t::ConsultarTiposComprobantesResponse {
        consultar_tipos_comprobantes_return: t::ConsultarTiposComprobantesReturnType {
            array_tipos_comprobantes: Some(t::ArrayCodigosDescripcionesType {
                codigo_descripcion: types
                    .iter()
                    .map(|&codigo| t::CodigoDescripcionType {
                        codigo,
                        descripcion: "Synthetic".into(),
                    })
                    .collect(),
            }),
            array_errores: None,
            array_errores_formato: None,
        },
    };
    let check = |d| {
        tourism::prepare_note(
            &s,
            d,
            DATE,
            &context,
            &original,
            &read,
            &catalog(&[195, 196, 197]),
        )
    };
    for kind in [196, 197] {
        let mut d = tourist();
        d.codigo_tipo_comprobante = kind;
        let plan = check(d.clone()).unwrap();
        assert_eq!(plan.lookup(&s).unwrap().codigo_tipo_comprobante, kind);
        let link = &plan
            .request(&s)
            .unwrap()
            .comprobante_request
            .array_comprobantes_asociados
            .as_ref()
            .unwrap()
            .comprobante_asociado[0];
        assert_eq!(
            (
                link.codigo_tipo_comprobante,
                link.numero_punto_venta,
                link.numero_comprobante
            ),
            (195, 8, 42)
        );
        assert!(
            tourism::prepare_note(
                &s,
                d.clone(),
                DATE,
                &context,
                &original,
                &read,
                &catalog(&[kind])
            )
            .is_err()
        );
        assert!(check(plan.request(&s).unwrap().comprobante_request.clone()).is_err());
        d.numero_documento = "OTHER".into();
        assert!(check(d.clone()).is_err());
        d.numero_documento = tourist().numero_documento;
        d.fecha_emision = Some("2026-12-09".into());
        assert!(check(d).is_err());
    }
    let mut excess = tourist();
    excess.codigo_tipo_comprobante = 196;
    excess.array_items.item[0].codigo_turismo = Some(5);
    excess.importe_reintegro = None;
    excess.importe_total = n("242");
    check(excess.clone()).unwrap();
    excess.codigo_tipo_comprobante = 197;
    assert!(check(excess).unwrap_err().rule.contains("807"));
}
