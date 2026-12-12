//! Typed wconsdeclaracion requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wconsdeclaracion",
    namespace: "Ar.Gob.Afip.Dga.wconsdeclaracion",
    sandbox: "https://wsaduhomoext.afip.gob.ar/diav2/wconsdeclaracion/wconsdeclaracion.asmx",
    production: "https://webservicesadu.afip.gov.ar/DIAV2/wconsdeclaracion/wconsdeclaracion.asmx",
    ticket: "",
    extra_namespaces: "",
    soap12: false,
};

record!(BloqueosLista "BloqueosLista" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_bloqueos_lista_param: Option<BloqueosListaParam> => "m:argBloqueosListaParam",
} []);

record!(WsAutenticacionEmpresa "WSAutenticacionEmpresa" ["m:Token" => "token", "m:Sign" => "sign", "m:CuitEmpresaConectada" => "cuit"] {
    tipo_agente: Option<String> => "m:TipoAgente",
    rol: Option<String> => "m:Rol",
} []);

record!(BloqueosListaParam "BloqueosListaParam" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    fecha_oficializacion_desde: String => "m:FechaOficializacionDesde",
    fecha_oficializacion_hasta: String => "m:FechaOficializacionHasta",
    codigo_aduana_registro: Option<String> => "m:CodigoAduanaRegistro",
    codigo_tipo_operacion: Option<String> => "m:CodigoTipoOperacion",
    codigo_subregimen: Option<String> => "m:CodigoSubregimen",
    codigo_tipo_bloqueo: Option<String> => "m:CodigoTipoBloqueo",
    indicador_bloqueo_autorizado: Option<String> => "m:IndicadorBloqueoAutorizado",
} []);

record!(BloqueosListaResponse "BloqueosListaResponse" [] {
    bloqueos_lista_result: Option<BloqueosListaRta> => "m:BloqueosListaResult",
} []);

record!(BloqueosListaRta "BloqueosListaRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    destinaciones: Option<ArrayOfItemBloqueosLista> => "m:Destinaciones",
} []);

record!(ArrayOfMensaje "ArrayOfMensaje" [] {
    detalle_error: Vec<crate::Nillable<Mensaje>> => "m:DetalleError",
} []);

record!(Mensaje "Mensaje" [] {
    codigo: crate::Nillable<i32> => "m:Codigo",
    descripcion: Option<String> => "m:Descripcion",
    descripcion_detallada: Option<String> => "m:DescripcionDetallada",
    texto_aclaratorio: Option<String> => "m:TextoAclaratorio",
    descripcion_adicional: Option<String> => "m:DescripcionAdicional",
    parametros: Option<ArrayOfString> => "m:Parametros",
} []);

record!(ArrayOfString "ArrayOfString" [] {
    string: Vec<crate::Nillable<String>> => "m:string",
} []);

record!(ArrayOfItemBloqueosLista "ArrayOfItemBloqueosLista" [] {
    destinacion: Vec<crate::Nillable<ItemBloqueosLista>> => "m:Destinacion",
} []);

record!(ItemBloqueosLista "ItemBloqueosLista" [] {
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    fecha_oficializacion_declaracion: crate::Nillable<String> => "m:FechaOficializacionDeclaracion",
    codigo_estado_declaracion: Option<String> => "m:CodigoEstadoDeclaracion",
    fecha_estado_declaracion: crate::Nillable<String> => "m:FechaEstadoDeclaracion",
} []);

record!(BloqueosIntervenciones "BloqueosIntervenciones" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_identificador_destinacion: Option<String> => "m:argIdentificadorDestinacion",
} []);

record!(BloqueosIntervencionesResponse "BloqueosIntervencionesResponse" [] {
    bloqueos_intervenciones_result: Option<BloqueosIntervencionesRta> => "m:BloqueosIntervencionesResult",
} []);

record!(BloqueosIntervencionesRta "BloqueosIntervencionesRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    bloqueos: Option<ArrayOfItemBloqueosIntervenciones> => "m:Bloqueos",
} []);

record!(ArrayOfItemBloqueosIntervenciones "ArrayOfItemBloqueosIntervenciones" [] {
    bloqueo: Vec<crate::Nillable<ItemBloqueosIntervenciones>> => "m:Bloqueo",
} []);

record!(ItemBloqueosIntervenciones "ItemBloqueosIntervenciones" [] {
    codigo_motivo: Option<String> => "m:CodigoMotivo",
    fecha_bloqueo: crate::Nillable<String> => "m:FechaBloqueo",
    fecha_fin_bloqueo: crate::Nillable<String> => "m:FechaFinBloqueo",
    observaciones: Option<String> => "m:Observaciones",
    fecha_rechazo: crate::Nillable<String> => "m:FechaRechazo",
    observaciones_rechazo: Option<String> => "m:ObservacionesRechazo",
    descripcion_codigo_motivo: Option<String> => "m:DescripcionCodigoMotivo",
    estado_motivo_bloqueo: Option<String> => "m:EstadoMotivoBloqueo",
} []);

record!(DetalladaListaDeclaraciones "DetalladaListaDeclaraciones" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_detalladas_lista_params: Option<DetalladaListaDeclaracionesParams> => "m:argDetalladasListaParams",
} []);

record!(DetalladaListaDeclaracionesParams "DetalladaListaDeclaracionesParams" [] {
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    codigo_aduana_registro: Option<String> => "m:CodigoAduanaRegistro",
    codigo_subregimen: Option<String> => "m:CodigoSubregimen",
    fecha_oficializacion_desde: crate::Nillable<String> => "m:FechaOficializacionDesde",
    fecha_oficializacion_hasta: crate::Nillable<String> => "m:FechaOficializacionHasta",
    codigo_estado_declaracion: Option<String> => "m:CodigoEstadoDeclaracion",
    codigo_tipo_operacion: Option<String> => "m:CodigoTipoOperacion",
} []);

record!(DetalladaListaDeclaracionesResponse "DetalladaListaDeclaracionesResponse" [] {
    detallada_lista_declaraciones_result: Option<DetalladaListaDeclaracionesRta> => "m:DetalladaListaDeclaracionesResult",
} []);

record!(DetalladaListaDeclaracionesRta "DetalladaListaDeclaracionesRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    declaraciones: Option<ArrayOfDeclaracion> => "m:Declaraciones",
} []);

record!(ArrayOfDeclaracion "ArrayOfDeclaracion" [] {
    declaracion: Vec<crate::Nillable<Declaracion>> => "m:Declaracion",
} []);

record!(Declaracion "Declaracion" [] {
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    fecha_oficializacion_declaracion: String => "m:FechaOficializacionDeclaracion",
    codigo_estado_declaracion: Option<String> => "m:CodigoEstadoDeclaracion",
    fecha_estado_declaracion: crate::Nillable<String> => "m:FechaEstadoDeclaracion",
    codigo_via_transporte: Option<String> => "m:CodigoViaTransporte",
    matricula_medio_transporte: Option<String> => "m:MatriculaMedioTransporte",
} []);

record!(ConsultarCancelacionDetallada "ConsultarCancelacionDetallada" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    input_cancelacion_detallada: Option<InputCancelacionDetallada> => "m:inputCancelacionDetallada",
} []);

record!(InputCancelacionDetallada "InputCancelacionDetallada" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
} []);

record!(ConsultarCancelacionDetalladaResponse "ConsultarCancelacionDetalladaResponse" [] {
    consultar_cancelacion_detallada_result: Option<ResultadoEjecucionOfListOfCancelacionDetallada> => "m:ConsultarCancelacionDetalladaResult",
} []);

record!(ResultadoEjecucionOfListOfCancelacionDetallada "ResultadoEjecucionOfListOfCancelacionDetallada" [] {
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    resultado: Option<ArrayOfCancelacionDetallada> => "m:Resultado",
    errores: Option<ArrayOfErrorEjecucion> => "m:Errores",
} []);

record!(ArrayOfCancelacionDetallada "ArrayOfCancelacionDetallada" [] {
    cancelacion_detallada: Vec<crate::Nillable<CancelacionDetallada>> => "m:CancelacionDetallada",
} []);

record!(CancelacionDetallada "CancelacionDetallada" [] {
    destinacion_cancelada: Option<String> => "m:DestinacionCancelada",
    item_cancelado: i32 => "m:ItemCancelado",
    subitem_cancelado: i32 => "m:SubitemCancelado",
    cancelado_por: Option<String> => "m:CanceladoPor",
    item_que_cancela: i32 => "m:ItemQueCancela",
    cantidad_cancelada: crate::FixedDecimal => "m:CantidadCancelada",
    estado: Option<String> => "m:Estado",
    postembarque: Option<String> => "m:Postembarque",
    fecha_oficializacion: crate::Nillable<String> => "m:FechaOficializacion",
    fecha_cancelacion: crate::Nillable<String> => "m:FechaCancelacion",
    modalidad_cancelacion: Option<String> => "m:ModalidadCancelacion",
} []);

record!(ArrayOfErrorEjecucion "ArrayOfErrorEjecucion" [] {
    error_ejecucion: Vec<crate::Nillable<ErrorEjecucion>> => "m:ErrorEjecucion",
} []);

record!(ErrorEjecucion "ErrorEjecucion" [] {
    codigo: Option<String> => "m:Codigo",
    descripcion: Option<String> => "m:Descripcion",
} []);

record!(ConsultarDenunciasDetallada "ConsultarDenunciasDetallada" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    input_denuncia_detallada: Option<InputDenunciaDetallada> => "m:inputDenunciaDetallada",
} []);

record!(InputDenunciaDetallada "InputDenunciaDetallada" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    fecha_denuncia_desde: crate::Nillable<String> => "m:FechaDenunciaDesde",
    fecha_denuncia_hasta: crate::Nillable<String> => "m:FechaDenunciaHasta",
    numero_expediente: Option<String> => "m:NumeroExpediente",
    subregimen: Option<String> => "m:Subregimen",
    codigo_aduana: Option<String> => "m:CodigoAduana",
    codigo_motivo: Option<String> => "m:CodigoMotivo",
} []);

record!(ConsultarDenunciasDetalladaResponse "ConsultarDenunciasDetalladaResponse" [] {
    consultar_denuncias_detallada_result: Option<ResultadoEjecucionOfListOfDenunciaDetallada> => "m:ConsultarDenunciasDetalladaResult",
} []);

record!(ResultadoEjecucionOfListOfDenunciaDetallada "ResultadoEjecucionOfListOfDenunciaDetallada" [] {
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    resultado: Option<ArrayOfDenunciaDetallada> => "m:Resultado",
    errores: Option<ArrayOfErrorEjecucion> => "m:Errores",
} []);

record!(ArrayOfDenunciaDetallada "ArrayOfDenunciaDetallada" [] {
    denuncia_detallada: Vec<crate::Nillable<DenunciaDetallada>> => "m:DenunciaDetallada",
} []);

