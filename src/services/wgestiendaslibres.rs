//! Typed wgestiendaslibres requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wgestiendaslibres",
    namespace: "Ar.Gob.Afip.Dga.wGesTiendasLibres",
    sandbox: "https://wsaduhomoext.afip.gob.ar/diav2/wgestiendaslibres/wgestiendaslibres.asmx",
    production: "https://webservicesadu.afip.gob.ar/diav2/wgestiendaslibres/wgestiendaslibres.asmx",
    ticket: "",
    extra_namespaces: "",
    soap12: false,
};

record!(IngresarMercaderia "IngresarMercaderia" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_ingresar_mercaderia_params: Option<IngresarMercaderiaParams> => "m:argIngresarMercaderiaParams",
} []);

record!(WsAutenticacionEmpresa "WSAutenticacionEmpresa" ["m:Token" => "token", "m:Sign" => "sign", "m:CuitEmpresaConectada" => "cuit"] {
    tipo_agente: Option<String> => "m:TipoAgente",
    rol: Option<String> => "m:Rol",
} []);

record!(IngresarMercaderiaParams "IngresarMercaderiaParams" [] {
    aduana: Option<String> => "m:aduana",
    lugar_operativo: Option<String> => "m:lugarOperativo",
    id_comprobante: Option<String> => "m:idComprobante",
    origen: Option<String> => "m:origen",
    comprobante_asociado: Option<String> => "m:comprobanteAsociado",
    transaccion: Option<String> => "m:transaccion",
    lista_mercaderia_ingresada: Option<ArrayOfMercaderiaIngresada> => "m:ListaMercaderiaIngresada",
} []);

record!(ArrayOfMercaderiaIngresada "ArrayOfMercaderiaIngresada" [] {
    mercaderia_ingresada: Vec<crate::Nillable<MercaderiaIngresada>> => "m:MercaderiaIngresada",
} []);

record!(MercaderiaIngresada "MercaderiaIngresada" [] {
    ncm: Option<String> => "m:NCM",
    cod_producto: Option<String> => "m:codProducto",
    desc_producto: Option<String> => "m:descProducto",
    cantidad: crate::FixedDecimal => "m:cantidad",
    valor_unitario_dol: crate::FixedDecimal => "m:valorUnitarioDol",
} []);

record!(IngresarMercaderiaResponse "IngresarMercaderiaResponse" [] {
    ingresar_mercaderia_result: Option<IngresarMercaderiaRta> => "m:IngresarMercaderiaResult",
} []);

record!(IngresarMercaderiaRta "IngresarMercaderiaRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    id: Option<String> => "m:id",
    id_movimiento: Option<String> => "m:idMovimiento",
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

record!(VentaMercaderia "VentaMercaderia" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_venta_mercaderia_params: Option<VentaMercaderiaParams> => "m:argVentaMercaderiaParams",
} []);

record!(VentaMercaderiaParams "VentaMercaderiaParams" [] {
    aduana: Option<String> => "m:aduana",
    lugar_operativo: Option<String> => "m:lugarOperativo",
    tipo_local: Option<String> => "m:tipoLocal",
    doc_identidad: Option<String> => "m:docIdentidad",
    nacionalidad: Option<String> => "m:nacionalidad",
    edad: i32 => "m:edad",
    tipo_comprobante: Option<String> => "m:tipoComprobante",
    nro_comprobante: Option<String> => "m:nroComprobante",
    ind_contingencia: Option<String> => "m:indContingencia",
    nro_vuelo: Option<String> => "m:nroVuelo",
    lista_mercaderia_vendida: Option<ArrayOfMercaderiaVendida> => "m:listaMercaderiaVendida",
    transaccion: Option<String> => "m:transaccion",
} []);

record!(ArrayOfMercaderiaVendida "ArrayOfMercaderiaVendida" [] {
    mercaderia_vendida: Vec<crate::Nillable<MercaderiaVendida>> => "m:MercaderiaVendida",
} []);

record!(MercaderiaVendida "MercaderiaVendida" [] {
    ncm: Option<String> => "m:NCM",
    cod_producto: Option<String> => "m:codProducto",
    desc_producto: Option<String> => "m:descProducto",
    origen: Option<String> => "m:origen",
    cantidad: crate::FixedDecimal => "m:cantidad",
    valor_unitario_dol: crate::FixedDecimal => "m:valorUnitarioDol",
} []);

