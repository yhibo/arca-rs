//! All parties and responses are synthetic. No registry calls.
use super::*;
use crate::billing::tests::{
    CBU, CUSTOMER, ISSUE, ISSUER, lookup_reply, lookup_row, payload, request,
};
use arca_rs::services::wsfecred as ws;

const ISO: &str = "2026-12-14";
const TIMESTAMP: &str = "2026-12-14T09:30:00";
const AUTH: i64 = 12_345_678_901_234;
const ACCOUNT: i64 = 50;

fn source(kind: u16) -> u16 {
    match kind {
        202 | 203 => 201,
        207 | 208 => 206,
        212 | 213 => 211,
        _ => panic!("invalid fixture"),
    }
}

fn note(kind: u16, annulment: bool) -> Request {
    let original = source(kind);
    let mut req = request(original);
    req.voucher_type = kind;
    req.credit = None;
    req.credit_note = Some(CreditNote { annulment });
    req.originals.push(Original {
        voucher_type: original,
        point_of_sale: 2,
        number: 4,
        issue_date: ISSUE.into(),
    });
    req
}

fn account(kind: u16, rejected: bool) -> ws::ConsultarCtaCteResponse {
    let amount: i64 = if source(kind) == 211 { 100 } else { 121 };
    let bill = ws::ComprobanteType {
        cuit_emisor: ISSUER,
        razon_social_emi: "Ficticia".into(),
        cod_tipo_cmp: source(kind).try_into().unwrap(),
        ptovta: 2,
        nro_cmp: 4,
        cuit_receptor: CUSTOMER,
        razon_social_recep: "Cliente".into(),
        tipo_cod_auto: "E".into(),
        cod_autorizacion: AUTH,
        fecha_emision: ISO.into(),
        fecha_puesta_dispo: Some(ISO.into()),
        fecha_ven_pago: Some("2026-12-31".into()),
        fecha_ven_acep: Some("2026-12-29".into()),
        importe_total: amount.into(),
        cod_moneda: "PES".into(),
        cotizacion_moneda: 1.into(),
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
        cod_cta_cte: ACCOUNT,
        estado: ws::EstadoCmpType {
            estado: if rejected {
                "Rechazado"
            } else {
                "Recepcionado"
            }
            .into(),
            fecha_hora_estado: TIMESTAMP.into(),
        },
        tipo_acep: None,
        fecha_hora_acep: None,
        array_motivos_rechazo: None,
        opcion_transferencia: Some("ADC".into()),
        info_transferencia: None,
    };
    let data = ws::CuentaCorrienteType {
        cod_cta_cte: ACCOUNT,
        estado_cta_cte: ws::EstadoCtaCteType {
            estado: if rejected { "Rechazada" } else { "Modificable" }.into(),
            fecha_hora_estado: TIMESTAMP.into(),
        },
        factura: bill,
        array_notas_dc_asociadas: None,
        array_formas_cancelacion: None,
        array_retenciones: None,
        array_ajustes_operacion: None,
        importe_inicial: amount.into(),
        importe_total_notas_dc: None,
        importe_cancelado: None,
        importe_total_ret_pesos: None,
        importe_embargo_pesos: None,
        saldo_aceptado: None,
        saldo: amount.into(),
        cod_moneda: "PES".into(),
        cotizacion_moneda_ult: 1.into(),
    };
    ws::ConsultarCtaCteResponse {
        consultar_cta_cte_return: ws::ConsultarCtaCteReturnType {
            cta_cte: Some(data),
            evento: None,
            array_observaciones: None,
            array_errores: None,
            array_errores_formato: None,
        },
    }
}

fn verify(
    req: &Request,
    reply: &ws::ConsultarCtaCteResponse,
    code: i64,
) -> Result<fe::FeCaeSolicitar> {
    let s = scope(Environment::Homologation, ISSUER)?;
    let evidence =
        Evidence::new(&s, Role::Issuer, ISO, Instant::now(), PREFLIGHT_LIFETIME).unwrap();
    let plan = evidence.account(&account_key(&s, req)?).unwrap();
    let mut lookup = lookup_reply(&payload(&request(source(req.voucher_type))));
    lookup_row(&mut lookup).cod_autorizacion = Some(code.to_string());
    let result = confirmed(&s, req, ISO, &plan, reply, &lookup)?;
    if result != build(&s, req, ISSUE, None)?.0 {
        return Err(BAD_CREDIT);
    }
    Ok(result)
}

#[test]
fn all_six_note_types_require_an_eligible_account_and_exact_original() {
    for kind in [202, 203, 207, 208, 212, 213] {
        let req = note(kind, false);
        let reply = account(kind, false);
        let wire = verify(&req, &reply, AUTH).unwrap();
        assert!(verify(&req, &reply, AUTH + 1).is_err());
        assert!(verify(&req, &account(kind, true), AUTH).is_err());
        let (_, row) = response::expected(&wire).unwrap();
        assert_eq!(row.opcionales.as_ref().unwrap().opcional.len(), 1);
        let mut lookup = lookup_reply(&wire);
        assert_eq!(response::recovered(&wire, &lookup).state, State::Approved);
        lookup_row(&mut lookup).opcionales = None;
        assert_eq!(response::recovered(&wire, &lookup).state, State::Conflict);
        assert!(draft(ISSUER, &req, arca_rs_pdf::Paper::Roll58).is_ok());
    }
}

#[test]
fn only_a_full_credit_can_annul_a_rejected_invoice() {
    for kind in [203, 208, 213] {
        let mut req = note(kind, true);
        assert!(verify(&req, &account(kind, true), AUTH).is_ok());
        assert!(verify(&req, &account(kind, false), AUTH).is_err());
        req.lines[0].unit_price = "50".into();
        assert!(verify(&req, &account(kind, true), AUTH).is_err());
        req.credit_note.as_mut().unwrap().annulment = false;
        assert!(verify(&req, &account(kind, false), AUTH).is_ok());
        req.lines[0].unit_price = "101".into();
        assert!(verify(&req, &account(kind, false), AUTH).is_err());
    }
}

#[test]
fn offline_note_requires_same_class_goods_and_a_single_fce_original() {
    let mut req = note(202, true);
    assert!(validate(ISSUER, &req).is_err());
    req.credit_note.as_mut().unwrap().annulment = false;
    req.originals[0].voucher_type = 1;
    assert!(validate(ISSUER, &req).is_err());
    req.originals[0].voucher_type = 206;
    assert!(validate(ISSUER, &req).is_err());
    req.originals[0].voucher_type = 201;
    req.originals.push(req.originals[0].clone());
    assert!(validate(ISSUER, &req).is_err());
    req.originals.pop();
    req.concept = 2;
    req.service = Some(Service {
        start: ISSUE.into(),
        end: ISSUE.into(),
        due: ISSUE.into(),
    });
    assert!(validate(ISSUER, &req).is_err());
    assert!(
        build(
            &scope(Environment::Homologation, ISSUER).unwrap(),
            &note(202, false),
            "20261213",
            None
        )
        .is_err()
    );
}
