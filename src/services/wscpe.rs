//! Typed wscpe requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wscpe",
    namespace: "https://serviciosjava.afip.gob.ar/wscpe/",
    sandbox: "https://cpea-ws-qaext.afip.gob.ar/wscpe/services/soap",
    production: "https://cpea-ws.afip.gob.ar/wscpe/services/soap",
    ticket: "wscpe",
    extra_namespaces: "",
    soap12: false,
};

record!(Dummy "dummy" [] {

} []);

record!(DummyResponse "DummyResp" [] {
    respuesta: DummyRespuesta => "respuesta",
} []);

record!(DummyRespuesta "DummyRespuesta" [] {
    appserver: Option<String> => "appserver",
    authserver: Option<String> => "authserver",
    dbserver: Option<String> => "dbserver",
} []);

record!(ConsultarProvincias "ConsultarProvinciasReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarProvinciasResponse "ConsultarProvinciasResp" [] {
    respuesta: ConsultarProvinciasRespuesta => "respuesta",
} []);

record!(ConsultarProvinciasRespuesta "ConsultarProvinciasRespuesta" [] {
    provincia: Vec<CodigoDescripcion> => "provincia",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(CodigoDescripcion "CodigoDescripcion" [] {
    codigo: String => "codigo",
    descripcion: String => "descripcion",
} []);

record!(Errores "Errores" [] {
    error: Vec<CodigoDescripcion> => "error",
} []);

record!(Metadata "Metadata" [] {
    servidor: Option<String> => "servidor",
    fecha_hora: Option<String> => "fechaHora",
} []);

record!(ConsultarCategoriasSemillas "ConsultarCategoriasSemillasReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarCategoriasSemillasResponse "ConsultarCategoriasSemillasResp" [] {
    respuesta: ConsultarCategoriasSemillasRespuesta => "respuesta",
} []);

record!(ConsultarCategoriasSemillasRespuesta "ConsultarCategoriasSemillasRespuesta" [] {
    categoria: Vec<CodigoDescripcion> => "categoria",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(ConsultarVariedadesSemillas "ConsultarVariedadesSemillasReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    cod_grano: Option<i16> => "codGrano",
} []);

record!(ConsultarVariedadesSemillasResponse "ConsultarVariedadesSemillasResp" [] {
    respuesta: ConsultarVariedadesSemillasRespuesta => "respuesta",
} []);

record!(ConsultarVariedadesSemillasRespuesta "ConsultarVariedadesSemillasRespuesta" [] {
    variedad: Vec<CodigoDescripcionGrano> => "variedad",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(CodigoDescripcionGrano "CodigoDescripcionGrano" [] {
    codigo: String => "codigo",
    descripcion: String => "descripcion",
    grano: i16 => "grano",
} []);

record!(ConsultarCpedgPendienteActivacion "ConsultarCPEDGPendienteActivacionReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarCpedgPendienteActivacionSolicitud => "solicitud",
} []);

record!(ConsultarCpedgPendienteActivacionSolicitud "ConsultarCPEDGPendienteActivacionSolicitud" [] {
    planta: i32 => "planta",
} []);

record!(ConsultarCpedgPendienteActivacionResponse "ConsultarCPEDGPendienteActivacionResp" [] {
    respuesta: ConsultarCpedgPendienteActivacionRespuesta => "respuesta",
} []);

record!(ConsultarCpedgPendienteActivacionRespuesta "ConsultarCPEDGPendienteActivacionRespuesta" [] {
    carta_porte: Vec<CpedgPendienteActivacionRespuesta> => "cartaPorte",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(CpedgPendienteActivacionRespuesta "CPEDGPendienteActivacionRespuesta" [] {
    tipo_carta_porte: Option<i32> => "tipoCartaPorte",
    sucursal: Option<i32> => "sucursal",
    nro_orden: Option<i64> => "nroOrden",
    cuit_solicitante: Option<i64> => "cuitSolicitante",
    fecha_partida: Option<String> => "fechaPartida",
} []);

record!(ConsultarCpeEmitidasDestinoDgPendientesActivacion "ConsultarCPEEmitidasDestinoDGPendientesActivacionReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarCpeEmitidasDestinoDgPendientesActivacionSolicitud => "solicitud",
} []);

record!(ConsultarCpeEmitidasDestinoDgPendientesActivacionSolicitud "ConsultarCPEEmitidasDestinoDGPendientesActivacionSolicitud" [] {
    planta: i32 => "planta",
} []);

record!(ConsultarCpeEmitidasDestinoDgPendientesActivacionResponse "ConsultarCPEEmitidasDestinoDGPendientesActivacionResp" [] {
    respuesta: ConsultarCpeEmitidasDestinoDgPendientesActivacionRespuesta => "respuesta",
} []);

record!(ConsultarCpeEmitidasDestinoDgPendientesActivacionRespuesta "ConsultarCPEEmitidasDestinoDGPendientesActivacionRespuesta" [] {
    carta_porte: Vec<CpeEmitidasDestinoDgRespuesta> => "cartaPorte",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(CpeEmitidasDestinoDgRespuesta "CPEEmitidasDestinoDGRespuesta" [] {
    tipo_carta_porte: Option<i32> => "tipoCartaPorte",
    sucursal: Option<i32> => "sucursal",
    nro_orden: Option<i64> => "nroOrden",
    cuit_solicitante: Option<i64> => "cuitSolicitante",
    fecha_partida: Option<String> => "fechaPartida",
} []);

record!(ConsultarTiposEmbalaje "ConsultarTiposEmbalajeReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarTiposEmbalajeResponse "ConsultarTiposEmbalajeResp" [] {
    respuesta: ConsultarTiposEmbalajeRespuesta => "respuesta",
} []);

record!(ConsultarTiposEmbalajeRespuesta "ConsultarTiposEmbalajeRespuesta" [] {
    tipo_embalaje: Vec<TipoEmbalajeUnidadMedida> => "tipoEmbalaje",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(TipoEmbalajeUnidadMedida "TipoEmbalajeUnidadMedida" [] {
    codigo: String => "codigo",
    descripcion: String => "descripcion",
    unidad_medida: Vec<CodigoDescripcion> => "unidadMedida",
} []);

record!(ConsultarUnidadesMedida "ConsultarUnidadesMedidaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarUnidadesMedidaResponse "ConsultarUnidadesMedidaResp" [] {
    respuesta: ConsultarUnidadesMedidaRespuesta => "respuesta",
} []);

record!(ConsultarUnidadesMedidaRespuesta "ConsultarUnidadesMedidaRespuesta" [] {
    unidad_medida: Vec<CodigoDescripcion> => "unidadMedida",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(ConsultarDerivadosGranarios "ConsultarDerivadosGranariosReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarDerivadosGranariosResponse "ConsultarDerivadosGranariosResp" [] {
    respuesta: ConsultarDerivadosGranariosRespuesta => "respuesta",
} []);

record!(ConsultarDerivadosGranariosRespuesta "ConsultarDerivadosGranariosRespuesta" [] {
    derivado_granario: Vec<DerivadoGranario> => "derivadoGranario",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(DerivadoGranario "DerivadoGranario" [] {
    grano_padre: i64 => "granoPadre",
    grano_padre_descripcion: String => "granoPadreDescripcion",
    codigo: i64 => "codigo",
    descripcion: String => "descripcion",
} []);

record!(ConsultarLocalidadesPorProvincia "ConsultarLocalidadesPorProvinciaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarLocalidadesPorProvinciaSolicitud => "solicitud",
} []);

record!(ConsultarLocalidadesPorProvinciaSolicitud "ConsultarLocalidadesPorProvinciaSolicitud" [] {
    cod_provincia: i32 => "codProvincia",
} []);

record!(ConsultarLocalidadesPorProvinciaResponse "ConsultarLocalidadesPorProvinciaResp" [] {
    respuesta: ConsultarLocalidadesPorProvinciaRespuesta => "respuesta",
} []);

record!(ConsultarLocalidadesPorProvinciaRespuesta "ConsultarLocalidadesPorProvinciaRespuesta" [] {
    localidad: Vec<CodigoDescripcion> => "localidad",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(ConsultarDomiciliosPorCuit "ConsultarDomiciliosPorCUITReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    cuit: i64 => "cuit",
} []);

record!(ConsultarDomiciliosPorCuitResponse "ConsultarDomiciliosPorCUITResp" [] {
    respuesta: ConsultarDomiciliosPorCuitRespuesta => "respuesta",
} []);

record!(ConsultarDomiciliosPorCuitRespuesta "ConsultarDomiciliosPorCUITRespuesta" [] {
    domicilio: Vec<DomicilioPucRespuesta> => "domicilio",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(DomicilioPucRespuesta "DomicilioPUCRespuesta" [] {
    tipo: i32 => "tipo",
    orden: i32 => "orden",
    descripcion: String => "descripcion",
} []);

record!(ConsultarLocalidadesProductor "ConsultarLocalidadesProductorReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarLocalidadesProductorSolicitud => "solicitud",
} []);

record!(ConsultarLocalidadesProductorSolicitud "ConsultarLocalidadesProductorSolicitud" [] {
    cuit: i64 => "cuit",
} []);

record!(ConsultarLocalidadesProductorResponse "ConsultarLocalidadesProductorResp" [] {
    respuesta: ConsultarLocalidadesProductorRespuesta => "respuesta",
} []);

record!(ConsultarLocalidadesProductorRespuesta "ConsultarLocalidadesProductorRespuesta" [] {
    localidad: Vec<LocalidadProductor> => "localidad",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(LocalidadProductor "LocalidadProductor" [] {
    codigo: Option<String> => "codigo",
    descripcion: Option<String> => "descripcion",
    coordenadas: Vec<CoordenadasGps> => "coordenadas",
} []);

record!(CoordenadasGps "CoordenadasGPS" [] {
    latitud: Option<Coordenada> => "latitud",
    longitud: Option<Coordenada> => "longitud",
    ubicacion_georeferencial: Option<String> => "ubicacionGeoreferencial",
} []);

record!(Coordenada "Coordenada" [] {
    grados: Option<String> => "grados",
    minutos: Option<String> => "minutos",
    segundos: Option<String> => "segundos",
    coordenada: Option<String> => "coordenada",
} []);

record!(ConsultarTiposGrano "ConsultarTiposGranoReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarTiposGranoResponse "ConsultarTiposGranoResp" [] {
    respuesta: ConsultarTiposGranoRespuesta => "respuesta",
} []);

record!(ConsultarTiposGranoRespuesta "ConsultarTiposGranoRespuesta" [] {
    grano: Vec<CodigoDescripcion> => "grano",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(ConsultarUltNroOrden "ConsultarUltNroOrdenReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarUltNroOrdenSolicitud => "solicitud",
} []);

record!(ConsultarUltNroOrdenSolicitud "ConsultarUltNroOrdenSolicitud" [] {
    sucursal: i32 => "sucursal",
    tipo_cpe: i16 => "tipoCPE",
} []);

record!(ConsultarUltNroOrdenResponse "ConsultarUltNroOrdenResp" [] {
    respuesta: ConsultarUltNroOrdenRespuesta => "respuesta",
} []);

record!(ConsultarUltNroOrdenRespuesta "ConsultarUltNroOrdenRespuesta" [] {
    nro_orden: Option<i64> => "nroOrden",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(InformarContingencia "InformarContingenciaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: InformarContingenciaSolicitud => "solicitud",
} []);

record!(InformarContingenciaSolicitud "InformarContingenciaSolicitud" [] {
    carta_porte: CartaPorte => "cartaPorte",
    contingencia: DetalleContingenciaSolicitud => "contingencia",
} []);

record!(CartaPorte "CartaPorte" [] {
    tipo_cpe: i16 => "tipoCPE",
    sucursal: i32 => "sucursal",
    nro_orden: i32 => "nroOrden",
} []);

record!(DetalleContingenciaSolicitud "DetalleContingenciaSolicitud" [] {
    concepto: String => "concepto",
    descripcion: Option<String> => "descripcion",
} []);

record!(InformarContingenciaResponse "InformarContingenciaResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(CartaPorteRespuesta "CartaPorteRespuesta" [] {
    cabecera: Option<CabeceraRespuesta> => "cabecera",
    pdf: Option<String> => "pdf",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(CabeceraRespuesta "CabeceraRespuesta" [] {
    tipo_carta_porte: Option<i32> => "tipoCartaPorte",
    sucursal: Option<i32> => "sucursal",
    nro_orden: Option<i64> => "nroOrden",
    nro_ctg: Option<i64> => "nroCTG",
    fecha_emision: Option<String> => "fechaEmision",
    estado: Option<String> => "estado",
    fecha_inicio_estado: Option<String> => "fechaInicioEstado",
    fecha_vencimiento: Option<String> => "fechaVencimiento",
    observaciones: Option<String> => "observaciones",
    anulacion_motivo: Option<i64> => "anulacionMotivo",
    anulacion_observaciones: Option<String> => "anulacionObservaciones",
} []);

record!(InformarContingenciaEmisionDestinoDg "InformarContingenciaEmisionDestinoDGReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: InformarContingenciaEmisionDestinoDgSolicitud => "solicitud",
} []);

record!(InformarContingenciaEmisionDestinoDgSolicitud "InformarContingenciaEmisionDestinoDGSolicitud" [] {
    carta_porte: CartaPorte => "cartaPorte",
    cuit_destino: i64 => "cuitDestino",
    contingencia: DetalleContingenciaSolicitud => "contingencia",
} []);

record!(InformarContingenciaEmisionDestinoDgResponse "InformarContingenciaEmisionDestinoDGResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(AnularCpe "AnularCPEReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: AnularCpeSolicitud => "solicitud",
} []);

record!(AnularCpeSolicitud "AnularCPESolicitud" [] {
    carta_porte: CartaPorte => "cartaPorte",
    anulacion_motivo: Option<i64> => "anulacionMotivo",
    anulacion_observaciones: Option<String> => "anulacionObservaciones",
} []);

record!(AnularCpeResponse "AnularCPEResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(AnularCpeEmisionDestinoDg "AnularCPEEmisionDestinoDGReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: AnularCpeEmisionDestinoDgSolicitud => "solicitud",
} []);

record!(AnularCpeEmisionDestinoDgSolicitud "AnularCPEEmisionDestinoDGSolicitud" [] {
    carta_porte: CartaPorte => "cartaPorte",
    cuit_destino: i64 => "cuitDestino",
    anulacion_motivo: Option<i64> => "anulacionMotivo",
    anulacion_observaciones: Option<String> => "anulacionObservaciones",
} []);

record!(AnularCpeEmisionDestinoDgResponse "AnularCPEEmisionDestinoDGResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(ConfirmarArriboCpe "ConfirmarArriboCPEReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: ConfirmarArriboSolicitud => "solicitud",
} []);

record!(ConfirmarArriboSolicitud "ConfirmarArriboSolicitud" [] {
    cuit_solicitante: i64 => "cuitSolicitante",
    carta_porte: CartaPorte => "cartaPorte",
} []);

record!(ConfirmarArriboCpeResponse "ConfirmarArriboCPEResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(RechazoCpe "RechazoCPEReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: RechazoCpeSolicitud => "solicitud",
} []);

record!(RechazoCpeSolicitud "RechazoCPESolicitud" [] {
    cuit_solicitante: i64 => "cuitSolicitante",
    carta_porte: CartaPorte => "cartaPorte",
    rechazo_motivo: Option<i64> => "rechazoMotivo",
    rechazo_observaciones: Option<String> => "rechazoObservaciones",
} []);

record!(RechazoCpeResponse "RechazoCPEResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(DescargadoDestinoCpe "DescargadoDestinoCPEReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: DescargadoDestinoCpeSolicitud => "solicitud",
} []);

record!(DescargadoDestinoCpeSolicitud "DescargadoDestinoCPESolicitud" [] {
    cuit_solicitante: i64 => "cuitSolicitante",
    carta_porte: CartaPorte => "cartaPorte",
} []);

record!(DescargadoDestinoCpeResponse "DescargadoDestinoCPEResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(DescargadoDestinoCpeEmisionDestinoDg "DescargadoDestinoCPEEmisionDestinoDGReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: DescargadoDestinoCpeEmisionDestinoDgSolicitud => "solicitud",
} []);

record!(DescargadoDestinoCpeEmisionDestinoDgSolicitud "DescargadoDestinoCPEEmisionDestinoDGSolicitud" [] {
    cuit_solicitante: i64 => "cuitSolicitante",
    cuit_destino: i64 => "cuitDestino",
    carta_porte: CartaPorte => "cartaPorte",
} []);

record!(DescargadoDestinoCpeEmisionDestinoDgResponse "DescargadoDestinoCPEEmisionDestinoDGResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(AceptarEmisionDg "AceptarEmisionDGReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: AceptarEmisionDgSolicitud => "solicitud",
} []);

record!(AceptarEmisionDgSolicitud "AceptarEmisionDGSolicitud" [] {
    cuit_solicitante: i64 => "cuitSolicitante",
    carta_porte: CartaPorte => "cartaPorte",
} []);

record!(AceptarEmisionDgResponse "AceptarEmisionDGResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(RechazarEmisionDg "RechazarEmisionDGReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: RechazarEmisionDgSolicitud => "solicitud",
} []);

record!(RechazarEmisionDgSolicitud "RechazarEmisionDGSolicitud" [] {
    cuit_solicitante: i64 => "cuitSolicitante",
    carta_porte: CartaPorte => "cartaPorte",
} []);

record!(RechazarEmisionDgResponse "RechazarEmisionDGResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(AceptarEmisionDestinoDg "AceptarEmisionDestinoDGReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: AceptarEmisionDestinoDgSolicitud => "solicitud",
} []);

record!(AceptarEmisionDestinoDgSolicitud "AceptarEmisionDestinoDGSolicitud" [] {
    cuit_solicitante: i64 => "cuitSolicitante",
    cuit_destino: i64 => "cuitDestino",
    carta_porte: CartaPorte => "cartaPorte",
} []);

record!(AceptarEmisionDestinoDgResponse "AceptarEmisionDestinoDGResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(RechazarEmisionDestinoDg "RechazarEmisionDestinoDGReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: RechazarEmisionDestinoDgSolicitud => "solicitud",
} []);

record!(RechazarEmisionDestinoDgSolicitud "RechazarEmisionDestinoDGSolicitud" [] {
    cuit_solicitante: i64 => "cuitSolicitante",
    cuit_destino: i64 => "cuitDestino",
    carta_porte: CartaPorte => "cartaPorte",
} []);

record!(RechazarEmisionDestinoDgResponse "RechazarEmisionDestinoDGResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(ConsultarCpePorDestino "ConsultarCPEPorDestinoReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarCpePorDestinoSolicitud => "solicitud",
} []);

record!(ConsultarCpePorDestinoSolicitud "ConsultarCPEPorDestinoSolicitud" [] {
    planta: i32 => "planta",
    fecha_partida_desde: String => "fechaPartidaDesde",
    fecha_partida_hasta: String => "fechaPartidaHasta",
    tipo_carta_porte: Option<i64> => "tipoCartaPorte",
} []);

record!(ConsultarCpePorDestinoResponse "ConsultarCPEPorDestinoResp" [] {
    respuesta: ConsultarCpePorDestinoRespuesta => "respuesta",
} []);

record!(ConsultarCpePorDestinoRespuesta "ConsultarCPEPorDestinoRespuesta" [] {
    carta_porte: Vec<CpeResumenRespuesta> => "cartaPorte",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(CpeResumenRespuesta "CPEResumenRespuesta" [] {
    tipo_carta_porte: Option<i64> => "tipoCartaPorte",
    nro_ctg: Option<i64> => "nroCTG",
    fecha_partida: Option<String> => "fechaPartida",
    estado: Option<String> => "estado",
    fecha_ultima_modificacion: Option<String> => "fechaUltimaModificacion",
} []);

record!(ConsultarCpepPendientesDeResolucion "ConsultarCPEPPendientesDeResolucionReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarCpepPendientesDeResolucionSolicitud => "solicitud",
} []);

record!(ConsultarCpepPendientesDeResolucionSolicitud "ConsultarCPEPPendientesDeResolucionSolicitud" [] {
    perfil: String => "perfil",
    planta: Option<i32> => "planta",
} []);

record!(ConsultarCpepPendientesDeResolucionResponse "ConsultarCPEPPendientesDeResolucionResp" [] {
    respuesta: ConsultarCpepPendientesDeResolucionRespuesta => "respuesta",
} []);

record!(ConsultarCpepPendientesDeResolucionRespuesta "ConsultarCPEPPendientesDeResolucionRespuesta" [] {
    carta_porte: Vec<CpeResumenRespuesta> => "cartaPorte",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(CerrarContingenciaCpe "CerrarContingenciaCPEReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: CerrarContingenciaFerroviariaSolicitud => "solicitud",
} []);

record!(CerrarContingenciaFerroviariaSolicitud "CerrarContingenciaFerroviariaSolicitud" [] {
    carta_porte: CartaPorte => "cartaPorte",
    concepto: String => "concepto",
    reactivacion_destino: Option<ReactivacionDestinoFerroviariaSolicitud> => "reactivacionDestino",
    motivo_desactivacion_cp: Option<DesactivacionSolicitud> => "motivoDesactivacionCP",
} []);

record!(ReactivacionDestinoFerroviariaSolicitud "ReactivacionDestinoFerroviariaSolicitud" [] {
    cuit_transportista: Option<i64> => "cuitTransportista",
    nro_operativo: Option<i64> => "nroOperativo",
} []);

record!(DesactivacionSolicitud "DesactivacionSolicitud" [] {
    concepto: String => "concepto",
    descripcion: Option<String> => "descripcion",
} []);

record!(CerrarContingenciaCpeResponse "CerrarContingenciaCPEResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(CerrarContingenciaCpeEmisionDestinoDg "CerrarContingenciaCPEEmisionDestinoDGReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: CerrarContingenciaEmisionDestinoDgSolicitud => "solicitud",
} []);

record!(CerrarContingenciaEmisionDestinoDgSolicitud "CerrarContingenciaEmisionDestinoDGSolicitud" [] {
    carta_porte: CartaPorte => "cartaPorte",
    cuit_destino: i64 => "cuitDestino",
    concepto: String => "concepto",
    reactivacion_destino: Option<ReactivacionDestinoFerroviariaSolicitud> => "reactivacionDestino",
    motivo_desactivacion_cp: Option<DesactivacionSolicitud> => "motivoDesactivacionCP",
} []);

record!(CerrarContingenciaCpeEmisionDestinoDgResponse "CerrarContingenciaCPEEmisionDestinoDGResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(ConsultarPlantas "ConsultarPlantasReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarPlantasSolicitud => "solicitud",
} []);

record!(ConsultarPlantasSolicitud "ConsultarPlantasSolicitud" [] {
    cuit: i64 => "cuit",
} []);

record!(ConsultarPlantasResponse "ConsultarPlantasResp" [] {
    respuesta: ConsultarPlantasRespuesta => "respuesta",
} []);

record!(ConsultarPlantasRespuesta "ConsultarPlantasRespuesta" [] {
    planta: Vec<PlantaResponse> => "planta",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(PlantaResponse "PlantaResponse" [] {
    nro_planta: Option<i32> => "nroPlanta",
    cod_provincia: Option<i32> => "codProvincia",
    cod_localidad: Option<i32> => "codLocalidad",
    latitud: Option<String> => "latitud",
    longitud: Option<String> => "longitud",
    ubicacion_georeferencial: Option<String> => "ubicacionGeoreferencial",
} []);

record!(ConsultarPlantasDg "ConsultarPlantasDGReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarPlantasDgSolicitud => "solicitud",
} []);

record!(ConsultarPlantasDgSolicitud "ConsultarPlantasDGSolicitud" [] {
    cuit: i64 => "cuit",
} []);

record!(ConsultarPlantasDgResponse "ConsultarPlantasDGResp" [] {
    respuesta: ConsultarPlantasDgRespuesta => "respuesta",
} []);

record!(ConsultarPlantasDgRespuesta "ConsultarPlantasDGRespuesta" [] {
    planta: Vec<PlantaDgResponse> => "planta",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(PlantaDgResponse "PlantaDGResponse" [] {
    nro_planta: Option<i32> => "nroPlanta",
    actividad: Option<i32> => "actividad",
    con_planta_dg: Option<String> => "conPlantaDG",
    sin_planta_dg: Option<String> => "sinPlantaDG",
} []);

record!(AutorizarCpeFerroviaria "AutorizarCPEFerroviariaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: AutorizarFerroviariaSolicitud => "solicitud",
} []);

record!(AutorizarFerroviariaSolicitud "AutorizarFerroviariaSolicitud" [] {
    cabecera: CabeceraSolicitud => "cabecera",
    corresponde_retiro_productor: bool => "correspondeRetiroProductor",
    retiro_productor: Option<RetiroProductorSolicitud> => "retiroProductor",
    intervinientes: Option<IntervinientesSolicitud> => "intervinientes",
    datos_carga: DatosCargaFerroviariaSolicitud => "datosCarga",
    destino: DestinoSolicitud => "destino",
    destinatario: DestinatarioSolicitud => "destinatario",
    transporte: TransporteFerroviariaSolicitud => "transporte",
    observaciones: Option<String> => "observaciones",
} []);

record!(CabeceraSolicitud "CabeceraSolicitud" [] {
    sucursal: i32 => "sucursal",
    nro_orden: i32 => "nroOrden",
    planta: i32 => "planta",
} []);

record!(RetiroProductorSolicitud "RetiroProductorSolicitud" [] {
    cuit_remitente_comercial_productor: i64 => "cuitRemitenteComercialProductor",
} []);

record!(IntervinientesSolicitud "IntervinientesSolicitud" [] {
    cuit_remitente_comercial_venta_primaria: Option<i64> => "cuitRemitenteComercialVentaPrimaria",
    cuit_remitente_comercial_venta_secundaria: Option<i64> => "cuitRemitenteComercialVentaSecundaria",
    cuit_remitente_comercial_venta_secundaria2: Option<i64> => "cuitRemitenteComercialVentaSecundaria2",
    cuit_mercado_a_termino: Option<i64> => "cuitMercadoATermino",
    cuit_corredor_venta_primaria: Option<i64> => "cuitCorredorVentaPrimaria",
    cuit_corredor_venta_secundaria: Option<i64> => "cuitCorredorVentaSecundaria",
    cuit_representante_entregador: Option<i64> => "cuitRepresentanteEntregador",
    cuit_representante_recibidor: Option<i64> => "cuitRepresentanteRecibidor",
} []);

record!(DatosCargaFerroviariaSolicitud "DatosCargaFerroviariaSolicitud" [] {
    cod_grano: i16 => "codGrano",
    cosecha: i16 => "cosecha",
    peso_bruto: i32 => "pesoBruto",
    peso_tara: i32 => "pesoTara",
} []);

record!(DestinoSolicitud "DestinoSolicitud" [] {
    cuit: i64 => "cuit",
    es_destino_campo: bool => "esDestinoCampo",
    cod_provincia: i32 => "codProvincia",
    cod_localidad: i32 => "codLocalidad",
    planta: Option<i32> => "planta",
} []);

record!(DestinatarioSolicitud "DestinatarioSolicitud" [] {
    cuit: i64 => "cuit",
} []);

record!(TransporteFerroviariaSolicitud "TransporteFerroviariaSolicitud" [] {
    cuit_transportista: i64 => "cuitTransportista",
    cuit_transportista_tramo2: Option<i64> => "cuitTransportistaTramo2",
    nro_vagon: i32 => "nroVagon",
    nro_precinto: Vec<String> => "nroPrecinto",
    nro_operativo: i64 => "nroOperativo",
    ramal: Ramal => "ramal",
    fecha_hora_partida_tren: String => "fechaHoraPartidaTren",
    km_recorrer: i32 => "kmRecorrer",
    cuit_pagador_flete: Option<i64> => "cuitPagadorFlete",
    mercaderia_fumigada: bool => "mercaderiaFumigada",
} [] validate_cardinality {
    occurs(nro_precinto, 1..);
});

record!(Ramal "Ramal" [] {
    codigo: i16 => "codigo",
    descripcion: Option<String> => "descripcion",
} []);

record!(AutorizarCpeFerroviariaResponse "AutorizarCPEFerroviariaResp" [] {
    respuesta: DetalleFerroviariaRespuesta => "respuesta",
} []);

record!(DetalleFerroviariaRespuesta "DetalleFerroviariaRespuesta" [] {
    cabecera: Option<CabeceraRespuesta> => "cabecera",
    origen: Option<OrigenFerroviariaRespuesta> => "origen",
    corresponde_retiro_productor: Option<bool> => "correspondeRetiroProductor",
    retiro_productor: Option<RetiroProductorRespuesta> => "retiroProductor",
    intervinientes: Option<IntervinientesFerroviariaRespuesta> => "intervinientes",
    datos_carga: Option<DatosCargaFerroviariaRespuesta> => "datosCarga",
    destino: Option<DestinoRespuesta> => "destino",
    destinatario: Option<DestinatarioRespuesta> => "destinatario",
    transporte: Option<TransporteFerroviariaRespuesta> => "transporte",
    pdf: Option<String> => "pdf",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(OrigenFerroviariaRespuesta "OrigenFerroviariaRespuesta" [] {
    cuit: Option<i64> => "cuit",
    es_usuario_industria: Option<bool> => "esUsuarioIndustria",
    cod_provincia: Option<i32> => "codProvincia",
    cod_localidad: Option<i32> => "codLocalidad",
    domicilio: Option<String> => "domicilio",
    planta: Option<i32> => "planta",
    cuit_titular_planta: Option<i64> => "cuitTitularPlanta",
} []);

record!(RetiroProductorRespuesta "RetiroProductorRespuesta" [] {
    cuit_remitente_comercial_productor: Option<i64> => "cuitRemitenteComercialProductor",
} []);

record!(IntervinientesFerroviariaRespuesta "IntervinientesFerroviariaRespuesta" [] {
    cuit_remitente_comercial: Option<i64> => "cuitRemitenteComercial",
    cuit_remitente_comercial_venta_primaria: Option<i64> => "cuitRemitenteComercialVentaPrimaria",
    cuit_remitente_comercial_venta_secundaria: Option<i64> => "cuitRemitenteComercialVentaSecundaria",
    cuit_remitente_comercial_venta_secundaria2: Option<i64> => "cuitRemitenteComercialVentaSecundaria2",
    cuit_mercado_a_termino: Option<i64> => "cuitMercadoATermino",
    cuit_corredor_venta_primaria: Option<i64> => "cuitCorredorVentaPrimaria",
    cuit_corredor_venta_secundaria: Option<i64> => "cuitCorredorVentaSecundaria",
    cuit_representante_entregador: Option<i64> => "cuitRepresentanteEntregador",
    cuit_representante_recibidor: Option<i64> => "cuitRepresentanteRecibidor",
    cuit_comisionista: Option<i64> => "cuitComisionista",
    cuit_corredor: Option<i64> => "cuitCorredor",
} []);

record!(DatosCargaFerroviariaRespuesta "DatosCargaFerroviariaRespuesta" [] {
    cod_grano: Option<i32> => "codGrano",
    cod_derivado_granario: Option<i32> => "codDerivadoGranario",
    cosecha: Option<i32> => "cosecha",
    peso_bruto: Option<i32> => "pesoBruto",
    peso_tara: Option<i32> => "pesoTara",
    peso_bruto_descarga: Option<i32> => "pesoBrutoDescarga",
    peso_tara_descarga: Option<i32> => "pesoTaraDescarga",
    tipo_embalaje: Option<i32> => "tipoEmbalaje",
    otro_embalaje: Option<String> => "otroEmbalaje",
    unidad_medida: Option<i32> => "unidadMedida",
    cantidad_unidades: Option<i64> => "cantidadUnidades",
    kg_litro_m3: Option<i64> => "kgLitroM3",
    lote: Option<String> => "lote",
    fecha_lote: Option<String> => "fechaLote",
} []);

record!(DestinoRespuesta "DestinoRespuesta" [] {
    cuit: Option<i64> => "cuit",
    cod_provincia: Option<i32> => "codProvincia",
    cod_localidad: Option<i32> => "codLocalidad",
    planta: Option<i32> => "planta",
    planta_observaciones: Option<String> => "plantaObservaciones",
    domicilio_destino: Option<String> => "domicilioDestino",
} []);

record!(DestinatarioRespuesta "DestinatarioRespuesta" [] {
    cuit: Option<i64> => "cuit",
} []);

record!(TransporteFerroviariaRespuesta "TransporteFerroviariaRespuesta" [] {
    cuit_transportista: Option<i64> => "cuitTransportista",
    cuit_transportista_tramo2: Option<i64> => "cuitTransportistaTramo2",
    nro_vagon: Option<i64> => "nroVagon",
    nro_precinto: Vec<String> => "nroPrecinto",
    nro_operativo: Option<i64> => "nroOperativo",
    ramal: Option<Ramal> => "ramal",
    fecha_hora_partida_tren: Option<String> => "fechaHoraPartidaTren",
    km_recorrer: Option<i32> => "kmRecorrer",
    cuit_pagador_flete: Option<i64> => "cuitPagadorFlete",
    cuit_conductor: Option<i64> => "cuitConductor",
    cuit_conductor_tramo2: Option<i64> => "cuitConductorTramo2",
    tarifa: Option<i64> => "tarifa",
    cuit_intermediario_flete: Option<i64> => "cuitIntermediarioFlete",
    mercaderia_fumigada: Option<bool> => "mercaderiaFumigada",
} []);

record!(AutorizarCpeFerroviariaDg "AutorizarCPEFerroviariaDGReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: AutorizarFerroviariaDgSolicitud => "solicitud",
} []);

record!(AutorizarFerroviariaDgSolicitud "AutorizarFerroviariaDGSolicitud" [] {
    cabecera: CabeceraFerroviariaDgSolicitud => "cabecera",
    origen: OrigenFerroviariaDgSolicitud => "origen",
    intervinientes: Option<IntervinientesFerroviariaDgSolicitud> => "intervinientes",
    datos_carga: DatosCargaFerroviariaDgSolicitud => "datosCarga",
    destino: DestinoFerroviariaDgSolicitud => "destino",
    destinatario: DestinatarioSolicitud => "destinatario",
    transporte: TransporteFerroviariaDgSolicitud => "transporte",
    observaciones: Option<String> => "observaciones",
} []);

record!(CabeceraFerroviariaDgSolicitud "CabeceraFerroviariaDGSolicitud" [] {
    sucursal: i32 => "sucursal",
    nro_orden: i32 => "nroOrden",
} []);

record!(OrigenFerroviariaDgSolicitud "OrigenFerroviariaDGSolicitud" [] {
    es_usuario_industria: bool => "esUsuarioIndustria",
    planta: i32 => "planta",
    cuit_titular_planta: Option<i64> => "cuitTitularPlanta",
    domicilio_origen: DomicilioPuc => "domicilioOrigen",
} []);

record!(DomicilioPuc "DomicilioPUC" [] {
    tipo: i32 => "tipo",
    orden: i32 => "orden",
} []);

record!(IntervinientesFerroviariaDgSolicitud "IntervinientesFerroviariaDGSolicitud" [] {
    cuit_remitente_comercial: Option<i64> => "cuitRemitenteComercial",
    cuit_comisionista: Option<i64> => "cuitComisionista",
    cuit_corredor: Option<i64> => "cuitCorredor",
    cuit_mercado_a_termino: Option<i64> => "cuitMercadoATermino",
} []);

record!(DatosCargaFerroviariaDgSolicitud "DatosCargaFerroviariaDGSolicitud" [] {
    cod_grano: i16 => "codGrano",
    cod_derivado_granario: i16 => "codDerivadoGranario",
    peso_bruto: i32 => "pesoBruto",
    peso_tara: i32 => "pesoTara",
    tipo_embalaje: i16 => "tipoEmbalaje",
    otro_embalaje: Option<String> => "otroEmbalaje",
    unidad_medida: i16 => "unidadMedida",
    cantidad_unidades: Option<i64> => "cantidadUnidades",
    kg_litro_m3: Option<i64> => "kgLitroM3",
    lote: Option<String> => "lote",
    fecha_lote: Option<String> => "fechaLote",
} []);

record!(DestinoFerroviariaDgSolicitud "DestinoFerroviariaDGSolicitud" [] {
    cuit: i64 => "cuit",
    planta: i32 => "planta",
    domicilio_destino: DomicilioPuc => "domicilioDestino",
} []);

record!(TransporteFerroviariaDgSolicitud "TransporteFerroviariaDGSolicitud" [] {
    cuit_transportista: i64 => "cuitTransportista",
    cuit_transportista_tramo2: Option<i64> => "cuitTransportistaTramo2",
    nro_vagon: i32 => "nroVagon",
    nro_precinto: Vec<String> => "nroPrecinto",
    nro_operativo: i64 => "nroOperativo",
    ramal: Ramal => "ramal",
    fecha_hora_partida_tren: String => "fechaHoraPartidaTren",
    km_recorrer: i32 => "kmRecorrer",
    cuit_conductor: Option<i64> => "cuitConductor",
    cuit_conductor_tramo2: Option<i64> => "cuitConductorTramo2",
    tarifa: Option<crate::FixedDecimal> => "tarifa",
    cuit_pagador_flete: i64 => "cuitPagadorFlete",
    cuit_intermediario_flete: Option<i64> => "cuitIntermediarioFlete",
} [] validate_cardinality {
    occurs(nro_precinto, 1..);
});

record!(AutorizarCpeFerroviariaDgResponse "AutorizarCPEFerroviariaDGResp" [] {
    respuesta: DetalleFerroviariaDgRespuesta => "respuesta",
} []);

record!(DetalleFerroviariaDgRespuesta "DetalleFerroviariaDGRespuesta" [] {
    cabecera: Option<CabeceraRespuesta> => "cabecera",
    origen: Option<OrigenFerroviariaRespuesta> => "origen",
    intervinientes: Option<IntervinientesFerroviariaRespuesta> => "intervinientes",
    datos_carga: Option<DatosCargaFerroviariaRespuesta> => "datosCarga",
    destino: Option<DestinoRespuesta> => "destino",
    destinatario: Option<DestinatarioRespuesta> => "destinatario",
    transporte: Option<TransporteFerroviariaRespuesta> => "transporte",
    pdf: Option<String> => "pdf",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(ConsultarCpeFerroviaria "ConsultarCPEFerroviariaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarFerroviariaSolicitud => "solicitud",
} []);

record!(ConsultarFerroviariaSolicitud "ConsultarFerroviariaSolicitud" [] {
    cuit_solicitante: Option<i64> => "cuitSolicitante",
    carta_porte: Option<CartaPorte> => "cartaPorte",
    nro_ctg: Option<i64> => "nroCTG",
} []);

record!(ConsultarCpeFerroviariaResponse "ConsultarCPEFerroviariaResp" [] {
    respuesta: DetalleFerroviariaRespuesta => "respuesta",
} []);

record!(ConsultarCpeFerroviariaDg "ConsultarCPEFerroviariaDGReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarFerroviariaDgSolicitud => "solicitud",
} []);

record!(ConsultarFerroviariaDgSolicitud "ConsultarFerroviariaDGSolicitud" [] {
    carta_porte: Option<CartaPorte> => "cartaPorte",
    cuit_solicitante: Option<i64> => "cuitSolicitante",
    cuit_titular_planta: Option<i64> => "cuitTitularPlanta",
    nro_ctg: Option<i64> => "nroCTG",
} []);

record!(ConsultarCpeFerroviariaDgResponse "ConsultarCPEFerroviariaDGResp" [] {
    respuesta: DetalleFerroviariaDgRespuesta => "respuesta",
} []);

record!(ConsultarCpeAutomotorDg "ConsultarCPEAutomotorDGReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarAutomotorDgSolicitud => "solicitud",
} []);

record!(ConsultarAutomotorDgSolicitud "ConsultarAutomotorDGSolicitud" [] {
    carta_porte: Option<CartaPorte> => "cartaPorte",
    cuit_solicitante: Option<i64> => "cuitSolicitante",
    cuit_titular_planta: Option<i64> => "cuitTitularPlanta",
    nro_ctg: Option<i64> => "nroCTG",
} []);

record!(ConsultarCpeAutomotorDgResponse "ConsultarCPEAutomotorDGResp" [] {
    respuesta: DetalleAutomotorDgRespuesta => "respuesta",
} []);

record!(DetalleAutomotorDgRespuesta "DetalleAutomotorDGRespuesta" [] {
    cabecera: Option<CabeceraRespuesta> => "cabecera",
    origen: Option<OrigenAutomotorDgRespuesta> => "origen",
    intervinientes: Option<IntervinientesAutomotorDgRespuesta> => "intervinientes",
    datos_carga: Option<DatosCargaAutomotorDgRespuesta> => "datosCarga",
    destino: Option<DestinoRespuesta> => "destino",
    destinatario: Option<DestinatarioRespuesta> => "destinatario",
    transporte: Option<TransporteAutomotorDgRespuesta> => "transporte",
    pdf: Option<String> => "pdf",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(OrigenAutomotorDgRespuesta "OrigenAutomotorDGRespuesta" [] {
    es_usuario_industria: bool => "esUsuarioIndustria",
    planta: Option<i32> => "planta",
    planta_observaciones: Option<String> => "plantaObservaciones",
    cuit_titular_planta: Option<i64> => "cuitTitularPlanta",
    domicilio_origen: Option<String> => "domicilioOrigen",
    cuit_origen: Option<i64> => "cuitOrigen",
} []);

record!(IntervinientesAutomotorDgRespuesta "IntervinientesAutomotorDGRespuesta" [] {
    cuit_remitente_comercial: Option<i64> => "cuitRemitenteComercial",
    cuit_mercado_a_termino: Option<i64> => "cuitMercadoATermino",
    cuit_comisionista: Option<i64> => "cuitComisionista",
    cuit_corredor: Option<i64> => "cuitCorredor",
} []);

record!(DatosCargaAutomotorDgRespuesta "DatosCargaAutomotorDGRespuesta" [] {
    cod_grano: Option<i16> => "codGrano",
    cod_derivado_granario: Option<i16> => "codDerivadoGranario",
    peso_bruto: Option<i32> => "pesoBruto",
    peso_tara: Option<i32> => "pesoTara",
    peso_bruto_descarga: Option<i32> => "pesoBrutoDescarga",
    peso_tara_descarga: Option<i32> => "pesoTaraDescarga",
    tipo_embalaje: Option<i16> => "tipoEmbalaje",
    otro_embalaje: Option<String> => "otroEmbalaje",
    unidad_medida: Option<i16> => "unidadMedida",
    cantidad_unidades: Option<i32> => "cantidadUnidades",
    kg_litro_m3: Option<i32> => "kgLitroM3",
    lote: Option<String> => "lote",
    fecha_lote: Option<String> => "fechaLote",
} []);

record!(TransporteAutomotorDgRespuesta "TransporteAutomotorDGRespuesta" [] {
    cuit_transportista: i64 => "cuitTransportista",
    dominio: Vec<String> => "dominio",
    fecha_hora_partida: String => "fechaHoraPartida",
    km_recorrer: i32 => "kmRecorrer",
    cuit_chofer: i64 => "cuitChofer",
    tarifa: Option<crate::FixedDecimal> => "tarifa",
    tarifa_referencia: Option<crate::FixedDecimal> => "tarifaReferencia",
    cuit_pagador_flete: Option<i64> => "cuitPagadorFlete",
    cuit_intermediario_flete: Option<i64> => "cuitIntermediarioFlete",
} []);

record!(ConsultarCpeEmisionDestinoDg "ConsultarCPEEmisionDestinoDGReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarEmisionDestinoDgSolicitud => "solicitud",
} []);

record!(ConsultarEmisionDestinoDgSolicitud "ConsultarEmisionDestinoDGSolicitud" [] {
    carta_porte: Option<CartaPorte> => "cartaPorte",
    cuit_solicitante: Option<i64> => "cuitSolicitante",
    cuit_titular_planta: Option<i64> => "cuitTitularPlanta",
    nro_ctg: Option<i64> => "nroCTG",
} []);

record!(ConsultarCpeEmisionDestinoDgResponse "ConsultarCPEEmisionDestinoDGResp" [] {
    respuesta: DetalleEmisionDestinoDgRespuesta => "respuesta",
} []);

record!(DetalleEmisionDestinoDgRespuesta "DetalleEmisionDestinoDGRespuesta" [] {
    cabecera: Option<CabeceraRespuesta> => "cabecera",
    origen: Option<OrigenEmisionDestinoDgRespuesta> => "origen",
    intervinientes: Option<IntervinientesAutomotorDgRespuesta> => "intervinientes",
    datos_carga: Option<DatosCargaAutomotorDgRespuesta> => "datosCarga",
    destino: Option<DestinoEmisionDestinoRespuesta> => "destino",
    destinatario: Option<DestinatarioRespuesta> => "destinatario",
    transporte: Option<TransporteAutomotorDgRespuesta> => "transporte",
    pdf: Option<String> => "pdf",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(OrigenEmisionDestinoDgRespuesta "OrigenEmisionDestinoDGRespuesta" [] {
    planta: Option<i32> => "planta",
    domicilio_origen: String => "domicilioOrigen",
    cuit_origen: Option<i64> => "cuitOrigen",
} []);

record!(DestinoEmisionDestinoRespuesta "DestinoEmisionDestinoRespuesta" [] {
    cuit: Option<i64> => "cuit",
    planta: Option<i32> => "planta",
    domicilio_destino: Option<String> => "domicilioDestino",
    cuit_titular_planta: Option<i64> => "cuitTitularPlanta",
} []);

record!(ConsultarCpeDuctos "ConsultarCPEDuctosReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarDuctosSolicitud => "solicitud",
} []);

record!(ConsultarDuctosSolicitud "ConsultarDuctosSolicitud" [] {
    carta_porte: Option<CartaPorte> => "cartaPorte",
    cuit_solicitante: Option<i64> => "cuitSolicitante",
    nro_ctg: Option<i64> => "nroCTG",
} []);

record!(ConsultarCpeDuctosResponse "ConsultarCPEDuctosResp" [] {
    respuesta: DetalleDuctosDgRespuesta => "respuesta",
} []);

record!(DetalleDuctosDgRespuesta "DetalleDuctosDGRespuesta" [] {
    cabecera: Option<CabeceraRespuesta> => "cabecera",
    origen: Option<OrigenDuctosDgRespuesta> => "origen",
    intervinientes: Option<IntervinientesDuctosDgRespuesta> => "intervinientes",
    datos_carga: Option<DatosCargaDuctosDgRespuesta> => "datosCarga",
    destino: Option<DestinoDuctosDgRespuesta> => "destino",
    destinatario: Option<DestinatarioRespuesta> => "destinatario",
    pdf: Option<String> => "pdf",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(OrigenDuctosDgRespuesta "OrigenDuctosDGRespuesta" [] {
    es_usuario_industria: bool => "esUsuarioIndustria",
    planta: Option<i32> => "planta",
    cuit_titular_planta: Option<i64> => "cuitTitularPlanta",
    domicilio_origen: String => "domicilioOrigen",
    cuit_origen: Option<i64> => "cuitOrigen",
} []);

record!(IntervinientesDuctosDgRespuesta "IntervinientesDuctosDGRespuesta" [] {
    cuit_remitente_comercial: Option<i64> => "cuitRemitenteComercial",
    cuit_mercado_a_termino: Option<i64> => "cuitMercadoATermino",
    cuit_comisionista: Option<i64> => "cuitComisionista",
    cuit_corredor: Option<i64> => "cuitCorredor",
} []);

record!(DatosCargaDuctosDgRespuesta "DatosCargaDuctosDGRespuesta" [] {
    cod_grano: Option<i32> => "codGrano",
    cod_derivado_granario: Option<i16> => "codDerivadoGranario",
    cosecha: Option<i32> => "cosecha",
    peso_bruto_descarga: Option<i32> => "pesoBrutoDescarga",
    peso_tara_descarga: Option<i32> => "pesoTaraDescarga",
    tipo_embalaje: Option<i32> => "tipoEmbalaje",
    otro_embalaje: Option<String> => "otroEmbalaje",
    unidad_medida: Option<i32> => "unidadMedida",
    peso_bruto: Option<i32> => "pesoBruto",
    lote: Option<String> => "lote",
    fecha_lote: Option<String> => "fechaLote",
} []);

record!(DestinoDuctosDgRespuesta "DestinoDuctosDGRespuesta" [] {
    cuit: Option<i64> => "cuit",
    cod_provincia: Option<i32> => "codProvincia",
    cod_localidad: Option<i32> => "codLocalidad",
    planta: Option<i32> => "planta",
    domicilio_destino: Option<String> => "domicilioDestino",
    fecha_hora_inicio_envio: Option<String> => "fechaHoraInicioEnvio",
    fecha_hora_fin_envio: Option<String> => "fechaHoraFinEnvio",
} []);

record!(NuevoDestinoDestinatarioCpeFerroviaria "NuevoDestinoDestinatarioCPEFerroviariaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: NuevoDestinoDestinatarioFerroviariaSolicitud => "solicitud",
} []);

record!(NuevoDestinoDestinatarioFerroviariaSolicitud "NuevoDestinoDestinatarioFerroviariaSolicitud" [] {
    carta_porte: CartaPorte => "cartaPorte",
    destino: DestinoSolicitud => "destino",
    destinatario: Option<DestinatarioSolicitud> => "destinatario",
    transporte: TransporteFerroviariaModificaSolicitud => "transporte",
} []);

record!(TransporteFerroviariaModificaSolicitud "TransporteFerroviariaModificaSolicitud" [] {
    ramal: Ramal => "ramal",
    fecha_hora_partida_tren: String => "fechaHoraPartidaTren",
    km_recorrer: i32 => "kmRecorrer",
} []);

record!(NuevoDestinoDestinatarioCpeFerroviariaResponse "NuevoDestinoDestinatarioCPEFerroviariaResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(NuevoDestinoDestinatarioCpeFerroviariaDg "NuevoDestinoDestinatarioCPEFerroviariaDGReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: NuevoDestinoDestinatarioFerroviariaDgSolicitud => "solicitud",
} []);

record!(NuevoDestinoDestinatarioFerroviariaDgSolicitud "NuevoDestinoDestinatarioFerroviariaDGSolicitud" [] {
    carta_porte: CartaPorte => "cartaPorte",
    destino: DestinoFerroviariaDgSolicitud => "destino",
    destinatario: Option<DestinatarioSolicitud> => "destinatario",
    transporte: TransporteFerroviariaModificaSolicitud => "transporte",
} []);

record!(NuevoDestinoDestinatarioCpeFerroviariaDgResponse "NuevoDestinoDestinatarioCPEFerroviariaDGResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(NuevoDestinoDestinatarioCpeAutomotorDg "NuevoDestinoDestinatarioCPEAutomotorDGReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: NuevoDestinoDestinatarioAutomotorDgSolicitud => "solicitud",
} []);

record!(NuevoDestinoDestinatarioAutomotorDgSolicitud "NuevoDestinoDestinatarioAutomotorDGSolicitud" [] {
    carta_porte: CartaPorte => "cartaPorte",
    destino: DestinoAutomotorDgSolicitud => "destino",
    destinatario: Option<DestinatarioSolicitud> => "destinatario",
    transporte: TransporteAutomotorModificaDgSolicitud => "transporte",
} []);

record!(DestinoAutomotorDgSolicitud "DestinoAutomotorDGSolicitud" [] {
    cuit: i64 => "cuit",
    planta: Option<i32> => "planta",
    domicilio_destino: DomicilioPuc => "domicilioDestino",
} []);

record!(TransporteAutomotorModificaDgSolicitud "TransporteAutomotorModificaDGSolicitud" [] {
    fecha_hora_partida: String => "fechaHoraPartida",
    km_recorrer: i32 => "kmRecorrer",
} []);

record!(NuevoDestinoDestinatarioCpeAutomotorDgResponse "NuevoDestinoDestinatarioCPEAutomotorDGResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(NuevoDestinoDestinatarioCpeEmisionDestinoDg "NuevoDestinoDestinatarioCPEEmisionDestinoDGReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: NuevoDestinoDestinatarioEmisionDestinoDgSolicitud => "solicitud",
} []);

record!(NuevoDestinoDestinatarioEmisionDestinoDgSolicitud "NuevoDestinoDestinatarioEmisionDestinoDGSolicitud" [] {
    carta_porte: CartaPorte => "cartaPorte",
    cuit_destino: i64 => "cuitDestino",
    destino: DestinoAutomotorDgSolicitud => "destino",
    destinatario: Option<DestinatarioSolicitud> => "destinatario",
    transporte: TransporteAutomotorModificaDgSolicitud => "transporte",
} []);

record!(NuevoDestinoDestinatarioCpeEmisionDestinoDgResponse "NuevoDestinoDestinatarioCPEEmisionDestinoDGResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(RegresoOrigenCpeFerroviaria "RegresoOrigenCPEFerroviariaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: RegresoOrigenFerroviariaSolicitud => "solicitud",
} []);

record!(RegresoOrigenFerroviariaSolicitud "RegresoOrigenFerroviariaSolicitud" [] {
    carta_porte: CartaPorte => "cartaPorte",
    transporte: TransporteFerroviariaModificaSolicitud => "transporte",
} []);

record!(RegresoOrigenCpeFerroviariaResponse "RegresoOrigenCPEFerroviariaResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(DesvioCpeFerroviaria "DesvioCPEFerroviariaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: DesvioFerroviariaSolicitud => "solicitud",
} []);

record!(DesvioFerroviariaSolicitud "DesvioFerroviariaSolicitud" [] {
    cuit_solicitante: Option<i64> => "cuitSolicitante",
    carta_porte: CartaPorte => "cartaPorte",
    destino: DesvioDestinoFerroviariaSolicitud => "destino",
    transporte: TransporteFerroviariaModificaSolicitud => "transporte",
} []);

record!(DesvioDestinoFerroviariaSolicitud "DesvioDestinoFerroviariaSolicitud" [] {
    cuit: i64 => "cuit",
    cod_provincia: i32 => "codProvincia",
    cod_localidad: i32 => "codLocalidad",
    planta: i32 => "planta",
} []);

record!(DesvioCpeFerroviariaResponse "DesvioCPEFerroviariaResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(DesvioCpeFerroviariaDg "DesvioCPEFerroviariaDGReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: DesvioFerroviariaDgSolicitud => "solicitud",
} []);

record!(DesvioFerroviariaDgSolicitud "DesvioFerroviariaDGSolicitud" [] {
    cuit_solicitante: i64 => "cuitSolicitante",
    carta_porte: CartaPorte => "cartaPorte",
    destino: DesvioDestinoFerroviariaDgSolicitud => "destino",
    transporte: TransporteFerroviariaModificaSolicitud => "transporte",
} []);

record!(DesvioDestinoFerroviariaDgSolicitud "DesvioDestinoFerroviariaDGSolicitud" [] {
    cuit: i64 => "cuit",
    planta: i32 => "planta",
    domicilio_destino: DomicilioPuc => "domicilioDestino",
} []);

record!(DesvioCpeFerroviariaDgResponse "DesvioCPEFerroviariaDGResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(DesvioCpeAutomotorDg "DesvioCPEAutomotorDGReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: DesvioAutomotorDgSolicitud => "solicitud",
} []);

