//! Synthetic registry replies. No service, environment or certificate is required.
use arca_rs::{
    Cuit,
    Nillable::{self, Nil, Value},
    services::{
        ws_sr_constancia_inscripcion as ci, ws_sr_padron_a4 as a4, ws_sr_padron_a10 as a10,
        ws_sr_padron_a13 as a13, ws_sr_padron_a100 as a100,
    },
};
use arca_rs_registry::{
    Batch, Candidate, Candidates, Collection, Document, Error, Inference, KeyStatus, Lookup,
    MAX_BATCH_SIZE, Outcome, Source, Tax, UnknownReason,
};

const FIRST: i64 = 11_111_111_113;
const OTHER: i64 = 22_222_222_226;
const THIRD: i64 = 33_333_333_339;
const WHEN: &str = "2025-04-02T09:12:30-03:00";

fn id(number: i64) -> Cuit {
    number.to_string().parse().expect("synthetic checksum")
}

fn person(key: i64, status: &str) -> ci::Persona {
    ci::Persona {
        datos_generales: Some(ci::DatosGenerales {
            apellido: None,
            caracterizacion: vec![],
            dependencia: None,
            domicilio_fiscal: None,
            es_sucesion: None,
            estado_clave: Some(status.to_owned()),
            fecha_contrato_social: None,
            fecha_fallecimiento: None,
            id_persona: Some(key),
            mes_cierre: None,
            nombre: None,
            razon_social: None,
            tipo_clave: None,
            tipo_persona: None,
        }),
        datos_monotributo: None,
        datos_regimen_general: None,
        error_constancia: None,
        error_monotributo: None,
        error_regimen_general: None,
    }
}

fn rejected(key: i64, text: &str) -> ci::Persona {
    ci::Persona {
        datos_generales: None,
        datos_monotributo: None,
        datos_regimen_general: None,
        error_constancia: Some(ci::ErrorConstancia {
            apellido: None,
            nombre: None,
            id_persona: Some(key),
            error: vec![Value(text.into())],
        }),
        error_monotributo: None,
        error_regimen_general: None,
    }
}

fn single(row: ci::Persona) -> ci::GetPersonaV2Response {
    ci::GetPersonaV2Response {
        persona_return: Some(ci::PersonaReturn {
            datos_generales: row.datos_generales,
            datos_regimen_general: row.datos_regimen_general,
            datos_monotributo: row.datos_monotributo,
            error_constancia: row.error_constancia,
            error_regimen_general: row.error_regimen_general,
            error_monotributo: row.error_monotributo,
            metadata: Some(ci::Metadata {
                fecha_hora: Some(WHEN.into()),
                servidor: None,
            }),
        }),
    }
}

fn batch(persona: Vec<Nillable<ci::Persona>>) -> ci::GetPersonaListV2Response {
    ci::GetPersonaListV2Response {
        persona_list_return: Some(ci::PersonaListReturn {
            persona,
            metadata: Some(ci::Metadata {
                fecha_hora: Some(WHEN.into()),
                servidor: None,
            }),
        }),
    }
}

#[test]
fn batch_preserves_input_order_and_repeated_positions_without_matching_by_offset()
-> Result<(), Error> {
    let query = Batch::new(&[id(FIRST), id(OTHER), id(THIRD), id(FIRST)])?;
    assert_eq!(query.request().id_persona, [FIRST, OTHER, THIRD]);
    let unexpected = 44_444_444_441;
    let mut no_id = person(THIRD, "ACTIVO");
    no_id.datos_generales = None;
    let result = query.resolve(batch(vec![
        Nil,
        Value(rejected(OTHER, "No existe persona con ese Id")),
        Value(no_id),
        Value(person(unexpected, "ACTIVO")),
        Value(person(FIRST, "INACTIVO")),
    ]))?;
    let rows: Vec<_> = result.outcomes().collect();
    let [
        Outcome::Matched(first),
        Outcome::Matched(other),
        Outcome::Missing,
        Outcome::Matched(repeat),
    ] = rows.as_slice()
    else {
        panic!("expected two IDs, one missing and one repeated position")
    };
    assert!(std::ptr::eq(*first, *repeat));
    assert_eq!(first.source(), Source::RegistrationBatch);
    assert_eq!(first.status(), KeyStatus::Inactive);
    assert_eq!(other.status(), KeyStatus::NotFound);
    assert_eq!(result.timestamp(), Some(WHEN));
    assert_eq!(result.unmatched().nil, 1);
    assert_eq!(result.unmatched().unidentified, 1);
    assert_eq!(result.unmatched().unexpected, 1);
    Ok(())
}

