//! Typed ws_sr_padron_a13 requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "ws_sr_padron_a13",
    namespace: "http://a13.soap.ws.server.puc.sr/",
    sandbox: "https://awshomo.afip.gov.ar/sr-padron/webservices/personaServiceA13",
    production: "https://aws.afip.gov.ar/sr-padron/webservices/personaServiceA13",
    ticket: "ws_sr_padron_a13",
    extra_namespaces: "",
    soap12: false,
};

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

record!(GetIdPersonaListByDocumento "getIdPersonaListByDocumento" ["token" => "token", "sign" => "sign", "cuitRepresentada" => "cuit"] {
    documento: String => "documento",
} []);

record!(GetIdPersonaListByDocumentoResponse "getIdPersonaListByDocumentoResponse" [] {
    id_persona_list_return: Option<IdPersonaListReturn> => "idPersonaListReturn",
} []);

record!(IdPersonaListReturn "idPersonaListReturn" [] {
    id_persona: Vec<crate::Nillable<i64>> => "idPersona",
    metadata: Option<Metadata> => "metadata",
} []);

record!(Metadata "metadata" [] {
    fecha_hora: Option<String> => "fechaHora",
    servidor: Option<String> => "servidor",
} []);

record!(GetPersona "getPersona" ["token" => "token", "sign" => "sign", "cuitRepresentada" => "cuit"] {
    id_persona: i64 => "idPersona",
} []);

record!(GetPersonaResponse "getPersonaResponse" [] {
    persona_return: Option<PersonaReturn> => "personaReturn",
} []);

record!(PersonaReturn "personaReturn" [] {
    metadata: Option<Metadata> => "metadata",
    persona: Option<Persona> => "persona",
} []);

record!(Persona "persona" [] {
    apellido: Option<String> => "apellido",
    clave_inactiva_asociada: Vec<crate::Nillable<i64>> => "claveInactivaAsociada",
    descripcion_actividad_principal: Option<String> => "descripcionActividadPrincipal",
    domicilio: Vec<crate::Nillable<Domicilio>> => "domicilio",
    estado_clave: Option<String> => "estadoClave",
    fecha_contrato_social: Option<String> => "fechaContratoSocial",
    fecha_fallecimiento: Option<String> => "fechaFallecimiento",
    fecha_nacimiento: Option<String> => "fechaNacimiento",
    forma_juridica: Option<String> => "formaJuridica",
    id_actividad_principal: Option<i64> => "idActividadPrincipal",
    id_persona: Option<i64> => "idPersona",
    mes_cierre: Option<i32> => "mesCierre",
    nombre: Option<String> => "nombre",
    numero_documento: Option<String> => "numeroDocumento",
    periodo_actividad_principal: Option<i32> => "periodoActividadPrincipal",
    razon_social: Option<String> => "razonSocial",
    tipo_clave: Option<String> => "tipoClave",
    tipo_documento: Option<String> => "tipoDocumento",
    tipo_persona: Option<String> => "tipoPersona",
} []);

record!(Domicilio "domicilio" [] {
    calle: Option<String> => "calle",
    codigo_postal: Option<String> => "codigoPostal",
    dato_adicional: Option<String> => "datoAdicional",
    descripcion_provincia: Option<String> => "descripcionProvincia",
    direccion: Option<String> => "direccion",
    estado_domicilio: Option<String> => "estadoDomicilio",
    id_provincia: Option<i32> => "idProvincia",
    localidad: Option<String> => "localidad",
    manzana: Option<String> => "manzana",
    numero: Option<i32> => "numero",
    oficina_dpto_local: Option<String> => "oficinaDptoLocal",
    piso: Option<String> => "piso",
    sector: Option<String> => "sector",
    tipo_dato_adicional: Option<String> => "tipoDatoAdicional",
    tipo_domicilio: Option<String> => "tipoDomicilio",
    torre: Option<String> => "torre",
} []);

record!(GetPersonaV2 "getPersonaV2" ["token" => "token", "sign" => "sign", "cuitRepresentada" => "cuit"] {
    id_persona: i64 => "idPersona",
} []);

record!(GetPersonaV2Response "getPersonaV2Response" [] {
    persona_return: Option<PersonaReturn> => "personaReturn",
} []);

operation!(Dummy => DummyResponse, "dummy", "m:dummy", "dummyResponse", "", false, false);
operation!(GetIdPersonaListByDocumento => GetIdPersonaListByDocumentoResponse, "getIdPersonaListByDocumento", "m:getIdPersonaListByDocumento", "getIdPersonaListByDocumentoResponse", "", true, false);
operation!(GetPersona => GetPersonaResponse, "getPersona", "m:getPersona", "getPersonaResponse", "", true, false);
operation!(GetPersonaV2 => GetPersonaV2Response, "getPersonaV2", "m:getPersonaV2", "getPersonaV2Response", "", true, false);