record!(DesvioAutomotorDgSolicitud "DesvioAutomotorDGSolicitud" [] {
    cuit_solicitante: i64 => "cuitSolicitante",
    carta_porte: CartaPorte => "cartaPorte",
    destino: DesvioDestinoAutomotorDgSolicitud => "destino",
    transporte: TransporteAutomotorModificaDgSolicitud => "transporte",
} []);

record!(DesvioDestinoAutomotorDgSolicitud "DesvioDestinoAutomotorDGSolicitud" [] {
    cuit: i64 => "cuit",
    planta: Option<i32> => "planta",
    domicilio_destino: DomicilioPuc => "domicilioDestino",
} []);

record!(DesvioCpeAutomotorDgResponse "DesvioCPEAutomotorDGResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(ConfirmacionDefinitivaCpeFerroviaria "ConfirmacionDefinitivaCPEFerroviariaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: ConfirmacionFerroviariaSolicitud => "solicitud",
} []);

record!(ConfirmacionFerroviariaSolicitud "ConfirmacionFerroviariaSolicitud" [] {
    cuit_solicitante: i64 => "cuitSolicitante",
    carta_porte: CartaPorte => "cartaPorte",
    intervinientes: Option<IntervConfirmacionFerroviariaSolicitud> => "intervinientes",
    destinatario: Option<DestinatarioSolicitud> => "destinatario",
    peso_bruto_descarga: i32 => "pesoBrutoDescarga",
    peso_tara_descarga: i32 => "pesoTaraDescarga",
    ramal_descarga: Ramal => "ramalDescarga",
} []);

