//! Typed ws_sr_constancia_inscripcion requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "ws_sr_constancia_inscripcion",
    namespace: "http://a5.soap.ws.server.puc.sr/",
    sandbox: "https://awshomo.afip.gov.ar/sr-padron/webservices/personaServiceA5",
    production: "https://aws.arca.gob.ar/sr-padron/webservices/personaServiceA5",
    ticket: "ws_sr_constancia_inscripcion",
    extra_namespaces: "",
    soap12: false,
};

record!(GetPersona "getPersona" ["token" => "token", "sign" => "sign", "cuitRepresentada" => "cuit"] {
    id_persona: i64 => "idPersona",
} []);

record!(GetPersonaResponse "getPersonaResponse" [] {
    persona_return: Option<PersonaReturn> => "personaReturn",
} []);

record!(PersonaReturn "personaReturn" [] {
    datos_generales: Option<DatosGenerales> => "datosGenerales",
    datos_monotributo: Option<DatosMonotributo> => "datosMonotributo",
    datos_regimen_general: Option<DatosRegimenGeneral> => "datosRegimenGeneral",
    error_constancia: Option<ErrorConstancia> => "errorConstancia",
    error_monotributo: Option<ErrorMonotributo> => "errorMonotributo",
    error_regimen_general: Option<ErrorRegimenGeneral> => "errorRegimenGeneral",
    metadata: Option<Metadata> => "metadata",
} []);

record!(DatosGenerales "datosGenerales" [] {
    apellido: Option<String> => "apellido",
    caracterizacion: Vec<crate::Nillable<Caracterizacion>> => "caracterizacion",
    dependencia: Option<Dependencia> => "dependencia",
    domicilio_fiscal: Option<Domicilio> => "domicilioFiscal",
    es_sucesion: Option<String> => "esSucesion",
    estado_clave: Option<String> => "estadoClave",
    fecha_contrato_social: Option<String> => "fechaContratoSocial",
    fecha_fallecimiento: Option<String> => "fechaFallecimiento",
    id_persona: Option<i64> => "idPersona",
    mes_cierre: Option<i32> => "mesCierre",
    nombre: Option<String> => "nombre",
    razon_social: Option<String> => "razonSocial",
    tipo_clave: Option<String> => "tipoClave",
    tipo_persona: Option<String> => "tipoPersona",
} []);

record!(Caracterizacion "caracterizacion" [] {
    descripcion_caracterizacion: Option<String> => "descripcionCaracterizacion",
    fecha_solicitud: Option<i32> => "fechaSolicitud",
    id_caracterizacion: Option<i32> => "idCaracterizacion",
    periodo: Option<i32> => "periodo",
} []);

record!(Dependencia "dependencia" [] {
    cod_postal: Option<String> => "codPostal",
    descripcion_dependencia: Option<String> => "descripcionDependencia",
    descripcion_provincia: Option<String> => "descripcionProvincia",
    direccion: Option<String> => "direccion",
    id_dependencia: Option<i32> => "idDependencia",
    id_provincia: Option<i32> => "idProvincia",
    localidad: Option<String> => "localidad",
} []);

record!(Domicilio "domicilio" [] {
    cod_postal: Option<String> => "codPostal",
    dato_adicional: Option<String> => "datoAdicional",
    descripcion_provincia: Option<String> => "descripcionProvincia",
    direccion: Option<String> => "direccion",
    id_provincia: Option<i32> => "idProvincia",
    localidad: Option<String> => "localidad",
    tipo_dato_adicional: Option<String> => "tipoDatoAdicional",
    tipo_domicilio: Option<String> => "tipoDomicilio",
} []);

record!(DatosMonotributo "datosMonotributo" [] {
    actividad: Vec<crate::Nillable<Actividad>> => "actividad",
    actividad_jurisdiccional: Vec<crate::Nillable<ActividadJurisdiccional>> => "actividadJurisdiccional",
    actividad_monotributista: Option<Actividad> => "actividadMonotributista",
    categoria_monotributo: Option<Categoria> => "categoriaMonotributo",
    componente_de_sociedad: Vec<crate::Nillable<Relacion>> => "componenteDeSociedad",
    impuesto: Vec<crate::Nillable<Impuesto>> => "impuesto",
    jurisdiccion: Vec<crate::Nillable<Jurisdiccion>> => "jurisdiccion",
} []);

