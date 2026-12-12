//! Typed wsseg requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wsseg",
    namespace: "http://ar.gov.afip.dif.seg/",
    sandbox: "https://wswhomo.afip.gov.ar/wsseg/service.asmx",
    production: "https://servicios1.afip.gov.ar/wsseg/service.asmx",
    ticket: "wsseg",
    extra_namespaces: "",
    soap12: false,
};

record!(SegAuthorize "SEGAuthorize" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {
    cmp: Option<ClsSegRequest> => "m:Cmp",
} []);

record!(ClsSegRequest "ClsSEGRequest" [] {
    id: i64 => "m:Id",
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
    imp_moneda_ctz: Option<crate::Decimal> => "m:Imp_moneda_ctz",
    imp_otrib_prov: crate::Decimal => "m:Imp_otrib_prov",
    fecha_cbte: Option<String> => "m:Fecha_cbte",
    can_mis_mon_ext: Option<String> => "m:CanMisMonExt",
    condicion_iva_receptor_id: Option<i32> => "m:CondicionIVAReceptorId",
    items: Option<ArrayOfItem> => "m:Items",
} []);

record!(ArrayOfItem "ArrayOfItem" [] {
    item: Vec<crate::Nillable<Item>> => "m:Item",
} []);

record!(Item "Item" [] {
    poliza: Option<String> => "m:Poliza",
    endoso: Option<String> => "m:Endoso",
    ds: Option<String> => "m:Ds",
    qty: crate::Decimal => "m:Qty",
    precio_uni: crate::Decimal => "m:Precio_uni",
    imp_bonif: crate::Decimal => "m:Imp_bonif",
    imp_total: crate::Decimal => "m:Imp_total",
    imp_valor_aseg: crate::Decimal => "m:Imp_valor_aseg",
    imp_moneda_vaseg: Option<String> => "m:Imp_moneda_vaseg",
    iva_id: i16 => "m:Iva_id",
} []);

record!(SegAuthorizeResponse "SEGAuthorizeResponse" [] {
    seg_authorize_result: Option<SegResponseAuthorize> => "m:SEGAuthorizeResult",
} []);

record!(SegResponseAuthorize "SEGResponseAuthorize" [] {
    seg_result_auth: Option<ClsSegOutAuthorize> => "m:SEGResultAuth",
    seg_err: Option<ClsSegErr> => "m:SEGErr",
    seg_events: Option<ClsSegEvents> => "m:SEGEvents",
} []);

record!(ClsSegOutAuthorize "ClsSEGOutAuthorize" [] {
    id: i64 => "m:Id",
    cuit: i64 => "m:Cuit",
    cae: Option<String> => "m:Cae",
    fch_venc_cae: Option<String> => "m:Fch_venc_Cae",
    fch_cbte: Option<String> => "m:Fch_cbte",
    resultado: Option<String> => "m:Resultado",
    reproceso: Option<String> => "m:Reproceso",
    obs: Option<String> => "m:Obs",
} []);

record!(ClsSegErr "ClsSEGErr" [] {
    err_code: i32 => "m:ErrCode",
    err_msg: Option<String> => "m:ErrMsg",
} []);

record!(ClsSegEvents "ClsSEGEvents" [] {
    event_code: i32 => "m:EventCode",
    event_msg: Option<String> => "m:EventMsg",
} []);

record!(SegGetCmp "SEGGetCMP" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {
    cmp: Option<ClsSegGetCmp> => "m:Cmp",
} []);

record!(ClsSegGetCmp "ClsSEGGetCMP" [] {
    tipo_cbte: i16 => "m:Tipo_cbte",
    punto_vta: i32 => "m:Punto_vta",
    cbte_nro: i64 => "m:Cbte_nro",
} []);

record!(SegGetCmpResponse "SEGGetCMPResponse" [] {
    seg_get_cmp_result: Option<SegGetCmpResponseData> => "m:SEGGetCMPResult",
} []);

record!(SegGetCmpResponseData "SEGGetCMPResponse" [] {
    seg_result_get: Option<ClsSegGetCmpr> => "m:SEGResultGet",
    seg_err: Option<ClsSegErr> => "m:SEGErr",
    seg_events: Option<ClsSegEvents> => "m:SEGEvents",
} []);

record!(ClsSegGetCmpr "ClsSEGGetCMPR" [] {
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
    imp_otrib_prov: crate::Decimal => "m:Imp_otrib_prov",
    fecha_cbte_orig: Option<String> => "m:Fecha_cbte_orig",
    fecha_cbte_cae: Option<String> => "m:Fecha_cbte_cae",
    fch_venc_cae: Option<String> => "m:Fch_venc_Cae",
    cae: Option<String> => "m:Cae",
    resultado: Option<String> => "m:Resultado",
    obs: Option<String> => "m:Obs",
    can_mis_mon_ext: Option<String> => "m:CanMisMonExt",
    condicion_iva_receptor_id: Option<i32> => "m:CondicionIVAReceptorId",
    items: Option<ArrayOfItem> => "m:Items",
} []);

