//! Typed wsccomu requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wsccomu",
    namespace: "http://ve.tecno.afip.gov.ar/domain/service/ws",
    sandbox: "https://stable-middleware-tecno-ext.afip.gob.ar/ve-ws/services/veconsumer",
    production: "https://infraestructura.afip.gob.ar/ve-ws/services/veconsumer",
    ticket: "veconsumerws",
    extra_namespaces: " xmlns:t=\"http://ve.tecno.afip.gov.ar/domain/service/ws/types\" xmlns:c=\"http://core.tecno.afip.gov.ar/model/ws/types\"",
    soap12: true,
};

record!(ConsultarComunicaciones "consultarComunicaciones" ["authRequest" => "open", "c:token" => "nestedtoken", "c:sign" => "nestedsign", "c:cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    filter: Filter => "filter",
} []);

record!(Filter "Filter" [] {
    estado: Option<crate::Nillable<i32>> => "estado",
    fecha_desde: crate::Nillable<String> => "fechaDesde",
    fecha_hasta: Option<crate::Nillable<String>> => "fechaHasta",
    comunicacion_id_desde: Option<crate::Nillable<i64>> => "comunicacionIdDesde",
    comunicacion_id_hasta: Option<crate::Nillable<i64>> => "comunicacionIdHasta",
    tiene_adjunto: Option<crate::Nillable<bool>> => "tieneAdjunto",
    sistema_publicador_id: Option<crate::Nillable<i64>> => "sistemaPublicadorId",
    pagina: Option<i32> => "pagina",
    resultados_por_pagina: Option<crate::Nillable<i32>> => "resultadosPorPagina",
    referencia1: Option<crate::Nillable<String>> => "referencia1",
    referencia2: Option<crate::Nillable<String>> => "referencia2",
} []);

record!(ConsultarComunicacionesResponse "consultarComunicacionesResponse" [] {
    respuesta_paginada: Option<RespuestaPaginada> => "m:RespuestaPaginada",
} []);

record!(RespuestaPaginada "RespuestaPaginada" [] {
    pagina: i32 => "pagina",
    total_paginas: i32 => "totalPaginas",
    items_por_pagina: i32 => "itemsPorPagina",
    total_items: i32 => "totalItems",
    items: Items => "t:items",
} []);

record!(Items "Items" [] {
    comunicacion_simplificada: Vec<ComunicacionSimplificada> => "t:ComunicacionSimplificada",
} []);

record!(ComunicacionSimplificada "ComunicacionSimplificada" [] {
    id_comunicacion: i64 => "idComunicacion",
    cuit_destinatario: i64 => "cuitDestinatario",
    fecha_publicacion: String => "fechaPublicacion",
    fecha_vencimiento: Option<String> => "fechaVencimiento",
    sistema_publicador: i64 => "sistemaPublicador",
    sistema_publicador_desc: String => "sistemaPublicadorDesc",
    estado: i32 => "estado",
    estado_desc: String => "estadoDesc",
    asunto: String => "asunto",
    prioridad: i32 => "prioridad",
    tiene_adjunto: bool => "tieneAdjunto",
    referencia1: Option<String> => "referencia1",
    referencia2: Option<String> => "referencia2",
} []);

record!(ConsultarSistemasPublicadores "consultarSistemasPublicadores" ["authRequest" => "open", "c:token" => "nestedtoken", "c:sign" => "nestedsign", "c:cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    id_sistema_publicador: Option<i64> => "idSistemaPublicador",
} []);

record!(ConsultarSistemasPublicadoresResponse "consultarSistemasPublicadoresResponse" [] {
    sistemas: Option<SistemasPublicadores> => "m:Sistemas",
} []);

record!(SistemasPublicadores "SistemasPublicadores" [] {
    sistema: Vec<Sistema> => "t:Sistema",
} []);

record!(Sistema "Sistema" [] {
    id: i64 => "id",
    descripcion: String => "descripcion",
    cert_c_ns: Option<String> => "certCNs",
    subservicios: Option<Subservicios> => "t:subservicios",
} []);

