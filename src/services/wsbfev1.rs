//! Typed wsbfev1 requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wsbfev1",
    namespace: "http://ar.gov.afip.dif.bfev1/",
    sandbox: "https://wswhomo.afip.gov.ar/wsbfev1/service.asmx",
    production: "https://servicios1.afip.gov.ar/wsbfev1/service.asmx",
    ticket: "wsbfe",
    extra_namespaces: "",
    soap12: false,
};

record!(BfeAuthorize "BFEAuthorize" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {
    cmp: Option<ClsBfeRequest> => "m:Cmp",
} []);

record!(ClsBfeRequest "ClsBFERequest" [] {
    id: i64 => "m:Id",
    tipo_doc: i16 => "m:Tipo_doc",
    nro_doc: i64 => "m:Nro_doc",
    zona: i16 => "m:Zona",
    tipo_cbte: i16 => "m:Tipo_cbte",
    punto_vta: i32 => "m:Punto_vta",
    cbte_nro: i64 => "m:Cbte_nro",
    imp_total: crate::Decimal => "m:Imp_total",
    imp_tot_conc: crate::Decimal => "m:Imp_tot_conc",
    imp_neto: crate::Decimal => "m:Imp_neto",
    impto_liq: crate::Decimal => "m:Impto_liq",
    impto_liq_rni: crate::Decimal => "m:Impto_liq_rni",
    imp_op_ex: crate::Decimal => "m:Imp_op_ex",
    imp_perc: crate::Decimal => "m:Imp_perc",
    imp_iibb: crate::Decimal => "m:Imp_iibb",
    imp_perc_mun: crate::Decimal => "m:Imp_perc_mun",
    imp_internos: crate::Decimal => "m:Imp_internos",
    imp_moneda_id: Option<String> => "m:Imp_moneda_Id",
    imp_moneda_ctz: Option<crate::Decimal> => "m:Imp_moneda_ctz",
    fecha_cbte: Option<String> => "m:Fecha_cbte",
    fecha_vto_pago: Option<String> => "m:Fecha_vto_pago",
    condicion_iva_receptor_id: Option<i32> => "m:CondicionIVAReceptorId",
    can_mis_mon_ext: Option<String> => "m:CanMisMonExt",
    opcionales: Option<ArrayOfOpcional> => "m:Opcionales",
    items: Option<ArrayOfItem> => "m:Items",
    cbtes_asoc: Option<ArrayOfCbteAsoc> => "m:CbtesAsoc",
} []);

record!(ArrayOfOpcional "ArrayOfOpcional" [] {
    opcional: Vec<crate::Nillable<Opcional>> => "m:Opcional",
} []);

record!(Opcional "Opcional" [] {
    id: Option<String> => "m:Id",
    valor: Option<String> => "m:Valor",
} []);

record!(ArrayOfItem "ArrayOfItem" [] {
    item: Vec<crate::Nillable<Item>> => "m:Item",
} []);

record!(Item "Item" [] {
    pro_codigo_ncm: Option<String> => "m:Pro_codigo_ncm",
    pro_codigo_sec: Option<String> => "m:Pro_codigo_sec",
    pro_ds: Option<String> => "m:Pro_ds",
    pro_qty: crate::Decimal => "m:Pro_qty",
    pro_umed: i32 => "m:Pro_umed",
    pro_precio_uni: crate::Decimal => "m:Pro_precio_uni",
    imp_bonif: crate::Decimal => "m:Imp_bonif",
    imp_total: crate::Decimal => "m:Imp_total",
    iva_id: i16 => "m:Iva_id",
} []);

record!(ArrayOfCbteAsoc "ArrayOfCbteAsoc" [] {
    cbte_asoc: Vec<crate::Nillable<CbteAsoc>> => "m:CbteAsoc",
} []);

record!(CbteAsoc "CbteAsoc" [] {
    tipo_cbte: i16 => "m:Tipo_cbte",
    punto_vta: i32 => "m:Punto_vta",
    cbte_nro: i64 => "m:Cbte_nro",
    cuit: Option<String> => "m:Cuit",
    fecha_cbte: Option<String> => "m:Fecha_cbte",
} []);

