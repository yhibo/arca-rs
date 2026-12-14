//! WSLPG typed records, scoped to synthetic identifiers.
#![cfg(feature = "agriculture")]
use arca_rs::{Cuit, services::wslpg::*};
use arca_rs_workflows::agriculture::{
    Coe, GrainOrder,
    grains::{AdjustmentFor, Cancellation, CertificateAction, Status, contract_codes},
};
const BUYER: i64 = 30_000_000_007;
const SELLER: i64 = 20_123_456_786;
const POINT: i64 = 7;
const ORDER: i64 = 23;
const CODE: i64 = 42;
const CONTRACT: i64 = 31;
fn key() -> GrainOrder {
    GrainOrder::new(POINT, ORDER).unwrap()
}
fn coe() -> Coe {
    Coe::try_from(CODE).unwrap()
}

#[test]
fn certificate_uses_the_depositary_then_the_depositor_and_blocks_stale_roles() {
    let depositary: Cuit = BUYER.to_string().parse().unwrap();
    let depositor: Cuit = SELLER.to_string().parse().unwrap();
    let mut row = CgConsultarReturnType {
        autorizacion: CgAutorizacionType {
            pto_emision: POINT,
            nro_orden: ORDER,
            coe: CODE,
            estado: "AC".into(),
            fecha_certificacion: "2026-01-01".into(),
            pesos_resumen: None,
            servicios_resumen: None,
            planta: None,
        },
        cabecera: CgCabeceraAutorizarType {
            tipo_certificado: "P".into(),
            pto_emision: POINT,
            nro_orden: ORDER,
            nro_ing_bruto_depositario: 1,
            titular_grano: "T".into(),
            cuit_depositante: Some(SELLER),
            nro_ing_bruto_depositante: None,
            cod_grano: 1,
            campania: 1,
            cuit_corredor: None,
            datos_adicionales: None,
        },
        primaria: None,
        retiro_transferencia: None,
        preexistente: None,
        nro_planta: None,
        cuit_depositario: Some(BUYER),
        alicuota_iva: None,
        cuit_remitente_comercial: None,
        cod_localidad: None,
        cod_provincia: None,
        kilos_disponible: None,
        pdf: None,
        errores: None,
        errores_formato: None,
        eventos: None,
    };
    let request = CertificateAction::Request(&CgSolicitarAnulacion {
        coe: CODE,
        pdf: None,
    });
    let confirmation = CertificateAction::Confirm(&CgConfirmarAnulacion {
        coe: CODE,
        pdf: None,
    });
    assert!(key().check_cancellation(&depositary, &row, request).is_ok());
    assert!(key().check_cancellation(&depositor, &row, request).is_err());
    assert!(
        key()
            .check_cancellation(&depositor, &row, confirmation)
            .is_err()
    );
    row.autorizacion.estado = "PA".into();
    assert!(
        key()
            .check_cancellation(&depositary, &row, request)
            .is_err()
    );
    assert!(
        key()
            .check_cancellation(&depositor, &row, confirmation)
            .is_ok()
    );
    row.autorizacion.estado = "AN".into();
    assert_eq!(key().certificate_status(coe(), &row), Ok(Status::Cancelled));
    assert!(
        key()
            .check_cancellation(&depositor, &row, confirmation)
            .is_err()
    );
    row.cabecera.nro_orden += 1;
    assert!(key().certificate_status(coe(), &row).is_err());
}