record!(VentaMercaderiaResponse "VentaMercaderiaResponse" [] {
    venta_mercaderia_result: Option<VentaMercaderiaRta> => "m:VentaMercaderiaResult",
} []);

record!(VentaMercaderiaRta "VentaMercaderiaRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    id_movimiento: Option<String> => "m:idMovimiento",
} []);

record!(TrasladarMercaderia "TrasladarMercaderia" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_trasladar_mercaderia_params: Option<TrasladarMercaderiaParams> => "m:argTrasladarMercaderiaParams",
} []);

record!(TrasladarMercaderiaParams "TrasladarMercaderiaParams" [] {
    aduana_origen: Option<String> => "m:aduanaOrigen",
    lugar_operativo_origen: Option<String> => "m:lugarOperativoOrigen",
    aduana_destino: Option<String> => "m:aduanaDestino",
    lugar_operativo_destino: Option<String> => "m:lugarOperativoDestino",
    valor_total_mercaderia: crate::FixedDecimal => "m:valorTotalMercaderia",
    nro_poliza: Option<String> => "m:nroPoliza",
    nro_carro: Option<String> => "m:nroCarro",
    tipo_traslado: Option<String> => "m:tipoTraslado",
    transaccion: Option<String> => "m:transaccion",
    lista_mercaderia_retl: Option<ArrayOfMercaderiaRetl> => "m:listaMercaderiaRETL",
} []);

record!(ArrayOfMercaderiaRetl "ArrayOfMercaderiaRETL" [] {
    mercaderia_retl: Vec<crate::Nillable<MercaderiaRetl>> => "m:MercaderiaRETL",
} []);

record!(MercaderiaRetl "MercaderiaRETL" [] {
    ncm: Option<String> => "m:NCM",
    cod_producto: Option<String> => "m:codProducto",
    desc_producto: Option<String> => "m:descProducto",
    origen: Option<String> => "m:origen",
    cantidad: crate::FixedDecimal => "m:cantidad",
} []);

record!(TrasladarMercaderiaResponse "TrasladarMercaderiaResponse" [] {
    trasladar_mercaderia_result: Option<TrasladarMercaderiaRta> => "m:TrasladarMercaderiaResult",
} []);

record!(TrasladarMercaderiaRta "TrasladarMercaderiaRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    id_retl: Option<String> => "m:IdRETL",
    id_movimiento: Option<String> => "m:idMovimiento",
} []);

record!(DestruirMercaderia "DestruirMercaderia" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_destruir_mercaderia_params: Option<DestruirMercaderiaParams> => "m:argDestruirMercaderiaParams",
} []);

record!(DestruirMercaderiaParams "DestruirMercaderiaParams" [] {
    aduana: Option<String> => "m:aduana",
    lugar_operativo: Option<String> => "m:lugarOperativo",
    id_comprobante: Option<String> => "m:idComprobante",
    lista_mercaderia_destruida: Option<ArrayOfMercaderiaDestruida> => "m:listaMercaderiaDestruida",
    transaccion: Option<String> => "m:transaccion",
} []);

record!(ArrayOfMercaderiaDestruida "ArrayOfMercaderiaDestruida" [] {
    mercaderia_destruida: Vec<crate::Nillable<MercaderiaDestruida>> => "m:MercaderiaDestruida",
} []);

record!(MercaderiaDestruida "MercaderiaDestruida" [] {
    ncm: Option<String> => "m:NCM",
    cod_producto: Option<String> => "m:codProducto",
    desc_producto: Option<String> => "m:descProducto",
    origen: Option<String> => "m:origen",
    cantidad: crate::FixedDecimal => "m:cantidad",
} []);

record!(DestruirMercaderiaResponse "DestruirMercaderiaResponse" [] {
    destruir_mercaderia_result: Option<DestruirMercaderiaRta> => "m:DestruirMercaderiaResult",
} []);

record!(DestruirMercaderiaRta "DestruirMercaderiaRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    id_movimiento: Option<String> => "m:idMovimiento",
} []);

