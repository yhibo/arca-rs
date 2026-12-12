//! Typed wsicdb requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wsicdb",
    namespace: "http://serviciosjava.afip.gob.ar/wsicdb/",
    sandbox: "https://fwshomo.afip.gov.ar/wsicdb/IcdbService",
    production: "",
    ticket: "",
    extra_namespaces: "",
    soap12: false,
};

record!(Dummy "dummy" [] {

} []);

record!(DummyResponse "DummyResp" [] {
    respuesta: DummyRespuesta => "respuesta",
} []);

record!(DummyRespuesta "DummyRespuesta" [] {
    appserver: Option<String> => "appserver",
    authserver: Option<String> => "authserver",
    dbserver: Option<String> => "dbserver",
} []);

record!(ConsultarNovedadesPorFecha "ConsultarNovedadesPorFechaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarNovedadesPorFechaSolicitud => "solicitud",
} []);

record!(ConsultarNovedadesPorFechaSolicitud "ConsultarNovedadesPorFechaSolicitud" [] {
    fecha: String => "fecha",
} []);

record!(ConsultarNovedadesPorFechaResponse "ConsultarNovedadesPorFechaResp" [] {
    respuesta: ConsultarNovedadesPorFechaRespuesta => "respuesta",
} []);

record!(ConsultarNovedadesPorFechaRespuesta "ConsultarNovedadesPorFechaRespuesta" [] {
    registro: Vec<ConsultaSolicitudRespuesta> => "registro",
    errores: Option<Errores> => "errores",
} []);

record!(ConsultaSolicitudRespuesta "ConsultaSolicitudRespuesta" [] {
    cuit: Option<i64> => "cuit",
    cbu: Option<String> => "cbu",
    codigo_beneficio: Option<String> => "codigoBeneficio",
    codigo_estado: Option<String> => "codigoEstado",
    fecha_vigencia: Option<String> => "fechaVigencia",
    errores: Option<Errores> => "errores",
} []);

record!(Errores "Errores" [] {
    error: Vec<CodigoDescripcion> => "error",
} []);

record!(CodigoDescripcion "CodigoDescripcion" [] {
    codigo: String => "codigo",
    descripcion: String => "descripcion",
} []);

record!(ConsultarEstadoCuentaPorFecha "ConsultarEstadoCuentaPorFechaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarEstadoCuentaPorFechaSolicitud => "solicitud",
} []);

record!(ConsultarEstadoCuentaPorFechaSolicitud "ConsultarEstadoCuentaPorFechaSolicitud" [] {
    cuit_cliente: i64 => "cuitCliente",
    cbu: String => "cbu",
    fecha: String => "fecha",
} []);

record!(ConsultarEstadoCuentaPorFechaResponse "ConsultarEstadoCuentaPorFechaResp" [] {
    respuesta: ConsultarEstadoCuentaPorFechaRespuesta => "respuesta",
} []);

record!(ConsultarEstadoCuentaPorFechaRespuesta "ConsultarEstadoCuentaPorFechaRespuesta" [] {
    registro: Vec<ConsultaSolicitudRespuesta> => "registro",
    errores: Option<Errores> => "errores",
} []);

record!(ConsultarBeneficios "ConsultarBeneficiosReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarBeneficiosResponse "ConsultarBeneficiosResp" [] {
    respuesta: ConsultarBeneficiosRespuesta => "respuesta",
} []);

record!(ConsultarBeneficiosRespuesta "ConsultarBeneficiosRespuesta" [] {
    beneficio: Vec<BeneficioRespuesta> => "beneficio",
    errores: Option<Errores> => "errores",
} []);

record!(BeneficioRespuesta "BeneficioRespuesta" [] {
    codigo_descripcion: Option<CodigoDescripcion> => "codigoDescripcion",
    norma: Option<String> => "norma",
    articulo: Option<String> => "articulo",
    inciso: Option<String> => "inciso",
} []);

record!(ConsultarEstados "ConsultarEstadosReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarEstadosResponse "ConsultarEstadosResp" [] {
    respuesta: ConsultarEstadosRespuesta => "respuesta",
} []);

record!(ConsultarEstadosRespuesta "ConsultarEstadosRespuesta" [] {
    estado: Vec<EstadoRespuesta> => "estado",
    errores: Option<Errores> => "errores",
} []);

record!(EstadoRespuesta "EstadoRespuesta" [] {
    codigo_descripcion: Option<CodigoDescripcion> => "codigoDescripcion",
} []);

record!(ConsultarEnteExentoLey25413 "ConsultarEnteExentoLey25413Req" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarEnteExentoLey25413Solicitud => "solicitud",
} []);

