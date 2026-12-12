//! Typed wsagr requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wsagr",
    namespace: "http://servicios1.afip.gob.ar/wsagr/",
    sandbox: "https://wswhomo.afip.gov.ar/wsagr/wsagr.asmx",
    production: "",
    ticket: "wsagr",
    extra_namespaces: "",
    soap12: false,
};

record!(Consulta "Consulta" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {
    periodo: Option<String> => "m:Periodo",
    cuit: Vec<crate::Nillable<i64>> => "m:Cuit",
} []);

record!(ConsultaResponse "ConsultaResponse" [] {
    respuesta: Option<ResConsulta> => "m:Respuesta",
} []);

record!(ResConsulta "ResConsulta" [] {
    det: Option<ArrayOfDetalleCuits> => "m:Det",
    err: Option<WsErrors> => "m:Err",
    evt: Option<WsEvents> => "m:Evt",
} []);

record!(ArrayOfDetalleCuits "ArrayOfDetalleCuits" [] {
    detalle_cuits: Vec<crate::Nillable<DetalleCuits>> => "m:DetalleCuits",
} []);

record!(DetalleCuits "DetalleCuits" [] {
    cuit: crate::Nillable<i64> => "m:Cuit",
    pdo: Option<String> => "m:Pdo",
    rsp: Option<String> => "m:Rsp",
    r_tran: Option<String> => "m:RTran",
    f_tran: Option<String> => "m:FTran",
    cod_obs: Option<String> => "m:CodObs",
    err: Option<WsErrors> => "m:Err",
    evt: Option<WsEvents> => "m:Evt",
} []);

record!(WsErrors "WsErrors" [] {
    code: i32 => "m:Code",
    msg: Option<String> => "m:Msg",
} []);

record!(WsEvents "WsEvents" [] {
    code: i32 => "m:Code",
    msg: Option<String> => "m:Msg",
} []);

record!(ConsultaHistorica "ConsultaHistorica" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {
    periodo: Option<String> => "m:Periodo",
    cuit: Vec<crate::Nillable<i64>> => "m:Cuit",
} []);

record!(ConsultaHistoricaResponse "ConsultaHistoricaResponse" [] {
    respuesta: Option<ResConsultaHistorica> => "m:Respuesta",
} []);

record!(ResConsultaHistorica "ResConsultaHistorica" [] {
    det: Option<ArrayOfDetalleCuits> => "m:Det",
    err: Option<WsErrors> => "m:Err",
    evt: Option<WsEvents> => "m:Evt",
} []);

record!(ConsultaRectificada "ConsultaRectificada" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {
    periodo: Option<String> => "m:Periodo",
} []);

record!(ConsultaRectificadaResponse "ConsultaRectificadaResponse" [] {
    respuesta: Option<ResConsultaRectificada> => "m:Respuesta",
} []);

record!(ResConsultaRectificada "ResConsultaRectificada" [] {
    det: Option<ArrayOfDetalleCuits> => "m:Det",
    err: Option<WsErrors> => "m:Err",
    evt: Option<WsEvents> => "m:Evt",
} []);

record!(ConsultaCondRet "ConsultaCondRet" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {
    periodo: Option<String> => "m:Periodo",
    cuit: Vec<crate::Nillable<i64>> => "m:Cuit",
} []);

record!(ConsultaCondRetResponse "ConsultaCondRetResponse" [] {
    respuesta: Option<ResConsultaCondRet> => "m:Respuesta",
} []);

record!(ResConsultaCondRet "ResConsultaCondRet" [] {
    det: Option<ArrayOfDetalleCuits> => "m:Det",
    err: Option<WsErrors> => "m:Err",
    evt: Option<WsEvents> => "m:Evt",
} []);