record!(DevolverMercaderia "DevolverMercaderia" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_devolver_mercaderia_params: Option<DevolverMercaderiaParams> => "m:argDevolverMercaderiaParams",
} []);

record!(DevolverMercaderiaParams "DevolverMercaderiaParams" [] {
    aduana: Option<String> => "m:aduana",
    lugar_operativo: Option<String> => "m:lugarOperativo",
    origen: Option<String> => "m:origen",
    id_comprobante: Option<String> => "m:idComprobante",
    id_acta: Option<String> => "m:idActa",
    lista_mercaderia_devuelta: Option<ArrayOfMercaderiaDevuelta> => "m:listaMercaderiaDevuelta",
    transaccion: Option<String> => "m:transaccion",
} []);

record!(ArrayOfMercaderiaDevuelta "ArrayOfMercaderiaDevuelta" [] {
    mercaderia_devuelta: Vec<crate::Nillable<MercaderiaDevuelta>> => "m:MercaderiaDevuelta",
} []);

record!(MercaderiaDevuelta "MercaderiaDevuelta" [] {
    ncm: Option<String> => "m:NCM",
    cod_producto: Option<String> => "m:codProducto",
    desc_producto: Option<String> => "m:descProducto",
    cantidad: crate::FixedDecimal => "m:cantidad",
} []);

record!(DevolverMercaderiaResponse "DevolverMercaderiaResponse" [] {
    devolver_mercaderia_result: Option<DevolverMercaderiaRta> => "m:DevolverMercaderiaResult",
} []);

record!(DevolverMercaderiaRta "DevolverMercaderiaRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    id_movimiento: Option<String> => "m:idMovimiento",
} []);

record!(RegistrarNotaDebitoCredito "RegistrarNotaDebitoCredito" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_registrar_nota_debito_credito_params: Option<RegistrarNotaDebitoCreditoParams> => "m:argRegistrarNotaDebitoCreditoParams",
} []);

record!(RegistrarNotaDebitoCreditoParams "RegistrarNotaDebitoCreditoParams" [] {
    aduana: Option<String> => "m:aduana",
    lugar_operativo: Option<String> => "m:lugarOperativo",
    aduana_destino: Option<String> => "m:aduanaDestino",
    lugar_operativo_destino: Option<String> => "m:lugarOperativoDestino",
    tipo_comprobante: Option<String> => "m:tipoComprobante",
    nro_comprobante: Option<String> => "m:nroComprobante",
    fecha_comprobante: String => "m:fechaComprobante",
    tipo_comprobante_asociado: Option<String> => "m:tipoComprobanteAsociado",
    nro_comprobante_asociado: Option<String> => "m:nroComprobanteAsociado",
    tipo_local: Option<String> => "m:tipoLocal",
    ind_contingencia: Option<String> => "m:indContingencia",
    transaccion: Option<String> => "m:transaccion",
    lista_mercaderia_nota_debito_credito: Option<ArrayOfMercaderiaNotaDebitoCredito> => "m:listaMercaderiaNotaDebitoCredito",
} []);

record!(ArrayOfMercaderiaNotaDebitoCredito "ArrayOfMercaderiaNotaDebitoCredito" [] {
    mercaderia_nota_debito_credito: Vec<crate::Nillable<MercaderiaNotaDebitoCredito>> => "m:MercaderiaNotaDebitoCredito",
} []);

record!(MercaderiaNotaDebitoCredito "MercaderiaNotaDebitoCredito" [] {
    ncm: Option<String> => "m:NCM",
    cod_producto: Option<String> => "m:codProducto",
    desc_producto: Option<String> => "m:descProducto",
    origen: Option<String> => "m:origen",
    cantidad: crate::FixedDecimal => "m:cantidad",
    valor_unitario_dol: crate::FixedDecimal => "m:valorUnitarioDol",
} []);

record!(RegistrarNotaDebitoCreditoResponse "RegistrarNotaDebitoCreditoResponse" [] {
    registrar_nota_debito_credito_result: Option<RegistrarNotaDebitoCreditoRta> => "m:RegistrarNotaDebitoCreditoResult",
} []);

record!(RegistrarNotaDebitoCreditoRta "RegistrarNotaDebitoCreditoRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    id_movimiento: Option<String> => "m:idMovimiento",
} []);

