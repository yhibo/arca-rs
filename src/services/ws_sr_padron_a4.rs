//! Typed ws_sr_padron_a4 requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "ws_sr_padron_a4",
    namespace: "http://a4.soap.ws.server.puc.sr/",
    sandbox: "https://awshomo.afip.gov.ar/sr-padron/webservices/personaServiceA4",
    production: "https://aws.afip.gov.ar/sr-padron/webservices/personaServiceA4",
    ticket: "ws_sr_padron_a4",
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
    actividad: Vec<crate::Nillable<Actividad>> => "actividad",
    apellido: Option<String> => "apellido",
    cantidad_socios_empresa_mono: Option<i32> => "cantidadSociosEmpresaMono",
    categoria: Vec<crate::Nillable<Categoria>> => "categoria",
    clave_inactiva_asociada: Vec<crate::Nillable<i64>> => "claveInactivaAsociada",
    dependencia: Option<Dependencia> => "dependencia",
    domicilio: Vec<crate::Nillable<Domicilio>> => "domicilio",
    email: Vec<crate::Nillable<Email>> => "email",
    estado_clave: Option<String> => "estadoClave",
    fecha_contrato_social: Option<String> => "fechaContratoSocial",
    fecha_fallecimiento: Option<String> => "fechaFallecimiento",
    fecha_inscripcion: Option<String> => "fechaInscripcion",
    fecha_jubilado: Option<String> => "fechaJubilado",
    fecha_nacimiento: Option<String> => "fechaNacimiento",
    fecha_vencimiento_migracion: Option<String> => "fechaVencimientoMigracion",
    forma_juridica: Option<String> => "formaJuridica",
    id_persona: Option<i64> => "idPersona",
    impuesto: Vec<crate::Nillable<Impuesto>> => "impuesto",
    ley_jubilacion: Option<i32> => "leyJubilacion",
    localidad_inscripcion: Option<String> => "localidadInscripcion",
    mes_cierre: Option<i32> => "mesCierre",
    nombre: Option<String> => "nombre",
    numero_documento: Option<String> => "numeroDocumento",
    numero_inscripcion: Option<String> => "numeroInscripcion",
    organismo_inscripcion: Option<String> => "organismoInscripcion",
    organismo_originante: Option<String> => "organismoOriginante",
    porcentaje_capital_nacional: Option<crate::Decimal> => "porcentajeCapitalNacional",
    provincia_inscripcion: Option<String> => "provinciaInscripcion",
    razon_social: Option<String> => "razonSocial",
    regimen: Vec<crate::Nillable<Regimen>> => "regimen",
    relacion: Vec<crate::Nillable<Relacion>> => "relacion",
    sexo: Option<String> => "sexo",
    telefono: Vec<crate::Nillable<Telefono>> => "telefono",
    tipo_clave: Option<String> => "tipoClave",
    tipo_documento: Option<String> => "tipoDocumento",
    tipo_organismo_originante: Option<String> => "tipoOrganismoOriginante",
    tipo_persona: Option<String> => "tipoPersona",
    tipo_residencia: Option<String> => "tipoResidencia",
} []);

record!(Actividad "actividad" [] {
    descripcion_actividad: Option<String> => "descripcionActividad",
    id_actividad: Option<i64> => "idActividad",
    nomenclador: Option<i32> => "nomenclador",
    orden: Option<i32> => "orden",
    periodo: Option<i32> => "periodo",
} []);

record!(Categoria "categoria" [] {
    descripcion_categoria: Option<String> => "descripcionCategoria",
    estado: Option<String> => "estado",
    id_categoria: Option<i32> => "idCategoria",
    id_impuesto: Option<i32> => "idImpuesto",
    periodo: Option<i32> => "periodo",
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
    orden: Option<i32> => "orden",
    tipo_dato_adicional: Option<String> => "tipoDatoAdicional",
    tipo_domicilio: Option<String> => "tipoDomicilio",
} []);

record!(Email "email" [] {
    direccion: Option<String> => "direccion",
    estado: Option<String> => "estado",
    tipo_email: Option<String> => "tipoEmail",
} []);

record!(Impuesto "impuesto" [] {
    descripcion_impuesto: Option<String> => "descripcionImpuesto",
    dia_periodo: Option<i32> => "diaPeriodo",
    estado: Option<String> => "estado",
    ff_inscripcion: Option<String> => "ffInscripcion",
    id_impuesto: Option<i32> => "idImpuesto",
    periodo: Option<i32> => "periodo",
} []);

record!(Regimen "regimen" [] {
    descripcion_regimen: Option<String> => "descripcionRegimen",
    dia_periodo: Option<i32> => "diaPeriodo",
    estado: Option<String> => "estado",
    id_impuesto: Option<i32> => "idImpuesto",
    id_regimen: Option<i32> => "idRegimen",
    periodo: Option<i32> => "periodo",
    tipo_regimen: Option<String> => "tipoRegimen",
} []);

record!(Relacion "relacion" [] {
    ff_relacion: Option<String> => "ffRelacion",
    ff_vencimiento: Option<String> => "ffVencimiento",
    id_persona: Option<i64> => "idPersona",
    id_persona_asociada: Option<i64> => "idPersonaAsociada",
    subtipo_relacion: Option<String> => "subtipoRelacion",
    tipo_relacion: Option<String> => "tipoRelacion",
} []);

record!(Telefono "telefono" [] {
    numero: Option<i64> => "numero",
    tipo_linea: Option<String> => "tipoLinea",
    tipo_telefono: Option<String> => "tipoTelefono",
} []);

operation!(Dummy => DummyResponse, "dummy", "m:dummy", "dummyResponse", "", false, false);
operation!(GetPersona => GetPersonaResponse, "getPersona", "m:getPersona", "getPersonaResponse", "", true, false);
