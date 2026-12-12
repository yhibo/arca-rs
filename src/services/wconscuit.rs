//! Typed wconscuit requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wconscuit",
    namespace: "Ar.Gob.Afip.Dga.MOA.Ws.Wconscuit",
    sandbox: "https://wsaduhomoext.afip.gob.ar/diav2/wconscuit/wconscuit.asmx",
    production: "https://webservicesadu.afip.gov.ar/DIAV2/wconscuit/wconscuit.asmx",
    ticket: "",
    extra_namespaces: "",
    soap12: false,
};

record!(ConsultarDeudaAduaNoVencEnc "ConsultarDeudaAduaNoVencEnc" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    input_deuda_aduanera: Option<InputDeudaAduanera> => "m:inputDeudaAduanera",
} []);

record!(WsAutenticacionEmpresa "WSAutenticacionEmpresa" ["m:Token" => "token", "m:Sign" => "sign", "m:CuitEmpresaConectada" => "cuit"] {
    tipo_agente: Option<String> => "m:TipoAgente",
    rol: Option<String> => "m:Rol",
} []);

record!(InputDeudaAduanera "InputDeudaAduanera" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
} []);

record!(ConsultarDeudaAduaNoVencEncResponse "ConsultarDeudaAduaNoVencEncResponse" [] {
    consultar_deuda_adua_no_venc_enc_result: Option<ResultadoEjecucionOfListOfDeudaAduaneraBase> => "m:ConsultarDeudaAduaNoVencEncResult",
} []);

record!(ResultadoEjecucionOfListOfDeudaAduaneraBase "ResultadoEjecucionOfListOfDeudaAduaneraBase" [] {
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    resultado: Option<ArrayOfDeudaAduaneraBase> => "m:Resultado",
    errores: Option<ArrayOfErrorEjecucion> => "m:Errores",
} []);

record!(ArrayOfDeudaAduaneraBase "ArrayOfDeudaAduaneraBase" [] {
    deuda_aduanera_base: Vec<crate::Nillable<DeudaAduaneraBase>> => "m:DeudaAduaneraBase",
} []);

record!(DeudaAduaneraBase "DeudaAduaneraBase" [] {
    liquidacion: Option<String> => "m:Liquidacion",
    motivo: Option<String> => "m:Motivo",
    despachante: Option<String> => "m:Despachante",
    documento_referencia: Option<String> => "m:DocumentoReferencia",
    tipo_operacion: Option<String> => "m:TipoOperacion",
    fecha_emision: String => "m:FechaEmision",
    fecha_vencimiento: crate::Nillable<String> => "m:FechaVencimiento",
    estado: Option<String> => "m:Estado",
    monto: crate::FixedDecimal => "m:Monto",
} []);

record!(ArrayOfErrorEjecucion "ArrayOfErrorEjecucion" [] {
    error_ejecucion: Vec<crate::Nillable<ErrorEjecucion>> => "m:ErrorEjecucion",
} []);

record!(ErrorEjecucion "ErrorEjecucion" [] {
    codigo: Option<String> => "m:Codigo",
    descripcion: Option<String> => "m:Descripcion",
} []);

record!(ConsultarDeudaAduaVencEnc "ConsultarDeudaAduaVencEnc" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    input_deuda_aduanera: Option<InputDeudaAduanera> => "m:inputDeudaAduanera",
} []);

record!(ConsultarDeudaAduaVencEncResponse "ConsultarDeudaAduaVencEncResponse" [] {
    consultar_deuda_adua_venc_enc_result: Option<ResultadoEjecucionOfListOfDeudaAduaneraBase> => "m:ConsultarDeudaAduaVencEncResult",
} []);

record!(ConsultarDeudaAduaVencImpPmf "ConsultarDeudaAduaVencImpPmf" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    input_deuda_aduanera: Option<InputDeudaAduanera> => "m:inputDeudaAduanera",
} []);

record!(ConsultarDeudaAduaVencImpPmfResponse "ConsultarDeudaAduaVencImpPmfResponse" [] {
    consultar_deuda_adua_venc_imp_pmf_result: Option<ResultadoEjecucionOfListOfDeudaAduaneraBase> => "m:ConsultarDeudaAduaVencImpPmfResult",
} []);

