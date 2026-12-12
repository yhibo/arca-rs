//! Typed wscec requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wscec",
    namespace: "http://ar.gov.afip.wscec/CECService/",
    sandbox: "https://fwshomo.afip.gov.ar/wscec/CECService",
    production: "https://serviciosjava.afip.gob.ar/wscec/CECService",
    ticket: "",
    extra_namespaces: "",
    soap12: false,
};

record!(Dummy "dummy" [] {

} []);

record!(DummyResponse "dummyResponse" [] {
    return_value: ReturnDummyResponseType => "return",
} []);

record!(ReturnDummyResponseType "returnDummyResponseType" [] {
    appserver: String => "appserver",
    authserver: String => "authserver",
    dbserver: String => "dbserver",
} []);

record!(ObtenerConsultas "obtenerConsultasRequest" ["autenticacion" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "autenticacion" => "close"] {
    filtro: FiltroType => "filtro",
    pagina: i16 => "pagina",
} []);

record!(FiltroType "FiltroType" [] {
    cuit: Option<i64> => "cuit",
    fecha_desde: Option<String> => "fechaDesde",
    fecha_hasta: Option<String> => "fechaHasta",
} []);

record!(ObtenerConsultasResponse "obtenerConsultasResponse" [] {
    obtener_consultas_return: ObtenerConsultasReturnType => "obtenerConsultasReturn",
} []);

record!(ObtenerConsultasReturnType "ObtenerConsultasReturnType" [] {
    consultas: Option<ArrayConsultasRealizadasType> => "consultas",
    pagina: Option<i16> => "pagina",
    hay_mas: Option<String> => "hayMas",
    errores: Option<ArrayErroresType> => "errores",
    errores_formato: Option<ArrayErroresFormatoType> => "erroresFormato",
} []);

record!(ArrayConsultasRealizadasType "ArrayConsultasRealizadasType" [] {
    consulta: Vec<DatosConsultaType> => "consulta",
} [] validate_cardinality {
    occurs(consulta, 1..);
});

record!(DatosConsultaType "DatosConsultaType" [] {
    codigo_consulta: i64 => "codigoConsulta",
    fecha_consulta: String => "fechaConsulta",
    cuit: i64 => "cuit",
    estado: String => "estado",
    periodo_desde: i32 => "periodoDesde",
    periodo_hasta: i32 => "periodoHasta",
} []);

record!(ArrayErroresType "ArrayErroresType" [] {
    error: Vec<CodigoDescripcionType> => "error",
} [] validate_cardinality {
    occurs(error, 1..);
});

record!(CodigoDescripcionType "CodigoDescripcionType" [] {
    codigo: i16 => "codigo",
    descripcion: String => "descripcion",
} []);

record!(ArrayErroresFormatoType "ArrayErroresFormatoType" [] {
    error_formato: Vec<CodigoDescripcionStringType> => "errorFormato",
} [] validate_cardinality {
    occurs(error_formato, 1..);
});

record!(CodigoDescripcionStringType "CodigoDescripcionStringType" [] {
    codigo: String => "codigo",
    descripcion: String => "descripcion",
} []);

record!(ConsultarComprobantesExpoInscripcion "consultarComprobantesExpoInscripcionRequest" ["autenticacion" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "autenticacion" => "close"] {
    cuit: i64 => "cuit",
    pagina: i16 => "pagina",
} []);

record!(ConsultarComprobantesExpoInscripcionResponse "consultarComprobantesExpoInscripcionResponse" [] {
    consultar_comprobantes_expo_return: ConsultarComprobantesExpoReturnType => "consultarComprobantesExpoReturn",
} []);

record!(ConsultarComprobantesExpoReturnType "ConsultarComprobantesExpoReturnType" [] {
    datos_consulta: Option<DatosConsultaType> => "datosConsulta",
    comprobantes_exportacion: Option<ArrayComprobantesExportacionType> => "comprobantesExportacion",
    pagina: Option<i16> => "pagina",
    hay_mas: String => "hayMas",
    errores: Option<ArrayErroresType> => "errores",
    errores_formato: Option<ArrayErroresFormatoType> => "erroresFormato",
} []);

record!(ArrayComprobantesExportacionType "ArrayComprobantesExportacionType" [] {
    comprobante_exportacion: Vec<ComprobanteExportacionType> => "comprobanteExportacion",
} [] validate_cardinality {
    occurs(comprobante_exportacion, 1..);
});