record!(DenunciaDetallada "DenunciaDetallada" [] {
    declaracion: Option<String> => "m:Declaracion",
    fecha_oficializacion: String => "m:FechaOficializacion",
    numero_denuncia: Option<String> => "m:NumeroDenuncia",
    fecha_denuncia: String => "m:FechaDenuncia",
    numero_expediente: Option<String> => "m:NumeroExpediente",
    ubicacion_expediente: Option<String> => "m:UbicacionExpediente",
    fallo: Option<String> => "m:Fallo",
    monto_abonado: crate::FixedDecimal => "m:MontoAbonado",
    ocasiona_perjuicio_fiscal: Option<String> => "m:OcasionaPerjuicioFiscal",
    numero_ome_sefia: Option<String> => "m:NumeroOMESefia",
    observaciones_denuncia: Option<String> => "m:ObservacionesDenuncia",
    lista_motivos_denuncia: Option<ArrayOfMotivoDenunciaDetallada> => "m:ListaMotivosDenuncia",
    motivos_agrupados: Option<String> => "m:MotivosAgrupados",
} []);

record!(ArrayOfMotivoDenunciaDetallada "ArrayOfMotivoDenunciaDetallada" [] {
    motivo_denuncia_detallada: Vec<crate::Nillable<MotivoDenunciaDetallada>> => "m:MotivoDenunciaDetallada",
} []);

record!(MotivoDenunciaDetallada "MotivoDenunciaDetallada" [] {
    motivo_denuncia: Option<String> => "m:MotivoDenuncia",
    observaciones_motivo_denuncia: Option<String> => "m:ObservacionesMotivoDenuncia",
} []);

record!(DetalladaCaratula "DetalladaCaratula" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_identificador_destinacion: Option<String> => "m:argIdentificadorDestinacion",
} []);

record!(DetalladaCaratulaResponse "DetalladaCaratulaResponse" [] {
    detallada_caratula_result: Option<DetalladaCaratulaRta> => "m:DetalladaCaratulaResult",
} []);

record!(DetalladaCaratulaRta "DetalladaCaratulaRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    caratula: Option<DatosCaratula> => "m:Caratula",
} []);

record!(DatosCaratula "DatosCaratula" [] {
    canal_seleccion: Option<String> => "m:CanalSeleccion",
    nombre_proveedor_destinatario: Option<String> => "m:NombreProveedorDestinatario",
    condicion_de_venta: Option<String> => "m:CondicionDeVenta",
    monto_fob_total: Option<String> => "m:MontoFobTotal",
    codigo_moneda_fob_total: Option<String> => "m:CodigoMonedaFobTotal",
    monto_flete_total: Option<String> => "m:MontoFleteTotal",
    codigo_moneda_flete: Option<String> => "m:CodigoMonedaFlete",
    monto_seguro_total: Option<String> => "m:MontoSeguroTotal",
    codigo_moneda_seguro: Option<String> => "m:CodigoMonedaSeguro",
    identificador_manifiesto: Option<String> => "m:IdentificadorManifiesto",
    codigo_documento_transporte: Option<String> => "m:CodigoDocumentoTransporte",
    cuit_agente_de_transporte: Option<String> => "m:CuitAgenteDeTransporte",
    fecha_vencimiento_temporal: String => "m:FechaVencimientoTemporal",
    fecha_arribo_mercaderia: String => "m:FechaArriboMercaderia",
    total_bultos: Option<String> => "m:TotalBultos",
    peso_bruto: Option<String> => "m:PesoBruto",
    peso_guia: Option<String> => "m:PesoGuia",
    motivo_anulacion: Option<String> => "m:MotivoAnulacion",
    ramo: Option<String> => "m:Ramo",
    verificador: Option<String> => "m:Verificador",
    nro_ruta: Option<String> => "m:NroRuta",
} []);

record!(DetalladaEstado "DetalladaEstado" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_identificador_destinacion: Option<String> => "m:argIdentificadorDestinacion",
} []);

record!(DetalladaEstadoResponse "DetalladaEstadoResponse" [] {
    detallada_estado_result: Option<DetalladaEstadoRta> => "m:DetalladaEstadoResult",
} []);

record!(DetalladaEstadoRta "DetalladaEstadoRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    estado: Option<DeclaracionDetalladaMoaEstado> => "m:Estado",
} []);

record!(DeclaracionDetalladaMoaEstado "DeclaracionDetalladaMOAEstado" [] {
    fecha_presentacion: crate::Nillable<String> => "m:FechaPresentacion",
    fecha_autorizacion_retiro: crate::Nillable<String> => "m:FechaAutorizacionRetiro",
    fecha_salida: crate::Nillable<String> => "m:FechaSalida",
    fecha_cancelacion: crate::Nillable<String> => "m:FechaCancelacion",
    fecha_oficializacion_permiso_embarque_original: crate::Nillable<String> => "m:FechaOficializacionPermisoEmbarqueOriginal",
    fecha_presentacion_permiso_embarque_original: crate::Nillable<String> => "m:FechaPresentacionPermisoEmbarqueOriginal",
    fecha_precumplido: crate::Nillable<String> => "m:FechaPrecumplido",
    fecha_registracion_cumplido: crate::Nillable<String> => "m:FechaRegistracionCumplido",
    fecha_libramiento_cumplido: crate::Nillable<String> => "m:FechaLibramientoCumplido",
    fecha_vencimiento_embarque: crate::Nillable<String> => "m:FechaVencimientoEmbarque",
    indicador_precumplido: Option<String> => "m:IndicadorPrecumplido",
    indicador_cumplido: Option<String> => "m:IndicadorCumplido",
    indicador_control_unidades_conforme: Option<String> => "m:IndicadorControlUnidadesConforme",
} []);

record!(DetalladaItems "DetalladaItems" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_identificador_destinacion: Option<String> => "m:argIdentificadorDestinacion",
} []);

record!(DetalladaItemsResponse "DetalladaItemsResponse" [] {
    detallada_items_result: Option<DetalladaItemsRta> => "m:DetalladaItemsResult",
} []);

record!(DetalladaItemsRta "DetalladaItemsRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    items: Option<ArrayOfItem> => "m:Items",
} []);

record!(ArrayOfItem "ArrayOfItem" [] {
    item: Vec<crate::Nillable<Item>> => "m:Item",
} []);

record!(Item "Item" [] {
    identificador_item: Option<String> => "m:IdentificadorItem",
    posicion_arancelaria_sim: Option<String> => "m:PosicionArancelariaSIM",
    codigo_pais_origen: Option<String> => "m:CodigoPaisOrigen",
    codigo_pais_procedencia: Option<String> => "m:CodigoPaisProcedencia",
    estado_uso_mercaderia: Option<String> => "m:EstadoUsoMercaderia",
    codigo_acuerdo: Option<String> => "m:CodigoAcuerdo",
    codigo_unidad_declarada: Option<String> => "m:CodigoUnidadDeclarada",
    cantidad_unidad_declarada: Option<String> => "m:CantidadUnidadDeclarada",
    codigo_unidad_estadistica: Option<String> => "m:CodigoUnidadEstadistica",
    cantidad_estadistica: Option<String> => "m:CantidadEstadistica",
    monto_unitario: Option<String> => "m:MontoUnitario",
    monto_fob_divisa: Option<String> => "m:MontoFobDivisa",
    monto_ajuste_incluir_dolar: Option<String> => "m:MontoAjusteIncluirDolar",
    monto_ajuste_deducir_dolar: Option<String> => "m:MontoAjusteDeducirDolar",
    monto_insumos_importacion_temporal: Option<String> => "m:MontoInsumosImportacionTemporal",
    monto_insumos_importacion_a_consumo: Option<String> => "m:MontoInsumosImportacionAConsumo",
    monto_derecho_especifico: crate::Nillable<crate::FixedDecimal> => "m:MontoDerechoEspecifico",
    cantidad_derecho_especifico: crate::Nillable<crate::FixedDecimal> => "m:CantidadDerechoEspecifico",
    monto_fob_dolares: crate::Nillable<crate::FixedDecimal> => "m:MontoFobDolares",
    peso_neto_kilos: crate::Decimal => "m:PesoNetoKilos",
    indicador_sub_item: Option<String> => "m:IndicadorSubItem",
    coeficiente: crate::Decimal => "m:Coeficiente",
    codigo_tipo_item: Option<String> => "m:CodigoTipoItem",
    monto_flete_divisa: crate::Nillable<crate::FixedDecimal> => "m:MontoFleteDivisa",
    monto_seguro_divisa: crate::Nillable<crate::FixedDecimal> => "m:MontoSeguroDivisa",
    monto_base_imponible_dolares: crate::Nillable<crate::FixedDecimal> => "m:MontoBaseImponibleDolares",
    monto_base_imponible_divisa: crate::Nillable<crate::FixedDecimal> => "m:MontoBaseImponibleDivisa",
    fecha_momento_imponible: crate::Nillable<String> => "m:FechaMomentoImponible",
} []);

record!(DetalladaLiquidacionItems "DetalladaLiquidacionItems" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_detallada_liquidacion_items: Option<DetalladaLiquidacionItemsParams> => "m:argDetalladaLiquidacionItems",
} []);

record!(DetalladaLiquidacionItemsParams "DetalladaLiquidacionItemsParams" [] {
    identificador_destinacion: Option<String> => "m:IdentificadorDestinacion",
    identificador_item: Option<String> => "m:IdentificadorItem",
} []);

record!(DetalladaLiquidacionItemsResponse "DetalladaLiquidacionItemsResponse" [] {
    detallada_liquidacion_items_result: Option<DetalladaLiquidacionItemsRta> => "m:DetalladaLiquidacionItemsResult",
} []);

record!(DetalladaLiquidacionItemsRta "DetalladaLiquidacionItemsRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    liquidaciones_item: Option<ArrayOfFilaLiquidacionesItem> => "m:LiquidacionesItem",
} []);

record!(ArrayOfFilaLiquidacionesItem "ArrayOfFilaLiquidacionesItem" [] {
    fila_liquidaciones_item: Vec<crate::Nillable<FilaLiquidacionesItem>> => "m:FilaLiquidacionesItem",
} []);

record!(FilaLiquidacionesItem "FilaLiquidacionesItem" [] {
    concepto: Option<String> => "m:Concepto",
    coeficiente_concepto: Option<String> => "m:CoeficienteConcepto",
    tipo_obligacion: Option<String> => "m:TipoObligacion",
    monto_concepto: Option<String> => "m:MontoConcepto",
    motivo_garantia: Option<String> => "m:MotivoGarantia",
    motivo_garantia_descripcion: Option<String> => "m:MotivoGarantiaDescripcion",
} []);

record!(DetalladaSubitem "DetalladaSubitem" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_detallada_subitem: Option<DetalladaSubitemsParams> => "m:argDetalladaSubitem",
} []);

record!(DetalladaSubitemsParams "DetalladaSubitemsParams" [] {
    identificador_destinacion: Option<String> => "m:IdentificadorDestinacion",
    identificador_item: Option<String> => "m:IdentificadorItem",
} []);

