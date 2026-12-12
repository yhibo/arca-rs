//! Typed wconsrecaudacion requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wconsrecaudacion",
    namespace: "Ar.Gob.Afip.Dga.wconsrecaudacion",
    sandbox: "https://wsaduhomoext.afip.gob.ar/diav2/wconsrecaudacion/wconsrecaudacion.asmx",
    production: "https://webservicesadu.afip.gov.ar/DIAV2/wconsrecaudacion/wconsrecaudacion.asmx",
    ticket: "",
    extra_namespaces: "",
    soap12: false,
};

record!(ConsultarResultadoValoracion "ConsultarResultadoValoracion" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    input_resultado_valoracion: Option<InputResultadoValoracion> => "m:inputResultadoValoracion",
} []);

record!(WsAutenticacionEmpresa "WSAutenticacionEmpresa" ["m:Token" => "token", "m:Sign" => "sign", "m:CuitEmpresaConectada" => "cuit"] {
    tipo_agente: Option<String> => "m:TipoAgente",
    rol: Option<String> => "m:Rol",
} []);

record!(InputResultadoValoracion "InputResultadoValoracion" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    fecha_oficializacion_desde: crate::Nillable<String> => "m:FechaOficializacionDesde",
    fecha_oficializacion_hasta: crate::Nillable<String> => "m:FechaOficializacionHasta",
} []);

record!(ConsultarResultadoValoracionResponse "ConsultarResultadoValoracionResponse" [] {
    consultar_resultado_valoracion_result: Option<ResultadoEjecucionOfListOfResultadoValoracion> => "m:ConsultarResultadoValoracionResult",
} []);

record!(ResultadoEjecucionOfListOfResultadoValoracion "ResultadoEjecucionOfListOfResultadoValoracion" [] {
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    resultado: Option<ArrayOfResultadoValoracion> => "m:Resultado",
    errores: Option<ArrayOfErrorEjecucion> => "m:Errores",
} []);

record!(ArrayOfResultadoValoracion "ArrayOfResultadoValoracion" [] {
    resultado_valoracion: Vec<crate::Nillable<ResultadoValoracion>> => "m:ResultadoValoracion",
} []);

record!(ResultadoValoracion "ResultadoValoracion" [] {
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    fecha_oficializacion: String => "m:FechaOficializacion",
    fecha_resultado: String => "m:FechaResultado",
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    codigo_resultado: Option<String> => "m:CodigoResultado",
    resultado: Option<String> => "m:Resultado",
    garantia: Option<String> => "m:Garantia",
    estado_garantia: Option<String> => "m:EstadoGarantia",
    desc_estado_garantia: Option<String> => "m:DescEstadoGarantia",
} []);

record!(ArrayOfErrorEjecucion "ArrayOfErrorEjecucion" [] {
    error_ejecucion: Vec<crate::Nillable<ErrorEjecucion>> => "m:ErrorEjecucion",
} []);

record!(ErrorEjecucion "ErrorEjecucion" [] {
    codigo: Option<String> => "m:Codigo",
    descripcion: Option<String> => "m:Descripcion",
} []);

record!(BeneficiosExpoDestinaciones "BeneficiosExpoDestinaciones" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_beneficios_expo_destinaciones: Option<BeneficiosExpoDestinacionesParam> => "m:argBeneficiosExpoDestinaciones",
} []);

record!(BeneficiosExpoDestinacionesParam "BeneficiosExpoDestinacionesParam" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    identificador_destinacion: Option<String> => "m:IdentificadorDestinacion",
    fecha_oficializacion_desde: crate::Nillable<String> => "m:FechaOficializacionDesde",
    fecha_oficializacion_hasta: crate::Nillable<String> => "m:FechaOficializacionHasta",
    codigo_aduana_registro: Option<String> => "m:CodigoAduanaRegistro",
    codigo_estado_reintegro: Option<String> => "m:CodigoEstadoReintegro",
} []);

record!(BeneficiosExpoDestinacionesResponse "BeneficiosExpoDestinacionesResponse" [] {
    beneficios_expo_destinaciones_result: Option<BeneficiosExpoDestinacionesRta> => "m:BeneficiosExpoDestinacionesResult",
} []);

record!(BeneficiosExpoDestinacionesRta "BeneficiosExpoDestinacionesRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    declaraciones: Option<ArrayOfBeneficiosExpoDestinacion> => "m:Declaraciones",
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

record!(ArrayOfBeneficiosExpoDestinacion "ArrayOfBeneficiosExpoDestinacion" [] {
    declaracion_detallada: Vec<crate::Nillable<BeneficiosExpoDestinacion>> => "m:DeclaracionDetallada",
} []);

record!(BeneficiosExpoDestinacion "BeneficiosExpoDestinacion" [] {
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    fecha_oficializacion: crate::Nillable<String> => "m:FechaOficializacion",
    codigo_estado_declaracion: Option<String> => "m:CodigoEstadoDeclaracion",
    fecha_estado_declaracion: crate::Nillable<String> => "m:FechaEstadoDeclaracion",
    monto_reintegro_dolar: crate::FixedDecimal => "m:MontoReintegroDolar",
    indicador_devoluciones: Option<String> => "m:IndicadorDevoluciones",
    descripcion_indicador_devoluciones: Option<String> => "m:DescripcionIndicadorDevoluciones",
} []);

record!(BeneficiosExpoDetalle "BeneficiosExpoDetalle" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_identificador_destinacion: Option<String> => "m:argIdentificadorDestinacion",
} []);

record!(BeneficiosExpoDetalleResponse "BeneficiosExpoDetalleResponse" [] {
    beneficios_expo_detalle_result: Option<BeneficiosExpoDetalleRta> => "m:BeneficiosExpoDetalleResult",
} []);

record!(BeneficiosExpoDetalleRta "BeneficiosExpoDetalleRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    conceptos: Option<ArrayOfConceptoAsociadoBeneficio> => "m:Conceptos",
} []);

record!(ArrayOfConceptoAsociadoBeneficio "ArrayOfConceptoAsociadoBeneficio" [] {
    concepto: Vec<crate::Nillable<ConceptoAsociadoBeneficio>> => "m:Concepto",
} []);

