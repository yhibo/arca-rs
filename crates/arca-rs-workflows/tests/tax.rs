//! Replay of synthetic WS DDJJ and WSRGIVA envelopes.
#![cfg(feature = "tax")]
use arca_rs::{
    Environment,
    services::{wsddjj as dj, wsrgiva as iva},
};
use arca_rs_workflows::{
    tax::{Contract, Filing, Perception, Profile, filing, perceptions},
    transition::Grant,
};
use time::macros::date;

const A: i64 = 30_000_000_007;
const B: i64 = 20_123_456_786;
fn grant(contract: Contract) -> Grant<Profile> {
    Grant {
        key: Profile {
            environment: Environment::Homologation,
            represented: A.to_string().parse().unwrap(),
            contract,
        },
        revision: 1.try_into().unwrap(),
    }
}

#[test]
fn declaration_compares_the_wire_key_and_optional_receipt_across_schema_changes() {
    let recorded = Filing::Recorded {
        transaction: 7,
        submitted: None,
    };
    assert_eq!(format!("{recorded:?}"), "Recorded([redacted])");
    let original = grant(Contract::Declaration("fixture-1".into()));
    let rotated = grant(Contract::Declaration("fixture-2".into()));
    let query = dj::Consulta {
        file_name: "fixture.zip".into(),
        formulario: 181,
        contribuyente_cuit: A,
        md5: "a".repeat(32),
    };
    let receipt = dj::UploadResponse { return_value: 7 };
    let lookup = dj::ConsultaPresentacionReturn {
        file_name: query.file_name.clone(),
        formulario: query.formulario,
        contribuyente_cuit: A,
        md5: query.md5.clone(),
        numero_transaccion: Some(7),
        fecha_hora_presentacion: None,
    };
    let review = |row| {
        filing(
            &original,
            Some(&original),
            &query,
            Some(&receipt),
            &dj::ConsultaResponse {
                return_value: Some(row),
            },
        )
    };
    assert_eq!(
        review(lookup.clone()),
        Ok(Filing::Recorded {
            transaction: 7,
            submitted: None
        })
    );
    assert_eq!(
        review(dj::ConsultaPresentacionReturn {
            numero_transaccion: None,
            ..lookup.clone()
        }),
        Ok(Filing::Pending)
    );
    assert_eq!(
        review(dj::ConsultaPresentacionReturn {
            numero_transaccion: Some(8),
            ..lookup.clone()
        }),
        Ok(Filing::Conflict)
    );
    assert_eq!(
        review(dj::ConsultaPresentacionReturn {
            md5: "b".repeat(32),
            ..lookup.clone()
        }),
        Ok(Filing::Conflict)
    );
    assert!(
        review(dj::ConsultaPresentacionReturn {
            fecha_hora_presentacion: Some("2026-02-29 12:00:00".into()),
            ..lookup.clone()
        })
        .is_err()
    );
    let reply = dj::ConsultaResponse {
        return_value: Some(dj::ConsultaPresentacionReturn {
            fecha_hora_presentacion: Some("2026-02-28 12:00:00".into()),
            ..lookup
        }),
    };
    assert!(matches!(
        filing(&original, Some(&original), &query, None, &reply),
        Ok(Filing::Recorded {
            submitted: Some(_),
            ..
        })
    ));
    assert!(filing(&original, Some(&rotated), &query, None, &reply).is_err());
    assert!(filing(&original, None, &query, None, &reply).is_err());
}

#[test]
fn a_batch_has_independent_results_and_cannot_be_resolved_after_revocation() {
    let original = grant(Contract::PerceptionV2("fixture-1".into()));
    let request = iva::ConsultarConstanciaPorLoteV2 {
        datos_transaccion_array: iva::DatosTransaccionArrayType {
            datos_transaccion: [A, B]
                .into_iter()
                .map(|id| iva::DatosTransaccionType {
                    cuit_contribuyente: id,
                    tipo_bienes_involucrados: 1,
                })
                .collect(),
        },
    };
    let valid = iva::ConstanciaType {
        id_contribuyente: B,
        fecha_consulta: "01-02-2026".into(),
        descripcion_contribuyente: Some("fixture".into()),
        vigencia: Some("28-02-2026".into()),
        codigo_leyenda: Some(2),
        descripcion_leyenda: Some("fixture".into()),
        codigo_seguridad: Some("fixture".into()),
        codigo_error: None,
        descripcion_error: None,
    };
    let rejected = iva::ConstanciaType {
        id_contribuyente: A,
        fecha_consulta: "2026-02-01".into(),
        descripcion_contribuyente: None,
        vigencia: None,
        codigo_leyenda: None,
        descripcion_leyenda: None,
        codigo_seguridad: None,
        codigo_error: Some(4003),
        descripcion_error: Some("fixture".into()),
    };
    let mut reply = iva::ConsultarConstanciaPorLoteV2Response {
        return_value: iva::ConstanciaArrayType {
            constancia: vec![valid.clone(), rejected],
        },
    };
    let today = date!(2026 - 02 - 28);
    let check = |rows: &iva::ConsultarConstanciaPorLoteV2Response| {
        perceptions(&original, Some(&original), &request, rows, today)
    };
    assert_eq!(
        check(&reply).unwrap(),
        [
            Perception::Rejected(4003),
            Perception::Valid {
                legend: 2,
                through: today
            }
        ]
    );
    for current in [
        None,
        Some(grant(Contract::PerceptionV2("new".into()))),
        Some(grant(Contract::Declaration("fixture-1".into()))),
    ] {
        assert!(perceptions(&original, current.as_ref(), &request, &reply, today).is_err());
    }
    reply.return_value.constancia[1].codigo_error = Some(509);
    assert_eq!(check(&reply).unwrap()[0], Perception::Review);
    reply.return_value.constancia.pop();
    assert_eq!(
        perceptions(
            &original,
            Some(&original),
            &request,
            &reply,
            date!(2026 - 03 - 01)
        )
        .unwrap(),
        [Perception::Pending, Perception::Stale]
    );
    reply.return_value.constancia.push(valid);
    assert!(check(&reply).is_err());
    reply.return_value.constancia.clear();
    let mut invalid = request;
    let subject = invalid.datos_transaccion_array.datos_transaccion[0].clone();
    for size in [0, 2, 101] {
        invalid.datos_transaccion_array.datos_transaccion = vec![subject.clone(); size];
        assert!(perceptions(&original, Some(&original), &invalid, &reply, today).is_err());
    }
}