record!(DetalladaSubitemResponse "DetalladaSubitemResponse" [] {
    detallada_subitem_result: Option<DetalladaSubitemRta> => "m:DetalladaSubitemResult",
} []);

record!(DetalladaSubitemRta "DetalladaSubitemRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    subitems: Option<ArrayOfSubItem> => "m:Subitems",
} []);

record!(ArrayOfSubItem "ArrayOfSubItem" [] {
    sub_item: Vec<crate::Nillable<SubItem>> => "m:SubItem",
} []);

record!(SubItem "SubItem" [] {
    identificador_sub_item: Option<String> => "m:IdentificadorSubItem",
    sufijo_valor: Option<String> => "m:SufijoValor",
    codigo_unidad_declarada: Option<String> => "m:CodigoUnidadDeclarada",
    cantidad_unidad_declarada: Option<String> => "m:CantidadUnidadDeclarada",
    codigo_unidad_estadistica: Option<String> => "m:CodigoUnidadEstadistica",
    cantidad_unidad_estadistica: Option<String> => "m:CantidadUnidadEstadistica",
    precio_unitario: Option<String> => "m:PrecioUnitario",
    monto_fob_dolar: Option<String> => "m:MontoFobDolar",
} []);

record!(DetalladaDocumentos "DetalladaDocumentos" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_identificador_destinacion: Option<String> => "m:argIdentificadorDestinacion",
} []);

record!(DetalladaDocumentosResponse "DetalladaDocumentosResponse" [] {
    detallada_documentos_result: Option<DetalladaDocumentosRta> => "m:DetalladaDocumentosResult",
} []);

record!(DetalladaDocumentosRta "DetalladaDocumentosRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    documentos: Option<ArrayOfDocumentoDto> => "m:Documentos",
} []);

record!(ArrayOfDocumentoDto "ArrayOfDocumentoDTO" [] {
    documento: Vec<crate::Nillable<DocumentoDto>> => "m:Documento",
} []);

record!(DocumentoDto "DocumentoDTO" [] {
    identificador_item: i64 => "m:IdentificadorItem",
    codigo_de_documento: Option<String> => "m:CodigoDeDocumento",
    descripcion_de_documento: Option<String> => "m:DescripcionDeDocumento",
    referencia: Option<String> => "m:Referencia",
    presencia_real: Option<String> => "m:PresenciaReal",
    presencia_documento: Option<String> => "m:PresenciaDocumento",
    fecha_presentacion: String => "m:FechaPresentacion",
} []);

record!(DetalladaOtrosDatos "DetalladaOtrosDatos" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_detallada_otros_datos: Option<DetalladaOtrosDatosParams> => "m:argDetalladaOtrosDatos",
} []);

record!(DetalladaOtrosDatosParams "DetalladaOtrosDatosParams" [] {
    identificador_destinacion: Option<String> => "m:IdentificadorDestinacion",
    identificador_item: Option<String> => "m:IdentificadorItem",
} []);

record!(DetalladaOtrosDatosResponse "DetalladaOtrosDatosResponse" [] {
    detallada_otros_datos_result: Option<DetalladaOtrosDatosRta> => "m:DetalladaOtrosDatosResult",
} []);

record!(DetalladaOtrosDatosRta "DetalladaOtrosDatosRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    otros_datos: Option<OtrosDatos> => "m:OtrosDatos",
} []);

record!(OtrosDatos "OtrosDatos" [] {
    datos_complementarios: Option<ArrayOfDatoComplementarioMoaDeclaracionDetalladaOtrosDatos> => "m:DatosComplementarios",
    opciones: Option<ArrayOfDatoComplementarioMoaDeclaracionDetalladaOtrosDatos1> => "m:Opciones",
    textos: Option<ArrayOfDatoComplementarioMoaDeclaracionDetalladaOtrosDatos2> => "m:Textos",
    ventajas: Option<ArrayOfDatoComplementarioMoaDeclaracionDetalladaOtrosDatos3> => "m:Ventajas",
} []);

record!(ArrayOfDatoComplementarioMoaDeclaracionDetalladaOtrosDatos "ArrayOfDatoComplementarioMOADeclaracionDetalladaOtrosDatos" [] {
    dato_complementario: Vec<crate::Nillable<DatoComplementarioMoaDeclaracionDetalladaOtrosDatos>> => "m:DatoComplementario",
} []);

record!(DatoComplementarioMoaDeclaracionDetalladaOtrosDatos "DatoComplementarioMOADeclaracionDetalladaOtrosDatos" [] {
    codigo_dato: Option<String> => "m:CodigoDato",
    descripcion: Option<String> => "m:Descripcion",
    referencia: Option<String> => "m:Referencia",
} []);

record!(ArrayOfDatoComplementarioMoaDeclaracionDetalladaOtrosDatos1 "ArrayOfDatoComplementarioMOADeclaracionDetalladaOtrosDatos1" [] {
    opcion: Vec<crate::Nillable<DatoComplementarioMoaDeclaracionDetalladaOtrosDatos>> => "m:Opcion",
} []);

record!(ArrayOfDatoComplementarioMoaDeclaracionDetalladaOtrosDatos2 "ArrayOfDatoComplementarioMOADeclaracionDetalladaOtrosDatos2" [] {
    texto: Vec<crate::Nillable<DatoComplementarioMoaDeclaracionDetalladaOtrosDatos>> => "m:Texto",
} []);

record!(ArrayOfDatoComplementarioMoaDeclaracionDetalladaOtrosDatos3 "ArrayOfDatoComplementarioMOADeclaracionDetalladaOtrosDatos3" [] {
    ventajas: Vec<crate::Nillable<DatoComplementarioMoaDeclaracionDetalladaOtrosDatos>> => "m:Ventajas",
} []);

record!(DetalladaBultos "DetalladaBultos" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_identificador_destinacion: Option<String> => "m:argIdentificadorDestinacion",
} []);

record!(DetalladaBultosResponse "DetalladaBultosResponse" [] {
    detallada_bultos_result: Option<DetalladaBultosRta> => "m:DetalladaBultosResult",
} []);

record!(DetalladaBultosRta "DetalladaBultosRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    bultos: Option<ArrayOfFilaGrillaBultos> => "m:Bultos",
} []);

record!(ArrayOfFilaGrillaBultos "ArrayOfFilaGrillaBultos" [] {
    bulto: Vec<crate::Nillable<FilaGrillaBultos>> => "m:Bulto",
} []);

record!(FilaGrillaBultos "FilaGrillaBultos" [] {
    codigo_embalaje: Option<String> => "m:CodigoEmbalaje",
    descripcion_codigo_embalaje: Option<String> => "m:DescripcionCodigoEmbalaje",
    codigo_tipo_embalaje: Option<String> => "m:CodigoTipoEmbalaje",
    descripcion_codigo_tipo_embalaje: Option<String> => "m:DescripcionCodigoTipoEmbalaje",
    cantidad_cumplida: crate::FixedDecimal => "m:CantidadCumplida",
    peso_cumplido: crate::FixedDecimal => "m:PesoCumplido",
    cantidad_pre_cumplida: crate::FixedDecimal => "m:CantidadPreCumplida",
    peso_pre_cumplido: crate::FixedDecimal => "m:PesoPreCumplido",
} []);

record!(DetalladaTituloTransporte "DetalladaTituloTransporte" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_identificador_destinacion: Option<String> => "m:argIdentificadorDestinacion",
} []);

record!(DetalladaTituloTransporteResponse "DetalladaTituloTransporteResponse" [] {
    detallada_titulo_transporte_result: Option<DetalladaTituloTransporteRta> => "m:DetalladaTituloTransporteResult",
} []);

record!(DetalladaTituloTransporteRta "DetalladaTituloTransporteRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    titulo: Option<FilaGrillaTitulos> => "m:Titulo",
} []);

record!(FilaGrillaTitulos "FilaGrillaTitulos" [] {
    prefijo_documento_transporte: Option<String> => "m:PrefijoDocumentoTransporte",
    numero_titulo: Option<String> => "m:NumeroTitulo",
    manifiesto: Option<String> => "m:Manifiesto",
    estado_manifiesto: Option<String> => "m:EstadoManifiesto",
    fecha_presentacion_tramite: crate::Nillable<String> => "m:FechaPresentacionTramite",
    lineas_mercaderia: Option<ArrayOfFilaGrillaLineasMercaderia> => "m:LineasMercaderia",
} []);

record!(ArrayOfFilaGrillaLineasMercaderia "ArrayOfFilaGrillaLineasMercaderia" [] {
    linea_mercaderia: Vec<crate::Nillable<FilaGrillaLineasMercaderia>> => "m:LineaMercaderia",
} []);

record!(FilaGrillaLineasMercaderia "FilaGrillaLineasMercaderia" [] {
    numero_linea: i32 => "m:NumeroLinea",
    codigo_embalaje: Option<String> => "m:CodigoEmbalaje",
    tipo_embalaje: Option<String> => "m:TipoEmbalaje",
    cantidad_parcial: i32 => "m:CantidadParcial",
    cantidad_total_mercaderia: i32 => "m:CantidadTotalMercaderia",
    peso_volumen_manifestado: crate::FixedDecimal => "m:PesoVolumenManifestado",
    cantidad_faltante_sobrante: i32 => "m:CantidadFaltanteSobrante",
    identificador_titulo_fraccionado: Option<String> => "m:IdentificadorTituloFraccionado",
    condicion_contenedor: Option<String> => "m:CondicionContenedor",
    contendores: Option<ArrayOfFilaGrillaContenedores> => "m:Contendores",
} []);

record!(ArrayOfFilaGrillaContenedores "ArrayOfFilaGrillaContenedores" [] {
    contenedor: Vec<crate::Nillable<FilaGrillaContenedores>> => "m:Contenedor",
} []);

record!(FilaGrillaContenedores "FilaGrillaContenedores" [] {
    identificador_contenedor: Option<String> => "m:IdentificadorContenedor",
    puesta_a_bordo: Option<String> => "m:PuestaABordo",
    cantidad_acondicionada: i32 => "m:CantidadAcondicionada",
    peso_acondicionado: crate::FixedDecimal => "m:PesoAcondicionado",
} []);

record!(DetalladaLiquidaciones "DetalladaLiquidaciones" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_identificador_destinacion: Option<String> => "m:argIdentificadorDestinacion",
} []);

record!(DetalladaLiquidacionesResponse "DetalladaLiquidacionesResponse" [] {
    detallada_liquidaciones_result: Option<DetalladaLiquidacionRta> => "m:DetalladaLiquidacionesResult",
} []);

record!(DetalladaLiquidacionRta "DetalladaLiquidacionRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    liquidaciones_destinacion: Option<ArrayOfLiquidacion> => "m:LiquidacionesDestinacion",
} []);

record!(ArrayOfLiquidacion "ArrayOfLiquidacion" [] {
    liquidacion: Vec<crate::Nillable<Liquidacion>> => "m:Liquidacion",
} []);