record!(ConceptoAsociadoBeneficio "ConceptoAsociadoBeneficio" [] {
    codigo_concepto: Option<String> => "m:CodigoConcepto",
    items_asociados: Option<ArrayOfItemAsociadoBeneficio> => "m:ItemsAsociados",
} []);

record!(ArrayOfItemAsociadoBeneficio "ArrayOfItemAsociadoBeneficio" [] {
    item: Vec<crate::Nillable<ItemAsociadoBeneficio>> => "m:Item",
} []);

record!(ItemAsociadoBeneficio "ItemAsociadoBeneficio" [] {
    identificador_item: Option<String> => "m:IdentificadorItem",
    monto_beneficio_dolar: crate::FixedDecimal => "m:MontoBeneficioDolar",
} []);

record!(BeneficiosExpoDevoluciones "BeneficiosExpoDevoluciones" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_identificador_destinacion: Option<String> => "m:argIdentificadorDestinacion",
} []);

record!(BeneficiosExpoDevolucionesResponse "BeneficiosExpoDevolucionesResponse" [] {
    beneficios_expo_devoluciones_result: Option<BeneficiosExpoDevolucionesRta> => "m:BeneficiosExpoDevolucionesResult",
} []);

record!(BeneficiosExpoDevolucionesRta "BeneficiosExpoDevolucionesRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    devoluciones: Option<ArrayOfBeneficiosExpoDevolucion> => "m:Devoluciones",
} []);

record!(ArrayOfBeneficiosExpoDevolucion "ArrayOfBeneficiosExpoDevolucion" [] {
    devolucion: Vec<crate::Nillable<BeneficiosExpoDevolucion>> => "m:Devolucion",
} []);

record!(BeneficiosExpoDevolucion "BeneficiosExpoDevolucion" [] {
    identificador_devolucion: Option<String> => "m:IdentificadorDevolucion",
    fecha_creacion: crate::Nillable<String> => "m:FechaCreacion",
    codigo_estado: Option<String> => "m:CodigoEstado",
    fecha_codigo_estado: crate::Nillable<String> => "m:FechaCodigoEstado",
    codigo_motivo: Option<String> => "m:CodigoMotivo",
    identificador_cbu: Option<String> => "m:IdentificadorCBU",
    moneda_monto_devolucion: Option<String> => "m:MonedaMontoDevolucion",
    monto_devolucion: crate::FixedDecimal => "m:MontoDevolucion",
} []);

record!(BeneficiosExpoRequisitos "BeneficiosExpoRequisitos" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_identificador_declaracion: Option<String> => "m:argIdentificadorDeclaracion",
} []);

record!(BeneficiosExpoRequisitosResponse "BeneficiosExpoRequisitosResponse" [] {
    beneficios_expo_requisitos_result: Option<BeneficiosExpoRequisitosRta> => "m:BeneficiosExpoRequisitosResult",
} []);

record!(BeneficiosExpoRequisitosRta "BeneficiosExpoRequisitosRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    nombre_despachante: Option<String> => "m:NombreDespachante",
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    nombre_importador_exportador: Option<String> => "m:NombreImportadorExportador",
    requisitos: Option<ArrayOfFilaGrillaRequisitos> => "m:Requisitos",
} []);

record!(ArrayOfFilaGrillaRequisitos "ArrayOfFilaGrillaRequisitos" [] {
    requisito: Vec<crate::Nillable<FilaGrillaRequisitos>> => "m:Requisito",
} []);

record!(FilaGrillaRequisitos "FilaGrillaRequisitos" [] {
    id_titulo: Option<String> => "m:IdTitulo",
    estado_titulo: Option<String> => "m:EstadoTitulo",
    modo_resolucion: Option<String> => "m:ModoResolucion",
    estado_valor: Option<String> => "m:EstadoValor",
} []);

record!(LiquidacionesLista "LiquidacionesLista" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_liquidaciones_lista: Option<LiquidacionesListaParam> => "m:argLiquidacionesLista",
} []);

record!(LiquidacionesListaParam "LiquidacionesListaParam" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    identificador_destinacion: Option<String> => "m:IdentificadorDestinacion",
    codigo_aduana_registro: Option<String> => "m:CodigoAduanaRegistro",
    codigo_motivo_liquidacion: Option<String> => "m:CodigoMotivoLiquidacion",
    codigo_estado_liquidacion: Option<String> => "m:CodigoEstadoLiquidacion",
    fecha_vencimiento_desde: crate::Nillable<String> => "m:FechaVencimientoDesde",
    fecha_vencimiento_hasta: crate::Nillable<String> => "m:FechaVencimientoHasta",
} []);

record!(LiquidacionesListaResponse "LiquidacionesListaResponse" [] {
    liquidaciones_lista_result: Option<LiquidacionesListaRta> => "m:LiquidacionesListaResult",
} []);

record!(LiquidacionesListaRta "LiquidacionesListaRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    liquidaciones: Option<ArrayOfLiquidacionesListaItem> => "m:Liquidaciones",
} []);

record!(ArrayOfLiquidacionesListaItem "ArrayOfLiquidacionesListaItem" [] {
    liquidacion: Vec<crate::Nillable<LiquidacionesListaItem>> => "m:Liquidacion",
} []);

record!(LiquidacionesListaItem "LiquidacionesListaItem" [] {
    identificador_liquidacion: Option<String> => "m:IdentificadorLiquidacion",
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    tipo_documento_titular: Option<String> => "m:TipoDocumentoTitular",
    numero_documento_titular: Option<String> => "m:NumeroDocumentoTitular",
    codigo_motivo: Option<String> => "m:CodigoMotivo",
    desc_motivo: Option<String> => "m:DescMotivo",
    codigo_estado_liquidacion: Option<String> => "m:CodigoEstadoLiquidacion",
    fecha_estado_liquidacion: crate::Nillable<String> => "m:FechaEstadoLiquidacion",
    identificador_documento_referencia: Option<String> => "m:IdentificadorDocumentoReferencia",
    moneda_monto_liquidacion: Option<String> => "m:MonedaMontoLiquidacion",
    monto_liquidacion: crate::FixedDecimal => "m:MontoLiquidacion",
    monto_garantizar_dolar: crate::FixedDecimal => "m:MontoGarantizarDolar",
} []);