record!(ArmarPack "ArmarPack" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_armar_pack_params: Option<ArmarPackParams> => "m:argArmarPackParams",
} []);

record!(ArmarPackParams "ArmarPackParams" [] {
    aduana: Option<String> => "m:aduana",
    lugar_operativo: Option<String> => "m:lugarOperativo",
    ncm: Option<String> => "m:NCM",
    cod_producto: Option<String> => "m:codProducto",
    desc_producto: Option<String> => "m:descProducto",
    origen: Option<String> => "m:origen",
    cantidad: crate::FixedDecimal => "m:cantidad",
    valor_unitario_dol: crate::FixedDecimal => "m:valorUnitarioDol",
    transaccion: Option<String> => "m:transaccion",
    lista_items: Option<ArrayOfItemPack> => "m:listaItems",
} []);

record!(ArrayOfItemPack "ArrayOfItemPack" [] {
    item_pack: Vec<crate::Nillable<ItemPack>> => "m:ItemPack",
} []);

record!(ItemPack "ItemPack" [] {
    ncm_item: Option<String> => "m:NCMItem",
    cod_producto_item: Option<String> => "m:codProductoItem",
    origen_item: Option<String> => "m:origenItem",
    cantidad_item: crate::FixedDecimal => "m:cantidadItem",
} []);

record!(ArmarPackResponse "ArmarPackResponse" [] {
    armar_pack_result: Option<ArmarPackRta> => "m:ArmarPackResult",
} []);

record!(ArmarPackRta "ArmarPackRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    id_movimiento: Option<String> => "m:idMovimiento",
} []);

record!(DesarmarPack "DesarmarPack" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_desarmar_pack_params: Option<DesarmarPackParams> => "m:argDesarmarPackParams",
} []);

record!(DesarmarPackParams "DesarmarPackParams" [] {
    aduana: Option<String> => "m:aduana",
    lugar_operativo: Option<String> => "m:lugarOperativo",
    ncm: Option<String> => "m:NCM",
    cod_producto: Option<String> => "m:codProducto",
    origen: Option<String> => "m:origen",
    cantidad: crate::FixedDecimal => "m:cantidad",
    transaccion: Option<String> => "m:transaccion",
} []);

record!(DesarmarPackResponse "DesarmarPackResponse" [] {
    desarmar_pack_result: Option<DesarmarPackRta> => "m:DesarmarPackResult",
} []);

record!(DesarmarPackRta "DesarmarPackRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    id_movimiento: Option<String> => "m:idMovimiento",
} []);

record!(CambiarCodigoProducto "CambiarCodigoProducto" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_cambiar_codigo_producto_params: Option<CambiarCodigoProductoParams> => "m:argCambiarCodigoProductoParams",
} []);

record!(CambiarCodigoProductoParams "CambiarCodigoProductoParams" [] {
    ncm_anterior: Option<String> => "m:NCMAnterior",
    cod_producto_anterior: Option<String> => "m:codProductoAnterior",
    ncm_nueva: Option<String> => "m:NCMNueva",
    cod_producto_nuevo: Option<String> => "m:codProductoNuevo",
    desc_producto: Option<String> => "m:descProducto",
    transaccion: Option<String> => "m:transaccion",
} []);

record!(CambiarCodigoProductoResponse "CambiarCodigoProductoResponse" [] {
    cambiar_codigo_producto_result: Option<CambiarCodigoProductoRta> => "m:CambiarCodigoProductoResult",
} []);

record!(CambiarCodigoProductoRta "CambiarCodigoProductoRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    id_movimiento: Option<String> => "m:idMovimiento",
} []);

record!(RegistrarJustificacionDife "RegistrarJustificacionDIFE" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_registrar_justificacion_dife_params: Option<RegistrarJustificacionDifeParams> => "m:argRegistrarJustificacionDIFEParams",
} []);

record!(RegistrarJustificacionDifeParams "RegistrarJustificacionDIFEParams" [] {
    id_dife: Option<String> => "m:idDIFE",
    lista_justificacion: Option<ArrayOfDetalleJustificacion> => "m:listaJustificacion",
    transaccion: Option<String> => "m:transaccion",
} []);