record!(IntervConfirmacionFerroviariaSolicitud "IntervConfirmacionFerroviariaSolicitud" [] {
    cuit_remitente_comercial_venta_primaria: Option<i64> => "cuitRemitenteComercialVentaPrimaria",
    cuit_remitente_comercial_venta_secundaria: Option<i64> => "cuitRemitenteComercialVentaSecundaria",
    cuit_remitente_comercial_venta_secundaria2: Option<i64> => "cuitRemitenteComercialVentaSecundaria2",
    cuit_corredor_venta_primaria: Option<i64> => "cuitCorredorVentaPrimaria",
    cuit_corredor_venta_secundaria: Option<i64> => "cuitCorredorVentaSecundaria",
    cuit_representante_recibidor: Option<i64> => "cuitRepresentanteRecibidor",
} []);

record!(ConfirmacionDefinitivaCpeFerroviariaResponse "ConfirmacionDefinitivaCPEFerroviariaResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(ConfirmacionDefinitivaCpeFerroviariaDg "ConfirmacionDefinitivaCPEFerroviariaDGReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: ConfirmacionFerroviariaDgSolicitud => "solicitud",
} []);

record!(ConfirmacionFerroviariaDgSolicitud "ConfirmacionFerroviariaDGSolicitud" [] {
    cuit_solicitante: i64 => "cuitSolicitante",
    carta_porte: CartaPorte => "cartaPorte",
    peso_bruto_descarga: i32 => "pesoBrutoDescarga",
    peso_tara_descarga: i32 => "pesoTaraDescarga",
    ramal_descarga: Ramal => "ramalDescarga",
} []);