record!(ComprobanteExportacionType "ComprobanteExportacionType" [] {
    punto_venta: i32 => "puntoVenta",
    tipo_comprobante: i16 => "tipoComprobante",
    numero: i64 => "numero",
    tipo_exportacion: i16 => "tipoExportacion",
    destino: Option<i16> => "destino",
    fecha: String => "fecha",
    cliente: String => "cliente",
    cuit_pais: Option<i64> => "cuitPais",
    clave_tributaria_destino: Option<String> => "claveTributariaDestino",
    moneda: String => "moneda",
    cotizacion_moneda: crate::FixedDecimal => "cotizacionMoneda",
    importe_total: crate::FixedDecimal => "importeTotal",
    comprobantes_asociados: Option<ArrayComprobanteAsociadoType> => "comprobantesAsociados",
    cae: Option<i64> => "cae",
    fecha_vencimiento: Option<String> => "fechaVencimiento",
    items: ArrayItemType => "items",
} []);

record!(ArrayComprobanteAsociadoType "ArrayComprobanteAsociadoType" [] {
    comprobante_asociado: Vec<ComprobanteAsociadoType> => "comprobanteAsociado",
} [] validate_cardinality {
    occurs(comprobante_asociado, 1..);
});

record!(ComprobanteAsociadoType "ComprobanteAsociadoType" [] {
    tipo_cbte: i16 => "tipoCbte",
    punto_venta: i32 => "puntoVenta",
    numero: i64 => "numero",
    cuit_emisor: i64 => "cuitEmisor",
} []);

record!(ArrayItemType "ArrayItemType" [] {
    item_comprobante_exportacion: Vec<ItemComprobanteExportacionType> => "itemComprobanteExportacion",
} [] validate_cardinality {
    occurs(item_comprobante_exportacion, 1..);
});

record!(ItemComprobanteExportacionType "ItemComprobanteExportacionType" [] {
    descripcion_producto: String => "descripcionProducto",
    total_item: crate::FixedDecimal => "totalItem",
} []);

record!(ConsultarComprobantesExpoPeriodo "consultarComprobantesExpoPeriodoRequest" ["autenticacion" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "autenticacion" => "close"] {
    cuit: i64 => "cuit",
    periodo: i32 => "periodo",
    pagina: i16 => "pagina",
} []);

record!(ConsultarComprobantesExpoPeriodoResponse "consultarComprobantesExpoPeriodoResponse" [] {
    consultar_comprobantes_expo_return: ConsultarComprobantesExpoReturnType => "consultarComprobantesExpoReturn",
} []);

record!(ConsultarComprobantesExpoCodigoConsulta "consultarComprobantesExpoCodigoConsultaRequest" ["autenticacion" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "autenticacion" => "close"] {
    codigo_consulta: i64 => "codigoConsulta",
    pagina: i16 => "pagina",
} []);

record!(ConsultarComprobantesExpoCodigoConsultaResponse "consultarComprobantesExpoCodigoConsultaResponse" [] {
    consultar_comprobantes_expo_return: ConsultarComprobantesExpoReturnType => "consultarComprobantesExpoReturn",
} []);

operation!(Dummy => DummyResponse, "dummy", "", "dummyResponse", "http://ar.gov.afip.wscec/CECService/dummy", false, false);
operation!(ObtenerConsultas => ObtenerConsultasResponse, "obtenerConsultas", "m:obtenerConsultasRequest", "obtenerConsultasResponse", "http://ar.gov.afip.wscec/CECService/obtenerConsultas", true, false);
operation!(ConsultarComprobantesExpoInscripcion => ConsultarComprobantesExpoInscripcionResponse, "consultarComprobantesExpoInscripcion", "m:consultarComprobantesExpoInscripcionRequest", "consultarComprobantesExpoInscripcionResponse", "http://ar.gov.afip.wscec/CECService/consultarComprobantesExpoInscripcion", true, false);
operation!(ConsultarComprobantesExpoPeriodo => ConsultarComprobantesExpoPeriodoResponse, "consultarComprobantesExpoPeriodo", "m:consultarComprobantesExpoPeriodoRequest", "consultarComprobantesExpoPeriodoResponse", "http://ar.gov.afip.wscec/CECService/consultarComprobantesExpoPeriodo", true, false);
operation!(ConsultarComprobantesExpoCodigoConsulta => ConsultarComprobantesExpoCodigoConsultaResponse, "consultarComprobantesExpoCodigoConsulta", "m:consultarComprobantesExpoCodigoConsultaRequest", "consultarComprobantesExpoCodigoConsultaResponse", "http://ar.gov.afip.wscec/CECService/consultarComprobantesExpoCodigoConsulta", true, false);
