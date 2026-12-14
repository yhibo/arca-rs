//! Local role checks with synthetic transport and tobacco records.
#![cfg(feature = "agriculture")]
use arca_rs::Cuit;
use arca_rs_workflows::agriculture::{
    DeliveryNote,
    distribution::{PendingCodes, ownership_decision},
    ownership_change,
};

const OWNER: i64 = 30_000_000_007;
const DEPOSIT: i64 = 20_123_456_786;
const CODE: i64 = 13;
const REQ: i64 = 21;
fn cuit(n: i64) -> Cuit {
    n.to_string().parse().unwrap()
}
fn key() -> DeliveryNote {
    DeliveryNote::by_request(REQ).unwrap()
}

#[test]
fn the_flour_issuer_can_cancel_only_the_pending_note() {
    use arca_rs::services::wsremharina::*;
    let output = RemitoOutputType {
        cod_remito: CODE,
        id_req_cliente: Some(REQ),
        cuit_emisor: OWNER,
        remito: RemitoBaseType {
            tipo_movimiento: "fixture".into(),
            tipo_cmp: None,
            es_entrega_mostrador: None,
            es_mercaderia_en_consignacion: None,
            tipo_emisor: "fixture".into(),
            ruca_est_emisor: None,
            punto_emision: 1,
            cuit_titular: OWNER,
            depositario: DepositarioType {
                tipo_depositario: "fixture".into(),
                cuit_depositario: None,
                ruca_est_depositario: None,
                tipo_dom_origen: None,
                cod_dom_origen: None,
            },
            receptor: None,
            viaje: None,
            array_mercaderia: ArrayMercaderiaType { mercaderia: vec![] },
            cod_rem_redestinar: None,
            reingresado: None,
            importe_cot: None,
            observaciones: None,
        },
        datos_aut_afip: None,
        estado_remito: "PEM".into(),
        qr: None,
        array_leyendas: None,
        array_contingencias: None,
        fecha_aut: None,
        fecha_rec: None,
    };
    let mut reply = ConsultarRemitoResponse {
        consultar_remito_return: ConsultarRemitoReturnType {
            remito_output: Some(output),
            evento: None,
            array_observaciones: None,
            array_errores: None,
            array_errores_formato: None,
        },
    };
    let action = AnularRemito {
        cod_remito: CODE,
        observacion: None,
    };
    assert!(
        key()
            .flour_cancellation(&cuit(OWNER), &reply, &action)
            .is_ok()
    );
    assert!(
        key()
            .flour_cancellation(&cuit(DEPOSIT), &reply, &action)
            .is_err()
    );
    assert!(
        DeliveryNote::by_code(CODE + 1)
            .unwrap()
            .flour_cancellation(&cuit(OWNER), &reply, &action)
            .is_err()
    );
    reply
        .consultar_remito_return
        .remito_output
        .as_mut()
        .unwrap()
        .estado_remito = "EMI".into();
    assert!(
        key()
            .flour_cancellation(&cuit(OWNER), &reply, &action)
            .is_err()
    );
}

#[test]
fn the_sugar_correction_needs_a_successful_lookup_and_a_nonvalidated_note() {
    use arca_rs::services::wsremazucar::*;
    let output = RemitoOutputType {
        cod_remito: CODE,
        id_request: Some(REQ),
        estado: "NCO".into(),
        cuit_emisor: OWNER,
        es_entrega_mostrador: None,
        punto_emision: 1,
        cuit_titular_mercaderia: None,
        tipo_titular_mercaderia: 1,
        numero_maquila: None,
        cuit_productor_contrato: None,
        cuit_autorizado_retirar: None,
        receptor: ReceptorComplexType {
            cuit_pais_receptor: 1,
            receptor_nacional: None,
            receptor_extranjero: None,
        },
        viaje: None,
        array_mercaderias: ArrayMercaderiasType { mercaderia: vec![] },
        array_contingencias: None,
        datos_autorizacion: None,
        importe_cot: None,
        comentarios: None,
    };
    let mut reply = ConsultarRemitoResponse {
        consultar_remito_return: ConsultarRemitoReturnType {
            resultado: "A".into(),
            remito: Some(output),
            array_errores: None,
            array_errores_formato: None,
        },
    };
    let action = CorregirConvalidacionEmisor { cod_remito: CODE };
    assert!(
        key()
            .sugar_correction(&cuit(OWNER), &reply, &action)
            .is_ok()
    );
    assert!(
        key()
            .sugar_correction(&cuit(DEPOSIT), &reply, &action)
            .is_err()
    );
    reply.consultar_remito_return.resultado = "R".into();
    assert!(
        key()
            .sugar_correction(&cuit(OWNER), &reply, &action)
            .is_err()
    );
    reply.consultar_remito_return.resultado = "A".into();
    reply
        .consultar_remito_return
        .remito
        .as_mut()
        .unwrap()
        .id_request = None;
    assert!(
        key()
            .sugar_correction(&cuit(OWNER), &reply, &action)
            .is_err()
    );
}

