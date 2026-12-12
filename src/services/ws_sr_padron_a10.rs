//! Typed ws_sr_padron_a10 requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "ws_sr_padron_a10",
    namespace: "http://a10.soap.ws.server.puc.sr/",
    sandbox: "https://awshomo.afip.gov.ar/sr-padron/webservices/personaServiceA10",
    production: "https://aws.afip.gov.ar/sr-padron/webservices/personaServiceA10",
    ticket: "ws_sr_padron_a10",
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
    metadata: Option<Metadata> => "metadata",
    persona: Option<Persona> => "persona",
} []);

record!(Metadata "metadata" [] {
    fecha_hora: Option<String> => "fechaHora",
    servidor: Option<String> => "servidor",
} []);

record!(Persona "persona" [] {
    apellido: Option<String> => "apellido",
    clave_inactiva_asociada: Vec<crate::Nillable<i64>> => "claveInactivaAsociada",
    dependencia: Option<Dependencia> => "dependencia",
    descripcion_actividad_principal: Option<String> => "descripcionActividadPrincipal",
    domicilio: Vec<crate::Nillable<Domicilio>> => "domicilio",
    estado_clave: Option<String> => "estadoClave",
    id_actividad_principal: Option<i64> => "idActividadPrincipal",
    id_persona: Option<i64> => "idPersona",
    nombre: Option<String> => "nombre",
    numero_documento: Option<String> => "numeroDocumento",
    razon_social: Option<String> => "razonSocial",
    tipo_clave: Option<String> => "tipoClave",
    tipo_documento: Option<String> => "tipoDocumento",
    tipo_persona: Option<String> => "tipoPersona",
} []);

record!(Dependencia "dependencia" [] {
    descripcion_dependencia: Option<String> => "descripcionDependencia",
    id_dependencia: Option<i32> => "idDependencia",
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

operation!(GetPersona => GetPersonaResponse, "getPersona", "m:getPersona", "getPersonaResponse", "", true, false);
operation!(Dummy => DummyResponse, "dummy", "m:dummy", "dummyResponse", "", false, false);
