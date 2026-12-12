//! Typed wsmtxca requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wsmtxca",
    namespace: "http://impl.service.wsmtxca.afip.gov.ar/service/",
    sandbox: "https://fwshomo.afip.gov.ar/wsmtxca/services/MTXCAService",
    production: "https://serviciosjava.afip.gov.ar/wsmtxca/services/MTXCAService",
    ticket: "wsmtxca",
    extra_namespaces: "",
    soap12: false,
};

record!(Dummy "dummy" [] {

} []);

record!(DummyResponse "dummyResponse" [] {
    appserver: String => "appserver",
    authserver: String => "authserver",
    dbserver: String => "dbserver",
} []);

record!(AutorizarComprobante "autorizarComprobanteRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    comprobante_cae_request: ComprobanteType => "comprobanteCAERequest",
} []);

record!(ComprobanteType "ComprobanteType" [] {
    codigo_tipo_comprobante: i16 => "codigoTipoComprobante",
    numero_punto_venta: i32 => "numeroPuntoVenta",
    numero_comprobante: i64 => "numeroComprobante",
    fecha_emision: Option<String> => "fechaEmision",
    codigo_tipo_autorizacion: Option<String> => "codigoTipoAutorizacion",
    codigo_autorizacion: Option<i64> => "codigoAutorizacion",
    fecha_vencimiento: Option<String> => "fechaVencimiento",
    codigo_tipo_documento: Option<i16> => "codigoTipoDocumento",
    numero_documento: Option<i64> => "numeroDocumento",
    condicion_iva_receptor: Option<i16> => "condicionIVAReceptor",
    importe_gravado: Option<crate::FixedDecimal> => "importeGravado",
    importe_no_gravado: Option<crate::FixedDecimal> => "importeNoGravado",
    importe_exento: Option<crate::FixedDecimal> => "importeExento",
    importe_subtotal: crate::FixedDecimal => "importeSubtotal",
    importe_otros_tributos: Option<crate::FixedDecimal> => "importeOtrosTributos",
    importe_total: crate::FixedDecimal => "importeTotal",
    codigo_moneda: String => "codigoMoneda",
    cotizacion_moneda: Option<crate::FixedDecimal> => "cotizacionMoneda",
    cancela_en_misma_moneda_extranjera: Option<String> => "cancelaEnMismaMonedaExtranjera",
    observaciones: Option<String> => "observaciones",
    codigo_concepto: i16 => "codigoConcepto",
    fecha_servicio_desde: Option<String> => "fechaServicioDesde",
    fecha_servicio_hasta: Option<String> => "fechaServicioHasta",
    fecha_vencimiento_pago: Option<String> => "fechaVencimientoPago",
    fecha_hora_gen: Option<String> => "fechaHoraGen",
    array_comprobantes_asociados: Option<ArrayComprobantesAsociadosType> => "arrayComprobantesAsociados",
    periodo_comprobantes_asociados: Option<PeriodoComprobantesAsociadosType> => "periodoComprobantesAsociados",
    array_otros_tributos: Option<ArrayOtrosTributosType> => "arrayOtrosTributos",
    array_items: ArrayItemsType => "arrayItems",
    array_subtotales_iva: Option<ArraySubtotalesIvaType> => "arraySubtotalesIVA",
    array_datos_adicionales: Option<ArrayDatosAdicionalesType> => "arrayDatosAdicionales",
    array_compradores: Option<ArrayCompradoresType> => "arrayCompradores",
    array_actividades: Option<ArrayActividadesType> => "arrayActividades",
} []);

record!(ArrayComprobantesAsociadosType "ArrayComprobantesAsociadosType" [] {
    comprobante_asociado: Vec<ComprobanteAsociadoType> => "comprobanteAsociado",
} [] validate_cardinality {
    occurs(comprobante_asociado, 1..);
});

