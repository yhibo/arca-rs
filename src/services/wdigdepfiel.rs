//! Typed wdigdepfiel requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wdigdepfiel",
    namespace: "ar.gov.afip.dia.serviciosWeb.wDigDepFiel",
    sandbox: "https://testdia.afip.gov.ar/Dia/Ws/wDigDepFiel/wDigDepFiel.asmx",
    production: "https://servicios1.afip.gov.ar/Dia/Ws/wDigDepFiel/wDigDepFiel.asmx",
    ticket: "wDigDepFiel",
    extra_namespaces: "",
    soap12: false,
};

record!(AvisoRecepAcept "AvisoRecepAcept" [] {
    autentica: Autenticacion => "m:autentica",
    nro_legajo: Option<String> => "m:nroLegajo",
    cuit_declarante: Option<String> => "m:cuitDeclarante",
    cuit_psad: Option<String> => "m:cuitPSAD",
    cuit_ie: Option<String> => "m:cuitIE",
    codigo: Option<String> => "m:codigo",
    fecha_hora_acept: String => "m:fechaHoraAcept",
    ticket: Option<String> => "m:ticket",
    sigea: Option<String> => "m:sigea",
    nro_guia: Option<String> => "m:nroGuia",
    fecha_generacion: String => "m:fechaGeneracion",
    ind_lugar_fisico: Option<String> => "m:indLugarFisico",
    id_envio: Option<String> => "m:idEnvio",
    fecha_despacho: String => "m:fechaDespacho",
    cant_fojas: i32 => "m:cantFojas",
    nro_referencia: Option<String> => "m:nroReferencia",
    hashing: Option<String> => "m:hashing",
} []);

record!(Autenticacion "Autenticacion" ["m:Cuit" => "cuit"] {
    tipo_agente: Option<String> => "m:TipoAgente",
    rol: Option<String> => "m:Rol",
} ["m:Token" => "token", "m:Sign" => "sign"]);

record!(AvisoRecepAceptResponse "AvisoRecepAceptResponse" [] {
    aviso_recep_acept_result: Recibo => "m:AvisoRecepAceptResult",
} []);

record!(Recibo "Recibo" [] {
    cod_error: i32 => "m:codError",
    desc_error: Option<String> => "m:descError",
} []);

record!(AvisoDigit "AvisoDigit" [] {
    autentica: Autenticacion => "m:autentica",
    nro_legajo: Option<String> => "m:nroLegajo",
    cuit_declarante: Option<String> => "m:cuitDeclarante",
    cuit_psad: Option<String> => "m:cuitPSAD",
    cuit_ie: Option<String> => "m:cuitIE",
    cuit_ata: Option<String> => "m:cuitATA",
    codigo: Option<String> => "m:codigo",
    url: Option<String> => "m:url",
    familias: Option<ArrayOfFamilia> => "m:familias",
    ticket: Option<String> => "m:ticket",
    hashing: Option<String> => "m:hashing",
    cantidad_total: i32 => "m:cantidadTotal",
    sigea: Option<String> => "m:sigea",
    nro_referencia: Option<String> => "m:nroReferencia",
} []);

record!(ArrayOfFamilia "ArrayOfFamilia" [] {
    familia: Vec<Familia> => "m:Familia",
} []);

record!(Familia "Familia" [] {
    codigo: Option<String> => "m:codigo",
    cantidad: i32 => "m:cantidad",
} []);

record!(AvisoDigitResponse "AvisoDigitResponse" [] {
    aviso_digit_result: Recibo => "m:AvisoDigitResult",
} []);

record!(Dummy "Dummy" [] {

} []);

record!(DummyResponse "DummyResponse" [] {
    dummy_result: Option<WsDummyResponse> => "m:DummyResult",
} []);

record!(WsDummyResponse "WsDummyResponse" [] {
    appserver: Option<String> => "m:appserver",
    dbserver: Option<String> => "m:dbserver",
    authserver: Option<String> => "m:authserver",
} []);

operation!(AvisoRecepAcept => AvisoRecepAceptResponse, "AvisoRecepAcept", "m:AvisoRecepAcept", "AvisoRecepAceptResponse", "ar.gov.afip.dia.serviciosWeb.wDigDepFiel/AvisoRecepAcept", true, true);
operation!(AvisoDigit => AvisoDigitResponse, "AvisoDigit", "m:AvisoDigit", "AvisoDigitResponse", "ar.gov.afip.dia.serviciosWeb.wDigDepFiel/AvisoDigit", true, true);
operation!(Dummy => DummyResponse, "Dummy", "m:Dummy", "DummyResponse", "ar.gov.afip.dia.serviciosWeb.wDigDepFiel/Dummy", false, false);
