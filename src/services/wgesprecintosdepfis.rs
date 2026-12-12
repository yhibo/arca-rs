//! Typed wgesprecintosdepfis requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wgesprecintosdepfis",
    namespace: "ar.gov.afip.dia.serviciosweb.wgesprecintosdepfis",
    sandbox: "https://testdia.afip.gov.ar/Dia/Ws/wgesprecintosdepfis/wgesprecintosdepfis.asmx",
    production: "https://servicios3.arca.gob.ar/Dia/Ws/wgesprecintosdepfis/wgesprecintosdepfis.asmx",
    ticket: "wgesprecintosdepfis",
    extra_namespaces: "",
    soap12: false,
};

record!(ConsultarPrecintosPendientes "ConsultarPrecintosPendientes" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
} []);

record!(Autenticacion "Autenticacion" ["m:Token" => "token", "m:Sign" => "sign", "m:Cuit" => "cuit"] {
    tipo_agente: Option<String> => "m:TipoAgente",
    rol: Option<String> => "m:Rol",
} []);

record!(ConsultarPrecintosPendientesResponse "ConsultarPrecintosPendientesResponse" [] {
    consultar_precintos_pendientes_result: Option<RtaPrecintosPendientes> => "m:ConsultarPrecintosPendientesResult",
} []);

record!(RtaPrecintosPendientes "RtaPrecintosPendientes" [] {
    precintos_pendientes: Option<ArrayOfPrecintoPendiente> => "m:PrecintosPendientes",
    recibo: Option<Recibo> => "m:Recibo",
} []);

record!(ArrayOfPrecintoPendiente "ArrayOfPrecintoPendiente" [] {
    precinto_pendiente: Vec<crate::Nillable<PrecintoPendiente>> => "m:PrecintoPendiente",
} []);

record!(PrecintoPendiente "PrecintoPendiente" [] {
    id_precinto: Option<String> => "m:IdPrecinto",
    estado: Option<String> => "m:Estado",
    fecha_estado: String => "m:FechaEstado",
} []);

record!(Recibo "Recibo" [] {
    cod_err: i32 => "m:CodErr",
    des_error: Option<String> => "m:DesError",
    desc_adic_err: Option<String> => "m:DescAdicErr",
} []);

record!(IniciarMonitoreo "IniciarMonitoreo" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_iniciar_monitoreo: Option<InIniciarMonitoreo> => "m:argIniciarMonitoreo",
} []);

record!(InIniciarMonitoreo "InIniciarMonitoreo" [] {
    id_precinto: Option<ArrayOfString> => "m:IdPrecinto",
} []);

record!(ArrayOfString "ArrayOfString" [] {
    string: Vec<crate::Nillable<String>> => "m:string",
} []);

record!(IniciarMonitoreoResponse "IniciarMonitoreoResponse" [] {
    iniciar_monitoreo_result: Option<Recibo> => "m:IniciarMonitoreoResult",
} []);

record!(TerminarMonitoreo "TerminarMonitoreo" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_terminar_monitoreo: Option<InTerminarMonitoreo> => "m:argTerminarMonitoreo",
} []);

record!(InTerminarMonitoreo "InTerminarMonitoreo" [] {
    id_precinto: Option<ArrayOfString> => "m:IdPrecinto",
} []);

record!(TerminarMonitoreoResponse "TerminarMonitoreoResponse" [] {
    terminar_monitoreo_result: Option<Recibo> => "m:TerminarMonitoreoResult",
} []);

record!(InformarEstadoPrecintos "InformarEstadoPrecintos" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_informar_estado_precintos: Option<InInformarEstadoPrecintos> => "m:argInformarEstadoPrecintos",
} []);

record!(InInformarEstadoPrecintos "InInformarEstadoPrecintos" [] {
    evento_precintos: Option<ArrayOfEventoPrecinto> => "m:EventoPrecintos",
} []);

record!(ArrayOfEventoPrecinto "ArrayOfEventoPrecinto" [] {
    evento_precinto: Vec<crate::Nillable<EventoPrecinto>> => "m:EventoPrecinto",
} []);

record!(EventoPrecinto "EventoPrecinto" [] {
    id_precinto: Option<String> => "m:IdPrecinto",
    cod_alarma: Option<String> => "m:CodAlarma",
    fecha_evento: String => "m:FechaEvento",
} []);

record!(InformarEstadoPrecintosResponse "InformarEstadoPrecintosResponse" [] {
    informar_estado_precintos_result: Option<Recibo> => "m:InformarEstadoPrecintosResult",
} []);

record!(ConsultarPrecintos "ConsultarPrecintos" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_consulta_precintos: Option<InConsultaPrecintos> => "m:argConsultaPrecintos",
} []);

record!(InConsultaPrecintos "InConsultaPrecintos" [] {
    id_precinto: Option<String> => "m:IdPrecinto",
    estado: Option<String> => "m:Estado",
} []);

record!(ConsultarPrecintosResponse "ConsultarPrecintosResponse" [] {
    consultar_precintos_result: Option<RtaConsultaPrecintos> => "m:ConsultarPrecintosResult",
} []);