#[test]
fn approval_of_cancellation_is_separate_from_the_primary_status_read() {
    let mut ack = LpgAnulacionReturnType {
        coe: Some(CODE),
        resultado: Some("A".into()),
        pdf: None,
        errores: None,
        errores_formato: None,
        eventos: None,
    };
    assert_eq!(coe().cancellation(&ack), Ok(Cancellation::Accepted));
    let mut row = LpgLiqConsReturnType {
        liquidacion: Some(LpgLiquidacionBaseType {
            pto_emision: POINT,
            nro_orden: ORDER,
            numero_contrato: Some(CONTRACT),
            cuit_comprador: BUYER,
            nro_act_comprador: 1,
            nro_ing_bruto_comprador: 1,
            cod_tipo_operacion: "1".into(),
            es_liquidacion_propia: None,
            es_canje: None,
            cod_puerto: 1,
            des_puerto_localidad: None,
            cod_grano: 1,
            peso_neto_sin_certificado: None,
            cod_localidad_procedencia_sin_certificado: None,
            cod_prov_procedencia_sin_certificado: None,
            cuit_vendedor: SELLER,
            nro_ing_bruto_vendedor: 1,
            actua_corredor: None,
            liquida_corredor: "N".into(),
            cuit_corredor: None,
            comision_corredor: None,
            nro_ing_bruto_corredor: None,
            fecha_precio_operacion: "2026-01-01".into(),
            precio_ref_tn: "1.00".parse().unwrap(),
            cod_grado_ref: None,
            cod_grado_ent: None,
            val_grado_ent: None,
            factor_ent: None,
            precio_flete_tn: "1.00".parse().unwrap(),
            cont_proteico: None,
            alic_iva_operacion: None,
            campania_p_pal: 1,
            cod_localidad_procedencia: 1,
            cod_prov_procedencia: 1,
            datos_adicionales: None,
            certificados: None,
            opcionales: None,
        }),
        autorizacion: Some(LpgLiquidacionRespType {
            pto_emision: POINT,
            nro_orden: ORDER,
            cod_tipo_operacion: "1".into(),
            cod_tipo_ajuste: None,
            nro_op_comercial: None,
            fecha_liquidacion: None,
            precio_operacion: None,
            sub_total: None,
            importe_iva: None,
            operacion_con_iva: None,
            total_peso_neto: None,
            percepciones: None,
            total_percepcion: None,
            deducciones: None,
            total_deduccion: None,
            retenciones: None,
            total_retencion: None,
            total_retencion_afip: None,
            total_otras_retenciones: None,
            total_neto_a_pagar: None,
            total_iva_rg4310_18: None,
            total_pago_segun_condicion: None,
            coe: Some(CODE),
            coe_ajustado: None,
            numero_contrato: Some(CONTRACT),
            estado: Some("AC".into()),
        }),
        pdf: None,
        errores: None,
        errores_formato: None,
        eventos: None,
    };
    assert_eq!(key().primary_status(coe(), &row), Ok(Status::Active));
    row.autorizacion.as_mut().unwrap().estado = Some("AN".into());
    assert_eq!(key().primary_status(coe(), &row), Ok(Status::Cancelled));
    row.liquidacion.as_mut().unwrap().numero_contrato = None;
    assert!(key().primary_status(coe(), &row).is_err());
    ack.errores = Some(LpgArrErrorType {
        error: vec![LpgCodigoDescripcionType {
            codigo: "1527".into(),
            descripcion: "fixture".into(),
        }],
    });
    assert!(coe().cancellation(&ack).is_err());
    ack.resultado = Some("R".into());
    assert_eq!(coe().cancellation(&ack), Ok(Cancellation::Rejected));
    ack.coe = Some(1);
    assert!(coe().cancellation(&ack).is_err());
}