record!(ConsultarDeudaAduaVencExcPag "ConsultarDeudaAduaVencExcPag" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    input_deuda_aduanera: Option<InputDeudaAduanera> => "m:inputDeudaAduanera",
} []);

record!(ConsultarDeudaAduaVencExcPagResponse "ConsultarDeudaAduaVencExcPagResponse" [] {
    consultar_deuda_adua_venc_exc_pag_result: Option<ResultadoEjecucionOfListOfDeudaAduaneraVencExcepPag> => "m:ConsultarDeudaAduaVencExcPagResult",
} []);

record!(ResultadoEjecucionOfListOfDeudaAduaneraVencExcepPag "ResultadoEjecucionOfListOfDeudaAduaneraVencExcepPag" [] {
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    resultado: Option<ArrayOfDeudaAduaneraVencExcepPag> => "m:Resultado",
    errores: Option<ArrayOfErrorEjecucion> => "m:Errores",
} []);

record!(ArrayOfDeudaAduaneraVencExcepPag "ArrayOfDeudaAduaneraVencExcepPag" [] {
    deuda_aduanera_venc_excep_pag: Vec<crate::Nillable<DeudaAduaneraVencExcepPag>> => "m:DeudaAduaneraVencExcepPag",
} []);

record!(DeudaAduaneraVencExcepPag "DeudaAduaneraVencExcepPag" [] {
    liquidacion: Option<String> => "m:Liquidacion",
    motivo: Option<String> => "m:Motivo",
    despachante: Option<String> => "m:Despachante",
    documento_referencia: Option<String> => "m:DocumentoReferencia",
    tipo_operacion: Option<String> => "m:TipoOperacion",
    fecha_emision: String => "m:FechaEmision",
    fecha_vencimiento: crate::Nillable<String> => "m:FechaVencimiento",
    estado: Option<String> => "m:Estado",
    monto: crate::FixedDecimal => "m:Monto",
    actuacion: Option<String> => "m:Actuacion",
    motivo_excepcion: Option<String> => "m:MotivoExcepcion",
    dictamen: Option<String> => "m:Dictamen",
    concepto_excepcion: Option<String> => "m:ConceptoExcepcion",
    oficio: Option<String> => "m:Oficio",
    observaciones: Option<String> => "m:Observaciones",
} []);

record!(ConsultarDeudores "ConsultarDeudores" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    input_deudor: Option<InputDeudor> => "m:inputDeudor",
} []);

record!(InputDeudor "InputDeudor" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
} []);

record!(ConsultarDeudoresResponse "ConsultarDeudoresResponse" [] {
    consultar_deudores_result: Option<ResultadoEjecucionOfListOfDeudor> => "m:ConsultarDeudoresResult",
} []);

record!(ResultadoEjecucionOfListOfDeudor "ResultadoEjecucionOfListOfDeudor" [] {
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    resultado: Option<ArrayOfDeudor> => "m:Resultado",
    errores: Option<ArrayOfErrorEjecucion> => "m:Errores",
} []);

record!(ArrayOfDeudor "ArrayOfDeudor" [] {
    deudor: Vec<crate::Nillable<Deudor>> => "m:Deudor",
} []);

record!(Deudor "Deudor" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    codigo_impuesto: i32 => "m:CodigoImpuesto",
    descripcion_impuesto: Option<String> => "m:DescripcionImpuesto",
    fecha: crate::Nillable<String> => "m:Fecha",
    tipo_incumplimiento: Option<String> => "m:TipoIncumplimiento",
    desc_incumplimiento: Option<String> => "m:DescIncumplimiento",
    periodo: Option<String> => "m:Periodo",
    cod_concepto: Option<String> => "m:CodConcepto",
    desc_concepto: Option<String> => "m:DescConcepto",
    cod_subconcepto: Option<String> => "m:CodSubconcepto",
    desc_subconcepto: Option<String> => "m:DescSubconcepto",
} []);

record!(ConsultarSanciones "ConsultarSanciones" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    input_sancion: Option<InputSancion> => "m:inputSancion",
} []);

record!(InputSancion "InputSancion" [] {
    cuit: Option<String> => "m:Cuit",
} []);