record!(ConsultaCodResp "ConsultaCodResp" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(ConsultaCodRespResponse "ConsultaCodRespResponse" [] {
    respuesta: Option<ResConsultaCodResp> => "m:Respuesta",
} []);

record!(ResConsultaCodResp "ResConsultaCodResp" [] {
    err: Option<WsErrors> => "m:Err",
    evt: Option<WsEvents> => "m:Evt",
    rsp: Option<ArrayOfWsResp> => "m:Rsp",
} []);

record!(ArrayOfWsResp "ArrayOfWsResp" [] {
    ws_resp: Vec<crate::Nillable<WsResp>> => "m:WsResp",
} []);

record!(WsResp "WsResp" [] {
    code: Option<String> => "m:Code",
    msg: Option<String> => "m:Msg",
} []);

record!(ConsultaCantCuit "ConsultaCantCuit" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(ConsultaCantCuitResponse "ConsultaCantCuitResponse" [] {
    respuesta: Option<ResCantCuit> => "m:Respuesta",
} []);

record!(ResCantCuit "ResCantCuit" [] {
    err: Option<WsErrors> => "m:Err",
    cantidad: i32 => "m:Cantidad",
} []);

record!(ConsultaObs "ConsultaObs" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(ConsultaObsResponse "ConsultaObsResponse" [] {
    respuesta: Option<ResConsultaObs> => "m:Respuesta",
} []);

record!(ResConsultaObs "ResConsultaObs" [] {
    err: Option<WsErrors> => "m:Err",
    evt: Option<WsEvents> => "m:Evt",
    obs: Option<ArrayOfWsObs> => "m:Obs",
} []);

record!(ArrayOfWsObs "ArrayOfWsObs" [] {
    ws_obs: Vec<crate::Nillable<WsObs>> => "m:WsObs",
} []);

record!(WsObs "WsObs" [] {
    code: Option<String> => "m:Code",
    msg: Option<String> => "m:Msg",
} []);

record!(Dummy "dummy" [] {

} []);

record!(DummyResponse "dummyResponse" [] {
    respuesta: Option<DummyResponseData> => "m:Respuesta",
} []);

record!(DummyResponseData "DummyResponse" [] {
    app_server: Option<String> => "m:AppServer",
    db_server: Option<String> => "m:DbServer",
    auth_server: Option<String> => "m:AuthServer",
} []);

operation!(Consulta => ConsultaResponse, "Consulta", "m:Consulta", "ConsultaResponse", "http://servicios1.afip.gob.ar/wsagr/Consulta", true, false);
operation!(ConsultaHistorica => ConsultaHistoricaResponse, "ConsultaHistorica", "m:ConsultaHistorica", "ConsultaHistoricaResponse", "http://servicios1.afip.gob.ar/wsagr/ConsultaHistorica", true, false);
operation!(ConsultaRectificada => ConsultaRectificadaResponse, "ConsultaRectificada", "m:ConsultaRectificada", "ConsultaRectificadaResponse", "http://servicios1.afip.gob.ar/wsagr/ConsultaRectificada", true, false);
operation!(ConsultaCondRet => ConsultaCondRetResponse, "ConsultaCondRet", "m:ConsultaCondRet", "ConsultaCondRetResponse", "http://servicios1.afip.gob.ar/wsagr/ConsultaCondRet", true, false);
operation!(ConsultaCodResp => ConsultaCodRespResponse, "ConsultaCodResp", "m:ConsultaCodResp", "ConsultaCodRespResponse", "http://servicios1.afip.gob.ar/wsagr/ConsultaCodResp", true, false);
operation!(ConsultaCantCuit => ConsultaCantCuitResponse, "ConsultaCantCuit", "m:ConsultaCantCuit", "ConsultaCantCuitResponse", "http://servicios1.afip.gob.ar/wsagr/ConsultaCantCuit", true, false);
operation!(ConsultaObs => ConsultaObsResponse, "ConsultaObs", "m:ConsultaObs", "ConsultaObsResponse", "http://servicios1.afip.gob.ar/wsagr/ConsultaObs", true, false);
operation!(Dummy => DummyResponse, "dummy", "m:dummy", "dummyResponse", "http://servicios1.afip.gob.ar/wsagr/dummy", false, false);