record!(ComprobanteAsociadoType "ComprobanteAsociadoType" [] {
    codigo_tipo_comprobante: i16 => "codigoTipoComprobante",
    numero_punto_venta: i32 => "numeroPuntoVenta",
    numero_comprobante: i64 => "numeroComprobante",
    cuit: Option<i64> => "cuit",
    fecha_emision: Option<String> => "fechaEmision",
} []);

record!(PeriodoComprobantesAsociadosType "PeriodoComprobantesAsociadosType" [] {
    fecha_desde: String => "fechaDesde",
    fecha_hasta: String => "fechaHasta",
} []);

record!(ArrayOtrosTributosType "ArrayOtrosTributosType" [] {
    otro_tributo: Vec<OtroTributoType> => "otroTributo",
} [] validate_cardinality {
    occurs(otro_tributo, 1..);
});

record!(OtroTributoType "OtroTributoType" [] {
    codigo: i16 => "codigo",
    descripcion: Option<String> => "descripcion",
    base_imponible: crate::FixedDecimal => "baseImponible",
    importe: crate::FixedDecimal => "importe",
} []);

record!(ArrayItemsType "ArrayItemsType" [] {
    item: Vec<ItemType> => "item",
} [] validate_cardinality {
    occurs(item, 1..);
});

record!(ItemType "ItemType" [] {
    unidades_mtx: Option<i32> => "unidadesMtx",
    codigo_mtx: Option<String> => "codigoMtx",
    codigo: Option<String> => "codigo",
    descripcion: String => "descripcion",
    cantidad: Option<crate::FixedDecimal> => "cantidad",
    codigo_unidad_medida: i16 => "codigoUnidadMedida",
    precio_unitario: Option<crate::FixedDecimal> => "precioUnitario",
    importe_bonificacion: Option<crate::FixedDecimal> => "importeBonificacion",
    codigo_condicion_iva: i16 => "codigoCondicionIVA",
    importe_iva: Option<crate::FixedDecimal> => "importeIVA",
    importe_item: crate::FixedDecimal => "importeItem",
} []);

record!(ArraySubtotalesIvaType "ArraySubtotalesIVAType" [] {
    subtotal_iva: Vec<SubtotalIvaType> => "subtotalIVA",
} [] validate_cardinality {
    occurs(subtotal_iva, 1..);
});

record!(SubtotalIvaType "SubtotalIVAType" [] {
    codigo: i16 => "codigo",
    importe: crate::FixedDecimal => "importe",
} []);

record!(ArrayDatosAdicionalesType "ArrayDatosAdicionalesType" [] {
    dato_adicional: Vec<DatoAdicionalType> => "datoAdicional",
} [] validate_cardinality {
    occurs(dato_adicional, 1..);
});

record!(DatoAdicionalType "DatoAdicionalType" [] {
    t: i16 => "t",
    c1: Option<String> => "c1",
    c2: Option<String> => "c2",
    c3: Option<String> => "c3",
    c4: Option<String> => "c4",
    c5: Option<String> => "c5",
    c6: Option<String> => "c6",
} []);

record!(ArrayCompradoresType "ArrayCompradoresType" [] {
    comprador: Vec<CompradorType> => "comprador",
} [] validate_cardinality {
    occurs(comprador, 1..);
});

record!(CompradorType "CompradorType" [] {
    codigo_tipo_documento: i16 => "codigoTipoDocumento",
    numero_documento: i64 => "numeroDocumento",
    porcentaje: crate::FixedDecimal => "porcentaje",
} []);

record!(ArrayActividadesType "ArrayActividadesType" [] {
    actividad: Vec<ActividadType> => "actividad",
} [] validate_cardinality {
    occurs(actividad, 1..);
});

record!(ActividadType "ActividadType" [] {
    codigo: i64 => "codigo",
} []);