#[test]
fn a_meat_note_requires_the_current_role_for_the_specific_point() {
    use arca_rs::services::wsremcarne::*;
    let output = RemitoType {
        cod_remito: Some(CODE),
        tipo_comprobante: 1,
        tipo_movimiento: "fixture".into(),
        categoria_emisor: None,
        punto_emision: Some(1),
        cuit_titular_mercaderia: Some(OWNER),
        cuit_depositario: Some(DEPOSIT),
        tipo_receptor: None,
        categoria_receptor: None,
        cuit_receptor: None,
        cod_dom_origen: None,
        cod_dom_destino: None,
        viaje: None,
        array_mercaderias: ArrayMercaderiasType { mercaderia: vec![] },
        estado: Some("fixture-owner".into()),
        datos_emision: None,
        cod_rem_redestinado: None,
        array_contingencias: None,
    };
    let mut reply = ConsultarRemitoResponse {
        consultar_remito_return: ConsultarRemitoReturnType {
            id_req: Some(REQ),
            remito: Some(output),
            qr: None,
            evento: None,
            array_observaciones: None,
            array_errores: None,
            array_errores_formato: None,
        },
    };
    let action = AutorizarRemito {
        cod_remito: CODE,
        estado: "A".into(),
    };
    let codes = || PendingCodes {
        owner: "fixture-owner",
        depositary: "fixture-deposit",
    };
    assert!(
        key()
            .meat_authorization(&cuit(OWNER), 1, codes(), &reply, &action)
            .is_ok()
    );
    assert!(
        key()
            .meat_authorization(&cuit(OWNER), 2, codes(), &reply, &action)
            .is_err()
    );
    assert!(
        key()
            .meat_authorization(&cuit(DEPOSIT), 1, codes(), &reply, &action)
            .is_err()
    );
    reply
        .consultar_remito_return
        .remito
        .as_mut()
        .unwrap()
        .estado = Some("fixture-deposit".into());
    assert!(
        key()
            .meat_authorization(&cuit(OWNER), 1, codes(), &reply, &action)
            .is_err()
    );
    let deny = AutorizarRemito {
        estado: "D".into(),
        ..action
    };
    assert!(
        key()
            .meat_authorization(&cuit(DEPOSIT), 1, codes(), &reply, &deny)
            .is_ok()
    );
}

#[test]
fn tobacco_changes_cannot_reuse_the_seller_role_for_buyer_confirmation() {
    use arca_rs::services::wstabaco::*;
    let original = SolicitarCambioTitularSinMovFisico {
        cuit_comprador: DEPOSIT,
        cuit_vendedor: OWNER,
        fecha_cambio: "2026-01-01".into(),
        modo_factura: "fixture".into(),
        tipo_comprobante: "fixture".into(),
        punto_venta: 1,
        numero_comprobante: 1,
        importe_neto_gravado: "1.00".parse().unwrap(),
        importe_total: "1.00".parse().unwrap(),
        array_cathes: ArrayCathesType { cathe: vec![3, 4] },
    };
    let lookup = ownership_change(REQ).unwrap();
    let mut reply = ConsultarSolicitudCambioTitularResponse {
        id_solicitud: REQ,
        cuit_informante: Some(20_000_000_001),
        cuit_vendedor: Some(OWNER),
        cuit_comprador: Some(DEPOSIT),
        fecha_cambio: Some(original.fecha_cambio.clone()),
        modo_factura: Some(original.modo_factura.clone()),
        tipo_comprobante: Some(original.tipo_comprobante.clone()),
        punto_venta: Some(1),
        numero_comprobante: Some(1),
        importe_neto_gravado: Some(original.importe_neto_gravado.clone()),
        importe_total: Some(original.importe_total.clone()),
        array_cathes: Some(original.array_cathes.clone()),
        estado: Some("PV".into()),
        errores: None,
        eventos: None,
    };
    let decision = ConfirmarCambioTitularSinMovFisico {
        id_solicitud: REQ,
        confirma: "S".into(),
    };
    let can = |actor, row: &ConsultarSolicitudCambioTitularResponse| {
        ownership_decision(&cuit(actor), &original, &lookup, row, &decision).is_ok()
    };
    assert!(can(OWNER, &reply));
    assert!(!can(DEPOSIT, &reply));
    reply.estado = Some("PC".into());
    assert!(can(DEPOSIT, &reply));
    assert!(!can(OWNER, &reply));
    reply.array_cathes.as_mut().unwrap().cathe.pop();
    assert!(!can(DEPOSIT, &reply));
    reply.array_cathes = Some(original.array_cathes.clone());
    for terminal in ["AP", "RC"] {
        reply.estado = Some(terminal.into());
        assert!(!can(DEPOSIT, &reply));
    }
}
