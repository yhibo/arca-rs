//! Typed wsfexv1 requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wsfexv1",
    namespace: "http://ar.gov.afip.dif.fexv1/",
    sandbox: "https://wswhomo.afip.gov.ar/wsfexv1/service.asmx",
    production: "https://servicios1.afip.gov.ar/wsfexv1/service.asmx",
    ticket: "wsfex",
    extra_namespaces: "",
    soap12: false,
};

record!(FexAuthorize "FEXAuthorize" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {
    cmp: Option<ClsFexRequest> => "m:Cmp",
} []);

record!(ClsFexRequest "ClsFEXRequest" [] {
    id: i64 => "m:Id",
    fecha_cbte: Option<String> => "m:Fecha_cbte",
    cbte_tipo: i16 => "m:Cbte_Tipo",
    punto_vta: i32 => "m:Punto_vta",
    cbte_nro: i64 => "m:Cbte_nro",
    tipo_expo: i16 => "m:Tipo_expo",
    permiso_existente: Option<String> => "m:Permiso_existente",
    permisos: Option<ArrayOfPermiso> => "m:Permisos",
    dst_cmp: i16 => "m:Dst_cmp",
    cliente: Option<String> => "m:Cliente",
    cuit_pais_cliente: i64 => "m:Cuit_pais_cliente",
    domicilio_cliente: Option<String> => "m:Domicilio_cliente",
    id_impositivo: Option<String> => "m:Id_impositivo",
    moneda_id: Option<String> => "m:Moneda_Id",
    moneda_ctz: Option<crate::FixedDecimal> => "m:Moneda_ctz",
    can_mis_mon_ext: Option<String> => "m:CanMisMonExt",
    obs_comerciales: Option<String> => "m:Obs_comerciales",
    imp_total: crate::FixedDecimal => "m:Imp_total",
    obs: Option<String> => "m:Obs",
    cmps_asoc: Option<ArrayOfCmpAsoc> => "m:Cmps_asoc",
    forma_pago: Option<String> => "m:Forma_pago",
    incoterms: Option<String> => "m:Incoterms",
    incoterms_ds: Option<String> => "m:Incoterms_Ds",
    idioma_cbte: i16 => "m:Idioma_cbte",
    items: Option<ArrayOfItem> => "m:Items",
    opcionales: Option<ArrayOfOpcional> => "m:Opcionales",
    fecha_pago: Option<String> => "m:Fecha_pago",
    actividades: Option<ArrayOfActividad> => "m:Actividades",
} []);

record!(ArrayOfPermiso "ArrayOfPermiso" [] {
    permiso: Vec<crate::Nillable<Permiso>> => "m:Permiso",
} []);

record!(Permiso "Permiso" [] {
    id_permiso: Option<String> => "m:Id_permiso",
    dst_merc: i32 => "m:Dst_merc",
} []);

record!(ArrayOfCmpAsoc "ArrayOfCmp_asoc" [] {
    cmp_asoc: Vec<crate::Nillable<CmpAsoc>> => "m:Cmp_asoc",
} []);

record!(CmpAsoc "Cmp_asoc" [] {
    cbte_tipo: i16 => "m:Cbte_tipo",
    cbte_punto_vta: i32 => "m:Cbte_punto_vta",
    cbte_nro: i64 => "m:Cbte_nro",
    cbte_cuit: i64 => "m:Cbte_cuit",
} []);

record!(ArrayOfItem "ArrayOfItem" [] {
    item: Vec<crate::Nillable<Item>> => "m:Item",
} []);

record!(Item "Item" [] {
    pro_codigo: Option<String> => "m:Pro_codigo",
    pro_ds: Option<String> => "m:Pro_ds",
    pro_qty: crate::FixedDecimal => "m:Pro_qty",
    pro_umed: i32 => "m:Pro_umed",
    pro_precio_uni: crate::FixedDecimal => "m:Pro_precio_uni",
    pro_bonificacion: crate::FixedDecimal => "m:Pro_bonificacion",
    pro_total_item: crate::FixedDecimal => "m:Pro_total_item",
} []);

record!(ArrayOfOpcional "ArrayOfOpcional" [] {
    opcional: Vec<crate::Nillable<Opcional>> => "m:Opcional",
} []);

record!(Opcional "Opcional" [] {
    id: Option<String> => "m:Id",
    valor: Option<String> => "m:Valor",
} []);