record!(SegGetParamTipoDoc "SEGGetPARAM_Tipo_doc" ["m:auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:auth" => "close"] {

} []);

record!(SegGetParamTipoDocResponse "SEGGetPARAM_Tipo_docResponse" [] {
    seg_get_param_tipo_doc_result: Option<SegResponseTipoDoc> => "m:SEGGetPARAM_Tipo_docResult",
} []);

record!(SegResponseTipoDoc "SEGResponse_Tipo_doc" [] {
    seg_result_get: Option<ArrayOfClsSegResponseTipoDoc> => "m:SEGResultGet",
    seg_err: Option<ClsSegErr> => "m:SEGErr",
    seg_events: Option<ClsSegEvents> => "m:SEGEvents",
} []);

record!(ArrayOfClsSegResponseTipoDoc "ArrayOfClsSEGResponse_Tipo_doc" [] {
    cls_seg_response_tipo_doc: Vec<crate::Nillable<ClsSegResponseTipoDoc>> => "m:ClsSEGResponse_Tipo_doc",
} []);

record!(ClsSegResponseTipoDoc "ClsSEGResponse_Tipo_doc" [] {
    doc_id: i16 => "m:Doc_Id",
    doc_ds: Option<String> => "m:Doc_Ds",
    doc_vig_desde: Option<String> => "m:Doc_vig_desde",
    doc_vig_hasta: Option<String> => "m:Doc_vig_hasta",
} []);

record!(SegGetParamTipoIva "SEGGetPARAM_Tipo_IVA" ["m:auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:auth" => "close"] {

} []);

record!(SegGetParamTipoIvaResponse "SEGGetPARAM_Tipo_IVAResponse" [] {
    seg_get_param_tipo_iva_result: Option<SegResponseTipoIva> => "m:SEGGetPARAM_Tipo_IVAResult",
} []);

record!(SegResponseTipoIva "SEGResponse_Tipo_IVA" [] {
    seg_result_get: Option<ArrayOfClsSegResponseTipoIva> => "m:SEGResultGet",
    seg_err: Option<ClsSegErr> => "m:SEGErr",
    seg_events: Option<ClsSegEvents> => "m:SEGEvents",
} []);

record!(ArrayOfClsSegResponseTipoIva "ArrayOfClsSEGResponse_Tipo_IVA" [] {
    cls_seg_response_tipo_iva: Vec<crate::Nillable<ClsSegResponseTipoIva>> => "m:ClsSEGResponse_Tipo_IVA",
} []);

record!(ClsSegResponseTipoIva "ClsSEGResponse_Tipo_IVA" [] {
    iva_id: i16 => "m:IVA_Id",
    iva_ds: Option<String> => "m:IVA_Ds",
    iva_vig_desde: Option<String> => "m:IVA_vig_desde",
    iva_vig_hasta: Option<String> => "m:IVA_vig_hasta",
} []);

record!(SegGetParamTipoCbte "SEGGetPARAM_Tipo_Cbte" ["m:auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:auth" => "close"] {

} []);

record!(SegGetParamTipoCbteResponse "SEGGetPARAM_Tipo_CbteResponse" [] {
    seg_get_param_tipo_cbte_result: Option<SegResponseTipoCbte> => "m:SEGGetPARAM_Tipo_CbteResult",
} []);

record!(SegResponseTipoCbte "SEGResponse_Tipo_Cbte" [] {
    seg_result_get: Option<ArrayOfClsSegResponseTipoCbte> => "m:SEGResultGet",
    seg_err: Option<ClsSegErr> => "m:SEGErr",
    seg_events: Option<ClsSegEvents> => "m:SEGEvents",
} []);

record!(ArrayOfClsSegResponseTipoCbte "ArrayOfClsSEGResponse_Tipo_Cbte" [] {
    cls_seg_response_tipo_cbte: Vec<crate::Nillable<ClsSegResponseTipoCbte>> => "m:ClsSEGResponse_Tipo_Cbte",
} []);

record!(ClsSegResponseTipoCbte "ClsSEGResponse_Tipo_Cbte" [] {
    cbte_id: i16 => "m:Cbte_Id",
    cbte_ds: Option<String> => "m:Cbte_Ds",
    cbte_vig_desde: Option<String> => "m:Cbte_vig_desde",
    cbte_vig_hasta: Option<String> => "m:Cbte_vig_hasta",
} []);

