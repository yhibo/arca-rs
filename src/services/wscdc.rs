//! Typed wscdc requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wscdc",
    namespace: "http://servicios1.afip.gob.ar/wscdc/",
    sandbox: "https://wswhomo.afip.gov.ar/WSCDC/service.asmx",
    production: "https://servicios1.arca.gob.ar/WSCDC/service.asmx",
    ticket: "wscdc",
    extra_namespaces: "",
    soap12: false,
};

record!(ComprobantesModalidadConsultar "ComprobantesModalidadConsultar" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(ComprobantesModalidadConsultarResponse "ComprobantesModalidadConsultarResponse" [] {
    comprobantes_modalidad_consultar_result: Option<FacModTipoResponse> => "m:ComprobantesModalidadConsultarResult",
} []);

record!(FacModTipoResponse "FacModTipoResponse" [] {
    result_get: Option<ArrayOfFacModTipo> => "m:ResultGet",
    errors: Option<ArrayOfErr> => "m:Errors",
    events: Option<ArrayOfEvt> => "m:Events",
} []);

record!(ArrayOfFacModTipo "ArrayOfFacModTipo" [] {
    fac_mod_tipo: Vec<crate::Nillable<FacModTipo>> => "m:FacModTipo",
} []);

record!(FacModTipo "FacModTipo" [] {
    cod: Option<String> => "m:Cod",
    desc: Option<String> => "m:Desc",
    fch_desde: Option<String> => "m:FchDesde",
    fch_hasta: Option<String> => "m:FchHasta",
} []);

record!(ArrayOfErr "ArrayOfErr" [] {
    err: Vec<crate::Nillable<Err>> => "m:Err",
} []);

record!(Err "Err" [] {
    code: i32 => "m:Code",
    msg: Option<String> => "m:Msg",
} []);

record!(ArrayOfEvt "ArrayOfEvt" [] {
    evt: Vec<crate::Nillable<Evt>> => "m:Evt",
} []);

record!(Evt "Evt" [] {
    code: i32 => "m:Code",
    msg: Option<String> => "m:Msg",
} []);

record!(ComprobantesTipoConsultar "ComprobantesTipoConsultar" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(ComprobantesTipoConsultarResponse "ComprobantesTipoConsultarResponse" [] {
    comprobantes_tipo_consultar_result: Option<CbteTipoResponse> => "m:ComprobantesTipoConsultarResult",
} []);

record!(CbteTipoResponse "CbteTipoResponse" [] {
    result_get: Option<ArrayOfCbteTipo> => "m:ResultGet",
    errors: Option<ArrayOfErr> => "m:Errors",
    events: Option<ArrayOfEvt> => "m:Events",
} []);

record!(ArrayOfCbteTipo "ArrayOfCbteTipo" [] {
    cbte_tipo: Vec<crate::Nillable<CbteTipo>> => "m:CbteTipo",
} []);

record!(CbteTipo "CbteTipo" [] {
    id: i32 => "m:Id",
    desc: Option<String> => "m:Desc",
} []);

record!(DocumentosTipoConsultar "DocumentosTipoConsultar" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(DocumentosTipoConsultarResponse "DocumentosTipoConsultarResponse" [] {
    documentos_tipo_consultar_result: Option<DocTipoResponse> => "m:DocumentosTipoConsultarResult",
} []);

record!(DocTipoResponse "DocTipoResponse" [] {
    result_get: Option<ArrayOfDocTipo> => "m:ResultGet",
    errors: Option<ArrayOfErr> => "m:Errors",
    events: Option<ArrayOfEvt> => "m:Events",
} []);

record!(ArrayOfDocTipo "ArrayOfDocTipo" [] {
    doc_tipo: Vec<crate::Nillable<DocTipo>> => "m:DocTipo",
} []);

record!(DocTipo "DocTipo" [] {
    id: Option<String> => "m:Id",
    desc: Option<String> => "m:Desc",
} []);

record!(OpcionalesTipoConsultar "OpcionalesTipoConsultar" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(OpcionalesTipoConsultarResponse "OpcionalesTipoConsultarResponse" [] {
    opcionales_tipo_consultar_result: Option<OpcionalTipoResponse> => "m:OpcionalesTipoConsultarResult",
} []);

record!(OpcionalTipoResponse "OpcionalTipoResponse" [] {
    result_get: Option<ArrayOfOpcionalTipo> => "m:ResultGet",
    errors: Option<ArrayOfErr> => "m:Errors",
    events: Option<ArrayOfEvt> => "m:Events",
} []);

record!(ArrayOfOpcionalTipo "ArrayOfOpcionalTipo" [] {
    opcional_tipo: Vec<crate::Nillable<OpcionalTipo>> => "m:OpcionalTipo",
} []);

record!(OpcionalTipo "OpcionalTipo" [] {
    id: Option<String> => "m:Id",
    desc: Option<String> => "m:Desc",
} []);

record!(ComprobanteConstatar "ComprobanteConstatar" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {
    cmp_req: Option<CmpDatos> => "m:CmpReq",
} []);

record!(CmpDatos "CmpDatos" [] {
    cbte_modo: Option<String> => "m:CbteModo",
    cuit_emisor: i64 => "m:CuitEmisor",
    pto_vta: i32 => "m:PtoVta",
    cbte_tipo: i32 => "m:CbteTipo",
    cbte_nro: i64 => "m:CbteNro",
    cbte_fch: Option<String> => "m:CbteFch",
    imp_total: crate::Decimal => "m:ImpTotal",
    cod_autorizacion: Option<String> => "m:CodAutorizacion",
    doc_tipo_receptor: Option<String> => "m:DocTipoReceptor",
    doc_nro_receptor: Option<String> => "m:DocNroReceptor",
    opcionales: Option<ArrayOfOpcional> => "m:Opcionales",
} []);

record!(ArrayOfOpcional "ArrayOfOpcional" [] {
    opcional: Vec<crate::Nillable<Opcional>> => "m:Opcional",
} []);

record!(Opcional "Opcional" [] {
    id: Option<String> => "m:Id",
    valor: Option<String> => "m:Valor",
} []);

record!(ComprobanteConstatarResponse "ComprobanteConstatarResponse" [] {
    comprobante_constatar_result: Option<CmpResponse> => "m:ComprobanteConstatarResult",
} []);

record!(CmpResponse "CmpResponse" [] {
    cmp_resp: Option<CmpDatos> => "m:CmpResp",
    resultado: Option<String> => "m:Resultado",
    observaciones: Option<ArrayOfObs> => "m:Observaciones",
    fch_proceso: Option<String> => "m:FchProceso",
    events: Option<ArrayOfEvt> => "m:Events",
    errors: Option<ArrayOfErr> => "m:Errors",
} []);

record!(ArrayOfObs "ArrayOfObs" [] {
    obs: Vec<crate::Nillable<Obs>> => "m:Obs",
} []);

record!(Obs "Obs" [] {
    code: i32 => "m:Code",
    msg: Option<String> => "m:Msg",
} []);

record!(ComprobanteDummy "ComprobanteDummy" [] {

} []);

record!(ComprobanteDummyResponse "ComprobanteDummyResponse" [] {
    comprobante_dummy_result: Option<DummyResponse> => "m:ComprobanteDummyResult",
} []);

record!(DummyResponse "DummyResponse" [] {
    app_server: Option<String> => "m:AppServer",
    db_server: Option<String> => "m:DbServer",
    auth_server: Option<String> => "m:AuthServer",
} []);

operation!(ComprobantesModalidadConsultar => ComprobantesModalidadConsultarResponse, "ComprobantesModalidadConsultar", "m:ComprobantesModalidadConsultar", "ComprobantesModalidadConsultarResponse", "http://servicios1.afip.gob.ar/wscdc/ComprobantesModalidadConsultar", true, false);
operation!(ComprobantesTipoConsultar => ComprobantesTipoConsultarResponse, "ComprobantesTipoConsultar", "m:ComprobantesTipoConsultar", "ComprobantesTipoConsultarResponse", "http://servicios1.afip.gob.ar/wscdc/ComprobantesTipoConsultar", true, false);
operation!(DocumentosTipoConsultar => DocumentosTipoConsultarResponse, "DocumentosTipoConsultar", "m:DocumentosTipoConsultar", "DocumentosTipoConsultarResponse", "http://servicios1.afip.gob.ar/wscdc/DocumentosTipoConsultar", true, false);
operation!(OpcionalesTipoConsultar => OpcionalesTipoConsultarResponse, "OpcionalesTipoConsultar", "m:OpcionalesTipoConsultar", "OpcionalesTipoConsultarResponse", "http://servicios1.afip.gob.ar/wscdc/OpcionalesTipoConsultar", true, false);
operation!(ComprobanteConstatar => ComprobanteConstatarResponse, "ComprobanteConstatar", "m:ComprobanteConstatar", "ComprobanteConstatarResponse", "http://servicios1.afip.gob.ar/wscdc/ComprobanteConstatar", true, false);
operation!(ComprobanteDummy => ComprobanteDummyResponse, "ComprobanteDummy", "m:ComprobanteDummy", "ComprobanteDummyResponse", "http://servicios1.afip.gob.ar/wscdc/ComprobanteDummy", false, false);