record!(AutorizarComprobanteResponse "autorizarComprobanteResponse" [] {
    resultado: String => "resultado",
    comprobante_response: Option<ComprobanteCaeResponseType> => "comprobanteResponse",
    array_observaciones: Option<ArrayCodigosDescripcionesType> => "arrayObservaciones",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    evento: Option<CodigoDescripcionType> => "evento",
} []);

record!(ComprobanteCaeResponseType "ComprobanteCAEResponseType" [] {
    cuit: i64 => "cuit",
    codigo_tipo_comprobante: i16 => "codigoTipoComprobante",
    numero_punto_venta: i32 => "numeroPuntoVenta",
    numero_comprobante: i64 => "numeroComprobante",
    fecha_emision: String => "fechaEmision",
    cae: i64 => "CAE",
    fecha_vencimiento_cae: String => "fechaVencimientoCAE",
} []);

record!(ArrayCodigosDescripcionesType "ArrayCodigosDescripcionesType" [] {
    codigo_descripcion: Vec<CodigoDescripcionType> => "codigoDescripcion",
} [] validate_cardinality {
    occurs(codigo_descripcion, 1..);
});

record!(CodigoDescripcionType "CodigoDescripcionType" [] {
    codigo: i16 => "codigo",
    descripcion: String => "descripcion",
} []);

record!(SolicitarCaea "solicitarCAEARequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    solicitud_caea: SolicitudCaeaType => "solicitudCAEA",
} []);

record!(SolicitudCaeaType "SolicitudCAEAType" [] {
    periodo: i32 => "periodo",
    orden: i16 => "orden",
} []);

record!(SolicitarCaeaResponse "solicitarCAEAResponse" [] {
    caea_response: Option<CaeaResponseType> => "CAEAResponse",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    evento: Option<CodigoDescripcionType> => "evento",
} []);

record!(CaeaResponseType "CAEAResponseType" [] {
    fecha_proceso: String => "fechaProceso",
    caea: i64 => "CAEA",
    periodo: i32 => "periodo",
    orden: i16 => "orden",
    fecha_desde: String => "fechaDesde",
    fecha_hasta: String => "fechaHasta",
    fecha_tope_informe: String => "fechaTopeInforme",
    array_observaciones: Option<ArrayCodigosDescripcionesType> => "arrayObservaciones",
} []);

record!(InformarComprobanteCaea "informarComprobanteCAEARequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    comprobante_caea_request: ComprobanteType => "comprobanteCAEARequest",
} []);

record!(InformarComprobanteCaeaResponse "informarComprobanteCAEAResponse" [] {
    resultado: String => "resultado",
    fecha_proceso: String => "fechaProceso",
    comprobante_caea_response: Option<ComprobanteCaeaResponseType> => "comprobanteCAEAResponse",
    array_observaciones: Option<ArrayCodigosDescripcionesType> => "arrayObservaciones",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    evento: Option<CodigoDescripcionType> => "evento",
} []);

record!(ComprobanteCaeaResponseType "ComprobanteCAEAResponseType" [] {
    caea: i64 => "CAEA",
    codigo_tipo_comprobante: i16 => "codigoTipoComprobante",
    numero_punto_venta: i32 => "numeroPuntoVenta",
    numero_comprobante: i64 => "numeroComprobante",
} []);

record!(ConsultarUltimoComprobanteAutorizado "consultarUltimoComprobanteAutorizadoRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    consulta_ultimo_comprobante_autorizado_request: ConsultaUltimoComprobanteAutorizadoRequestType => "consultaUltimoComprobanteAutorizadoRequest",
} []);

record!(ConsultaUltimoComprobanteAutorizadoRequestType "ConsultaUltimoComprobanteAutorizadoRequestType" [] {
    codigo_tipo_comprobante: i16 => "codigoTipoComprobante",
    numero_punto_venta: i32 => "numeroPuntoVenta",
} []);

record!(ConsultarUltimoComprobanteAutorizadoResponse "consultarUltimoComprobanteAutorizadoResponse" [] {
    numero_comprobante: Option<i64> => "numeroComprobante",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    evento: Option<CodigoDescripcionType> => "evento",
} []);

