//! Verify independent economic controls without treating missing amounts as zero.
#![cfg(feature = "agriculture")]
use arca_rs::services::{wslca, wslsp, wsltv, wslum};
use arca_rs_workflows::agriculture::settlements::totals;

#[test]
fn milk_rejects_an_absent_tax_or_internally_inconsistent_totals() {
    use wslum::*;
    let mut expected = ResumenTotalesLiquidacion {
        total_basico: Some("100".parse().unwrap()),
        total_bonificaciones_calidad: Some("5".parse().unwrap()),
        total_penalizaciones_calidad: Some("3".parse().unwrap()),
        total_bonificaciones_comerciales: Some("2".parse().unwrap()),
        total_debitos_comerciales: Some("4".parse().unwrap()),
        total_otros_impuestos: Some("3.00".parse().unwrap()),
        total_liquidacion: Some("100".parse().unwrap()),
        alicuota_iva: Some("21".parse().unwrap()),
        importe_iva: Some("21".parse().unwrap()),
        total_neto_liquidacion: Some("118.00".parse().unwrap()),
    };
    let reply = |e: &ResumenTotalesLiquidacion| ConsultarLiquidacionPorNroComprobanteResponse {
        respuesta: LiquidacionDetalleRespuesta {
            liquidacion: Some(LiquidacionDetalle {
                encabezado: None,
                ajuste: None,
                tambero: None,
                tambo: None,
                balance_litros_porcentajes_solidos: None,
                concepto_basico_mercado_interno: None,
                concepto_basico_mercado_externo: None,
                bonificacion_penalizacion: vec![],
                otro_impuesto: vec![],
                resumen_kg_remitidos: None,
                resumen_totales: Some(e.clone()),
                remito: vec![],
                pdf: None,
            }),
            errores: None,
        },
    };
    let ok = reply(&expected);
    assert!(totals::dairy(&ok, &expected).is_ok());
    expected.total_otros_impuestos = None;
    assert!(totals::dairy(&reply(&expected), &expected).is_err());
    expected.total_otros_impuestos = Some("0.00".parse().unwrap());
    assert!(totals::dairy(&reply(&expected), &expected).is_err());
    expected.total_neto_liquidacion = Some("121.00".parse().unwrap());
    assert!(totals::dairy(&ok, &expected).is_err());
}

#[test]
fn cane_does_not_round_missing_or_excess_precision_into_a_match() {
    use wslca::*;
    let mut expected = ResumenTotalesRespuesta {
        importe_subtotal: Some("98.00".parse().unwrap()),
        importe_otros_conceptos: Some("2.00".parse().unwrap()),
        importe_neto_gravado: Some("100.00".parse().unwrap()),
        importe_iva: Some("21.00".parse().unwrap()),
        importe_subtotal_general: Some("121".parse().unwrap()),
        importe_tributos: Some("1".parse().unwrap()),
        importe_total: Some("122".parse().unwrap()),
    };
    let reply = |e: &ResumenTotalesRespuesta| ConsultarLiquidacionPorNroComprobanteResponse {
        respuesta: LiquidacionDetalleRespuesta {
            autorizacion: None,
            ajuste: None,
            emisor: None,
            receptor: None,
            datos_generales: None,
            remito: vec![],
            detalle: vec![],
            otro_concepto: vec![],
            tributo: vec![],
            resumen_totales: Some(e.clone()),
            pdf: None,
            errores: None,
            metadata: None,
        },
    };
    assert!(totals::cane(&reply(&expected), &expected).is_ok());
    for subtotal in [
        "98.01",
        "98.001",
        "999999999999999999999999999999999999999999999",
    ] {
        expected.importe_subtotal = Some(subtotal.parse().unwrap());
        assert!(totals::cane(&reply(&expected), &expected).is_err());
    }
    expected.importe_subtotal = None;
    assert!(totals::cane(&reply(&expected), &expected).is_err());
}