#[test]
fn repeated_and_conflicting_reply_ids_are_ambiguous_in_any_order() -> Result<(), Error> {
    let request = Batch::new(&[id(FIRST), id(OTHER), id(THIRD)])?;
    let mut conflicting = person(OTHER, "ACTIVO");
    conflicting.error_constancia = rejected(THIRD, "denied").error_constancia;
    let mut rows = vec![
        Value(person(FIRST, "ACTIVO")),
        Value(person(FIRST, "ACTIVO")),
        Value(person(OTHER, "ACTIVO")),
        Value(conflicting),
        Value(person(THIRD, "ACTIVO")),
    ];
    for _ in 0..rows.len() {
        let result = request.resolve(batch(rows.clone()))?;
        assert!(
            result
                .outcomes()
                .all(|item| matches!(item, Outcome::Ambiguous))
        );
        assert_eq!(result.unmatched().conflicting, 1);
        rows.rotate_left(1);
    }
    Ok(())
}

#[test]
fn documented_batch_limit_applies_before_deduplication() -> Result<(), Error> {
    assert_eq!(MAX_BATCH_SIZE, 250);
    for bad in [Vec::new(), vec![id(FIRST); 251]] {
        assert!(matches!(Batch::new(&bad), Err(Error::BatchSize)));
    }
    let batch_query = Batch::new(&vec![id(FIRST); 250])?;
    assert_eq!(batch_query.request().id_persona.len(), 1);
    let result = batch_query.resolve(batch(vec![]))?;
    assert_eq!(result.outcomes().len(), 250);
    assert!(result.outcomes().all(|row| matches!(row, Outcome::Missing)));
    assert!(matches!(
        batch_query.resolve(ci::GetPersonaListV2Response {
            persona_list_return: None
        }),
        Err(Error::Missing)
    ));
    let leading = "00000000019".parse().expect("synthetic checksum");
    assert!(matches!(Lookup::new(&leading), Err(Error::Identifier)));
    assert!(matches!(
        Batch::new(&[id(FIRST), leading]),
        Err(Error::Identifier)
    ));
    Ok(())
}

#[test]
fn single_registration_correlates_rejections_and_never_guesses_missing_status() -> Result<(), Error>
{
    let query = Lookup::new(&id(FIRST))?;
    assert_eq!(query.registration_request().id_persona, FIRST);
    assert!(matches!(
        query.match_registration(single(rejected(OTHER, "error"))),
        Err(Error::Mismatch)
    ));
    let mut conflict = person(FIRST, "ACTIVO");
    conflict.error_constancia = rejected(OTHER, "test").error_constancia;
    assert!(matches!(
        query.match_registration(single(conflict)),
        Err(Error::Mismatch)
    ));
    let mut no_id = person(FIRST, "ACTIVO");
    no_id.datos_generales = None;
    assert!(matches!(
        query.match_registration(single(no_id)),
        Err(Error::Unidentified)
    ));
    let error = query.match_registration(single(rejected(FIRST, "unknown failure")))?;
    assert_eq!(error.status(), KeyStatus::Rejected);
    let record = query.match_registration(single(person(FIRST, "UNLISTED")))?;
    assert_eq!(record.status(), KeyStatus::Unknown);
    assert_eq!(record.source(), Source::Registration);
    assert_eq!(record.timestamp(), Some(WHEN));
    assert_eq!(
        record.vat(),
        Inference::Unknown(UnknownReason::Key(KeyStatus::Unknown))
    );
    Ok(())
}

fn document_reply(ids: Vec<Nillable<i64>>) -> a13::GetIdPersonaListByDocumentoResponse {
    a13::GetIdPersonaListByDocumentoResponse {
        id_persona_list_return: Some(a13::IdPersonaListReturn {
            id_persona: ids,
            metadata: Some(a13::Metadata {
                fecha_hora: Some(WHEN.into()),
                servidor: None,
            }),
        }),
    }
}