record!(LiquidacionesOperAsociadas "LiquidacionesOperAsociadas" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_identificador_liquidacion: Option<String> => "m:argIdentificadorLiquidacion",
} []);

record!(LiquidacionesOperAsociadasResponse "LiquidacionesOperAsociadasResponse" [] {
    liquidaciones_oper_asociadas_result: Option<LiquidacionesOperAsociadasRta> => "m:LiquidacionesOperAsociadasResult",
} []);

record!(LiquidacionesOperAsociadasRta "LiquidacionesOperAsociadasRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    operaciones: Option<ArrayOfLiquidacionesOperAsociadasItem> => "m:Operaciones",
} []);

record!(ArrayOfLiquidacionesOperAsociadasItem "ArrayOfLiquidacionesOperAsociadasItem" [] {
    operacion: Vec<crate::Nillable<LiquidacionesOperAsociadasItem>> => "m:Operacion",
} []);

record!(LiquidacionesOperAsociadasItem "LiquidacionesOperAsociadasItem" [] {
    identificador_operacion: Option<String> => "m:IdentificadorOperacion",
    codigo_tipo_operacion: Option<String> => "m:CodigoTipoOperacion",
    desc_tipo_operacion: Option<String> => "m:DescTipoOperacion",
    indicador_transporte_vacio: Option<String> => "m:IndicadorTransporteVacio",
    fecha_operacion: crate::Nillable<String> => "m:FechaOperacion",
    indicador_devolucion: Option<String> => "m:IndicadorDevolucion",
    cantidad_titulos_por_ata: crate::FixedDecimal => "m:CantidadTitulosPorATA",
} []);

record!(GarantiasLista "GarantiasLista" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_garantias_lista: Option<GarantiasListaParam> => "m:argGarantiasLista",
} []);

record!(GarantiasListaParam "GarantiasListaParam" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    identificador_garantia: Option<String> => "m:IdentificadorGarantia",
    fecha_creacion_desde: crate::Nillable<String> => "m:FechaCreacionDesde",
    fecha_creacion_hasta: crate::Nillable<String> => "m:FechaCreacionHasta",
    codigo_aduana_registro: Option<String> => "m:CodigoAduanaRegistro",
    codigo_motivo_garantia: Option<String> => "m:CodigoMotivoGarantia",
    codigo_tipo_garantia: Option<String> => "m:CodigoTipoGarantia",
    codigo_estado_garantia: Option<String> => "m:CodigoEstadoGarantia",
} []);

record!(GarantiasListaResponse "GarantiasListaResponse" [] {
    garantias_lista_result: Option<GarantiasListaRta> => "m:GarantiasListaResult",
} []);

record!(GarantiasListaRta "GarantiasListaRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    garantias: Option<ArrayOfGarantiasListaItem> => "m:Garantias",
} []);

record!(ArrayOfGarantiasListaItem "ArrayOfGarantiasListaItem" [] {
    garantia: Vec<crate::Nillable<GarantiasListaItem>> => "m:Garantia",
} []);

record!(GarantiasListaItem "GarantiasListaItem" [] {
    identificador: Option<String> => "m:Identificador",
    codigo_estado: Option<String> => "m:CodigoEstado",
    fecha_estado: crate::Nillable<String> => "m:FechaEstado",
    codigo_motivo: Option<String> => "m:CodigoMotivo",
    indicador_bloqueo: Option<String> => "m:IndicadorBloqueo",
    codigo_tipo_garantia: Option<String> => "m:CodigoTipoGarantia",
    codigo_clase_garantia: Option<String> => "m:CodigoClaseGarantia",
    cuit_garante: Option<String> => "m:CuitGarante",
    fecha_creacion: crate::Nillable<String> => "m:FechaCreacion",
    numero_externo_garantia: Option<String> => "m:NumeroExternoGarantia",
    importe: crate::FixedDecimal => "m:Importe",
    saldo_pendiente: crate::FixedDecimal => "m:SaldoPendiente",
    codigo_moneda: Option<String> => "m:CodigoMoneda",
} []);

record!(GarantiasAfectaciones "GarantiasAfectaciones" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_identificador_garantia: Option<String> => "m:argIdentificadorGarantia",
} []);

record!(GarantiasAfectacionesResponse "GarantiasAfectacionesResponse" [] {
    garantias_afectaciones_result: Option<GarantiasAfectacionesRta> => "m:GarantiasAfectacionesResult",
} []);

record!(GarantiasAfectacionesRta "GarantiasAfectacionesRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    afectaciones: Option<ArrayOfGarantiasAfectacionesItem> => "m:Afectaciones",
} []);

record!(ArrayOfGarantiasAfectacionesItem "ArrayOfGarantiasAfectacionesItem" [] {
    afectacion: Vec<crate::Nillable<GarantiasAfectacionesItem>> => "m:Afectacion",
} []);

record!(GarantiasAfectacionesItem "GarantiasAfectacionesItem" [] {
    codigo_estado: Option<String> => "m:CodigoEstado",
    fecha_estado: crate::Nillable<String> => "m:FechaEstado",
    identificador: Option<String> => "m:Identificador",
    codigo_tipo_documento_referencia: Option<String> => "m:CodigoTipoDocumentoReferencia",
    codigo_motivo: Option<String> => "m:CodigoMotivo",
    fecha_vencimiento: crate::Nillable<String> => "m:FechaVencimiento",
    codigo_concepto: Option<String> => "m:CodigoConcepto",
    importe_dolar: crate::FixedDecimal => "m:ImporteDolar",
} []);

record!(DepAfecPorSaldo "DepAfecPorSaldo" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_dep_afec_por_saldo_params: Option<DepAfecPorSaldoParams> => "m:argDepAfecPorSaldoParams",
} []);

record!(DepAfecPorSaldoParams "DepAfecPorSaldoParams" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
} []);

record!(DepAfecPorSaldoResponse "DepAfecPorSaldoResponse" [] {
    dep_afec_por_saldo_result: Option<DepAfecPorSaldoRta> => "m:DepAfecPorSaldoResult",
} []);