record!(BfeAuthorizeResponse "BFEAuthorizeResponse" [] {
    bfe_authorize_result: Option<BfeResponseAuthorize> => "m:BFEAuthorizeResult",
} []);

record!(BfeResponseAuthorize "BFEResponseAuthorize" [] {
    bfe_result_auth: Option<ClsBfeOutAuthorize> => "m:BFEResultAuth",
    bfe_err: Option<ClsBfeErr> => "m:BFEErr",
    bfe_events: Option<ClsBfeEvents> => "m:BFEEvents",
} []);

record!(ClsBfeOutAuthorize "ClsBFEOutAuthorize" [] {
    id: i64 => "m:Id",
    cuit: i64 => "m:Cuit",
    cae: Option<String> => "m:Cae",
    fch_venc_cae: Option<String> => "m:Fch_venc_Cae",
    fch_cbte: Option<String> => "m:Fch_cbte",
    resultado: Option<String> => "m:Resultado",
    reproceso: Option<String> => "m:Reproceso",
    obs: Option<String> => "m:Obs",
} []);

record!(ClsBfeErr "ClsBFEErr" [] {
    err_code: i32 => "m:ErrCode",
    err_msg: Option<String> => "m:ErrMsg",
} []);

record!(ClsBfeEvents "ClsBFEEvents" [] {
    event_code: i32 => "m:EventCode",
    event_msg: Option<String> => "m:EventMsg",
} []);

record!(BfeGetCmp "BFEGetCMP" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {
    cmp: Option<ClsBfeGetCmp> => "m:Cmp",
} []);

record!(ClsBfeGetCmp "ClsBFEGetCMP" [] {
    tipo_cbte: i16 => "m:Tipo_cbte",
    punto_vta: i32 => "m:Punto_vta",
    cbte_nro: i64 => "m:Cbte_nro",
} []);

record!(BfeGetCmpResponse "BFEGetCMPResponse" [] {
    bfe_get_cmp_result: Option<BfeGetCmpResponseData> => "m:BFEGetCMPResult",
} []);

record!(BfeGetCmpResponseData "BFEGetCMPResponse" [] {
    bfe_result_get: Option<ClsBfeGetCmpr> => "m:BFEResultGet",
    bfe_err: Option<ClsBfeErr> => "m:BFEErr",
    bfe_events: Option<ClsBfeEvents> => "m:BFEEvents",
} []);

record!(ClsBfeGetCmpr "ClsBFEGetCMPR" [] {
    id: i64 => "m:Id",
    cuit: i64 => "m:Cuit",
    tipo_doc: i16 => "m:Tipo_doc",
    nro_doc: i64 => "m:Nro_doc",
    tipo_cbte: i16 => "m:Tipo_cbte",
    punto_vta: i32 => "m:Punto_vta",
    cbte_nro: i64 => "m:Cbte_nro",
    imp_total: crate::Decimal => "m:Imp_total",
    imp_tot_conc: crate::Decimal => "m:Imp_tot_conc",
    imp_neto: crate::Decimal => "m:Imp_neto",
    impto_liq: crate::Decimal => "m:Impto_liq",
    impto_liq_rni: crate::Decimal => "m:Impto_liq_rni",
    imp_op_ex: crate::Decimal => "m:Imp_op_ex",
    imp_perc: crate::Decimal => "m:Imp_perc",
    imp_iibb: crate::Decimal => "m:Imp_iibb",
    imp_perc_mun: crate::Decimal => "m:Imp_perc_mun",
    imp_internos: crate::Decimal => "m:Imp_internos",
    imp_moneda_id: Option<String> => "m:Imp_moneda_Id",
    imp_moneda_ctz: crate::Decimal => "m:Imp_moneda_ctz",
    fecha_cbte_orig: Option<String> => "m:Fecha_cbte_orig",
    fecha_cbte_cae: Option<String> => "m:Fecha_cbte_cae",
    fecha_vto_pago: Option<String> => "m:Fecha_vto_pago",
    fch_venc_cae: Option<String> => "m:Fch_venc_Cae",
    cae: Option<String> => "m:Cae",
    resultado: Option<String> => "m:Resultado",
    obs: Option<String> => "m:Obs",
    condicion_iva_receptor_id: Option<i32> => "m:CondicionIVAReceptorId",
    can_mis_mon_ext: Option<String> => "m:CanMisMonExt",
    opcionales: Option<ArrayOfOpcional> => "m:Opcionales",
    items: Option<ArrayOfItem> => "m:Items",
    cbtes_asoc: Option<ArrayOfCbteAsoc> => "m:CbtesAsoc",
} []);