record!(ConsultarSancionesResponse "ConsultarSancionesResponse" [] {
    consultar_sanciones_result: Option<ResultadoEjecucionOfListOfSancion> => "m:ConsultarSancionesResult",
} []);

record!(ResultadoEjecucionOfListOfSancion "ResultadoEjecucionOfListOfSancion" [] {
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    resultado: Option<ArrayOfSancion> => "m:Resultado",
    errores: Option<ArrayOfErrorEjecucion> => "m:Errores",
} []);

record!(ArrayOfSancion "ArrayOfSancion" [] {
    sancion: Vec<crate::Nillable<Sancion>> => "m:Sancion",
} []);

record!(Sancion "Sancion" [] {
    cuit: Option<String> => "m:Cuit",
    razon_social: Option<String> => "m:RazonSocial",
    tipo_usuario: Option<String> => "m:TipoUsuario",
    codigo_aduana: Option<String> => "m:CodigoAduana",
    descripcion_aduana: Option<String> => "m:DescripcionAduana",
    dependencia_sancionante: Option<String> => "m:DependenciaSancionante",
    motivo: Option<String> => "m:Motivo",
    fecha_inicio_sancion: crate::Nillable<String> => "m:FechaInicioSancion",
    fecha_fin_sancion: crate::Nillable<String> => "m:FechaFinSancion",
    tipo_documento: Option<String> => "m:TipoDocumento",
    nro_documento: Option<String> => "m:NroDocumento",
    ind_habilitado_operar: Option<String> => "m:IndHabilitadoOperar",
    ind_habilitado_liquidar: Option<String> => "m:IndHabilitadoLiquidar",
    ind_habilitado_cobrar: Option<String> => "m:IndHabilitadoCobrar",
} []);

record!(ConsultarHabilitRegCvdi "ConsultarHabilitRegCVDI" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    input_habilitacion_reg_cvdi: Option<InputHabilitacionRegCvdi> => "m:inputHabilitacionRegCVDI",
} []);

record!(InputHabilitacionRegCvdi "InputHabilitacionRegCVDI" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
} []);

record!(ConsultarHabilitRegCvdiResponse "ConsultarHabilitRegCVDIResponse" [] {
    consultar_habilit_reg_cvdi_result: Option<ResultadoEjecucionOfListOfHabilitacionRegCvdi> => "m:ConsultarHabilitRegCVDIResult",
} []);

record!(ResultadoEjecucionOfListOfHabilitacionRegCvdi "ResultadoEjecucionOfListOfHabilitacionRegCVDI" [] {
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    resultado: Option<ArrayOfHabilitacionRegCvdi> => "m:Resultado",
    errores: Option<ArrayOfErrorEjecucion> => "m:Errores",
} []);

record!(ArrayOfHabilitacionRegCvdi "ArrayOfHabilitacionRegCVDI" [] {
    habilitacion_reg_cvdi: Vec<crate::Nillable<HabilitacionRegCvdi>> => "m:HabilitacionRegCVDI",
} []);

record!(HabilitacionRegCvdi "HabilitacionRegCVDI" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    descripcion: Option<String> => "m:Descripcion",
    texto: Option<String> => "m:Texto",
} []);

record!(ConsultarTransfCbuExpoDet "ConsultarTransfCbuExpoDet" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    input_transferencia_cbu_export_det: Option<InputTransferenciaCbuExportDet> => "m:inputTransferenciaCBUExportDet",
} []);

record!(InputTransferenciaCbuExportDet "InputTransferenciaCBUExportDet" [] {
    tipo_movimiento: Option<String> => "m:TipoMovimiento",
    cuit_exportador: Option<String> => "m:CuitExportador",
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    cbu: Option<String> => "m:CBU",
    fecha_transferencia_desde: crate::Nillable<String> => "m:FechaTransferenciaDesde",
    fecha_transferencia_hasta: crate::Nillable<String> => "m:FechaTransferenciaHasta",
    codigo_entidad_bancaria: Option<String> => "m:CodigoEntidadBancaria",
} []);

record!(ConsultarTransfCbuExpoDetResponse "ConsultarTransfCbuExpoDetResponse" [] {
    consultar_transf_cbu_expo_det_result: Option<ResultadoEjecucionOfListOfTransferenciaCbuExportDet> => "m:ConsultarTransfCbuExpoDetResult",
} []);