#[test]
fn documents_preserve_leading_zeros_and_every_candidate() -> Result<(), Error> {
    for value in ["", " 1", "1.2", "３", "-1"] {
        assert!(matches!(Document::new(value), Err(Error::Document)));
    }
    let query = Document::new("00123")?;
    assert_eq!(query.request().documento, "00123");
    let entries = Candidates::from_response(document_reply(vec![
        Value(FIRST),
        Nil,
        Value(OTHER),
        Value(-1),
        Value(FIRST),
    ]))?;
    assert_eq!(
        entries.entries(),
        [
            Candidate::Identifier(id(FIRST)),
            Candidate::Nil,
            Candidate::Identifier(id(OTHER)),
            Candidate::Invalid,
            Candidate::Identifier(id(FIRST))
        ]
    );
    assert_eq!(entries.timestamp(), Some(WHEN));
    for n in 0..=1 {
        let found = Candidates::from_response(document_reply(vec![Value(FIRST); n]))?;
        assert_eq!(found.entries().len(), n);
    }
    assert!(matches!(
        Candidates::from_response(a13::GetIdPersonaListByDocumentoResponse {
            id_persona_list_return: None
        }),
        Err(Error::Missing)
    ));
    Ok(())
}

#[test]
fn collection_requires_an_exact_name_and_preserves_nil_parameters() -> Result<(), Error> {
    let name = "SUPA.E_PROVINCIA";
    let query = Collection::new(name)?;
    assert_eq!(query.request().collection_name, name);
    let response = |name: &str| a100::GetParameterCollectionByNameResponse {
        parameter_collection_return: Some(a100::ParameterCollectionReturn {
            metadata: None,
            parameter_collection: Some(a100::ParameterCollection {
                name: Some(name.into()),
                parameter_list: vec![Nil],
            }),
        }),
    };
    assert!(matches!(Collection::new("   "), Err(Error::Collection)));
    assert!(matches!(
        query.resolve(response("different")),
        Err(Error::Mismatch)
    ));
    let table = query
        .resolve(response(name))?
        .parameter_collection
        .expect("verified collection");
    assert_eq!(table.parameter_list, [Nil]);
    Ok(())
}

#[test]
fn person_methods_keep_their_typed_request_and_reject_missing_data() -> Result<(), Error> {
    let query = Lookup::new(&id(FIRST))?;
    let a4::GetPersona { id_persona } = query.a4_request();
    assert_eq!(id_persona, FIRST);
    let a10::GetPersona { id_persona } = query.a10_request();
    assert_eq!(id_persona, FIRST);
    let a13::GetPersonaV2 { id_persona } = query.a13_request();
    assert_eq!(id_persona, FIRST);
    assert!(matches!(
        query.match_a4(a4::GetPersonaResponse {
            persona_return: None
        }),
        Err(Error::Missing)
    ));
    assert!(matches!(
        query.match_a13(a13::GetPersonaV2Response {
            persona_return: Some(a13::PersonaReturn {
                persona: None,
                metadata: None,
            })
        }),
        Err(Error::Missing)
    ));
    let response = |id_persona| a10::GetPersonaResponse {
        persona_return: Some(a10::PersonaReturn {
            metadata: Some(a10::Metadata {
                fecha_hora: Some(WHEN.into()),
                servidor: None,
            }),
            persona: Some(a10::Persona {
                apellido: None,
                clave_inactiva_asociada: vec![],
                dependencia: None,
                descripcion_actividad_principal: None,
                domicilio: vec![],
                estado_clave: Some("ACTIVO".into()),
                id_actividad_principal: None,
                id_persona,
                nombre: None,
                numero_documento: None,
                razon_social: None,
                tipo_clave: None,
                tipo_documento: None,
                tipo_persona: None,
            }),
        }),
    };
    assert!(matches!(
        query.match_a10(response(Some(OTHER))),
        Err(Error::Mismatch)
    ));
    assert!(matches!(
        query.match_a10(response(None)),
        Err(Error::Unidentified)
    ));
    let typed = query.match_a10(response(Some(FIRST)))?;
    assert_eq!(typed.source(), Source::A10);
    assert_eq!(typed.status(), KeyStatus::Active);
    assert_eq!(typed.timestamp(), Some(WHEN));
    Ok(())
}

