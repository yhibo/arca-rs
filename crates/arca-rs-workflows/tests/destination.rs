//! CPEDG issued by a destination plant, with an independent origin decision.
#![cfg(feature = "agriculture")]
use arca_rs::{Cuit, services::wscpe::*};
use arca_rs_workflows::agriculture::{
    Waybill,
    waybill::{Expected, OriginDecision},
};
const HOLDER: i64 = 30_000_000_007;
const ORIGIN: i64 = 20_123_456_786;
const RECIPIENT: i64 = 20_000_000_001;
fn actor(n: i64) -> Cuit {
    n.to_string().parse().unwrap()
}

fn issue() -> AutorizarCpeEmisionDestinoDg {
    AutorizarCpeEmisionDestinoDg {
        solicitud: AutorizarEmisionDestinoDgSolicitud {
            cabecera: CabeceraAutomotorDgSolicitud {
                tipo_cp: 286,
                sucursal: 2,
                nro_orden: 3,
            },
            origen: OrigenEmisionDestinoDgSolicitud {
                cuit_origen: ORIGIN,
                planta: 2,
                domicilio_origen: DomicilioPuc { tipo: 1, orden: 1 },
            },
            intervinientes: None,
            datos_carga: DatosCargaAutomotorDgSolicitud {
                cod_grano: 9,
                cod_derivado_granario: 21,
                peso_bruto: 300,
                peso_tara: 20,
                tipo_embalaje: 1,
                otro_embalaje: None,
                unidad_medida: 1,
                cantidad_unidades: Some(5),
                kg_litro_m3: None,
                lote: None,
                fecha_lote: None,
            },
            destino: DestinoEmisionDestinoDgSolicitud {
                cuit: HOLDER,
                planta: 4,
                domicilio_destino: DomicilioPuc { tipo: 1, orden: 2 },
            },
            destinatario: DestinatarioSolicitud { cuit: RECIPIENT },
            transporte: TransporteAutomotorDgSolicitud {
                cuit_transportista: RECIPIENT,
                dominio: vec!["ABC123".into()],
                fecha_hora_partida: "2026-01-14T12:00:00".into(),
                km_recorrer: 17,
                cuit_chofer: ORIGIN,
                tarifa: None,
                cuit_pagador_flete: HOLDER,
                cuit_intermediario_flete: None,
            },
            observaciones: None,
        },
    }
}
fn detail() -> DetalleEmisionDestinoDgRespuesta {
    DetalleEmisionDestinoDgRespuesta {
        cabecera: Some(CabeceraRespuesta {
            tipo_carta_porte: Some(286),
            sucursal: Some(2),
            nro_orden: Some(3),
            nro_ctg: None,
            fecha_emision: None,
            estado: Some("PO".into()),
            fecha_inicio_estado: None,
            fecha_vencimiento: None,
            observaciones: None,
            anulacion_motivo: None,
            anulacion_observaciones: None,
        }),
        origen: Some(OrigenEmisionDestinoDgRespuesta {
            planta: Some(2),
            domicilio_origen: "fixture".into(),
            cuit_origen: Some(ORIGIN),
        }),
        intervinientes: None,
        datos_carga: Some(DatosCargaAutomotorDgRespuesta {
            cod_grano: Some(9),
            cod_derivado_granario: Some(21),
            peso_bruto: Some(300),
            peso_tara: Some(20),
            peso_bruto_descarga: None,
            peso_tara_descarga: None,
            tipo_embalaje: Some(1),
            otro_embalaje: None,
            unidad_medida: Some(1),
            cantidad_unidades: Some(5),
            kg_litro_m3: None,
            lote: None,
            fecha_lote: None,
        }),
        destino: Some(DestinoEmisionDestinoRespuesta {
            cuit: Some(HOLDER),
            planta: Some(4),
            domicilio_destino: None,
            cuit_titular_planta: Some(HOLDER),
        }),
        destinatario: Some(DestinatarioRespuesta {
            cuit: Some(RECIPIENT),
        }),
        transporte: Some(TransporteAutomotorDgRespuesta {
            cuit_transportista: RECIPIENT,
            dominio: vec!["ABC123".into()],
            fecha_hora_partida: "2026-01-14T12:00:00".into(),
            km_recorrer: 17,
            cuit_chofer: ORIGIN,
            tarifa: None,
            tarifa_referencia: None,
            cuit_pagador_flete: Some(HOLDER),
            cuit_intermediario_flete: None,
        }),
        pdf: None,
        errores: None,
        metadata: None,
    }
}
fn record() -> Waybill {
    Waybill::by_order(
        &actor(HOLDER),
        CartaPorte {
            tipo_cpe: 286,
            sucursal: 2,
            nro_orden: 3,
        },
        &[286],
    )
    .unwrap()
}
fn pending() -> ConsultarCpeEmitidasDestinoDgPendientesActivacionResponse {
    ConsultarCpeEmitidasDestinoDgPendientesActivacionResponse {
        respuesta: ConsultarCpeEmitidasDestinoDgPendientesActivacionRespuesta {
            carta_porte: vec![CpeEmitidasDestinoDgRespuesta {
                tipo_carta_porte: Some(286),
                sucursal: Some(2),
                nro_orden: Some(3),
                cuit_solicitante: Some(HOLDER),
                fecha_partida: None,
            }],
            errores: None,
            metadata: None,
        },
    }
}
fn query() -> ConsultarCpeEmitidasDestinoDgPendientesActivacion {
    ConsultarCpeEmitidasDestinoDgPendientesActivacion {
        solicitud: ConsultarCpeEmitidasDestinoDgPendientesActivacionSolicitud { planta: 2 },
    }
}
fn acceptance() -> AceptarEmisionDestinoDg {
    AceptarEmisionDestinoDg {
        solicitud: AceptarEmisionDestinoDgSolicitud {
            cuit_solicitante: HOLDER,
            cuit_destino: HOLDER,
            carta_porte: CartaPorte {
                tipo_cpe: 286,
                sucursal: 2,
                nro_orden: 3,
            },
        },
    }
}

