//! Typed wgesinv requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wgesinv",
    namespace: "ar.gov.afip.dia.serviciosweb.WGesINV",
    sandbox: "https://testdia.afip.gov.ar/Dia/Ws/WGesINV/WGesINV.asmx",
    production: "https://servicios3.arca.gob.ar/Dia/Ws/WGesINV/WGesINV.asmx",
    ticket: "WGesINV",
    extra_namespaces: "",
    soap12: false,
};

record!(AprobarDespacho "AprobarDespacho" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_aprobar_despacho: Option<InAprobarDespacho> => "m:argAprobarDespacho",
} []);

record!(Autenticacion "Autenticacion" ["m:Token" => "token", "m:Sign" => "sign", "m:Cuit" => "cuit"] {
    tipo_agente: Option<String> => "m:TipoAgente",
    rol: Option<String> => "m:Rol",
} []);

record!(InAprobarDespacho "InAprobarDespacho" [] {
    aduana: Option<String> => "m:Aduana",
    id_destinacion: Option<String> => "m:IdDestinacion",
    id_autorizacion_inv: i64 => "m:IdAutorizacionINV",
    id_usuario_desbloqueo: Option<String> => "m:IdUsuarioDesbloqueo",
} []);

record!(AprobarDespachoResponse "AprobarDespachoResponse" [] {
    aprobar_despacho_result: Option<RtaAprobarDespacho> => "m:AprobarDespachoResult",
} []);

record!(RtaAprobarDespacho "RtaAprobarDespacho" [] {
    recibo: Option<Recibo> => "m:Recibo",
    nro_secuencia: i64 => "m:NroSecuencia",
} []);

record!(Recibo "Recibo" [] {
    cod_err: i32 => "m:CodErr",
    des_error: Option<String> => "m:DesError",
    desc_adic_err: Option<String> => "m:DescAdicErr",
} []);

record!(DenegarDespacho "DenegarDespacho" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_denegar_despacho: Option<InDenegarDespacho> => "m:argDenegarDespacho",
} []);

record!(InDenegarDespacho "InDenegarDespacho" [] {
    aduana: Option<String> => "m:Aduana",
    id_destinacion: Option<String> => "m:IdDestinacion",
    id_usuario_denegacion: Option<String> => "m:IdUsuarioDenegacion",
    motivo_denegacion: Option<String> => "m:MotivoDenegacion",
} []);

record!(DenegarDespachoResponse "DenegarDespachoResponse" [] {
    denegar_despacho_result: Option<Recibo> => "m:DenegarDespachoResult",
} []);

record!(AsignarEstadoVucea "AsignarEstadoVUCEA" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_asignar_estado_vucea: Option<InAsignarEstadoVucea> => "m:argAsignarEstadoVUCEA",
} []);

record!(InAsignarEstadoVucea "InAsignarEstadoVUCEA" [] {
    nro_tramite: i64 => "m:NroTramite",
    id_transaccion_tramite: i64 => "m:IdTransaccionTramite",
    id_destinacion: Option<String> => "m:IdDestinacion",
    estado: Option<String> => "m:Estado",
    errores_cabecera_vucea: Option<ArrayOfErrorCabeceraVucea> => "m:ErroresCabeceraVUCEA",
    errores_items_vucea: Option<ArrayOfErrorItemVucea> => "m:ErroresItemsVUCEA",
} []);

record!(ArrayOfErrorCabeceraVucea "ArrayOfErrorCabeceraVUCEA" [] {
    error_cabecera_vucea: Vec<crate::Nillable<ErrorCabeceraVucea>> => "m:ErrorCabeceraVUCEA",
} []);

record!(ErrorCabeceraVucea "ErrorCabeceraVUCEA" [] {
    cod_err: i32 => "m:CodErr",
    des_error: Option<String> => "m:DesError",
    id_rubro: i32 => "m:IdRubro",
    id_campo: i32 => "m:IdCampo",
    valor: Option<String> => "m:Valor",
} []);

