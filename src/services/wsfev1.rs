//! Typed wsfev1 requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wsfev1",
    namespace: "http://ar.gov.afip.dif.FEV1/",
    sandbox: "https://wswhomo.afip.gov.ar/wsfev1/service.asmx",
    production: "https://servicios1.afip.gov.ar/wsfev1/service.asmx",
    ticket: "wsfe",
    extra_namespaces: "",
    soap12: false,
};

record!(FeCaeSolicitar "FECAESolicitar" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {
    fe_cae_req: Option<FeCaeRequest> => "m:FeCAEReq",
} []);

record!(FeCaeRequest "FECAERequest" [] {
    fe_cab_req: Option<FeCaeCabRequest> => "m:FeCabReq",
    fe_det_req: Option<ArrayOfFecaeDetRequest> => "m:FeDetReq",
} []);

record!(FeCaeCabRequest "FECAECabRequest" [] {
    cant_reg: i32 => "m:CantReg",
    pto_vta: i32 => "m:PtoVta",
    cbte_tipo: i32 => "m:CbteTipo",
} []);

record!(ArrayOfFecaeDetRequest "ArrayOfFECAEDetRequest" [] {
    fe_cae_det_request: Vec<crate::Nillable<FeCaeDetRequest>> => "m:FECAEDetRequest",
} []);

record!(FeCaeDetRequest "FECAEDetRequest" [] {
    concepto: i32 => "m:Concepto",
    doc_tipo: i32 => "m:DocTipo",
    doc_nro: i64 => "m:DocNro",
    cbte_desde: i64 => "m:CbteDesde",
    cbte_hasta: i64 => "m:CbteHasta",
    cbte_fch: Option<String> => "m:CbteFch",
    imp_total: crate::Decimal => "m:ImpTotal",
    imp_tot_conc: crate::Decimal => "m:ImpTotConc",
    imp_neto: crate::Decimal => "m:ImpNeto",
    imp_op_ex: crate::Decimal => "m:ImpOpEx",
    imp_trib: crate::Decimal => "m:ImpTrib",
    imp_iva: crate::Decimal => "m:ImpIVA",
    fch_serv_desde: Option<String> => "m:FchServDesde",
    fch_serv_hasta: Option<String> => "m:FchServHasta",
    fch_vto_pago: Option<String> => "m:FchVtoPago",
    mon_id: Option<String> => "m:MonId",
    mon_cotiz: Option<crate::Decimal> => "m:MonCotiz",
    can_mis_mon_ext: Option<String> => "m:CanMisMonExt",
    condicion_iva_receptor_id: Option<i32> => "m:CondicionIVAReceptorId",
    cbtes_asoc: Option<ArrayOfCbteAsoc> => "m:CbtesAsoc",
    tributos: Option<ArrayOfTributo> => "m:Tributos",
    iva: Option<ArrayOfAlicIva> => "m:Iva",
    opcionales: Option<ArrayOfOpcional> => "m:Opcionales",
    compradores: Option<ArrayOfComprador> => "m:Compradores",
    periodo_asoc: Option<Periodo> => "m:PeriodoAsoc",
    actividades: Option<ArrayOfActividad> => "m:Actividades",
} []);

record!(ArrayOfCbteAsoc "ArrayOfCbteAsoc" [] {
    cbte_asoc: Vec<crate::Nillable<CbteAsoc>> => "m:CbteAsoc",
} []);

record!(CbteAsoc "CbteAsoc" [] {
    tipo: i32 => "m:Tipo",
    pto_vta: i32 => "m:PtoVta",
    nro: i64 => "m:Nro",
    cuit: Option<String> => "m:Cuit",
    cbte_fch: Option<String> => "m:CbteFch",
} []);

record!(ArrayOfTributo "ArrayOfTributo" [] {
    tributo: Vec<crate::Nillable<Tributo>> => "m:Tributo",
} []);

record!(Tributo "Tributo" [] {
    id: i16 => "m:Id",
    desc: Option<String> => "m:Desc",
    base_imp: crate::Decimal => "m:BaseImp",
    alic: crate::Decimal => "m:Alic",
    importe: crate::Decimal => "m:Importe",
} []);

record!(ArrayOfAlicIva "ArrayOfAlicIva" [] {
    alic_iva: Vec<crate::Nillable<AlicIva>> => "m:AlicIva",
} []);

record!(AlicIva "AlicIva" [] {
    id: i32 => "m:Id",
    base_imp: crate::Decimal => "m:BaseImp",
    importe: crate::Decimal => "m:Importe",
} []);

record!(ArrayOfOpcional "ArrayOfOpcional" [] {
    opcional: Vec<crate::Nillable<Opcional>> => "m:Opcional",
} []);

record!(Opcional "Opcional" [] {
    id: Option<String> => "m:Id",
    valor: Option<String> => "m:Valor",
} []);