record!(Liquidacion "Liquidacion" [] {
    identificador_liquidacion: Option<String> => "m:IdentificadorLiquidacion",
    codigo_motivo: Option<String> => "m:CodigoMotivo",
    codigo_estado: Option<String> => "m:CodigoEstado",
    codigo_moneda: Option<String> => "m:CodigoMoneda",
    cotizacion: Option<String> => "m:Cotizacion",
    total_garantizado: crate::FixedDecimal => "m:TotalGarantizado",
    total_pagado: crate::FixedDecimal => "m:TotalPagado",
    total_liquidado: crate::FixedDecimal => "m:TotalLiquidado",
} []);

record!(DetalladaLiquidacionesDetalle "DetalladaLiquidacionesDetalle" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_detallada_liquidaciones_detalle: Option<DetalladaLiquidacionesDetalleParams> => "m:argDetalladaLiquidacionesDetalle",
} []);

record!(DetalladaLiquidacionesDetalleParams "DetalladaLiquidacionesDetalleParams" [] {
    identificador_destinacion: Option<String> => "m:IdentificadorDestinacion",
    identificador_liquidacion: Option<String> => "m:IdentificadorLiquidacion",
} []);

record!(DetalladaLiquidacionesDetalleResponse "DetalladaLiquidacionesDetalleResponse" [] {
    detallada_liquidaciones_detalle_result: Option<DetalladaLiquidacionDetalleRta> => "m:DetalladaLiquidacionesDetalleResult",
} []);

record!(DetalladaLiquidacionDetalleRta "DetalladaLiquidacionDetalleRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    liquidacion_detalle: Option<ArrayOfConceptoLiquidacion> => "m:LiquidacionDetalle",
} []);

record!(ArrayOfConceptoLiquidacion "ArrayOfConceptoLiquidacion" [] {
    concepto_liquidacion: Vec<crate::Nillable<ConceptoLiquidacion>> => "m:ConceptoLiquidacion",
} []);

record!(ConceptoLiquidacion "ConceptoLiquidacion" [] {
    codigo_concepto: Option<String> => "m:CodigoConcepto",
    codigo_motivo_garantia: Option<String> => "m:CodigoMotivoGarantia",
    fecha_vencimiento_motivo: Option<String> => "m:FechaVencimientoMotivo",
    tipo_obligacion: Option<String> => "m:TipoObligacion",
    tipo_obligacion_descripcion: Option<String> => "m:TipoObligacionDescripcion",
    monto_garantizado: crate::FixedDecimal => "m:MontoGarantizado",
    monto_pagado: crate::FixedDecimal => "m:MontoPagado",
    monto_liquidado: crate::FixedDecimal => "m:MontoLiquidado",
} []);

record!(DetalladaLiquidacionesBoletas "DetalladaLiquidacionesBoletas" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_detallada_liq_boletas: Option<DetalladaLiqBoletasParams> => "m:argDetalladaLiqBoletas",
} []);

record!(DetalladaLiqBoletasParams "DetalladaLiqBoletasParams" [] {
    identificador_destinacion: Option<String> => "m:IdentificadorDestinacion",
    identificador_liquidacion: Option<String> => "m:IdentificadorLiquidacion",
} []);

record!(DetalladaLiquidacionesBoletasResponse "DetalladaLiquidacionesBoletasResponse" [] {
    detallada_liquidaciones_boletas_result: Option<DetalladaLiqBoletasRta> => "m:DetalladaLiquidacionesBoletasResult",
} []);

record!(DetalladaLiqBoletasRta "DetalladaLiqBoletasRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    liquidacion_boletas: Option<ArrayOfBoletas> => "m:LiquidacionBoletas",
} []);

record!(ArrayOfBoletas "ArrayOfBoletas" [] {
    boletas: Vec<crate::Nillable<Boletas>> => "m:Boletas",
} []);

record!(Boletas "Boletas" [] {
    identificador_boleta_deposito: Option<String> => "m:IdentificadorBoletaDeposito",
    monto_pagado: Option<String> => "m:MontoPagado",
    codigo_moneda: Option<String> => "m:CodigoMoneda",
} []);

record!(DetalladaLiquidacionesBoletasDetalle "DetalladaLiquidacionesBoletasDetalle" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_detallada_liq_boletas_detalle: Option<DetalladaLiqBoletasDetalleParams> => "m:argDetalladaLiqBoletasDetalle",
} []);

record!(DetalladaLiqBoletasDetalleParams "DetalladaLiqBoletasDetalleParams" [] {
    identificador_destinacion: Option<String> => "m:IdentificadorDestinacion",
    identificador_liquidacion: Option<String> => "m:IdentificadorLiquidacion",
    identificador_boleta_deposito: Option<String> => "m:IdentificadorBoletaDeposito",
} []);

record!(DetalladaLiquidacionesBoletasDetalleResponse "DetalladaLiquidacionesBoletasDetalleResponse" [] {
    detallada_liquidaciones_boletas_detalle_result: Option<DetalladaLiqBoletaDetalleRta> => "m:DetalladaLiquidacionesBoletasDetalleResult",
} []);

record!(DetalladaLiqBoletaDetalleRta "DetalladaLiqBoletaDetalleRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    liquidacion_bleta_detalle: Option<ArrayOfBoletaDetalle> => "m:LiquidacionBletaDetalle",
} []);

record!(ArrayOfBoletaDetalle "ArrayOfBoletaDetalle" [] {
    boleta_detalle: Vec<crate::Nillable<BoletaDetalle>> => "m:BoletaDetalle",
} []);

record!(BoletaDetalle "BoletaDetalle" [] {
    codigo_concepto: Option<String> => "m:CodigoConcepto",
    monto_total_pagado: Option<String> => "m:MontoTotalPagado",
} []);

record!(DetalladaLiquidacionesGarantias "DetalladaLiquidacionesGarantias" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_detallada_liquidaciones_garantias: Option<DetalladaLiquidacionesGarantiasParams> => "m:argDetalladaLiquidacionesGarantias",
} []);

record!(DetalladaLiquidacionesGarantiasParams "DetalladaLiquidacionesGarantiasParams" [] {
    identificador_destinacion: Option<String> => "m:IdentificadorDestinacion",
    identificador_liquidacion: Option<String> => "m:IdentificadorLiquidacion",
} []);

record!(DetalladaLiquidacionesGarantiasResponse "DetalladaLiquidacionesGarantiasResponse" [] {
    detallada_liquidaciones_garantias_result: Option<DetalladaLiqGarantiasRta> => "m:DetalladaLiquidacionesGarantiasResult",
} []);

record!(DetalladaLiqGarantiasRta "DetalladaLiqGarantiasRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    liquidacion_garantias: Option<ArrayOfGarantia> => "m:LiquidacionGarantias",
} []);

record!(ArrayOfGarantia "ArrayOfGarantia" [] {
    garantia: Vec<crate::Nillable<Garantia>> => "m:Garantia",
} []);

record!(Garantia "Garantia" [] {
    identificador_garantia: Option<String> => "m:IdentificadorGarantia",
    codigo_tipo: Option<String> => "m:CodigoTipo",
    codigo_clase: Option<String> => "m:CodigoClase",
    codigo_motivo: Option<String> => "m:CodigoMotivo",
    importe: Option<String> => "m:Importe",
    codigo_moneda: Option<String> => "m:CodigoMoneda",
} []);

record!(DetalladaLiquidacionesGarantiasDetalle "DetalladaLiquidacionesGarantiasDetalle" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_detallada_liquidaciones_garantias_detalle: Option<DetalladaLiquidacionesGarantiasDetalleParams> => "m:argDetalladaLiquidacionesGarantiasDetalle",
} []);

record!(DetalladaLiquidacionesGarantiasDetalleParams "DetalladaLiquidacionesGarantiasDetalleParams" [] {
    identificador_destinacion: Option<String> => "m:IdentificadorDestinacion",
    identificador_liquidacion: Option<String> => "m:IdentificadorLiquidacion",
    identificador_garantia: Option<String> => "m:IdentificadorGarantia",
} []);

record!(DetalladaLiquidacionesGarantiasDetalleResponse "DetalladaLiquidacionesGarantiasDetalleResponse" [] {
    detallada_liquidaciones_garantias_detalle_result: Option<DetalladaLiqGarantiaDetalleRta> => "m:DetalladaLiquidacionesGarantiasDetalleResult",
} []);

record!(DetalladaLiqGarantiaDetalleRta "DetalladaLiqGarantiaDetalleRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    liquidacion_garantia_detalle: Option<ArrayOfGarantiaDetalle> => "m:LiquidacionGarantiaDetalle",
} []);

record!(ArrayOfGarantiaDetalle "ArrayOfGarantiaDetalle" [] {
    garantia_detalle: Vec<crate::Nillable<GarantiaDetalle>> => "m:GarantiaDetalle",
} []);

record!(GarantiaDetalle "GarantiaDetalle" [] {
    codigo_motivo: Option<String> => "m:CodigoMotivo",
    codigo_concepto: Option<String> => "m:CodigoConcepto",
    importe_afectado: Option<String> => "m:ImporteAfectado",
} []);

record!(SimiDjaiListaDeclaraciones "SimiDjaiListaDeclaraciones" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_simi_djai_lista_params: Option<SimiDjaiListaDeclaracionesParams> => "m:argSimiDjaiListaParams",
} []);

record!(SimiDjaiListaDeclaracionesParams "SimiDjaiListaDeclaracionesParams" [] {
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    fecha_oficializacion_desde: crate::Nillable<String> => "m:FechaOficializacionDesde",
    fecha_oficializacion_hasta: crate::Nillable<String> => "m:FechaOficializacionHasta",
    codigo_estado_declaracion: Option<String> => "m:CodigoEstadoDeclaracion",
    codigo_aduana_registro: Option<String> => "m:CodigoAduanaRegistro",
} []);

record!(SimiDjaiListaDeclaracionesResponse "SimiDjaiListaDeclaracionesResponse" [] {
    simi_djai_lista_declaraciones_result: Option<SimiDjaiListaDeclaracionesRta> => "m:SimiDjaiListaDeclaracionesResult",
} []);

record!(SimiDjaiListaDeclaracionesRta "SimiDjaiListaDeclaracionesRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    declaraciones: Option<ArrayOfFilaGrillaDeclaraciones> => "m:Declaraciones",
} []);

record!(ArrayOfFilaGrillaDeclaraciones "ArrayOfFilaGrillaDeclaraciones" [] {
    declaracion_detallada: Vec<crate::Nillable<FilaGrillaDeclaraciones>> => "m:DeclaracionDetallada",
} []);