#[test]
fn only_the_origin_decides_on_a_unique_pending_application_before_a_ctg_exists() {
    let key = record();
    let saved = issue();
    let origin = actor(ORIGIN);
    let holder = actor(HOLDER);
    assert!(key.check_destination_issue(&holder, &saved).is_ok());
    assert!(key.check_destination_issue(&origin, &saved).is_err());
    let row = detail();
    assert_eq!(row.cabecera.as_ref().unwrap().nro_ctg, None);
    let accept = OriginDecision::Accept(&acceptance());
    let decline = OriginDecision::Decline(&RechazarEmisionDestinoDg {
        solicitud: RechazarEmisionDestinoDgSolicitud {
            cuit_solicitante: HOLDER,
            cuit_destino: HOLDER,
            carta_porte: CartaPorte {
                tipo_cpe: 286,
                sucursal: 2,
                nro_orden: 3,
            },
        },
    });
    let list = pending();
    let q = query();
    let check = |principal: &Cuit, command: OriginDecision<'_>| {
        key.check_origin_decision(principal, &saved, &row, &q, &list, command)
    };
    assert_eq!(check(&origin, accept), Ok(Expected::Status("AC")));
    assert_eq!(check(&origin, decline), Ok(Expected::Status("IN")));
    assert!(check(&holder, accept).is_err());
    assert!(check(&actor(RECIPIENT), decline).is_err());
}

#[test]
fn missing_or_stale_evidence_never_projects_activation() {
    let command = OriginDecision::Accept(&acceptance());
    let reject =
        |r: &DetalleEmisionDestinoDgRespuesta,
         q: &ConsultarCpeEmitidasDestinoDgPendientesActivacion,
         list: &ConsultarCpeEmitidasDestinoDgPendientesActivacionResponse| {
            assert!(
                record()
                    .check_origin_decision(&actor(ORIGIN), &issue(), r, q, list, command)
                    .is_err()
            )
        };
    let mut list = pending();
    list.respuesta
        .carta_porte
        .push(list.respuesta.carta_porte[0].clone());
    reject(&detail(), &query(), &list);
    list.respuesta.carta_porte.clear();
    reject(&detail(), &query(), &list);
    let mut q = query();
    q.solicitud.planta += 1;
    reject(&detail(), &q, &pending());
    let mut row = detail();
    row.cabecera.as_mut().unwrap().estado = Some("AC".into());
    reject(&row, &query(), &pending());
    row = detail();
    row.datos_carga.as_mut().unwrap().peso_bruto = None;
    reject(&row, &query(), &pending());
    row = detail();
    row.destino.as_mut().unwrap().cuit_titular_planta = None;
    reject(&row, &query(), &pending());
    row = detail();
    row.transporte.as_mut().unwrap().cuit_pagador_flete = Some(RECIPIENT);
    reject(&row, &query(), &pending());
}
