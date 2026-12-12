//! Typed wconsdepositariofiel requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wconsdepositariofiel",
    namespace: "Ar.Gob.Afip.Dga.MOA.Ws.Wconsdepositariofiel",
    sandbox: "https://wsaduhomoext.afip.gob.ar/diav2/wconsdepositariofiel/wconsdepositariofiel.asmx",
    production: "https://webservicesadu.afip.gov.ar/DIAV2/wconsdepositariofiel/wconsdepositariofiel.asmx",
    ticket: "",
    extra_namespaces: "",
    soap12: false,
};

record!(ConsultarHistorialDelLegajo "ConsultarHistorialDelLegajo" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    input_historial_legajo: Option<InputHistorialLegajo> => "m:inputHistorialLegajo",
} []);

record!(WsAutenticacionEmpresa "WSAutenticacionEmpresa" ["m:Token" => "token", "m:Sign" => "sign", "m:CuitEmpresaConectada" => "cuit"] {
    tipo_agente: Option<String> => "m:TipoAgente",
    rol: Option<String> => "m:Rol",
} []);

record!(InputHistorialLegajo "InputHistorialLegajo" [] {
    id_legajo: Option<String> => "m:IdLegajo",
} []);

record!(ConsultarHistorialDelLegajoResponse "ConsultarHistorialDelLegajoResponse" [] {
    consultar_historial_del_legajo_result: Option<ResultadoEjecucionOfListOfHistorialLegajo> => "m:ConsultarHistorialDelLegajoResult",
} []);

record!(ResultadoEjecucionOfListOfHistorialLegajo "ResultadoEjecucionOfListOfHistorialLegajo" [] {
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    resultado: Option<ArrayOfHistorialLegajo> => "m:Resultado",
    errores: Option<ArrayOfErrorEjecucion> => "m:Errores",
} []);

record!(ArrayOfHistorialLegajo "ArrayOfHistorialLegajo" [] {
    historial_legajo: Vec<crate::Nillable<HistorialLegajo>> => "m:HistorialLegajo",
} []);

record!(HistorialLegajo "HistorialLegajo" [] {
    id_legajo: Option<String> => "m:IdLegajo",
    estado: Option<String> => "m:Estado",
    nro_ticket: crate::FixedDecimal => "m:NroTicket",
    fecha_estado: String => "m:FechaEstado",
    cuit_declarante: Option<String> => "m:CuitDeclarante",
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_depositario: Option<String> => "m:CuitDepositario",
    cuit_ata: Option<String> => "m:CuitAta",
    fecha_oficializacion: String => "m:FechaOficializacion",
    doc_adicional: Option<String> => "m:DocAdicional",
    autorizacion_retiro: Option<String> => "m:AutorizacionRetiro",
    codigo_aduana_operacion: Option<String> => "m:CodigoAduanaOperacion",
    desc_aduana_operacion: Option<String> => "m:DescAduanaOperacion",
    usuario: Option<String> => "m:Usuario",
    indicador_registro_valido: Option<String> => "m:IndicadorRegistroValido",
    motivo_denegatoria: Option<String> => "m:MotivoDenegatoria",
    fecha_aceptacion_psad: crate::Nillable<String> => "m:FechaAceptacionPSAD",
    observaciones: Option<String> => "m:Observaciones",
    indicador_psad: Option<String> => "m:IndicadorPSAD",
    indicador_incumpl_retiro: Option<String> => "m:IndicadorIncumplRetiro",
    indicador_incumpl_psad: Option<String> => "m:IndicadorIncumplPSAD",
    indicador_incumpl_digi: Option<String> => "m:IndicadorIncumplDigi",
    codigo_seguridad: Option<String> => "m:CodigoSeguridad",
    motivo_reserva: Option<String> => "m:MotivoReserva",
    indicador_ratificacion: Option<String> => "m:IndicadorRatificacion",
} []);

record!(ArrayOfErrorEjecucion "ArrayOfErrorEjecucion" [] {
    error_ejecucion: Vec<crate::Nillable<ErrorEjecucion>> => "m:ErrorEjecucion",
} []);

record!(ErrorEjecucion "ErrorEjecucion" [] {
    codigo: Option<String> => "m:Codigo",
    descripcion: Option<String> => "m:Descripcion",
} []);

record!(ConsultarDocNoDigitalizada "ConsultarDocNoDigitalizada" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    input_doc_adic_no_digit: Option<InputDocAdicNoDigit> => "m:inputDocAdicNoDigit",
} []);

record!(InputDocAdicNoDigit "InputDocAdicNoDigit" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    fecha_desde: String => "m:FechaDesde",
    fecha_hasta: String => "m:FechaHasta",
} []);