record!(BfeGetParamTipoDoc "BFEGetPARAM_Tipo_doc" ["m:auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:auth" => "close"] {

} []);

record!(BfeGetParamTipoDocResponse "BFEGetPARAM_Tipo_docResponse" [] {
    bfe_get_param_tipo_doc_result: Option<BfeResponseTipoDoc> => "m:BFEGetPARAM_Tipo_docResult",
} []);

record!(BfeResponseTipoDoc "BFEResponse_Tipo_doc" [] {
    bfe_result_get: Option<ArrayOfClsBfeResponseTipoDoc> => "m:BFEResultGet",
    bfe_err: Option<ClsBfeErr> => "m:BFEErr",
    bfe_events: Option<ClsBfeEvents> => "m:BFEEvents",
} []);

record!(ArrayOfClsBfeResponseTipoDoc "ArrayOfClsBFEResponse_Tipo_doc" [] {
    cls_bfe_response_tipo_doc: Vec<crate::Nillable<ClsBfeResponseTipoDoc>> => "m:ClsBFEResponse_Tipo_doc",
} []);

record!(ClsBfeResponseTipoDoc "ClsBFEResponse_Tipo_doc" [] {
    doc_id: i16 => "m:Doc_Id",
    doc_ds: Option<String> => "m:Doc_Ds",
    doc_vig_desde: Option<String> => "m:Doc_vig_desde",
    doc_vig_hasta: Option<String> => "m:Doc_vig_hasta",
} []);

record!(BfeGetParamTipoIva "BFEGetPARAM_Tipo_IVA" ["m:auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:auth" => "close"] {

} []);

record!(BfeGetParamTipoIvaResponse "BFEGetPARAM_Tipo_IVAResponse" [] {
    bfe_get_param_tipo_iva_result: Option<BfeResponseTipoIva> => "m:BFEGetPARAM_Tipo_IVAResult",
} []);

record!(BfeResponseTipoIva "BFEResponse_Tipo_IVA" [] {
    bfe_result_get: Option<ArrayOfClsBfeResponseTipoIva> => "m:BFEResultGet",
    bfe_err: Option<ClsBfeErr> => "m:BFEErr",
    bfe_events: Option<ClsBfeEvents> => "m:BFEEvents",
} []);

record!(ArrayOfClsBfeResponseTipoIva "ArrayOfClsBFEResponse_Tipo_IVA" [] {
    cls_bfe_response_tipo_iva: Vec<crate::Nillable<ClsBfeResponseTipoIva>> => "m:ClsBFEResponse_Tipo_IVA",
} []);

record!(ClsBfeResponseTipoIva "ClsBFEResponse_Tipo_IVA" [] {
    iva_id: i16 => "m:IVA_Id",
    iva_ds: Option<String> => "m:IVA_Ds",
    iva_vig_desde: Option<String> => "m:IVA_vig_desde",
    iva_vig_hasta: Option<String> => "m:IVA_vig_hasta",
} []);

record!(BfeGetParamTipoOpc "BFEGetPARAM_Tipo_Opc" ["m:auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:auth" => "close"] {

} []);

record!(BfeGetParamTipoOpcResponse "BFEGetPARAM_Tipo_OpcResponse" [] {
    bfe_get_param_tipo_opc_result: Option<BfeResponseOpc> => "m:BFEGetPARAM_Tipo_OpcResult",
} []);

record!(BfeResponseOpc "BFEResponse_Opc" [] {
    bfe_result_get: Option<ArrayOfClsBfeResponseOpc> => "m:BFEResultGet",
    bfe_err: Option<ClsBfeErr> => "m:BFEErr",
    bfe_events: Option<ClsBfeEvents> => "m:BFEEvents",
} []);

record!(ArrayOfClsBfeResponseOpc "ArrayOfClsBFEResponse_Opc" [] {
    cls_bfe_response_opc: Vec<crate::Nillable<ClsBfeResponseOpc>> => "m:ClsBFEResponse_Opc",
} []);