record!(FilaGrillaDeclaraciones "FilaGrillaDeclaraciones" [] {
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    codigo_estado_declaracion: Option<String> => "m:CodigoEstadoDeclaracion",
    fecha_estado_declaracion: crate::Nillable<String> => "m:FechaEstadoDeclaracion",
    motivo_anulacion: Option<String> => "m:MotivoAnulacion",
    fecha_oficializacion: crate::Nillable<String> => "m:FechaOficializacion",
    vencimiento_simi: crate::Nillable<String> => "m:VencimientoSimi",
    indice_lna: Option<String> => "m:IndiceLNA",
    fecha_vencimiendo_lna: crate::Nillable<String> => "m:FechaVencimiendoLNA",
    indice_la: Option<String> => "m:IndiceLA",
    fecha_vencimiendo_la: crate::Nillable<String> => "m:FechaVencimiendoLA",
    indice_djcp: Option<String> => "m:IndiceDJCP",
    fecha_vencimiento_djcp: crate::Nillable<String> => "m:FechaVencimientoDJCP",
    indicador_cantidad_pendiente_cancelacion: Option<String> => "m:IndicadorCantidadPendienteCancelacion",
    indicador_informa_bcra: Option<String> => "m:IndicadorInformaBcra",
    fecha_informa_bcra: crate::Nillable<String> => "m:FechaInformaBcra",
    fecha_mlc_ini: crate::Nillable<String> => "m:FechaMLCIni",
    plazo_mlc_ini: crate::Nillable<i64> => "m:PlazoMLCIni",
    fecha_mlc_def: crate::Nillable<String> => "m:FechaMLCDef",
    plazo_mlc_def: crate::Nillable<i64> => "m:PlazoMLCDef",
} []);

record!(SimiDjaiItems "SimiDjaiItems" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_identificador_declaracion: Option<String> => "m:argIdentificadorDeclaracion",
} []);

record!(SimiDjaiItemsResponse "SimiDjaiItemsResponse" [] {
    simi_djai_items_result: Option<SimiDjaiItemsRta> => "m:SimiDjaiItemsResult",
} []);

record!(SimiDjaiItemsRta "SimiDjaiItemsRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    items: Option<ArrayOfItemSimiDjai> => "m:Items",
} []);

record!(ArrayOfItemSimiDjai "ArrayOfItemSimiDjai" [] {
    item: Vec<crate::Nillable<ItemSimiDjai>> => "m:Item",
} []);

record!(ItemSimiDjai "ItemSimiDjai" [] {
    identificador_item: Option<String> => "m:IdentificadorItem",
    posicion_arancelaria_sim: Option<String> => "m:PosicionArancelariaSIM",
    vencimiento_lna: crate::Nillable<String> => "m:VencimientoLNA",
    vencimiento_la: crate::Nillable<String> => "m:VencimientoLA",
    vencimiento_djcp: crate::Nillable<String> => "m:VencimientoDJCP",
    codigo_unidad_declarada: Option<String> => "m:CodigoUnidadDeclarada",
    cantidad_unidad_declarada: Option<String> => "m:CantidadUnidadDeclarada",
    saldo: Option<String> => "m:Saldo",
    contiene_subitems: Option<String> => "m:ContieneSubitems",
} []);

record!(SimiDjaiSubitems "SimiDjaiSubitems" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_simi_djai_subitems_params: Option<SimiDjaiSubitemsParams> => "m:argSimiDjaiSubitemsParams",
} []);

record!(SimiDjaiSubitemsParams "SimiDjaiSubitemsParams" [] {
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    identificador_item: Option<String> => "m:IdentificadorItem",
} []);

record!(SimiDjaiSubitemsResponse "SimiDjaiSubitemsResponse" [] {
    simi_djai_subitems_result: Option<SimiDjaiSubitemsRta> => "m:SimiDjaiSubitemsResult",
} []);

record!(SimiDjaiSubitemsRta "SimiDjaiSubitemsRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    subitems: Option<ArrayOfSubitemSimiDjai> => "m:Subitems",
} []);

record!(ArrayOfSubitemSimiDjai "ArrayOfSubitemSimiDjai" [] {
    subitem: Vec<crate::Nillable<SubitemSimiDjai>> => "m:Subitem",
} []);

record!(SubitemSimiDjai "SubitemSimiDjai" [] {
    identificador_sub_item: Option<String> => "m:IdentificadorSubItem",
    fecha_vencimiento_lna: String => "m:FechaVencimientoLNA",
    fecha_vencimiento_la: String => "m:FechaVencimientoLA",
    fecha_vencimiento_djcp: String => "m:FechaVencimientoDJCP",
    cantidad_declarada: Option<String> => "m:CantidadDeclarada",
    saldo: Option<String> => "m:Saldo",
} []);

record!(SimiDjaiCancelaciones "SimiDjaiCancelaciones" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_simi_djai_cancelaciones_params: Option<SimiDjaiCancelacionesParams> => "m:argSimiDjaiCancelacionesParams",
} []);

record!(SimiDjaiCancelacionesParams "SimiDjaiCancelacionesParams" [] {
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    identificador_item: Option<String> => "m:IdentificadorItem",
    identificador_sub_item: Option<String> => "m:IdentificadorSubItem",
} []);

record!(SimiDjaiCancelacionesResponse "SimiDjaiCancelacionesResponse" [] {
    simi_djai_cancelaciones_result: Option<SimiDjaiCancelacionesRta> => "m:SimiDjaiCancelacionesResult",
} []);

record!(SimiDjaiCancelacionesRta "SimiDjaiCancelacionesRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    cancelaciones: Option<ArrayOfCancelacionSimiDjai> => "m:Cancelaciones",
} []);

record!(ArrayOfCancelacionSimiDjai "ArrayOfCancelacionSimiDjai" [] {
    cancelacion: Vec<crate::Nillable<CancelacionSimiDjai>> => "m:Cancelacion",
} []);

record!(CancelacionSimiDjai "CancelacionSimiDjai" [] {
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    identificador_item: Option<String> => "m:IdentificadorItem",
    identificador_subitem: Option<String> => "m:IdentificadorSubitem",
    identificador_destinacion: Option<String> => "m:IdentificadorDestinacion",
    identificador_item_destinacion: Option<String> => "m:IdentificadorItemDestinacion",
    identificador_subitem_destinacion: Option<String> => "m:IdentificadorSubitemDestinacion",
    fecha_oficializacion_destinacion: String => "m:FechaOficializacionDestinacion",
    cantidad: Option<String> => "m:Cantidad",
    codigo_estado_declaracion: Option<String> => "m:CodigoEstadoDeclaracion",
    fecha_oficializacion_declaracion: String => "m:FechaOficializacionDeclaracion",
} []);

record!(DestinacionesExpoCumplidasLista "DestinacionesExpoCumplidasLista" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_dest_expo_cumplidas_lista_params: Option<DestinacionesExpoCumplidasListaParams> => "m:argDestExpoCumplidasListaParams",
} []);

record!(DestinacionesExpoCumplidasListaParams "DestinacionesExpoCumplidasListaParams" [] {
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    fecha_cumplido_desde: crate::Nillable<String> => "m:FechaCumplidoDesde",
    fecha_cumplido_hasta: crate::Nillable<String> => "m:FechaCumplidoHasta",
} []);

record!(DestinacionesExpoCumplidasListaResponse "DestinacionesExpoCumplidasListaResponse" [] {
    destinaciones_expo_cumplidas_lista_result: Option<DestinacionesExpoCumplidasListaRta> => "m:DestinacionesExpoCumplidasListaResult",
} []);

record!(DestinacionesExpoCumplidasListaRta "DestinacionesExpoCumplidasListaRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    declaraciones: Option<ArrayOfExpoCumplidasDeclaracion> => "m:Declaraciones",
} []);

record!(ArrayOfExpoCumplidasDeclaracion "ArrayOfExpoCumplidasDeclaracion" [] {
    declaracion: Vec<crate::Nillable<ExpoCumplidasDeclaracion>> => "m:Declaracion",
} []);

record!(ExpoCumplidasDeclaracion "ExpoCumplidasDeclaracion" [] {
    identificador_destinacion: Option<String> => "m:IdentificadorDestinacion",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    fecha_oficializacion: crate::Nillable<String> => "m:FechaOficializacion",
    codigo_estado_destinacion: Option<String> => "m:CodigoEstadoDestinacion",
    fecha_cumplido: crate::Nillable<String> => "m:FechaCumplido",
    indicador_cumplido_conforme: Option<String> => "m:IndicadorCumplidoConforme",
    indicador_unidad_conforme: Option<String> => "m:IndicadorUnidadConforme",
    bultos: Option<ExpoCumplidasBultos> => "m:Bultos",
    items: Option<ArrayOfExpoCumplidasItem> => "m:Items",
} []);

record!(ExpoCumplidasBultos "ExpoCumplidasBultos" [] {
    cantidad_declarada: crate::FixedDecimal => "m:CantidadDeclarada",
    cantidad_precumplido: crate::FixedDecimal => "m:CantidadPrecumplido",
    cantidad_cumplido: crate::FixedDecimal => "m:CantidadCumplido",
    peso_cumplido: crate::FixedDecimal => "m:PesoCumplido",
    peso_precumplido: crate::FixedDecimal => "m:PesoPrecumplido",
} []);

record!(ArrayOfExpoCumplidasItem "ArrayOfExpoCumplidasItem" [] {
    item: Vec<crate::Nillable<ExpoCumplidasItem>> => "m:Item",
} []);

record!(ExpoCumplidasItem "ExpoCumplidasItem" [] {
    identificador_item: crate::FixedDecimal => "m:IdentificadorItem",
    cantidad_declarado: crate::FixedDecimal => "m:CantidadDeclarado",
    cantidad_cumplido: crate::FixedDecimal => "m:CantidadCumplido",
} []);

record!(ZonaFrancaListaDeclaraciones "ZonaFrancaListaDeclaraciones" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_zona_franca_lista_declaraciones_params: Option<ZonaFrancaListaDeclaracionesParams> => "m:argZonaFrancaListaDeclaracionesParams",
} []);

record!(ZonaFrancaListaDeclaracionesParams "ZonaFrancaListaDeclaracionesParams" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    fecha_oficializacion_desde: crate::Nillable<String> => "m:FechaOficializacionDesde",
    fecha_oficializacion_hasta: crate::Nillable<String> => "m:FechaOficializacionHasta",
    codigo_aduana_registro: Option<String> => "m:CodigoAduanaRegistro",
    codigo_tipo_operacion: Option<String> => "m:CodigoTipoOperacion",
    codigo_subregimen: Option<String> => "m:CodigoSubregimen",
} []);

record!(ZonaFrancaListaDeclaracionesResponse "ZonaFrancaListaDeclaracionesResponse" [] {
    zona_franca_lista_declaraciones_result: Option<ZonaFrancaListaDeclaracionesRta> => "m:ZonaFrancaListaDeclaracionesResult",
} []);

record!(ZonaFrancaListaDeclaracionesRta "ZonaFrancaListaDeclaracionesRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    declaraciones: Option<ArrayOfDeclaracionZf> => "m:Declaraciones",
} []);

record!(ArrayOfDeclaracionZf "ArrayOfDeclaracionZF" [] {
    declaracion: Vec<crate::Nillable<DeclaracionZf>> => "m:Declaracion",
} []);