record!(SegGetParamMon "SEGGetPARAM_MON" ["m:auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:auth" => "close"] {

} []);

record!(SegGetParamMonResponse "SEGGetPARAM_MONResponse" [] {
    seg_get_param_mon_result: Option<SegResponseMon> => "m:SEGGetPARAM_MONResult",
} []);

record!(SegResponseMon "SEGResponse_Mon" [] {
    seg_result_get: Option<ArrayOfClsSegResponseMon> => "m:SEGResultGet",
    seg_err: Option<ClsSegErr> => "m:SEGErr",
    seg_events: Option<ClsSegEvents> => "m:SEGEvents",
} []);

record!(ArrayOfClsSegResponseMon "ArrayOfClsSEGResponse_Mon" [] {
    cls_seg_response_mon: Vec<crate::Nillable<ClsSegResponseMon>> => "m:ClsSEGResponse_Mon",
} []);

record!(ClsSegResponseMon "ClsSEGResponse_Mon" [] {
    mon_id: Option<String> => "m:Mon_Id",
    mon_ds: Option<String> => "m:Mon_Ds",
    mon_vig_desde: Option<String> => "m:Mon_vig_desde",
    mon_vig_hasta: Option<String> => "m:Mon_vig_hasta",
} []);

record!(SegGetParamCtz "SEGGetPARAM_Ctz" ["m:auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:auth" => "close"] {
    mon_id: Option<String> => "m:MonId",
    fch_cotiz: Option<String> => "m:FchCotiz",
} []);

record!(SegGetParamCtzResponse "SEGGetPARAM_CtzResponse" [] {
    seg_get_param_ctz_result: Option<SegResponseCtz> => "m:SEGGetPARAM_CtzResult",
} []);

record!(SegResponseCtz "SEGResponse_Ctz" [] {
    seg_result_get: Option<ClsSegResponseCtz> => "m:SEGResultGet",
    seg_err: Option<ClsSegErr> => "m:SEGErr",
    seg_events: Option<ClsSegEvents> => "m:SEGEvents",
} []);

record!(ClsSegResponseCtz "ClsSEGResponse_Ctz" [] {
    mon_id: Option<String> => "m:MonId",
    mon_cotiz: crate::Decimal => "m:MonCotiz",
    fch_cotiz: Option<String> => "m:FchCotiz",
} []);

record!(SegGetLastCmp "SEGGetLast_CMP" [] {
    auth: ClsSegLastCmp => "m:Auth",
} []);

record!(ClsSegLastCmp "ClsSEG_LastCMP" ["m:Token" => "token", "m:Sign" => "sign", "m:Cuit" => "cuit"] {
    pto_venta: i32 => "m:Pto_venta",
    tipo_cbte: i16 => "m:Tipo_cbte",
} []);

record!(SegGetLastCmpResponse "SEGGetLast_CMPResponse" [] {
    seg_get_last_cmp_result: Option<SegResponseLastCmp> => "m:SEGGetLast_CMPResult",
} []);

record!(SegResponseLastCmp "SEGResponseLast_CMP" [] {
    seg_result_last_cmp: Option<ClsSegLastCmpResponse> => "m:SEGResult_LastCMP",
    seg_err: Option<ClsSegErr> => "m:SEGErr",
    seg_events: Option<ClsSegEvents> => "m:SEGEvents",
} []);

record!(ClsSegLastCmpResponse "ClsSEG_LastCMP_Response" [] {
    cbte_nro: i64 => "m:Cbte_nro",
    cbte_fecha: Option<String> => "m:Cbte_fecha",
} []);

record!(SegDummy "SEGDummy" [] {

} []);

record!(SegDummyResponse "SEGDummyResponse" [] {
    seg_dummy_result: Option<DummyResponse> => "m:SEGDummyResult",
} []);

record!(DummyResponse "DummyResponse" [] {
    app_server: Option<String> => "m:AppServer",
    db_server: Option<String> => "m:DbServer",
    auth_server: Option<String> => "m:AuthServer",
} []);