record!(DepAfecPorSaldoRta "DepAfecPorSaldoRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    totales_por_saldo: Option<ArrayOfTotalSaldo> => "m:TotalesPorSaldo",
} []);

record!(ArrayOfTotalSaldo "ArrayOfTotalSaldo" [] {
    total_saldo: Vec<crate::Nillable<TotalSaldo>> => "m:TotalSaldo",
} []);

record!(TotalSaldo "TotalSaldo" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    razon_social_importador_exportador: Option<String> => "m:RazonSocialImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    razon_social_despachante: Option<String> => "m:RazonSocialDespachante",
    monto: crate::FixedDecimal => "m:Monto",
    codigo_moneda: Option<String> => "m:CodigoMoneda",
    aduana: Option<String> => "m:Aduana",
    desc_aduana: Option<String> => "m:DescAduana",
} []);

record!(DepAfecPorSaldoDetalle "DepAfecPorSaldoDetalle" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_dep_afec_boletas_por_saldo_params: Option<DepAfecPorSaldoDetalleParams> => "m:argDepAfecBoletasPorSaldoParams",
} []);

record!(DepAfecPorSaldoDetalleParams "DepAfecPorSaldoDetalleParams" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    codigo_moneda: Option<String> => "m:CodigoMoneda",
    codigo_aduana: Option<String> => "m:CodigoAduana",
} []);

record!(DepAfecPorSaldoDetalleResponse "DepAfecPorSaldoDetalleResponse" [] {
    dep_afec_por_saldo_detalle_result: Option<DepAfecPorSaldoDetalleRta> => "m:DepAfecPorSaldoDetalleResult",
} []);

record!(DepAfecPorSaldoDetalleRta "DepAfecPorSaldoDetalleRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    boletas_por_saldo: Option<ArrayOfBoleta> => "m:BoletasPorSaldo",
} []);

record!(ArrayOfBoleta "ArrayOfBoleta" [] {
    boleta: Vec<crate::Nillable<Boleta>> => "m:Boleta",
} []);

record!(Boleta "Boleta" [] {
    numero_boleta: Option<String> => "m:NumeroBoleta",
    importe: crate::FixedDecimal => "m:Importe",
    saldo: crate::FixedDecimal => "m:Saldo",
    moneda: Option<String> => "m:Moneda",
} []);

record!(DepAfecPorFecha "DepAfecPorFecha" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_dep_afec_por_fecha_params: Option<DepAfecPorFechaParams> => "m:argDepAfecPorFechaParams",
} []);

record!(DepAfecPorFechaParams "DepAfecPorFechaParams" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    fecha_afectacion_desde: String => "m:FechaAfectacionDesde",
    fecha_afectacion_hasta: String => "m:FechaAfectacionHasta",
} []);

record!(DepAfecPorFechaResponse "DepAfecPorFechaResponse" [] {
    dep_afec_por_fecha_result: Option<DepAfecPorFechaRta> => "m:DepAfecPorFechaResult",
} []);

record!(DepAfecPorFechaRta "DepAfecPorFechaRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    totales_por_fecha: Option<ArrayOfTotalPorFecha> => "m:TotalesPorFecha",
} []);

record!(ArrayOfTotalPorFecha "ArrayOfTotalPorFecha" [] {
    total_por_fecha: Vec<crate::Nillable<TotalPorFecha>> => "m:TotalPorFecha",
} []);

record!(TotalPorFecha "TotalPorFecha" [] {
    cuit_imex: Option<String> => "m:CuitImex",
    desc_imex: Option<String> => "m:DescImex",
    cuit_desp: Option<String> => "m:CuitDesp",
    desc_desp: Option<String> => "m:DescDesp",
    fecha_afectacion_deposito: String => "m:FechaAfectacionDeposito",
    total_afectado: crate::FixedDecimal => "m:TotalAfectado",
    codigo_moneda_afectado: Option<String> => "m:CodigoMonedaAfectado",
    desc_codigo_moneda_afectado: Option<String> => "m:DescCodigoMonedaAfectado",
    total_depositado: crate::FixedDecimal => "m:TotalDepositado",
    codigo_moneda_depositado: Option<String> => "m:CodigoMonedaDepositado",
    desc_codigo_moneda_depositado: Option<String> => "m:DescCodigoMonedaDepositado",
} []);

record!(DepAfecPorFechaDetalle "DepAfecPorFechaDetalle" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_dep_afec_boletas_por_fecha_params: Option<DepAfecPorFechaDetalleParams> => "m:argDepAfecBoletasPorFechaParams",
} []);

record!(DepAfecPorFechaDetalleParams "DepAfecPorFechaDetalleParams" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    fecha: String => "m:Fecha",
    codigo_moneda: Option<String> => "m:CodigoMoneda",
} []);

record!(DepAfecPorFechaDetalleResponse "DepAfecPorFechaDetalleResponse" [] {
    dep_afec_por_fecha_detalle_result: Option<DepAfecPorFechaDetalleRta> => "m:DepAfecPorFechaDetalleResult",
} []);

record!(DepAfecPorFechaDetalleRta "DepAfecPorFechaDetalleRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    boletas_por_fecha: Option<ArrayOfBoletaFecha> => "m:BoletasPorFecha",
} []);

record!(ArrayOfBoletaFecha "ArrayOfBoletaFecha" [] {
    boleta_fecha: Vec<crate::Nillable<BoletaFecha>> => "m:BoletaFecha",
} []);

record!(BoletaFecha "BoletaFecha" [] {
    numero_boleta: Option<String> => "m:NumeroBoleta",
    anio: Option<String> => "m:Anio",
    codigo_aduana: Option<String> => "m:CodigoAduana",
    codigo_medio_pago: Option<String> => "m:CodigoMedioPago",
    desc_codigo_medio_pago: Option<String> => "m:DescCodigoMedioPago",
    tipo_bono: Option<String> => "m:TipoBono",
    numero_certificado: Option<String> => "m:NumeroCertificado",
    tipo_operacion: Option<String> => "m:TipoOperacion",
    operacion: Option<String> => "m:Operacion",
    numero_permiso_despacho: Option<String> => "m:NumeroPermisoDespacho",
    importe_afectado: crate::FixedDecimal => "m:ImporteAfectado",
    importe_depositado: crate::FixedDecimal => "m:ImporteDepositado",
    moneda: Option<String> => "m:Moneda",
} []);