record!(ArrayOfErrorItemVucea "ArrayOfErrorItemVUCEA" [] {
    error_item_vucea: Vec<crate::Nillable<ErrorItemVucea>> => "m:ErrorItemVUCEA",
} []);

record!(ErrorItemVucea "ErrorItemVUCEA" [] {
    cod_err: i32 => "m:CodErr",
    des_error: Option<String> => "m:DesError",
    nro_item: i32 => "m:NroItem",
    id_rubro: i32 => "m:IdRubro",
    id_campo: i32 => "m:IdCampo",
    valor: Option<String> => "m:Valor",
} []);

record!(AsignarEstadoVuceaResponse "AsignarEstadoVUCEAResponse" [] {
    asignar_estado_vucea_result: Option<Recibo> => "m:AsignarEstadoVUCEAResult",
} []);

record!(ConsultaVuceaPendientes "ConsultaVUCEAPendientes" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_id_transaccion: i64 => "m:argIdTransaccion",
} []);

record!(ConsultaVuceaPendientesResponse "ConsultaVUCEAPendientesResponse" [] {
    consulta_vucea_pendientes_result: Option<RtaVuceaPendientes> => "m:ConsultaVUCEAPendientesResult",
} []);

record!(RtaVuceaPendientes "RtaVUCEAPendientes" [] {
    recibo: Option<Recibo> => "m:Recibo",
    formularios_vucea: Option<ArrayOfFormularioVucea> => "m:FormulariosVUCEA",
    cantidad_formularios_vucea: i32 => "m:CantidadFormulariosVUCEA",
} []);

record!(ArrayOfFormularioVucea "ArrayOfFormularioVUCEA" [] {
    formulario_vucea: Vec<crate::Nillable<FormularioVucea>> => "m:FormularioVUCEA",
} []);

record!(FormularioVucea "FormularioVUCEA" [] {
    cuit_registro: Option<String> => "m:CuitRegistro",
    fecha_registro: String => "m:FechaRegistro",
    nro_tramite: i32 => "m:NroTramite",
    id_transaccion_tramite: i64 => "m:IdTransaccionTramite",
    id_destinacion: Option<String> => "m:IdDestinacion",
    campos: Option<ArrayOfCampo> => "m:Campos",
    items_vucea: Option<ArrayOfItemVucea> => "m:ItemsVUCEA",
} []);

record!(ArrayOfCampo "ArrayOfCampo" [] {
    campo: Vec<crate::Nillable<Campo>> => "m:Campo",
} []);

record!(Campo "Campo" [] {
    id_rubro: i32 => "m:IdRubro",
    id_campo: i32 => "m:IdCampo",
    valor: Option<String> => "m:Valor",
} []);

record!(ArrayOfItemVucea "ArrayOfItemVUCEA" [] {
    item_vucea: Vec<crate::Nillable<ItemVucea>> => "m:ItemVUCEA",
} []);

record!(ItemVucea "ItemVUCEA" [] {
    nro_item: i32 => "m:NroItem",
    campos: Option<ArrayOfCampo> => "m:Campos",
} []);

record!(ConsultaIdTransaccionDespacho "ConsultaIdTransaccionDespacho" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_id_despacho: Option<String> => "m:argIdDespacho",
} []);

record!(ConsultaIdTransaccionDespachoResponse "ConsultaIdTransaccionDespachoResponse" [] {
    consulta_id_transaccion_despacho_result: Option<RtaIdTransaccionDespacho> => "m:ConsultaIdTransaccionDespachoResult",
} []);

record!(RtaIdTransaccionDespacho "RtaIdTransaccionDespacho" [] {
    recibo: Option<Recibo> => "m:Recibo",
    id_transaccion: Option<String> => "m:IdTransaccion",
    id_vuce: Option<String> => "m:IdVuce",
} []);

record!(ConsultaDespachosPendientes "ConsultaDespachosPendientes" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_id_transaccion: i64 => "m:argIdTransaccion",
} []);