record!(ResultadoEjecucionOfListOfTransferenciaCbuExportDet "ResultadoEjecucionOfListOfTransferenciaCBUExportDet" [] {
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    resultado: Option<ArrayOfTransferenciaCbuExportDet> => "m:Resultado",
    errores: Option<ArrayOfErrorEjecucion> => "m:Errores",
} []);

record!(ArrayOfTransferenciaCbuExportDet "ArrayOfTransferenciaCBUExportDet" [] {
    transferencia_cbu_export_det: Vec<crate::Nillable<TransferenciaCbuExportDet>> => "m:TransferenciaCBUExportDet",
} []);

record!(TransferenciaCbuExportDet "TransferenciaCBUExportDet" [] {
    identificador_destinacion: Option<String> => "m:IdentificadorDestinacion",
    identificador_devolucion: Option<String> => "m:IdentificadorDevolucion",
    codigo_estado: Option<String> => "m:CodigoEstado",
    desc_estado: Option<String> => "m:DescEstado",
    fecha_transferencia: String => "m:FechaTransferencia",
    codigo_motivo: Option<String> => "m:CodigoMotivo",
    desc_motivo: Option<String> => "m:DescMotivo",
    importe: crate::FixedDecimal => "m:Importe",
    nro_transferencia: Option<String> => "m:NroTransferencia",
} []);

record!(ConsultarTransfCbuExpoList "ConsultarTransfCbuExpoList" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    input_transferencia_cbu_export_cab: Option<InputTransferenciaCbuExportCab> => "m:inputTransferenciaCBUExportCab",
} []);

record!(InputTransferenciaCbuExportCab "InputTransferenciaCBUExportCab" [] {
    cuit_exportador: Option<String> => "m:CuitExportador",
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    cbu: Option<String> => "m:CBU",
    fecha_transferencia_desde: crate::Nillable<String> => "m:FechaTransferenciaDesde",
    fecha_transferencia_hasta: crate::Nillable<String> => "m:FechaTransferenciaHasta",
} []);

record!(ConsultarTransfCbuExpoListResponse "ConsultarTransfCbuExpoListResponse" [] {
    consultar_transf_cbu_expo_list_result: Option<ResultadoEjecucionOfListOfTransferenciaCbuExportCab> => "m:ConsultarTransfCbuExpoListResult",
} []);

record!(ResultadoEjecucionOfListOfTransferenciaCbuExportCab "ResultadoEjecucionOfListOfTransferenciaCBUExportCab" [] {
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    resultado: Option<ArrayOfTransferenciaCbuExportCab> => "m:Resultado",
    errores: Option<ArrayOfErrorEjecucion> => "m:Errores",
} []);

record!(ArrayOfTransferenciaCbuExportCab "ArrayOfTransferenciaCBUExportCab" [] {
    transferencia_cbu_export_cab: Vec<crate::Nillable<TransferenciaCbuExportCab>> => "m:TransferenciaCBUExportCab",
} []);

record!(TransferenciaCbuExportCab "TransferenciaCBUExportCab" [] {
    tipo_movimiento: Option<String> => "m:TipoMovimiento",
    cbu: Option<String> => "m:CBU",
    codigo_banco: Option<String> => "m:CodigoBanco",
    razon_social_banco: Option<String> => "m:RazonSocialBanco",
    importe: crate::FixedDecimal => "m:Importe",
} []);

record!(ConsultarBenefExpoDet "ConsultarBenefExpoDet" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    input_benef_expo_detalle: Option<InputBenefExpoDetalle> => "m:inputBenefExpoDetalle",
} []);

record!(InputBenefExpoDetalle "InputBenefExpoDetalle" [] {
    cuit_exportador: Option<String> => "m:CuitExportador",
    codigo_estado: Option<String> => "m:CodigoEstado",
    codigo_detalle: Option<String> => "m:CodigoDetalle",
    fecha_estado_desde: crate::Nillable<String> => "m:FechaEstadoDesde",
    fecha_estado_hasta: crate::Nillable<String> => "m:FechaEstadoHasta",
} []);

