//! Synthetic WSCPE data, with distinct applicant, destination and consignee.
#![cfg(feature = "agriculture")]
use arca_rs::{Cuit, Environment, services::wscpe::*};
use arca_rs_workflows::{
    Error,
    agriculture::{
        Waybill,
        waybill::{Command, Detail, Expected, Parties, Permission, Snapshot},
    },
    transition::Grant,
};

const APPLICANT: i64 = 30_000_000_007;
const DESTINATION: i64 = 20_123_456_786;
const CONSIGNEE: i64 = 20_000_000_001;
fn cuit(n: i64) -> Cuit {
    n.to_string().parse().unwrap()
}
fn key(kind: i16) -> CartaPorte {
    CartaPorte {
        tipo_cpe: kind,
        sucursal: 1,
        nro_orden: 24,
    }
}
fn header(kind: i16, status: &str) -> CabeceraRespuesta {
    CabeceraRespuesta {
        tipo_carta_porte: Some(kind.into()),
        sucursal: Some(1),
        nro_orden: Some(24),
        nro_ctg: Some(42),
        fecha_emision: None,
        estado: Some(status.into()),
        fecha_inicio_estado: Some("fixture".into()),
        fecha_vencimiento: None,
        observaciones: None,
        anulacion_motivo: None,
        anulacion_observaciones: None,
    }
}
fn destination() -> DestinoRespuesta {
    DestinoRespuesta {
        cuit: Some(DESTINATION),
        cod_provincia: None,
        cod_localidad: None,
        planta: None,
        planta_observaciones: None,
        domicilio_destino: None,
    }
}
macro_rules! detail {
    ($name:ident,$code:expr,$status:expr,$dest:expr $(,$extra:ident)*) => {
        $name {cabecera:Some(header($code,$status)), origen:None, intervinientes:None, datos_carga:None,
            destino: Some($dest),destinatario:Some(DestinatarioRespuesta { cuit:Some(CONSIGNEE) }),pdf:None, errores:None,metadata:None, $($extra:None,)*}
    };
}
fn snapshot(kind: i16, status: &str) -> Snapshot {
    let applicant = cuit(APPLICANT);
    let order = Waybill::by_order(&applicant, key(kind), &[kind]).unwrap();
    let parties = Parties {
        environment: Environment::Homologation,
        destination: &cuit(DESTINATION),
        consignee: &cuit(CONSIGNEE),
        types: &[kind],
    };
    macro_rules! correlate {
        ($detail:expr) => {{
            let doc = $detail;
            let result = order.correlate(&parties, doc).unwrap();
            assert_eq!(result.status(), status);
            assert_eq!(result.by_ctg().correlate(&parties, doc).unwrap(), result);
            assert!(
                Waybill::by_ctg(&applicant, 41)
                    .unwrap()
                    .correlate(&parties, doc)
                    .is_err()
            );
            result
        }};
    }
    match kind {
        74 => {
            let row = detail!(
                DetalleAutomotorRespuesta,
                kind,
                status,
                destination(),
                transporte,
                corresponde_retiro_productor,
                retiro_productor
            );
            correlate!(Detail::Road(&row))
        }
        75 => {
            let row = detail!(
                DetalleFerroviariaRespuesta,
                kind,
                status,
                destination(),
                transporte,
                corresponde_retiro_productor,
                retiro_productor
            );
            correlate!(Detail::Rail(&row))
        }
        284 => {
            let row = detail!(
                DetalleAutomotorDgRespuesta,
                kind,
                status,
                destination(),
                transporte
            );
            correlate!(Detail::RoadDerivatives(&row))
        }
        285 => {
            let row = detail!(
                DetalleFerroviariaDgRespuesta,
                kind,
                status,
                destination(),
                transporte
            );
            correlate!(Detail::RailDerivatives(&row))
        }
        286 => {
            let row = detail!(
                DetalleEmisionDestinoDgRespuesta,
                kind,
                status,
                DestinoEmisionDestinoRespuesta {
                    cuit: Some(DESTINATION),
                    planta: None,
                    domicilio_destino: None,
                    cuit_titular_planta: Some(DESTINATION)
                },
                transporte
            );
            correlate!(Detail::Destination(&row))
        }
        287 => {
            let row = detail!(
                DetalleDuctosDgRespuesta,
                kind,
                status,
                DestinoDuctosDgRespuesta {
                    cuit: Some(DESTINATION),
                    cod_provincia: None,
                    cod_localidad: None,
                    planta: None,
                    domicilio_destino: None,
                    fecha_hora_inicio_envio: None,
                    fecha_hora_fin_envio: None
                }
            );
            correlate!(Detail::Pipeline(&row))
        }
        _ => panic!("fixture missing"),
    }
}
fn check(before: &Snapshot, actor: i64, command: Command<'_>) -> Result<Expected, Error> {
    let grant = Grant {
        revision: 1.try_into().unwrap(),
        key: Permission {
            before,
            actor: &cuit(actor),
            command,
        },
    };
    assert!(before.check(&grant, None).is_err());
    let stale = Grant {
        revision: 2.try_into().unwrap(),
        ..grant
    };
    assert!(before.check(&grant, Some(&stale)).is_err());
    before.check(&grant, Some(&grant))
}