record!(ConsultaDespachosPendientesResponse "ConsultaDespachosPendientesResponse" [] {
    consulta_despachos_pendientes_result: Option<RtaDespachosPendientes> => "m:ConsultaDespachosPendientesResult",
} []);

record!(RtaDespachosPendientes "RtaDespachosPendientes" [] {
    recibo: Option<Recibo> => "m:Recibo",
    oficializaciones: Option<ArrayOfOficializacion> => "m:Oficializaciones",
    sin_diferencias: Option<ArrayOfDespachoSinDiferencia> => "m:SinDiferencias",
    post_embarques: Option<ArrayOfPostEmbarque> => "m:PostEmbarques",
    reversiones: Option<ArrayOfReversion> => "m:Reversiones",
    anulaciones: Option<ArrayOfAnulacion> => "m:Anulaciones",
    rectificaciones: Option<ArrayOfRectificacion> => "m:Rectificaciones",
    rectificaciones_pais_destino: Option<ArrayOfRectificacionPaisDestino> => "m:RectificacionesPaisDestino",
    cantidad_oficializaciones: i32 => "m:CantidadOficializaciones",
    cantidad_sin_diferencias: i32 => "m:CantidadSinDiferencias",
    cantidad_post_embarques: i32 => "m:CantidadPostEmbarques",
    cantidad_reversiones: i32 => "m:CantidadReversiones",
    cantidad_anulaciones: i32 => "m:CantidadAnulaciones",
    cantidad_rectificaciones: i32 => "m:CantidadRectificaciones",
    cantidad_rectificaciones_pais_destino: i32 => "m:CantidadRectificacionesPaisDestino",
    cantidad_total: i32 => "m:CantidadTotal",
} []);

record!(ArrayOfOficializacion "ArrayOfOficializacion" [] {
    oficializacion: Vec<crate::Nillable<Oficializacion>> => "m:Oficializacion",
} []);

record!(Oficializacion "Oficializacion" [] {
    aduana_salida: Option<String> => "m:AduanaSalida",
    id_destinacion: Option<String> => "m:IdDestinacion",
    fecha_oficializacion: String => "m:FechaOficializacion",
    cuit_exportador: Option<String> => "m:CuitExportador",
    razon_social: Option<String> => "m:RazonSocial",
    inv_transac_expo: Option<String> => "m:InvTransacExpo",
    items: Option<ArrayOfItem> => "m:Items",
    terceros: Option<ArrayOfTercero> => "m:Terceros",
} []);

record!(ArrayOfItem "ArrayOfItem" [] {
    item: Vec<crate::Nillable<Item>> => "m:Item",
} []);

record!(Item "Item" [] {
    nro_item: u32 => "m:NroItem",
    posicion_arancelaria: Option<String> => "m:PosicionArancelaria",
    codigo_unidad_declarada: Option<String> => "m:CodigoUnidadDeclarada",
    cantidad_unidad_declarada: crate::FixedDecimal => "m:CantidadUnidadDeclarada",
    codigo_unidad_estadistica: Option<String> => "m:CodigoUnidadEstadistica",
    cantidad_unidad_estadistica: crate::FixedDecimal => "m:CantidadUnidadEstadistica",
    peso: crate::FixedDecimal => "m:Peso",
    codigo_origen_mercaderia: Option<String> => "m:CodigoOrigenMercaderia",
    codigo_pais_destino_mercaderia: Option<String> => "m:CodigoPaisDestinoMercaderia",
    codigo_medio_transporte: Option<String> => "m:CodigoMedioTransporte",
    condicion_venta: Option<String> => "m:CondicionVenta",
    divisa: Option<String> => "m:Divisa",
    fob_divisa: crate::FixedDecimal => "m:FobDivisa",
    fob_dolares: crate::FixedDecimal => "m:FobDolares",
    inv_bodega_opc: Option<String> => "m:InvBodegaOpc",
    inv_varietal_opc: Option<String> => "m:InvVarietalOpc",
    inv_dengeog_opc: Option<String> => "m:InvDengeogOpc",
    inv_cod_prod_opc: Option<String> => "m:InvCodProdOpc",
    inv_envases_opc: Option<String> => "m:InvEnvasesOpc",
    inv_cuit_movin: Option<String> => "m:InvCuitMovin",
    inv_cuit_alco: Option<String> => "m:InvCuitAlco",
    inv_pais_destino: Option<String> => "m:InvPaisDestino",
    inv_nro_analisis: Option<String> => "m:InvNroAnalisis",
    inv_otros_cert_ext: Option<String> => "m:InvOtrosCertExt",
    inv_cant_emb_secu: Option<String> => "m:InvCantEmbSecu",
    inv_volumen_abs: Option<String> => "m:InvVolumenAbs",
    expo_no_tit_onero: Option<String> => "m:ExpoNoTitOnero",
    muestra_expo: Option<String> => "m:MuestraExpo",
    sustitu_exp: Option<String> => "m:SustituExp",
    cantidad_mosto: crate::FixedDecimal => "m:CantidadMosto",
    sub_items: Option<ArrayOfSubItem> => "m:SubItems",
} []);

