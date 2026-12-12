//! Typed wconscomunicacionembarque requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wconscomunicacionembarque",
    namespace: "Ar.Gob.Afip.Dga.wconscomunicacionembarque",
    sandbox: "https://wsaduhomoext.afip.gob.ar/DIAV2/wconscomunicacionembarque/wconscomunicacionembarque.asmx",
    production: "https://webservicesadu.arca.gob.ar/DIAV2/wconscomunicacionembarque/wconscomunicacionembarque.asmx",
    ticket: "",
    extra_namespaces: "",
    soap12: false,
};

record!(ObtenerConsultaEstadosCoem "ObtenerConsultaEstadosCOEM" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    identificador_cabecera: Option<String> => "m:identificadorCabecera",
} []);

record!(WsAutenticacionEmpresa "WSAutenticacionEmpresa" ["m:Token" => "token", "m:Sign" => "sign", "m:CuitEmpresaConectada" => "cuit"] {
    tipo_agente: Option<String> => "m:TipoAgente",
    rol: Option<String> => "m:Rol",
} []);

record!(ObtenerConsultaEstadosCoemResponse "ObtenerConsultaEstadosCOEMResponse" [] {
    obtener_consulta_estados_coem_result: Option<ResultadoEjecucionOfResultadoEstadoProceso> => "m:ObtenerConsultaEstadosCOEMResult",
} []);

record!(ResultadoEjecucionOfResultadoEstadoProceso "ResultadoEjecucionOfResultadoEstadoProceso" [] {
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    resultado: Option<ResultadoEstadoProceso> => "m:Resultado",
    errores: Option<ArrayOfErrorEjecucion> => "m:Errores",
} []);

record!(ResultadoEstadoProceso "ResultadoEstadoProceso" [] {
    listado: Option<ArrayOfConsultaEstadoCoem> => "m:Listado",
    informacion_adicional: Option<String> => "m:InformacionAdicional",
} []);

record!(ArrayOfConsultaEstadoCoem "ArrayOfConsultaEstadoCOEM" [] {
    consulta_estado_coem: Vec<crate::Nillable<ConsultaEstadoCoem>> => "m:ConsultaEstadoCOEM",
} []);

record!(ConsultaEstadoCoem "ConsultaEstadoCOEM" [] {
    identificador_coem: Option<String> => "m:IdentificadorCOEM",
    cuit_alta: Option<String> => "m:CuitAlta",
    motivo: Option<String> => "m:Motivo",
    fecha_estado: crate::Nillable<String> => "m:FechaEstado",
    estado: Option<String> => "m:Estado",
    code: Option<String> => "m:CODE",
} []);

record!(ArrayOfErrorEjecucion "ArrayOfErrorEjecucion" [] {
    error_ejecucion: Vec<crate::Nillable<ErrorEjecucion>> => "m:ErrorEjecucion",
} []);

record!(ErrorEjecucion "ErrorEjecucion" [] {
    codigo: Option<String> => "m:Codigo",
    descripcion: Option<String> => "m:Descripcion",
} []);

record!(ObtenerConsultaNoAbordo "ObtenerConsultaNoAbordo" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    identificador_cabecera: Option<String> => "m:identificadorCabecera",
} []);

record!(ObtenerConsultaNoAbordoResponse "ObtenerConsultaNoAbordoResponse" [] {
    obtener_consulta_no_abordo_result: Option<ResultadoEjecucionOfResultadoNoAbordoProceso> => "m:ObtenerConsultaNoAbordoResult",
} []);

record!(ResultadoEjecucionOfResultadoNoAbordoProceso "ResultadoEjecucionOfResultadoNoAbordoProceso" [] {
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    resultado: Option<ResultadoNoAbordoProceso> => "m:Resultado",
    errores: Option<ArrayOfErrorEjecucion> => "m:Errores",
} []);

record!(ResultadoNoAbordoProceso "ResultadoNoAbordoProceso" [] {
    listado: Option<ArrayOfConsultaNoAbordo> => "m:Listado",
    informacion_adicional: Option<String> => "m:InformacionAdicional",
} []);

record!(ArrayOfConsultaNoAbordo "ArrayOfConsultaNoAbordo" [] {
    consulta_no_abordo: Vec<crate::Nillable<ConsultaNoAbordo>> => "m:ConsultaNoAbordo",
} []);

record!(ConsultaNoAbordo "ConsultaNoAbordo" [] {
    identificador_cace: Option<String> => "m:IdentificadorCACE",
    identificador_coem: Option<String> => "m:IdentificadorCOEM",
    tipo: Option<String> => "m:Tipo",
    contenedor: Option<String> => "m:Contenedor",
    destinacion: Option<String> => "m:Destinacion",
    cuit: Option<String> => "m:Cuit",
    fecha_no_abordo: crate::Nillable<String> => "m:FechaNoAbordo",
    tipo_no_abordo: Option<String> => "m:TipoNoAbordo",
    motivo_no_abordo: Option<String> => "m:MotivoNoAbordo",
    descripcion_motivo: Option<String> => "m:DescripcionMotivo",
} []);