record!(DeclaracionZf "DeclaracionZF" [] {
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    codigo_estado_declaracion: Option<String> => "m:CodigoEstadoDeclaracion",
    fecha_estado_declaracion: crate::Nillable<String> => "m:FechaEstadoDeclaracion",
    fecha_oficializacion_declaracion: crate::Nillable<String> => "m:FechaOficializacionDeclaracion",
    fecha_vencimiento_declaracion: crate::Nillable<String> => "m:FechaVencimientoDeclaracion",
    aduana: Option<String> => "m:Aduana",
    tiene_pendientes: Option<String> => "m:TienePendientes",
    es_venta_minorista: Option<String> => "m:EsVentaMinorista",
} []);

record!(ZonaFrancaItems "ZonaFrancaItems" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_identificador_declaracion: Option<String> => "m:argIdentificadorDeclaracion",
} []);

record!(ZonaFrancaItemsResponse "ZonaFrancaItemsResponse" [] {
    zona_franca_items_result: Option<ZonaFrancaItemsRta> => "m:ZonaFrancaItemsResult",
} []);

record!(ZonaFrancaItemsRta "ZonaFrancaItemsRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    items: Option<ArrayOfItemZf> => "m:Items",
} []);

record!(ArrayOfItemZf "ArrayOfItemZF" [] {
    item: Vec<crate::Nillable<ItemZf>> => "m:Item",
} []);

record!(ItemZf "ItemZF" [] {
    numero_item: Option<String> => "m:NumeroItem",
    pos_arancelaria: Option<String> => "m:PosArancelaria",
    unidad: Option<String> => "m:Unidad",
    desc_unidad: Option<String> => "m:DescUnidad",
    cantidad: Option<String> => "m:Cantidad",
    saldo: Option<String> => "m:Saldo",
    tiene_sub_items: Option<String> => "m:TieneSubItems",
} []);

record!(ZonaFrancaSubitems "ZonaFrancaSubitems" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_zona_franca_subitems_params: Option<ZonaFrancaSubitemsParams> => "m:argZonaFrancaSubitemsParams",
} []);

record!(ZonaFrancaSubitemsParams "ZonaFrancaSubitemsParams" [] {
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    identificador_item: Option<String> => "m:IdentificadorItem",
} []);

record!(ZonaFrancaSubitemsResponse "ZonaFrancaSubitemsResponse" [] {
    zona_franca_subitems_result: Option<ZonaFrancaSubitemsRta> => "m:ZonaFrancaSubitemsResult",
} []);

record!(ZonaFrancaSubitemsRta "ZonaFrancaSubitemsRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    subitems: Option<ArrayOfSubItemZf> => "m:Subitems",
} []);

record!(ArrayOfSubItemZf "ArrayOfSubItemZF" [] {
    subitem: Vec<crate::Nillable<SubItemZf>> => "m:Subitem",
} []);

record!(SubItemZf "SubItemZF" [] {
    numero_item: Option<String> => "m:NumeroItem",
    numero_subitem: Option<String> => "m:NumeroSubitem",
    cantidad: Option<String> => "m:Cantidad",
    saldo: Option<String> => "m:Saldo",
} []);

record!(ZonaFrancaCanceladasPorDecla "ZonaFrancaCanceladasPorDecla" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_zona_franca_canceladas_por_decla_params: Option<ZonaFrancaCanceladasPorDeclaParams> => "m:argZonaFrancaCanceladasPorDeclaParams",
} []);

record!(ZonaFrancaCanceladasPorDeclaParams "ZonaFrancaCanceladasPorDeclaParams" [] {
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    identificador_item: Option<String> => "m:IdentificadorItem",
} []);

record!(ZonaFrancaCanceladasPorDeclaResponse "ZonaFrancaCanceladasPorDeclaResponse" [] {
    zona_franca_canceladas_por_decla_result: Option<ZonaFrancaCanceladasPorDeclaRta> => "m:ZonaFrancaCanceladasPorDeclaResult",
} []);

record!(ZonaFrancaCanceladasPorDeclaRta "ZonaFrancaCanceladasPorDeclaRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    declaraciones: Option<ArrayOfZonaFrancaCanceladasPorDecla> => "m:Declaraciones",
} []);

record!(ArrayOfZonaFrancaCanceladasPorDecla "ArrayOfZonaFrancaCanceladasPorDecla" [] {
    declaracion: Vec<crate::Nillable<ZonaFrancaCanceladasPorDeclaData>> => "m:Declaracion",
} []);

record!(ZonaFrancaCanceladasPorDeclaData "ZonaFrancaCanceladasPorDecla" [] {
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    numero_item: Option<String> => "m:NumeroItem",
    numero_subitem: Option<String> => "m:NumeroSubitem",
    ncm: Option<String> => "m:NCM",
    fecha_precumplido: crate::Nillable<String> => "m:FechaPrecumplido",
    fecha_cumplimiento_libramiento: crate::Nillable<String> => "m:FechaCumplimientoLibramiento",
    numero_certificado: Option<String> => "m:NumeroCertificado",
    expediente_tipificacion: Option<String> => "m:ExpedienteTipificacion",
    cantidad_cancelada: crate::FixedDecimal => "m:CantidadCancelada",
} []);

record!(ZonaFrancaQueCancelanDecla "ZonaFrancaQueCancelanDecla" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_zona_franca_que_cancelan_decla_params: Option<ZonaFrancaQueCancelanDeclaParams> => "m:argZonaFrancaQueCancelanDeclaParams",
} []);

record!(ZonaFrancaQueCancelanDeclaParams "ZonaFrancaQueCancelanDeclaParams" [] {
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    identificador_item: Option<String> => "m:IdentificadorItem",
    identificador_subitem: Option<String> => "m:IdentificadorSubitem",
} []);

record!(ZonaFrancaQueCancelanDeclaResponse "ZonaFrancaQueCancelanDeclaResponse" [] {
    zona_franca_que_cancelan_decla_result: Option<ZonaFrancaQueCancelanDeclaRta> => "m:ZonaFrancaQueCancelanDeclaResult",
} []);

record!(ZonaFrancaQueCancelanDeclaRta "ZonaFrancaQueCancelanDeclaRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    declaraciones: Option<ArrayOfZonaFrancaCanceladasPorDecla> => "m:Declaraciones",
} []);

record!(PenListaNovedades "PENListaNovedades" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_novedad_electronica_lista_params: Option<NovedadElectronicaListaParams> => "m:argNovedadElectronicaListaParams",
} []);

record!(NovedadElectronicaListaParams "NovedadElectronicaListaParams" [] {
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    cuit_empresa: Option<String> => "m:CuitEmpresa",
} []);

record!(PenListaNovedadesResponse "PENListaNovedadesResponse" [] {
    pen_lista_novedades_result: Option<NovedadElectronicaListaRta> => "m:PENListaNovedadesResult",
} []);

record!(NovedadElectronicaListaRta "NovedadElectronicaListaRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    lista_novedades_electronicas: Option<ArrayOfNovedadesMoapen> => "m:ListaNovedadesElectronicas",
} []);

record!(ArrayOfNovedadesMoapen "ArrayOfNovedadesMOAPEN" [] {
    novedad_electronica: Vec<crate::Nillable<NovedadesMoapen>> => "m:NovedadElectronica",
} []);

record!(NovedadesMoapen "NovedadesMOAPEN" [] {
    identificador_externo_declaracion: Option<String> => "m:IdentificadorExternoDeclaracion",
    cuit_imex: Option<String> => "m:CuitImex",
    cuit_desp: Option<String> => "m:CuitDesp",
    estado_declaracion: Option<String> => "m:EstadoDeclaracion",
    fecha_registro: Option<String> => "m:FechaRegistro",
    usuario_registro: Option<String> => "m:UsuarioRegistro",
    categoria: Option<String> => "m:Categoria",
    indicador_notificacion: Option<String> => "m:IndicadorNotificacion",
    fecha_notificacion: crate::Nillable<String> => "m:FechaNotificacion",
    visibilidad: Option<String> => "m:Visibilidad",
    texto_novedad: Option<String> => "m:TextoNovedad",
    aduana: Option<String> => "m:Aduana",
    lot: Option<String> => "m:Lot",
} []);

record!(Intervenciones3OrgLista "Intervenciones3OrgLista" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_intervenciones3_org_lista_param: Option<Intervenciones3OrgListaParams> => "m:argIntervenciones3OrgListaParam",
} []);

record!(Intervenciones3OrgListaParams "Intervenciones3OrgListaParams" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    fecha_oficializacion_desde: String => "m:FechaOficializacionDesde",
    fecha_oficializacion_hasta: String => "m:FechaOficializacionHasta",
    codigo_aduana_registro: Option<String> => "m:CodigoAduanaRegistro",
    codigo_tipo_operacion: Option<String> => "m:CodigoTipoOperacion",
    codigo_subregimen: Option<String> => "m:CodigoSubregimen",
} []);

record!(Intervenciones3OrgListaResponse "Intervenciones3OrgListaResponse" [] {
    intervenciones3_org_lista_result: Option<Intervenciones3OrgListaRta> => "m:Intervenciones3OrgListaResult",
} []);

record!(Intervenciones3OrgListaRta "Intervenciones3OrgListaRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    intervenciones: Option<ArrayOfDestinacionIntervencion> => "m:Intervenciones",
} []);

record!(ArrayOfDestinacionIntervencion "ArrayOfDestinacionIntervencion" [] {
    intervencion: Vec<crate::Nillable<DestinacionIntervencion>> => "m:Intervencion",
} []);

record!(DestinacionIntervencion "DestinacionIntervencion" [] {
    identificador_destinacion: Option<String> => "m:IdentificadorDestinacion",
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    fecha_oficializacion: crate::Nillable<String> => "m:FechaOficializacion",
    codigo_estado: Option<String> => "m:CodigoEstado",
    fecha_estado: crate::Nillable<String> => "m:FechaEstado",
    fecha_vencimiento: crate::Nillable<String> => "m:FechaVencimiento",
} []);

record!(Intervencion3OrgDetalle "Intervencion3OrgDetalle" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_identificador_destinacion: Option<String> => "m:argIdentificadorDestinacion",
} []);

record!(Intervencion3OrgDetalleResponse "Intervencion3OrgDetalleResponse" [] {
    intervencion3_org_detalle_result: Option<Intervencion3OrgDetalleRta> => "m:Intervencion3OrgDetalleResult",
} []);

record!(Intervencion3OrgDetalleRta "Intervencion3OrgDetalleRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    intervenciones_detalle: Option<ArrayOfDestinacionIntervencionDetalleItem> => "m:IntervencionesDetalle",
} []);

record!(ArrayOfDestinacionIntervencionDetalleItem "ArrayOfDestinacionIntervencionDetalleItem" [] {
    destinacion: Vec<crate::Nillable<DestinacionIntervencionDetalleItem>> => "m:Destinacion",
} []);

record!(DestinacionIntervencionDetalleItem "DestinacionIntervencionDetalleItem" [] {
    codigo_intervencion: Option<String> => "m:CodigoIntervencion",
    codigo_estado: Option<String> => "m:CodigoEstado",
    descripcion_estado: Option<String> => "m:DescripcionEstado",
    fecha_auto_obs: crate::Nillable<String> => "m:FechaAutoObs",
    observaciones: Option<String> => "m:Observaciones",
} []);

