//! Candidate CAEs remain subject to a separate economic comparison.
#![cfg(feature = "agriculture")]
use arca_rs::Cuit;
use arca_rs_workflows::agriculture::{Settlement, settlements::tobacco_candidate, tobacco};
const BUYER: i64 = 30_000_000_007;
const SELLER: i64 = 20_123_456_786;
const CAE: i64 = 11_111_111_111_111;
fn cuit(n: i64) -> Cuit {
    n.to_string().parse().unwrap()
}
fn key(kind: i16) -> Settlement {
    Settlement::new(2, kind, 3, &[kind]).unwrap()
}

#[test]
fn dairy_keeps_buyer_farmer_and_adjustment_distinct() {
    use arca_rs::services::wslum::*;
    let q = key(48);
    let adjustment = LiquidacionAjustadaSolicitud {
        tipo_ajuste: "FISICO".into(),
        formulario_papel: None,
        cae_a_ajustar: Some(CAE - 1),
    };
    let row = LiquidacionDetalle {
        encabezado: Some(EncabezadoLiquidacion {
            cae: Some(CAE),
            tipo_comprobante: Some("48".into()),
            nro_comprobante: Some(3),
            fecha_comprobante: None,
            periodo: None,
            fecha_vencimiento: Some("2026-03-11".into()),
            fecha: None,
            punto_venta: Some("00002".into()),
            iibb_adquirente: None,
            cuit_comprador: Some(BUYER.to_string()),
            razon_social_comprador: None,
            domicilio_comprador: None,
            domicilio_sede: None,
            inscripcion_registro_publico: None,
            situacion_iva_comprador: None,
            inicio_actividades_comprador: None,
            condicion_venta: vec![],
            datos_adicionales: None,
        }),
        ajuste: Some(adjustment.clone()),
        tambero: Some(TamberoDetalle {
            razon_social: None,
            domicilio_fiscal: None,
            localidad: None,
            cod_postal: None,
            provincia: None,
            situacion_iva: None,
            cuit: Some(SELLER.to_string()),
            iibb: None,
        }),
        tambo: None,
        balance_litros_porcentajes_solidos: None,
        concepto_basico_mercado_interno: None,
        concepto_basico_mercado_externo: None,
        bonificacion_penalizacion: vec![],
        otro_impuesto: vec![],
        resumen_kg_remitidos: None,
        resumen_totales: None,
        remito: vec![],
        pdf: None,
    };
    let reply = ConsultarLiquidacionPorNroComprobanteResponse {
        respuesta: LiquidacionDetalleRespuesta {
            liquidacion: Some(row),
            errores: None,
        },
    };
    assert_eq!(
        q.dairy_candidate(&cuit(BUYER), &cuit(SELLER), Some(&adjustment), &reply),
        Ok(CAE)
    );
    assert!(
        q.dairy_candidate(&cuit(BUYER), &cuit(SELLER), None, &reply)
            .is_err()
    );
    assert!(
        q.dairy_candidate(&cuit(SELLER), &cuit(BUYER), Some(&adjustment), &reply)
            .is_err()
    );
}