record!(ClsBfeResponseOpc "ClsBFEResponse_Opc" [] {
    opc_id: Option<String> => "m:Opc_Id",
    opc_ds: Option<String> => "m:Opc_Ds",
    opc_vig_desde: Option<String> => "m:Opc_vig_desde",
    opc_vig_hasta: Option<String> => "m:Opc_vig_hasta",
} []);

record!(BfeGetParamZonas "BFEGetPARAM_Zonas" ["m:auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:auth" => "close"] {

} []);

record!(BfeGetParamZonasResponse "BFEGetPARAM_ZonasResponse" [] {
    bfe_get_param_zonas_result: Option<BfeResponseZon> => "m:BFEGetPARAM_ZonasResult",
} []);

record!(BfeResponseZon "BFEResponse_Zon" [] {
    bfe_result_get: Option<ArrayOfClsBfeResponseZon> => "m:BFEResultGet",
    bfe_err: Option<ClsBfeErr> => "m:BFEErr",
    bfe_events: Option<ClsBfeEvents> => "m:BFEEvents",
} []);

record!(ArrayOfClsBfeResponseZon "ArrayOfClsBFEResponse_Zon" [] {
    cls_bfe_response_zon: Vec<crate::Nillable<ClsBfeResponseZon>> => "m:ClsBFEResponse_Zon",
} []);

record!(ClsBfeResponseZon "ClsBFEResponse_Zon" [] {
    zon_id: i16 => "m:Zon_Id",
    zon_ds: Option<String> => "m:Zon_Ds",
    zon_vig_desde: Option<String> => "m:Zon_vig_desde",
    zon_vig_hasta: Option<String> => "m:Zon_vig_hasta",
} []);

record!(BfeGetParamTipoCbte "BFEGetPARAM_Tipo_Cbte" ["m:auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:auth" => "close"] {

} []);

record!(BfeGetParamTipoCbteResponse "BFEGetPARAM_Tipo_CbteResponse" [] {
    bfe_get_param_tipo_cbte_result: Option<BfeResponseTipoCbte> => "m:BFEGetPARAM_Tipo_CbteResult",
} []);

record!(BfeResponseTipoCbte "BFEResponse_Tipo_Cbte" [] {
    bfe_result_get: Option<ArrayOfClsBfeResponseTipoCbte> => "m:BFEResultGet",
    bfe_err: Option<ClsBfeErr> => "m:BFEErr",
    bfe_events: Option<ClsBfeEvents> => "m:BFEEvents",
} []);

record!(ArrayOfClsBfeResponseTipoCbte "ArrayOfClsBFEResponse_Tipo_Cbte" [] {
    cls_bfe_response_tipo_cbte: Vec<crate::Nillable<ClsBfeResponseTipoCbte>> => "m:ClsBFEResponse_Tipo_Cbte",
} []);

record!(ClsBfeResponseTipoCbte "ClsBFEResponse_Tipo_Cbte" [] {
    cbte_id: i16 => "m:Cbte_Id",
    cbte_ds: Option<String> => "m:Cbte_Ds",
    cbte_vig_desde: Option<String> => "m:Cbte_vig_desde",
    cbte_vig_hasta: Option<String> => "m:Cbte_vig_hasta",
} []);

record!(BfeGetParamUMed "BFEGetPARAM_UMed" ["m:auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:auth" => "close"] {

} []);

record!(BfeGetParamUMedResponse "BFEGetPARAM_UMedResponse" [] {
    bfe_get_param_u_med_result: Option<BfeResponseUmed> => "m:BFEGetPARAM_UMedResult",
} []);

record!(BfeResponseUmed "BFEResponse_Umed" [] {
    bfe_result_get: Option<ArrayOfClsBfeResponseUMed> => "m:BFEResultGet",
    bfe_err: Option<ClsBfeErr> => "m:BFEErr",
    bfe_events: Option<ClsBfeEvents> => "m:BFEEvents",
} []);

record!(ArrayOfClsBfeResponseUMed "ArrayOfClsBFEResponse_UMed" [] {
    cls_bfe_response_u_med: Vec<crate::Nillable<ClsBfeResponseUMed>> => "m:ClsBFEResponse_UMed",
} []);