record!(ConsultarBenefExpoDetResponse "ConsultarBenefExpoDetResponse" [] {
    consultar_benef_expo_det_result: Option<ResultadoEjecucionOfBenefExpoDetalle> => "m:ConsultarBenefExpoDetResult",
} []);

record!(ResultadoEjecucionOfBenefExpoDetalle "ResultadoEjecucionOfBenefExpoDetalle" [] {
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    resultado: Option<BenefExpoDetalle> => "m:Resultado",
    errores: Option<ArrayOfErrorEjecucion> => "m:Errores",
} []);

record!(BenefExpoDetalle "BenefExpoDetalle" [] {
    benef_expo_det_observados: Option<ArrayOfBenefExpoDetItemObservado> => "m:BenefExpoDetObservados",
    benef_expo_det_por_autorizar: Option<ArrayOfBenefExpoDetItemPorAutorizar> => "m:BenefExpoDetPorAutorizar",
    benef_expo_det_devol_generadas: Option<ArrayOfBenefExpoDetDevolGenerada> => "m:BenefExpoDetDevolGeneradas",
    benef_expo_det_en_convenio: Option<ArrayOfBenefExpoDetEnConvenio> => "m:BenefExpoDetEnConvenio",
} []);

record!(ArrayOfBenefExpoDetItemObservado "ArrayOfBenefExpoDetItemObservado" [] {
    benef_expo_det_item_observado: Vec<crate::Nillable<BenefExpoDetItemObservado>> => "m:BenefExpoDetItemObservado",
} []);

record!(BenefExpoDetItemObservado "BenefExpoDetItemObservado" [] {
    identificador_destinacion: Option<String> => "m:IdentificadorDestinacion",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    fecha_oficializacion: String => "m:FechaOficializacion",
    codigo_estado_destinacion: Option<String> => "m:CodigoEstadoDestinacion",
    fecha_estado_destinacion: String => "m:FechaEstadoDestinacion",
    monto_reintegro_dolares: crate::FixedDecimal => "m:MontoReintegroDolares",
} []);

record!(ArrayOfBenefExpoDetItemPorAutorizar "ArrayOfBenefExpoDetItemPorAutorizar" [] {
    benef_expo_det_item_por_autorizar: Vec<crate::Nillable<BenefExpoDetItemPorAutorizar>> => "m:BenefExpoDetItemPorAutorizar",
} []);

record!(BenefExpoDetItemPorAutorizar "BenefExpoDetItemPorAutorizar" [] {
    identificador_destinacion: Option<String> => "m:IdentificadorDestinacion",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    fecha_oficializacion: String => "m:FechaOficializacion",
    codigo_estado_destinacion: Option<String> => "m:CodigoEstadoDestinacion",
    fecha_estado_destinacion: String => "m:FechaEstadoDestinacion",
    monto_reintegro_dolares: crate::FixedDecimal => "m:MontoReintegroDolares",
} []);

record!(ArrayOfBenefExpoDetDevolGenerada "ArrayOfBenefExpoDetDevolGenerada" [] {
    benef_expo_det_devol_generada: Vec<crate::Nillable<BenefExpoDetDevolGenerada>> => "m:BenefExpoDetDevolGenerada",
} []);

record!(BenefExpoDetDevolGenerada "BenefExpoDetDevolGenerada" [] {
    identificador_destinacion: Option<String> => "m:IdentificadorDestinacion",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    cuit_despachante_desc: Option<String> => "m:CuitDespachanteDesc",
    fecha_oficializacion: String => "m:FechaOficializacion",
    numero_devolucion: Option<String> => "m:NumeroDevolucion",
    fecha_generacion_devolucion: String => "m:FechaGeneracionDevolucion",
    transferencia: Option<String> => "m:Transferencia",
    monto_reintegro_dolares: crate::FixedDecimal => "m:MontoReintegroDolares",
    monto_pesos: crate::FixedDecimal => "m:MontoPesos",
    fecha_estado_devolucion: String => "m:FechaEstadoDevolucion",
    estado_devolucion: Option<String> => "m:EstadoDevolucion",
    estado_devolucion_desc: Option<String> => "m:EstadoDevolucionDesc",
} []);