#[test]
fn cane_adjustments_must_point_to_each_original_line() {
    use arca_rs::services::wslca::*;
    let q = key(171);
    let voucher = q.cane().solicitud.comprobante;
    let original = Comprobante {
        nro_comprobante: 1,
        ..voucher.clone()
    };
    let adjustment = GenerarAjustePrecio {
        solicitud: GenerarAjustePrecioSolicitud {
            emisor: EmisorAjustePrecioSolicitud {
                comprobante: voucher.clone(),
                tipo_ajuste: 2,
            },
            datos_generales: DatosGeneralesSolicitud {
                fecha_comprobante: "2026-02-01".into(),
                condicion_venta: vec![],
                medio_pago: vec![],
            },
            detalle: vec![DetalleAjustePrecioSolicitud {
                comprobante_ajustado: original.clone(),
                nro_orden_item_ajustado: 1,
                diferencia_precio: "1.00".parse().unwrap(),
            }],
            otro_concepto: vec![],
            tributo: vec![],
        },
    };
    let line = DetalleLiquidacionRespuesta {
        nro_orden: None,
        producto: None,
        cantidad: None,
        unidad_medida: None,
        precio_unitario: None,
        importe_subtotal: None,
        alicuota_iva: None,
        importe_iva: None,
        importe_total: None,
        detalle_ajuste: Some(DetalleAjusteRespuesta {
            comprobante_ajustado: Some(original),
            nro_orden_ajustado: Some(1),
        }),
    };
    let mut reply = ConsultarLiquidacionPorNroComprobanteResponse {
        respuesta: LiquidacionDetalleRespuesta {
            autorizacion: Some(AutorizacionLiquidacionRespuesta {
                cae: Some(CAE),
                fecha_vencimiento_cae: Some("2026-03-11".into()),
                fecha_proceso_afip: None,
            }),
            ajuste: Some(AjusteRespuesta {
                tipo_ajuste: Some(2),
                es_devolucion_mercaderia: None,
            }),
            emisor: Some(EmisorRespuesta {
                comprobante: Some(voucher),
                fecha_inicio_actividades: None,
                razon_social: None,
                iibb: None,
                leyenda: None,
                situacion_iva: None,
                domicilio_punto_venta: None,
            }),
            receptor: Some(ReceptorRespuesta {
                cuit: Some(SELLER),
                razon_social: None,
                iibb: None,
                situacion_iva: None,
                domicilio: None,
                localidad: None,
                provincia: None,
            }),
            datos_generales: None,
            remito: vec![],
            detalle: vec![line],
            otro_concepto: vec![],
            tributo: vec![],
            resumen_totales: None,
            pdf: None,
            errores: None,
            metadata: None,
        },
    };
    assert_eq!(
        q.cane_candidate(&cuit(SELLER), Some(&adjustment), &reply),
        Ok(CAE)
    );
    reply.respuesta.detalle[0]
        .detalle_ajuste
        .as_mut()
        .unwrap()
        .nro_orden_ajustado = Some(2);
    assert!(
        q.cane_candidate(&cuit(SELLER), Some(&adjustment), &reply)
            .is_err()
    );
    assert!(q.cane_candidate(&cuit(SELLER), None, &reply).is_err());
}

#[test]
fn tobacco_checks_every_adjusted_cae_and_the_verbatim_type() {
    use arca_rs::services::wsltv::*;
    let q = tobacco(2, "151", 3, &["151"]).unwrap();
    let row = LiquidacionDetalle {
        cabecera: Some(CabeceraLiquidacion {
            tipo_comprobante: Some("151".into()),
            fecha_liquidacion: None,
            fecha_vencimiento: Some("2026-03-11".into()),
            punto_venta: Some(2),
            domicilio_punto_venta: None,
            cod_deposito_acopio: None,
            domicilio_deposito_acopio: None,
            nro_comprobante: Some(3),
            cae: Some(CAE),
            tipo_ajuste: Some("C".into()),
        }),
        emisor: Some(EmisorDetalle {
            cuit: Some(BUYER),
            razon_social: None,
            situacion_iva: None,
            domicilio: None,
            nombre_localidad: None,
            cod_provincia: None,
            iibb: None,
            fecha_inicio_actividad: None,
        }),
        receptor: Some(ReceptorDetalle {
            cuit: Some(SELLER),
            razon_social: None,
            situacion_iva: None,
            domicilio: None,
            nombre_localidad: None,
            cod_provincia: None,
            iibb: None,
            nro_socio: None,
            nro_fet: None,
        }),
        titular_compra: None,
        datos_operacion: None,
        detalle_operacion: None,
        retencion: vec![],
        tributo: vec![],
        totales_operacion: None,
        flete: None,
        bonificacion: None,
        cae_ajustado: vec![CAE - 1, CAE - 2],
        pdf: None,
    };
    let reply = ConsultarLiquidacionXNroComprobanteResponse {
        respuesta: LiquidacionDetalleRespuesta {
            liquidacion: Some(row),
            errores: None,
        },
    };
    assert_eq!(
        tobacco_candidate(&q, &cuit(BUYER), &cuit(SELLER), &[CAE - 1, CAE - 2], &reply),
        Ok(CAE)
    );
    assert!(tobacco_candidate(&q, &cuit(BUYER), &cuit(SELLER), &[CAE - 1], &reply).is_err());
    let other = tobacco(2, "0151", 3, &["0151"]).unwrap();
    assert!(
        tobacco_candidate(
            &other,
            &cuit(BUYER),
            &cuit(SELLER),
            &[CAE - 1, CAE - 2],
            &reply
        )
        .is_err()
    );
}