record!(DepAfecPorBoleta "DepAfecPorBoleta" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_dep_afec_por_boleta_params: Option<DepAfecPorBoletaParams> => "m:argDepAfecPorBoletaParams",
} []);

record!(DepAfecPorBoletaParams "DepAfecPorBoletaParams" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    fecha_acreditacion_desde: String => "m:FechaAcreditacionDesde",
    fecha_acreditacion_hasta: String => "m:FechaAcreditacionHasta",
    solo_boletas_con_saldo: Option<String> => "m:SoloBoletasConSaldo",
} []);

record!(DepAfecPorBoletaResponse "DepAfecPorBoletaResponse" [] {
    dep_afec_por_boleta_result: Option<DepAfecPorBoletaRta> => "m:DepAfecPorBoletaResult",
} []);

record!(DepAfecPorBoletaRta "DepAfecPorBoletaRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    totales_por_boleta: Option<ArrayOfTotalPorBoleta> => "m:TotalesPorBoleta",
} []);

record!(ArrayOfTotalPorBoleta "ArrayOfTotalPorBoleta" [] {
    total_por_boleta: Vec<crate::Nillable<TotalPorBoleta>> => "m:TotalPorBoleta",
} []);

record!(TotalPorBoleta "TotalPorBoleta" [] {
    cuit_imex: Option<String> => "m:CuitImex",
    desc_imex: Option<String> => "m:DescImex",
    cuit_desp: Option<String> => "m:CuitDesp",
    desc_desp: Option<String> => "m:DescDesp",
    numero_boleta: Option<String> => "m:NumeroBoleta",
    fecha_acreditacion: String => "m:FechaAcreditacion",
    importe_depositado: crate::FixedDecimal => "m:ImporteDepositado",
    saldo: crate::FixedDecimal => "m:Saldo",
    codigo_moneda: Option<String> => "m:CodigoMoneda",
} []);

record!(DepAfecPorBoletaDetalle "DepAfecPorBoletaDetalle" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_dep_afec_afectaciones_por_boleta_params: Option<DepAfecPorBoletaDetalleParams> => "m:argDepAfecAfectacionesPorBoletaParams",
} []);

record!(DepAfecPorBoletaDetalleParams "DepAfecPorBoletaDetalleParams" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    numero_boleta: Option<String> => "m:NumeroBoleta",
    solo_boletas_con_saldo: Option<String> => "m:SoloBoletasConSaldo",
} []);

record!(DepAfecPorBoletaDetalleResponse "DepAfecPorBoletaDetalleResponse" [] {
    dep_afec_por_boleta_detalle_result: Option<DepAfecPorBoletaDetalleRta> => "m:DepAfecPorBoletaDetalleResult",
} []);

record!(DepAfecPorBoletaDetalleRta "DepAfecPorBoletaDetalleRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    afectaciones_por_boleta: Option<ArrayOfAfectacion> => "m:AfectacionesPorBoleta",
} []);

record!(ArrayOfAfectacion "ArrayOfAfectacion" [] {
    afectacion: Vec<crate::Nillable<Afectacion>> => "m:Afectacion",
} []);

record!(Afectacion "Afectacion" [] {
    fecha_afectacion: String => "m:FechaAfectacion",
    operacion: Option<String> => "m:Operacion",
    destinacion_liquidacion: Option<String> => "m:DestinacionLiquidacion",
    importe_afectado: crate::FixedDecimal => "m:ImporteAfectado",
    devolucion: Option<String> => "m:Devolucion",
    importe_devolucion: crate::FixedDecimal => "m:ImporteDevolucion",
    estado_devolucion: Option<String> => "m:EstadoDevolucion",
    desc_estado_devolucion: Option<String> => "m:DescEstadoDevolucion",
    codigo_moneda: Option<String> => "m:CodigoMoneda",
} []);

record!(LiqManualesLista "LiqManualesLista" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_liq_manuales_lista_params: Option<LiqManualesListaParam> => "m:argLiqManualesListaParams",
} []);

record!(LiqManualesListaParam "LiqManualesListaParam" [] {
    identificador_liquidacion: Option<String> => "m:IdentificadorLiquidacion",
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    cuit_titular: Option<String> => "m:CuitTitular",
    codigo_aduana_registro: Option<String> => "m:CodigoAduanaRegistro",
    codigo_motivo_liquidacion: Option<String> => "m:CodigoMotivoLiquidacion",
    codigo_estado_liquidacion: Option<String> => "m:CodigoEstadoLiquidacion",
    fecha_estado_desde: crate::Nillable<String> => "m:FechaEstadoDesde",
    fecha_estado_hasta: crate::Nillable<String> => "m:FechaEstadoHasta",
} []);

record!(LiqManualesListaResponse "LiqManualesListaResponse" [] {
    liq_manuales_lista_result: Option<LiqManualesListaRta> => "m:LiqManualesListaResult",
} []);

record!(LiqManualesListaRta "LiqManualesListaRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    liquidaciones_manuales: Option<ArrayOfLiquidacionesListaItem1> => "m:LiquidacionesManuales",
} []);

record!(ArrayOfLiquidacionesListaItem1 "ArrayOfLiquidacionesListaItem1" [] {
    liquidacion_manual: Vec<crate::Nillable<LiquidacionesListaItem>> => "m:LiquidacionManual",
} []);

record!(LiqManualesDetallePago "LiqManualesDetallePago" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_identificador_liquidacion: Option<String> => "m:argIdentificadorLiquidacion",
} []);

record!(LiqManualesDetallePagoResponse "LiqManualesDetallePagoResponse" [] {
    liq_manuales_detalle_pago_result: Option<LiqManualesDetallePagoRta> => "m:LiqManualesDetallePagoResult",
} []);