record!(ArrayOfBenefExpoDetEnConvenio "ArrayOfBenefExpoDetEnConvenio" [] {
    benef_expo_det_en_convenio: Vec<crate::Nillable<BenefExpoDetEnConvenio>> => "m:BenefExpoDetEnConvenio",
} []);

record!(BenefExpoDetEnConvenio "BenefExpoDetEnConvenio" [] {
    numero_convenio: i64 => "m:NumeroConvenio",
    fecha_creacion_convenio: String => "m:FechaCreacionConvenio",
    identificador_devolucion: Option<String> => "m:IdentificadorDevolucion",
    fecha_devolucion: String => "m:FechaDevolucion",
    transferencia: Option<String> => "m:Transferencia",
    monto_pesos: crate::FixedDecimal => "m:MontoPesos",
    convenio: Option<BenefExpoDetConvenio> => "m:Convenio",
} []);

record!(BenefExpoDetConvenio "BenefExpoDetConvenio" [] {
    codigo_inciso: Option<String> => "m:CodigoInciso",
    descripcion_codigo_inciso: Option<String> => "m:DescripcionCodigoInciso",
    lista_destinaciones_asociadas_convenio: Option<ArrayOfBenefExpoDetConvenioDestinacion> => "m:ListaDestinacionesAsociadasConvenio",
    lista_depositos_asociados_convenio: Option<ArrayOfBenefExpoDetConvenioDeposito> => "m:ListaDepositosAsociadosConvenio",
} []);

record!(ArrayOfBenefExpoDetConvenioDestinacion "ArrayOfBenefExpoDetConvenioDestinacion" [] {
    destinacion: Vec<crate::Nillable<BenefExpoDetConvenioDestinacion>> => "m:Destinacion",
} []);

record!(BenefExpoDetConvenioDestinacion "BenefExpoDetConvenioDestinacion" [] {
    identificador: Option<String> => "m:Identificador",
    monto_pesos: crate::FixedDecimal => "m:MontoPesos",
} []);

record!(ArrayOfBenefExpoDetConvenioDeposito "ArrayOfBenefExpoDetConvenioDeposito" [] {
    deposito: Vec<crate::Nillable<BenefExpoDetConvenioDeposito>> => "m:Deposito",
} []);

record!(BenefExpoDetConvenioDeposito "BenefExpoDetConvenioDeposito" [] {
    identificador: Option<String> => "m:Identificador",
    monto_pesos: crate::FixedDecimal => "m:MontoPesos",
    destinaciones_asociadas_deposito: Option<ArrayOfBenefExpoDetConvenioDestinacion1> => "m:DestinacionesAsociadasDeposito",
} []);

record!(ArrayOfBenefExpoDetConvenioDestinacion1 "ArrayOfBenefExpoDetConvenioDestinacion1" [] {
    benef_expo_det_convenio_destinacion: Vec<crate::Nillable<BenefExpoDetConvenioDestinacion>> => "m:BenefExpoDetConvenioDestinacion",
} []);

record!(ConsultarBenefExpoTot "ConsultarBenefExpoTot" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    input_benef_expo_totales_agrupados: Option<InputBenefExpoTotalesAgrupados> => "m:inputBenefExpoTotalesAgrupados",
} []);

record!(InputBenefExpoTotalesAgrupados "InputBenefExpoTotalesAgrupados" [] {
    cuit_exportador: Option<String> => "m:CuitExportador",
} []);

record!(ConsultarBenefExpoTotResponse "ConsultarBenefExpoTotResponse" [] {
    consultar_benef_expo_tot_result: Option<ResultadoEjecucionOfBenefExpoTotalAgrupado> => "m:ConsultarBenefExpoTotResult",
} []);

record!(ResultadoEjecucionOfBenefExpoTotalAgrupado "ResultadoEjecucionOfBenefExpoTotalAgrupado" [] {
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    resultado: Option<BenefExpoTotalAgrupado> => "m:Resultado",
    errores: Option<ArrayOfErrorEjecucion> => "m:Errores",
} []);