record!(ConfirmacionDefinitivaCpeFerroviariaDgResponse "ConfirmacionDefinitivaCPEFerroviariaDGResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(ConfirmacionDefinitivaCpeAutomotorDg "ConfirmacionDefinitivaCPEAutomotorDGReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: ConfirmacionAutomotorDgSolicitud => "solicitud",
} []);

record!(ConfirmacionAutomotorDgSolicitud "ConfirmacionAutomotorDGSolicitud" [] {
    cuit_solicitante: i64 => "cuitSolicitante",
    carta_porte: CartaPorte => "cartaPorte",
    peso_bruto_descarga: i32 => "pesoBrutoDescarga",
    peso_tara_descarga: i32 => "pesoTaraDescarga",
} []);

record!(ConfirmacionDefinitivaCpeAutomotorDgResponse "ConfirmacionDefinitivaCPEAutomotorDGResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(ConfirmacionDefinitivaCpeDuctosDg "ConfirmacionDefinitivaCPEDuctosDGReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: ConfirmacionDuctosDgSolicitud => "solicitud",
} []);

record!(ConfirmacionDuctosDgSolicitud "ConfirmacionDuctosDGSolicitud" [] {
    cuit_solicitante: i64 => "cuitSolicitante",
    carta_porte: CartaPorte => "cartaPorte",
    peso_bruto_descarga: i32 => "pesoBrutoDescarga",
} []);

record!(ConfirmacionDefinitivaCpeDuctosDgResponse "ConfirmacionDefinitivaCPEDuctosDGResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(ConsultaCpeFerroviariaPorNroOperativo "ConsultaCPEFerroviariaPorNroOperativoReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultaCpeFerroviariaPorNroOperativoSolicitud => "solicitud",
} []);

record!(ConsultaCpeFerroviariaPorNroOperativoSolicitud "ConsultaCPEFerroviariaPorNroOperativoSolicitud" [] {
    nro_operativo: i64 => "nroOperativo",
} []);

record!(ConsultaCpeFerroviariaPorNroOperativoResponse "ConsultaCPEFerroviariaPorNroOperativoResp" [] {
    respuesta: CartaPorteFerroviariaResumenRespuesta => "respuesta",
} []);