record!(SuspensivasListaDeclaraciones "SuspensivasListaDeclaraciones" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_suspensivas_lista_declaraciones_params: Option<SuspensivasListaDeclaracionesParams> => "m:argSuspensivasListaDeclaracionesParams",
} []);

record!(SuspensivasListaDeclaracionesParams "SuspensivasListaDeclaracionesParams" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    fecha_oficializacion_desde: String => "m:FechaOficializacionDesde",
    fecha_oficializacion_hasta: String => "m:FechaOficializacionHasta",
    codigo_aduana_registro: Option<String> => "m:CodigoAduanaRegistro",
    codigo_tipo_operacion: Option<String> => "m:CodigoTipoOperacion",
    codigo_subregimen: Option<String> => "m:CodigoSubregimen",
} []);

record!(SuspensivasListaDeclaracionesResponse "SuspensivasListaDeclaracionesResponse" [] {
    suspensivas_lista_declaraciones_result: Option<SuspensivasListaDeclaracionesRta> => "m:SuspensivasListaDeclaracionesResult",
} []);

record!(SuspensivasListaDeclaracionesRta "SuspensivasListaDeclaracionesRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    lista_suspensivas: Option<ArrayOfSuspensivasItemDeclaraciones> => "m:ListaSuspensivas",
} []);

record!(ArrayOfSuspensivasItemDeclaraciones "ArrayOfSuspensivasItemDeclaraciones" [] {
    declaracion: Vec<crate::Nillable<SuspensivasItemDeclaraciones>> => "m:Declaracion",
} []);

record!(SuspensivasItemDeclaraciones "SuspensivasItemDeclaraciones" [] {
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    codigo_estado_declaracion: Option<String> => "m:CodigoEstadoDeclaracion",
    fecha_oficializacio_declaracion: crate::Nillable<String> => "m:FechaOficializacioDeclaracion",
    fecha_vencimiento_declaracion: crate::Nillable<String> => "m:FechaVencimientoDeclaracion",
    cantidad_pendiente: Option<String> => "m:CantidadPendiente",
    codigo_aduana_registro: Option<String> => "m:CodigoAduanaRegistro",
} []);

record!(SuspensivasItems "SuspensivasItems" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_identificador_declaracion: Option<String> => "m:argIdentificadorDeclaracion",
} []);

record!(SuspensivasItemsResponse "SuspensivasItemsResponse" [] {
    suspensivas_items_result: Option<SuspensivasItemsRta> => "m:SuspensivasItemsResult",
} []);

record!(SuspensivasItemsRta "SuspensivasItemsRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    items: Option<ArrayOfItemSuspensivas> => "m:Items",
} []);

record!(ArrayOfItemSuspensivas "ArrayOfItemSuspensivas" [] {
    item: Vec<crate::Nillable<ItemSuspensivas>> => "m:Item",
} []);

record!(ItemSuspensivas "ItemSuspensivas" [] {
    identificador_item: Option<String> => "m:IdentificadorItem",
    posicion_arancelaria_sim: Option<String> => "m:PosicionArancelariaSIM",
    codigo_unidad_declarada: Option<String> => "m:CodigoUnidadDeclarada",
    cod_um: Option<String> => "m:CodUM",
    cantidad: crate::FixedDecimal => "m:Cantidad",
    saldo: crate::FixedDecimal => "m:Saldo",
} []);

record!(SuspensivasSubitems "SuspensivasSubitems" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_suspensivas_subitems: Option<SuspensivasSubitemsParams> => "m:argSuspensivasSubitems",
} []);

record!(SuspensivasSubitemsParams "SuspensivasSubitemsParams" [] {
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    numero_item: Option<String> => "m:NumeroItem",
} []);

record!(SuspensivasSubitemsResponse "SuspensivasSubitemsResponse" [] {
    suspensivas_subitems_result: Option<SuspensivasSubitemsRta> => "m:SuspensivasSubitemsResult",
} []);

record!(SuspensivasSubitemsRta "SuspensivasSubitemsRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    sub_items: Option<ArrayOfSubitemSuspensivas> => "m:SubItems",
} []);

record!(ArrayOfSubitemSuspensivas "ArrayOfSubitemSuspensivas" [] {
    subitem_suspensivas: Vec<crate::Nillable<SubitemSuspensivas>> => "m:SubitemSuspensivas",
} []);

record!(SubitemSuspensivas "SubitemSuspensivas" [] {
    numero_item: Option<String> => "m:NumeroItem",
    numero_subitem: Option<String> => "m:NumeroSubitem",
    cantidad: crate::FixedDecimal => "m:Cantidad",
    saldo: crate::FixedDecimal => "m:Saldo",
} []);

record!(SuspensivasCancelaciones "SuspensivasCancelaciones" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_suspensivas_cancelaciones_params: Option<SuspensivasCancelacionesParams> => "m:argSuspensivasCancelacionesParams",
} []);

record!(SuspensivasCancelacionesParams "SuspensivasCancelacionesParams" [] {
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    numero_item: Option<String> => "m:NumeroItem",
    numero_sub_item: Option<String> => "m:NumeroSubItem",
} []);

record!(SuspensivasCancelacionesResponse "SuspensivasCancelacionesResponse" [] {
    suspensivas_cancelaciones_result: Option<SuspensivasCancelacionesRta> => "m:SuspensivasCancelacionesResult",
} []);

record!(SuspensivasCancelacionesRta "SuspensivasCancelacionesRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    cancelaciones: Option<ArrayOfCancelacionSuspensivas> => "m:Cancelaciones",
} []);

record!(ArrayOfCancelacionSuspensivas "ArrayOfCancelacionSuspensivas" [] {
    cancelacion_suspensivas: Vec<crate::Nillable<CancelacionSuspensivas>> => "m:CancelacionSuspensivas",
} []);

record!(CancelacionSuspensivas "CancelacionSuspensivas" [] {
    definitiva: Option<String> => "m:Definitiva",
    numero_item: Option<String> => "m:NumeroItem",
    numero_subitem: Option<String> => "m:NumeroSubitem",
    estado: Option<String> => "m:Estado",
    fecha_oficializacion: String => "m:FechaOficializacion",
    fecha_precumplido: String => "m:FechaPrecumplido",
    fecha_libramiento: String => "m:FechaLibramiento",
    factor: Option<String> => "m:Factor",
    ctc: Option<String> => "m:CTC",
    cantidad: crate::Decimal => "m:Cantidad",
    tipo: Option<String> => "m:Tipo",
} []);

record!(DetalladaCaratulaOfic "DetalladaCaratulaOfic" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_identificador_declaracion: Option<String> => "m:argIdentificadorDeclaracion",
} []);

record!(DetalladaCaratulaOficResponse "DetalladaCaratulaOficResponse" [] {
    detallada_caratula_ofic_result: Option<DetalladaCaratulaOficRta> => "m:DetalladaCaratulaOficResult",
} []);

record!(DetalladaCaratulaOficRta "DetalladaCaratulaOficRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    caratula: Option<InfoAdicioanlDdtCaratula> => "m:Caratula",
} []);

record!(InfoAdicioanlDdtCaratula "InfoAdicioanlDdtCaratula" [] {
    codigo_aduana_destino: Option<String> => "m:CodigoAduanaDestino",
    codigo_pais_destino: Option<String> => "m:CodigoPaisDestino",
    codigo_pais_transporte: Option<String> => "m:CodigoPaisTransporte",
    marca_bultos: Option<String> => "m:MarcaBultos",
    codigo_embalaje: Option<String> => "m:CodigoEmbalaje",
    cantidad_dias_autorizacion_suspensiva: Option<String> => "m:CantidadDiasAutorizacionSuspensiva",
    motivo_destinacion_suspensiva: Option<String> => "m:MotivoDestinacionSuspensiva",
    identificador_propio: Option<String> => "m:IdentificadorPropio",
} []);

record!(DetalladaSubitemOfic "DetalladaSubitemOfic" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_detallada_subitem_ofic: Option<DetalladaSubitemOficParams> => "m:argDetalladaSubitemOfic",
} []);

record!(DetalladaSubitemOficParams "DetalladaSubitemOficParams" [] {
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    identificador_item: Option<String> => "m:IdentificadorItem",
} []);

record!(DetalladaSubitemOficResponse "DetalladaSubitemOficResponse" [] {
    detallada_subitem_ofic_result: Option<DetalladaSubitemOficRta> => "m:DetalladaSubitemOficResult",
} []);

record!(DetalladaSubitemOficRta "DetalladaSubitemOficRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    subitems: Option<ArrayOfInfoAdicioanlDdtSubItem> => "m:Subitems",
} []);

record!(ArrayOfInfoAdicioanlDdtSubItem "ArrayOfInfoAdicioanlDdtSubItem" [] {
    subitem: Vec<crate::Nillable<InfoAdicioanlDdtSubItem>> => "m:Subitem",
} []);

record!(InfoAdicioanlDdtSubItem "InfoAdicioanlDdtSubItem" [] {
    identificador_sub_item: i32 => "m:IdentificadorSubItem",
    cantidad_derecho_especifico: crate::FixedDecimal => "m:CantidadDerechoEspecifico",
    monto_fob_divisa: crate::FixedDecimal => "m:MontoFobDivisa",
} []);

record!(ConsultarBloqueosSedi "ConsultarBloqueosSEDI" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    input_bloqueo_sedi: Option<InputBloqueoSedi> => "m:inputBloqueoSEDI",
} []);

record!(InputBloqueoSedi "InputBloqueoSEDI" [] {
    id_destinacion: Option<String> => "m:IdDestinacion",
    item: crate::Nillable<i16> => "m:Item",
    sub_item: crate::Nillable<i16> => "m:SubItem",
    codigo_bloqueo: Option<String> => "m:CodigoBloqueo",
} []);

record!(ConsultarBloqueosSediResponse "ConsultarBloqueosSEDIResponse" [] {
    consultar_bloqueos_sedi_result: Option<ResultadoEjecucionOfListOfBloqueoSedi> => "m:ConsultarBloqueosSEDIResult",
} []);

record!(ResultadoEjecucionOfListOfBloqueoSedi "ResultadoEjecucionOfListOfBloqueoSEDI" [] {
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    resultado: Option<ArrayOfBloqueoSedi> => "m:Resultado",
    errores: Option<ArrayOfErrorEjecucion> => "m:Errores",
} []);

record!(ArrayOfBloqueoSedi "ArrayOfBloqueoSEDI" [] {
    bloqueo_sedi: Vec<crate::Nillable<BloqueoSedi>> => "m:BloqueoSEDI",
} []);

record!(BloqueoSedi "BloqueoSEDI" [] {
    id_destinacion: Option<String> => "m:IdDestinacion",
    item: crate::Nillable<i16> => "m:Item",
    sub_item: crate::Nillable<i16> => "m:SubItem",
    codigo_bloqueo: Option<String> => "m:CodigoBloqueo",
    codigo_estado: Option<String> => "m:CodigoEstado",
    observaciones: Option<String> => "m:Observaciones",
    fecha_ultima_actualizacion: crate::Nillable<String> => "m:FechaUltimaActualizacion",
} []);