record!(Subservicios "Subservicios" [] {
    subservicio: Vec<Subservicio> => "t:Subservicio",
} []);

record!(Subservicio "Subservicio" [] {
    nombre: String => "nombre",
    descripcion: String => "descripcion",
} []);

record!(Dummy "dummy" [] {

} []);

record!(DummyResponse "dummyResponse" [] {
    dummy_result: Option<DummyResult> => "m:DummyResult",
} []);

record!(DummyResult "DummyResult" [] {
    dbserver: String => "dbserver",
    appserver: String => "appserver",
    authserver: String => "authserver",
} []);

record!(ConsumirComunicacion "consumirComunicacion" ["authRequest" => "open", "c:token" => "nestedtoken", "c:sign" => "nestedsign", "c:cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    id_comunicacion: i64 => "idComunicacion",
    incluir_adjuntos: Option<bool> => "incluirAdjuntos",
} []);

record!(ConsumirComunicacionResponse "consumirComunicacionResponse" [] {
    comunicacion: Option<Comunicacion> => "m:Comunicacion",
} []);

record!(Comunicacion "Comunicacion" [] {
    id_comunicacion: i64 => "idComunicacion",
    cuit_destinatario: i64 => "cuitDestinatario",
    fecha_publicacion: String => "fechaPublicacion",
    fecha_vencimiento: Option<String> => "fechaVencimiento",
    sistema_publicador: i64 => "sistemaPublicador",
    sistema_publicador_desc: String => "sistemaPublicadorDesc",
    estado: i32 => "estado",
    estado_desc: String => "estadoDesc",
    asunto: String => "asunto",
    prioridad: i32 => "prioridad",
    tiene_adjunto: bool => "tieneAdjunto",
    referencia1: Option<String> => "referencia1",
    referencia2: Option<String> => "referencia2",
    mensaje: String => "mensaje",
    tiempo_de_vida: i32 => "tiempoDeVida",
    adjuntos: Adjuntos => "t:adjuntos",
} []);

record!(Adjuntos "Adjuntos" [] {
    adjunto: Vec<Adjunto> => "t:adjunto",
} []);

record!(Adjunto "adjunto" [] {
    filename: String => "filename",
    content: Option<String> => "content",
    compressed: Option<bool> => "compressed",
    signed: Option<bool> => "signed",
    encrypted: Option<bool> => "encrypted",
    processed: Option<bool> => "processed",
    public: Option<bool> => "public",
    md5: Option<String> => "md5",
    content_size: i64 => "contentSize",
} []);

record!(ConsultarEstados "consultarEstados" ["authRequest" => "open", "c:token" => "nestedtoken", "c:sign" => "nestedsign", "c:cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarEstadosResponse "consultarEstadosResponse" [] {
    estados: Option<Estados> => "m:Estados",
} []);

record!(Estados "Estados" [] {
    estado: Vec<Estado> => "t:Estado",
} []);

record!(Estado "Estado" [] {
    id: i64 => "id",
    descripcion: String => "descripcion",
} []);

operation!(ConsultarComunicaciones => ConsultarComunicacionesResponse, "consultarComunicaciones", "t:consultarComunicaciones", "consultarComunicacionesResponse", "", true, false);
operation!(ConsultarSistemasPublicadores => ConsultarSistemasPublicadoresResponse, "consultarSistemasPublicadores", "t:consultarSistemasPublicadores", "consultarSistemasPublicadoresResponse", "", true, false);
operation!(Dummy => DummyResponse, "dummy", "m:dummy", "dummyResponse", "", false, false);
operation!(ConsumirComunicacion => ConsumirComunicacionResponse, "consumirComunicacion", "t:consumirComunicacion", "consumirComunicacionResponse", "", true, true);
operation!(ConsultarEstados => ConsultarEstadosResponse, "consultarEstados", "t:consultarEstados", "consultarEstadosResponse", "", true, false);