record!(ArrayOfComprador "ArrayOfComprador" [] {
    comprador: Vec<crate::Nillable<Comprador>> => "m:Comprador",
} []);

record!(Comprador "Comprador" [] {
    doc_tipo: i32 => "m:DocTipo",
    doc_nro: i64 => "m:DocNro",
    porcentaje: crate::Decimal => "m:Porcentaje",
} []);

record!(Periodo "Periodo" [] {
    fch_desde: Option<String> => "m:FchDesde",
    fch_hasta: Option<String> => "m:FchHasta",
} []);

record!(ArrayOfActividad "ArrayOfActividad" [] {
    actividad: Vec<crate::Nillable<Actividad>> => "m:Actividad",
} []);

record!(Actividad "Actividad" [] {
    id: i64 => "m:Id",
} []);

record!(FeCaeSolicitarResponse "FECAESolicitarResponse" [] {
    fe_cae_solicitar_result: Option<FeCaeResponse> => "m:FECAESolicitarResult",
} []);

record!(FeCaeResponse "FECAEResponse" [] {
    fe_cab_resp: Option<FeCaeCabResponse> => "m:FeCabResp",
    fe_det_resp: Option<ArrayOfFecaeDetResponse> => "m:FeDetResp",
    events: Option<ArrayOfEvt> => "m:Events",
    errors: Option<ArrayOfErr> => "m:Errors",
} []);

record!(FeCaeCabResponse "FECAECabResponse" [] {
    cuit: i64 => "m:Cuit",
    pto_vta: i32 => "m:PtoVta",
    cbte_tipo: i32 => "m:CbteTipo",
    fch_proceso: Option<String> => "m:FchProceso",
    cant_reg: i32 => "m:CantReg",
    resultado: Option<String> => "m:Resultado",
    reproceso: Option<String> => "m:Reproceso",
} []);

record!(ArrayOfFecaeDetResponse "ArrayOfFECAEDetResponse" [] {
    fe_cae_det_response: Vec<crate::Nillable<FeCaeDetResponse>> => "m:FECAEDetResponse",
} []);

record!(FeCaeDetResponse "FECAEDetResponse" [] {
    concepto: i32 => "m:Concepto",
    doc_tipo: i32 => "m:DocTipo",
    doc_nro: i64 => "m:DocNro",
    cbte_desde: i64 => "m:CbteDesde",
    cbte_hasta: i64 => "m:CbteHasta",
    cbte_fch: Option<String> => "m:CbteFch",
    resultado: Option<String> => "m:Resultado",
    observaciones: Option<ArrayOfObs> => "m:Observaciones",
    cae: Option<String> => "m:CAE",
    cae_fch_vto: Option<String> => "m:CAEFchVto",
} []);

record!(ArrayOfObs "ArrayOfObs" [] {
    obs: Vec<crate::Nillable<Obs>> => "m:Obs",
} []);