record!(Actividad "actividad" [] {
    descripcion_actividad: Option<String> => "descripcionActividad",
    id_actividad: Option<i64> => "idActividad",
    nomenclador: Option<i32> => "nomenclador",
    orden: Option<i32> => "orden",
    periodo: Option<i32> => "periodo",
} []);

record!(ActividadJurisdiccional "actividadJurisdiccional" [] {
    descripcion_actividad: Option<String> => "descripcionActividad",
    id_actividad_jurisdiccional: Option<i64> => "idActividadJurisdiccional",
    nomenclador: Option<i32> => "nomenclador",
    orden: Option<i32> => "orden",
    periodo: Option<i32> => "periodo",
} []);

record!(Categoria "categoria" [] {
    descripcion_categoria: Option<String> => "descripcionCategoria",
    id_categoria: Option<i32> => "idCategoria",
    id_impuesto: Option<i32> => "idImpuesto",
    periodo: Option<i32> => "periodo",
} []);

record!(Relacion "relacion" [] {
    apellido_persona_asociada: Option<String> => "apellidoPersonaAsociada",
    ff_relacion: Option<String> => "ffRelacion",
    ff_vencimiento: Option<String> => "ffVencimiento",
    id_persona_asociada: Option<i64> => "idPersonaAsociada",
    nombre_persona_asociada: Option<String> => "nombrePersonaAsociada",
    razon_social_persona_asociada: Option<String> => "razonSocialPersonaAsociada",
    tipo_componente: Option<String> => "tipoComponente",
} []);

record!(Impuesto "impuesto" [] {
    descripcion_impuesto: Option<String> => "descripcionImpuesto",
    estado_impuesto: Option<String> => "estadoImpuesto",
    id_impuesto: Option<i32> => "idImpuesto",
    motivo: Option<String> => "motivo",
    periodo: Option<i32> => "periodo",
} []);

record!(Jurisdiccion "jurisdiccion" [] {
    descripcion_jurisdiccion: Option<String> => "descripcionJurisdiccion",
    id_jurisdiccion: Option<i32> => "idJurisdiccion",
    periodo_desde: Option<i64> => "periodoDesde",
} []);

record!(DatosRegimenGeneral "datosRegimenGeneral" [] {
    actividad: Vec<crate::Nillable<Actividad>> => "actividad",
    actividad_jurisdiccional: Vec<crate::Nillable<ActividadJurisdiccional>> => "actividadJurisdiccional",
    categoria_autonomo: Option<Categoria> => "categoriaAutonomo",
    impuesto: Vec<crate::Nillable<Impuesto>> => "impuesto",
    jurisdiccion: Vec<crate::Nillable<Jurisdiccion>> => "jurisdiccion",
    regimen: Vec<crate::Nillable<Regimen>> => "regimen",
} []);

record!(Regimen "regimen" [] {
    descripcion_regimen: Option<String> => "descripcionRegimen",
    id_impuesto: Option<i32> => "idImpuesto",
    id_regimen: Option<i32> => "idRegimen",
    periodo: Option<i32> => "periodo",
    tipo_regimen: Option<String> => "tipoRegimen",
} []);

record!(ErrorConstancia "errorConstancia" [] {
    apellido: Option<String> => "apellido",
    error: Vec<crate::Nillable<String>> => "error",
    id_persona: Option<i64> => "idPersona",
    nombre: Option<String> => "nombre",
} []);

record!(ErrorMonotributo "errorMonotributo" [] {
    error: Vec<crate::Nillable<String>> => "error",
    mensaje: Option<String> => "mensaje",
} []);

record!(ErrorRegimenGeneral "errorRegimenGeneral" [] {
    error: Vec<crate::Nillable<String>> => "error",
    mensaje: Option<String> => "mensaje",
} []);

record!(Metadata "metadata" [] {
    fecha_hora: Option<String> => "fechaHora",
    servidor: Option<String> => "servidor",
} []);