#[test]
fn tobacco_does_not_infer_missing_freight_or_ignore_withholding_differences() {
    use wsltv::*;
    let mut expected = TotalesOperacion {
        importe_flete: Some("0".parse().unwrap()),
        importe_bonificacion: Some("0".parse().unwrap()),
        importe_neto: Some("100".parse().unwrap()),
        alicuota_iva: Some("21".parse().unwrap()),
        importe_iva: Some("21".parse().unwrap()),
        subtotal: Some("121".parse().unwrap()),
        total_retenciones: Some("1.25".parse().unwrap()),
        total_tributos: Some("0.00".parse().unwrap()),
        total: Some("119.75".parse().unwrap()),
    };
    let reply = |e: &TotalesOperacion| ConsultarLiquidacionXNroComprobanteResponse {
        respuesta: LiquidacionDetalleRespuesta {
            liquidacion: Some(LiquidacionDetalle {
                cabecera: None,
                emisor: None,
                receptor: None,
                titular_compra: None,
                datos_operacion: None,
                detalle_operacion: None,
                retencion: vec![],
                tributo: vec![],
                totales_operacion: Some(e.clone()),
                flete: None,
                bonificacion: None,
                cae_ajustado: vec![],
                pdf: None,
            }),
            errores: None,
        },
    };
    let valid = reply(&expected);
    assert!(totals::tobacco(&valid, &expected).is_ok());
    expected.total_retenciones = Some("1.26".parse().unwrap());
    assert!(totals::tobacco(&valid, &expected).is_err());
    expected.importe_flete = None;
    assert!(totals::tobacco(&reply(&expected), &expected).is_err());
}

#[test]
fn the_operation_controls_the_sign_and_poultry_bonuses_are_not_added_twice() {
    use wslsp::*;
    let mut expected = ResumenTotalesRespuesta {
        importe_bruto: Some("100.01".parse().unwrap()),
        importe_iva_sobre_bruto: Some("21".parse().unwrap()),
        importe_total_gastos: Some("10".parse().unwrap()),
        importe_iva_sobre_gastos: Some("2.10".parse().unwrap()),
        importe_total_tributos: Some("1".parse().unwrap()),
        importe_bonificaciones: None,
        importe_penalizaciones: None,
        importe_total_neto: Some("107.91".parse().unwrap()),
    };
    let header = |op| CabeceraLiquidacionRespuesta {
        cod_operacion: Some(op),
        cae: None,
        fecha_vencimiento_cae: None,
        nro_codigo_barras: None,
        fecha_proceso_afip: None,
    };
    let sale = ConsultarLiquidacionPorNroComprobanteResponse {
        respuesta: LiquidacionDetalleRespuesta {
            cabecera: Some(header(1)),
            ajuste: None,
            emisor: None,
            receptor: None,
            datos_liquidacion: None,
            guia: vec![],
            dte: vec![],
            remito: vec![],
            item_detalle_liquidacion: vec![],
            gasto: vec![],
            tributo: vec![],
            datos_adicionales: None,
            resumen_totales: Some(expected.clone()),
            pdf: None,
            errores: None,
            metadata: None,
        },
    };
    assert!(totals::livestock(&sale, 1, &expected).is_ok());
    assert!(totals::livestock(&sale, 4, &expected).is_err());
    let bird = |op, e: &ResumenTotalesRespuesta| ConsultarLiquidacionAvicolaPorNroCompResponse {
        respuesta: LiquidacionAvicolaDetalleRespuesta {
            cabecera: Some(header(op)),
            emisor: None,
            receptor: None,
            datos_liquidacion: None,
            dte: vec![],
            remito: vec![],
            item_detalle_liquidacion: vec![],
            resultado_productivo: None,
            bonificacion_penalizacion: vec![],
            gasto: vec![],
            tributo: vec![],
            datos_adicionales: None,
            resumen_totales: Some(e.clone()),
            pdf: None,
            errores: None,
            metadata: None,
        },
    };
    assert!(totals::poultry(&bird(201, &expected), 201, &expected).is_err());
    expected.importe_bonificaciones = Some("7.00".parse().unwrap());
    expected.importe_penalizaciones = Some("2.00".parse().unwrap());
    assert!(totals::poultry(&bird(201, &expected), 201, &expected).is_ok());
    assert!(totals::poultry(&bird(204, &expected), 204, &expected).is_err());
    expected.importe_total_neto = Some("134.11".parse().unwrap());
    assert!(totals::poultry(&bird(204, &expected), 204, &expected).is_ok());
    assert!(totals::poultry(&bird(4, &expected), 4, &expected).is_err());
}