record!(BenefExpoTotalAgrupado "BenefExpoTotalAgrupado" [] {
    cantidad_total_destinaciones: crate::FixedDecimal => "m:CantidadTotalDestinaciones",
    monto_total_dolares: crate::FixedDecimal => "m:MontoTotalDolares",
    monto_total_pesos: crate::FixedDecimal => "m:MontoTotalPesos",
    totales_agrupados_x_estado: Option<ArrayOfBenefExpoTotalxEstado> => "m:TotalesAgrupadosXEstado",
} []);

record!(ArrayOfBenefExpoTotalxEstado "ArrayOfBenefExpoTotalxEstado" [] {
    total_estado: Vec<crate::Nillable<BenefExpoTotalxEstado>> => "m:TotalEstado",
} []);

record!(BenefExpoTotalxEstado "BenefExpoTotalxEstado" [] {
    codigo_estado: Option<String> => "m:CodigoEstado",
    estado: Option<String> => "m:Estado",
    cantidad_destinaciones: crate::FixedDecimal => "m:CantidadDestinaciones",
    monto_dolares: crate::FixedDecimal => "m:MontoDolares",
    monto_pesos: crate::FixedDecimal => "m:MontoPesos",
    detalles_items: Option<ArrayOfBenefExpoTotalxEstadoItem> => "m:DetallesItems",
} []);

record!(ArrayOfBenefExpoTotalxEstadoItem "ArrayOfBenefExpoTotalxEstadoItem" [] {
    detalle: Vec<crate::Nillable<BenefExpoTotalxEstadoItem>> => "m:Detalle",
} []);

record!(BenefExpoTotalxEstadoItem "BenefExpoTotalxEstadoItem" [] {
    motivo: Option<String> => "m:Motivo",
    descripcion_motivo: Option<String> => "m:DescripcionMotivo",
    cantidad_destinaciones: crate::FixedDecimal => "m:CantidadDestinaciones",
    monto_dolares: crate::FixedDecimal => "m:MontoDolares",
    monto_pesos: crate::FixedDecimal => "m:MontoPesos",
} []);

record!(DummyTestConnection "DummyTestConnection" [] {
    ws_autenticacion: WsAutenticacionEmpresa => "m:wsAutenticacion",
    dummy_test_connection_input: Option<DummyTestConnectionInput> => "m:dummyTestConnectionInput",
} []);

record!(DummyTestConnectionInput "DummyTestConnectionInput" [] {
    simular_respuesta_con_errores: bool => "m:SimularRespuestaConErrores",
} []);

record!(DummyTestConnectionResponse "DummyTestConnectionResponse" [] {
    dummy_test_connection_result: Option<ResultadoEjecucionOfDummyTestConnectionOutput> => "m:DummyTestConnectionResult",
} []);

record!(ResultadoEjecucionOfDummyTestConnectionOutput "ResultadoEjecucionOfDummyTestConnectionOutput" [] {
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    resultado: Option<DummyTestConnectionOutput> => "m:Resultado",
    errores: Option<ArrayOfErrorEjecucion> => "m:Errores",
} []);

record!(DummyTestConnectionOutput "DummyTestConnectionOutput" [] {
    numerico_entero: i32 => "m:NumericoEntero",
    numerico_decimal: crate::FixedDecimal => "m:NumericoDecimal",
    caracteres: Option<String> => "m:Caracteres",
    fecha: String => "m:Fecha",
} []);

record!(Dummy "Dummy" [] {

} []);

record!(DummyResponse "DummyResponse" [] {
    dummy_result: Option<ResultadoEjecucionOfDummyOutput> => "m:DummyResult",
} []);

record!(ResultadoEjecucionOfDummyOutput "ResultadoEjecucionOfDummyOutput" [] {
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    resultado: Option<DummyOutput> => "m:Resultado",
    errores: Option<ArrayOfErrorEjecucion> => "m:Errores",
} []);

record!(DummyOutput "DummyOutput" [] {
    app_server: Option<String> => "m:AppServer",
    db_server: Option<String> => "m:DbServer",
    auth_server: Option<String> => "m:AuthServer",
} []);

