//! Typed wconsdepfiel requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wconsdepfiel",
    namespace: "ar.gov.afip.dia.ServiciosWeb.wConsDepFiel",
    sandbox: "https://testdia.afip.gov.ar/Dia/Ws/wConsDepFiel/wConsDepFiel.asmx",
    production: "https://servicios3.arca.gob.ar/Dia/Ws/wConsDepFiel/wConsDepFiel.asmx",
    ticket: "wConsDepFiel",
    extra_namespaces: "",
    soap12: false,
};

record!(PndListaEndo "PndListaEndo" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_in_pnd_lista_endo: Option<InPndListaEndo> => "m:argInPndListaEndo",
} []);

record!(Autenticacion "Autenticacion" ["m:Token" => "token", "m:Sign" => "sign", "m:Cuit" => "cuit"] {
    tipo_agente: Option<String> => "m:TipoAgente",
    rol: Option<String> => "m:Rol",
} []);

record!(InPndListaEndo "InPndListaEndo" [] {
    cuit_declarante: Option<String> => "m:CuitDeclarante",
    codigo_carpeta: Option<String> => "m:CodigoCarpeta",
    fecha_desde: String => "m:FechaDesde",
    fecha_hasta: String => "m:FechaHasta",
} []);

record!(PndListaEndoResponse "PndListaEndoResponse" [] {
    pnd_lista_endo_result: Option<RtaPndListaEndo> => "m:PndListaEndoResult",
} []);

record!(RtaPndListaEndo "RtaPndListaEndo" [] {
    recibo: Option<Recibo> => "m:Recibo",
    legajos: Option<ArrayOfLegajo> => "m:Legajos",
} []);

record!(Recibo "Recibo" [] {
    cod_err: i32 => "m:CodErr",
    desc_err: Option<String> => "m:DescErr",
    desc_adic_err: Option<String> => "m:DescAdicErr",
} []);

record!(ArrayOfLegajo "ArrayOfLegajo" [] {
    legajo: Vec<crate::Nillable<Legajo>> => "m:Legajo",
} []);

record!(Legajo "Legajo" [] {
    cuit_declarante: Option<String> => "m:CuitDeclarante",
    desc_declarante: Option<String> => "m:DescDeclarante",
    cuit_ie: Option<String> => "m:CuitIE",
    desc_ie: Option<String> => "m:DescIE",
    nro_legajo: Option<String> => "m:NroLegajo",
    codigo: Option<String> => "m:Codigo",
    ticket: Option<String> => "m:Ticket",
    importe_liq: crate::FixedDecimal => "m:ImporteLiq",
    fecha_ofic: String => "m:FechaOfic",
    fecha_endo: String => "m:FechaEndo",
    sigea: Option<String> => "m:Sigea",
    nro_referencia: Option<String> => "m:NroReferencia",
    opto_cambio_via: Option<String> => "m:OptoCambioVia",
} []);

record!(ListaEstado "ListaEstado" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_in_lista_estado: Option<InListaEstado> => "m:argInListaEstado",
} []);

record!(InListaEstado "InListaEstado" [] {
    codigo_carpeta: Option<String> => "m:CodigoCarpeta",
    nro_legajo: Option<String> => "m:NroLegajo",
    ticket: Option<String> => "m:Ticket",
    sigea: Option<String> => "m:Sigea",
} []);

record!(ListaEstadoResponse "ListaEstadoResponse" [] {
    lista_estado_result: Option<RtaListaEstado> => "m:ListaEstadoResult",
} []);

record!(RtaListaEstado "RtaListaEstado" [] {
    recibo: Option<Recibo> => "m:Recibo",
    legajo_estado: Option<LegajoEstado> => "m:LegajoEstado",
} []);

record!(LegajoEstado "LegajoEstado" [] {
    nro_legajo: Option<String> => "m:NroLegajo",
    codigo: Option<String> => "m:Codigo",
    estado: Option<String> => "m:Estado",
    fecha_vto_psad: String => "m:FechaVtoPSAD",
    fecha_vto_digi: String => "m:FechaVtoDIGI",
    cuit_ie: Option<String> => "m:CuitIE",
    desc_ie: Option<String> => "m:DescIE",
    cuit_desp: Option<String> => "m:CuitDesp",
    desc_desp: Option<String> => "m:DescDesp",
    sigea: Option<String> => "m:Sigea",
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

operation!(PndListaEndo => PndListaEndoResponse, "PndListaEndo", "m:PndListaEndo", "PndListaEndoResponse", "ar.gov.afip.dia.ServiciosWeb.wConsDepFiel/PndListaEndo", true, false);
operation!(ListaEstado => ListaEstadoResponse, "ListaEstado", "m:ListaEstado", "ListaEstadoResponse", "ar.gov.afip.dia.ServiciosWeb.wConsDepFiel/ListaEstado", true, false);
operation!(Dummy => DummyResponse, "Dummy", "m:Dummy", "DummyResponse", "ar.gov.afip.dia.ServiciosWeb.wConsDepFiel/Dummy", false, false);