record!(ConsultarDocNoDigitalizadaResponse "ConsultarDocNoDigitalizadaResponse" [] {
    consultar_doc_no_digitalizada_result: Option<ResultadoEjecucionOfListOfDocAdicNoDigit> => "m:ConsultarDocNoDigitalizadaResult",
} []);

record!(ResultadoEjecucionOfListOfDocAdicNoDigit "ResultadoEjecucionOfListOfDocAdicNoDigit" [] {
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    resultado: Option<ArrayOfDocAdicNoDigit> => "m:Resultado",
    errores: Option<ArrayOfErrorEjecucion> => "m:Errores",
} []);

record!(ArrayOfDocAdicNoDigit "ArrayOfDocAdicNoDigit" [] {
    doc_adic_no_digit: Vec<crate::Nillable<DocAdicNoDigit>> => "m:DocAdicNoDigit",
} []);

record!(DocAdicNoDigit "DocAdicNoDigit" [] {
    id_legajo: Option<String> => "m:IdLegajo",
    estado: Option<String> => "m:Estado",
    nro_ticket: crate::FixedDecimal => "m:NroTicket",
    fecha_estado: String => "m:FechaEstado",
    indicador_psad: Option<String> => "m:IndicadorPSAD",
    cuit_depositario: Option<String> => "m:CuitDepositario",
} []);

record!(ConsultarLegajosPorInhabilitar "ConsultarLegajosPorInhabilitar" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    input_legajox_inhabilitar: Option<InputLegajoxInhabilitar> => "m:inputLegajoxInhabilitar",
} []);

record!(InputLegajoxInhabilitar "InputLegajoxInhabilitar" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
} []);

record!(ConsultarLegajosPorInhabilitarResponse "ConsultarLegajosPorInhabilitarResponse" [] {
    consultar_legajos_por_inhabilitar_result: Option<ResultadoEjecucionOfListOfLegajoxInhabilitar> => "m:ConsultarLegajosPorInhabilitarResult",
} []);

record!(ResultadoEjecucionOfListOfLegajoxInhabilitar "ResultadoEjecucionOfListOfLegajoxInhabilitar" [] {
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    resultado: Option<ArrayOfLegajoxInhabilitar> => "m:Resultado",
    errores: Option<ArrayOfErrorEjecucion> => "m:Errores",
} []);

record!(ArrayOfLegajoxInhabilitar "ArrayOfLegajoxInhabilitar" [] {
    legajox_inhabilitar: Vec<crate::Nillable<LegajoxInhabilitar>> => "m:LegajoxInhabilitar",
} []);

record!(LegajoxInhabilitar "LegajoxInhabilitar" [] {
    id_legajo: Option<String> => "m:IdLegajo",
    codigo: Option<String> => "m:Codigo",
    nro_ticket: crate::FixedDecimal => "m:NroTicket",
    estado: Option<String> => "m:Estado",
    fecha_retiro: crate::Nillable<String> => "m:FechaRetiro",
    fecha_psad: crate::Nillable<String> => "m:FechaPSAD",
    fecha_digitalizacion: crate::Nillable<String> => "m:FechaDigitalizacion",
    fecha_estado: String => "m:FechaEstado",
    indicador_envio_parcial: Option<String> => "m:IndicadorEnvioParcial",
    indicador_ratificacion: Option<String> => "m:IndicadorRatificacion",
} []);

record!(ConsultarEstadoDelLegajo "ConsultarEstadoDelLegajo" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    input_estado_legajo: Option<InputEstadoLegajo> => "m:inputEstadoLegajo",
} []);

record!(InputEstadoLegajo "InputEstadoLegajo" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    fecha_desde: String => "m:FechaDesde",
    fecha_hasta: String => "m:FechaHasta",
    estado_legajo: Option<String> => "m:EstadoLegajo",
    aduana: Option<String> => "m:Aduana",
    indicador_ratificacion: Option<String> => "m:IndicadorRatificacion",
} []);

record!(ConsultarEstadoDelLegajoResponse "ConsultarEstadoDelLegajoResponse" [] {
    consultar_estado_del_legajo_result: Option<ResultadoEjecucionOfListOfEstadoLegajo> => "m:ConsultarEstadoDelLegajoResult",
} []);

record!(ResultadoEjecucionOfListOfEstadoLegajo "ResultadoEjecucionOfListOfEstadoLegajo" [] {
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    resultado: Option<ArrayOfEstadoLegajo> => "m:Resultado",
    errores: Option<ArrayOfErrorEjecucion> => "m:Errores",
} []);

record!(ArrayOfEstadoLegajo "ArrayOfEstadoLegajo" [] {
    estado_legajo: Vec<crate::Nillable<EstadoLegajo>> => "m:EstadoLegajo",
} []);