record!(ArrayOfDetalleJustificacion "ArrayOfDetalleJustificacion" [] {
    detalle_justificacion: Vec<crate::Nillable<DetalleJustificacion>> => "m:DetalleJustificacion",
} []);

record!(DetalleJustificacion "DetalleJustificacion" [] {
    cod_justificacion: Option<String> => "m:codJustificacion",
    texto_justificacion: Option<String> => "m:textoJustificacion",
    aduana_justificacion: Option<String> => "m:aduanaJustificacion",
    lugar_operativo_justificacion: Option<String> => "m:lugarOperativoJustificacion",
    ncm_justificacion: Option<String> => "m:NCMJustificacion",
    cod_producto_justificacion: Option<String> => "m:codProductoJustificacion",
    desc_producto_justificacion: Option<String> => "m:descProductoJustificacion",
    origen_justificacion: Option<String> => "m:origenJustificacion",
    cantidad_justificacion: crate::FixedDecimal => "m:cantidadJustificacion",
} []);

record!(RegistrarJustificacionDifeResponse "RegistrarJustificacionDIFEResponse" [] {
    registrar_justificacion_dife_result: Option<RegistrarJustificacionDifeRta> => "m:RegistrarJustificacionDIFEResult",
} []);

record!(RegistrarJustificacionDifeRta "RegistrarJustificacionDIFERta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    id_movimiento: Option<String> => "m:idMovimiento",
} []);

record!(ConsultarStock "ConsultarStock" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_consultar_stock_params: Option<ConsultarStockParams> => "m:argConsultarStockParams",
} []);

record!(ConsultarStockParams "ConsultarStockParams" [] {
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    ncm: Option<String> => "m:NCM",
    cod_producto: Option<String> => "m:CodProducto",
    origen: Option<String> => "m:Origen",
} []);

record!(ConsultarStockResponse "ConsultarStockResponse" [] {
    consultar_stock_result: Option<ConsultarStockRta> => "m:ConsultarStockResult",
} []);

record!(ConsultarStockRta "ConsultarStockRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    lista_stock_mercaderia: Option<ArrayOfStockMercaderia> => "m:ListaStockMercaderia",
} []);

record!(ArrayOfStockMercaderia "ArrayOfStockMercaderia" [] {
    stock_mercaderia: Vec<crate::Nillable<StockMercaderia>> => "m:StockMercaderia",
} []);

record!(StockMercaderia "StockMercaderia" [] {
    ncm: Option<String> => "m:NCM",
    cod_producto: Option<String> => "m:CodProducto",
    origen: Option<String> => "m:Origen",
    cantidad: crate::FixedDecimal => "m:Cantidad",
    es_pack: Option<String> => "m:EsPack",
} []);

record!(ConsultarMovimientos "ConsultarMovimientos" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_consultar_movimientos_params: Option<ConsultarMovimientosParams> => "m:argConsultarMovimientosParams",
} []);

record!(ConsultarMovimientosParams "ConsultarMovimientosParams" [] {
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    fecha_desde: String => "m:FechaDesde",
    fecha_hasta: String => "m:FechaHasta",
} []);

record!(ConsultarMovimientosResponse "ConsultarMovimientosResponse" [] {
    consultar_movimientos_result: Option<ConsultarMovimientosRta> => "m:ConsultarMovimientosResult",
} []);

record!(ConsultarMovimientosRta "ConsultarMovimientosRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    lista_movimientos_mercaderia: Option<ArrayOfMovimientoMercaderia> => "m:ListaMovimientosMercaderia",
} []);

record!(ArrayOfMovimientoMercaderia "ArrayOfMovimientoMercaderia" [] {
    movimiento_mercaderia: Vec<crate::Nillable<MovimientoMercaderia>> => "m:MovimientoMercaderia",
} []);

record!(MovimientoMercaderia "MovimientoMercaderia" [] {
    cod_movimiento: Option<String> => "m:CodMovimiento",
    fecha_movimiento: String => "m:fechaMovimiento",
    id_movimiento: Option<String> => "m:idMovimiento",
} []);

record!(GetMovimiento "GetMovimiento" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_consultar_movimientos_params: Option<GetMovimientoParams> => "m:argConsultarMovimientosParams",
} []);