record!(LiqManualesDetallePagoRta "LiqManualesDetallePagoRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    detalles_pago: Option<ArrayOfDetallePago> => "m:DetallesPago",
} []);

record!(ArrayOfDetallePago "ArrayOfDetallePago" [] {
    detalle_pago: Vec<crate::Nillable<DetallePago>> => "m:DetallePago",
} []);

record!(DetallePago "DetallePago" [] {
    identificador_fondos: Option<String> => "m:IdentificadorFondos",
    monto_pagado: crate::FixedDecimal => "m:MontoPagado",
    codigo_moneda_pago: Option<String> => "m:CodigoMonedaPago",
    fecha_pago: String => "m:FechaPago",
    vep_asociado: crate::FixedDecimal => "m:VepAsociado",
} []);

record!(CtrlDivDestInformadaLista "CtrlDivDestInformadaLista" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_ctrl_div_dest_informada_lista: Option<CtrlDivDestInformadaListaParam> => "m:argCtrlDivDestInformadaLista",
} []);

record!(CtrlDivDestInformadaListaParam "CtrlDivDestInformadaListaParam" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    identificador_destinacion: Option<String> => "m:IdentificadorDestinacion",
    fecha_liq_divisa_desde: crate::Nillable<String> => "m:FechaLiqDivisaDesde",
    fecha_liq_divisa_hasta: crate::Nillable<String> => "m:FechaLiqDivisaHasta",
} []);

record!(CtrlDivDestInformadaListaResponse "CtrlDivDestInformadaListaResponse" [] {
    ctrl_div_dest_informada_lista_result: Option<CtrlDivDestInformadaListaRta> => "m:CtrlDivDestInformadaListaResult",
} []);

record!(CtrlDivDestInformadaListaRta "CtrlDivDestInformadaListaRta" [] {
    lista_errores: Option<ArrayOfMensaje> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    destinaciones_informadas: Option<ArrayOfCtrlDivDestInformadaListaItem> => "m:DestinacionesInformadas",
} []);

record!(ArrayOfCtrlDivDestInformadaListaItem "ArrayOfCtrlDivDestInformadaListaItem" [] {
    destinacion_informada: Vec<crate::Nillable<CtrlDivDestInformadaListaItem>> => "m:DestinacionInformada",
} []);

record!(CtrlDivDestInformadaListaItem "CtrlDivDestInformadaListaItem" [] {
    cabecera: Option<CtrlDivCabeceraDestinaciones> => "m:cabecera",
    detalle: Option<ArrayOfCtrlDivDetalleDestinaciones> => "m:detalle",
} []);

record!(CtrlDivCabeceraDestinaciones "CtrlDivCabeceraDestinaciones" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    desc_importador_exportador: Option<String> => "m:DescImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    desc_despachante: Option<String> => "m:DescDespachante",
} []);

record!(ArrayOfCtrlDivDetalleDestinaciones "ArrayOfCtrlDivDetalleDestinaciones" [] {
    ctrl_div_detalle_destinaciones: Vec<crate::Nillable<CtrlDivDetalleDestinaciones>> => "m:CtrlDivDetalleDestinaciones",
} []);

record!(CtrlDivDetalleDestinaciones "CtrlDivDetalleDestinaciones" [] {
    identificador_destinacion: Option<String> => "m:IdentificadorDestinacion",
    fecha_compl_tram: Option<String> => "m:FechaComplTram",
    codigo_banco: Option<String> => "m:CodigoBanco",
    descripcion_banco: Option<String> => "m:DescripcionBanco",
    aut_banco: Option<String> => "m:AutBanco",
    codigo_aduana: Option<String> => "m:CodigoAduana",
    descripcion_aduana: Option<String> => "m:DescripcionAduana",
    tratado: Option<String> => "m:Tratado",
    nro_secuencial: Option<String> => "m:NroSecuencial",
    resol56: Option<String> => "m:Resol56",
    fecha_informado_bcra: Option<String> => "m:FechaInformadoBCRA",
    fecha_liquidacion_div: Option<String> => "m:FechaLiquidacionDiv",
    procesado: Option<String> => "m:Procesado",
} []);

record!(ConsultarCumpCtrlDivisaXEst "ConsultarCumpCtrlDivisaXEst" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    input_cump_ctrl_divisa_x_est: Option<InputCumpCtrlDivisaXEst> => "m:inputCumpCtrlDivisaXEst",
} []);

record!(InputCumpCtrlDivisaXEst "InputCumpCtrlDivisaXEst" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    fecha_liquidacion_desde: crate::Nillable<String> => "m:FechaLiquidacionDesde",
    fecha_liquidacion_hasta: crate::Nillable<String> => "m:FechaLiquidacionHasta",
    estado: i16 => "m:Estado",
} []);

record!(ConsultarCumpCtrlDivisaXEstResponse "ConsultarCumpCtrlDivisaXEstResponse" [] {
    consultar_cump_ctrl_divisa_x_est_result: Option<ResultadoEjecucionOfListOfCumpCtrlDivisaXEst> => "m:ConsultarCumpCtrlDivisaXEstResult",
} []);

record!(ResultadoEjecucionOfListOfCumpCtrlDivisaXEst "ResultadoEjecucionOfListOfCumpCtrlDivisaXEst" [] {
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    resultado: Option<ArrayOfCumpCtrlDivisaXEst> => "m:Resultado",
    errores: Option<ArrayOfErrorEjecucion> => "m:Errores",
} []);

record!(ArrayOfCumpCtrlDivisaXEst "ArrayOfCumpCtrlDivisaXEst" [] {
    cump_ctrl_divisa_x_est: Vec<crate::Nillable<CumpCtrlDivisaXEst>> => "m:CumpCtrlDivisaXEst",
} []);

record!(CumpCtrlDivisaXEst "CumpCtrlDivisaXEst" [] {
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    razon_social_importador_exportador: Option<String> => "m:RazonSocialImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    razon_social_despachante: Option<String> => "m:RazonSocialDespachante",
    estado: Option<String> => "m:Estado",
    cod_banco: Option<String> => "m:CodBanco",
    desc_banco: Option<String> => "m:DescBanco",
    fecha_liquidacion: crate::Nillable<String> => "m:FechaLiquidacion",
    fecha_ultima_actualizacion: crate::Nillable<String> => "m:FechaUltimaActualizacion",
} []);