record!(Obs "Obs" [] {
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

record!(ArrayOfErr "ArrayOfErr" [] {
    err: Vec<crate::Nillable<Err>> => "m:Err",
} []);

record!(Err "Err" [] {
    code: i32 => "m:Code",
    msg: Option<String> => "m:Msg",
} []);

record!(FeCompTotXRequest "FECompTotXRequest" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(FeCompTotXRequestResponse "FECompTotXRequestResponse" [] {
    fe_comp_tot_x_request_result: Option<FeRegXReqResponse> => "m:FECompTotXRequestResult",
} []);

record!(FeRegXReqResponse "FERegXReqResponse" [] {
    reg_x_req: i32 => "m:RegXReq",
    errors: Option<ArrayOfErr> => "m:Errors",
    events: Option<ArrayOfEvt> => "m:Events",
} []);

record!(FeDummy "FEDummy" [] {

} []);

record!(FeDummyResponse "FEDummyResponse" [] {
    fe_dummy_result: Option<DummyResponse> => "m:FEDummyResult",
} []);

record!(DummyResponse "DummyResponse" [] {
    app_server: Option<String> => "m:AppServer",
    db_server: Option<String> => "m:DbServer",
    auth_server: Option<String> => "m:AuthServer",
} []);

record!(FeCompUltimoAutorizado "FECompUltimoAutorizado" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {
    pto_vta: i32 => "m:PtoVta",
    cbte_tipo: i32 => "m:CbteTipo",
} []);

record!(FeCompUltimoAutorizadoResponse "FECompUltimoAutorizadoResponse" [] {
    fe_comp_ultimo_autorizado_result: Option<FeRecuperaLastCbteResponse> => "m:FECompUltimoAutorizadoResult",
} []);

record!(FeRecuperaLastCbteResponse "FERecuperaLastCbteResponse" [] {
    pto_vta: i32 => "m:PtoVta",
    cbte_tipo: i32 => "m:CbteTipo",
    cbte_nro: i32 => "m:CbteNro",
    errors: Option<ArrayOfErr> => "m:Errors",
    events: Option<ArrayOfEvt> => "m:Events",
} []);

record!(FeCompConsultar "FECompConsultar" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {
    fe_comp_cons_req: Option<FeCompConsultaReq> => "m:FeCompConsReq",
} []);

record!(FeCompConsultaReq "FECompConsultaReq" [] {
    cbte_tipo: i32 => "m:CbteTipo",
    cbte_nro: i64 => "m:CbteNro",
    pto_vta: i32 => "m:PtoVta",
} []);

record!(FeCompConsultarResponse "FECompConsultarResponse" [] {
    fe_comp_consultar_result: Option<FeCompConsultaResponse> => "m:FECompConsultarResult",
} []);

record!(FeCompConsultaResponse "FECompConsultaResponse" [] {
    result_get: Option<FeCompConsResponse> => "m:ResultGet",
    errors: Option<ArrayOfErr> => "m:Errors",
    events: Option<ArrayOfEvt> => "m:Events",
} []);

record!(FeCompConsResponse "FECompConsResponse" [] {
    concepto: i32 => "m:Concepto",
    doc_tipo: i32 => "m:DocTipo",
    doc_nro: i64 => "m:DocNro",
    cbte_desde: i64 => "m:CbteDesde",
    cbte_hasta: i64 => "m:CbteHasta",
    cbte_fch: Option<String> => "m:CbteFch",
    imp_total: crate::Decimal => "m:ImpTotal",
    imp_tot_conc: crate::Decimal => "m:ImpTotConc",
    imp_neto: crate::Decimal => "m:ImpNeto",
    imp_op_ex: crate::Decimal => "m:ImpOpEx",
    imp_trib: crate::Decimal => "m:ImpTrib",
    imp_iva: crate::Decimal => "m:ImpIVA",
    fch_serv_desde: Option<String> => "m:FchServDesde",
    fch_serv_hasta: Option<String> => "m:FchServHasta",
    fch_vto_pago: Option<String> => "m:FchVtoPago",
    mon_id: Option<String> => "m:MonId",
    mon_cotiz: Option<crate::Decimal> => "m:MonCotiz",
    can_mis_mon_ext: Option<String> => "m:CanMisMonExt",
    condicion_iva_receptor_id: Option<i32> => "m:CondicionIVAReceptorId",
    cbtes_asoc: Option<ArrayOfCbteAsoc> => "m:CbtesAsoc",
    tributos: Option<ArrayOfTributo> => "m:Tributos",
    iva: Option<ArrayOfAlicIva> => "m:Iva",
    opcionales: Option<ArrayOfOpcional> => "m:Opcionales",
    compradores: Option<ArrayOfComprador> => "m:Compradores",
    periodo_asoc: Option<Periodo> => "m:PeriodoAsoc",
    actividades: Option<ArrayOfActividad> => "m:Actividades",
    resultado: Option<String> => "m:Resultado",
    cod_autorizacion: Option<String> => "m:CodAutorizacion",
    emision_tipo: Option<String> => "m:EmisionTipo",
    fch_vto: Option<String> => "m:FchVto",
    fch_proceso: Option<String> => "m:FchProceso",
    observaciones: Option<ArrayOfObs> => "m:Observaciones",
    pto_vta: i32 => "m:PtoVta",
    cbte_tipo: i32 => "m:CbteTipo",
} []);

record!(FeCaeaRegInformativo "FECAEARegInformativo" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {
    fe_caea_reg_inf_req: Option<FeCaeaRequest> => "m:FeCAEARegInfReq",
} []);

record!(FeCaeaRequest "FECAEARequest" [] {
    fe_cab_req: Option<FeCaeaCabRequest> => "m:FeCabReq",
    fe_det_req: Option<ArrayOfFecaeaDetRequest> => "m:FeDetReq",
} []);

record!(FeCaeaCabRequest "FECAEACabRequest" [] {
    cant_reg: i32 => "m:CantReg",
    pto_vta: i32 => "m:PtoVta",
    cbte_tipo: i32 => "m:CbteTipo",
} []);

record!(ArrayOfFecaeaDetRequest "ArrayOfFECAEADetRequest" [] {
    fe_caea_det_request: Vec<crate::Nillable<FeCaeaDetRequest>> => "m:FECAEADetRequest",
} []);

record!(FeCaeaDetRequest "FECAEADetRequest" [] {
    concepto: i32 => "m:Concepto",
    doc_tipo: i32 => "m:DocTipo",
    doc_nro: i64 => "m:DocNro",
    cbte_desde: i64 => "m:CbteDesde",
    cbte_hasta: i64 => "m:CbteHasta",
    cbte_fch: Option<String> => "m:CbteFch",
    imp_total: crate::Decimal => "m:ImpTotal",
    imp_tot_conc: crate::Decimal => "m:ImpTotConc",
    imp_neto: crate::Decimal => "m:ImpNeto",
    imp_op_ex: crate::Decimal => "m:ImpOpEx",
    imp_trib: crate::Decimal => "m:ImpTrib",
    imp_iva: crate::Decimal => "m:ImpIVA",
    fch_serv_desde: Option<String> => "m:FchServDesde",
    fch_serv_hasta: Option<String> => "m:FchServHasta",
    fch_vto_pago: Option<String> => "m:FchVtoPago",
    mon_id: Option<String> => "m:MonId",
    mon_cotiz: Option<crate::Decimal> => "m:MonCotiz",
    can_mis_mon_ext: Option<String> => "m:CanMisMonExt",
    condicion_iva_receptor_id: Option<i32> => "m:CondicionIVAReceptorId",
    cbtes_asoc: Option<ArrayOfCbteAsoc> => "m:CbtesAsoc",
    tributos: Option<ArrayOfTributo> => "m:Tributos",
    iva: Option<ArrayOfAlicIva> => "m:Iva",
    opcionales: Option<ArrayOfOpcional> => "m:Opcionales",
    compradores: Option<ArrayOfComprador> => "m:Compradores",
    periodo_asoc: Option<Periodo> => "m:PeriodoAsoc",
    actividades: Option<ArrayOfActividad> => "m:Actividades",
    caea: Option<String> => "m:CAEA",
    cbte_fch_hs_gen: Option<String> => "m:CbteFchHsGen",
} []);

record!(FeCaeaRegInformativoResponse "FECAEARegInformativoResponse" [] {
    fe_caea_reg_informativo_result: Option<FeCaeaResponse> => "m:FECAEARegInformativoResult",
} []);

record!(FeCaeaResponse "FECAEAResponse" [] {
    fe_cab_resp: Option<FeCaeaCabResponse> => "m:FeCabResp",
    fe_det_resp: Option<ArrayOfFecaeaDetResponse> => "m:FeDetResp",
    events: Option<ArrayOfEvt> => "m:Events",
    errors: Option<ArrayOfErr> => "m:Errors",
} []);

record!(FeCaeaCabResponse "FECAEACabResponse" [] {
    cuit: i64 => "m:Cuit",
    pto_vta: i32 => "m:PtoVta",
    cbte_tipo: i32 => "m:CbteTipo",
    fch_proceso: Option<String> => "m:FchProceso",
    cant_reg: i32 => "m:CantReg",
    resultado: Option<String> => "m:Resultado",
    reproceso: Option<String> => "m:Reproceso",
} []);

record!(ArrayOfFecaeaDetResponse "ArrayOfFECAEADetResponse" [] {
    fe_caea_det_response: Vec<crate::Nillable<FeCaeaDetResponse>> => "m:FECAEADetResponse",
} []);

record!(FeCaeaDetResponse "FECAEADetResponse" [] {
    concepto: i32 => "m:Concepto",
    doc_tipo: i32 => "m:DocTipo",
    doc_nro: i64 => "m:DocNro",
    cbte_desde: i64 => "m:CbteDesde",
    cbte_hasta: i64 => "m:CbteHasta",
    cbte_fch: Option<String> => "m:CbteFch",
    resultado: Option<String> => "m:Resultado",
    observaciones: Option<ArrayOfObs> => "m:Observaciones",
    caea: Option<String> => "m:CAEA",
} []);

record!(FeCaeaSolicitar "FECAEASolicitar" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {
    periodo: i32 => "m:Periodo",
    orden: i16 => "m:Orden",
} []);

record!(FeCaeaSolicitarResponse "FECAEASolicitarResponse" [] {
    fe_caea_solicitar_result: Option<FeCaeaGetResponse> => "m:FECAEASolicitarResult",
} []);

record!(FeCaeaGetResponse "FECAEAGetResponse" [] {
    result_get: Option<FeCaeaGet> => "m:ResultGet",
    errors: Option<ArrayOfErr> => "m:Errors",
    events: Option<ArrayOfEvt> => "m:Events",
} []);

record!(FeCaeaGet "FECAEAGet" [] {
    caea: Option<String> => "m:CAEA",
    periodo: i32 => "m:Periodo",
    orden: i16 => "m:Orden",
    fch_vig_desde: Option<String> => "m:FchVigDesde",
    fch_vig_hasta: Option<String> => "m:FchVigHasta",
    fch_tope_inf: Option<String> => "m:FchTopeInf",
    fch_proceso: Option<String> => "m:FchProceso",
    observaciones: Option<ArrayOfObs> => "m:Observaciones",
} []);

record!(FeCaeaSinMovimientoConsultar "FECAEASinMovimientoConsultar" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {
    caea: Option<String> => "m:CAEA",
    pto_vta: i32 => "m:PtoVta",
} []);

record!(FeCaeaSinMovimientoConsultarResponse "FECAEASinMovimientoConsultarResponse" [] {
    fe_caea_sin_movimiento_consultar_result: Option<FeCaeaSinMovConsResponse> => "m:FECAEASinMovimientoConsultarResult",
} []);

record!(FeCaeaSinMovConsResponse "FECAEASinMovConsResponse" [] {
    result_get: Option<ArrayOfFecaeaSinMov> => "m:ResultGet",
    errors: Option<ArrayOfErr> => "m:Errors",
    events: Option<ArrayOfEvt> => "m:Events",
} []);

record!(ArrayOfFecaeaSinMov "ArrayOfFECAEASinMov" [] {
    fe_caea_sin_mov: Vec<crate::Nillable<FeCaeaSinMov>> => "m:FECAEASinMov",
} []);

record!(FeCaeaSinMov "FECAEASinMov" [] {
    caea: Option<String> => "m:CAEA",
    fch_proceso: Option<String> => "m:FchProceso",
    pto_vta: i32 => "m:PtoVta",
} []);

record!(FeCaeaSinMovimientoInformar "FECAEASinMovimientoInformar" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {
    pto_vta: i32 => "m:PtoVta",
    caea: Option<String> => "m:CAEA",
} []);

record!(FeCaeaSinMovimientoInformarResponse "FECAEASinMovimientoInformarResponse" [] {
    fe_caea_sin_movimiento_informar_result: Option<FeCaeaSinMovResponse> => "m:FECAEASinMovimientoInformarResult",
} []);

record!(FeCaeaSinMovResponse "FECAEASinMovResponse" [] {
    caea: Option<String> => "m:CAEA",
    fch_proceso: Option<String> => "m:FchProceso",
    pto_vta: i32 => "m:PtoVta",
    resultado: Option<String> => "m:Resultado",
    errors: Option<ArrayOfErr> => "m:Errors",
    events: Option<ArrayOfEvt> => "m:Events",
} []);

record!(FeCaeaConsultar "FECAEAConsultar" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {
    periodo: i32 => "m:Periodo",
    orden: i16 => "m:Orden",
} []);

record!(FeCaeaConsultarResponse "FECAEAConsultarResponse" [] {
    fe_caea_consultar_result: Option<FeCaeaGetResponse> => "m:FECAEAConsultarResult",
} []);

record!(FeParamGetCotizacion "FEParamGetCotizacion" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {
    mon_id: Option<String> => "m:MonId",
    fch_cotiz: Option<String> => "m:FchCotiz",
} []);

record!(FeParamGetCotizacionResponse "FEParamGetCotizacionResponse" [] {
    fe_param_get_cotizacion_result: Option<FeCotizacionResponse> => "m:FEParamGetCotizacionResult",
} []);

record!(FeCotizacionResponse "FECotizacionResponse" [] {
    result_get: Option<Cotizacion> => "m:ResultGet",
    errors: Option<ArrayOfErr> => "m:Errors",
    events: Option<ArrayOfEvt> => "m:Events",
} []);

record!(Cotizacion "Cotizacion" [] {
    mon_id: Option<String> => "m:MonId",
    mon_cotiz: crate::Decimal => "m:MonCotiz",
    fch_cotiz: Option<String> => "m:FchCotiz",
} []);

record!(FeParamGetTiposTributos "FEParamGetTiposTributos" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(FeParamGetTiposTributosResponse "FEParamGetTiposTributosResponse" [] {
    fe_param_get_tipos_tributos_result: Option<FeTributoResponse> => "m:FEParamGetTiposTributosResult",
} []);

record!(FeTributoResponse "FETributoResponse" [] {
    result_get: Option<ArrayOfTributoTipo> => "m:ResultGet",
    errors: Option<ArrayOfErr> => "m:Errors",
    events: Option<ArrayOfEvt> => "m:Events",
} []);

record!(ArrayOfTributoTipo "ArrayOfTributoTipo" [] {
    tributo_tipo: Vec<crate::Nillable<TributoTipo>> => "m:TributoTipo",
} []);

record!(TributoTipo "TributoTipo" [] {
    id: i16 => "m:Id",
    desc: Option<String> => "m:Desc",
    fch_desde: Option<String> => "m:FchDesde",
    fch_hasta: Option<String> => "m:FchHasta",
} []);

record!(FeParamGetTiposMonedas "FEParamGetTiposMonedas" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(FeParamGetTiposMonedasResponse "FEParamGetTiposMonedasResponse" [] {
    fe_param_get_tipos_monedas_result: Option<MonedaResponse> => "m:FEParamGetTiposMonedasResult",
} []);

record!(MonedaResponse "MonedaResponse" [] {
    result_get: Option<ArrayOfMoneda> => "m:ResultGet",
    errors: Option<ArrayOfErr> => "m:Errors",
    events: Option<ArrayOfEvt> => "m:Events",
} []);

record!(ArrayOfMoneda "ArrayOfMoneda" [] {
    moneda: Vec<crate::Nillable<Moneda>> => "m:Moneda",
} []);

record!(Moneda "Moneda" [] {
    id: Option<String> => "m:Id",
    desc: Option<String> => "m:Desc",
    fch_desde: Option<String> => "m:FchDesde",
    fch_hasta: Option<String> => "m:FchHasta",
} []);

record!(FeParamGetTiposIva "FEParamGetTiposIva" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(FeParamGetTiposIvaResponse "FEParamGetTiposIvaResponse" [] {
    fe_param_get_tipos_iva_result: Option<IvaTipoResponse> => "m:FEParamGetTiposIvaResult",
} []);

record!(IvaTipoResponse "IvaTipoResponse" [] {
    result_get: Option<ArrayOfIvaTipo> => "m:ResultGet",
    errors: Option<ArrayOfErr> => "m:Errors",
    events: Option<ArrayOfEvt> => "m:Events",
} []);

record!(ArrayOfIvaTipo "ArrayOfIvaTipo" [] {
    iva_tipo: Vec<crate::Nillable<IvaTipo>> => "m:IvaTipo",
} []);

record!(IvaTipo "IvaTipo" [] {
    id: Option<String> => "m:Id",
    desc: Option<String> => "m:Desc",
    fch_desde: Option<String> => "m:FchDesde",
    fch_hasta: Option<String> => "m:FchHasta",
} []);

record!(FeParamGetTiposOpcional "FEParamGetTiposOpcional" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(FeParamGetTiposOpcionalResponse "FEParamGetTiposOpcionalResponse" [] {
    fe_param_get_tipos_opcional_result: Option<OpcionalTipoResponse> => "m:FEParamGetTiposOpcionalResult",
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
    fch_desde: Option<String> => "m:FchDesde",
    fch_hasta: Option<String> => "m:FchHasta",
} []);

record!(FeParamGetTiposConcepto "FEParamGetTiposConcepto" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(FeParamGetTiposConceptoResponse "FEParamGetTiposConceptoResponse" [] {
    fe_param_get_tipos_concepto_result: Option<ConceptoTipoResponse> => "m:FEParamGetTiposConceptoResult",
} []);

record!(ConceptoTipoResponse "ConceptoTipoResponse" [] {
    result_get: Option<ArrayOfConceptoTipo> => "m:ResultGet",
    errors: Option<ArrayOfErr> => "m:Errors",
    events: Option<ArrayOfEvt> => "m:Events",
} []);

record!(ArrayOfConceptoTipo "ArrayOfConceptoTipo" [] {
    concepto_tipo: Vec<crate::Nillable<ConceptoTipo>> => "m:ConceptoTipo",
} []);

record!(ConceptoTipo "ConceptoTipo" [] {
    id: i32 => "m:Id",
    desc: Option<String> => "m:Desc",
    fch_desde: Option<String> => "m:FchDesde",
    fch_hasta: Option<String> => "m:FchHasta",
} []);

record!(FeParamGetPtosVenta "FEParamGetPtosVenta" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(FeParamGetPtosVentaResponse "FEParamGetPtosVentaResponse" [] {
    fe_param_get_ptos_venta_result: Option<FePtoVentaResponse> => "m:FEParamGetPtosVentaResult",
} []);

record!(FePtoVentaResponse "FEPtoVentaResponse" [] {
    result_get: Option<ArrayOfPtoVenta> => "m:ResultGet",
    errors: Option<ArrayOfErr> => "m:Errors",
    events: Option<ArrayOfEvt> => "m:Events",
} []);

record!(ArrayOfPtoVenta "ArrayOfPtoVenta" [] {
    pto_venta: Vec<crate::Nillable<PtoVenta>> => "m:PtoVenta",
} []);

record!(PtoVenta "PtoVenta" [] {
    nro: i32 => "m:Nro",
    emision_tipo: Option<String> => "m:EmisionTipo",
    bloqueado: Option<String> => "m:Bloqueado",
    fch_baja: Option<String> => "m:FchBaja",
} []);

record!(FeParamGetTiposCbte "FEParamGetTiposCbte" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(FeParamGetTiposCbteResponse "FEParamGetTiposCbteResponse" [] {
    fe_param_get_tipos_cbte_result: Option<CbteTipoResponse> => "m:FEParamGetTiposCbteResult",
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
    fch_desde: Option<String> => "m:FchDesde",
    fch_hasta: Option<String> => "m:FchHasta",
} []);

record!(FeParamGetCondicionIvaReceptor "FEParamGetCondicionIvaReceptor" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {
    clase_cmp: Option<String> => "m:ClaseCmp",
} []);

record!(FeParamGetCondicionIvaReceptorResponse "FEParamGetCondicionIvaReceptorResponse" [] {
    fe_param_get_condicion_iva_receptor_result: Option<CondicionIvaReceptorResponse> => "m:FEParamGetCondicionIvaReceptorResult",
} []);

record!(CondicionIvaReceptorResponse "CondicionIvaReceptorResponse" [] {
    result_get: Option<ArrayOfCondicionIvaReceptor> => "m:ResultGet",
    errors: Option<ArrayOfErr> => "m:Errors",
    events: Option<ArrayOfEvt> => "m:Events",
} []);

record!(ArrayOfCondicionIvaReceptor "ArrayOfCondicionIvaReceptor" [] {
    condicion_iva_receptor: Vec<crate::Nillable<CondicionIvaReceptor>> => "m:CondicionIvaReceptor",
} []);

record!(CondicionIvaReceptor "CondicionIvaReceptor" [] {
    id: i32 => "m:Id",
    desc: Option<String> => "m:Desc",
    cmp_clase: Option<String> => "m:Cmp_Clase",
} []);

record!(FeParamGetTiposDoc "FEParamGetTiposDoc" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(FeParamGetTiposDocResponse "FEParamGetTiposDocResponse" [] {
    fe_param_get_tipos_doc_result: Option<DocTipoResponse> => "m:FEParamGetTiposDocResult",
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
    id: i32 => "m:Id",
    desc: Option<String> => "m:Desc",
    fch_desde: Option<String> => "m:FchDesde",
    fch_hasta: Option<String> => "m:FchHasta",
} []);

record!(FeParamGetTiposPaises "FEParamGetTiposPaises" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(FeParamGetTiposPaisesResponse "FEParamGetTiposPaisesResponse" [] {
    fe_param_get_tipos_paises_result: Option<FePaisResponse> => "m:FEParamGetTiposPaisesResult",
} []);

record!(FePaisResponse "FEPaisResponse" [] {
    result_get: Option<ArrayOfPaisTipo> => "m:ResultGet",
    errors: Option<ArrayOfErr> => "m:Errors",
    events: Option<ArrayOfEvt> => "m:Events",
} []);

record!(ArrayOfPaisTipo "ArrayOfPaisTipo" [] {
    pais_tipo: Vec<crate::Nillable<PaisTipo>> => "m:PaisTipo",
} []);

record!(PaisTipo "PaisTipo" [] {
    id: i16 => "m:Id",
    desc: Option<String> => "m:Desc",
} []);

record!(FeParamGetActividades "FEParamGetActividades" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(FeParamGetActividadesResponse "FEParamGetActividadesResponse" [] {
    fe_param_get_actividades_result: Option<FeActividadesResponse> => "m:FEParamGetActividadesResult",
} []);

record!(FeActividadesResponse "FEActividadesResponse" [] {
    result_get: Option<ArrayOfActividadesTipo> => "m:ResultGet",
    errors: Option<ArrayOfErr> => "m:Errors",
    events: Option<ArrayOfEvt> => "m:Events",
} []);

record!(ArrayOfActividadesTipo "ArrayOfActividadesTipo" [] {
    actividades_tipo: Vec<crate::Nillable<ActividadesTipo>> => "m:ActividadesTipo",
} []);

record!(ActividadesTipo "ActividadesTipo" [] {
    id: i64 => "m:Id",
    orden: i16 => "m:Orden",
    desc: Option<String> => "m:Desc",
} []);

operation!(FeCaeSolicitar => FeCaeSolicitarResponse, "FECAESolicitar", "m:FECAESolicitar", "FECAESolicitarResponse", "http://ar.gov.afip.dif.FEV1/FECAESolicitar", true, true);
operation!(FeCompTotXRequest => FeCompTotXRequestResponse, "FECompTotXRequest", "m:FECompTotXRequest", "FECompTotXRequestResponse", "http://ar.gov.afip.dif.FEV1/FECompTotXRequest", true, false);
operation!(FeDummy => FeDummyResponse, "FEDummy", "m:FEDummy", "FEDummyResponse", "http://ar.gov.afip.dif.FEV1/FEDummy", false, false);
operation!(FeCompUltimoAutorizado => FeCompUltimoAutorizadoResponse, "FECompUltimoAutorizado", "m:FECompUltimoAutorizado", "FECompUltimoAutorizadoResponse", "http://ar.gov.afip.dif.FEV1/FECompUltimoAutorizado", true, false);
operation!(FeCompConsultar => FeCompConsultarResponse, "FECompConsultar", "m:FECompConsultar", "FECompConsultarResponse", "http://ar.gov.afip.dif.FEV1/FECompConsultar", true, false);
operation!(FeCaeaRegInformativo => FeCaeaRegInformativoResponse, "FECAEARegInformativo", "m:FECAEARegInformativo", "FECAEARegInformativoResponse", "http://ar.gov.afip.dif.FEV1/FECAEARegInformativo", true, true);
operation!(FeCaeaSolicitar => FeCaeaSolicitarResponse, "FECAEASolicitar", "m:FECAEASolicitar", "FECAEASolicitarResponse", "http://ar.gov.afip.dif.FEV1/FECAEASolicitar", true, true);
operation!(FeCaeaSinMovimientoConsultar => FeCaeaSinMovimientoConsultarResponse, "FECAEASinMovimientoConsultar", "m:FECAEASinMovimientoConsultar", "FECAEASinMovimientoConsultarResponse", "http://ar.gov.afip.dif.FEV1/FECAEASinMovimientoConsultar", true, false);
operation!(FeCaeaSinMovimientoInformar => FeCaeaSinMovimientoInformarResponse, "FECAEASinMovimientoInformar", "m:FECAEASinMovimientoInformar", "FECAEASinMovimientoInformarResponse", "http://ar.gov.afip.dif.FEV1/FECAEASinMovimientoInformar", true, true);
operation!(FeCaeaConsultar => FeCaeaConsultarResponse, "FECAEAConsultar", "m:FECAEAConsultar", "FECAEAConsultarResponse", "http://ar.gov.afip.dif.FEV1/FECAEAConsultar", true, false);
operation!(FeParamGetCotizacion => FeParamGetCotizacionResponse, "FEParamGetCotizacion", "m:FEParamGetCotizacion", "FEParamGetCotizacionResponse", "http://ar.gov.afip.dif.FEV1/FEParamGetCotizacion", true, false);
operation!(FeParamGetTiposTributos => FeParamGetTiposTributosResponse, "FEParamGetTiposTributos", "m:FEParamGetTiposTributos", "FEParamGetTiposTributosResponse", "http://ar.gov.afip.dif.FEV1/FEParamGetTiposTributos", true, false);
operation!(FeParamGetTiposMonedas => FeParamGetTiposMonedasResponse, "FEParamGetTiposMonedas", "m:FEParamGetTiposMonedas", "FEParamGetTiposMonedasResponse", "http://ar.gov.afip.dif.FEV1/FEParamGetTiposMonedas", true, false);
operation!(FeParamGetTiposIva => FeParamGetTiposIvaResponse, "FEParamGetTiposIva", "m:FEParamGetTiposIva", "FEParamGetTiposIvaResponse", "http://ar.gov.afip.dif.FEV1/FEParamGetTiposIva", true, false);
operation!(FeParamGetTiposOpcional => FeParamGetTiposOpcionalResponse, "FEParamGetTiposOpcional", "m:FEParamGetTiposOpcional", "FEParamGetTiposOpcionalResponse", "http://ar.gov.afip.dif.FEV1/FEParamGetTiposOpcional", true, false);
operation!(FeParamGetTiposConcepto => FeParamGetTiposConceptoResponse, "FEParamGetTiposConcepto", "m:FEParamGetTiposConcepto", "FEParamGetTiposConceptoResponse", "http://ar.gov.afip.dif.FEV1/FEParamGetTiposConcepto", true, false);
operation!(FeParamGetPtosVenta => FeParamGetPtosVentaResponse, "FEParamGetPtosVenta", "m:FEParamGetPtosVenta", "FEParamGetPtosVentaResponse", "http://ar.gov.afip.dif.FEV1/FEParamGetPtosVenta", true, false);
operation!(FeParamGetTiposCbte => FeParamGetTiposCbteResponse, "FEParamGetTiposCbte", "m:FEParamGetTiposCbte", "FEParamGetTiposCbteResponse", "http://ar.gov.afip.dif.FEV1/FEParamGetTiposCbte", true, false);
operation!(FeParamGetCondicionIvaReceptor => FeParamGetCondicionIvaReceptorResponse, "FEParamGetCondicionIvaReceptor", "m:FEParamGetCondicionIvaReceptor", "FEParamGetCondicionIvaReceptorResponse", "http://ar.gov.afip.dif.FEV1/FEParamGetCondicionIvaReceptor", true, false);
operation!(FeParamGetTiposDoc => FeParamGetTiposDocResponse, "FEParamGetTiposDoc", "m:FEParamGetTiposDoc", "FEParamGetTiposDocResponse", "http://ar.gov.afip.dif.FEV1/FEParamGetTiposDoc", true, false);
operation!(FeParamGetTiposPaises => FeParamGetTiposPaisesResponse, "FEParamGetTiposPaises", "m:FEParamGetTiposPaises", "FEParamGetTiposPaisesResponse", "http://ar.gov.afip.dif.FEV1/FEParamGetTiposPaises", true, false);
operation!(FeParamGetActividades => FeParamGetActividadesResponse, "FEParamGetActividades", "m:FEParamGetActividades", "FEParamGetActividadesResponse", "http://ar.gov.afip.dif.FEV1/FEParamGetActividades", true, false);