record!(ConsultarComprobante "consultarComprobanteRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    consulta_comprobante_request: ConsultaComprobanteRequestType => "consultaComprobanteRequest",
} []);

record!(ConsultaComprobanteRequestType "ConsultaComprobanteRequestType" [] {
    codigo_tipo_comprobante: i16 => "codigoTipoComprobante",
    numero_punto_venta: i32 => "numeroPuntoVenta",
    numero_comprobante: i64 => "numeroComprobante",
} []);

record!(ConsultarComprobanteResponse "consultarComprobanteResponse" [] {
    comprobante: Option<ComprobanteType> => "comprobante",
    array_observaciones: Option<ArrayCodigosDescripcionesType> => "arrayObservaciones",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    evento: Option<CodigoDescripcionType> => "evento",
} []);

record!(ConsultarTiposComprobante "consultarTiposComprobanteRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposComprobanteResponse "consultarTiposComprobanteResponse" [] {
    array_tipos_comprobante: ArrayCodigosDescripcionesType => "arrayTiposComprobante",
    evento: Option<CodigoDescripcionType> => "evento",
} []);

record!(ConsultarTiposDocumento "consultarTiposDocumentoRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposDocumentoResponse "consultarTiposDocumentoResponse" [] {
    array_tipos_documento: ArrayCodigosDescripcionesType => "arrayTiposDocumento",
    evento: Option<CodigoDescripcionType> => "evento",
} []);

record!(ConsultarAlicuotasIva "consultarAlicuotasIVARequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarAlicuotasIvaResponse "consultarAlicuotasIVAResponse" [] {
    array_alicuotas_iva: ArrayCodigosDescripcionesType => "arrayAlicuotasIVA",
    evento: Option<CodigoDescripcionType> => "evento",
} []);

record!(ConsultarCondicionesIva "consultarCondicionesIVARequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarCondicionesIvaResponse "consultarCondicionesIVAResponse" [] {
    array_condiciones_iva: ArrayCodigosDescripcionesType => "arrayCondicionesIVA",
    evento: Option<CodigoDescripcionType> => "evento",
} []);

record!(ConsultarMonedas "consultarMonedasRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarMonedasResponse "consultarMonedasResponse" [] {
    array_monedas: ArrayCodigosDescripcionesStringType => "arrayMonedas",
    evento: Option<CodigoDescripcionType> => "evento",
} []);

record!(ArrayCodigosDescripcionesStringType "ArrayCodigosDescripcionesStringType" [] {
    codigo_descripcion: Vec<CodigoDescripcionStringType> => "codigoDescripcion",
} [] validate_cardinality {
    occurs(codigo_descripcion, 1..);
});

record!(CodigoDescripcionStringType "CodigoDescripcionStringType" [] {
    codigo: String => "codigo",
    descripcion: String => "descripcion",
} []);

record!(ConsultarCotizacionMoneda "consultarCotizacionMonedaRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    codigo_moneda: String => "codigoMoneda",
    fecha_cotizacion: String => "fechaCotizacion",
} []);

record!(ConsultarCotizacionMonedaResponse "consultarCotizacionMonedaResponse" [] {
    cotizacion_moneda: Option<crate::FixedDecimal> => "cotizacionMoneda",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    evento: Option<CodigoDescripcionType> => "evento",
} []);

record!(ConsultarUnidadesMedida "consultarUnidadesMedidaRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarUnidadesMedidaResponse "consultarUnidadesMedidaResponse" [] {
    array_unidades_medida: ArrayCodigosDescripcionesType => "arrayUnidadesMedida",
    evento: Option<CodigoDescripcionType> => "evento",
} []);

record!(ConsultarTiposTributo "consultarTiposTributoRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposTributoResponse "consultarTiposTributoResponse" [] {
    array_tipos_tributo: ArrayCodigosDescripcionesType => "arrayTiposTributo",
    evento: Option<CodigoDescripcionType> => "evento",
} []);