record!(ConsultarVepXDestinacion "ConsultarVepXDestinacion" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    input_vep_x_destinacion: Option<InputVepXDestinacion> => "m:inputVepXDestinacion",
} []);

record!(InputVepXDestinacion "InputVepXDestinacion" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    documento_referencia: Option<String> => "m:DocumentoReferencia",
} []);

record!(ConsultarVepXDestinacionResponse "ConsultarVepXDestinacionResponse" [] {
    consultar_vep_x_destinacion_result: Option<ResultadoEjecucionOfListOfVep> => "m:ConsultarVepXDestinacionResult",
} []);

record!(ResultadoEjecucionOfListOfVep "ResultadoEjecucionOfListOfVEP" [] {
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    resultado: Option<ArrayOfVep> => "m:Resultado",
    errores: Option<ArrayOfErrorEjecucion> => "m:Errores",
} []);

record!(ArrayOfVep "ArrayOfVEP" [] {
    vep: Vec<crate::Nillable<Vep>> => "m:VEP",
} []);

record!(Vep "VEP" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    razon_social_importador_exportador: Option<String> => "m:RazonSocialImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    razon_social_despachante: Option<String> => "m:RazonSocialDespachante",
    fecha_pago: crate::Nillable<String> => "m:FechaPago",
    documento_referencia: Option<String> => "m:DocumentoReferencia",
    lman: Option<String> => "m:LMAN",
    boleta: Option<String> => "m:Boleta",
    nro_vep: crate::Nillable<crate::FixedDecimal> => "m:NroVEP",
    concepto: Option<String> => "m:Concepto",
    desc_abr_concepto: Option<String> => "m:DescAbrConcepto",
    importe: crate::Nillable<crate::FixedDecimal> => "m:Importe",
    fecha_cumplido: crate::Nillable<String> => "m:FechaCumplido",
    moneda: Option<String> => "m:Moneda",
    desc_moneda: Option<String> => "m:DescMoneda",
    tipo_documento_particular: Option<String> => "m:TipoDocumentoParticular",
    nro_documento_particular: Option<String> => "m:NroDocumentoParticular",
    razon_social_particular: Option<String> => "m:RazonSocialParticular",
    cod_motivo_liquidacion: Option<String> => "m:CodMotivoLiquidacion",
    desc_motivo_liquidacion: Option<String> => "m:DescMotivoLiquidacion",
} []);

record!(ConsultarVepXLiqManual "ConsultarVepXLiqManual" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    input_vep_x_liq_manual: Option<InputVepXLiqManual> => "m:inputVepXLiqManual",
} []);

record!(InputVepXLiqManual "InputVepXLiqManual" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    lman: Option<String> => "m:LMAN",
} []);

record!(ConsultarVepXLiqManualResponse "ConsultarVepXLiqManualResponse" [] {
    consultar_vep_x_liq_manual_result: Option<ResultadoEjecucionOfListOfVep> => "m:ConsultarVepXLiqManualResult",
} []);

record!(ConsultarVepXFechaPago "ConsultarVepXFechaPago" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    input_vep_x_fec_pago: Option<InputVepXFecPago> => "m:inputVepXFecPago",
} []);

record!(InputVepXFecPago "InputVepXFecPago" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    fecha_pago_desde: crate::Nillable<String> => "m:FechaPagoDesde",
    fecha_pago_hasta: crate::Nillable<String> => "m:FechaPagoHasta",
} []);

record!(ConsultarVepXFechaPagoResponse "ConsultarVepXFechaPagoResponse" [] {
    consultar_vep_x_fecha_pago_result: Option<ResultadoEjecucionOfListOfVep> => "m:ConsultarVepXFechaPagoResult",
} []);

record!(ConsultarVepXFechaCumplido "ConsultarVepXFechaCumplido" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    input_vep_x_fec_cumplido: Option<InputVepXFecCumplido> => "m:inputVepXFecCumplido",
} []);

record!(InputVepXFecCumplido "InputVepXFecCumplido" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    fecha_cumplido_desde: crate::Nillable<String> => "m:FechaCumplidoDesde",
    fecha_cumplido_hasta: crate::Nillable<String> => "m:FechaCumplidoHasta",
} []);