record!(ArrayOfActividad "ArrayOfActividad" [] {
    actividad: Vec<crate::Nillable<Actividad>> => "m:Actividad",
} []);

record!(Actividad "Actividad" [] {
    id: i64 => "m:Id",
} []);

record!(FexAuthorizeResponse "FEXAuthorizeResponse" [] {
    fex_authorize_result: Option<FexResponseAuthorize> => "m:FEXAuthorizeResult",
} []);

record!(FexResponseAuthorize "FEXResponseAuthorize" [] {
    fex_result_auth: Option<ClsFexOutAuthorize> => "m:FEXResultAuth",
    fex_err: Option<ClsFexErr> => "m:FEXErr",
    fex_events: Option<ClsFexEvents> => "m:FEXEvents",
} []);

record!(ClsFexOutAuthorize "ClsFEXOutAuthorize" [] {
    id: i64 => "m:Id",
    cuit: i64 => "m:Cuit",
    cbte_tipo: i16 => "m:Cbte_tipo",
    punto_vta: i32 => "m:Punto_vta",
    cbte_nro: i64 => "m:Cbte_nro",
    cae: Option<String> => "m:Cae",
    fch_venc_cae: Option<String> => "m:Fch_venc_Cae",
    fch_cbte: Option<String> => "m:Fch_cbte",
    resultado: Option<String> => "m:Resultado",
    reproceso: Option<String> => "m:Reproceso",
    motivos_obs: Option<String> => "m:Motivos_Obs",
} []);

record!(ClsFexErr "ClsFEXErr" [] {
    err_code: i32 => "m:ErrCode",
    err_msg: Option<String> => "m:ErrMsg",
} []);

record!(ClsFexEvents "ClsFEXEvents" [] {
    event_code: i32 => "m:EventCode",
    event_msg: Option<String> => "m:EventMsg",
} []);

record!(FexGetCmp "FEXGetCMP" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {
    cmp: Option<ClsFexGetCmp> => "m:Cmp",
} []);

record!(ClsFexGetCmp "ClsFEXGetCMP" [] {
    cbte_tipo: i16 => "m:Cbte_tipo",
    punto_vta: i32 => "m:Punto_vta",
    cbte_nro: i64 => "m:Cbte_nro",
} []);

record!(FexGetCmpResponse "FEXGetCMPResponse" [] {
    fex_get_cmp_result: Option<FexGetCmpResponseData> => "m:FEXGetCMPResult",
} []);

record!(FexGetCmpResponseData "FEXGetCMPResponse" [] {
    fex_result_get: Option<ClsFexGetCmpr> => "m:FEXResultGet",
    fex_err: Option<ClsFexErr> => "m:FEXErr",
    fex_events: Option<ClsFexEvents> => "m:FEXEvents",
} []);

record!(ClsFexGetCmpr "ClsFEXGetCMPR" [] {
    id: i64 => "m:Id",
    fecha_cbte: Option<String> => "m:Fecha_cbte",
    cbte_tipo: i16 => "m:Cbte_tipo",
    punto_vta: i32 => "m:Punto_vta",
    cbte_nro: i64 => "m:Cbte_nro",
    tipo_expo: i16 => "m:Tipo_expo",
    permiso_existente: Option<String> => "m:Permiso_existente",
    permisos: Option<ArrayOfPermiso> => "m:Permisos",
    dst_cmp: i16 => "m:Dst_cmp",
    cliente: Option<String> => "m:Cliente",
    cuit_pais_cliente: i64 => "m:Cuit_pais_cliente",
    domicilio_cliente: Option<String> => "m:Domicilio_cliente",
    id_impositivo: Option<String> => "m:Id_impositivo",
    moneda_id: Option<String> => "m:Moneda_Id",
    moneda_ctz: crate::FixedDecimal => "m:Moneda_ctz",
    can_mis_mon_ext: Option<String> => "m:CanMisMonExt",
    obs_comerciales: Option<String> => "m:Obs_comerciales",
    imp_total: crate::FixedDecimal => "m:Imp_total",
    obs: Option<String> => "m:Obs",
    cmps_asoc: Option<ArrayOfCmpAsoc> => "m:Cmps_asoc",
    forma_pago: Option<String> => "m:Forma_pago",
    incoterms: Option<String> => "m:Incoterms",
    incoterms_ds: Option<String> => "m:Incoterms_Ds",
    idioma_cbte: i16 => "m:Idioma_cbte",
    items: Option<ArrayOfItem> => "m:Items",
    fecha_cbte_cae: Option<String> => "m:Fecha_cbte_cae",
    fch_venc_cae: Option<String> => "m:Fch_venc_Cae",
    cae: Option<String> => "m:Cae",
    resultado: Option<String> => "m:Resultado",
    motivos_obs: Option<String> => "m:Motivos_Obs",
    opcionales: Option<ArrayOfOpcional> => "m:Opcionales",
    fecha_pago: Option<String> => "m:Fecha_pago",
    actividades: Option<ArrayOfActividad> => "m:Actividades",
} []);