record!(ArrayOfSubItem "ArrayOfSubItem" [] {
    sub_item: Vec<crate::Nillable<SubItem>> => "m:SubItem",
} []);

record!(SubItem "SubItem" [] {
    nro_sub_item: u32 => "m:NroSubItem",
    codigo_unidad_medida_declarada: Option<String> => "m:CodigoUnidadMedidaDeclarada",
    cantidad_unidad_declarada: crate::FixedDecimal => "m:CantidadUnidadDeclarada",
    codigo_unidad_estadistica: Option<String> => "m:CodigoUnidadEstadistica",
    cantidad_unidad_estadistica: crate::FixedDecimal => "m:CantidadUnidadEstadistica",
    fob_divisa: crate::FixedDecimal => "m:FobDivisa",
    fob_dolares: crate::FixedDecimal => "m:FobDolares",
    sufijos_valor: Option<String> => "m:SufijosValor",
} []);

record!(ArrayOfTercero "ArrayOfTercero" [] {
    tercero: Vec<crate::Nillable<Tercero>> => "m:Tercero",
} []);

record!(Tercero "Tercero" [] {
    tipo_documento: Option<String> => "m:TipoDocumento",
    nro_docuemnto: Option<String> => "m:NroDocuemnto",
    razon_social: Option<String> => "m:RazonSocial",
    domicilio: Option<String> => "m:Domicilio",
} []);

record!(ArrayOfDespachoSinDiferencia "ArrayOfDespachoSinDiferencia" [] {
    despacho_sin_diferencia: Vec<crate::Nillable<DespachoSinDiferencia>> => "m:DespachoSinDiferencia",
} []);

record!(DespachoSinDiferencia "DespachoSinDiferencia" [] {
    id_destinacion: Option<String> => "m:IdDestinacion",
    fecha_embarque: String => "m:FechaEmbarque",
} []);

record!(ArrayOfPostEmbarque "ArrayOfPostEmbarque" [] {
    post_embarque: Vec<crate::Nillable<PostEmbarque>> => "m:PostEmbarque",
} []);

record!(PostEmbarque "PostEmbarque" [] {
    aduana: Option<String> => "m:Aduana",
    id_destinacion: Option<String> => "m:IdDestinacion",
    fecha_oficializacion_original: String => "m:FechaOficializacionOriginal",
    fecha_oficializacion_post_embarque: String => "m:FechaOficializacionPostEmbarque",
    fecha_presentacion_post_emabarque: String => "m:FechaPresentacionPostEmabarque",
    fecha_cumplido: String => "m:FechaCumplido",
    items: Option<ArrayOfItem> => "m:Items",
    terceros: Option<ArrayOfTercero> => "m:Terceros",
} []);

record!(ArrayOfReversion "ArrayOfReversion" [] {
    reversion: Vec<crate::Nillable<Reversion>> => "m:Reversion",
} []);

