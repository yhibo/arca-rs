//! Typed wgescouparticulares requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wgescouparticulares",
    namespace: "Ar.Gob.Afip.Dga.wgescouparticulares",
    sandbox: "https://wsaduhomoext.afip.gob.ar/diav2/wgescouparticulares/wgescouparticulares.asmx",
    production: "",
    ticket: "",
    extra_namespaces: "",
    soap12: false,
};

record!(ConfirmarEnvio "ConfirmarEnvio" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_confirmar_envio: Option<ConfirmarEnvioParam> => "m:argConfirmarEnvio",
} []);

record!(WsAutenticacionEmpresa "WSAutenticacionEmpresa" ["m:Token" => "token", "m:Sign" => "sign", "m:CuitEmpresaConectada" => "cuit"] {
    tipo_agente: Option<String> => "m:TipoAgente",
    rol: Option<String> => "m:Rol",
} []);

record!(ConfirmarEnvioParam "ConfirmarEnvioParam" [] {
    tipo_documento_consignatario: Option<String> => "m:TipoDocumentoConsignatario",
    numero_documento_consignatario: Option<String> => "m:NumeroDocumentoConsignatario",
    numero_track: Option<String> => "m:NumeroTrack",
    numero_particular: Option<String> => "m:NumeroParticular",
    fecha_entrega: String => "m:FechaEntrega",
} []);

record!(ConfirmarEnvioResponse "ConfirmarEnvioResponse" [] {
    confirmar_envio_result: Option<ConfirmarEnvioRta> => "m:ConfirmarEnvioResult",
} []);

record!(ConfirmarEnvioRta "ConfirmarEnvioRta" [] {
    lista_errores: Option<ArrayOfDgaMensajeSistemaReducido> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
} []);

record!(ArrayOfDgaMensajeSistemaReducido "ArrayOfDgaMensajeSistemaReducido" [] {
    detalle_error: Vec<crate::Nillable<DgaMensajeSistemaReducido>> => "m:DetalleError",
} []);

record!(DgaMensajeSistemaReducido "DgaMensajeSistemaReducido" [] {
    codigo: crate::Nillable<i32> => "m:Codigo",
    descripcion: Option<String> => "m:Descripcion",
    descripcion_adicional: Option<String> => "m:DescripcionAdicional",
} []);

record!(ConsultarEnvioNoConfirmado "ConsultarEnvioNoConfirmado" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_consultar_envio_no_confirmado: Option<ConsultarEnvioNoConfirmadoParam> => "m:argConsultarEnvioNoConfirmado",
} []);

record!(ConsultarEnvioNoConfirmadoParam "ConsultarEnvioNoConfirmadoParam" [] {
    tipo_documento_consignatario: Option<String> => "m:TipoDocumentoConsignatario",
    numero_documento_consignatario: Option<String> => "m:NumeroDocumentoConsignatario",
    numero_track: Option<String> => "m:NumeroTrack",
    numero_particular: Option<String> => "m:NumeroParticular",
} []);

record!(ConsultarEnvioNoConfirmadoResponse "ConsultarEnvioNoConfirmadoResponse" [] {
    consultar_envio_no_confirmado_result: Option<ConsultarEnvioNoConfirmadoRta> => "m:ConsultarEnvioNoConfirmadoResult",
} []);

record!(ConsultarEnvioNoConfirmadoRta "ConsultarEnvioNoConfirmadoRta" [] {
    lista_errores: Option<ArrayOfDgaMensajeSistemaReducido> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    envio_confirmado: Option<String> => "m:EnvioConfirmado",
} []);

record!(ConsultarDomicilioFiscalyCupo "ConsultarDomicilioFiscalyCupo" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_consultar_domicilio_fiscaly_cupo: Option<ConsultarDomicilioFiscalyCupoParam> => "m:argConsultarDomicilioFiscalyCupo",
} []);

record!(ConsultarDomicilioFiscalyCupoParam "ConsultarDomicilioFiscalyCupoParam" [] {
    tipo_documento_consignatario: Option<String> => "m:TipoDocumentoConsignatario",
    numero_documento_consignatario: Option<String> => "m:NumeroDocumentoConsignatario",
} []);

record!(ConsultarDomicilioFiscalyCupoResponse "ConsultarDomicilioFiscalyCupoResponse" [] {
    consultar_domicilio_fiscaly_cupo_result: Option<ConsultarDomicilioFiscalyCupoRta> => "m:ConsultarDomicilioFiscalyCupoResult",
} []);

record!(ConsultarDomicilioFiscalyCupoRta "ConsultarDomicilioFiscalyCupoRta" [] {
    lista_errores: Option<ArrayOfDgaMensajeSistemaReducido> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    posee_domicilio_fiscal_electronico: Option<String> => "m:PoseeDomicilioFiscalElectronico",
    cantidad_cupos_disponibles: Option<crate::Nillable<i32>> => "m:CantidadCuposDisponibles",
    fecha_fallecimiento: Option<crate::Nillable<String>> => "m:FechaFallecimiento",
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

operation!(ConfirmarEnvio => ConfirmarEnvioResponse, "ConfirmarEnvio", "m:ConfirmarEnvio", "ConfirmarEnvioResponse", "Ar.Gob.Afip.Dga.wgescouparticulares/ConfirmarEnvio", true, true);
operation!(ConsultarEnvioNoConfirmado => ConsultarEnvioNoConfirmadoResponse, "ConsultarEnvioNoConfirmado", "m:ConsultarEnvioNoConfirmado", "ConsultarEnvioNoConfirmadoResponse", "Ar.Gob.Afip.Dga.wgescouparticulares/ConsultarEnvioNoConfirmado", true, false);
operation!(ConsultarDomicilioFiscalyCupo => ConsultarDomicilioFiscalyCupoResponse, "ConsultarDomicilioFiscalyCupo", "m:ConsultarDomicilioFiscalyCupo", "ConsultarDomicilioFiscalyCupoResponse", "Ar.Gob.Afip.Dga.wgescouparticulares/ConsultarDomicilioFiscalyCupo", true, false);
operation!(Dummy => DummyResponse, "Dummy", "m:Dummy", "DummyResponse", "Ar.Gob.Afip.Dga.wgescouparticulares/Dummy", false, false);