record!(CartaPorteFerroviariaResumenRespuesta "CartaPorteFerroviariaResumenRespuesta" [] {
    fecha: Option<String> => "fecha",
    cuit_transportista: Option<i64> => "cuitTransportista",
    cuit_transportista_tramo2: Option<i64> => "cuitTransportistaTramo2",
    nro_operativo: Option<i64> => "nroOperativo",
    carta_porte: Vec<ConsultaOperativoCpeFerroviariaRespuesta> => "cartaPorte",
    pdf: Option<String> => "pdf",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(ConsultaOperativoCpeFerroviariaRespuesta "ConsultaOperativoCPEFerroviariaRespuesta" [] {
    nro_ctg: Option<i64> => "nroCTG",
    nro_vagon: Option<String> => "nroVagon",
    grano: Option<i64> => "grano",
    nro_precinto: Vec<String> => "nroPrecinto",
    peso_bruto: Option<i64> => "pesoBruto",
    peso_tara: Option<i64> => "pesoTara",
} []);

record!(EditarCpeFerroviaria "EditarCPEFerroviariaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: EditarActivaFerroviariaSolicitud => "solicitud",
} []);

record!(EditarActivaFerroviariaSolicitud "EditarActivaFerroviariaSolicitud" [] {
    nro_ctg: i64 => "nroCTG",
    cuit_destinatario: Option<i64> => "cuitDestinatario",
    cuit_remitente_comercial_venta_primaria: Option<i64> => "cuitRemitenteComercialVentaPrimaria",
    cuit_remitente_comercial_venta_secundaria: Option<i64> => "cuitRemitenteComercialVentaSecundaria",
    cuit_remitente_comercial_venta_secundaria2: Option<i64> => "cuitRemitenteComercialVentaSecundaria2",
    cuit_corredor_venta_primaria: Option<i64> => "cuitCorredorVentaPrimaria",
    cuit_corredor_venta_secundaria: Option<i64> => "cuitCorredorVentaSecundaria",
    cuit_transportista: Option<i64> => "cuitTransportista",
    destino: Option<DestinoSolicitud> => "destino",
    nro_vagon: Option<i32> => "nroVagon",
    peso_bruto: i32 => "pesoBruto",
    cod_grano: i16 => "codGrano",
} []);

record!(EditarCpeFerroviariaResponse "EditarCPEFerroviariaResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(EditarCpedgFerroviaria "EditarCPEDGFerroviariaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: EditarActivaDgFerroviariaSolicitud => "solicitud",
} []);

record!(EditarActivaDgFerroviariaSolicitud "EditarActivaDGFerroviariaSolicitud" [] {
    nro_ctg: i64 => "nroCTG",
    cuit_transportista: Option<i64> => "cuitTransportista",
    cuit_conductor: Option<i64> => "cuitConductor",
    cuit_transportista_tramo2: Option<i64> => "cuitTransportistaTramo2",
    cuit_conductor_tramo2: Option<i64> => "cuitConductorTramo2",
    nro_vagon: Option<i32> => "nroVagon",
    nro_precinto: Vec<String> => "nroPrecinto",
    nro_operativo: i64 => "nroOperativo",
    ramal: Ramal => "ramal",
    cod_grano: Option<i16> => "codGrano",
    cod_derivado_granario: Option<i16> => "codDerivadoGranario",
    unidad_medida: Option<i16> => "unidadMedida",
    tipo_embalaje: Option<i16> => "tipoEmbalaje",
    otro_embalaje: Option<String> => "otroEmbalaje",
    cantidad_unidades: Option<i64> => "cantidadUnidades",
    kg_litro_m3: Option<i64> => "kgLitroM3",
    intervinientes: Option<IntervinientesFerroviariaDgSolicitud> => "intervinientes",
    cuit_destinatario: Option<i64> => "cuitDestinatario",
    destino: Option<DestinoFerroviariaDgSolicitud> => "destino",
    tarifa: Option<crate::FixedDecimal> => "tarifa",
    cuit_pagador_flete: i64 => "cuitPagadorFlete",
    cuit_intermediario_flete: Option<i64> => "cuitIntermediarioFlete",
    km_recorrer: i32 => "kmRecorrer",
    peso_bruto: Option<i32> => "pesoBruto",
    observaciones: Option<String> => "observaciones",
} [] validate_cardinality {
    occurs(nro_precinto, 1..);
});

record!(EditarCpedgFerroviariaResponse "EditarCPEDGFerroviariaResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(EditarCpedgAutomotor "EditarCPEDGAutomotorReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: EditarActivaDgAutomotorSolicitud => "solicitud",
} []);

record!(EditarActivaDgAutomotorSolicitud "EditarActivaDGAutomotorSolicitud" [] {
    nro_ctg: i64 => "nroCTG",
    cuit_transportista: Option<i64> => "cuitTransportista",
    cuit_chofer: Option<i64> => "cuitChofer",
    cod_grano: Option<i16> => "codGrano",
    cod_derivado_granario: Option<i16> => "codDerivadoGranario",
    unidad_medida: Option<i16> => "unidadMedida",
    tipo_embalaje: Option<i16> => "tipoEmbalaje",
    otro_embalaje: Option<String> => "otroEmbalaje",
    cantidad_unidades: Option<i64> => "cantidadUnidades",
    kg_litro_m3: Option<i64> => "kgLitroM3",
    intervinientes: Option<IntervinientesAutomotorDgSolicitud> => "intervinientes",
    destino: Option<DestinoAutomotorDgSolicitud> => "destino",
    cuit_destinatario: Option<i64> => "cuitDestinatario",
    tarifa: Option<crate::FixedDecimal> => "tarifa",
    cuit_pagador_flete: i64 => "cuitPagadorFlete",
    cuit_intermediario_flete: Option<i64> => "cuitIntermediarioFlete",
    km_recorrer: i32 => "kmRecorrer",
    peso_bruto: Option<i32> => "pesoBruto",
    dominio: Vec<String> => "dominio",
    observaciones: Option<String> => "observaciones",
} []);

record!(IntervinientesAutomotorDgSolicitud "IntervinientesAutomotorDGSolicitud" [] {
    cuit_remitente_comercial: Option<i64> => "cuitRemitenteComercial",
    cuit_mercado_a_termino: Option<i64> => "cuitMercadoATermino",
    cuit_comisionista: Option<i64> => "cuitComisionista",
    cuit_corredor: Option<i64> => "cuitCorredor",
} []);

record!(EditarCpedgAutomotorResponse "EditarCPEDGAutomotorResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(EditarCpedgDuctos "EditarCPEDGDuctosReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: EditarActivaDgDuctosSolicitud => "solicitud",
} []);

record!(EditarActivaDgDuctosSolicitud "EditarActivaDGDuctosSolicitud" [] {
    nro_ctg: i64 => "nroCTG",
    cod_grano: Option<i16> => "codGrano",
    cod_derivado_granario: Option<i16> => "codDerivadoGranario",
    unidad_medida: Option<i16> => "unidadMedida",
    tipo_embalaje: Option<i16> => "tipoEmbalaje",
    intervinientes: Option<IntervinientesDuctosDgModificacionActivaSolicitud> => "intervinientes",
    cuit_destinatario: Option<i64> => "cuitDestinatario",
    observaciones: Option<String> => "observaciones",
} []);

record!(IntervinientesDuctosDgModificacionActivaSolicitud "IntervinientesDuctosDGModificacionActivaSolicitud" [] {
    cuit_remitente_comercial: Option<i64> => "cuitRemitenteComercial",
    cuit_mercado_a_termino: Option<i64> => "cuitMercadoATermino",
    cuit_comisionista: Option<i64> => "cuitComisionista",
    cuit_corredor: Option<i64> => "cuitCorredor",
} []);

record!(EditarCpedgDuctosResponse "EditarCPEDGDuctosResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(EditarCpeConfirmadaFerroviaria "EditarCPEConfirmadaFerroviariaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: EditarCpeConfirmadaFerroviariaSolicitud => "solicitud",
} []);

record!(EditarCpeConfirmadaFerroviariaSolicitud "EditarCPEConfirmadaFerroviariaSolicitud" [] {
    nro_ctg: i64 => "nroCTG",
    intervinientes: IntervEditarConfirmadaFerroviariaSolicitud => "intervinientes",
} []);

record!(IntervEditarConfirmadaFerroviariaSolicitud "IntervEditarConfirmadaFerroviariaSolicitud" [] {
    cuit_corredor_venta_primaria: Option<i64> => "cuitCorredorVentaPrimaria",
    cuit_corredor_venta_secundaria: Option<i64> => "cuitCorredorVentaSecundaria",
    cuit_remitente_comercial_venta_primaria: Option<i64> => "cuitRemitenteComercialVentaPrimaria",
    cuit_remitente_comercial_venta_secundaria: Option<i64> => "cuitRemitenteComercialVentaSecundaria",
    cuit_remitente_comercial_productor: Option<i64> => "cuitRemitenteComercialProductor",
} []);

record!(EditarCpeConfirmadaFerroviariaResponse "EditarCPEConfirmadaFerroviariaResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(AutorizarCpeAutomotor "AutorizarCPEAutomotorReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: AutorizarAutomotorSolicitud => "solicitud",
} []);

record!(AutorizarAutomotorSolicitud "AutorizarAutomotorSolicitud" [] {
    cabecera: CabeceraAutomotorSolicitud => "cabecera",
    origen: OrigenAutomotorSolicitud => "origen",
    corresponde_retiro_productor: bool => "correspondeRetiroProductor",
    es_solicitante_campo: bool => "esSolicitanteCampo",
    retiro_productor: Option<RetiroProductorSolicitud> => "retiroProductor",
    intervinientes: Option<IntervinientesSolicitud> => "intervinientes",
    datos_carga: DatosCargaAutomotorSolicitud => "datosCarga",
    destino: DestinoSolicitud => "destino",
    destinatario: DestinatarioSolicitud => "destinatario",
    transporte: TransporteAutomotorSolicitud => "transporte",
    observaciones: Option<String> => "observaciones",
} []);

record!(CabeceraAutomotorSolicitud "CabeceraAutomotorSolicitud" [] {
    tipo_cp: i16 => "tipoCP",
    cuit_solicitante: i64 => "cuitSolicitante",
    sucursal: i32 => "sucursal",
    nro_orden: i32 => "nroOrden",
} []);

record!(OrigenAutomotorSolicitud "OrigenAutomotorSolicitud" [] {
    operador: Option<OrigenOperadorAutomotorSolicitud> => "operador",
    productor: Option<OrigenProductorAutomotorSolicitud> => "productor",
} []);

record!(OrigenOperadorAutomotorSolicitud "OrigenOperadorAutomotorSolicitud" [] {
    cod_provincia: i32 => "codProvincia",
    cod_localidad: i32 => "codLocalidad",
    planta: i32 => "planta",
} []);

record!(OrigenProductorAutomotorSolicitud "OrigenProductorAutomotorSolicitud" [] {
    cod_provincia: i32 => "codProvincia",
    cod_localidad: i32 => "codLocalidad",
    nro_renspa: Option<String> => "nroRenspa",
    coordenadas_gps: Option<CoordenadasGpsSolicitud> => "coordenadasGPS",
} []);

record!(CoordenadasGpsSolicitud "CoordenadasGPSSolicitud" [] {
    latitud: Gms => "latitud",
    longitud: Gms => "longitud",
    ubicacion_georeferencial: Option<String> => "ubicacionGeoreferencial",
} []);

record!(Gms "GMS" [] {
    grados: String => "grados",
    minutos: String => "minutos",
    segundos: String => "segundos",
} []);

record!(DatosCargaAutomotorSolicitud "DatosCargaAutomotorSolicitud" [] {
    cod_grano: i16 => "codGrano",
    cosecha: i16 => "cosecha",
    semilla: Option<Semilla> => "semilla",
    peso_bruto: i32 => "pesoBruto",
    peso_tara: i32 => "pesoTara",
} []);

record!(Semilla "Semilla" [] {
    presentacion_inase: i32 => "presentacionInase",
    categoria_semilla: i32 => "categoriaSemilla",
    variedad_semilla: Option<i32> => "variedadSemilla",
} []);

record!(TransporteAutomotorSolicitud "TransporteAutomotorSolicitud" [] {
    cuit_transportista: i64 => "cuitTransportista",
    dominio: Vec<String> => "dominio",
    fecha_hora_partida: String => "fechaHoraPartida",
    km_recorrer: i32 => "kmRecorrer",
    codigo_turno: Option<String> => "codigoTurno",
    cuit_chofer: i64 => "cuitChofer",
    tarifa: Option<crate::FixedDecimal> => "tarifa",
    cuit_pagador_flete: i64 => "cuitPagadorFlete",
    cuit_intermediario_flete: Option<i64> => "cuitIntermediarioFlete",
    mercaderia_fumigada: bool => "mercaderiaFumigada",
} [] validate_cardinality {
    occurs(dominio, 1..);
});

record!(AutorizarCpeAutomotorResponse "AutorizarCPEAutomotorResp" [] {
    respuesta: DetalleAutomotorRespuesta => "respuesta",
} []);