record!(GetMovimientoParams "GetMovimientoParams" [] {
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    id_movimiento: Option<String> => "m:IdMovimiento",
} []);

record!(GetMovimientoResponse "GetMovimientoResponse" [] {
    get_movimiento_result: Option<GetMovimientoRta> => "m:GetMovimientoResult",
} []);

record!(GetMovimientoRta "GetMovimientoRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    lista_detalle_mov: Option<ArrayOfDetalleMovimiento> => "m:ListaDetalleMov",
} []);

record!(ArrayOfDetalleMovimiento "ArrayOfDetalleMovimiento" [] {
    detalle_movimiento: Vec<crate::Nillable<DetalleMovimiento>> => "m:DetalleMovimiento",
} []);

record!(DetalleMovimiento "DetalleMovimiento" [] {
    cod_movimiento: Option<String> => "m:CodMovimiento",
    fecha_movimiento: String => "m:FechaMovimiento",
    aduana_origen: Option<String> => "m:AduanaOrigen",
    lugar_operativo_origen: Option<String> => "m:LugarOperativoOrigen",
    aduana_destino: Option<String> => "m:AduanaDestino",
    lugar_operativo_destino: Option<String> => "m:LugarOperativoDestino",
    id_comprobante: Option<String> => "m:IdComprobante",
    estado_movimiento: Option<String> => "m:EstadoMovimiento",
    lista_detalle_movimiento_mercaderia: Option<ArrayOfDetalleMovimientoMercaderia> => "m:listaDetalleMovimientoMercaderia",
} []);

record!(ArrayOfDetalleMovimientoMercaderia "ArrayOfDetalleMovimientoMercaderia" [] {
    detalle_movimiento_mercaderia: Vec<crate::Nillable<DetalleMovimientoMercaderia>> => "m:DetalleMovimientoMercaderia",
} []);

record!(DetalleMovimientoMercaderia "DetalleMovimientoMercaderia" [] {
    origen: Option<String> => "m:Origen",
    ncm: Option<String> => "m:NCM",
    cod_producto: Option<String> => "m:CodProducto",
    ncm_anterior: Option<String> => "m:NCMAnterior",
    cod_producto_anterior: Option<String> => "m:CodProductoAnterior",
    desc_producto: Option<String> => "m:DescProducto",
    cantidad: crate::FixedDecimal => "m:Cantidad",
    valor_unitario_dol: crate::FixedDecimal => "m:ValorUnitarioDol",
} []);

record!(ConsultarPack "ConsultarPack" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_consultar_pack_params: Option<ConsultarPackParams> => "m:argConsultarPackParams",
} []);

record!(ConsultarPackParams "ConsultarPackParams" [] {
    cod_producto: Option<String> => "m:CodProducto",
} []);

record!(ConsultarPackResponse "ConsultarPackResponse" [] {
    consultar_pack_result: Option<ConsultarPackRta> => "m:ConsultarPackResult",
} []);

record!(ConsultarPackRta "ConsultarPackRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    ncm: Option<String> => "m:NCM",
    cod_producto: Option<String> => "m:CodProducto",
    origen: Option<String> => "m:Origen",
    lista_items: Option<ArrayOfItemPack> => "m:ListaItems",
} []);

record!(ConsultarDife "ConsultarDIFE" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_consultar_dife_params: Option<ConsultarDifeParams> => "m:argConsultarDIFEParams",
} []);

record!(ConsultarDifeParams "ConsultarDIFEParams" [] {
    id_dife: Option<String> => "m:idDIFE",
    id_movimiento: Option<String> => "m:idMovimiento",
    tipo_comprobante: Option<String> => "m:tipoComprobante",
    nro_comprobante: Option<String> => "m:nroComprobante",
    cod_estado: Option<String> => "m:codEstado",
    fecha_desde: String => "m:fechaDesde",
    fecha_hasta: String => "m:fechaHasta",
} []);

record!(ConsultarDifeResponse "ConsultarDIFEResponse" [] {
    consultar_dife_result: Option<ConsultarDifeRta> => "m:ConsultarDIFEResult",
} []);

record!(ConsultarDifeRta "ConsultarDIFERta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    lista_dife: Option<ArrayOfDetalleDife> => "m:ListaDIFE",
} []);