#[test]
fn livestock_adjustments_and_poultry_document_types_follow_distinct_contracts() {
    use arca_rs::services::wslsp::*;
    let q = key(180);
    let original = ComprobanteAAjustar {
        punto_venta: 2,
        tipo_comprobante: 180,
        nro_comprobante: 1,
    };
    let mut command = GenerarAjuste {
        solicitud: GenerarAjusteSolicitud {
            tipo_ajuste: "C".into(),
            fecha_comprobante: "2026-02-01".into(),
            emisor: EmisorAjusteSolicitud {
                punto_venta: 2,
                nro_comprobante: 3,
                comprobante_a_ajustar: original.clone(),
            },
            item_detalle_ajuste_liquidacion: vec![],
            ajuste_financiero: None,
            datos_adicionales: None,
        },
    };
    let reply = ConsultarLiquidacionPorNroComprobanteResponse {
        respuesta: LiquidacionDetalleRespuesta {
            cabecera: Some(CabeceraLiquidacionRespuesta {
                cod_operacion: None,
                cae: Some(CAE),
                fecha_vencimiento_cae: Some("2026-03-11".into()),
                nro_codigo_barras: None,
                fecha_proceso_afip: None,
            }),
            ajuste: Some(AjusteRespuesta {
                tipo_ajuste: Some("C".into()),
                modo_ajuste: None,
                comprobante_ajustado: Some(original),
            }),
            emisor: Some(EmisorRespuesta {
                punto_venta: Some(2),
                tipo_comprobante: Some(180),
                nro_comprobante: Some(3),
                cod_caracter: None,
                fecha_inicio_actividades: None,
                razon_social: None,
                iibb: None,
                domicilio_punto_venta: None,
                situacion_iva: None,
                nro_ruca: None,
                nro_renspa: None,
                cuit_autorizado: None,
                nombre_autorizado: None,
            }),
            receptor: Some(ReceptorRespuesta {
                cuit: Some(SELLER),
                nombre: None,
                cod_caracter: None,
                iibb: None,
                fecha_inicio_actividades: None,
                nro_renspa: None,
                nro_ruca: None,
                cuit_autorizado: None,
                nombre_autorizado: None,
                situacion_iva: None,
                domicilio: None,
                nombre_localidad: None,
                cod_provincia: None,
                codigo_postal: None,
            }),
            datos_liquidacion: None,
            guia: vec![],
            dte: vec![],
            remito: vec![],
            item_detalle_liquidacion: vec![],
            gasto: vec![],
            tributo: vec![],
            datos_adicionales: None,
            resumen_totales: None,
            pdf: None,
            errores: None,
            metadata: None,
        },
    };
    assert_eq!(
        q.livestock_candidate(&cuit(SELLER), Some(&command), &reply),
        Ok(CAE)
    );
    command
        .solicitud
        .emisor
        .comprobante_a_ajustar
        .nro_comprobante += 1;
    assert!(
        q.livestock_candidate(&cuit(SELLER), Some(&command), &reply)
            .is_err()
    );
    let bird = ConsultarLiquidacionAvicolaPorNroCompResponse {
        respuesta: LiquidacionAvicolaDetalleRespuesta {
            cabecera: Some(CabeceraLiquidacionRespuesta {
                cod_operacion: None,
                cae: Some(CAE),
                fecha_vencimiento_cae: Some("2026-03-11".into()),
                nro_codigo_barras: None,
                fecha_proceso_afip: None,
            }),
            emisor: Some(EmisorAvicolaRespuesta {
                punto_venta: Some(2),
                tipo_comprobante: Some(180),
                nro_comprobante: Some(3),
                cod_caracter: None,
                fecha_inicio_actividades: None,
                razon_social: None,
                iibb: None,
                domicilio_punto_venta: None,
                situacion_iva: None,
                nro_ruca: None,
                nro_renspa: None,
            }),
            receptor: Some(ReceptorAvicolaRespuesta {
                cod_caracter: None,
                tipo_doc: Some("80".into()),
                nro_doc: Some(SELLER),
                nombre: None,
                situacion_iva: None,
                iibb: None,
                domicilio: None,
                nombre_localidad: None,
                cod_provincia: None,
                codigo_postal: None,
                nro_ruca: None,
                nro_renspa: None,
            }),
            datos_liquidacion: None,
            dte: vec![],
            remito: vec![],
            item_detalle_liquidacion: vec![],
            resultado_productivo: None,
            bonificacion_penalizacion: vec![],
            gasto: vec![],
            tributo: vec![],
            datos_adicionales: None,
            resumen_totales: None,
            pdf: None,
            errores: None,
            metadata: None,
        },
    };
    assert_eq!(q.poultry_candidate("80", SELLER, &bird), Ok(CAE));
    assert!(q.poultry_candidate("96", SELLER, &bird).is_err());
}