record!(DetalleAutomotorRespuesta "DetalleAutomotorRespuesta" [] {
    cabecera: Option<CabeceraRespuesta> => "cabecera",
    origen: Option<OrigenAutomotorRespuesta> => "origen",
    corresponde_retiro_productor: Option<bool> => "correspondeRetiroProductor",
    retiro_productor: Option<RetiroProductorRespuesta> => "retiroProductor",
    intervinientes: Option<IntervinientesAutomotorRespuesta> => "intervinientes",
    datos_carga: Option<DatosCargaAutomotorRespuesta> => "datosCarga",
    destino: Option<DestinoRespuesta> => "destino",
    destinatario: Option<DestinatarioRespuesta> => "destinatario",
    transporte: Option<TransporteAutomotorRespuesta> => "transporte",
    pdf: Option<String> => "pdf",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(OrigenAutomotorRespuesta "OrigenAutomotorRespuesta" [] {
    cuit: Option<i64> => "cuit",
    cod_provincia: Option<i32> => "codProvincia",
    cod_localidad: Option<i32> => "codLocalidad",
    nro_renspa: Option<String> => "nroRenspa",
    domicilio: Option<String> => "domicilio",
    planta: Option<i32> => "planta",
    planta_afip: Option<String> => "plantaAFIP",
    coordenadas_gps: Option<CoordenadasGpsRespuesta> => "coordenadasGPS",
} []);

record!(CoordenadasGpsRespuesta "CoordenadasGPSRespuesta" [] {
    latitud: Option<String> => "latitud",
    longitud: Option<String> => "longitud",
    ubicacion_georeferencial: Option<String> => "ubicacionGeoreferencial",
} []);

record!(IntervinientesAutomotorRespuesta "IntervinientesAutomotorRespuesta" [] {
    cuit_remitente_comercial_venta_primaria: Option<i64> => "cuitRemitenteComercialVentaPrimaria",
    cuit_remitente_comercial_venta_secundaria: Option<i64> => "cuitRemitenteComercialVentaSecundaria",
    cuit_remitente_comercial_venta_secundaria2: Option<i64> => "cuitRemitenteComercialVentaSecundaria2",
    cuit_mercado_a_termino: Option<i64> => "cuitMercadoATermino",
    cuit_corredor_venta_primaria: Option<i64> => "cuitCorredorVentaPrimaria",
    cuit_corredor_venta_secundaria: Option<i64> => "cuitCorredorVentaSecundaria",
    cuit_representante_entregador: Option<i64> => "cuitRepresentanteEntregador",
    cuit_representante_recibidor: Option<i64> => "cuitRepresentanteRecibidor",
} []);

record!(DatosCargaAutomotorRespuesta "DatosCargaAutomotorRespuesta" [] {
    cod_grano: Option<i32> => "codGrano",
    semilla: Option<Semilla> => "semilla",
    peso_bruto: Option<i32> => "pesoBruto",
    peso_tara: Option<i32> => "pesoTara",
    cosecha: Option<i32> => "cosecha",
    peso_bruto_descarga: Option<i32> => "pesoBrutoDescarga",
    peso_tara_descarga: Option<i32> => "pesoTaraDescarga",
    tipo_embalaje: Option<i32> => "tipoEmbalaje",
    otro_embalaje: Option<String> => "otroEmbalaje",
    unidad_medida: Option<i32> => "unidadMedida",
    cantidad_unidades: Option<i64> => "cantidadUnidades",
    kg_litro_m3: Option<i64> => "kgLitroM3",
    lote: Option<String> => "lote",
} []);

record!(TransporteAutomotorRespuesta "TransporteAutomotorRespuesta" [] {
    cuit_transportista: Option<i64> => "cuitTransportista",
    dominio: Vec<String> => "dominio",
    fecha_hora_partida: Option<String> => "fechaHoraPartida",
    km_recorrer: Option<i32> => "kmRecorrer",
    codigo_turno: Option<String> => "codigoTurno",
    cuit_chofer: Option<i64> => "cuitChofer",
    tarifa_referencia: Option<crate::FixedDecimal> => "tarifaReferencia",
    tarifa: Option<crate::FixedDecimal> => "tarifa",
    cuit_pagador_flete: Option<i64> => "cuitPagadorFlete",
    cuit_intermediario_flete: Option<i64> => "cuitIntermediarioFlete",
    mercaderia_fumigada: Option<bool> => "mercaderiaFumigada",
} []);

record!(AutorizarCpeAutomotorDg "AutorizarCPEAutomotorDGReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: AutorizarAutomotorDgSolicitud => "solicitud",
} []);

record!(AutorizarAutomotorDgSolicitud "AutorizarAutomotorDGSolicitud" [] {
    cabecera: CabeceraAutomotorDgSolicitud => "cabecera",
    origen: OrigenAutomotorDgSolicitud => "origen",
    intervinientes: Option<IntervinientesAutomotorDgSolicitud> => "intervinientes",
    datos_carga: DatosCargaAutomotorDgSolicitud => "datosCarga",
    destino: DestinoAutomotorDgSolicitud => "destino",
    destinatario: DestinatarioSolicitud => "destinatario",
    transporte: TransporteAutomotorDgSolicitud => "transporte",
    observaciones: Option<String> => "observaciones",
} []);

record!(CabeceraAutomotorDgSolicitud "CabeceraAutomotorDGSolicitud" [] {
    tipo_cp: i16 => "tipoCP",
    sucursal: i32 => "sucursal",
    nro_orden: i32 => "nroOrden",
} []);

record!(OrigenAutomotorDgSolicitud "OrigenAutomotorDGSolicitud" [] {
    es_usuario_industria: bool => "esUsuarioIndustria",
    planta: Option<i32> => "planta",
    cuit_titular_planta: Option<i64> => "cuitTitularPlanta",
    domicilio_origen: DomicilioPuc => "domicilioOrigen",
} []);

record!(DatosCargaAutomotorDgSolicitud "DatosCargaAutomotorDGSolicitud" [] {
    cod_grano: i16 => "codGrano",
    cod_derivado_granario: i16 => "codDerivadoGranario",
    peso_bruto: i32 => "pesoBruto",
    peso_tara: i32 => "pesoTara",
    tipo_embalaje: i16 => "tipoEmbalaje",
    otro_embalaje: Option<String> => "otroEmbalaje",
    unidad_medida: i16 => "unidadMedida",
    cantidad_unidades: Option<i64> => "cantidadUnidades",
    kg_litro_m3: Option<i64> => "kgLitroM3",
    lote: Option<String> => "lote",
    fecha_lote: Option<String> => "fechaLote",
} []);

record!(TransporteAutomotorDgSolicitud "TransporteAutomotorDGSolicitud" [] {
    cuit_transportista: i64 => "cuitTransportista",
    dominio: Vec<String> => "dominio",
    fecha_hora_partida: String => "fechaHoraPartida",
    km_recorrer: i32 => "kmRecorrer",
    cuit_chofer: i64 => "cuitChofer",
    tarifa: Option<crate::FixedDecimal> => "tarifa",
    cuit_pagador_flete: i64 => "cuitPagadorFlete",
    cuit_intermediario_flete: Option<i64> => "cuitIntermediarioFlete",
} [] validate_cardinality {
    occurs(dominio, 1..);
});

record!(AutorizarCpeAutomotorDgResponse "AutorizarCPEAutomotorDGResp" [] {
    respuesta: DetalleAutomotorDgRespuesta => "respuesta",
} []);

record!(AutorizarCpeDuctosDg "AutorizarCPEDuctosDGReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: AutorizarDuctosDgSolicitud => "solicitud",
} []);

record!(AutorizarDuctosDgSolicitud "AutorizarDuctosDGSolicitud" [] {
    cabecera: CabeceraDuctosDgSolicitud => "cabecera",
    origen: OrigenDuctosDgSolicitud => "origen",
    intervinientes: IntervinientesDuctosDgSolicitud => "intervinientes",
    datos_carga: DatosCargaDuctosDgSolicitud => "datosCarga",
    destino: DestinoDuctosDgSolicitud => "destino",
    destinatario: DestinatarioSolicitud => "destinatario",
    observaciones: Option<String> => "observaciones",
} []);

record!(CabeceraDuctosDgSolicitud "CabeceraDuctosDGSolicitud" [] {
    sucursal: i32 => "sucursal",
    nro_orden: i32 => "nroOrden",
} []);

record!(OrigenDuctosDgSolicitud "OrigenDuctosDGSolicitud" [] {
    es_usuario_industria: bool => "esUsuarioIndustria",
    planta: i32 => "planta",
    cuit_titular_planta: Option<i64> => "cuitTitularPlanta",
    domicilio_origen: DomicilioPuc => "domicilioOrigen",
} []);

record!(IntervinientesDuctosDgSolicitud "IntervinientesDuctosDGSolicitud" [] {
    cuit_remitente_comercial: Option<i64> => "cuitRemitenteComercial",
    cuit_mercado_a_termino: Option<i64> => "cuitMercadoATermino",
    cuit_comisionista: Option<i64> => "cuitComisionista",
    cuit_corredor: Option<i64> => "cuitCorredor",
} []);

record!(DatosCargaDuctosDgSolicitud "DatosCargaDuctosDGSolicitud" [] {
    cod_grano: i16 => "codGrano",
    cod_derivado_granario: i16 => "codDerivadoGranario",
    peso_bruto: i32 => "pesoBruto",
    tipo_embalaje: i16 => "tipoEmbalaje",
    otro_embalaje: Option<String> => "otroEmbalaje",
    unidad_medida: i16 => "unidadMedida",
    lote: Option<String> => "lote",
    fecha_lote: Option<String> => "fechaLote",
} []);

record!(DestinoDuctosDgSolicitud "DestinoDuctosDGSolicitud" [] {
    cuit: i64 => "cuit",
    planta: i32 => "planta",
    domicilio_destino: DomicilioPuc => "domicilioDestino",
    fecha_hora_inicio_envio: String => "fechaHoraInicioEnvio",
    fecha_hora_fin_envio: String => "fechaHoraFinEnvio",
} []);

record!(AutorizarCpeDuctosDgResponse "AutorizarCPEDuctosDGResp" [] {
    respuesta: DetalleDuctosDgRespuesta => "respuesta",
} []);

record!(AutorizarCpeEmisionDestinoDg "AutorizarCPEEmisionDestinoDGReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: AutorizarEmisionDestinoDgSolicitud => "solicitud",
} []);

record!(AutorizarEmisionDestinoDgSolicitud "AutorizarEmisionDestinoDGSolicitud" [] {
    cabecera: CabeceraAutomotorDgSolicitud => "cabecera",
    origen: OrigenEmisionDestinoDgSolicitud => "origen",
    intervinientes: Option<IntervinientesAutomotorDgSolicitud> => "intervinientes",
    datos_carga: DatosCargaAutomotorDgSolicitud => "datosCarga",
    destino: DestinoEmisionDestinoDgSolicitud => "destino",
    destinatario: DestinatarioSolicitud => "destinatario",
    transporte: TransporteAutomotorDgSolicitud => "transporte",
    observaciones: Option<String> => "observaciones",
} []);

record!(OrigenEmisionDestinoDgSolicitud "OrigenEmisionDestinoDGSolicitud" [] {
    cuit_origen: i64 => "cuitOrigen",
    planta: i32 => "planta",
    domicilio_origen: DomicilioPuc => "domicilioOrigen",
} []);

record!(DestinoEmisionDestinoDgSolicitud "DestinoEmisionDestinoDGSolicitud" [] {
    cuit: i64 => "cuit",
    planta: i32 => "planta",
    domicilio_destino: DomicilioPuc => "domicilioDestino",
} []);

record!(AutorizarCpeEmisionDestinoDgResponse "AutorizarCPEEmisionDestinoDGResp" [] {
    respuesta: DetalleEmisionDestinoDgRespuesta => "respuesta",
} []);

record!(ConsultarCpeAutomotor "ConsultarCPEAutomotorReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarAutomotorSolicitud => "solicitud",
} []);

record!(ConsultarAutomotorSolicitud "ConsultarAutomotorSolicitud" [] {
    cuit_solicitante: Option<i64> => "cuitSolicitante",
    carta_porte: Option<CartaPorte> => "cartaPorte",
    nro_ctg: Option<i64> => "nroCTG",
} []);

record!(ConsultarCpeAutomotorResponse "ConsultarCPEAutomotorResp" [] {
    respuesta: DetalleAutomotorRespuesta => "respuesta",
} []);

record!(NuevoDestinoDestinatarioCpeAutomotor "NuevoDestinoDestinatarioCPEAutomotorReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: NuevoDestinoDestinatarioAutomotorSolicitud => "solicitud",
} []);

record!(NuevoDestinoDestinatarioAutomotorSolicitud "NuevoDestinoDestinatarioAutomotorSolicitud" [] {
    carta_porte: CartaPorte => "cartaPorte",
    destino: DestinoSolicitud => "destino",
    destinatario: Option<DestinatarioSolicitud> => "destinatario",
    transporte: TransporteAutomotorModificaSolicitud => "transporte",
} []);

record!(TransporteAutomotorModificaSolicitud "TransporteAutomotorModificaSolicitud" [] {
    fecha_hora_partida: String => "fechaHoraPartida",
    km_recorrer: i32 => "kmRecorrer",
    codigo_turno: Option<String> => "codigoTurno",
} []);

record!(NuevoDestinoDestinatarioCpeAutomotorResponse "NuevoDestinoDestinatarioCPEAutomotorResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(RegresoOrigenCpeAutomotor "RegresoOrigenCPEAutomotorReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: RegresoOrigenAutomotorSolicitud => "solicitud",
} []);

record!(RegresoOrigenAutomotorSolicitud "RegresoOrigenAutomotorSolicitud" [] {
    carta_porte: CartaPorte => "cartaPorte",
    transporte: TransporteAutomotorModificaSolicitud => "transporte",
} []);

record!(RegresoOrigenCpeAutomotorResponse "RegresoOrigenCPEAutomotorResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(RegresoOrigenCpeAutomotorDg "RegresoOrigenCPEAutomotorDGReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: RegresoOrigenAutomotorDgSolicitud => "solicitud",
} []);

record!(RegresoOrigenAutomotorDgSolicitud "RegresoOrigenAutomotorDGSolicitud" [] {
    carta_porte: CartaPorte => "cartaPorte",
    transporte: TransporteAutomotorModificaDgSolicitud => "transporte",
    planta: Option<i32> => "planta",
    domicilio_destino: Option<DomicilioPuc> => "domicilioDestino",
    cuit_destinatario: Option<i64> => "cuitDestinatario",
} []);

record!(RegresoOrigenCpeAutomotorDgResponse "RegresoOrigenCPEAutomotorDGResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(RegresoOrigenCpeFerroviariaDg "RegresoOrigenCPEFerroviariaDGReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: RegresoOrigenFerroviariaDgSolicitud => "solicitud",
} []);

record!(RegresoOrigenFerroviariaDgSolicitud "RegresoOrigenFerroviariaDGSolicitud" [] {
    carta_porte: CartaPorte => "cartaPorte",
    transporte: TransporteFerroviariaModificaSolicitud => "transporte",
    planta: Option<i32> => "planta",
    domicilio_destino: Option<DomicilioPuc> => "domicilioDestino",
    cuit_destinatario: i64 => "cuitDestinatario",
} []);

record!(RegresoOrigenCpeFerroviariaDgResponse "RegresoOrigenCPEFerroviariaDGResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(RegresoOrigenCpeEmisionDestinoDg "RegresoOrigenCPEEmisionDestinoDGReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: RegresoOrigenEmisionDestinoDgSolicitud => "solicitud",
} []);

record!(RegresoOrigenEmisionDestinoDgSolicitud "RegresoOrigenEmisionDestinoDGSolicitud" [] {
    carta_porte: CartaPorte => "cartaPorte",
    cuit_destino: i64 => "cuitDestino",
    transporte: TransporteAutomotorModificaDgSolicitud => "transporte",
    planta: Option<i32> => "planta",
} []);

record!(RegresoOrigenCpeEmisionDestinoDgResponse "RegresoOrigenCPEEmisionDestinoDGResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(DesvioCpeAutomotor "DesvioCPEAutomotorReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: DesvioAutomotorSolicitud => "solicitud",
} []);

record!(DesvioAutomotorSolicitud "DesvioAutomotorSolicitud" [] {
    cuit_solicitante: i64 => "cuitSolicitante",
    carta_porte: CartaPorte => "cartaPorte",
    destino: DesvioDestinoAutomotorSolicitud => "destino",
    transporte: TransporteAutomotorModificaSolicitud => "transporte",
} []);

record!(DesvioDestinoAutomotorSolicitud "DesvioDestinoAutomotorSolicitud" [] {
    cuit: i64 => "cuit",
    cod_provincia: i32 => "codProvincia",
    cod_localidad: i32 => "codLocalidad",
    planta: i32 => "planta",
    es_destino_campo: bool => "esDestinoCampo",
} []);

record!(DesvioCpeAutomotorResponse "DesvioCPEAutomotorResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(ConfirmacionDefinitivaCpeAutomotor "ConfirmacionDefinitivaCPEAutomotorReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: ConfirmacionAutomotorSolicitud => "solicitud",
} []);

record!(ConfirmacionAutomotorSolicitud "ConfirmacionAutomotorSolicitud" [] {
    cuit_solicitante: i64 => "cuitSolicitante",
    carta_porte: CartaPorte => "cartaPorte",
    intervinientes: Option<IntervConfirmacionAutomotorSolicitud> => "intervinientes",
    peso_bruto_descarga: i32 => "pesoBrutoDescarga",
    peso_tara_descarga: i32 => "pesoTaraDescarga",
} []);

record!(IntervConfirmacionAutomotorSolicitud "IntervConfirmacionAutomotorSolicitud" [] {
    cuit_representante_recibidor: Option<i64> => "cuitRepresentanteRecibidor",
} []);

record!(ConfirmacionDefinitivaCpeAutomotorResponse "ConfirmacionDefinitivaCPEAutomotorResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(EditarCpeAutomotor "EditarCPEAutomotorReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: EditarActivaAutomotorSolicitud => "solicitud",
} []);

record!(EditarActivaAutomotorSolicitud "EditarActivaAutomotorSolicitud" [] {
    nro_ctg: i64 => "nroCTG",
    cuit_remitente_comercial_venta_primaria: Option<i64> => "cuitRemitenteComercialVentaPrimaria",
    cuit_remitente_comercial_venta_secundaria: Option<i64> => "cuitRemitenteComercialVentaSecundaria",
    cuit_remitente_comercial_venta_secundaria2: Option<i64> => "cuitRemitenteComercialVentaSecundaria2",
    cuit_corredor_venta_primaria: Option<i64> => "cuitCorredorVentaPrimaria",
    cuit_corredor_venta_secundaria: Option<i64> => "cuitCorredorVentaSecundaria",
    cuit_destinatario: i64 => "cuitDestinatario",
    cuit_chofer: i64 => "cuitChofer",
    cuit_transportista: i64 => "cuitTransportista",
    destino: DestinoSolicitud => "destino",
    cosecha: Option<i16> => "cosecha",
    peso_bruto: i32 => "pesoBruto",
    cod_grano: i16 => "codGrano",
    dominio: Vec<String> => "dominio",
    km_recorrer: Option<i32> => "kmRecorrer",
    tarifa: Option<crate::FixedDecimal> => "tarifa",
    observaciones: Option<String> => "observaciones",
} []);

