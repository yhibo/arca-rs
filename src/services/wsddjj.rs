//! Typed wsddjj requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wsddjj",
    namespace: "http://domain.presentacion.seti.osiris.afip.gov/",
    sandbox: "https://awshomo.afip.gov.ar/setiws/webservices/uploadPresentacionService",
    production: "",
    ticket: "",
    extra_namespaces: "",
    soap12: false,
};

record!(Upload "upload" ["token" => "token", "sign" => "sign", "representadoCuit" => "cuit"] {
    presentacion: PresentacionFileB2B => "presentacion",
} []);

record!(PresentacionFileB2B "presentacionFileB2B" [] {
    presentacion_data_handler: String => "presentacionDataHandler",
    file_name: String => "fileName",
} []);

record!(UploadResponse "uploadResponse" [] {
    return_value: i64 => "return",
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

record!(Consulta "consulta" ["token" => "token", "sign" => "sign", "representadoCuit" => "cuit"] {
    file_name: String => "fileName",
    formulario: i32 => "formulario",
    contribuyente_cuit: i64 => "contribuyenteCuit",
    md5: String => "md5",
} []);

record!(ConsultaResponse "consultaResponse" [] {
    return_value: Option<ConsultaPresentacionReturn> => "return",
} []);

record!(ConsultaPresentacionReturn "consultaPresentacionReturn" [] {
    contribuyente_cuit: i64 => "contribuyenteCuit",
    fecha_hora_presentacion: Option<String> => "fechaHoraPresentacion",
    file_name: String => "fileName",
    formulario: i32 => "formulario",
    md5: String => "md5",
    numero_transaccion: Option<i64> => "numeroTransaccion",
} []);

operation!(Upload => UploadResponse, "upload", "m:upload", "uploadResponse", "", true, true);
operation!(Dummy => DummyResponse, "dummy", "m:dummy", "dummyResponse", "", false, false);
operation!(Consulta => ConsultaResponse, "consulta", "m:consulta", "consultaResponse", "", true, false);