record!(ArrayOfDetalleDife "ArrayOfDetalleDIFE" [] {
    detalle_dife: Vec<crate::Nillable<DetalleDife>> => "m:DetalleDIFE",
} []);

record!(DetalleDife "DetalleDIFE" [] {
    id_dife: Option<String> => "m:idDIFE",
    aduana: Option<String> => "m:aduana",
    lugar_operativo: Option<String> => "m:lugarOperativo",
    ncm: Option<String> => "m:NCM",
    cod_producto: Option<String> => "m:codProducto",
    desc_producto: Option<String> => "m:descProducto",
    origen: Option<String> => "m:origen",
    cantidad: crate::FixedDecimal => "m:cantidad",
    tipo_comprobante: Option<String> => "m:tipoComprobante",
    nro_comprobante: Option<String> => "m:nroComprobante",
    fecha: String => "m:fecha",
    fecha_venc: String => "m:fechaVenc",
    cod_estado: Option<String> => "m:codEstado",
    mot_rechazo: Option<String> => "m:motRechazo",
    id_lman: Option<String> => "m:idLMAN",
    fecha_cobro_lman: String => "m:fechaCobroLMAN",
    monto_lman: crate::FixedDecimal => "m:montoLMAN",
    disp_eximicion_pago_lman: Option<String> => "m:dispEximicionPagoLMAN",
    observaciones_regularizacion: Option<String> => "m:observacionesRegularizacion",
    id_movimiento: Option<String> => "m:idMovimiento",
    lista_justificacion: Option<ArrayOfDetalleJustificacionDife> => "m:listaJustificacion",
} []);

record!(ArrayOfDetalleJustificacionDife "ArrayOfDetalleJustificacionDIFE" [] {
    detalle_justificacion_dife: Vec<crate::Nillable<DetalleJustificacionDife>> => "m:DetalleJustificacionDIFE",
} []);

record!(DetalleJustificacionDife "DetalleJustificacionDIFE" [] {
    cod_justificacion: Option<String> => "m:codJustificacion",
    texto_justificacion: Option<String> => "m:textoJustificacion",
    fec_justificacion: String => "m:fecJustificacion",
    aduana_justificacion: Option<String> => "m:aduanaJustificacion",
    lugar_operativo_justificacion: Option<String> => "m:lugarOperativoJustificacion",
    ncm_justificacion: Option<String> => "m:NCMJustificacion",
    cod_producto_justificacion: Option<String> => "m:codProductoJustificacion",
    desc_producto_justificacion: Option<String> => "m:descProductoJustificacion",
    origen_justificacion: Option<String> => "m:origenJustificacion",
    cantidad_justificacion: crate::FixedDecimal => "m:cantidadJustificacion",
} []);

record!(SalidaParticular "SalidaParticular" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_salida_particular_params: Option<SalidaParticularParams> => "m:argSalidaParticularParams",
} []);

record!(SalidaParticularParams "SalidaParticularParams" [] {
    aduana: Option<String> => "m:aduana",
    lugar_operativo: Option<String> => "m:lugarOperativo",
    id_declaracion: Option<String> => "m:idDeclaracion",
    precinto: Option<String> => "m:precinto",
    contenedor: Option<String> => "m:contenedor",
    nombre_portador: Option<String> => "m:nombrePortador",
    tipo_doc_portador: Option<String> => "m:tipoDocPortador",
    nro_doc_portador: Option<String> => "m:nroDocPortador",
    transaccion: Option<String> => "m:transaccion",
} []);

record!(SalidaParticularResponse "SalidaParticularResponse" [] {
    salida_particular_result: Option<SalidaParticularRta> => "m:SalidaParticularResult",
} []);

