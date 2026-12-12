//! Typed wssv requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wssv",
    namespace: "https://wswhomo.afip.gov.ar/wssv/service.asmx",
    sandbox: "https://wswhomo.afip.gov.ar/wssv/service.asmx",
    production: "https://wsw.arca.gob.ar/wssv/service.asmx",
    ticket: "wssv",
    extra_namespaces: "",
    soap12: false,
};

record!(Reporte "Reporte" ["m:AuthObj" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:CUIT" => "nestedcuit", "m:AuthObj" => "close"] {
    id_tras: Option<String> => "m:IdTras",
    id_des: Option<String> => "m:IdDES",
    fhdes: String => "m:FHDES",
    lat: crate::Decimal => "m:Lat",
    lng: crate::Decimal => "m:Lng",
    alarmas: Option<ArrayOfString> => "m:Alarmas",
} []);

record!(ArrayOfString "ArrayOfString" [] {
    string: Vec<crate::Nillable<String>> => "m:string",
} []);

record!(ReporteResponse "ReporteResponse" [] {
    reporte_result: Option<WsResponseError> => "m:ReporteResult",
} []);

record!(WsResponseError "WSResponseError" [] {
    r_error: Option<WsError> => "m:RError",
} []);

record!(WsError "WSError" [] {
    err_num: i16 => "m:ErrNum",
    err_msg: Option<String> => "m:ErrMsg",
} []);

record!(ListarAlarmas "ListarAlarmas" ["m:AuthObj" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:CUIT" => "nestedcuit", "m:AuthObj" => "close"] {

} []);

record!(ListarAlarmasResponse "ListarAlarmasResponse" [] {
    listar_alarmas_result: Option<WsResponseAlarmas> => "m:ListarAlarmasResult",
} []);

record!(WsResponseAlarmas "WSResponseAlarmas" [] {
    alarmas: Option<ArrayOfAlarma> => "m:Alarmas",
    r_error: Option<WsError> => "m:RError",
} []);

record!(ArrayOfAlarma "ArrayOfAlarma" [] {
    alarma: Vec<crate::Nillable<Alarma>> => "m:Alarma",
} []);

record!(Alarma "Alarma" [] {
    id: Option<String> => "m:Id",
    des: Option<String> => "m:Des",
} []);

record!(TrasladoBegin "TrasladoBegin" ["m:AuthObj" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:CUIT" => "nestedcuit", "m:AuthObj" => "close"] {
    id_tras: Option<String> => "m:IdTras",
    id_des: Option<String> => "m:IdDES",
    id_ruta: Option<String> => "m:IdRuta",
    id_cont: Option<String> => "m:IdCont",
    id_salida: Option<String> => "m:IdSalida",
} []);

record!(TrasladoBeginResponse "TrasladoBeginResponse" [] {
    traslado_begin_result: Option<WsResponseError> => "m:TrasladoBeginResult",
} []);

record!(TrasladoEnd "TrasladoEnd" ["m:AuthObj" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:CUIT" => "nestedcuit", "m:AuthObj" => "close"] {
    id_tras: Option<String> => "m:IdTras",
} []);

record!(TrasladoEndResponse "TrasladoEndResponse" [] {
    traslado_end_result: Option<WsResponseError> => "m:TrasladoEndResult",
} []);

record!(ListarTrasladosActivos "ListarTrasladosActivos" ["m:AuthObj" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:CUIT" => "nestedcuit", "m:AuthObj" => "close"] {

} []);

record!(ListarTrasladosActivosResponse "ListarTrasladosActivosResponse" [] {
    listar_traslados_activos_result: Option<WsResponseTraslados> => "m:ListarTrasladosActivosResult",
} []);

record!(WsResponseTraslados "WSResponseTraslados" [] {
    traslados: Option<ArrayOfTraslado> => "m:Traslados",
    r_error: Option<WsError> => "m:RError",
} []);

record!(ArrayOfTraslado "ArrayOfTraslado" [] {
    traslado: Vec<crate::Nillable<Traslado>> => "m:Traslado",
} []);

record!(Traslado "Traslado" [] {
    id_tras: Option<String> => "m:IdTras",
    id_des: Option<String> => "m:IdDES",
    id_ruta: Option<String> => "m:IdRuta",
} []);

record!(ListarTraslado "ListarTraslado" ["m:AuthObj" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:CUIT" => "nestedcuit", "m:AuthObj" => "close"] {
    id_tras: Option<String> => "m:IdTras",
    id_des: Option<String> => "m:IdDES",
} []);

record!(ListarTrasladoResponse "ListarTrasladoResponse" [] {
    listar_traslado_result: Option<WsResponseDetalleTraslado> => "m:ListarTrasladoResult",
} []);

record!(WsResponseDetalleTraslado "WSResponseDetalleTraslado" [] {
    coordenadas: Option<ArrayOfCoordenada> => "m:Coordenadas",
    r_error: Option<WsError> => "m:RError",
} []);

record!(ArrayOfCoordenada "ArrayOfCoordenada" [] {
    coordenada: Vec<crate::Nillable<Coordenada>> => "m:Coordenada",
} []);

record!(Coordenada "Coordenada" [] {
    fecha: String => "m:Fecha",
    lat: crate::Decimal => "m:Lat",
    lng: crate::Decimal => "m:Lng",
} []);

record!(Dummy "dummy" [] {

} []);

record!(DummyResponse "dummyResponse" [] {
    dummy_result: Option<DummyResponseData> => "m:dummyResult",
} []);

record!(DummyResponseData "DummyResponse" [] {
    appserver: Option<String> => "m:appserver",
    dbserver: Option<String> => "m:dbserver",
    authserver: Option<String> => "m:authserver",
} []);

operation!(Reporte => ReporteResponse, "Reporte", "m:Reporte", "ReporteResponse", "https://wswhomo.afip.gov.ar/wssv/service.asmx/Reporte", true, true);
operation!(ListarAlarmas => ListarAlarmasResponse, "ListarAlarmas", "m:ListarAlarmas", "ListarAlarmasResponse", "https://wswhomo.afip.gov.ar/wssv/service.asmx/ListarAlarmas", true, false);
operation!(TrasladoBegin => TrasladoBeginResponse, "TrasladoBegin", "m:TrasladoBegin", "TrasladoBeginResponse", "https://wswhomo.afip.gov.ar/wssv/service.asmx/TrasladoBegin", true, true);
operation!(TrasladoEnd => TrasladoEndResponse, "TrasladoEnd", "m:TrasladoEnd", "TrasladoEndResponse", "https://wswhomo.afip.gov.ar/wssv/service.asmx/TrasladoEnd", true, true);
operation!(ListarTrasladosActivos => ListarTrasladosActivosResponse, "ListarTrasladosActivos", "m:ListarTrasladosActivos", "ListarTrasladosActivosResponse", "https://wswhomo.afip.gov.ar/wssv/service.asmx/ListarTrasladosActivos", true, false);
operation!(ListarTraslado => ListarTrasladoResponse, "ListarTraslado", "m:ListarTraslado", "ListarTrasladoResponse", "https://wswhomo.afip.gov.ar/wssv/service.asmx/ListarTraslado", true, false);
operation!(Dummy => DummyResponse, "dummy", "m:dummy", "dummyResponse", "https://wswhomo.afip.gov.ar/wssv/service.asmx/dummy", false, false);