record!(ConsultarVepXFechaCumplidoResponse "ConsultarVepXFechaCumplidoResponse" [] {
    consultar_vep_x_fecha_cumplido_result: Option<ResultadoEjecucionOfListOfVep> => "m:ConsultarVepXFechaCumplidoResult",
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

operation!(ConsultarResultadoValoracion => ConsultarResultadoValoracionResponse, "ConsultarResultadoValoracion", "m:ConsultarResultadoValoracion", "ConsultarResultadoValoracionResponse", "Ar.Gob.Afip.Dga.wconsrecaudacion/ConsultarResultadoValoracion", true, false);
operation!(BeneficiosExpoDestinaciones => BeneficiosExpoDestinacionesResponse, "BeneficiosExpoDestinaciones", "m:BeneficiosExpoDestinaciones", "BeneficiosExpoDestinacionesResponse", "Ar.Gob.Afip.Dga.wconsrecaudacion/BeneficiosExpoDestinaciones", true, false);
operation!(BeneficiosExpoDetalle => BeneficiosExpoDetalleResponse, "BeneficiosExpoDetalle", "m:BeneficiosExpoDetalle", "BeneficiosExpoDetalleResponse", "Ar.Gob.Afip.Dga.wconsrecaudacion/BeneficiosExpoDetalle", true, false);
operation!(BeneficiosExpoDevoluciones => BeneficiosExpoDevolucionesResponse, "BeneficiosExpoDevoluciones", "m:BeneficiosExpoDevoluciones", "BeneficiosExpoDevolucionesResponse", "Ar.Gob.Afip.Dga.wconsrecaudacion/BeneficiosExpoDevoluciones", true, false);
operation!(BeneficiosExpoRequisitos => BeneficiosExpoRequisitosResponse, "BeneficiosExpoRequisitos", "m:BeneficiosExpoRequisitos", "BeneficiosExpoRequisitosResponse", "Ar.Gob.Afip.Dga.wconsrecaudacion/BeneficiosExpoRequisitos", true, false);
operation!(LiquidacionesLista => LiquidacionesListaResponse, "LiquidacionesLista", "m:LiquidacionesLista", "LiquidacionesListaResponse", "Ar.Gob.Afip.Dga.wconsrecaudacion/LiquidacionesLista", true, false);
operation!(LiquidacionesOperAsociadas => LiquidacionesOperAsociadasResponse, "LiquidacionesOperAsociadas", "m:LiquidacionesOperAsociadas", "LiquidacionesOperAsociadasResponse", "Ar.Gob.Afip.Dga.wconsrecaudacion/LiquidacionesOperAsociadas", true, false);
operation!(GarantiasLista => GarantiasListaResponse, "GarantiasLista", "m:GarantiasLista", "GarantiasListaResponse", "Ar.Gob.Afip.Dga.wconsrecaudacion/GarantiasLista", true, false);
operation!(GarantiasAfectaciones => GarantiasAfectacionesResponse, "GarantiasAfectaciones", "m:GarantiasAfectaciones", "GarantiasAfectacionesResponse", "Ar.Gob.Afip.Dga.wconsrecaudacion/GarantiasAfectaciones", true, false);
operation!(DepAfecPorSaldo => DepAfecPorSaldoResponse, "DepAfecPorSaldo", "m:DepAfecPorSaldo", "DepAfecPorSaldoResponse", "Ar.Gob.Afip.Dga.wconsrecaudacion/DepAfecPorSaldo", true, false);
operation!(DepAfecPorSaldoDetalle => DepAfecPorSaldoDetalleResponse, "DepAfecPorSaldoDetalle", "m:DepAfecPorSaldoDetalle", "DepAfecPorSaldoDetalleResponse", "Ar.Gob.Afip.Dga.wconsrecaudacion/DepAfecPorSaldoDetalle", true, false);
operation!(DepAfecPorFecha => DepAfecPorFechaResponse, "DepAfecPorFecha", "m:DepAfecPorFecha", "DepAfecPorFechaResponse", "Ar.Gob.Afip.Dga.wconsrecaudacion/DepAfecPorFecha", true, false);
operation!(DepAfecPorFechaDetalle => DepAfecPorFechaDetalleResponse, "DepAfecPorFechaDetalle", "m:DepAfecPorFechaDetalle", "DepAfecPorFechaDetalleResponse", "Ar.Gob.Afip.Dga.wconsrecaudacion/DepAfecPorFechaDetalle", true, false);
operation!(DepAfecPorBoleta => DepAfecPorBoletaResponse, "DepAfecPorBoleta", "m:DepAfecPorBoleta", "DepAfecPorBoletaResponse", "Ar.Gob.Afip.Dga.wconsrecaudacion/DepAfecPorBoleta", true, false);
operation!(DepAfecPorBoletaDetalle => DepAfecPorBoletaDetalleResponse, "DepAfecPorBoletaDetalle", "m:DepAfecPorBoletaDetalle", "DepAfecPorBoletaDetalleResponse", "Ar.Gob.Afip.Dga.wconsrecaudacion/DepAfecPorBoletaDetalle", true, false);
operation!(LiqManualesLista => LiqManualesListaResponse, "LiqManualesLista", "m:LiqManualesLista", "LiqManualesListaResponse", "Ar.Gob.Afip.Dga.wconsrecaudacion/LiqManualesLista", true, false);
operation!(LiqManualesDetallePago => LiqManualesDetallePagoResponse, "LiqManualesDetallePago", "m:LiqManualesDetallePago", "LiqManualesDetallePagoResponse", "Ar.Gob.Afip.Dga.wconsrecaudacion/LiqManualesDetallePago", true, false);
operation!(CtrlDivDestInformadaLista => CtrlDivDestInformadaListaResponse, "CtrlDivDestInformadaLista", "m:CtrlDivDestInformadaLista", "CtrlDivDestInformadaListaResponse", "Ar.Gob.Afip.Dga.wconsrecaudacion/CtrlDivDestInformadaLista", true, false);
operation!(ConsultarCumpCtrlDivisaXEst => ConsultarCumpCtrlDivisaXEstResponse, "ConsultarCumpCtrlDivisaXEst", "m:ConsultarCumpCtrlDivisaXEst", "ConsultarCumpCtrlDivisaXEstResponse", "Ar.Gob.Afip.Dga.wconsrecaudacion/ConsultarCumpCtrlDivisaXEst", true, false);
operation!(ConsultarVepXDestinacion => ConsultarVepXDestinacionResponse, "ConsultarVepXDestinacion", "m:ConsultarVepXDestinacion", "ConsultarVepXDestinacionResponse", "Ar.Gob.Afip.Dga.wconsrecaudacion/ConsultarVepXDestinacion", true, false);
operation!(ConsultarVepXLiqManual => ConsultarVepXLiqManualResponse, "ConsultarVepXLiqManual", "m:ConsultarVepXLiqManual", "ConsultarVepXLiqManualResponse", "Ar.Gob.Afip.Dga.wconsrecaudacion/ConsultarVepXLiqManual", true, false);
operation!(ConsultarVepXFechaPago => ConsultarVepXFechaPagoResponse, "ConsultarVepXFechaPago", "m:ConsultarVepXFechaPago", "ConsultarVepXFechaPagoResponse", "Ar.Gob.Afip.Dga.wconsrecaudacion/ConsultarVepXFechaPago", true, false);
operation!(ConsultarVepXFechaCumplido => ConsultarVepXFechaCumplidoResponse, "ConsultarVepXFechaCumplido", "m:ConsultarVepXFechaCumplido", "ConsultarVepXFechaCumplidoResponse", "Ar.Gob.Afip.Dga.wconsrecaudacion/ConsultarVepXFechaCumplido", true, false);
operation!(Dummy => DummyResponse, "Dummy", "m:Dummy", "DummyResponse", "Ar.Gob.Afip.Dga.wconsrecaudacion/Dummy", false, false);