record!(Dummy "Dummy" [] {

} []);

record!(DummyResponse "DummyResponse" [] {
    dummy_result: Option<ResultadoEjecucionDummy> => "m:DummyResult",
} []);

record!(ResultadoEjecucionDummy "ResultadoEjecucionDummy" [] {
    app_server: Option<String> => "m:AppServer",
    db_server: Option<String> => "m:DbServer",
    auth_server: Option<String> => "m:AuthServer",
} []);

operation!(BloqueosLista => BloqueosListaResponse, "BloqueosLista", "m:BloqueosLista", "BloqueosListaResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/BloqueosLista", true, false);
operation!(BloqueosIntervenciones => BloqueosIntervencionesResponse, "BloqueosIntervenciones", "m:BloqueosIntervenciones", "BloqueosIntervencionesResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/BloqueosIntervenciones", true, false);
operation!(DetalladaListaDeclaraciones => DetalladaListaDeclaracionesResponse, "DetalladaListaDeclaraciones", "m:DetalladaListaDeclaraciones", "DetalladaListaDeclaracionesResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/DetalladaListaDeclaraciones", true, false);
operation!(ConsultarCancelacionDetallada => ConsultarCancelacionDetalladaResponse, "ConsultarCancelacionDetallada", "m:ConsultarCancelacionDetallada", "ConsultarCancelacionDetalladaResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/ConsultarCancelacionDetallada", true, false);
operation!(ConsultarDenunciasDetallada => ConsultarDenunciasDetalladaResponse, "ConsultarDenunciasDetallada", "m:ConsultarDenunciasDetallada", "ConsultarDenunciasDetalladaResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/ConsultarDenunciasDetallada", true, false);
operation!(DetalladaCaratula => DetalladaCaratulaResponse, "DetalladaCaratula", "m:DetalladaCaratula", "DetalladaCaratulaResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/DetalladaCaratula", true, false);
operation!(DetalladaEstado => DetalladaEstadoResponse, "DetalladaEstado", "m:DetalladaEstado", "DetalladaEstadoResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/DetalladaEstado", true, false);
operation!(DetalladaItems => DetalladaItemsResponse, "DetalladaItems", "m:DetalladaItems", "DetalladaItemsResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/DetalladaItems", true, false);
operation!(DetalladaLiquidacionItems => DetalladaLiquidacionItemsResponse, "DetalladaLiquidacionItems", "m:DetalladaLiquidacionItems", "DetalladaLiquidacionItemsResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/DetalladaLiquidacionItems", true, false);
operation!(DetalladaSubitem => DetalladaSubitemResponse, "DetalladaSubitem", "m:DetalladaSubitem", "DetalladaSubitemResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/DetalladaSubitem", true, false);
operation!(DetalladaDocumentos => DetalladaDocumentosResponse, "DetalladaDocumentos", "m:DetalladaDocumentos", "DetalladaDocumentosResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/DetalladaDocumentos", true, false);
operation!(DetalladaOtrosDatos => DetalladaOtrosDatosResponse, "DetalladaOtrosDatos", "m:DetalladaOtrosDatos", "DetalladaOtrosDatosResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/DetalladaOtrosDatos", true, false);
operation!(DetalladaBultos => DetalladaBultosResponse, "DetalladaBultos", "m:DetalladaBultos", "DetalladaBultosResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/DetalladaBultos", true, false);
operation!(DetalladaTituloTransporte => DetalladaTituloTransporteResponse, "DetalladaTituloTransporte", "m:DetalladaTituloTransporte", "DetalladaTituloTransporteResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/DetalladaTituloTransporte", true, false);
operation!(DetalladaLiquidaciones => DetalladaLiquidacionesResponse, "DetalladaLiquidaciones", "m:DetalladaLiquidaciones", "DetalladaLiquidacionesResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/DetalladaLiquidaciones", true, false);
operation!(DetalladaLiquidacionesDetalle => DetalladaLiquidacionesDetalleResponse, "DetalladaLiquidacionesDetalle", "m:DetalladaLiquidacionesDetalle", "DetalladaLiquidacionesDetalleResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/DetalladaLiquidacionesDetalle", true, false);
operation!(DetalladaLiquidacionesBoletas => DetalladaLiquidacionesBoletasResponse, "DetalladaLiquidacionesBoletas", "m:DetalladaLiquidacionesBoletas", "DetalladaLiquidacionesBoletasResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/DetalladaLiquidacionesBoletas", true, false);
operation!(DetalladaLiquidacionesBoletasDetalle => DetalladaLiquidacionesBoletasDetalleResponse, "DetalladaLiquidacionesBoletasDetalle", "m:DetalladaLiquidacionesBoletasDetalle", "DetalladaLiquidacionesBoletasDetalleResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/DetalladaLiquidacionesBoletasDetalle", true, false);
operation!(DetalladaLiquidacionesGarantias => DetalladaLiquidacionesGarantiasResponse, "DetalladaLiquidacionesGarantias", "m:DetalladaLiquidacionesGarantias", "DetalladaLiquidacionesGarantiasResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/DetalladaLiquidacionesGarantias", true, false);
operation!(DetalladaLiquidacionesGarantiasDetalle => DetalladaLiquidacionesGarantiasDetalleResponse, "DetalladaLiquidacionesGarantiasDetalle", "m:DetalladaLiquidacionesGarantiasDetalle", "DetalladaLiquidacionesGarantiasDetalleResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/DetalladaLiquidacionesGarantiasDetalle", true, false);
operation!(SimiDjaiListaDeclaraciones => SimiDjaiListaDeclaracionesResponse, "SimiDjaiListaDeclaraciones", "m:SimiDjaiListaDeclaraciones", "SimiDjaiListaDeclaracionesResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/SimiDjaiListaDeclaraciones", true, false);
operation!(SimiDjaiItems => SimiDjaiItemsResponse, "SimiDjaiItems", "m:SimiDjaiItems", "SimiDjaiItemsResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/SimiDjaiItems", true, false);
operation!(SimiDjaiSubitems => SimiDjaiSubitemsResponse, "SimiDjaiSubitems", "m:SimiDjaiSubitems", "SimiDjaiSubitemsResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/SimiDjaiSubitems", true, false);
operation!(SimiDjaiCancelaciones => SimiDjaiCancelacionesResponse, "SimiDjaiCancelaciones", "m:SimiDjaiCancelaciones", "SimiDjaiCancelacionesResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/SimiDjaiCancelaciones", true, false);
operation!(DestinacionesExpoCumplidasLista => DestinacionesExpoCumplidasListaResponse, "DestinacionesExpoCumplidasLista", "m:DestinacionesExpoCumplidasLista", "DestinacionesExpoCumplidasListaResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/DestinacionesExpoCumplidasLista", true, false);
operation!(ZonaFrancaListaDeclaraciones => ZonaFrancaListaDeclaracionesResponse, "ZonaFrancaListaDeclaraciones", "m:ZonaFrancaListaDeclaraciones", "ZonaFrancaListaDeclaracionesResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/ZonaFrancaListaDeclaraciones", true, false);
operation!(ZonaFrancaItems => ZonaFrancaItemsResponse, "ZonaFrancaItems", "m:ZonaFrancaItems", "ZonaFrancaItemsResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/ZonaFrancaItems", true, false);
operation!(ZonaFrancaSubitems => ZonaFrancaSubitemsResponse, "ZonaFrancaSubitems", "m:ZonaFrancaSubitems", "ZonaFrancaSubitemsResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/ZonaFrancaSubitems", true, false);
operation!(ZonaFrancaCanceladasPorDecla => ZonaFrancaCanceladasPorDeclaResponse, "ZonaFrancaCanceladasPorDecla", "m:ZonaFrancaCanceladasPorDecla", "ZonaFrancaCanceladasPorDeclaResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/ZonaFrancaCanceladasPorDecla", true, false);
operation!(ZonaFrancaQueCancelanDecla => ZonaFrancaQueCancelanDeclaResponse, "ZonaFrancaQueCancelanDecla", "m:ZonaFrancaQueCancelanDecla", "ZonaFrancaQueCancelanDeclaResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/ZonaFrancaQueCancelanDecla", true, false);
operation!(PenListaNovedades => PenListaNovedadesResponse, "PENListaNovedades", "m:PENListaNovedades", "PENListaNovedadesResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/PENListaNovedades", true, false);
operation!(Intervenciones3OrgLista => Intervenciones3OrgListaResponse, "Intervenciones3OrgLista", "m:Intervenciones3OrgLista", "Intervenciones3OrgListaResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/Intervenciones3OrgLista", true, false);
operation!(Intervencion3OrgDetalle => Intervencion3OrgDetalleResponse, "Intervencion3OrgDetalle", "m:Intervencion3OrgDetalle", "Intervencion3OrgDetalleResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/Intervencion3OrgDetalle", true, false);
operation!(SuspensivasListaDeclaraciones => SuspensivasListaDeclaracionesResponse, "SuspensivasListaDeclaraciones", "m:SuspensivasListaDeclaraciones", "SuspensivasListaDeclaracionesResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/SuspensivasListaDeclaraciones", true, false);
operation!(SuspensivasItems => SuspensivasItemsResponse, "SuspensivasItems", "m:SuspensivasItems", "SuspensivasItemsResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/SuspensivasItems", true, false);
operation!(SuspensivasSubitems => SuspensivasSubitemsResponse, "SuspensivasSubitems", "m:SuspensivasSubitems", "SuspensivasSubitemsResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/SuspensivasSubitems", true, false);
operation!(SuspensivasCancelaciones => SuspensivasCancelacionesResponse, "SuspensivasCancelaciones", "m:SuspensivasCancelaciones", "SuspensivasCancelacionesResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/SuspensivasCancelaciones", true, false);
operation!(DetalladaCaratulaOfic => DetalladaCaratulaOficResponse, "DetalladaCaratulaOfic", "m:DetalladaCaratulaOfic", "DetalladaCaratulaOficResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/DetalladaCaratulaOfic", true, false);
operation!(DetalladaSubitemOfic => DetalladaSubitemOficResponse, "DetalladaSubitemOfic", "m:DetalladaSubitemOfic", "DetalladaSubitemOficResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/DetalladaSubitemOfic", true, false);
operation!(ConsultarBloqueosSedi => ConsultarBloqueosSediResponse, "ConsultarBloqueosSEDI", "m:ConsultarBloqueosSEDI", "ConsultarBloqueosSEDIResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/ConsultarBloqueosSEDI", true, false);
operation!(Dummy => DummyResponse, "Dummy", "m:Dummy", "DummyResponse", "Ar.Gob.Afip.Dga.wconsdeclaracion/Dummy", false, false);