#[test]
fn final_confirmation_uses_the_mode_specific_weight_fields() {
    macro_rules! confirmed {
        ($kind:expr, $action:ident, $request:ident, $body:ident $(,$field:ident:$value:expr)*) => {{
            let snapshot=snapshot($kind,"CF");
            let mut req=$request { solicitud:$body { cuit_solicitante:APPLICANT,carta_porte:key($kind),
                peso_bruto_descarga:1200, $($field:$value,)* } };
            assert!(check(&snapshot,APPLICANT,Command::$action(&req)).is_err());
            assert_eq!(check(&snapshot,DESTINATION,Command::$action(&req)),Ok(Expected::Status("CN")));
            req.solicitud.peso_bruto_descarga=0;
            assert!(check(&snapshot,DESTINATION,Command::$action(&req)).is_err());
        }};
    }
    let branch = || Ramal {
        codigo: 1,
        descripcion: None,
    };
    confirmed!(75,FinishRail,ConfirmacionDefinitivaCpeFerroviaria,ConfirmacionFerroviariaSolicitud,
        peso_tara_descarga:200,ramal_descarga:branch(),intervinientes:None,destinatario:None);
    confirmed!(285,FinishRailDerivatives,ConfirmacionDefinitivaCpeFerroviariaDg,ConfirmacionFerroviariaDgSolicitud,
        peso_tara_descarga:200,ramal_descarga:branch());
    for kind in [284, 286] {
        confirmed!(kind,FinishRoadDerivatives,ConfirmacionDefinitivaCpeAutomotorDg,ConfirmacionAutomotorDgSolicitud,peso_tara_descarga:200);
    }
    confirmed!(
        287,
        FinishPipeline,
        ConfirmacionDefinitivaCpeDuctosDg,
        ConfirmacionDuctosDgSolicitud
    );
}

#[test]
fn six_modes_require_the_destination_and_applicant_in_different_places() {
    for kind in [74, 75, 284, 285, 286, 287] {
        let before = snapshot(kind, "AC");
        let mut arrival = ConfirmarArriboCpe {
            solicitud: ConfirmarArriboSolicitud {
                cuit_solicitante: APPLICANT,
                carta_porte: key(kind),
            },
        };
        for wrong in [APPLICANT, CONSIGNEE] {
            assert!(check(&before, wrong, Command::Arrive(&arrival)).is_err());
        }
        assert_eq!(
            check(&before, DESTINATION, Command::Arrive(&arrival)),
            Ok(Expected::Status("CF"))
        );
        let arrived = snapshot(kind, "CF");
        assert!(check(&arrived, DESTINATION, Command::Arrive(&arrival)).is_err());
        arrival.solicitud.cuit_solicitante = DESTINATION;
        assert!(check(&before, DESTINATION, Command::Arrive(&arrival)).is_err());
        let finish = ConfirmacionDefinitivaCpeAutomotor {
            solicitud: ConfirmacionAutomotorSolicitud {
                cuit_solicitante: APPLICANT,
                carta_porte: key(kind),
                intervinientes: None,
                peso_bruto_descarga: 1500,
                peso_tara_descarga: 500,
            },
        };
        assert_eq!(
            check(&arrived, DESTINATION, Command::FinishRoad(&finish)).is_ok(),
            kind == 74
        );
        let incident = InformarContingencia {
            solicitud: InformarContingenciaSolicitud {
                carta_porte: key(kind),
                contingencia: DetalleContingenciaSolicitud {
                    concepto: "B".into(),
                    descripcion: None,
                },
            },
        };
        assert_eq!(
            check(&before, APPLICANT, Command::Incident(&incident)).is_ok(),
            !matches!(kind, 286 | 287)
        );
    }
}