record!(Reversion "Reversion" [] {
    id_destinacion: Option<String> => "m:IdDestinacion",
    fecha_reversion: String => "m:FechaReversion",
} []);

record!(ArrayOfAnulacion "ArrayOfAnulacion" [] {
    anulacion: Vec<crate::Nillable<Anulacion>> => "m:Anulacion",
} []);

record!(Anulacion "Anulacion" [] {
    id_destinacion: Option<String> => "m:IdDestinacion",
    fecha_anulacion: String => "m:FechaAnulacion",
} []);

record!(ArrayOfRectificacion "ArrayOfRectificacion" [] {
    rectificacion: Vec<crate::Nillable<Rectificacion>> => "m:Rectificacion",
} []);

record!(Rectificacion "Rectificacion" [] {
    aduana_salida: Option<String> => "m:AduanaSalida",
    id_destinacion: Option<String> => "m:IdDestinacion",
    fecha_oficializacion: String => "m:FechaOficializacion",
    cuit_exportador: Option<String> => "m:CuitExportador",
    razon_social: Option<String> => "m:RazonSocial",
    inv_transac_expo: Option<String> => "m:InvTransacExpo",
    items: Option<ArrayOfItem> => "m:Items",
    terceros: Option<ArrayOfTercero> => "m:Terceros",
} []);

record!(ArrayOfRectificacionPaisDestino "ArrayOfRectificacionPaisDestino" [] {
    rectificacion_pais_destino: Vec<crate::Nillable<RectificacionPaisDestino>> => "m:RectificacionPaisDestino",
} []);

record!(RectificacionPaisDestino "RectificacionPaisDestino" [] {
    id_destinacion: Option<String> => "m:IdDestinacion",
    item: i32 => "m:Item",
    codigo_pais: Option<String> => "m:CodigoPais",
    fecha_rectificacion: String => "m:FechaRectificacion",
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

operation!(AprobarDespacho => AprobarDespachoResponse, "AprobarDespacho", "m:AprobarDespacho", "AprobarDespachoResponse", "ar.gov.afip.dia.serviciosweb.WGesINV/AprobarDespacho", true, true);
operation!(DenegarDespacho => DenegarDespachoResponse, "DenegarDespacho", "m:DenegarDespacho", "DenegarDespachoResponse", "ar.gov.afip.dia.serviciosweb.WGesINV/DenegarDespacho", true, true);
operation!(AsignarEstadoVucea => AsignarEstadoVuceaResponse, "AsignarEstadoVUCEA", "m:AsignarEstadoVUCEA", "AsignarEstadoVUCEAResponse", "ar.gov.afip.dia.serviciosweb.WGesINV/AsignarEstadoVUCEA", true, true);
operation!(ConsultaVuceaPendientes => ConsultaVuceaPendientesResponse, "ConsultaVUCEAPendientes", "m:ConsultaVUCEAPendientes", "ConsultaVUCEAPendientesResponse", "ar.gov.afip.dia.serviciosweb.WGesINV/ConsultaVUCEAPendientes", true, false);
operation!(ConsultaIdTransaccionDespacho => ConsultaIdTransaccionDespachoResponse, "ConsultaIdTransaccionDespacho", "m:ConsultaIdTransaccionDespacho", "ConsultaIdTransaccionDespachoResponse", "ar.gov.afip.dia.serviciosweb.WGesINV/ConsultaIdTransaccionDespacho", true, false);
operation!(ConsultaDespachosPendientes => ConsultaDespachosPendientesResponse, "ConsultaDespachosPendientes", "m:ConsultaDespachosPendientes", "ConsultaDespachosPendientesResponse", "ar.gov.afip.dia.serviciosweb.WGesINV/ConsultaDespachosPendientes", true, false);
operation!(Dummy => DummyResponse, "Dummy", "m:Dummy", "DummyResponse", "ar.gov.afip.dia.serviciosweb.WGesINV/Dummy", false, false);