record!(ClsBfeResponseUMed "ClsBFEResponse_UMed" [] {
    umed_id: i16 => "m:Umed_Id",
    umed_ds: Option<String> => "m:Umed_Ds",
    umed_vig_desde: Option<String> => "m:Umed_vig_desde",
    umed_vig_hasta: Option<String> => "m:Umed_vig_hasta",
} []);

record!(BfeGetParamNcm "BFEGetPARAM_NCM" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(BfeGetParamNcmResponse "BFEGetPARAM_NCMResponse" [] {
    bfe_get_param_ncm_result: Option<BfeResponseNcm> => "m:BFEGetPARAM_NCMResult",
} []);

record!(BfeResponseNcm "BFEResponse_NCM" [] {
    bfe_result_get: Option<ArrayOfClsBfeResponseNcm> => "m:BFEResultGet",
    bfe_err: Option<ClsBfeErr> => "m:BFEErr",
    bfe_events: Option<ClsBfeEvents> => "m:BFEEvents",
} []);

record!(ArrayOfClsBfeResponseNcm "ArrayOfClsBFEResponse_NCM" [] {
    cls_bfe_response_ncm: Vec<crate::Nillable<ClsBfeResponseNcm>> => "m:ClsBFEResponse_NCM",
} []);

record!(ClsBfeResponseNcm "ClsBFEResponse_NCM" [] {
    ncm_codigo: Option<String> => "m:NCM_Codigo",
    ncm_ds: Option<String> => "m:NCM_Ds",
    ncm_nota: Option<String> => "m:NCM_Nota",
    ncm_vig_desde: Option<String> => "m:NCM_vig_desde",
    ncm_vig_hasta: Option<String> => "m:NCM_vig_hasta",
} []);

record!(BfeGetParamMon "BFEGetPARAM_MON" ["m:auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:auth" => "close"] {

} []);

record!(BfeGetParamMonResponse "BFEGetPARAM_MONResponse" [] {
    bfe_get_param_mon_result: Option<BfeResponseMon> => "m:BFEGetPARAM_MONResult",
} []);

record!(BfeResponseMon "BFEResponse_Mon" [] {
    bfe_result_get: Option<ArrayOfClsBfeResponseMon> => "m:BFEResultGet",
    bfe_err: Option<ClsBfeErr> => "m:BFEErr",
    bfe_events: Option<ClsBfeEvents> => "m:BFEEvents",
} []);

record!(ArrayOfClsBfeResponseMon "ArrayOfClsBFEResponse_Mon" [] {
    cls_bfe_response_mon: Vec<crate::Nillable<ClsBfeResponseMon>> => "m:ClsBFEResponse_Mon",
} []);

record!(ClsBfeResponseMon "ClsBFEResponse_Mon" [] {
    mon_id: Option<String> => "m:Mon_Id",
    mon_ds: Option<String> => "m:Mon_Ds",
    mon_vig_desde: Option<String> => "m:Mon_vig_desde",
    mon_vig_hasta: Option<String> => "m:Mon_vig_hasta",
} []);

record!(BfeGetLastCmp "BFEGetLast_CMP" [] {
    auth: ClsBfeLastCmp => "m:Auth",
} []);

record!(ClsBfeLastCmp "ClsBFE_LastCMP" ["m:Token" => "token", "m:Sign" => "sign", "m:Cuit" => "cuit"] {
    pto_venta: i32 => "m:Pto_venta",
    tipo_cbte: i16 => "m:Tipo_cbte",
} []);

record!(BfeGetLastCmpResponse "BFEGetLast_CMPResponse" [] {
    bfe_get_last_cmp_result: Option<BfeResponseLastCmp> => "m:BFEGetLast_CMPResult",
} []);

record!(BfeResponseLastCmp "BFEResponseLast_CMP" [] {
    bfe_result_last_cmp: Option<ClsBfeLastCmpResponse> => "m:BFEResult_LastCMP",
    bfe_err: Option<ClsBfeErr> => "m:BFEErr",
    bfe_events: Option<ClsBfeEvents> => "m:BFEEvents",
} []);

record!(ClsBfeLastCmpResponse "ClsBFE_LastCMP_Response" [] {
    cbte_nro: i64 => "m:Cbte_nro",
    cbte_fecha: Option<String> => "m:Cbte_fecha",
} []);

record!(BfeDummy "BFEDummy" [] {

} []);

record!(BfeDummyResponse "BFEDummyResponse" [] {
    bfe_dummy_result: Option<DummyResponse> => "m:BFEDummyResult",
} []);

record!(DummyResponse "DummyResponse" [] {
    app_server: Option<String> => "m:AppServer",
    db_server: Option<String> => "m:DbServer",
    auth_server: Option<String> => "m:AuthServer",
} []);

record!(BfeGetLastId "BFEGetLast_ID" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(BfeGetLastIdResponse "BFEGetLast_IDResponse" [] {
    bfe_get_last_id_result: Option<BfeResponseLastId> => "m:BFEGetLast_IDResult",
} []);

record!(BfeResponseLastId "BFEResponse_LastID" [] {
    bfe_result_get: Option<ClsBfeResponseLastId> => "m:BFEResultGet",
    bfe_err: Option<ClsBfeErr> => "m:BFEErr",
    bfe_events: Option<ClsBfeEvents> => "m:BFEEvents",
} []);

record!(ClsBfeResponseLastId "ClsBFEResponse_LastID" [] {
    id: i64 => "m:Id",
} []);

record!(BfeGetCotizacion "BFEGetCotizacion" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {
    mon_id: Option<String> => "m:MonId",
    fch_cotiz: Option<String> => "m:FchCotiz",
} []);

record!(BfeGetCotizacionResponse "BFEGetCotizacionResponse" [] {
    bfe_get_cotizacion_result: Option<BfeResponseCotizacion> => "m:BFEGetCotizacionResult",
} []);

record!(BfeResponseCotizacion "BFEResponse_Cotizacion" [] {
    bfe_result_get: Option<Cotizacion> => "m:BFEResultGet",
    bfe_err: Option<ClsBfeErr> => "m:BFEErr",
    bfe_events: Option<ClsBfeEvents> => "m:BFEEvents",
} []);

record!(Cotizacion "Cotizacion" [] {
    mon_id: Option<String> => "m:MonId",
    mon_cotiz: crate::Decimal => "m:MonCotiz",
    fch_cotiz: Option<String> => "m:FchCotiz",
} []);

record!(BfeGetParamCondicionIvaReceptor "BFEGetPARAM_CondicionIvaReceptor" ["m:auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:auth" => "close"] {
    clase_cmp: Option<String> => "m:ClaseCmp",
} []);

record!(BfeGetParamCondicionIvaReceptorResponse "BFEGetPARAM_CondicionIvaReceptorResponse" [] {
    bfe_get_param_condicion_iva_receptor_result: Option<BfeResponseCondicionIvaReceptor> => "m:BFEGetPARAM_CondicionIvaReceptorResult",
} []);

record!(BfeResponseCondicionIvaReceptor "BFEResponse_CondicionIvaReceptor" [] {
    bfe_result_get: Option<ArrayOfClsBfeResponseCondicionIvaReceptor> => "m:BFEResultGet",
    bfe_err: Option<ClsBfeErr> => "m:BFEErr",
    bfe_events: Option<ClsBfeEvents> => "m:BFEEvents",
} []);

record!(ArrayOfClsBfeResponseCondicionIvaReceptor "ArrayOfClsBFEResponse_CondicionIvaReceptor" [] {
    cls_bfe_response_condicion_iva_receptor: Vec<crate::Nillable<ClsBfeResponseCondicionIvaReceptor>> => "m:ClsBFEResponse_CondicionIvaReceptor",
} []);

record!(ClsBfeResponseCondicionIvaReceptor "ClsBFEResponse_CondicionIvaReceptor" [] {
    id: i32 => "m:Id",
    desc: Option<String> => "m:Desc",
    cmp_clase: Option<String> => "m:Cmp_Clase",
} []);

operation!(BfeAuthorize => BfeAuthorizeResponse, "BFEAuthorize", "m:BFEAuthorize", "BFEAuthorizeResponse", "http://ar.gov.afip.dif.bfev1/BFEAuthorize", true, true);
operation!(BfeGetCmp => BfeGetCmpResponse, "BFEGetCMP", "m:BFEGetCMP", "BFEGetCMPResponse", "http://ar.gov.afip.dif.bfev1/BFEGetCMP", true, false);
operation!(BfeGetParamTipoDoc => BfeGetParamTipoDocResponse, "BFEGetPARAM_Tipo_doc", "m:BFEGetPARAM_Tipo_doc", "BFEGetPARAM_Tipo_docResponse", "http://ar.gov.afip.dif.bfev1/BFEGetPARAM_Tipo_doc", true, false);
operation!(BfeGetParamTipoIva => BfeGetParamTipoIvaResponse, "BFEGetPARAM_Tipo_IVA", "m:BFEGetPARAM_Tipo_IVA", "BFEGetPARAM_Tipo_IVAResponse", "http://ar.gov.afip.dif.bfev1/BFEGetPARAM_Tipo_IVA", true, false);
operation!(BfeGetParamTipoOpc => BfeGetParamTipoOpcResponse, "BFEGetPARAM_Tipo_Opc", "m:BFEGetPARAM_Tipo_Opc", "BFEGetPARAM_Tipo_OpcResponse", "http://ar.gov.afip.dif.bfev1/BFEGetPARAM_Tipo_Opc", true, false);
operation!(BfeGetParamZonas => BfeGetParamZonasResponse, "BFEGetPARAM_Zonas", "m:BFEGetPARAM_Zonas", "BFEGetPARAM_ZonasResponse", "http://ar.gov.afip.dif.bfev1/BFEGetPARAM_Zonas", true, false);
operation!(BfeGetParamTipoCbte => BfeGetParamTipoCbteResponse, "BFEGetPARAM_Tipo_Cbte", "m:BFEGetPARAM_Tipo_Cbte", "BFEGetPARAM_Tipo_CbteResponse", "http://ar.gov.afip.dif.bfev1/BFEGetPARAM_Tipo_Cbte", true, false);
operation!(BfeGetParamUMed => BfeGetParamUMedResponse, "BFEGetPARAM_UMed", "m:BFEGetPARAM_UMed", "BFEGetPARAM_UMedResponse", "http://ar.gov.afip.dif.bfev1/BFEGetPARAM_UMed", true, false);
operation!(BfeGetParamNcm => BfeGetParamNcmResponse, "BFEGetPARAM_NCM", "m:BFEGetPARAM_NCM", "BFEGetPARAM_NCMResponse", "http://ar.gov.afip.dif.bfev1/BFEGetPARAM_NCM", true, false);
operation!(BfeGetParamMon => BfeGetParamMonResponse, "BFEGetPARAM_MON", "m:BFEGetPARAM_MON", "BFEGetPARAM_MONResponse", "http://ar.gov.afip.dif.bfev1/BFEGetPARAM_MON", true, false);
operation!(BfeGetLastCmp => BfeGetLastCmpResponse, "BFEGetLast_CMP", "m:BFEGetLast_CMP", "BFEGetLast_CMPResponse", "http://ar.gov.afip.dif.bfev1/BFEGetLast_CMP", true, false);
operation!(BfeDummy => BfeDummyResponse, "BFEDummy", "m:BFEDummy", "BFEDummyResponse", "http://ar.gov.afip.dif.bfev1/BFEDummy", false, false);
operation!(BfeGetLastId => BfeGetLastIdResponse, "BFEGetLast_ID", "m:BFEGetLast_ID", "BFEGetLast_IDResponse", "http://ar.gov.afip.dif.bfev1/BFEGetLast_ID", true, false);
operation!(BfeGetCotizacion => BfeGetCotizacionResponse, "BFEGetCotizacion", "m:BFEGetCotizacion", "BFEGetCotizacionResponse", "http://ar.gov.afip.dif.bfev1/BFEGetCotizacion", true, false);
operation!(BfeGetParamCondicionIvaReceptor => BfeGetParamCondicionIvaReceptorResponse, "BFEGetPARAM_CondicionIvaReceptor", "m:BFEGetPARAM_CondicionIvaReceptor", "BFEGetPARAM_CondicionIvaReceptorResponse", "http://ar.gov.afip.dif.bfev1/BFEGetPARAM_CondicionIvaReceptor", true, false);