record!(GetPersonaList "getPersonaList" ["token" => "token", "sign" => "sign", "cuitRepresentada" => "cuit"] {
    id_persona: Vec<i64> => "idPersona",
} [] validate_cardinality {
    occurs(id_persona, 1..);
});

record!(GetPersonaListResponse "getPersonaListResponse" [] {
    persona_list_return: Option<PersonaListReturn> => "personaListReturn",
} []);

record!(PersonaListReturn "personaListReturn" [] {
    metadata: Option<Metadata> => "metadata",
    persona: Vec<crate::Nillable<Persona>> => "persona",
} []);

record!(Persona "persona" [] {
    datos_generales: Option<DatosGenerales> => "datosGenerales",
    datos_monotributo: Option<DatosMonotributo> => "datosMonotributo",
    datos_regimen_general: Option<DatosRegimenGeneral> => "datosRegimenGeneral",
    error_constancia: Option<ErrorConstancia> => "errorConstancia",
    error_monotributo: Option<ErrorMonotributo> => "errorMonotributo",
    error_regimen_general: Option<ErrorRegimenGeneral> => "errorRegimenGeneral",
} []);

record!(GetPersonaV2 "getPersona_v2" ["token" => "token", "sign" => "sign", "cuitRepresentada" => "cuit"] {
    id_persona: i64 => "idPersona",
} []);

record!(GetPersonaV2Response "getPersona_v2Response" [] {
    persona_return: Option<PersonaReturn> => "personaReturn",
} []);

record!(Dummy "dummy" [] {

} []);

record!(DummyResponse "dummyResponse" [] {
    return_value: Option<DummyReturn> => "return",
} []);

record!(DummyReturn "dummyReturn" [] {
    appserver: Option<String> => "appserver",
    authserver: Option<String> => "authserver",
    dbserver: Option<String> => "dbserver",
} []);

record!(GetPersonaV3 "getPersona_v3" ["token" => "token", "sign" => "sign", "cuitRepresentada" => "cuit"] {
    id_persona: i64 => "idPersona",
} []);

record!(GetPersonaV3Response "getPersona_v3Response" [] {
    persona_return: Option<PersonaReturn> => "personaReturn",
} []);

record!(GetPersonaListV3 "getPersonaList_v3" ["token" => "token", "sign" => "sign", "cuitRepresentada" => "cuit"] {
    id_persona: Vec<i64> => "idPersona",
} [] validate_cardinality {
    occurs(id_persona, 1..);
});

record!(GetPersonaListV3Response "getPersonaList_v3Response" [] {
    persona_list_return: Option<PersonaListReturn> => "personaListReturn",
} []);

record!(GetPersonaListV2 "getPersonaList_v2" ["token" => "token", "sign" => "sign", "cuitRepresentada" => "cuit"] {
    id_persona: Vec<i64> => "idPersona",
} [] validate_cardinality {
    occurs(id_persona, 1..);
});

record!(GetPersonaListV2Response "getPersonaList_v2Response" [] {
    persona_list_return: Option<PersonaListReturn> => "personaListReturn",
} []);

operation!(GetPersona => GetPersonaResponse, "getPersona", "m:getPersona", "getPersonaResponse", "", true, false);
operation!(GetPersonaList => GetPersonaListResponse, "getPersonaList", "m:getPersonaList", "getPersonaListResponse", "", true, false);
operation!(GetPersonaV2 => GetPersonaV2Response, "getPersona_v2", "m:getPersona_v2", "getPersona_v2Response", "", true, false);
operation!(Dummy => DummyResponse, "dummy", "m:dummy", "dummyResponse", "", false, false);
operation!(GetPersonaV3 => GetPersonaV3Response, "getPersona_v3", "m:getPersona_v3", "getPersona_v3Response", "", true, false);
operation!(GetPersonaListV3 => GetPersonaListV3Response, "getPersonaList_v3", "m:getPersonaList_v3", "getPersonaList_v3Response", "", true, false);
operation!(GetPersonaListV2 => GetPersonaListV2Response, "getPersonaList_v2", "m:getPersonaList_v2", "getPersonaList_v2Response", "", true, false);