operation!(ConsultarDeudaAduaNoVencEnc => ConsultarDeudaAduaNoVencEncResponse, "ConsultarDeudaAduaNoVencEnc", "m:ConsultarDeudaAduaNoVencEnc", "ConsultarDeudaAduaNoVencEncResponse", "Ar.Gob.Afip.Dga.MOA.Ws.Wconscuit/ConsultarDeudaAduaNoVencEnc", true, false);
operation!(ConsultarDeudaAduaVencEnc => ConsultarDeudaAduaVencEncResponse, "ConsultarDeudaAduaVencEnc", "m:ConsultarDeudaAduaVencEnc", "ConsultarDeudaAduaVencEncResponse", "Ar.Gob.Afip.Dga.MOA.Ws.Wconscuit/ConsultarDeudaAduaVencEnc", true, false);
operation!(ConsultarDeudaAduaVencImpPmf => ConsultarDeudaAduaVencImpPmfResponse, "ConsultarDeudaAduaVencImpPmf", "m:ConsultarDeudaAduaVencImpPmf", "ConsultarDeudaAduaVencImpPmfResponse", "Ar.Gob.Afip.Dga.MOA.Ws.Wconscuit/ConsultarDeudaAduaVencImpPmf", true, false);
operation!(ConsultarDeudaAduaVencExcPag => ConsultarDeudaAduaVencExcPagResponse, "ConsultarDeudaAduaVencExcPag", "m:ConsultarDeudaAduaVencExcPag", "ConsultarDeudaAduaVencExcPagResponse", "Ar.Gob.Afip.Dga.MOA.Ws.Wconscuit/ConsultarDeudaAduaVencExcPag", true, false);
operation!(ConsultarDeudores => ConsultarDeudoresResponse, "ConsultarDeudores", "m:ConsultarDeudores", "ConsultarDeudoresResponse", "Ar.Gob.Afip.Dga.MOA.Ws.Wconscuit/ConsultarDeudores", true, false);
operation!(ConsultarSanciones => ConsultarSancionesResponse, "ConsultarSanciones", "m:ConsultarSanciones", "ConsultarSancionesResponse", "Ar.Gob.Afip.Dga.MOA.Ws.Wconscuit/ConsultarSanciones", true, false);
operation!(ConsultarHabilitRegCvdi => ConsultarHabilitRegCvdiResponse, "ConsultarHabilitRegCVDI", "m:ConsultarHabilitRegCVDI", "ConsultarHabilitRegCVDIResponse", "Ar.Gob.Afip.Dga.MOA.Ws.Wconscuit/ConsultarHabilitRegCVDI", true, false);
operation!(ConsultarTransfCbuExpoDet => ConsultarTransfCbuExpoDetResponse, "ConsultarTransfCbuExpoDet", "m:ConsultarTransfCbuExpoDet", "ConsultarTransfCbuExpoDetResponse", "Ar.Gob.Afip.Dga.MOA.Ws.Wconscuit/ConsultarTransfCbuExpoDet", true, false);
operation!(ConsultarTransfCbuExpoList => ConsultarTransfCbuExpoListResponse, "ConsultarTransfCbuExpoList", "m:ConsultarTransfCbuExpoList", "ConsultarTransfCbuExpoListResponse", "Ar.Gob.Afip.Dga.MOA.Ws.Wconscuit/ConsultarTransfCbuExpoList", true, false);
operation!(ConsultarBenefExpoDet => ConsultarBenefExpoDetResponse, "ConsultarBenefExpoDet", "m:ConsultarBenefExpoDet", "ConsultarBenefExpoDetResponse", "Ar.Gob.Afip.Dga.MOA.Ws.Wconscuit/ConsultarBenefExpoDet", true, false);
operation!(ConsultarBenefExpoTot => ConsultarBenefExpoTotResponse, "ConsultarBenefExpoTot", "m:ConsultarBenefExpoTot", "ConsultarBenefExpoTotResponse", "Ar.Gob.Afip.Dga.MOA.Ws.Wconscuit/ConsultarBenefExpoTot", true, false);
operation!(DummyTestConnection => DummyTestConnectionResponse, "DummyTestConnection", "m:DummyTestConnection", "DummyTestConnectionResponse", "Ar.Gob.Afip.Dga.MOA.Ws.Wconscuit/DummyTestConnection", true, false);
operation!(Dummy => DummyResponse, "Dummy", "m:Dummy", "DummyResponse", "Ar.Gob.Afip.Dga.MOA.Ws.Wconscuit/Dummy", false, false);