#[test]
fn secondary_rows_are_not_collapsed_by_coe() {
    let entry = LsgLiquidacionesType {
        liquidacion: Some(LsgBaseType {
            pto_emision: POINT,
            nro_orden: ORDER,
            cuit_comprador: BUYER,
            nro_ing_bruto_comprador: 1,
            cuit_vendedor: SELLER,
            nro_act_vendedor: 1,
            nro_ing_bruto_vendedor: 1,
            actua_corredor: None,
            liquida_corredor: "N".into(),
            cuit_corredor: None,
            nro_ing_bruto_corredor: None,
            cod_grano: 1,
            peso_neto_en_tn: "1.00".parse().unwrap(),
            campania: 1,
            fecha_precio_operacion: "2026-01-01".into(),
            cod_puerto: 1,
            descripcion_puerto_localidad: None,
            otra_localidad: None,
            precio_referencia_tn: "1.00".parse().unwrap(),
            precio_operacion_tn: "1.00".parse().unwrap(),
            alicuota_iva_operacion: "1.00".parse().unwrap(),
            deduccion: vec![],
            percepcion: vec![],
            total_deducciones: None,
            todal_percepciones: None,
            cod_provincia_operacion: 1,
            cod_localidad_operacion: 1,
            localidad_emision: "fixture".into(),
            nro_contrato: None,
            factura_papel: None,
            estado: Some("AC".into()),
            datos_adicionales: None,
        }),
        autorizacion: Some(LsgResp2Type {
            pto_emision: POINT,
            nro_orden: ORDER,
            fecha_liquidacion: None,
            precio_operacion: None,
            subtotal: None,
            importe_iva: None,
            operacion_con_iva: None,
            coe: Some(CODE),
            coe_ajustado: Some(0),
            datos_adicionales: None,
        }),
        ajuste: None,
    };
    let mut rows = LsgConsultaReturnType {
        liquidaciones: vec![],
        pdf: None,
        errores: None,
        errores_formato: None,
        eventos: None,
    };
    assert_eq!(key().secondary_status(coe(), &rows), Ok(Status::Pending));
    rows.liquidaciones.push(entry.clone());
    assert_eq!(key().secondary_status(coe(), &rows), Ok(Status::Active));
    rows.liquidaciones.push(entry);
    assert!(key().secondary_status(coe(), &rows).is_err());
}

#[test]
fn an_advance_and_contract_membership_must_match_their_own_evidence() {
    let advance = LpgAutorizarAnticipo {
        anticipo: LpgAutorizarAnticipoType {
            liquidacion: LpgLiquidacionAnticipoBaseType {
                pto_emision: POINT,
                nro_orden: ORDER,
                cuit_comprador: BUYER,
                nro_act_comprador: 1,
                nro_ing_bruto_comprador: 1,
                cod_tipo_operacion: "1".into(),
                nro_contrato: Some(CONTRACT),
                cod_puerto: 1,
                desc_puerto_localidad: None,
                cod_grano: 1,
                peso_neto_sin_certificado: 1,
                cuit_vendedor: SELLER,
                nro_ing_bruto_vendedor: 1,
                actua_corredor: None,
                liquida_corredor: "N".into(),
                cuit_corredor: None,
                comision_corredor: None,
                nro_ing_bruto_corredor: None,
                fecha_precio_operacion: "2026-01-01".into(),
                precio_ref_tn: "1.00".parse().unwrap(),
                alic_iva_operacion: None,
                campania_ppal: 1,
                cod_loc_procedencia: 1,
                cod_prov_procedencia: 1,
                datos_adicionales: None,
                opcionales: None,
            },
            retenciones: None,
            deducciones: None,
        },
    };
    let mut ack = LpgAutorizarAnticipoResponse {
        liq_return: LpgLiqReturnType {
            autorizacion: Some(LpgLiquidacionRespType {
                pto_emision: POINT,
                nro_orden: ORDER,
                cod_tipo_operacion: "1".into(),
                cod_tipo_ajuste: None,
                nro_op_comercial: None,
                fecha_liquidacion: None,
                precio_operacion: None,
                sub_total: None,
                importe_iva: None,
                operacion_con_iva: None,
                total_peso_neto: None,
                percepciones: None,
                total_percepcion: None,
                deducciones: None,
                total_deduccion: None,
                retenciones: None,
                total_retencion: None,
                total_retencion_afip: None,
                total_otras_retenciones: None,
                total_neto_a_pagar: None,
                total_iva_rg4310_18: None,
                total_pago_segun_condicion: None,
                coe: Some(CODE),
                coe_ajustado: None,
                numero_contrato: Some(CONTRACT),
                estado: Some("AC".into()),
            }),
            errores: None,
            errores_formato: None,
            eventos: None,
        },
    };
    let found = key().advance(&advance, &ack).unwrap().unwrap();
    assert_eq!(found.primary().coe, CODE);
    ack.liq_return
        .autorizacion
        .as_mut()
        .unwrap()
        .numero_contrato = Some(CONTRACT + 1);
    assert!(key().advance(&advance, &ack).is_err());
    let mut members = LpgLiqPorContratoConsReturnType {
        errores: None,
        errores_formato: None,
        eventos: None,
        coe_relacionados: Some(LpgArrCoeType {
            coe: vec![CODE, CODE + 1],
        }),
    };
    assert_eq!(contract_codes(&members).unwrap().len(), 2);
    members.coe_relacionados.as_mut().unwrap().coe.push(CODE);
    assert!(contract_codes(&members).is_err());
}