record!(EditarCpeAutomotorResponse "EditarCPEAutomotorResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(EditarCpeConfirmadaAutomotor "EditarCPEConfirmadaAutomotorReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: EditarCpeConfirmadaAutomotorSolicitud => "solicitud",
} []);

record!(EditarCpeConfirmadaAutomotorSolicitud "EditarCPEConfirmadaAutomotorSolicitud" [] {
    nro_ctg: i64 => "nroCTG",
    intervinientes: IntervEditarConfirmadaAutomotorSolicitud => "intervinientes",
} []);

record!(IntervEditarConfirmadaAutomotorSolicitud "IntervEditarConfirmadaAutomotorSolicitud" [] {
    cuit_corredor_venta_primaria: Option<i64> => "cuitCorredorVentaPrimaria",
    cuit_corredor_venta_secundaria: Option<i64> => "cuitCorredorVentaSecundaria",
    cuit_remitente_comercial_venta_primaria: Option<i64> => "cuitRemitenteComercialVentaPrimaria",
    cuit_remitente_comercial_venta_secundaria: Option<i64> => "cuitRemitenteComercialVentaSecundaria",
    cuit_remitente_comercial_productor: Option<i64> => "cuitRemitenteComercialProductor",
} []);

record!(EditarCpeConfirmadaAutomotorResponse "EditarCPEConfirmadaAutomotorResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(EditarCpedgConfirmadaAutomotor "EditarCPEConfirmadaAutomotorDgReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: EditarCpeConfirmadaAutomotorDgSolicitud => "solicitud",
} []);

record!(EditarCpeConfirmadaAutomotorDgSolicitud "EditarCPEConfirmadaAutomotorDgSolicitud" [] {
    nro_ctg: i64 => "nroCTG",
    intervinientes: Option<IntervEditarConfirmadaAutomotorDgSolicitud> => "intervinientes",
    observaciones: Option<String> => "observaciones",
} []);

record!(IntervEditarConfirmadaAutomotorDgSolicitud "IntervEditarConfirmadaAutomotorDgSolicitud" [] {
    cuit_remitente_comercial: Option<i64> => "cuitRemitenteComercial",
    cuit_comisionista: Option<i64> => "cuitComisionista",
    cuit_corredor: Option<i64> => "cuitCorredor",
} []);

record!(EditarCpedgConfirmadaAutomotorResponse "EditarCPEConfirmadaAutomotorDgResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(EditarCpedgConfirmadaFerroviaria "EditarCPEConfirmadaFerroviariaDgReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: EditarCpeConfirmadaFerroviariaDgSolicitud => "solicitud",
} []);

record!(EditarCpeConfirmadaFerroviariaDgSolicitud "EditarCPEConfirmadaFerroviariaDgSolicitud" [] {
    nro_ctg: i64 => "nroCTG",
    intervinientes: Option<IntervEditarConfirmadaFerroviariaDgSolicitud> => "intervinientes",
    observaciones: Option<String> => "observaciones",
} []);

record!(IntervEditarConfirmadaFerroviariaDgSolicitud "IntervEditarConfirmadaFerroviariaDgSolicitud" [] {
    cuit_remitente_comercial: Option<i64> => "cuitRemitenteComercial",
    cuit_comisionista: Option<i64> => "cuitComisionista",
    cuit_corredor: Option<i64> => "cuitCorredor",
} []);

record!(EditarCpedgConfirmadaFerroviariaResponse "EditarCPEConfirmadaFerroviariaDgResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(EditarCpeConfirmadaDuctos "EditarCPEConfirmadaDuctosReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: EditarCpeConfirmadaDuctosSolicitud => "solicitud",
} []);

record!(EditarCpeConfirmadaDuctosSolicitud "EditarCPEConfirmadaDuctosSolicitud" [] {
    nro_ctg: i64 => "nroCTG",
    intervinientes: Option<IntervEditarConfirmadaAutomotorDgSolicitud> => "intervinientes",
    observaciones: Option<String> => "observaciones",
} []);

record!(EditarCpeConfirmadaDuctosResponse "EditarCPEConfirmadaDuctosResp" [] {
    respuesta: CartaPorteRespuesta => "respuesta",
} []);

record!(ConsultarRenspa "ConsultarRenspaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    cuit: i64 => "cuit",
    cod_provincia: i32 => "codProvincia",
} []);

record!(ConsultarRenspaResponse "ConsultarRenspaRes" [] {
    respuesta: ConsultarRenspaRespuesta => "respuesta",
} []);