record!(SalidaParticularRta "SalidaParticularRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    nro_salida: Option<String> => "m:nroSalida",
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

operation!(IngresarMercaderia => IngresarMercaderiaResponse, "IngresarMercaderia", "m:IngresarMercaderia", "IngresarMercaderiaResponse", "Ar.Gob.Afip.Dga.wGesTiendasLibres/IngresarMercaderia", true, true);
operation!(VentaMercaderia => VentaMercaderiaResponse, "VentaMercaderia", "m:VentaMercaderia", "VentaMercaderiaResponse", "Ar.Gob.Afip.Dga.wGesTiendasLibres/VentaMercaderia", true, true);
operation!(TrasladarMercaderia => TrasladarMercaderiaResponse, "TrasladarMercaderia", "m:TrasladarMercaderia", "TrasladarMercaderiaResponse", "Ar.Gob.Afip.Dga.wGesTiendasLibres/TrasladarMercaderia", true, true);
operation!(DestruirMercaderia => DestruirMercaderiaResponse, "DestruirMercaderia", "m:DestruirMercaderia", "DestruirMercaderiaResponse", "Ar.Gob.Afip.Dga.wGesTiendasLibres/DestruirMercaderia", true, true);
operation!(DevolverMercaderia => DevolverMercaderiaResponse, "DevolverMercaderia", "m:DevolverMercaderia", "DevolverMercaderiaResponse", "Ar.Gob.Afip.Dga.wGesTiendasLibres/DevolverMercaderia", true, true);
operation!(RegistrarNotaDebitoCredito => RegistrarNotaDebitoCreditoResponse, "RegistrarNotaDebitoCredito", "m:RegistrarNotaDebitoCredito", "RegistrarNotaDebitoCreditoResponse", "Ar.Gob.Afip.Dga.wGesTiendasLibres/RegistrarNotaDebitoCredito", true, true);
operation!(ArmarPack => ArmarPackResponse, "ArmarPack", "m:ArmarPack", "ArmarPackResponse", "Ar.Gob.Afip.Dga.wGesTiendasLibres/ArmarPack", true, true);
operation!(DesarmarPack => DesarmarPackResponse, "DesarmarPack", "m:DesarmarPack", "DesarmarPackResponse", "Ar.Gob.Afip.Dga.wGesTiendasLibres/DesarmarPack", true, true);
operation!(CambiarCodigoProducto => CambiarCodigoProductoResponse, "CambiarCodigoProducto", "m:CambiarCodigoProducto", "CambiarCodigoProductoResponse", "Ar.Gob.Afip.Dga.wGesTiendasLibres/CambiarCodigoProducto", true, true);
operation!(RegistrarJustificacionDife => RegistrarJustificacionDifeResponse, "RegistrarJustificacionDIFE", "m:RegistrarJustificacionDIFE", "RegistrarJustificacionDIFEResponse", "Ar.Gob.Afip.Dga.wGesTiendasLibres/RegistrarJustificacionDIFE", true, true);
operation!(ConsultarStock => ConsultarStockResponse, "ConsultarStock", "m:ConsultarStock", "ConsultarStockResponse", "Ar.Gob.Afip.Dga.wGesTiendasLibres/ConsultarStock", true, false);
operation!(ConsultarMovimientos => ConsultarMovimientosResponse, "ConsultarMovimientos", "m:ConsultarMovimientos", "ConsultarMovimientosResponse", "Ar.Gob.Afip.Dga.wGesTiendasLibres/ConsultarMovimientos", true, false);
operation!(GetMovimiento => GetMovimientoResponse, "GetMovimiento", "m:GetMovimiento", "GetMovimientoResponse", "Ar.Gob.Afip.Dga.wGesTiendasLibres/GetMovimiento", true, false);
operation!(ConsultarPack => ConsultarPackResponse, "ConsultarPack", "m:ConsultarPack", "ConsultarPackResponse", "Ar.Gob.Afip.Dga.wGesTiendasLibres/ConsultarPack", true, false);
operation!(ConsultarDife => ConsultarDifeResponse, "ConsultarDIFE", "m:ConsultarDIFE", "ConsultarDIFEResponse", "Ar.Gob.Afip.Dga.wGesTiendasLibres/ConsultarDIFE", true, false);
operation!(SalidaParticular => SalidaParticularResponse, "SalidaParticular", "m:SalidaParticular", "SalidaParticularResponse", "Ar.Gob.Afip.Dga.wGesTiendasLibres/SalidaParticular", true, true);
operation!(Dummy => DummyResponse, "Dummy", "m:Dummy", "DummyResponse", "Ar.Gob.Afip.Dga.wGesTiendasLibres/Dummy", false, false);