#[test]
fn inactive_a4_and_a13_keys_keep_their_associated_ids_separate() -> Result<(), Error> {
    let query = Lookup::new(&id(FIRST))?;
    let a4_record = query.match_a4(a4::GetPersonaResponse {
        persona_return: Some(a4::PersonaReturn {
            metadata: None,
            persona: Some(a4::Persona {
                actividad: vec![],
                apellido: None,
                cantidad_socios_empresa_mono: None,
                categoria: vec![],
                clave_inactiva_asociada: vec![Value(OTHER)],
                dependencia: None,
                domicilio: vec![],
                email: vec![],
                estado_clave: Some("INACTIVO".to_owned()),
                fecha_contrato_social: None,
                fecha_fallecimiento: None,
                fecha_inscripcion: None,
                fecha_jubilado: None,
                fecha_nacimiento: None,
                fecha_vencimiento_migracion: None,
                forma_juridica: None,
                id_persona: Some(FIRST),
                impuesto: vec![],
                ley_jubilacion: None,
                localidad_inscripcion: None,
                mes_cierre: None,
                nombre: None,
                numero_documento: None,
                numero_inscripcion: None,
                organismo_inscripcion: None,
                organismo_originante: None,
                porcentaje_capital_nacional: None,
                provincia_inscripcion: None,
                razon_social: None,
                regimen: vec![],
                relacion: vec![],
                sexo: None,
                telefono: vec![],
                tipo_clave: None,
                tipo_documento: None,
                tipo_organismo_originante: None,
                tipo_persona: None,
                tipo_residencia: None,
            }),
        }),
    })?;
    assert_eq!(a4_record.source(), Source::A4);
    assert_eq!(a4_record.status(), KeyStatus::Inactive);
    assert_eq!(a4_record.data().clave_inactiva_asociada, [Value(OTHER)]);
    let a13_record = query.match_a13(a13::GetPersonaV2Response {
        persona_return: Some(a13::PersonaReturn {
            metadata: None,
            persona: Some(a13::Persona {
                apellido: None,
                clave_inactiva_asociada: vec![Value(OTHER)],
                descripcion_actividad_principal: None,
                domicilio: vec![],
                estado_clave: Some("INACTIVO".to_owned()),
                fecha_contrato_social: None,
                fecha_fallecimiento: None,
                fecha_nacimiento: None,
                forma_juridica: None,
                id_actividad_principal: None,
                id_persona: Some(FIRST),
                mes_cierre: None,
                nombre: None,
                numero_documento: None,
                periodo_actividad_principal: None,
                razon_social: None,
                tipo_clave: None,
                tipo_documento: None,
                tipo_persona: None,
            }),
        }),
    })?;
    assert_eq!(a13_record.source(), Source::A13);
    assert_eq!(a13_record.status(), KeyStatus::Inactive);
    assert_eq!(a13_record.data().clave_inactiva_asociada, [Value(OTHER)]);
    Ok(())
}

fn tax(code: i32) -> Nillable<ci::Impuesto> {
    Value(ci::Impuesto {
        descripcion_impuesto: None,
        estado_impuesto: Some("AC".into()),
        id_impuesto: Some(code),
        motivo: None,
        periodo: Some(202501),
    })
}

fn registered(
    general: Vec<Nillable<ci::Impuesto>>,
    simplified: Vec<Nillable<ci::Impuesto>>,
) -> ci::Persona {
    let mut row = person(FIRST, "ACTIVO");
    row.datos_regimen_general = Some(ci::DatosRegimenGeneral {
        actividad: vec![],
        actividad_jurisdiccional: vec![],
        categoria_autonomo: None,
        impuesto: general,
        jurisdiccion: vec![],
        regimen: vec![],
    });
    row.datos_monotributo = Some(ci::DatosMonotributo {
        actividad: vec![],
        actividad_jurisdiccional: vec![],
        actividad_monotributista: None,
        categoria_monotributo: None,
        componente_de_sociedad: vec![],
        impuesto: simplified,
        jurisdiccion: vec![],
    });
    row
}