record!(FexGetParamCbteTipo "FEXGetPARAM_Cbte_Tipo" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(FexGetParamCbteTipoResponse "FEXGetPARAM_Cbte_TipoResponse" [] {
    fex_get_param_cbte_tipo_result: Option<FexResponseCbteTipo> => "m:FEXGetPARAM_Cbte_TipoResult",
} []);

record!(FexResponseCbteTipo "FEXResponse_Cbte_Tipo" [] {
    fex_result_get: Option<ArrayOfClsFexResponseCbteTipo> => "m:FEXResultGet",
    fex_err: Option<ClsFexErr> => "m:FEXErr",
    fex_events: Option<ClsFexEvents> => "m:FEXEvents",
} []);

record!(ArrayOfClsFexResponseCbteTipo "ArrayOfClsFEXResponse_Cbte_Tipo" [] {
    cls_fex_response_cbte_tipo: Vec<crate::Nillable<ClsFexResponseCbteTipo>> => "m:ClsFEXResponse_Cbte_Tipo",
} []);

record!(ClsFexResponseCbteTipo "ClsFEXResponse_Cbte_Tipo" [] {
    cbte_id: i16 => "m:Cbte_Id",
    cbte_ds: Option<String> => "m:Cbte_Ds",
    cbte_vig_desde: Option<String> => "m:Cbte_vig_desde",
    cbte_vig_hasta: Option<String> => "m:Cbte_vig_hasta",
} []);

record!(FexGetParamTipoExpo "FEXGetPARAM_Tipo_Expo" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(FexGetParamTipoExpoResponse "FEXGetPARAM_Tipo_ExpoResponse" [] {
    fex_get_param_tipo_expo_result: Option<FexResponseTex> => "m:FEXGetPARAM_Tipo_ExpoResult",
} []);

record!(FexResponseTex "FEXResponse_Tex" [] {
    fex_result_get: Option<ArrayOfClsFexResponseTex> => "m:FEXResultGet",
    fex_err: Option<ClsFexErr> => "m:FEXErr",
    fex_events: Option<ClsFexEvents> => "m:FEXEvents",
} []);

record!(ArrayOfClsFexResponseTex "ArrayOfClsFEXResponse_Tex" [] {
    cls_fex_response_tex: Vec<crate::Nillable<ClsFexResponseTex>> => "m:ClsFEXResponse_Tex",
} []);

record!(ClsFexResponseTex "ClsFEXResponse_Tex" [] {
    tex_id: i16 => "m:Tex_Id",
    tex_ds: Option<String> => "m:Tex_Ds",
    tex_vig_desde: Option<String> => "m:Tex_vig_desde",
    tex_vig_hasta: Option<String> => "m:Tex_vig_hasta",
} []);

record!(FexGetParamIncoterms "FEXGetPARAM_Incoterms" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(FexGetParamIncotermsResponse "FEXGetPARAM_IncotermsResponse" [] {
    fex_get_param_incoterms_result: Option<FexResponseInc> => "m:FEXGetPARAM_IncotermsResult",
} []);

record!(FexResponseInc "FEXResponse_Inc" [] {
    fex_result_get: Option<ArrayOfClsFexResponseInc> => "m:FEXResultGet",
    fex_err: Option<ClsFexErr> => "m:FEXErr",
    fex_events: Option<ClsFexEvents> => "m:FEXEvents",
} []);

record!(ArrayOfClsFexResponseInc "ArrayOfClsFEXResponse_Inc" [] {
    cls_fex_response_inc: Vec<crate::Nillable<ClsFexResponseInc>> => "m:ClsFEXResponse_Inc",
} []);

record!(ClsFexResponseInc "ClsFEXResponse_Inc" [] {
    inc_id: Option<String> => "m:Inc_Id",
    inc_ds: Option<String> => "m:Inc_Ds",
    inc_vig_desde: Option<String> => "m:Inc_vig_desde",
    inc_vig_hasta: Option<String> => "m:Inc_vig_hasta",
} []);

record!(FexGetParamIdiomas "FEXGetPARAM_Idiomas" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(FexGetParamIdiomasResponse "FEXGetPARAM_IdiomasResponse" [] {
    fex_get_param_idiomas_result: Option<FexResponseIdi> => "m:FEXGetPARAM_IdiomasResult",
} []);

record!(FexResponseIdi "FEXResponse_Idi" [] {
    fex_result_get: Option<ArrayOfClsFexResponseIdi> => "m:FEXResultGet",
    fex_err: Option<ClsFexErr> => "m:FEXErr",
    fex_events: Option<ClsFexEvents> => "m:FEXEvents",
} []);

record!(ArrayOfClsFexResponseIdi "ArrayOfClsFEXResponse_Idi" [] {
    cls_fex_response_idi: Vec<crate::Nillable<ClsFexResponseIdi>> => "m:ClsFEXResponse_Idi",
} []);

record!(ClsFexResponseIdi "ClsFEXResponse_Idi" [] {
    idi_id: i16 => "m:Idi_Id",
    idi_ds: Option<String> => "m:Idi_Ds",
    idi_vig_desde: Option<String> => "m:Idi_vig_desde",
    idi_vig_hasta: Option<String> => "m:Idi_vig_hasta",
} []);

record!(FexGetParamUMed "FEXGetPARAM_UMed" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(FexGetParamUMedResponse "FEXGetPARAM_UMedResponse" [] {
    fex_get_param_u_med_result: Option<FexResponseUmed> => "m:FEXGetPARAM_UMedResult",
} []);

record!(FexResponseUmed "FEXResponse_Umed" [] {
    fex_result_get: Option<ArrayOfClsFexResponseUMed> => "m:FEXResultGet",
    fex_err: Option<ClsFexErr> => "m:FEXErr",
    fex_events: Option<ClsFexEvents> => "m:FEXEvents",
} []);

record!(ArrayOfClsFexResponseUMed "ArrayOfClsFEXResponse_UMed" [] {
    cls_fex_response_u_med: Vec<crate::Nillable<ClsFexResponseUMed>> => "m:ClsFEXResponse_UMed",
} []);

record!(ClsFexResponseUMed "ClsFEXResponse_UMed" [] {
    umed_id: i16 => "m:Umed_Id",
    umed_ds: Option<String> => "m:Umed_Ds",
    umed_vig_desde: Option<String> => "m:Umed_vig_desde",
    umed_vig_hasta: Option<String> => "m:Umed_vig_hasta",
} []);

record!(FexGetParamDstPais "FEXGetPARAM_DST_pais" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(FexGetParamDstPaisResponse "FEXGetPARAM_DST_paisResponse" [] {
    fex_get_param_dst_pais_result: Option<FexResponseDstPais> => "m:FEXGetPARAM_DST_paisResult",
} []);

record!(FexResponseDstPais "FEXResponse_DST_pais" [] {
    fex_result_get: Option<ArrayOfClsFexResponseDstPais> => "m:FEXResultGet",
    fex_err: Option<ClsFexErr> => "m:FEXErr",
    fex_events: Option<ClsFexEvents> => "m:FEXEvents",
} []);

record!(ArrayOfClsFexResponseDstPais "ArrayOfClsFEXResponse_DST_pais" [] {
    cls_fex_response_dst_pais: Vec<crate::Nillable<ClsFexResponseDstPais>> => "m:ClsFEXResponse_DST_pais",
} []);

record!(ClsFexResponseDstPais "ClsFEXResponse_DST_pais" [] {
    dst_codigo: Option<String> => "m:DST_Codigo",
    dst_ds: Option<String> => "m:DST_Ds",
} []);

record!(FexGetParamDstCuit "FEXGetPARAM_DST_CUIT" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(FexGetParamDstCuitResponse "FEXGetPARAM_DST_CUITResponse" [] {
    fex_get_param_dst_cuit_result: Option<FexResponseDstCuit> => "m:FEXGetPARAM_DST_CUITResult",
} []);

record!(FexResponseDstCuit "FEXResponse_DST_cuit" [] {
    fex_result_get: Option<ArrayOfClsFexResponseDstCuit> => "m:FEXResultGet",
    fex_err: Option<ClsFexErr> => "m:FEXErr",
    fex_events: Option<ClsFexEvents> => "m:FEXEvents",
} []);

record!(ArrayOfClsFexResponseDstCuit "ArrayOfClsFEXResponse_DST_cuit" [] {
    cls_fex_response_dst_cuit: Vec<crate::Nillable<ClsFexResponseDstCuit>> => "m:ClsFEXResponse_DST_cuit",
} []);

record!(ClsFexResponseDstCuit "ClsFEXResponse_DST_cuit" [] {
    dst_cuit: i64 => "m:DST_CUIT",
    dst_ds: Option<String> => "m:DST_Ds",
} []);

record!(FexGetParamMon "FEXGetPARAM_MON" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(FexGetParamMonResponse "FEXGetPARAM_MONResponse" [] {
    fex_get_param_mon_result: Option<FexResponseMon> => "m:FEXGetPARAM_MONResult",
} []);

record!(FexResponseMon "FEXResponse_Mon" [] {
    fex_result_get: Option<ArrayOfClsFexResponseMon> => "m:FEXResultGet",
    fex_err: Option<ClsFexErr> => "m:FEXErr",
    fex_events: Option<ClsFexEvents> => "m:FEXEvents",
} []);

record!(ArrayOfClsFexResponseMon "ArrayOfClsFEXResponse_Mon" [] {
    cls_fex_response_mon: Vec<crate::Nillable<ClsFexResponseMon>> => "m:ClsFEXResponse_Mon",
} []);

record!(ClsFexResponseMon "ClsFEXResponse_Mon" [] {
    mon_id: Option<String> => "m:Mon_Id",
    mon_ds: Option<String> => "m:Mon_Ds",
    mon_vig_desde: Option<String> => "m:Mon_vig_desde",
    mon_vig_hasta: Option<String> => "m:Mon_vig_hasta",
} []);

record!(FexGetParamMonConCotizacion "FEXGetPARAM_MON_CON_COTIZACION" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {
    fecha_ctz: Option<String> => "m:Fecha_CTZ",
} []);

record!(FexGetParamMonConCotizacionResponse "FEXGetPARAM_MON_CON_COTIZACIONResponse" [] {
    fex_get_param_mon_con_cotizacion_result: Option<FexResponseMonConCotizacion> => "m:FEXGetPARAM_MON_CON_COTIZACIONResult",
} []);

record!(FexResponseMonConCotizacion "FEXResponse_Mon_CON_COTIZACION" [] {
    fex_result_get: Option<ArrayOfClsFexResponseMonConCotizacion> => "m:FEXResultGet",
    fex_err: Option<ClsFexErr> => "m:FEXErr",
    fex_events: Option<ClsFexEvents> => "m:FEXEvents",
} []);

record!(ArrayOfClsFexResponseMonConCotizacion "ArrayOfClsFEXResponse_Mon_CON_Cotizacion" [] {
    cls_fex_response_mon_con_cotizacion: Vec<crate::Nillable<ClsFexResponseMonConCotizacion>> => "m:ClsFEXResponse_Mon_CON_Cotizacion",
} []);

record!(ClsFexResponseMonConCotizacion "ClsFEXResponse_Mon_CON_Cotizacion" [] {
    mon_id: Option<String> => "m:Mon_Id",
    mon_ds: Option<String> => "m:Mon_Ds",
    mon_ctz: Option<String> => "m:Mon_ctz",
    fecha_ctz: Option<String> => "m:Fecha_ctz",
} []);

record!(FexGetLastCmp "FEXGetLast_CMP" [] {
    auth: ClsFexLastCmp => "m:Auth",
} []);

record!(ClsFexLastCmp "ClsFEX_LastCMP" ["m:Token" => "token", "m:Sign" => "sign", "m:Cuit" => "cuit"] {
    pto_venta: i32 => "m:Pto_venta",
    cbte_tipo: i16 => "m:Cbte_Tipo",
} []);

record!(FexGetLastCmpResponse "FEXGetLast_CMPResponse" [] {
    fex_get_last_cmp_result: Option<FexResponseLastCmp> => "m:FEXGetLast_CMPResult",
} []);

record!(FexResponseLastCmp "FEXResponseLast_CMP" [] {
    fex_result_last_cmp: Option<ClsFexLastCmpResponse> => "m:FEXResult_LastCMP",
    fex_err: Option<ClsFexErr> => "m:FEXErr",
    fex_events: Option<ClsFexEvents> => "m:FEXEvents",
} []);

record!(ClsFexLastCmpResponse "ClsFEX_LastCMP_Response" [] {
    cbte_nro: i64 => "m:Cbte_nro",
    cbte_fecha: Option<String> => "m:Cbte_fecha",
} []);

record!(FexDummy "FEXDummy" [] {

} []);

record!(FexDummyResponse "FEXDummyResponse" [] {
    fex_dummy_result: Option<DummyResponse> => "m:FEXDummyResult",
} []);

record!(DummyResponse "DummyResponse" [] {
    app_server: Option<String> => "m:AppServer",
    db_server: Option<String> => "m:DbServer",
    auth_server: Option<String> => "m:AuthServer",
} []);

record!(FexGetParamCtz "FEXGetPARAM_Ctz" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {
    mon_id: Option<String> => "m:Mon_id",
    fch_cotiz: Option<String> => "m:FchCotiz",
} []);

record!(FexGetParamCtzResponse "FEXGetPARAM_CtzResponse" [] {
    fex_get_param_ctz_result: Option<FexResponseCtz> => "m:FEXGetPARAM_CtzResult",
} []);

record!(FexResponseCtz "FEXResponse_Ctz" [] {
    fex_result_get: Option<ClsFexResponseCtz> => "m:FEXResultGet",
    fex_err: Option<ClsFexErr> => "m:FEXErr",
    fex_events: Option<ClsFexEvents> => "m:FEXEvents",
} []);

record!(ClsFexResponseCtz "ClsFEXResponse_Ctz" [] {
    mon_ctz: crate::FixedDecimal => "m:Mon_ctz",
    mon_fecha: Option<String> => "m:Mon_fecha",
} []);

record!(FexGetLastId "FEXGetLast_ID" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(FexGetLastIdResponse "FEXGetLast_IDResponse" [] {
    fex_get_last_id_result: Option<FexResponseLastId> => "m:FEXGetLast_IDResult",
} []);

record!(FexResponseLastId "FEXResponse_LastID" [] {
    fex_result_get: Option<ClsFexResponseLastId> => "m:FEXResultGet",
    fex_err: Option<ClsFexErr> => "m:FEXErr",
    fex_events: Option<ClsFexEvents> => "m:FEXEvents",
} []);

record!(ClsFexResponseLastId "ClsFEXResponse_LastID" [] {
    id: i64 => "m:Id",
} []);

record!(FexGetParamPtoVenta "FEXGetPARAM_PtoVenta" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(FexGetParamPtoVentaResponse "FEXGetPARAM_PtoVentaResponse" [] {
    fex_get_param_pto_venta_result: Option<FexResponsePtoVenta> => "m:FEXGetPARAM_PtoVentaResult",
} []);

record!(FexResponsePtoVenta "FEXResponse_PtoVenta" [] {
    fex_result_get: Option<ArrayOfClsFexResponsePtoVenta> => "m:FEXResultGet",
    fex_err: Option<ClsFexErr> => "m:FEXErr",
    fex_events: Option<ClsFexEvents> => "m:FEXEvents",
} []);

record!(ArrayOfClsFexResponsePtoVenta "ArrayOfClsFEXResponse_PtoVenta" [] {
    cls_fex_response_pto_venta: Vec<crate::Nillable<ClsFexResponsePtoVenta>> => "m:ClsFEXResponse_PtoVenta",
} []);

record!(ClsFexResponsePtoVenta "ClsFEXResponse_PtoVenta" [] {
    pve_nro: i32 => "m:Pve_Nro",
    pve_bloqueado: Option<String> => "m:Pve_Bloqueado",
    pve_fch_baja: Option<String> => "m:Pve_FchBaja",
} []);

record!(FexCheckPermiso "FEXCheck_Permiso" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {
    id_permiso: Option<String> => "m:ID_Permiso",
    dst_merc: i32 => "m:Dst_merc",
} []);

record!(FexCheckPermisoResponse "FEXCheck_PermisoResponse" [] {
    fex_check_permiso_result: Option<FexResponseCheckPermiso> => "m:FEXCheck_PermisoResult",
} []);

record!(FexResponseCheckPermiso "FEXResponse_CheckPermiso" [] {
    fex_result_get: Option<ClsFexResponseCheckPermiso> => "m:FEXResultGet",
    fex_err: Option<ClsFexErr> => "m:FEXErr",
    fex_events: Option<ClsFexEvents> => "m:FEXEvents",
} []);

record!(ClsFexResponseCheckPermiso "ClsFEXResponse_CheckPermiso" [] {
    status: Option<String> => "m:Status",
} []);

record!(FexGetParamOpcionales "FEXGetPARAM_Opcionales" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(FexGetParamOpcionalesResponse "FEXGetPARAM_OpcionalesResponse" [] {
    fex_get_param_opcionales_result: Option<FexResponseOpc> => "m:FEXGetPARAM_OpcionalesResult",
} []);

record!(FexResponseOpc "FEXResponse_Opc" [] {
    fex_result_get: Option<ArrayOfClsFexResponseOpc> => "m:FEXResultGet",
    fex_err: Option<ClsFexErr> => "m:FEXErr",
    fex_events: Option<ClsFexEvents> => "m:FEXEvents",
} []);

record!(ArrayOfClsFexResponseOpc "ArrayOfClsFEXResponse_Opc" [] {
    cls_fex_response_opc: Vec<crate::Nillable<ClsFexResponseOpc>> => "m:ClsFEXResponse_Opc",
} []);

record!(ClsFexResponseOpc "ClsFEXResponse_Opc" [] {
    opc_id: i16 => "m:Opc_Id",
    opc_ds: Option<String> => "m:Opc_Ds",
    opc_vig_desde: Option<String> => "m:Opc_vig_desde",
    opc_vig_hasta: Option<String> => "m:Opc_vig_hasta",
} []);

record!(FexGetParamActividades "FEXGetPARAM_Actividades" ["m:Auth" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:Cuit" => "nestedcuit", "m:Auth" => "close"] {

} []);

record!(FexGetParamActividadesResponse "FEXGetPARAM_ActividadesResponse" [] {
    fex_get_param_actividades_result: Option<FexResponseActividades> => "m:FEXGetPARAM_ActividadesResult",
} []);

record!(FexResponseActividades "FEXResponse_Actividades" [] {
    fex_result_get: Option<ArrayOfClsFexResponseActividadTipo> => "m:FEXResultGet",
    fex_err: Option<ClsFexErr> => "m:FEXErr",
    fex_events: Option<ClsFexEvents> => "m:FEXEvents",
} []);

record!(ArrayOfClsFexResponseActividadTipo "ArrayOfClsFEXResponse_ActividadTipo" [] {
    cls_fex_response_actividad_tipo: Vec<crate::Nillable<ClsFexResponseActividadTipo>> => "m:ClsFEXResponse_ActividadTipo",
} []);

record!(ClsFexResponseActividadTipo "ClsFEXResponse_ActividadTipo" [] {
    id: i64 => "m:Id",
    orden: i16 => "m:Orden",
    desc: Option<String> => "m:Desc",
} []);

operation!(FexAuthorize => FexAuthorizeResponse, "FEXAuthorize", "m:FEXAuthorize", "FEXAuthorizeResponse", "http://ar.gov.afip.dif.fexv1/FEXAuthorize", true, true);
operation!(FexGetCmp => FexGetCmpResponse, "FEXGetCMP", "m:FEXGetCMP", "FEXGetCMPResponse", "http://ar.gov.afip.dif.fexv1/FEXGetCMP", true, false);
operation!(FexGetParamCbteTipo => FexGetParamCbteTipoResponse, "FEXGetPARAM_Cbte_Tipo", "m:FEXGetPARAM_Cbte_Tipo", "FEXGetPARAM_Cbte_TipoResponse", "http://ar.gov.afip.dif.fexv1/FEXGetPARAM_Cbte_Tipo", true, false);
operation!(FexGetParamTipoExpo => FexGetParamTipoExpoResponse, "FEXGetPARAM_Tipo_Expo", "m:FEXGetPARAM_Tipo_Expo", "FEXGetPARAM_Tipo_ExpoResponse", "http://ar.gov.afip.dif.fexv1/FEXGetPARAM_Tipo_Expo", true, false);
operation!(FexGetParamIncoterms => FexGetParamIncotermsResponse, "FEXGetPARAM_Incoterms", "m:FEXGetPARAM_Incoterms", "FEXGetPARAM_IncotermsResponse", "http://ar.gov.afip.dif.fexv1/FEXGetPARAM_Incoterms", true, false);
operation!(FexGetParamIdiomas => FexGetParamIdiomasResponse, "FEXGetPARAM_Idiomas", "m:FEXGetPARAM_Idiomas", "FEXGetPARAM_IdiomasResponse", "http://ar.gov.afip.dif.fexv1/FEXGetPARAM_Idiomas", true, false);
operation!(FexGetParamUMed => FexGetParamUMedResponse, "FEXGetPARAM_UMed", "m:FEXGetPARAM_UMed", "FEXGetPARAM_UMedResponse", "http://ar.gov.afip.dif.fexv1/FEXGetPARAM_UMed", true, false);
operation!(FexGetParamDstPais => FexGetParamDstPaisResponse, "FEXGetPARAM_DST_pais", "m:FEXGetPARAM_DST_pais", "FEXGetPARAM_DST_paisResponse", "http://ar.gov.afip.dif.fexv1/FEXGetPARAM_DST_pais", true, false);
operation!(FexGetParamDstCuit => FexGetParamDstCuitResponse, "FEXGetPARAM_DST_CUIT", "m:FEXGetPARAM_DST_CUIT", "FEXGetPARAM_DST_CUITResponse", "http://ar.gov.afip.dif.fexv1/FEXGetPARAM_DST_CUIT", true, false);
operation!(FexGetParamMon => FexGetParamMonResponse, "FEXGetPARAM_MON", "m:FEXGetPARAM_MON", "FEXGetPARAM_MONResponse", "http://ar.gov.afip.dif.fexv1/FEXGetPARAM_MON", true, false);
operation!(FexGetParamMonConCotizacion => FexGetParamMonConCotizacionResponse, "FEXGetPARAM_MON_CON_COTIZACION", "m:FEXGetPARAM_MON_CON_COTIZACION", "FEXGetPARAM_MON_CON_COTIZACIONResponse", "http://ar.gov.afip.dif.fexv1/FEXGetPARAM_MON_CON_COTIZACION", true, false);
operation!(FexGetLastCmp => FexGetLastCmpResponse, "FEXGetLast_CMP", "m:FEXGetLast_CMP", "FEXGetLast_CMPResponse", "http://ar.gov.afip.dif.fexv1/FEXGetLast_CMP", true, false);
operation!(FexDummy => FexDummyResponse, "FEXDummy", "m:FEXDummy", "FEXDummyResponse", "http://ar.gov.afip.dif.fexv1/FEXDummy", false, false);
operation!(FexGetParamCtz => FexGetParamCtzResponse, "FEXGetPARAM_Ctz", "m:FEXGetPARAM_Ctz", "FEXGetPARAM_CtzResponse", "http://ar.gov.afip.dif.fexv1/FEXGetPARAM_Ctz", true, false);
operation!(FexGetLastId => FexGetLastIdResponse, "FEXGetLast_ID", "m:FEXGetLast_ID", "FEXGetLast_IDResponse", "http://ar.gov.afip.dif.fexv1/FEXGetLast_ID", true, false);
operation!(FexGetParamPtoVenta => FexGetParamPtoVentaResponse, "FEXGetPARAM_PtoVenta", "m:FEXGetPARAM_PtoVenta", "FEXGetPARAM_PtoVentaResponse", "http://ar.gov.afip.dif.fexv1/FEXGetPARAM_PtoVenta", true, false);
operation!(FexCheckPermiso => FexCheckPermisoResponse, "FEXCheck_Permiso", "m:FEXCheck_Permiso", "FEXCheck_PermisoResponse", "http://ar.gov.afip.dif.fexv1/FEXCheck_Permiso", true, false);
operation!(FexGetParamOpcionales => FexGetParamOpcionalesResponse, "FEXGetPARAM_Opcionales", "m:FEXGetPARAM_Opcionales", "FEXGetPARAM_OpcionalesResponse", "http://ar.gov.afip.dif.fexv1/FEXGetPARAM_Opcionales", true, false);
operation!(FexGetParamActividades => FexGetParamActividadesResponse, "FEXGetPARAM_Actividades", "m:FEXGetPARAM_Actividades", "FEXGetPARAM_ActividadesResponse", "http://ar.gov.afip.dif.fexv1/FEXGetPARAM_Actividades", true, false);