record!(ConsultarEnteExentoLey25413Solicitud "ConsultarEnteExentoLey25413Solicitud" [] {
    cuit_cliente: i64 => "cuitCliente",
} []);

record!(ConsultarEnteExentoLey25413Response "ConsultarEnteExentoLey25413Resp" [] {
    respuesta: ConsultarEnteExentoLey25413Respuesta => "respuesta",
} []);

record!(ConsultarEnteExentoLey25413Respuesta "ConsultarEnteExentoLey25413Respuesta" [] {
    ente: Option<EnteExentoLey25413Respuesta> => "ente",
    errores: Option<Errores> => "errores",
} []);

record!(EnteExentoLey25413Respuesta "EnteExentoLey25413Respuesta" [] {
    cuit: Option<i64> => "cuit",
    razon_social: Option<String> => "razonSocial",
} []);

record!(ConsultarInscriptosRegistro "ConsultarInscriptosRegistroReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarInscriptosRegistroResponse "ConsultarInscriptosRegistroResp" [] {
    respuesta: ConsultarInscriptosRegistroRespuesta => "respuesta",
} []);

record!(ConsultarInscriptosRegistroRespuesta "ConsultarInscriptosRegistroRespuesta" [] {
    registro: Vec<InscriptoRegistroRespuesta> => "registro",
    errores: Option<Errores> => "errores",
} []);

record!(InscriptoRegistroRespuesta "InscriptoRegistroRespuesta" [] {
    cuit: Option<i64> => "cuit",
    cbu: Option<String> => "cbu",
    cod_beneficio: Option<String> => "codBeneficio",
    fecha_vigencia: Option<String> => "fechaVigencia",
} []);

record!(ConsultarEntesExentosLey25413 "ConsultarEntesExentosLey25413Req" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarEntesExentosLey25413Response "ConsultarEntesExentosLey25413Resp" [] {
    respuesta: ConsultarEntesExentosLey25413Respuesta => "respuesta",
} []);

record!(ConsultarEntesExentosLey25413Respuesta "ConsultarEntesExentosLey25413Respuesta" [] {
    ente: Vec<EnteExentoLey25413Respuesta> => "ente",
    errores: Option<Errores> => "errores",
} []);

operation!(Dummy => DummyResponse, "dummy", "", "DummyResp", "http://serviciosjava.afip.gob.ar/wsicdb/dummy", false, false);
operation!(ConsultarNovedadesPorFecha => ConsultarNovedadesPorFechaResponse, "consultarNovedadesPorFecha", "m:ConsultarNovedadesPorFechaReq", "ConsultarNovedadesPorFechaResp", "http://serviciosjava.afip.gob.ar/wsicdb/consultarNovedadesPorFecha", true, false);
operation!(ConsultarEstadoCuentaPorFecha => ConsultarEstadoCuentaPorFechaResponse, "consultarEstadoCuentaPorFecha", "m:ConsultarEstadoCuentaPorFechaReq", "ConsultarEstadoCuentaPorFechaResp", "http://serviciosjava.afip.gob.ar/wsicdb/consultarEstadoCuentaPorFecha", true, false);
operation!(ConsultarBeneficios => ConsultarBeneficiosResponse, "consultarBeneficios", "m:ConsultarBeneficiosReq", "ConsultarBeneficiosResp", "http://serviciosjava.afip.gob.ar/wsicdb/consultarBeneficios", true, false);
operation!(ConsultarEstados => ConsultarEstadosResponse, "consultarEstados", "m:ConsultarEstadosReq", "ConsultarEstadosResp", "http://serviciosjava.afip.gob.ar/wsicdb/consultarEstados", true, false);
operation!(ConsultarEnteExentoLey25413 => ConsultarEnteExentoLey25413Response, "consultarEnteExentoLey25413", "m:ConsultarEnteExentoLey25413Req", "ConsultarEnteExentoLey25413Resp", "http://serviciosjava.afip.gob.ar/wsicdb/consultarEnteExentoLey25413", true, false);
operation!(ConsultarInscriptosRegistro => ConsultarInscriptosRegistroResponse, "consultarInscriptosRegistro", "m:ConsultarInscriptosRegistroReq", "ConsultarInscriptosRegistroResp", "http://serviciosjava.afip.gob.ar/wsicdb/consultarInscriptosRegistro", true, false);
operation!(ConsultarEntesExentosLey25413 => ConsultarEntesExentosLey25413Response, "consultarEntesExentosLey25413", "m:ConsultarEntesExentosLey25413Req", "ConsultarEntesExentosLey25413Resp", "http://serviciosjava.afip.gob.ar/wsicdb/consultarEntesExentosLey25413", true, false);