record!(ConsultarRenspaRespuesta "ConsultarRenspaRespuesta" [] {
    renspa: Vec<Renspa> => "renspa",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(Renspa "Renspa" [] {
    nro_renspa: String => "nroRenspa",
    descripcion: String => "descripcion",
} []);

operation!(Dummy => DummyResponse, "dummy", "", "DummyResp", "https://serviciosjava.afip.gob.ar/wscpe/dummy", false, false);
operation!(ConsultarProvincias => ConsultarProvinciasResponse, "consultarProvincias", "m:ConsultarProvinciasReq", "ConsultarProvinciasResp", "https://serviciosjava.afip.gob.ar/wscpe/consultarProvincias", true, false);
operation!(ConsultarCategoriasSemillas => ConsultarCategoriasSemillasResponse, "consultarCategoriasSemillas", "m:ConsultarCategoriasSemillasReq", "ConsultarCategoriasSemillasResp", "https://serviciosjava.afip.gob.ar/wscpe/consultarCategoriasSemillas", true, false);
operation!(ConsultarVariedadesSemillas => ConsultarVariedadesSemillasResponse, "consultarVariedadesSemillas", "m:ConsultarVariedadesSemillasReq", "ConsultarVariedadesSemillasResp", "https://serviciosjava.afip.gob.ar/wscpe/consultarVariedadesSemillas", true, false);
operation!(ConsultarCpedgPendienteActivacion => ConsultarCpedgPendienteActivacionResponse, "consultarCPEDGPendienteActivacion", "m:ConsultarCPEDGPendienteActivacionReq", "ConsultarCPEDGPendienteActivacionResp", "https://serviciosjava.afip.gob.ar/wscpe/consultarCPEDGPendienteActivacion", true, false);
operation!(ConsultarCpeEmitidasDestinoDgPendientesActivacion => ConsultarCpeEmitidasDestinoDgPendientesActivacionResponse, "consultarCPEEmitidasDestinoDGPendientesActivacion", "m:ConsultarCPEEmitidasDestinoDGPendientesActivacionReq", "ConsultarCPEEmitidasDestinoDGPendientesActivacionResp", "https://serviciosjava.afip.gob.ar/wscpe/consultarCPEEmitidasDestinoDGPendientesActivacion", true, false);
operation!(ConsultarTiposEmbalaje => ConsultarTiposEmbalajeResponse, "consultarTiposEmbalaje", "m:ConsultarTiposEmbalajeReq", "ConsultarTiposEmbalajeResp", "https://serviciosjava.afip.gob.ar/wscpe/consultarTiposEmbalaje", true, false);
operation!(ConsultarUnidadesMedida => ConsultarUnidadesMedidaResponse, "consultarUnidadesMedida", "m:ConsultarUnidadesMedidaReq", "ConsultarUnidadesMedidaResp", "https://serviciosjava.afip.gob.ar/wscpe/consultarUnidadesMedida", true, false);
operation!(ConsultarDerivadosGranarios => ConsultarDerivadosGranariosResponse, "consultarDerivadosGranarios", "m:ConsultarDerivadosGranariosReq", "ConsultarDerivadosGranariosResp", "https://serviciosjava.afip.gob.ar/wscpe/consultarDerivadosGranarios", true, false);
operation!(ConsultarLocalidadesPorProvincia => ConsultarLocalidadesPorProvinciaResponse, "consultarLocalidadesPorProvincia", "m:ConsultarLocalidadesPorProvinciaReq", "ConsultarLocalidadesPorProvinciaResp", "https://serviciosjava.afip.gob.ar/wscpe/consultarLocalidadesPorProvincia", true, false);
operation!(ConsultarDomiciliosPorCuit => ConsultarDomiciliosPorCuitResponse, "consultarDomiciliosPorCUIT", "m:ConsultarDomiciliosPorCUITReq", "ConsultarDomiciliosPorCUITResp", "https://serviciosjava.afip.gob.ar/wscpe/consultarDomiciliosPorCUIT", true, false);
operation!(ConsultarLocalidadesProductor => ConsultarLocalidadesProductorResponse, "consultarLocalidadesProductor", "m:ConsultarLocalidadesProductorReq", "ConsultarLocalidadesProductorResp", "https://serviciosjava.afip.gob.ar/wscpe/consultarLocalidadesProductor", true, false);
operation!(ConsultarTiposGrano => ConsultarTiposGranoResponse, "consultarTiposGrano", "m:ConsultarTiposGranoReq", "ConsultarTiposGranoResp", "https://serviciosjava.afip.gob.ar/wscpe/consultarTiposGrano", true, false);
operation!(ConsultarUltNroOrden => ConsultarUltNroOrdenResponse, "consultarUltNroOrden", "m:ConsultarUltNroOrdenReq", "ConsultarUltNroOrdenResp", "https://serviciosjava.afip.gob.ar/wscpe/consultarUltNroOrden", true, false);
operation!(InformarContingencia => InformarContingenciaResponse, "informarContingencia", "m:InformarContingenciaReq", "InformarContingenciaResp", "https://serviciosjava.afip.gob.ar/wscpe/informarContingencia", true, true);
operation!(InformarContingenciaEmisionDestinoDg => InformarContingenciaEmisionDestinoDgResponse, "informarContingenciaEmisionDestinoDG", "m:InformarContingenciaEmisionDestinoDGReq", "InformarContingenciaEmisionDestinoDGResp", "https://serviciosjava.afip.gob.ar/wscpe/informarContingenciaEmisionDestinoDG", true, true);
operation!(AnularCpe => AnularCpeResponse, "anularCPE", "m:AnularCPEReq", "AnularCPEResp", "https://serviciosjava.afip.gob.ar/wscpe/anularCPE", true, true);
operation!(AnularCpeEmisionDestinoDg => AnularCpeEmisionDestinoDgResponse, "anularCPEEmisionDestinoDG", "m:AnularCPEEmisionDestinoDGReq", "AnularCPEEmisionDestinoDGResp", "https://serviciosjava.afip.gob.ar/wscpe/anularCPEEmisionDestinoDG", true, true);
operation!(ConfirmarArriboCpe => ConfirmarArriboCpeResponse, "confirmarArriboCPE", "m:ConfirmarArriboCPEReq", "ConfirmarArriboCPEResp", "https://serviciosjava.afip.gob.ar/wscpe/confirmarArriboCPE", true, true);
operation!(RechazoCpe => RechazoCpeResponse, "rechazoCPE", "m:RechazoCPEReq", "RechazoCPEResp", "https://serviciosjava.afip.gob.ar/wscpe/rechazoCPE", true, true);
operation!(DescargadoDestinoCpe => DescargadoDestinoCpeResponse, "descargadoDestinoCPE", "m:DescargadoDestinoCPEReq", "DescargadoDestinoCPEResp", "https://serviciosjava.afip.gob.ar/wscpe/descargadoDestinoCPE", true, true);
operation!(DescargadoDestinoCpeEmisionDestinoDg => DescargadoDestinoCpeEmisionDestinoDgResponse, "descargadoDestinoCPEEmisionDestinoDG", "m:DescargadoDestinoCPEEmisionDestinoDGReq", "DescargadoDestinoCPEEmisionDestinoDGResp", "https://serviciosjava.afip.gob.ar/wscpe/descargadoDestinoCPEEmisionDestinoDG", true, true);
operation!(AceptarEmisionDg => AceptarEmisionDgResponse, "aceptarEmisionDG", "m:AceptarEmisionDGReq", "AceptarEmisionDGResp", "https://serviciosjava.afip.gob.ar/wscpe/aceptarEmisionDG", true, true);
operation!(RechazarEmisionDg => RechazarEmisionDgResponse, "rechazarEmisionDG", "m:RechazarEmisionDGReq", "RechazarEmisionDGResp", "https://serviciosjava.afip.gob.ar/wscpe/rechazarEmisionDG", true, true);
operation!(AceptarEmisionDestinoDg => AceptarEmisionDestinoDgResponse, "aceptarEmisionDestinoDG", "m:AceptarEmisionDestinoDGReq", "AceptarEmisionDestinoDGResp", "https://serviciosjava.afip.gob.ar/wscpe/aceptarEmisionDestinoDG", true, true);
operation!(RechazarEmisionDestinoDg => RechazarEmisionDestinoDgResponse, "rechazarEmisionDestinoDG", "m:RechazarEmisionDestinoDGReq", "RechazarEmisionDestinoDGResp", "https://serviciosjava.afip.gob.ar/wscpe/rechazarEmisionDestinoDG", true, true);
operation!(ConsultarCpePorDestino => ConsultarCpePorDestinoResponse, "consultarCPEPorDestino", "m:ConsultarCPEPorDestinoReq", "ConsultarCPEPorDestinoResp", "https://serviciosjava.afip.gob.ar/wscpe/consultarCPEPorDestino", true, false);
operation!(ConsultarCpepPendientesDeResolucion => ConsultarCpepPendientesDeResolucionResponse, "consultarCPEPPendientesDeResolucion", "m:ConsultarCPEPPendientesDeResolucionReq", "ConsultarCPEPPendientesDeResolucionResp", "https://serviciosjava.afip.gob.ar/wscpe/consultarCPEPPendientesDeResolucion", true, false);
operation!(CerrarContingenciaCpe => CerrarContingenciaCpeResponse, "cerrarContingenciaCPE", "m:CerrarContingenciaCPEReq", "CerrarContingenciaCPEResp", "https://serviciosjava.afip.gob.ar/wscpe/cerrarContingenciaCPE", true, true);
operation!(CerrarContingenciaCpeEmisionDestinoDg => CerrarContingenciaCpeEmisionDestinoDgResponse, "cerrarContingenciaCPEEmisionDestinoDG", "m:CerrarContingenciaCPEEmisionDestinoDGReq", "CerrarContingenciaCPEEmisionDestinoDGResp", "https://serviciosjava.afip.gob.ar/wscpe/cerrarContingenciaCPEEmisionDestinoDG", true, true);
operation!(ConsultarPlantas => ConsultarPlantasResponse, "consultarPlantas", "m:ConsultarPlantasReq", "ConsultarPlantasResp", "https://serviciosjava.afip.gob.ar/wscpe/consultarPlantas", true, false);
operation!(ConsultarPlantasDg => ConsultarPlantasDgResponse, "consultarPlantasDG", "m:ConsultarPlantasDGReq", "ConsultarPlantasDGResp", "https://serviciosjava.afip.gob.ar/wscpe/consultarPlantasDG", true, false);
operation!(AutorizarCpeFerroviaria => AutorizarCpeFerroviariaResponse, "autorizarCPEFerroviaria", "m:AutorizarCPEFerroviariaReq", "AutorizarCPEFerroviariaResp", "https://serviciosjava.afip.gob.ar/wscpe/autorizarCPEFerroviaria", true, true);
operation!(AutorizarCpeFerroviariaDg => AutorizarCpeFerroviariaDgResponse, "autorizarCPEFerroviariaDG", "m:AutorizarCPEFerroviariaDGReq", "AutorizarCPEFerroviariaDGResp", "https://serviciosjava.afip.gob.ar/wscpe/autorizarCPEFerroviariaDG", true, true);
operation!(ConsultarCpeFerroviaria => ConsultarCpeFerroviariaResponse, "consultarCPEFerroviaria", "m:ConsultarCPEFerroviariaReq", "ConsultarCPEFerroviariaResp", "https://serviciosjava.afip.gob.ar/wscpe/consultarCPEFerroviaria", true, false);
operation!(ConsultarCpeFerroviariaDg => ConsultarCpeFerroviariaDgResponse, "consultarCPEFerroviariaDG", "m:ConsultarCPEFerroviariaDGReq", "ConsultarCPEFerroviariaDGResp", "https://serviciosjava.afip.gob.ar/wscpe/consultarCPEFerroviariaDG", true, false);
operation!(ConsultarCpeAutomotorDg => ConsultarCpeAutomotorDgResponse, "consultarCPEAutomotorDG", "m:ConsultarCPEAutomotorDGReq", "ConsultarCPEAutomotorDGResp", "https://serviciosjava.afip.gob.ar/wscpe/consultarCPEAutomotorDG", true, false);
operation!(ConsultarCpeEmisionDestinoDg => ConsultarCpeEmisionDestinoDgResponse, "consultarCPEEmisionDestinoDG", "m:ConsultarCPEEmisionDestinoDGReq", "ConsultarCPEEmisionDestinoDGResp", "https://serviciosjava.afip.gob.ar/wscpe/consultarCPEEmisionDestinoDG", true, false);
operation!(ConsultarCpeDuctos => ConsultarCpeDuctosResponse, "consultarCPEDuctos", "m:ConsultarCPEDuctosReq", "ConsultarCPEDuctosResp", "https://serviciosjava.afip.gob.ar/wscpe/consultarCPEDuctos", true, false);
operation!(NuevoDestinoDestinatarioCpeFerroviaria => NuevoDestinoDestinatarioCpeFerroviariaResponse, "nuevoDestinoDestinatarioCPEFerroviaria", "m:NuevoDestinoDestinatarioCPEFerroviariaReq", "NuevoDestinoDestinatarioCPEFerroviariaResp", "https://serviciosjava.afip.gob.ar/wscpe/nuevoDestinoDestinatarioCPEFerroviaria", true, true);
operation!(NuevoDestinoDestinatarioCpeFerroviariaDg => NuevoDestinoDestinatarioCpeFerroviariaDgResponse, "nuevoDestinoDestinatarioCPEFerroviariaDG", "m:NuevoDestinoDestinatarioCPEFerroviariaDGReq", "NuevoDestinoDestinatarioCPEFerroviariaDGResp", "https://serviciosjava.afip.gob.ar/wscpe/nuevoDestinoDestinatarioCPEFerroviariaDG", true, true);
operation!(NuevoDestinoDestinatarioCpeAutomotorDg => NuevoDestinoDestinatarioCpeAutomotorDgResponse, "nuevoDestinoDestinatarioCPEAutomotorDG", "m:NuevoDestinoDestinatarioCPEAutomotorDGReq", "NuevoDestinoDestinatarioCPEAutomotorDGResp", "https://serviciosjava.afip.gob.ar/wscpe/nuevoDestinoDestinatarioCPEAutomotorDG", true, true);
operation!(NuevoDestinoDestinatarioCpeEmisionDestinoDg => NuevoDestinoDestinatarioCpeEmisionDestinoDgResponse, "nuevoDestinoDestinatarioCPEEmisionDestinoDG", "m:NuevoDestinoDestinatarioCPEEmisionDestinoDGReq", "NuevoDestinoDestinatarioCPEEmisionDestinoDGResp", "https://serviciosjava.afip.gob.ar/wscpe/nuevoDestinoDestinatarioCPEEmisionDestinoDG", true, true);
operation!(RegresoOrigenCpeFerroviaria => RegresoOrigenCpeFerroviariaResponse, "regresoOrigenCPEFerroviaria", "m:RegresoOrigenCPEFerroviariaReq", "RegresoOrigenCPEFerroviariaResp", "https://serviciosjava.afip.gob.ar/wscpe/regresoOrigenCPEFerroviaria", true, true);
operation!(DesvioCpeFerroviaria => DesvioCpeFerroviariaResponse, "desvioCPEFerroviaria", "m:DesvioCPEFerroviariaReq", "DesvioCPEFerroviariaResp", "https://serviciosjava.afip.gob.ar/wscpe/desvioCPEFerroviaria", true, true);
operation!(DesvioCpeFerroviariaDg => DesvioCpeFerroviariaDgResponse, "desvioCPEFerroviariaDG", "m:DesvioCPEFerroviariaDGReq", "DesvioCPEFerroviariaDGResp", "https://serviciosjava.afip.gob.ar/wscpe/desvioCPEFerroviariaDG", true, true);
operation!(DesvioCpeAutomotorDg => DesvioCpeAutomotorDgResponse, "desvioCPEAutomotorDG", "m:DesvioCPEAutomotorDGReq", "DesvioCPEAutomotorDGResp", "https://serviciosjava.afip.gob.ar/wscpe/desvioCPEAutomotorDG", true, true);
operation!(ConfirmacionDefinitivaCpeFerroviaria => ConfirmacionDefinitivaCpeFerroviariaResponse, "confirmacionDefinitivaCPEFerroviaria", "m:ConfirmacionDefinitivaCPEFerroviariaReq", "ConfirmacionDefinitivaCPEFerroviariaResp", "https://serviciosjava.afip.gob.ar/wscpe/confirmacionDefinitivaCPEFerroviaria", true, true);
operation!(ConfirmacionDefinitivaCpeFerroviariaDg => ConfirmacionDefinitivaCpeFerroviariaDgResponse, "confirmacionDefinitivaCPEFerroviariaDG", "m:ConfirmacionDefinitivaCPEFerroviariaDGReq", "ConfirmacionDefinitivaCPEFerroviariaDGResp", "https://serviciosjava.afip.gob.ar/wscpe/confirmacionDefinitivaCPEFerroviariaDG", true, true);
operation!(ConfirmacionDefinitivaCpeAutomotorDg => ConfirmacionDefinitivaCpeAutomotorDgResponse, "confirmacionDefinitivaCPEAutomotorDG", "m:ConfirmacionDefinitivaCPEAutomotorDGReq", "ConfirmacionDefinitivaCPEAutomotorDGResp", "https://serviciosjava.afip.gob.ar/wscpe/confirmacionDefinitivaCPEAutomotorDG", true, true);
operation!(ConfirmacionDefinitivaCpeDuctosDg => ConfirmacionDefinitivaCpeDuctosDgResponse, "confirmacionDefinitivaCPEDuctosDG", "m:ConfirmacionDefinitivaCPEDuctosDGReq", "ConfirmacionDefinitivaCPEDuctosDGResp", "https://serviciosjava.afip.gob.ar/wscpe/confirmacionDefinitivaCPEDuctosDG", true, true);
operation!(ConsultaCpeFerroviariaPorNroOperativo => ConsultaCpeFerroviariaPorNroOperativoResponse, "consultaCPEFerroviariaPorNroOperativo", "m:ConsultaCPEFerroviariaPorNroOperativoReq", "ConsultaCPEFerroviariaPorNroOperativoResp", "https://serviciosjava.afip.gob.ar/wscpe/consultaCPEFerroviariaPorNroOperativo", true, false);
operation!(EditarCpeFerroviaria => EditarCpeFerroviariaResponse, "editarCPEFerroviaria", "m:EditarCPEFerroviariaReq", "EditarCPEFerroviariaResp", "https://serviciosjava.afip.gob.ar/wscpe/editarCPEFerroviaria", true, true);
operation!(EditarCpedgFerroviaria => EditarCpedgFerroviariaResponse, "editarCPEDGFerroviaria", "m:EditarCPEDGFerroviariaReq", "EditarCPEDGFerroviariaResp", "https://serviciosjava.afip.gob.ar/wscpe/editarCPEDGFerroviaria", true, true);
operation!(EditarCpedgAutomotor => EditarCpedgAutomotorResponse, "editarCPEDGAutomotor", "m:EditarCPEDGAutomotorReq", "EditarCPEDGAutomotorResp", "https://serviciosjava.afip.gob.ar/wscpe/editarCPEDGAutomotor", true, true);
operation!(EditarCpedgDuctos => EditarCpedgDuctosResponse, "editarCPEDGDuctos", "m:EditarCPEDGDuctosReq", "EditarCPEDGDuctosResp", "https://serviciosjava.afip.gob.ar/wscpe/editarCPEDGDuctos", true, true);
operation!(EditarCpeConfirmadaFerroviaria => EditarCpeConfirmadaFerroviariaResponse, "editarCPEConfirmadaFerroviaria", "m:EditarCPEConfirmadaFerroviariaReq", "EditarCPEConfirmadaFerroviariaResp", "https://serviciosjava.afip.gob.ar/wscpe/editarCPEConfirmadaFerroviaria", true, true);
operation!(AutorizarCpeAutomotor => AutorizarCpeAutomotorResponse, "autorizarCPEAutomotor", "m:AutorizarCPEAutomotorReq", "AutorizarCPEAutomotorResp", "https://serviciosjava.afip.gob.ar/wscpe/autorizarCPEAutomotor", true, true);
operation!(AutorizarCpeAutomotorDg => AutorizarCpeAutomotorDgResponse, "autorizarCPEAutomotorDG", "m:AutorizarCPEAutomotorDGReq", "AutorizarCPEAutomotorDGResp", "https://serviciosjava.afip.gob.ar/wscpe/autorizarCPEAutomotorDG", true, true);
operation!(AutorizarCpeDuctosDg => AutorizarCpeDuctosDgResponse, "autorizarCPEDuctosDG", "m:AutorizarCPEDuctosDGReq", "AutorizarCPEDuctosDGResp", "https://serviciosjava.afip.gob.ar/wscpe/autorizarCPEDuctosDG", true, true);
operation!(AutorizarCpeEmisionDestinoDg => AutorizarCpeEmisionDestinoDgResponse, "autorizarCPEEmisionDestinoDG", "m:AutorizarCPEEmisionDestinoDGReq", "AutorizarCPEEmisionDestinoDGResp", "https://serviciosjava.afip.gob.ar/wscpe/autorizarCPEEmisionDestinoDG", true, true);
operation!(ConsultarCpeAutomotor => ConsultarCpeAutomotorResponse, "consultarCPEAutomotor", "m:ConsultarCPEAutomotorReq", "ConsultarCPEAutomotorResp", "https://serviciosjava.afip.gob.ar/wscpe/consultarCPEAutomotor", true, false);
operation!(NuevoDestinoDestinatarioCpeAutomotor => NuevoDestinoDestinatarioCpeAutomotorResponse, "nuevoDestinoDestinatarioCPEAutomotor", "m:NuevoDestinoDestinatarioCPEAutomotorReq", "NuevoDestinoDestinatarioCPEAutomotorResp", "https://serviciosjava.afip.gob.ar/wscpe/nuevoDestinoDestinatarioCPEAutomotor", true, true);
operation!(RegresoOrigenCpeAutomotor => RegresoOrigenCpeAutomotorResponse, "regresoOrigenCPEAutomotor", "m:RegresoOrigenCPEAutomotorReq", "RegresoOrigenCPEAutomotorResp", "https://serviciosjava.afip.gob.ar/wscpe/regresoOrigenCPEAutomotor", true, true);
operation!(RegresoOrigenCpeAutomotorDg => RegresoOrigenCpeAutomotorDgResponse, "regresoOrigenCPEAutomotorDG", "m:RegresoOrigenCPEAutomotorDGReq", "RegresoOrigenCPEAutomotorDGResp", "https://serviciosjava.afip.gob.ar/wscpe/regresoOrigenCPEAutomotorDG", true, true);
operation!(RegresoOrigenCpeFerroviariaDg => RegresoOrigenCpeFerroviariaDgResponse, "regresoOrigenCPEFerroviariaDG", "m:RegresoOrigenCPEFerroviariaDGReq", "RegresoOrigenCPEFerroviariaDGResp", "https://serviciosjava.afip.gob.ar/wscpe/regresoOrigenCPEFerroviariaDG", true, true);
operation!(RegresoOrigenCpeEmisionDestinoDg => RegresoOrigenCpeEmisionDestinoDgResponse, "regresoOrigenCPEEmisionDestinoDG", "m:RegresoOrigenCPEEmisionDestinoDGReq", "RegresoOrigenCPEEmisionDestinoDGResp", "https://serviciosjava.afip.gob.ar/wscpe/regresoOrigenCPEEmisionDestinoDG", true, true);
operation!(DesvioCpeAutomotor => DesvioCpeAutomotorResponse, "desvioCPEAutomotor", "m:DesvioCPEAutomotorReq", "DesvioCPEAutomotorResp", "https://serviciosjava.afip.gob.ar/wscpe/desvioCPEAutomotor", true, true);
operation!(ConfirmacionDefinitivaCpeAutomotor => ConfirmacionDefinitivaCpeAutomotorResponse, "confirmacionDefinitivaCPEAutomotor", "m:ConfirmacionDefinitivaCPEAutomotorReq", "ConfirmacionDefinitivaCPEAutomotorResp", "https://serviciosjava.afip.gob.ar/wscpe/confirmacionDefinitivaCPEAutomotor", true, true);
operation!(EditarCpeAutomotor => EditarCpeAutomotorResponse, "editarCPEAutomotor", "m:EditarCPEAutomotorReq", "EditarCPEAutomotorResp", "https://serviciosjava.afip.gob.ar/wscpe/editarCPEAutomotor", true, true);
operation!(EditarCpeConfirmadaAutomotor => EditarCpeConfirmadaAutomotorResponse, "editarCPEConfirmadaAutomotor", "m:EditarCPEConfirmadaAutomotorReq", "EditarCPEConfirmadaAutomotorResp", "https://serviciosjava.afip.gob.ar/wscpe/editarCPEConfirmadaAutomotor", true, true);
operation!(EditarCpedgConfirmadaAutomotor => EditarCpedgConfirmadaAutomotorResponse, "editarCPEDGConfirmadaAutomotor", "m:EditarCPEConfirmadaAutomotorDgReq", "EditarCPEConfirmadaAutomotorDgResp", "https://serviciosjava.afip.gob.ar/wscpe/editarCPEDGConfirmadaAutomotor", true, true);
operation!(EditarCpedgConfirmadaFerroviaria => EditarCpedgConfirmadaFerroviariaResponse, "editarCPEDGConfirmadaFerroviaria", "m:EditarCPEConfirmadaFerroviariaDgReq", "EditarCPEConfirmadaFerroviariaDgResp", "https://serviciosjava.afip.gob.ar/wscpe/editarCPEDGConfirmadaFerroviaria", true, true);
operation!(EditarCpeConfirmadaDuctos => EditarCpeConfirmadaDuctosResponse, "editarCPEConfirmadaDuctos", "m:EditarCPEConfirmadaDuctosReq", "EditarCPEConfirmadaDuctosResp", "https://serviciosjava.afip.gob.ar/wscpe/editarCPEConfirmadaDuctos", true, true);
operation!(ConsultarRenspa => ConsultarRenspaResponse, "consultarRenspa", "m:ConsultarRenspaReq", "ConsultarRenspaRes", "https://serviciosjava.afip.gob.ar/wscpe/consultarRenspa", true, false);