record!(SegGetLastId "SEGGetLast_ID" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(SegGetLastIdResponse "SEGGetLast_IDResponse" [] {
    seg_get_last_id_result: Option<SegResponseLastId> => "m:SEGGetLast_IDResult",
} []);

record!(SegResponseLastId "SEGResponse_LastID" [] {
    seg_result_get: Option<ClsSegResponseLastId> => "m:SEGResultGet",
    seg_err: Option<ClsSegErr> => "m:SEGErr",
    seg_events: Option<ClsSegEvents> => "m:SEGEvents",
} []);

record!(ClsSegResponseLastId "ClsSEGResponse_LastID" [] {
    id: i64 => "m:Id",
} []);

record!(SegGetCondicionIvaReceptor "SEGGetCondicionIvaReceptor" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {
    clase_cmp: Option<String> => "m:ClaseCmp",
} []);

record!(SegGetCondicionIvaReceptorResponse "SEGGetCondicionIvaReceptorResponse" [] {
    seg_get_condicion_iva_receptor_result: Option<SegResponseCondicionIvaReceptor> => "m:SEGGetCondicionIvaReceptorResult",
} []);

record!(SegResponseCondicionIvaReceptor "SEGResponse_CondicionIvaReceptor" [] {
    seg_result_get: Option<ArrayOfClsSegResponseCondicionIvaReceptor> => "m:SEGResultGet",
    seg_err: Option<ClsSegErr> => "m:SEGErr",
    seg_events: Option<ClsSegEvents> => "m:SEGEvents",
} []);

record!(ArrayOfClsSegResponseCondicionIvaReceptor "ArrayOfClsSEGResponse_CondicionIvaReceptor" [] {
    cls_seg_response_condicion_iva_receptor: Vec<crate::Nillable<ClsSegResponseCondicionIvaReceptor>> => "m:ClsSEGResponse_CondicionIvaReceptor",
} []);

record!(ClsSegResponseCondicionIvaReceptor "ClsSEGResponse_CondicionIvaReceptor" [] {
    id: i32 => "m:Id",
    desc: Option<String> => "m:Desc",
    cmp_clase: Option<String> => "m:Cmp_Clase",
} []);

operation!(SegAuthorize => SegAuthorizeResponse, "SEGAuthorize", "m:SEGAuthorize", "SEGAuthorizeResponse", "http://ar.gov.afip.dif.seg/SEGAuthorize", true, true);
operation!(SegGetCmp => SegGetCmpResponse, "SEGGetCMP", "m:SEGGetCMP", "SEGGetCMPResponse", "http://ar.gov.afip.dif.seg/SEGGetCMP", true, false);
operation!(SegGetParamTipoDoc => SegGetParamTipoDocResponse, "SEGGetPARAM_Tipo_doc", "m:SEGGetPARAM_Tipo_doc", "SEGGetPARAM_Tipo_docResponse", "http://ar.gov.afip.dif.seg/SEGGetPARAM_Tipo_doc", true, false);
operation!(SegGetParamTipoIva => SegGetParamTipoIvaResponse, "SEGGetPARAM_Tipo_IVA", "m:SEGGetPARAM_Tipo_IVA", "SEGGetPARAM_Tipo_IVAResponse", "http://ar.gov.afip.dif.seg/SEGGetPARAM_Tipo_IVA", true, false);
operation!(SegGetParamTipoCbte => SegGetParamTipoCbteResponse, "SEGGetPARAM_Tipo_Cbte", "m:SEGGetPARAM_Tipo_Cbte", "SEGGetPARAM_Tipo_CbteResponse", "http://ar.gov.afip.dif.seg/SEGGetPARAM_Tipo_Cbte", true, false);
operation!(SegGetParamMon => SegGetParamMonResponse, "SEGGetPARAM_MON", "m:SEGGetPARAM_MON", "SEGGetPARAM_MONResponse", "http://ar.gov.afip.dif.seg/SEGGetPARAM_MON", true, false);
operation!(SegGetParamCtz => SegGetParamCtzResponse, "SEGGetPARAM_Ctz", "m:SEGGetPARAM_Ctz", "SEGGetPARAM_CtzResponse", "http://ar.gov.afip.dif.seg/SEGGetPARAM_Ctz", true, false);
operation!(SegGetLastCmp => SegGetLastCmpResponse, "SEGGetLast_CMP", "m:SEGGetLast_CMP", "SEGGetLast_CMPResponse", "http://ar.gov.afip.dif.seg/SEGGetLast_CMP", true, false);
operation!(SegDummy => SegDummyResponse, "SEGDummy", "m:SEGDummy", "SEGDummyResponse", "http://ar.gov.afip.dif.seg/SEGDummy", false, false);
operation!(SegGetLastId => SegGetLastIdResponse, "SEGGetLast_ID", "m:SEGGetLast_ID", "SEGGetLast_IDResponse", "http://ar.gov.afip.dif.seg/SEGGetLast_ID", true, false);
operation!(SegGetCondicionIvaReceptor => SegGetCondicionIvaReceptorResponse, "SEGGetCondicionIvaReceptor", "m:SEGGetCondicionIvaReceptor", "SEGGetCondicionIvaReceptorResponse", "http://ar.gov.afip.dif.seg/SEGGetCondicionIvaReceptor", true, false);