#[test]
fn two_outcomes_of_arrival_and_diversion_require_consistent_payloads() {
    let before = snapshot(74, "CF");
    let mut reject = RechazoCpe {
        solicitud: RechazoCpeSolicitud {
            cuit_solicitante: APPLICANT,
            carta_porte: key(74),
            rechazo_motivo: Some(3),
            rechazo_observaciones: None,
        },
    };
    assert!(check(&before, DESTINATION, Command::Reject(&reject)).is_err());
    reject.solicitud.rechazo_observaciones = Some("fixture".into());
    assert_eq!(
        check(&before, DESTINATION, Command::Reject(&reject)),
        Ok(Expected::Status("RE"))
    );
    let diversion = DesvioCpeAutomotor {
        solicitud: DesvioAutomotorSolicitud {
            cuit_solicitante: APPLICANT,
            carta_porte: key(74),
            destino: DesvioDestinoAutomotorSolicitud {
                cuit: CONSIGNEE,
                cod_provincia: 1,
                cod_localidad: 2,
                planta: 3,
                es_destino_campo: false,
            },
            transporte: TransporteAutomotorModificaSolicitud {
                fecha_hora_partida: "2026-02-10T12:00:00".into(),
                km_recorrer: 12,
                codigo_turno: None,
            },
        },
    };
    assert_eq!(
        check(&before, DESTINATION, Command::DivertRoad(&diversion)),
        Ok(Expected::Details("AC"))
    );
    assert!(check(&before, APPLICANT, Command::DivertRoad(&diversion)).is_err());
    assert!(
        check(
            &snapshot(74, "RE"),
            DESTINATION,
            Command::DivertRoad(&diversion)
        )
        .is_err()
    );
}

#[test]
fn an_incident_changes_the_allowed_closure_while_an_edit_must_match_the_ctg() {
    let before = snapshot(287, "AC");
    let mut edit = EditarCpedgDuctos {
        solicitud: EditarActivaDgDuctosSolicitud {
            nro_ctg: 42,
            cod_grano: None,
            cod_derivado_granario: None,
            unidad_medida: None,
            tipo_embalaje: None,
            intervinientes: None,
            cuit_destinatario: None,
            observaciones: Some("fixture".into()),
        },
    };
    assert_eq!(
        check(&before, APPLICANT, Command::EditPipeline(&edit)),
        Ok(Expected::Details("AC"))
    );
    edit.solicitud.nro_ctg += 1;
    assert!(check(&before, APPLICANT, Command::EditPipeline(&edit)).is_err());
    let cancel = AnularCpe {
        solicitud: AnularCpeSolicitud {
            carta_porte: key(287),
            anulacion_motivo: Some(2),
            anulacion_observaciones: None,
        },
    };
    assert_eq!(
        check(&before, APPLICANT, Command::Cancel(&cancel)),
        Ok(Expected::Status("AN"))
    );
    let incident = snapshot(287, "CO");
    assert!(check(&incident, APPLICANT, Command::Cancel(&cancel)).is_err());
    let mut closure = CerrarContingenciaCpe {
        solicitud: CerrarContingenciaFerroviariaSolicitud {
            carta_porte: key(287),
            concepto: "B".into(),
            reactivacion_destino: None,
            motivo_desactivacion_cp: None,
        },
    };
    assert_eq!(
        check(&incident, APPLICANT, Command::Close(&closure)),
        Ok(Expected::Details("CO"))
    );
    closure.solicitud.concepto = "C".into();
    assert!(check(&incident, APPLICANT, Command::Close(&closure)).is_err());
    closure.solicitud.motivo_desactivacion_cp = Some(DesactivacionSolicitud {
        concepto: "B".into(),
        descripcion: None,
    });
    assert_eq!(
        check(&incident, APPLICANT, Command::Close(&closure)),
        Ok(Expected::Status("DE"))
    );
}

#[test]
fn a_pdf_warning_neither_hides_other_errors_nor_overrides_mismatched_parties() {
    let applicant = cuit(APPLICANT);
    let order = Waybill::by_order(&applicant, key(74), &[74]).unwrap();
    let parties = Parties {
        environment: Environment::Homologation,
        destination: &cuit(DESTINATION),
        consignee: &cuit(CONSIGNEE),
        types: &[74],
    };
    let mut row = detail!(
        DetalleAutomotorRespuesta,
        74,
        "AC",
        destination(),
        transporte,
        corresponde_retiro_productor,
        retiro_productor
    );
    row.errores = Some(Errores {
        error: vec![CodigoDescripcion {
            codigo: "550".into(),
            descripcion: "fixture".into(),
        }],
    });
    assert!(
        order
            .correlate(&parties, Detail::Road(&row))
            .unwrap()
            .pdf_warning()
    );
    row.errores.as_mut().unwrap().error.push(CodigoDescripcion {
        codigo: "500".into(),
        descripcion: "fixture".into(),
    });
    assert!(order.correlate(&parties, Detail::Road(&row)).is_err());
    row.errores = None;
    row.destinatario.as_mut().unwrap().cuit = Some(DESTINATION);
    assert!(order.correlate(&parties, Detail::Road(&row)).is_err());
}
