//! Typed wslca requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wslca",
    namespace: "https://serviciosjava.afip.gob.ar/wslca/",
    sandbox: "https://fwshomo.afip.gov.ar/wslca/services/soap",
    production: "https://serviciosjava.afip.gob.ar/wslca/services/soap",
    ticket: "wslca",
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

record!(ConsultarPuntosVenta "ConsultarPuntosVentaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarPuntosVentaResponse "ConsultarPuntosVentaResp" [] {
    respuesta: ConsultarPuntosVentaRespuesta => "respuesta",
} []);

record!(ConsultarPuntosVentaRespuesta "ConsultarPuntosVentaRespuesta" [] {
    punto_venta: Vec<CodigoDescripcion> => "puntoVenta",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(ConsultarUltimoNroComprobantePorPtoVta "ConsultarUltimoNroComprobantePorPtoVtaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarUltNroComprobantePorPtoVtaSolicitud => "solicitud",
} []);

record!(ConsultarUltNroComprobantePorPtoVtaSolicitud "ConsultarUltNroComprobantePorPtoVtaSolicitud" [] {
    punto_venta: i32 => "puntoVenta",
    tipo_comprobante: i32 => "tipoComprobante",
} []);

record!(ConsultarUltimoNroComprobantePorPtoVtaResponse "ConsultarUltimoNroComprobantePorPtoVtaResp" [] {
    respuesta: ConsultarUltNroComprobantePorPtoVtaRespuesta => "respuesta",
} []);

record!(ConsultarUltNroComprobantePorPtoVtaRespuesta "ConsultarUltNroComprobantePorPtoVtaRespuesta" [] {
    nro_comprobante: i64 => "nroComprobante",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(ConsultarTiposComprobante "ConsultarTiposComprobanteReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarTiposComprobanteResponse "ConsultarTiposComprobanteResp" [] {
    respuesta: ConsultarTiposComprobanteRespuesta => "respuesta",
} []);

record!(ConsultarTiposComprobanteRespuesta "ConsultarTiposComprobanteRespuesta" [] {
    tipo_comprobante: Vec<CodigoDescripcion> => "tipoComprobante",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(ConsultarCondicionesVenta "ConsultarCondicionesVentaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarCondicionesVentaResponse "ConsultarCondicionesVentaResp" [] {
    respuesta: ConsultarCondicionesVentaRespuesta => "respuesta",
} []);

record!(ConsultarCondicionesVentaRespuesta "ConsultarCondicionesVentaRespuesta" [] {
    condicion_venta: Vec<CodigoDescripcion> => "condicionVenta",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(ConsultarMediosPago "ConsultarMediosPagoReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarMediosPagoResponse "ConsultarMediosPagoResp" [] {
    respuesta: ConsultarMediosPagoRespuesta => "respuesta",
} []);

record!(ConsultarMediosPagoRespuesta "ConsultarMediosPagoRespuesta" [] {
    medio_pago: Vec<CodigoDescripcion> => "medioPago",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(ConsultarOtrosConceptos "ConsultarOtrosConceptosReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarOtrosConceptosResponse "ConsultarOtrosConceptosResp" [] {
    respuesta: ConsultarOtrosConceptosRespuesta => "respuesta",
} []);

record!(ConsultarOtrosConceptosRespuesta "ConsultarOtrosConceptosRespuesta" [] {
    concepto: Vec<CodigoDescripcion> => "concepto",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(ConsultarTributos "ConsultarTributosReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarTributosResponse "ConsultarTributosResp" [] {
    respuesta: ConsultarTributosRespuesta => "respuesta",
} []);

record!(ConsultarTributosRespuesta "ConsultarTributosRespuesta" [] {
    tributo: Vec<CodigoDescripcion> => "tributo",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(GenerarLiquidacion "GenerarLiquidacionReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: GenerarLiquidacionSolicitud => "solicitud",
} []);

record!(GenerarLiquidacionSolicitud "GenerarLiquidacionSolicitud" [] {
    emisor: EmisorSolicitud => "emisor",
    receptor: ReceptorSolicitud => "receptor",
    datos_generales: DatosGeneralesSolicitud => "datosGenerales",
    remito: Vec<RemitoLiquidacionSolicitud> => "remito",
    detalle: Vec<DetalleLiquidacionSolicitud> => "detalle",
    otro_concepto: Vec<OtroConceptoSolicitud> => "otroConcepto",
    tributo: Vec<TributoSolicitud> => "tributo",
} [] validate_cardinality {
    occurs(remito, 1..);
    occurs(detalle, 1..);
});

record!(EmisorSolicitud "EmisorSolicitud" [] {
    comprobante: Comprobante => "comprobante",
    fecha_inicio_actividades: String => "fechaInicioActividades",
    iibb: Option<String> => "iibb",
    leyenda: Option<String> => "leyenda",
} []);

record!(Comprobante "Comprobante" [] {
    punto_venta: i32 => "puntoVenta",
    tipo_comprobante: i32 => "tipoComprobante",
    nro_comprobante: i32 => "nroComprobante",
} []);

record!(ReceptorSolicitud "ReceptorSolicitud" [] {
    cuit: i64 => "cuit",
    localidad: i32 => "localidad",
    provincia: i32 => "provincia",
    iibb: Option<String> => "iibb",
} []);

record!(DatosGeneralesSolicitud "DatosGeneralesSolicitud" [] {
    fecha_comprobante: String => "fechaComprobante",
    condicion_venta: Vec<CondicionVentaSolicitud> => "condicionVenta",
    medio_pago: Vec<MedioPagoSolicitud> => "medioPago",
} [] validate_cardinality {
    occurs(condicion_venta, 1..);
    occurs(medio_pago, 1..);
});

record!(CondicionVentaSolicitud "CondicionVentaSolicitud" [] {
    codigo: i32 => "codigo",
    detalle: Option<String> => "detalle",
} []);

record!(MedioPagoSolicitud "MedioPagoSolicitud" [] {
    codigo: i32 => "codigo",
    detalle: Option<String> => "detalle",
} []);

record!(RemitoLiquidacionSolicitud "RemitoLiquidacionSolicitud" [] {
    nro_remito: String => "nroRemito",
    kilos: i64 => "kilos",
} []);

record!(DetalleLiquidacionSolicitud "DetalleLiquidacionSolicitud" [] {
    producto: i16 => "producto",
    cantidad: i64 => "cantidad",
    unidad_medida: i16 => "unidadMedida",
    precio_unitario: crate::FixedDecimal => "precioUnitario",
    alicuota_iva: crate::FixedDecimal => "alicuotaIVA",
} []);

record!(OtroConceptoSolicitud "OtroConceptoSolicitud" [] {
    cod_concepto: i32 => "codConcepto",
    detalle: Option<String> => "detalle",
    base_imponible: Option<crate::FixedDecimal> => "baseImponible",
    alicuota: Option<crate::FixedDecimal> => "alicuota",
    alicuota_iva: crate::FixedDecimal => "alicuotaIVA",
    importe: Option<crate::FixedDecimal> => "importe",
} []);

record!(TributoSolicitud "TributoSolicitud" [] {
    cod_tributo: i32 => "codTributo",
    detalle: Option<String> => "detalle",
    base_imponible: Option<crate::FixedDecimal> => "baseImponible",
    alicuota: Option<crate::FixedDecimal> => "alicuota",
    importe: Option<crate::FixedDecimal> => "importe",
} []);

record!(GenerarLiquidacionResponse "GenerarLiquidacionResp" [] {
    respuesta: LiquidacionDetalleRespuesta => "respuesta",
} []);

record!(LiquidacionDetalleRespuesta "LiquidacionDetalleRespuesta" [] {
    autorizacion: Option<AutorizacionLiquidacionRespuesta> => "autorizacion",
    ajuste: Option<AjusteRespuesta> => "ajuste",
    emisor: Option<EmisorRespuesta> => "emisor",
    receptor: Option<ReceptorRespuesta> => "receptor",
    datos_generales: Option<DatosGeneralesRespuesta> => "datosGenerales",
    remito: Vec<RemitoLiquidacionRespuesta> => "remito",
    detalle: Vec<DetalleLiquidacionRespuesta> => "detalle",
    otro_concepto: Vec<OtroConceptoRespuesta> => "otroConcepto",
    tributo: Vec<TributoRespuesta> => "tributo",
    resumen_totales: Option<ResumenTotalesRespuesta> => "resumenTotales",
    pdf: Option<String> => "pdf",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(AutorizacionLiquidacionRespuesta "AutorizacionLiquidacionRespuesta" [] {
    cae: Option<i64> => "cae",
    fecha_vencimiento_cae: Option<String> => "fechaVencimientoCae",
    fecha_proceso_afip: Option<String> => "fechaProcesoAFIP",
} []);

record!(AjusteRespuesta "AjusteRespuesta" [] {
    tipo_ajuste: Option<i32> => "tipoAjuste",
    es_devolucion_mercaderia: Option<bool> => "esDevolucionMercaderia",
} []);

record!(EmisorRespuesta "EmisorRespuesta" [] {
    comprobante: Option<Comprobante> => "comprobante",
    fecha_inicio_actividades: Option<String> => "fechaInicioActividades",
    razon_social: Option<String> => "razonSocial",
    iibb: Option<String> => "iibb",
    leyenda: Option<String> => "leyenda",
    situacion_iva: Option<String> => "situacionIVA",
    domicilio_punto_venta: Option<String> => "domicilioPuntoVenta",
} []);

record!(ReceptorRespuesta "ReceptorRespuesta" [] {
    cuit: Option<i64> => "cuit",
    razon_social: Option<String> => "razonSocial",
    iibb: Option<String> => "iibb",
    situacion_iva: Option<String> => "situacionIVA",
    domicilio: Option<String> => "domicilio",
    localidad: Option<i32> => "localidad",
    provincia: Option<i32> => "provincia",
} []);

record!(DatosGeneralesRespuesta "DatosGeneralesRespuesta" [] {
    fecha_comprobante: Option<String> => "fechaComprobante",
    condicion_venta: Vec<CondicionVentaRespuesta> => "condicionVenta",
    medio_pago: Vec<MedioPagoRespuesta> => "medioPago",
} []);

record!(CondicionVentaRespuesta "CondicionVentaRespuesta" [] {
    codigo: Option<i32> => "codigo",
    detalle: Option<String> => "detalle",
} []);

record!(MedioPagoRespuesta "MedioPagoRespuesta" [] {
    codigo: Option<i32> => "codigo",
    detalle: Option<String> => "detalle",
} []);

record!(RemitoLiquidacionRespuesta "RemitoLiquidacionRespuesta" [] {
    nro_remito: Option<String> => "nroRemito",
    kilos: Option<i64> => "kilos",
} []);

record!(DetalleLiquidacionRespuesta "DetalleLiquidacionRespuesta" [] {
    nro_orden: Option<i32> => "nroOrden",
    producto: Option<i32> => "producto",
    cantidad: Option<crate::FixedDecimal> => "cantidad",
    unidad_medida: Option<i32> => "unidadMedida",
    precio_unitario: Option<crate::FixedDecimal> => "precioUnitario",
    importe_subtotal: Option<crate::FixedDecimal> => "importeSubtotal",
    alicuota_iva: Option<crate::FixedDecimal> => "alicuotaIVA",
    importe_iva: Option<crate::FixedDecimal> => "importeIVA",
    importe_total: Option<crate::FixedDecimal> => "importeTotal",
    detalle_ajuste: Option<DetalleAjusteRespuesta> => "detalleAjuste",
} []);

record!(DetalleAjusteRespuesta "DetalleAjusteRespuesta" [] {
    comprobante_ajustado: Option<Comprobante> => "comprobanteAjustado",
    nro_orden_ajustado: Option<i32> => "nroOrdenAjustado",
} []);

record!(OtroConceptoRespuesta "OtroConceptoRespuesta" [] {
    cod_concepto: i32 => "codConcepto",
    detalle: Option<String> => "detalle",
    base_imponible: Option<crate::FixedDecimal> => "baseImponible",
    alicuota: Option<crate::FixedDecimal> => "alicuota",
    alicuota_iva: crate::FixedDecimal => "alicuotaIVA",
    importe: Option<crate::FixedDecimal> => "importe",
    importe_iva: Option<crate::FixedDecimal> => "importeIVA",
} []);

record!(TributoRespuesta "TributoRespuesta" [] {
    cod_tributo: Option<i32> => "codTributo",
    detalle: Option<String> => "detalle",
    base_imponible: Option<crate::FixedDecimal> => "baseImponible",
    alicuota: Option<crate::FixedDecimal> => "alicuota",
    importe: Option<crate::FixedDecimal> => "importe",
} []);

record!(ResumenTotalesRespuesta "ResumenTotalesRespuesta" [] {
    importe_subtotal: Option<crate::FixedDecimal> => "importeSubtotal",
    importe_otros_conceptos: Option<crate::FixedDecimal> => "importeOtrosConceptos",
    importe_neto_gravado: Option<crate::FixedDecimal> => "importeNetoGravado",
    importe_iva: Option<crate::FixedDecimal> => "importeIVA",
    importe_subtotal_general: Option<crate::FixedDecimal> => "importeSubtotalGeneral",
    importe_tributos: Option<crate::FixedDecimal> => "importeTributos",
    importe_total: Option<crate::FixedDecimal> => "importeTotal",
} []);

record!(ConsultarLiquidacionPorNroComprobante "ConsultarLiquidacionPorNroComprobanteReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarLiquidacionPorNroComprobanteSolicitud => "solicitud",
} []);

record!(ConsultarLiquidacionPorNroComprobanteSolicitud "ConsultarLiquidacionPorNroComprobanteSolicitud" [] {
    comprobante: Comprobante => "comprobante",
} []);

record!(ConsultarLiquidacionPorNroComprobanteResponse "ConsultarLiquidacionPorNroComprobanteResp" [] {
    respuesta: LiquidacionDetalleRespuesta => "respuesta",
} []);

record!(GenerarAjustePrecio "GenerarAjustePrecioReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: GenerarAjustePrecioSolicitud => "solicitud",
} []);

record!(GenerarAjustePrecioSolicitud "GenerarAjustePrecioSolicitud" [] {
    emisor: EmisorAjustePrecioSolicitud => "emisor",
    datos_generales: DatosGeneralesSolicitud => "datosGenerales",
    detalle: Vec<DetalleAjustePrecioSolicitud> => "detalle",
    otro_concepto: Vec<OtroConceptoSolicitud> => "otroConcepto",
    tributo: Vec<TributoSolicitud> => "tributo",
} [] validate_cardinality {
    occurs(detalle, 1..);
});

record!(EmisorAjustePrecioSolicitud "EmisorAjustePrecioSolicitud" [] {
    comprobante: Comprobante => "comprobante",
    tipo_ajuste: i32 => "tipoAjuste",
} []);

record!(DetalleAjustePrecioSolicitud "DetalleAjustePrecioSolicitud" [] {
    comprobante_ajustado: Comprobante => "comprobanteAjustado",
    nro_orden_item_ajustado: i32 => "nroOrdenItemAjustado",
    diferencia_precio: crate::FixedDecimal => "diferenciaPrecio",
} []);

record!(GenerarAjustePrecioResponse "GenerarAjustePrecioResp" [] {
    respuesta: LiquidacionDetalleRespuesta => "respuesta",
} []);

record!(GenerarAjusteFisico "GenerarAjusteFisicoReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    solicitud: GenerarAjusteFisicoSolicitud => "solicitud",
} []);

record!(GenerarAjusteFisicoSolicitud "GenerarAjusteFisicoSolicitud" [] {
    emisor: EmisorAjusteFisicoSolicitud => "emisor",
    fecha_comprobante: String => "fechaComprobante",
    devolucion_mercaderia: bool => "devolucionMercaderia",
} []);

record!(EmisorAjusteFisicoSolicitud "EmisorAjusteFisicoSolicitud" [] {
    comprobante: Comprobante => "comprobante",
    comprobante_ajustado: Comprobante => "comprobanteAjustado",
} []);

record!(GenerarAjusteFisicoResponse "GenerarAjusteFisicoResp" [] {
    respuesta: LiquidacionDetalleRespuesta => "respuesta",
} []);

operation!(Dummy => DummyResponse, "dummy", "", "DummyResp", "https://serviciosjava.afip.gob.ar/wslca/dummy", false, false);
operation!(ConsultarProvincias => ConsultarProvinciasResponse, "consultarProvincias", "m:ConsultarProvinciasReq", "ConsultarProvinciasResp", "https://serviciosjava.afip.gob.ar/wslca/consultarProvincias", true, false);
operation!(ConsultarLocalidadesPorProvincia => ConsultarLocalidadesPorProvinciaResponse, "consultarLocalidadesPorProvincia", "m:ConsultarLocalidadesPorProvinciaReq", "ConsultarLocalidadesPorProvinciaResp", "https://serviciosjava.afip.gob.ar/wslca/consultarLocalidadesPorProvincia", true, false);
operation!(ConsultarPuntosVenta => ConsultarPuntosVentaResponse, "consultarPuntosVenta", "m:ConsultarPuntosVentaReq", "ConsultarPuntosVentaResp", "https://serviciosjava.afip.gob.ar/wslca/consultarPuntosVenta", true, false);
operation!(ConsultarUltimoNroComprobantePorPtoVta => ConsultarUltimoNroComprobantePorPtoVtaResponse, "consultarUltimoNroComprobantePorPtoVta", "m:ConsultarUltimoNroComprobantePorPtoVtaReq", "ConsultarUltimoNroComprobantePorPtoVtaResp", "https://serviciosjava.afip.gob.ar/wslca/consultarUltimoNroComprobantePorPtoVta", true, false);
operation!(ConsultarTiposComprobante => ConsultarTiposComprobanteResponse, "consultarTiposComprobante", "m:ConsultarTiposComprobanteReq", "ConsultarTiposComprobanteResp", "https://serviciosjava.afip.gob.ar/wslca/consultarTiposComprobante", true, false);
operation!(ConsultarCondicionesVenta => ConsultarCondicionesVentaResponse, "consultarCondicionesVenta", "m:ConsultarCondicionesVentaReq", "ConsultarCondicionesVentaResp", "https://serviciosjava.afip.gob.ar/wslca/consultarCondicionesVenta", true, false);
operation!(ConsultarMediosPago => ConsultarMediosPagoResponse, "consultarMediosPago", "m:ConsultarMediosPagoReq", "ConsultarMediosPagoResp", "https://serviciosjava.afip.gob.ar/wslca/consultarMediosPago", true, false);
operation!(ConsultarOtrosConceptos => ConsultarOtrosConceptosResponse, "consultarOtrosConceptos", "m:ConsultarOtrosConceptosReq", "ConsultarOtrosConceptosResp", "https://serviciosjava.afip.gob.ar/wslca/consultarOtrosConceptos", true, false);
operation!(ConsultarTributos => ConsultarTributosResponse, "consultarTributos", "m:ConsultarTributosReq", "ConsultarTributosResp", "https://serviciosjava.afip.gob.ar/wslca/consultarTributos", true, false);
operation!(GenerarLiquidacion => GenerarLiquidacionResponse, "generarLiquidacion", "m:GenerarLiquidacionReq", "GenerarLiquidacionResp", "https://serviciosjava.afip.gob.ar/wslca/generarLiquidacion", true, true);
operation!(ConsultarLiquidacionPorNroComprobante => ConsultarLiquidacionPorNroComprobanteResponse, "consultarLiquidacionPorNroComprobante", "m:ConsultarLiquidacionPorNroComprobanteReq", "ConsultarLiquidacionPorNroComprobanteResp", "https://serviciosjava.afip.gob.ar/wslca/consultarLiquidacionPorNroComprobante", true, false);
operation!(GenerarAjustePrecio => GenerarAjustePrecioResponse, "generarAjustePrecio", "m:GenerarAjustePrecioReq", "GenerarAjustePrecioResp", "https://serviciosjava.afip.gob.ar/wslca/generarAjustePrecio", true, true);
operation!(GenerarAjusteFisico => GenerarAjusteFisicoResponse, "generarAjusteFisico", "m:GenerarAjusteFisicoReq", "GenerarAjusteFisicoResp", "https://serviciosjava.afip.gob.ar/wslca/generarAjusteFisico", true, true);