record!(RtaConsultaPrecintos "RtaConsultaPrecintos" [] {
    precintos: Option<ArrayOfPrecinto> => "m:Precintos",
    recibo: Option<Recibo> => "m:Recibo",
} []);

record!(ArrayOfPrecinto "ArrayOfPrecinto" [] {
    precinto: Vec<crate::Nillable<Precinto>> => "m:Precinto",
} []);

record!(Precinto "Precinto" [] {
    id_precinto: Option<String> => "m:IdPrecinto",
    estado: Option<String> => "m:Estado",
    cod_alarma: Option<String> => "m:CodAlarma",
    f_ult_estado: String => "m:FUltEstado",
    f_ult_evento: String => "m:FUltEvento",
} []);

record!(NovedadPrecinto "NovedadPrecinto" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_precinto: Option<InPrecinto> => "m:argPrecinto",
} []);

record!(InPrecinto "InPrecinto" [] {
    id_precinto: Option<String> => "m:IdPrecinto",
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
} []);

record!(NovedadPrecintoResponse "NovedadPrecintoResponse" [] {
    novedad_precinto_result: Option<Recibo> => "m:NovedadPrecintoResult",
} []);

record!(ConsultaCemaPadron "ConsultaCemaPadron" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_consulta: Option<InConsultaCemaPadron> => "m:argConsulta",
} []);

record!(InConsultaCemaPadron "InConsultaCemaPadron" [] {
    id_precinto: Option<String> => "m:IdPrecinto",
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    estado_precinto: Option<String> => "m:EstadoPrecinto",
    estado_acep_depo: Option<String> => "m:EstadoAcepDepo",
} []);

record!(ConsultaCemaPadronResponse "ConsultaCemaPadronResponse" [] {
    consulta_cema_padron_result: Option<RtaConsultaCemaPadron> => "m:ConsultaCemaPadronResult",
} []);

record!(RtaConsultaCemaPadron "RtaConsultaCemaPadron" [] {
    recibo: Option<Recibo> => "m:Recibo",
    dispositivos: Option<ArrayOfRtaDispositivo> => "m:Dispositivos",
} []);

record!(ArrayOfRtaDispositivo "ArrayOfRtaDispositivo" [] {
    dispositivo: Vec<crate::Nillable<RtaDispositivo>> => "m:Dispositivo",
} []);

record!(RtaDispositivo "RtaDispositivo" [] {
    id_precinto: Option<String> => "m:IdPrecinto",
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    estado_precinto: Option<String> => "m:EstadoPrecinto",
    fecha_estado: String => "m:FechaEstado",
    estado_acep_depo: Option<String> => "m:EstadoAcepDepo",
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

operation!(ConsultarPrecintosPendientes => ConsultarPrecintosPendientesResponse, "ConsultarPrecintosPendientes", "m:ConsultarPrecintosPendientes", "ConsultarPrecintosPendientesResponse", "ar.gov.afip.dia.serviciosweb.wgesprecintosdepfis/ConsultarPrecintosPendientes", true, false);
operation!(IniciarMonitoreo => IniciarMonitoreoResponse, "IniciarMonitoreo", "m:IniciarMonitoreo", "IniciarMonitoreoResponse", "ar.gov.afip.dia.serviciosweb.wgesprecintosdepfis/IniciarMonitoreo", true, true);
operation!(TerminarMonitoreo => TerminarMonitoreoResponse, "TerminarMonitoreo", "m:TerminarMonitoreo", "TerminarMonitoreoResponse", "ar.gov.afip.dia.serviciosweb.wgesprecintosdepfis/TerminarMonitoreo", true, true);
operation!(InformarEstadoPrecintos => InformarEstadoPrecintosResponse, "InformarEstadoPrecintos", "m:InformarEstadoPrecintos", "InformarEstadoPrecintosResponse", "ar.gov.afip.dia.serviciosweb.wgesprecintosdepfis/InformarEstadoPrecintos", true, true);
operation!(ConsultarPrecintos => ConsultarPrecintosResponse, "ConsultarPrecintos", "m:ConsultarPrecintos", "ConsultarPrecintosResponse", "ar.gov.afip.dia.serviciosweb.wgesprecintosdepfis/ConsultarPrecintos", true, false);
operation!(NovedadPrecinto => NovedadPrecintoResponse, "NovedadPrecinto", "m:NovedadPrecinto", "NovedadPrecintoResponse", "ar.gov.afip.dia.serviciosweb.wgesprecintosdepfis/NovedadPrecinto", true, true);
operation!(ConsultaCemaPadron => ConsultaCemaPadronResponse, "ConsultaCemaPadron", "m:ConsultaCemaPadron", "ConsultaCemaPadronResponse", "ar.gov.afip.dia.serviciosweb.wgesprecintosdepfis/ConsultaCemaPadron", true, false);
operation!(Dummy => DummyResponse, "Dummy", "m:Dummy", "DummyResponse", "ar.gov.afip.dia.serviciosweb.wgesprecintosdepfis/Dummy", false, false);