record!(ConsultarPuntosVenta "consultarPuntosVentaRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarPuntosVentaResponse "consultarPuntosVentaResponse" [] {
    array_puntos_venta: ArrayPuntosVentaType => "arrayPuntosVenta",
    evento: Option<CodigoDescripcionType> => "evento",
} []);

record!(ArrayPuntosVentaType "ArrayPuntosVentaType" [] {
    punto_venta: Vec<PuntoVentaType> => "puntoVenta",
} []);

record!(PuntoVentaType "PuntoVentaType" [] {
    numero_punto_venta: i32 => "numeroPuntoVenta",
    bloqueado: String => "bloqueado",
    fecha_baja: Option<String> => "fechaBaja",
} []);

record!(ConsultarPuntosVentaCae "consultarPuntosVentaCAERequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarPuntosVentaCaeResponse "consultarPuntosVentaCAEResponse" [] {
    array_puntos_venta: ArrayPuntosVentaType => "arrayPuntosVenta",
    evento: Option<CodigoDescripcionType> => "evento",
} []);

record!(ConsultarPuntosVentaCaea "consultarPuntosVentaCAEARequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarPuntosVentaCaeaResponse "consultarPuntosVentaCAEAResponse" [] {
    array_puntos_venta: ArrayPuntosVentaType => "arrayPuntosVenta",
    evento: Option<CodigoDescripcionType> => "evento",
} []);

record!(InformarCaeaNoUtilizado "informarCAEANoUtilizadoRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    caea: i64 => "CAEA",
} []);

record!(InformarCaeaNoUtilizadoResponse "informarCAEANoUtilizadoResponse" [] {
    resultado: String => "resultado",
    fecha_proceso: String => "fechaProceso",
    caea: i64 => "CAEA",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    evento: Option<CodigoDescripcionType> => "evento",
} []);

record!(InformarCaeaNoUtilizadoPtoVta "informarCAEANoUtilizadoPtoVtaRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    caea: i64 => "CAEA",
    numero_punto_venta: i32 => "numeroPuntoVenta",
} []);

record!(InformarCaeaNoUtilizadoPtoVtaResponse "informarCAEANoUtilizadoPtoVtaResponse" [] {
    resultado: String => "resultado",
    fecha_proceso: String => "fechaProceso",
    caea: i64 => "CAEA",
    numero_punto_venta: i32 => "numeroPuntoVenta",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    evento: Option<CodigoDescripcionType> => "evento",
} []);

record!(ConsultarPtosVtaCaeaNoInformados "consultarPtosVtaCAEANoInformadosRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    caea: i64 => "CAEA",
} []);

record!(ConsultarPtosVtaCaeaNoInformadosResponse "consultarPtosVtaCAEANoInformadosResponse" [] {
    array_puntos_venta: Option<ArrayPuntosVentaType> => "arrayPuntosVenta",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    evento: Option<CodigoDescripcionType> => "evento",
} []);

record!(ConsultarCaea "consultarCAEARequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    caea: i64 => "CAEA",
} []);

record!(ConsultarCaeaResponse "consultarCAEAResponse" [] {
    caea_response: Option<CaeaResponseType> => "CAEAResponse",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    evento: Option<CodigoDescripcionType> => "evento",
} []);

record!(ConsultarCaeaEntreFechas "consultarCAEAEntreFechasRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    fecha_desde: String => "fechaDesde",
    fecha_hasta: String => "fechaHasta",
} []);

record!(ConsultarCaeaEntreFechasResponse "consultarCAEAEntreFechasResponse" [] {
    array_caea_response: Option<ArrayCaeaResponseType> => "arrayCAEAResponse",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    evento: Option<CodigoDescripcionType> => "evento",
} []);