record!(ObtenerConsultaSolicitudes "ObtenerConsultaSolicitudes" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    identificador_cabecera: Option<String> => "m:identificadorCabecera",
} []);

record!(ObtenerConsultaSolicitudesResponse "ObtenerConsultaSolicitudesResponse" [] {
    obtener_consulta_solicitudes_result: Option<ResultadoEjecucionOfResultadoSolicitudProceso> => "m:ObtenerConsultaSolicitudesResult",
} []);

record!(ResultadoEjecucionOfResultadoSolicitudProceso "ResultadoEjecucionOfResultadoSolicitudProceso" [] {
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    resultado: Option<ResultadoSolicitudProceso> => "m:Resultado",
    errores: Option<ArrayOfErrorEjecucion> => "m:Errores",
} []);

record!(ResultadoSolicitudProceso "ResultadoSolicitudProceso" [] {
    listado: Option<ArrayOfConsultaSolicitudes> => "m:Listado",
    informacion_adicional: Option<String> => "m:InformacionAdicional",
} []);

record!(ArrayOfConsultaSolicitudes "ArrayOfConsultaSolicitudes" [] {
    consulta_solicitudes: Vec<crate::Nillable<ConsultaSolicitudes>> => "m:ConsultaSolicitudes",
} []);

record!(ConsultaSolicitudes "ConsultaSolicitudes" [] {
    identificador_cace: Option<String> => "m:IdentificadorCACE",
    numero_solicitud: Option<String> => "m:NumeroSolicitud",
    identificador_coem: Option<String> => "m:IdentificadorCOEM",
    estado: Option<String> => "m:Estado",
    fecha_estado: crate::Nillable<String> => "m:FechaEstado",
    tipo_solicitud: Option<String> => "m:TipoSolicitud",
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

record!(DummyTestConnectionOrg "DummyTestConnectionOrg" [] {
    ws_autenticacion: WsAutenticacionOrganismo => "m:wsAutenticacion",
    dummy_test_connection_input: Option<DummyTestConnectionInput> => "m:dummyTestConnectionInput",
} []);

record!(WsAutenticacionOrganismo "WSAutenticacionOrganismo" ["m:Token" => "token", "m:Sign" => "sign"] {
    cuit_organismo: i64 => "m:CuitOrganismo",
    cuit_usuario_conectado: i64 => "m:CuitUsuarioConectado" + "m:CuitEmpresaConectada",
    tipo_agente: Option<String> => "m:TipoAgente",
    rol: Option<String> => "m:Rol",
} []);

record!(DummyTestConnectionOrgResponse "DummyTestConnectionOrgResponse" [] {
    dummy_test_connection_org_result: Option<ResultadoEjecucionOfDummyTestConnectionOutput> => "m:DummyTestConnectionOrgResult",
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

operation!(ObtenerConsultaEstadosCoem => ObtenerConsultaEstadosCoemResponse, "ObtenerConsultaEstadosCOEM", "m:ObtenerConsultaEstadosCOEM", "ObtenerConsultaEstadosCOEMResponse", "Ar.Gob.Afip.Dga.wconscomunicacionembarque/ObtenerConsultaEstadosCOEM", true, false);
operation!(ObtenerConsultaNoAbordo => ObtenerConsultaNoAbordoResponse, "ObtenerConsultaNoAbordo", "m:ObtenerConsultaNoAbordo", "ObtenerConsultaNoAbordoResponse", "Ar.Gob.Afip.Dga.wconscomunicacionembarque/ObtenerConsultaNoAbordo", true, false);
operation!(ObtenerConsultaSolicitudes => ObtenerConsultaSolicitudesResponse, "ObtenerConsultaSolicitudes", "m:ObtenerConsultaSolicitudes", "ObtenerConsultaSolicitudesResponse", "Ar.Gob.Afip.Dga.wconscomunicacionembarque/ObtenerConsultaSolicitudes", true, false);
operation!(DummyTestConnection => DummyTestConnectionResponse, "DummyTestConnection", "m:DummyTestConnection", "DummyTestConnectionResponse", "Ar.Gob.Afip.Dga.wconscomunicacionembarque/DummyTestConnection", true, false);
operation!(DummyTestConnectionOrg => DummyTestConnectionOrgResponse, "DummyTestConnectionOrg", "m:DummyTestConnectionOrg", "DummyTestConnectionOrgResponse", "Ar.Gob.Afip.Dga.wconscomunicacionembarque/DummyTestConnectionOrg", true, false);
operation!(Dummy => DummyResponse, "Dummy", "m:Dummy", "DummyResponse", "Ar.Gob.Afip.Dga.wconscomunicacionembarque/Dummy", false, false);