record!(EstadoLegajo "EstadoLegajo" [] {
    id_legajo: Option<String> => "m:IdLegajo",
    cod_aduana_operacion: Option<String> => "m:CodAduanaOperacion",
    desc_aduana_operacion: Option<String> => "m:DescAduanaOperacion",
    desc_motivo: Option<String> => "m:DescMotivo",
    codigo_estado: Option<String> => "m:CodigoEstado",
    fecha_estado: String => "m:FechaEstado",
    observaciones: Option<String> => "m:Observaciones",
    cuit_declarante: Option<String> => "m:CuitDeclarante",
    dependencia_desaduanamiento: Option<String> => "m:DependenciaDesaduanamiento",
    cod_aduana_desaduanamiento: Option<String> => "m:CodAduanaDesaduanamiento",
    indicador_ratificacion: Option<String> => "m:IndicadorRatificacion",
} []);

record!(ConsultarLegajoRatificacion "ConsultarLegajoRatificacion" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    input_legajo_ratificacion: Option<InputLegajoRatificacion> => "m:inputLegajoRatificacion",
} []);

record!(InputLegajoRatificacion "InputLegajoRatificacion" [] {
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    fecha_desde: String => "m:FechaDesde",
    fecha_hasta: String => "m:FechaHasta",
    indicador_ratificacion: Option<String> => "m:IndicadorRatificacion",
} []);

record!(ConsultarLegajoRatificacionResponse "ConsultarLegajoRatificacionResponse" [] {
    consultar_legajo_ratificacion_result: Option<ResultadoEjecucionOfListOfLegajoRatificacion> => "m:ConsultarLegajoRatificacionResult",
} []);

record!(ResultadoEjecucionOfListOfLegajoRatificacion "ResultadoEjecucionOfListOfLegajoRatificacion" [] {
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    resultado: Option<ArrayOfLegajoRatificacion> => "m:Resultado",
    errores: Option<ArrayOfErrorEjecucion> => "m:Errores",
} []);

record!(ArrayOfLegajoRatificacion "ArrayOfLegajoRatificacion" [] {
    legajo_ratificacion: Vec<crate::Nillable<LegajoRatificacion>> => "m:LegajoRatificacion",
} []);

record!(LegajoRatificacion "LegajoRatificacion" [] {
    id_legajo: Option<String> => "m:IdLegajo",
    nro_ticket: crate::FixedDecimal => "m:NroTicket",
    fecha_estado: String => "m:FechaEstado",
    estado: Option<String> => "m:Estado",
    cuit_declarante: Option<String> => "m:CuitDeclarante",
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    cuit_depositario: Option<String> => "m:CuitDepositario",
    indicador_ratificacion: Option<String> => "m:IndicadorRatificacion",
} []);

record!(ConsultarDocPendienteRpta "ConsultarDocPendienteRpta" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    input_doc_pendiente_rpta: Option<InputDocPendienteRpta> => "m:inputDocPendienteRpta",
} []);

record!(InputDocPendienteRpta "InputDocPendienteRpta" [] {
    cuit_despachante: Option<String> => "m:CuitDespachante",
    fecha_desde: crate::Nillable<String> => "m:FechaDesde",
    fecha_hasta: crate::Nillable<String> => "m:FechaHasta",
    id_legajo: Option<String> => "m:IdLegajo",
} []);

record!(ConsultarDocPendienteRptaResponse "ConsultarDocPendienteRptaResponse" [] {
    consultar_doc_pendiente_rpta_result: Option<ResultadoEjecucionOfListOfDocPendienteRpta> => "m:ConsultarDocPendienteRptaResult",
} []);

record!(ResultadoEjecucionOfListOfDocPendienteRpta "ResultadoEjecucionOfListOfDocPendienteRpta" [] {
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    resultado: Option<ArrayOfDocPendienteRpta> => "m:Resultado",
    errores: Option<ArrayOfErrorEjecucion> => "m:Errores",
} []);

record!(ArrayOfDocPendienteRpta "ArrayOfDocPendienteRpta" [] {
    doc_pendiente_rpta: Vec<crate::Nillable<DocPendienteRpta>> => "m:DocPendienteRpta",
} []);

record!(DocPendienteRpta "DocPendienteRpta" [] {
    id_legajo: Option<String> => "m:IdLegajo",
    codigo: Option<String> => "m:Codigo",
    nro_ticket: crate::FixedDecimal => "m:NroTicket",
    fecha: String => "m:Fecha",
    pedido: Option<String> => "m:Pedido",
    observaciones: Option<String> => "m:Observaciones",
} []);

record!(ConsultarDevPendRpta "ConsultarDevPendRpta" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    input_devolucion_pendiente_rpta: Option<InputDevolucionPendienteRpta> => "m:inputDevolucionPendienteRpta",
} []);