#[test]
fn evidence_retains_operation_date_and_registry_codes() -> Result<(), Error> {
    for (code, expected) in [(20, Tax::Monotributo), (30, Tax::Vat), (32, Tax::VatExempt)] {
        let row = if code == 20 {
            registered(vec![tax(301)], vec![tax(code)])
        } else {
            registered(vec![tax(301), tax(code)], vec![])
        };
        let matched = Lookup::new(&id(FIRST))?.match_registration(single(row))?;
        let Inference::Inferred(evidence) = matched.vat() else {
            panic!("expected unambiguous evidence")
        };
        assert_eq!(evidence.tax, expected);
        assert_eq!(evidence.tax.code(), code);
        assert_eq!(evidence.period, Some(202501));
        assert_eq!(evidence.source, Source::Registration);
        assert_eq!(evidence.timestamp, WHEN);
    }
    Ok(())
}

#[test]
fn batch_evidence_requires_a_dated_reply_and_uses_its_own_source() -> Result<(), Error> {
    let query = Batch::new(&[id(FIRST)])?;
    let mut response = batch(vec![Value(registered(vec![tax(30)], vec![]))]);
    let result = query.resolve(response.clone())?;
    let Some(Outcome::Matched(row)) = result.outcomes().next() else {
        panic!("expected matching batch entry");
    };
    let Inference::Inferred(evidence) = row.vat() else {
        panic!("expected evidence from the batch");
    };
    assert_eq!(evidence.source, Source::RegistrationBatch);
    assert_eq!(evidence.timestamp, WHEN);
    response
        .persona_list_return
        .as_mut()
        .expect("batch result")
        .metadata = None;
    let result = query.resolve(response)?;
    let Some(Outcome::Matched(row)) = result.outcomes().next() else {
        panic!("the identifier still matches");
    };
    assert_eq!(row.vat(), Inference::Unknown(UnknownReason::Incomplete));
    Ok(())
}

#[test]
fn ambiguous_or_incomplete_evidence_never_defaults_to_a_tax_condition() -> Result<(), Error> {
    let mut uncertain = tax(30);
    if let Value(row) = &mut uncertain {
        row.estado_impuesto = None;
    }
    let mut failed = registered(vec![tax(30)], vec![]);
    failed.error_monotributo = Some(ci::ErrorMonotributo {
        error: vec![],
        mensaje: None,
    });
    let mut inactive = registered(vec![], vec![tax(20)]);
    inactive
        .datos_generales
        .as_mut()
        .expect("general data")
        .estado_clave = Some("INACTIVO".into());
    for (row, reason) in [
        (
            registered(vec![tax(30), tax(32)], vec![]),
            UnknownReason::Conflicting,
        ),
        (
            registered(vec![tax(30)], vec![tax(20)]),
            UnknownReason::Conflicting,
        ),
        (
            registered(vec![], vec![tax(32)]),
            UnknownReason::Conflicting,
        ),
        (
            registered(vec![Nil, tax(30)], vec![]),
            UnknownReason::Incomplete,
        ),
        (
            registered(vec![uncertain], vec![]),
            UnknownReason::Incomplete,
        ),
        (
            registered(vec![tax(301)], vec![]),
            UnknownReason::NoEvidence,
        ),
        (failed, UnknownReason::SectionError),
        (inactive, UnknownReason::Key(KeyStatus::Inactive)),
    ] {
        let entry = Lookup::new(&id(FIRST))?.match_registration(single(row))?;
        assert_eq!(entry.vat(), Inference::Unknown(reason));
    }
    Ok(())
}

#[test]
fn diagnostics_do_not_include_identifiers_or_private_reply_fields() -> Result<(), Error> {
    let query = Lookup::new(&id(FIRST))?;
    let entry = query.match_registration(single(registered(vec![tax(30)], vec![])))?;
    let document = Document::new("00123")?;
    let candidates = Candidates::from_response(document_reply(vec![Value(FIRST)]))?;
    let diagnostics = format!(
        "{query:?}{entry:?}{:?}{document:?}{candidates:?}",
        entry.vat()
    );
    for private in [FIRST.to_string().as_str(), WHEN, "00123", "202501"] {
        assert!(
            !diagnostics.contains(private),
            "private value in debug output"
        );
    }
    Ok(())
}
