//! Local C2005 relationships and duplicate responses.
#![cfg(feature = "tax")]
use arca_rs::services::sire::Certificado;
use arca_rs_workflows::{
    Comparison,
    sire::{Rule, Withholding, by_certificate, cancellation},
};

const DATE: &str = "2026-03-31T23:45:00.000-03:00";
const NUMBER: &str = "0000000000000000000000001";

#[test]
fn bind_the_lookup_to_the_issue_ack_and_keep_the_cancelling_number_separate() {
    use arca_rs::services::sire::{
        AnularResponse, ConsultarCertificadoPorNumeroResponse, EmitirResponse,
    };
    use arca_rs_workflows::sire::{cancellation_lookup, issue_lookup};
    let saved = Withholding::new(draft(), rule(1)).unwrap();
    let mut ack = EmitirResponse {
        certificado_nro: NUMBER.into(),
        codigo_seguridad: "fixture".into(),
    };
    let query = issue_lookup(&ack).unwrap();
    let mut reply = ConsultarCertificadoPorNumeroResponse {
        certificados: vec![draft()],
    };
    assert_eq!(
        saved.reconcile_issue(&ack, &query, &reply),
        Ok(Comparison::Exact)
    );
    reply.certificados.push(draft());
    assert_eq!(
        saved.reconcile_issue(&ack, &query, &reply),
        Ok(Comparison::Ambiguous)
    );
    let mut cancellation = AnularResponse {
        certificado_nro: "0000000000000000000000002".into(),
        codigo_seguridad: "fixture".into(),
    };
    let second = cancellation_lookup(&cancellation).unwrap();
    assert_ne!(second.numero_certificado, query.numero_certificado);
    assert!(saved.reconcile_issue(&ack, &second, &reply).is_err());
    cancellation.codigo_seguridad.clear();
    assert!(cancellation_lookup(&cancellation).is_err());
    ack.codigo_seguridad.clear();
    assert!(issue_lookup(&ack).is_err());
}

fn rule(kind: i32) -> Rule<'static> {
    Rule {
        regime: 1,
        voucher_type: kind,
        conditions: &[1],
    }
}
fn draft() -> Certificado {
    Certificado {
        version: 100,
        codigo_trazabilidad: Some("synthetic".into()),
        impuesto: 216,
        regimen: 1,
        fecha_retencion: DATE.into(),
        condicion: Some(1),
        imposibilidad_retencion: false,
        motivo_no_retencion: None,
        importe_retencion: "2.00".parse().unwrap(),
        importe_base_calculo: "100.00".parse().unwrap(),
        regimen_exclusion: false,
        porcentaje_exclusion: None,
        fecha_publicacion: None,
        tipo_comprobante: 1,
        fecha_comprobante: "2026-03-30T23:45:00.000-03:00".into(),
        numero_comprobante: Some("00001-00000001".into()),
        coe: None,
        coe_original: None,
        cae: None,
        importe_comprobante: "121.00".parse().unwrap(),
        motivo_emision_nota_credito: None,
        cuit_retenido: 30_000_000_007,
        numero_certificado_original: None,
        fecha_retencion_certificado_original: None,
        importe_certificado_original: None,
        motivo_anulacion: None,
    }
}

#[test]
fn issue_lookup_and_cancel_are_distinct_and_preserve_identifiers() {
    let prepared = Withholding::new(draft(), rule(1)).unwrap();
    assert_eq!(format!("{prepared:?}"), "Withholding([redacted])");
    let lookup = prepared.by_voucher();
    assert_eq!(lookup.periodo, "202603");
    assert_eq!(lookup.numero_comprobante, "00001-00000001");
    assert_eq!(by_certificate(NUMBER).unwrap().numero_certificado, NUMBER);
    assert_eq!(prepared.compare(&[]), Comparison::Missing);
    assert_eq!(prepared.compare(&[draft(), draft()]), Comparison::Ambiguous);
    let changed = Certificado {
        importe_retencion: "3.00".parse().unwrap(),
        ..draft()
    };
    assert_eq!(prepared.compare(&[changed]), Comparison::Conflict);
    assert_eq!(prepared.compare(&[draft()]), Comparison::Exact);
    assert_eq!(prepared.into_request().certificado, draft());
    assert!(cancellation(NUMBER, 1, &[2]).is_err());
    assert!(cancellation("0", 1, &[1]).is_err());
    assert!(by_certificate("0000000000000000000000000").is_err());
    let cancel = cancellation(NUMBER, 1, &[1]).unwrap().certificado_anulacion;
    assert_eq!(cancel.numero_certificado, NUMBER);
    assert_eq!(
        (cancel.version, cancel.impuesto, cancel.motivo_anulacion),
        (100, 216, 1)
    );
}