record!(ArrayCaeaResponseType "ArrayCAEAResponseType" [] {
    caea_response: Vec<CaeaResponseType> => "CAEAResponse",
} []);

record!(AutorizarAjusteIva "autorizarAjusteIVARequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    comprobante_cae_request: ComprobanteType => "comprobanteCAERequest",
} []);

record!(AutorizarAjusteIvaResponse "autorizarAjusteIVAResponse" [] {
    resultado: String => "resultado",
    comprobante_response: Option<ComprobanteCaeResponseType> => "comprobanteResponse",
    array_observaciones: Option<ArrayCodigosDescripcionesType> => "arrayObservaciones",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    evento: Option<CodigoDescripcionType> => "evento",
} []);

record!(InformarAjusteIvacaea "informarAjusteIVACAEARequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    comprobante_caea_request: ComprobanteType => "comprobanteCAEARequest",
} []);

record!(InformarAjusteIvacaeaResponse "informarAjusteIVACAEAResponse" [] {
    resultado: String => "resultado",
    fecha_proceso: String => "fechaProceso",
    comprobante_caea_response: Option<ComprobanteCaeaResponseType> => "comprobanteCAEAResponse",
    array_observaciones: Option<ArrayCodigosDescripcionesType> => "arrayObservaciones",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    evento: Option<CodigoDescripcionType> => "evento",
} []);

record!(ConsultarTiposDatosAdicionales "consultarTiposDatosAdicionalesRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposDatosAdicionalesResponse "consultarTiposDatosAdicionalesResponse" [] {
    array_tipos_datos_adicionales: ArrayCodigosDescripcionesType => "arrayTiposDatosAdicionales",
    evento: Option<CodigoDescripcionType> => "evento",
} []);

record!(ConsultarActividadesVigentes "consultarActividadesVigentesRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarActividadesVigentesResponse "consultarActividadesVigentesResponse" [] {
    array_actividades: Option<ArrayActividadesVigentesType> => "arrayActividades",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    evento: Option<CodigoDescripcionType> => "evento",
} []);

record!(ArrayActividadesVigentesType "ArrayActividadesVigentesType" [] {
    actividad: Vec<ActividadVigenteType> => "actividad",
} [] validate_cardinality {
    occurs(actividad, 1..);
});

record!(ActividadVigenteType "ActividadVigenteType" [] {
    codigo: i64 => "codigo",
    orden: i64 => "orden",
    descripcion: String => "descripcion",
} []);

record!(ConsultarCondicionesIvaReceptor "consultarCondicionesIVAReceptorRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    consulta_condiciones_iva_receptor_request: ConsultaCondicionesIvaRequestType => "consultaCondicionesIVAReceptorRequest",
} []);

record!(ConsultaCondicionesIvaRequestType "ConsultaCondicionesIVARequestType" [] {
    codigo_tipo_comprobante: i16 => "codigoTipoComprobante",
} []);

record!(ConsultarCondicionesIvaReceptorResponse "consultarCondicionesIVAReceptorResponse" [] {
    array_condiciones_iva_receptor: Option<ArrayCodigosDescripcionesType> => "arrayCondicionesIVAReceptor",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    evento: Option<CodigoDescripcionType> => "evento",
} []);