macro_rules! side {
    ($side:ident) => {
        $side {
            nro_op_comercial: None,
            fecha_liquidacion: None,
            precio_operacion: None,
            sub_total: None,
            importe_iva: None,
            operacion_con_iva: None,
            total_peso_neto: None,
            importes: None,
            deducciones: None,
            total_deduccion: None,
            retenciones: None,
            total_retencion: None,
            total_retencion_afip: None,
            total_otras_retenciones: None,
            total_neto_a_pagar: None,
            total_iva_rg4310_18: None,
            total_pago_segun_condicion: None,
        }
    };
}
#[test]
fn the_adjustment_and_the_document_it_adjusts_have_distinct_coes() {
    let mut row = LpgAjusteConsReturnType {
        ajuste_unificado: Some(LpgAjusteUnificadoRespType {
            pto_emision: POINT,
            nro_orden: ORDER,
            nro_contrato: None,
            coe_ajustado: Some(CODE - 1),
            cod_tipo_operacion: "1".into(),
            ajuste_credito: side!(LpgAjusteCreditoRespType),
            ajuste_debito: side!(LpgAjusteDebitoRespType),
            totales_unificados: LpgTotalesUnifcadosType {
                sub_total_deb_cred: "1.00".parse().unwrap(),
                total_base_deducciones: "1.00".parse().unwrap(),
                sub_total_general: "1.00".parse().unwrap(),
                iva_deducciones: "1.00".parse().unwrap(),
                iva105: "1.00".parse().unwrap(),
                iva21: "1.00".parse().unwrap(),
                retenciones_ganancias: "1.00".parse().unwrap(),
                retenciones_iva: "1.00".parse().unwrap(),
                importe_otras_retenciones: "1.00".parse().unwrap(),
                importe_neto: "1.00".parse().unwrap(),
                iva_rg4310_18: "1.00".parse().unwrap(),
                pago_s_condicion: "1.00".parse().unwrap(),
            },
            coe: Some(CODE),
            estado: Some("AC".into()),
        }),
        pdf: None,
        errores: None,
        errores_formato: None,
        eventos: None,
    };
    let original = AdjustmentFor::Settlement(Coe::try_from(CODE - 1).unwrap());
    assert_eq!(
        key().adjustment_status(coe(), original, &row),
        Ok(Status::Active)
    );
    assert!(
        key()
            .adjustment_status(coe(), AdjustmentFor::Settlement(coe()), &row)
            .is_err()
    );
    let request = key().adjustment();
    assert_eq!(request.nro_orden, ORDER);
    assert_eq!(coe().adjustment().coe, CODE);
    let adjustment = row.ajuste_unificado.as_mut().unwrap();
    adjustment.coe_ajustado = None;
    adjustment.nro_contrato = Some(CONTRACT);
    assert!(key().adjustment_status(coe(), original, &row).is_err());
    assert_eq!(
        key().adjustment_status(coe(), AdjustmentFor::Contract(CONTRACT), &row),
        Ok(Status::Active)
    );
}