#[test]
fn rejects_unverified_catalog_combinations_incomplete_fields_and_bad_dates() {
    for row in [
        Certificado {
            version: 1,
            ..draft()
        },
        Certificado {
            impuesto: 1,
            ..draft()
        },
        Certificado {
            regimen: 2,
            ..draft()
        },
        Certificado {
            condicion: None,
            ..draft()
        },
        Certificado {
            condicion: Some(2),
            ..draft()
        },
        Certificado {
            fecha_retencion: "2019-11-30T00:00:00.000Z".into(),
            ..draft()
        },
        Certificado {
            fecha_comprobante: "2026-04-01T00:00:00.000Z".into(),
            ..draft()
        },
        Certificado {
            fecha_comprobante: "2026-02-29T00:00:00.000Z".into(),
            ..draft()
        },
        Certificado {
            importe_retencion: "1.001".parse().unwrap(),
            ..draft()
        },
        Certificado {
            importe_base_calculo: "100000000000".parse().unwrap(),
            ..draft()
        },
        Certificado {
            cuit_retenido: 1,
            ..draft()
        },
        Certificado {
            motivo_anulacion: Some(1),
            ..draft()
        },
        Certificado {
            imposibilidad_retencion: true,
            ..draft()
        },
        Certificado {
            motivo_no_retencion: Some("unused".into()),
            ..draft()
        },
        Certificado {
            numero_comprobante: None,
            ..draft()
        },
        Certificado {
            numero_certificado_original: Some(NUMBER.into()),
            ..draft()
        },
    ] {
        assert!(Withholding::new(row, rule(1)).is_err());
    }
    let unsupported = Certificado {
        tipo_comprobante: 7,
        ..draft()
    };
    assert!(Withholding::new(unsupported, rule(7)).is_err());
}

#[test]
fn adjustments_require_same_day_and_the_full_original_reference() {
    for kind in [3, 19, 20] {
        let mut row = Certificado {
            tipo_comprobante: kind,
            ..draft()
        };
        assert!(Withholding::new(row.clone(), rule(kind)).is_err());
        row.numero_certificado_original = Some(NUMBER.into());
        row.fecha_retencion_certificado_original = Some(row.fecha_comprobante.clone());
        row.importe_certificado_original = Some("5.00".parse().unwrap());
        if kind == 3 {
            row.motivo_emision_nota_credito = Some("fixture".into());
        }
        assert!(Withholding::new(row.clone(), rule(kind)).is_err());
        row.fecha_comprobante = DATE.into();
        assert!(Withholding::new(row, rule(kind)).is_ok());
    }
}

#[test]
fn exclusions_need_both_percentage_and_publication() {
    let mut row = Certificado {
        regimen_exclusion: true,
        ..draft()
    };
    assert!(Withholding::new(row.clone(), rule(1)).is_err());
    row.fecha_publicacion = Some(DATE.into());
    for (value, success) in [
        ("49", false),
        ("50.00", true),
        ("100", true),
        ("101", false),
    ] {
        row.porcentaje_exclusion = Some(value.parse().unwrap());
        assert_eq!(Withholding::new(row.clone(), rule(1)).is_ok(), success);
    }
}

#[test]
fn number_layouts_and_lookup_period_follow_the_contract() {
    for (kind, value, ok) in [
        (1, "0000100000001", false),
        (1, "abcde-00000001", false),
        (2, "00001-00000002", true),
        (4, "00001-0000000", false),
        (5, "A123456789012345", true),
        (5, "A1234567890123456", false),
        (6, "A12345678901", true),
        (6, "A123456789012", false),
        (9, "ABC-123", false),
        (9, "000X", true),
        (11, "A", true),
        (11, "", false),
        (17, "00012-00000000", true),
        (18, "X", false),
    ] {
        let row = Certificado {
            tipo_comprobante: kind,
            numero_comprobante: Some(value.into()),
            ..draft()
        };
        assert_eq!(Withholding::new(row, rule(kind)).is_ok(), ok, "kind {kind}");
    }
    let last = Certificado {
        fecha_retencion: "2099-12-31T23:59:59.000-03:00".into(),
        ..draft()
    };
    assert_eq!(
        Withholding::new(last, rule(1))
            .unwrap()
            .by_voucher()
            .periodo,
        "209912"
    );
    let late = Certificado {
        fecha_retencion: "2100-01-01T00:00:00.000Z".into(),
        ..draft()
    };
    assert!(Withholding::new(late, rule(1)).is_err());
}