record!(InputDevolucionPendienteRpta "InputDevolucionPendienteRpta" [] {
    cuit_despachante: Option<String> => "m:CuitDespachante",
    fecha_desde: crate::Nillable<String> => "m:FechaDesde",
    fecha_hasta: crate::Nillable<String> => "m:FechaHasta",
    id_legajo: Option<String> => "m:IdLegajo",
} []);

record!(ConsultarDevPendRptaResponse "ConsultarDevPendRptaResponse" [] {
    consultar_dev_pend_rpta_result: Option<ResultadoEjecucionOfListOfDevolucionPendienteRpta> => "m:ConsultarDevPendRptaResult",
} []);

record!(ResultadoEjecucionOfListOfDevolucionPendienteRpta "ResultadoEjecucionOfListOfDevolucionPendienteRpta" [] {
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    resultado: Option<ArrayOfDevolucionPendienteRpta> => "m:Resultado",
    errores: Option<ArrayOfErrorEjecucion> => "m:Errores",
} []);

record!(ArrayOfDevolucionPendienteRpta "ArrayOfDevolucionPendienteRpta" [] {
    devolucion_pendiente_rpta: Vec<crate::Nillable<DevolucionPendienteRpta>> => "m:DevolucionPendienteRpta",
} []);

record!(DevolucionPendienteRpta "DevolucionPendienteRpta" [] {
    id_legajo: Option<String> => "m:IdLegajo",
    codigo: Option<String> => "m:Codigo",
    nro_ticket: crate::FixedDecimal => "m:NroTicket",
    fecha: String => "m:Fecha",
    pedido: Option<String> => "m:Pedido",
    observaciones: Option<String> => "m:Observaciones",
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

operation!(ConsultarHistorialDelLegajo => ConsultarHistorialDelLegajoResponse, "ConsultarHistorialDelLegajo", "m:ConsultarHistorialDelLegajo", "ConsultarHistorialDelLegajoResponse", "Ar.Gob.Afip.Dga.MOA.Ws.Wconsdepositariofiel/ConsultarHistorialDelLegajo", true, false);
operation!(ConsultarDocNoDigitalizada => ConsultarDocNoDigitalizadaResponse, "ConsultarDocNoDigitalizada", "m:ConsultarDocNoDigitalizada", "ConsultarDocNoDigitalizadaResponse", "Ar.Gob.Afip.Dga.MOA.Ws.Wconsdepositariofiel/ConsultarDocNoDigitalizada", true, false);
operation!(ConsultarLegajosPorInhabilitar => ConsultarLegajosPorInhabilitarResponse, "ConsultarLegajosPorInhabilitar", "m:ConsultarLegajosPorInhabilitar", "ConsultarLegajosPorInhabilitarResponse", "Ar.Gob.Afip.Dga.MOA.Ws.Wconsdepositariofiel/ConsultarLegajosPorInhabilitar", true, false);
operation!(ConsultarEstadoDelLegajo => ConsultarEstadoDelLegajoResponse, "ConsultarEstadoDelLegajo", "m:ConsultarEstadoDelLegajo", "ConsultarEstadoDelLegajoResponse", "Ar.Gob.Afip.Dga.MOA.Ws.Wconsdepositariofiel/ConsultarEstadoDelLegajo", true, false);
operation!(ConsultarLegajoRatificacion => ConsultarLegajoRatificacionResponse, "ConsultarLegajoRatificacion", "m:ConsultarLegajoRatificacion", "ConsultarLegajoRatificacionResponse", "Ar.Gob.Afip.Dga.MOA.Ws.Wconsdepositariofiel/ConsultarLegajoRatificacion", true, false);
operation!(ConsultarDocPendienteRpta => ConsultarDocPendienteRptaResponse, "ConsultarDocPendienteRpta", "m:ConsultarDocPendienteRpta", "ConsultarDocPendienteRptaResponse", "Ar.Gob.Afip.Dga.MOA.Ws.Wconsdepositariofiel/ConsultarDocPendienteRpta", true, false);
operation!(ConsultarDevPendRpta => ConsultarDevPendRptaResponse, "ConsultarDevPendRpta", "m:ConsultarDevPendRpta", "ConsultarDevPendRptaResponse", "Ar.Gob.Afip.Dga.MOA.Ws.Wconsdepositariofiel/ConsultarDevPendRpta", true, false);
operation!(DummyTestConnection => DummyTestConnectionResponse, "DummyTestConnection", "m:DummyTestConnection", "DummyTestConnectionResponse", "Ar.Gob.Afip.Dga.MOA.Ws.Wconsdepositariofiel/DummyTestConnection", true, false);
operation!(Dummy => DummyResponse, "Dummy", "m:Dummy", "DummyResponse", "Ar.Gob.Afip.Dga.MOA.Ws.Wconsdepositariofiel/Dummy", false, false);