operation!(Dummy => DummyResponse, "dummy", "", "dummyResponse", "http://impl.service.wsmtxca.afip.gov.ar/service/dummy", false, false);
operation!(AutorizarComprobante => AutorizarComprobanteResponse, "autorizarComprobante", "m:autorizarComprobanteRequest", "autorizarComprobanteResponse", "http://impl.service.wsmtxca.afip.gov.ar/service/autorizarComprobante", true, true);
operation!(SolicitarCaea => SolicitarCaeaResponse, "solicitarCAEA", "m:solicitarCAEARequest", "solicitarCAEAResponse", "http://impl.service.wsmtxca.afip.gov.ar/service/solicitarCAEA", true, true);
operation!(InformarComprobanteCaea => InformarComprobanteCaeaResponse, "informarComprobanteCAEA", "m:informarComprobanteCAEARequest", "informarComprobanteCAEAResponse", "http://impl.service.wsmtxca.afip.gov.ar/service/informarComprobanteCAEA", true, true);
operation!(ConsultarUltimoComprobanteAutorizado => ConsultarUltimoComprobanteAutorizadoResponse, "consultarUltimoComprobanteAutorizado", "m:consultarUltimoComprobanteAutorizadoRequest", "consultarUltimoComprobanteAutorizadoResponse", "http://impl.service.wsmtxca.afip.gov.ar/service/consultarUltimoComprobanteAutorizado", true, false);
operation!(ConsultarComprobante => ConsultarComprobanteResponse, "consultarComprobante", "m:consultarComprobanteRequest", "consultarComprobanteResponse", "http://impl.service.wsmtxca.afip.gov.ar/service/consultarComprobante", true, false);
operation!(ConsultarTiposComprobante => ConsultarTiposComprobanteResponse, "consultarTiposComprobante", "m:consultarTiposComprobanteRequest", "consultarTiposComprobanteResponse", "http://impl.service.wsmtxca.afip.gov.ar/service/consultarTiposComprobante", true, false);
operation!(ConsultarTiposDocumento => ConsultarTiposDocumentoResponse, "consultarTiposDocumento", "m:consultarTiposDocumentoRequest", "consultarTiposDocumentoResponse", "http://impl.service.wsmtxca.afip.gov.ar/service/consultarTiposDocumento", true, false);
operation!(ConsultarAlicuotasIva => ConsultarAlicuotasIvaResponse, "consultarAlicuotasIVA", "m:consultarAlicuotasIVARequest", "consultarAlicuotasIVAResponse", "http://impl.service.wsmtxca.afip.gov.ar/service/consultarAlicuotasIVA", true, false);
operation!(ConsultarCondicionesIva => ConsultarCondicionesIvaResponse, "consultarCondicionesIVA", "m:consultarCondicionesIVARequest", "consultarCondicionesIVAResponse", "http://impl.service.wsmtxca.afip.gov.ar/service/consultarCondicionesIVA", true, false);
operation!(ConsultarMonedas => ConsultarMonedasResponse, "consultarMonedas", "m:consultarMonedasRequest", "consultarMonedasResponse", "http://impl.service.wsmtxca.afip.gov.ar/service/consultarMonedas", true, false);
operation!(ConsultarCotizacionMoneda => ConsultarCotizacionMonedaResponse, "consultarCotizacionMoneda", "m:consultarCotizacionMonedaRequest", "consultarCotizacionMonedaResponse", "http://impl.service.wsmtxca.afip.gov.ar/service/consultarCotizacionMoneda", true, false);
operation!(ConsultarUnidadesMedida => ConsultarUnidadesMedidaResponse, "consultarUnidadesMedida", "m:consultarUnidadesMedidaRequest", "consultarUnidadesMedidaResponse", "http://impl.service.wsmtxca.afip.gov.ar/service/consultarUnidadesMedida", true, false);
operation!(ConsultarTiposTributo => ConsultarTiposTributoResponse, "consultarTiposTributo", "m:consultarTiposTributoRequest", "consultarTiposTributoResponse", "http://impl.service.wsmtxca.afip.gov.ar/service/consultarTiposTributo", true, false);
operation!(ConsultarPuntosVenta => ConsultarPuntosVentaResponse, "consultarPuntosVenta", "m:consultarPuntosVentaRequest", "consultarPuntosVentaResponse", "http://impl.service.wsmtxca.afip.gov.ar/service/consultarPuntosVenta", true, false);
operation!(ConsultarPuntosVentaCae => ConsultarPuntosVentaCaeResponse, "consultarPuntosVentaCAE", "m:consultarPuntosVentaCAERequest", "consultarPuntosVentaCAEResponse", "http://impl.service.wsmtxca.afip.gov.ar/service/consultarPuntosVentaCAE", true, false);
operation!(ConsultarPuntosVentaCaea => ConsultarPuntosVentaCaeaResponse, "consultarPuntosVentaCAEA", "m:consultarPuntosVentaCAEARequest", "consultarPuntosVentaCAEAResponse", "http://impl.service.wsmtxca.afip.gov.ar/service/consultarPuntosVentaCAEA", true, false);
operation!(InformarCaeaNoUtilizado => InformarCaeaNoUtilizadoResponse, "informarCAEANoUtilizado", "m:informarCAEANoUtilizadoRequest", "informarCAEANoUtilizadoResponse", "http://impl.service.wsmtxca.afip.gov.ar/service/informarCAEANoUtilizado", true, true);
operation!(InformarCaeaNoUtilizadoPtoVta => InformarCaeaNoUtilizadoPtoVtaResponse, "informarCAEANoUtilizadoPtoVta", "m:informarCAEANoUtilizadoPtoVtaRequest", "informarCAEANoUtilizadoPtoVtaResponse", "http://impl.service.wsmtxca.afip.gov.ar/service/informarCAEANoUtilizadoPtoVta", true, true);
operation!(ConsultarPtosVtaCaeaNoInformados => ConsultarPtosVtaCaeaNoInformadosResponse, "consultarPtosVtaCAEANoInformados", "m:consultarPtosVtaCAEANoInformadosRequest", "consultarPtosVtaCAEANoInformadosResponse", "http://impl.service.wsmtxca.afip.gov.ar/service/consultarPtosVtaCAEANoInformados", true, false);
operation!(ConsultarCaea => ConsultarCaeaResponse, "consultarCAEA", "m:consultarCAEARequest", "consultarCAEAResponse", "http://impl.service.wsmtxca.afip.gov.ar/service/consultarCAEA", true, false);
operation!(ConsultarCaeaEntreFechas => ConsultarCaeaEntreFechasResponse, "consultarCAEAEntreFechas", "m:consultarCAEAEntreFechasRequest", "consultarCAEAEntreFechasResponse", "http://impl.service.wsmtxca.afip.gov.ar/service/consultarCAEAEntreFechas", true, false);
operation!(AutorizarAjusteIva => AutorizarAjusteIvaResponse, "autorizarAjusteIVA", "m:autorizarAjusteIVARequest", "autorizarAjusteIVAResponse", "http://impl.service.wsmtxca.afip.gov.ar/service/autorizarAjusteIVA", true, true);
operation!(InformarAjusteIvacaea => InformarAjusteIvacaeaResponse, "informarAjusteIVACAEA", "m:informarAjusteIVACAEARequest", "informarAjusteIVACAEAResponse", "http://impl.service.wsmtxca.afip.gov.ar/service/informarAjusteIVACAEA", true, true);
operation!(ConsultarTiposDatosAdicionales => ConsultarTiposDatosAdicionalesResponse, "consultarTiposDatosAdicionales", "m:consultarTiposDatosAdicionalesRequest", "consultarTiposDatosAdicionalesResponse", "http://impl.service.wsmtxca.afip.gov.ar/service/consultarTiposDatosAdicionales", true, false);
operation!(ConsultarActividadesVigentes => ConsultarActividadesVigentesResponse, "consultarActividadesVigentes", "m:consultarActividadesVigentesRequest", "consultarActividadesVigentesResponse", "http://impl.service.wsmtxca.afip.gov.ar/service/consultarActividadesVigentes", true, false);
operation!(ConsultarCondicionesIvaReceptor => ConsultarCondicionesIvaReceptorResponse, "consultarCondicionesIVAReceptor", "m:consultarCondicionesIVAReceptorRequest", "consultarCondicionesIVAReceptorResponse", "http://impl.service.wsmtxca.afip.gov.ar/service/consultarCondicionesIVAReceptor", true, false);
