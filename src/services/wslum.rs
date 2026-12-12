//! Typed wslum requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wslum",
    namespace: "http://serviciosjava.afip.gob.ar/wslum/",
    sandbox: "https://fwshomo.afip.gov.ar/wslum/LumService",
    production: "",
    ticket: "",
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

record!(ConsultarProvincias "ConsultarProvinciasReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarProvinciasResponse "ConsultarProvinciasResp" [] {
    respuesta: ConsultarProvinciasRespuesta => "respuesta",
} []);

record!(ConsultarProvinciasRespuesta "ConsultarProvinciasRespuesta" [] {
    provincia: Vec<CodigoDescripcion> => "provincia",
    errores: Option<Errores> => "errores",
} []);

record!(CodigoDescripcion "CodigoDescripcion" [] {
    codigo: String => "codigo",
    descripcion: String => "descripcion",
} []);

record!(Errores "Errores" [] {
    error: Vec<CodigoDescripcion> => "error",
} []);

record!(ConsultarLocalidadesPorProvincia "ConsultarLocalidadesPorProvinciaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarLocalidadesPorProvinciaSolicitud => "solicitud",
} []);

record!(ConsultarLocalidadesPorProvinciaSolicitud "ConsultarLocalidadesPorProvinciaSolicitud" [] {
    cod_provincia: i16 => "codProvincia",
} []);

record!(ConsultarLocalidadesPorProvinciaResponse "ConsultarLocalidadesPorProvinciaResp" [] {
    respuesta: ConsultarLocalidadesPorProvinciaRespuesta => "respuesta",
} []);

record!(ConsultarLocalidadesPorProvinciaRespuesta "ConsultarLocalidadesPorProvinciaRespuesta" [] {
    localidad: Vec<CodigoDescripcion> => "localidad",
    errores: Option<Errores> => "errores",
} []);

record!(GenerarLiquidacion "GenerarLiquidacionReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    solicitud: GenerarLiquidacionSolicitud => "solicitud",
} []);

record!(GenerarLiquidacionSolicitud "GenerarLiquidacionSolicitud" [] {
    liquidacion: LiquidacionSolicitud => "liquidacion",
    tambero: TamberoSolicitud => "tambero",
    tambo: Tambo => "tambo",
    balance_litros_porcentajes_solidos: Option<BalanceLitrosPorcentajesSolidosSolicitud> => "balanceLitrosPorcentajesSolidos",
    conceptos_basicos_mercado_interno: Option<ConceptosBasicosMercadoSolicitud> => "conceptosBasicosMercadoInterno",
    conceptos_basicos_mercado_externo: Option<ConceptosBasicosMercadoSolicitud> => "conceptosBasicosMercadoExterno",
    bonificacion_penalizacion: Vec<BonificacionPenalizacionSolicitud> => "bonificacionPenalizacion",
    otro_impuesto: Vec<OtroImpuestoSolicitud> => "otroImpuesto",
    remito: Vec<i64> => "remito",
} []);

record!(LiquidacionSolicitud "LiquidacionSolicitud" [] {
    periodo: String => "periodo",
    fecha_comprobante: String => "fechaComprobante",
    punto_venta: i32 => "puntoVenta",
    iibb_adquirente: Option<String> => "iibbAdquirente",
    tipo_comprobante: i16 => "tipoComprobante",
    nro_comprobante: i32 => "nroComprobante",
    domicilio_sede: Option<String> => "domicilioSede",
    inscripcion_registro_publico: Option<String> => "inscripcionRegistroPublico",
    datos_adicionales: Option<String> => "datosAdicionales",
    alicuota_iva: Option<crate::FixedDecimal> => "alicuotaIVA",
    ajuste: Option<LiquidacionAjustadaSolicitud> => "ajuste",
    condicion_venta: Vec<CondicionVenta> => "condicionVenta",
} [] validate_cardinality {
    occurs(condicion_venta, 1..);
});

record!(LiquidacionAjustadaSolicitud "LiquidacionAjustadaSolicitud" [] {
    tipo_ajuste: String => "tipoAjuste",
    formulario_papel: Option<LiquidacionAjustePapelSolicitud> => "formularioPapel",
    cae_a_ajustar: Option<i64> => "caeAAjustar",
} []);

record!(LiquidacionAjustePapelSolicitud "LiquidacionAjustePapelSolicitud" [] {
    cai: i64 => "cai",
    fecha_emision: String => "fechaEmision",
    tipo_comprobante: i16 => "tipoComprobante",
    nro_comprobante: i32 => "nroComprobante",
    punto_venta: i32 => "puntoVenta",
} []);

record!(CondicionVenta "CondicionVenta" [] {
    codigo: i16 => "codigo",
    descripcion: Option<String> => "descripcion",
} []);

record!(TamberoSolicitud "TamberoSolicitud" [] {
    cuit: i64 => "cuit",
    iibb: Option<String> => "iibb",
} []);

record!(Tambo "Tambo" [] {
    nro_tambo_interno: i32 => "nroTamboInterno",
    nro_tambo_provincial: Option<i32> => "nroTamboProvincial",
    nro_renspa: String => "nroRenspa",
    ubicacion_tambo: UbicacionTambo => "ubicacionTambo",
    fecha_venc_cert_tuberculosis: String => "fechaVencCertTuberculosis",
    fecha_venc_cert_brucelosis: String => "fechaVencCertBrucelosis",
} []);

record!(UbicacionTambo "UbicacionTambo" [] {
    latitud: crate::FixedDecimal => "latitud",
    longitud: crate::FixedDecimal => "longitud",
    domicilio: String => "domicilio",
    cod_localidad: i32 => "codLocalidad",
    cod_provincia: i16 => "codProvincia",
    nombre_partido_depto: String => "nombrePartidoDepto",
    codigo_postal: i16 => "codigoPostal",
} []);

record!(BalanceLitrosPorcentajesSolidosSolicitud "BalanceLitrosPorcentajesSolidosSolicitud" [] {
    litros_remitidos: i64 => "litrosRemitidos",
    litros_decomisados: i64 => "litrosDecomisados",
    kg_grasa: crate::FixedDecimal => "kgGrasa",
    kg_proteina: crate::FixedDecimal => "kgProteina",
} []);

record!(ConceptosBasicosMercadoSolicitud "ConceptosBasicosMercadoSolicitud" [] {
    kg_produccion_gb: crate::FixedDecimal => "kgProduccionGB",
    precio_por_kg_produccion_gb: crate::FixedDecimal => "precioPorKgProduccionGB",
    kg_produccion_pr: crate::FixedDecimal => "kgProduccionPR",
    precio_por_kg_produccion_pr: crate::FixedDecimal => "precioPorKgProduccionPR",
} []);

record!(BonificacionPenalizacionSolicitud "BonificacionPenalizacionSolicitud" [] {
    cod_bonificacion_penalizacion: i32 => "codBonificacionPenalizacion",
    detalle: Option<String> => "detalle",
    resultado: Option<String> => "resultado",
    porcentaje_a_aplicar: Option<crate::FixedDecimal> => "porcentajeAAplicar",
    importe: Option<crate::FixedDecimal> => "importe",
} []);

record!(OtroImpuestoSolicitud "OtroImpuestoSolicitud" [] {
    tipo: i16 => "tipo",
    detalle: Option<String> => "detalle",
    alicuota: crate::FixedDecimal => "alicuota",
    base_imponible: crate::FixedDecimal => "baseImponible",
} []);

record!(GenerarLiquidacionResponse "GenerarLiquidacionResp" [] {
    respuesta: LiquidacionDetalleRespuesta => "respuesta",
} []);

record!(LiquidacionDetalleRespuesta "LiquidacionDetalleRespuesta" [] {
    liquidacion: Option<LiquidacionDetalle> => "liquidacion",
    errores: Option<Errores> => "errores",
} []);

record!(LiquidacionDetalle "LiquidacionDetalle" [] {
    encabezado: Option<EncabezadoLiquidacion> => "encabezado",
    ajuste: Option<LiquidacionAjustadaSolicitud> => "ajuste",
    tambero: Option<TamberoDetalle> => "tambero",
    tambo: Option<Tambo> => "tambo",
    balance_litros_porcentajes_solidos: Option<BalanceLitrosPorcentajesSolidosConsulta> => "balanceLitrosPorcentajesSolidos",
    concepto_basico_mercado_interno: Option<ConceptosBasicosMercadoConsulta> => "conceptoBasicoMercadoInterno",
    concepto_basico_mercado_externo: Option<ConceptosBasicosMercadoConsulta> => "conceptoBasicoMercadoExterno",
    bonificacion_penalizacion: Vec<BonificacionPenalizacionConsulta> => "bonificacionPenalizacion",
    otro_impuesto: Vec<OtroImpuestoConsulta> => "otroImpuesto",
    resumen_kg_remitidos: Option<ResumenKgRemitidos> => "resumenKgRemitidos",
    resumen_totales: Option<ResumenTotalesLiquidacion> => "resumenTotales",
    remito: Vec<String> => "remito",
    pdf: Option<String> => "pdf",
} []);

record!(EncabezadoLiquidacion "EncabezadoLiquidacion" [] {
    cae: Option<i64> => "cae",
    tipo_comprobante: Option<String> => "tipoComprobante",
    nro_comprobante: Option<i32> => "nroComprobante",
    fecha_comprobante: Option<String> => "fechaComprobante",
    periodo: Option<String> => "periodo",
    fecha_vencimiento: Option<String> => "fechaVencimiento",
    fecha: Option<String> => "fecha",
    punto_venta: Option<String> => "puntoVenta",
    iibb_adquirente: Option<String> => "iibbAdquirente",
    cuit_comprador: Option<String> => "cuitComprador",
    razon_social_comprador: Option<String> => "razonSocialComprador",
    domicilio_comprador: Option<String> => "domicilioComprador",
    domicilio_sede: Option<String> => "domicilioSede",
    inscripcion_registro_publico: Option<String> => "inscripcionRegistroPublico",
    situacion_iva_comprador: Option<String> => "situacionIVAComprador",
    inicio_actividades_comprador: Option<String> => "inicioActividadesComprador",
    condicion_venta: Vec<CondicionVenta> => "condicionVenta",
    datos_adicionales: Option<String> => "datosAdicionales",
} []);

record!(TamberoDetalle "TamberoDetalle" [] {
    razon_social: Option<String> => "razonSocial",
    domicilio_fiscal: Option<String> => "domicilioFiscal",
    localidad: Option<String> => "localidad",
    cod_postal: Option<String> => "codPostal",
    provincia: Option<String> => "provincia",
    situacion_iva: Option<String> => "situacionIVA",
    cuit: Option<String> => "cuit",
    iibb: Option<String> => "iibb",
} []);

record!(BalanceLitrosPorcentajesSolidosConsulta "BalanceLitrosPorcentajesSolidosConsulta" [] {
    litros_remitidos: Option<i64> => "litrosRemitidos",
    litros_decomisados: Option<i64> => "litrosDecomisados",
    litros_netos_liquidados: Option<i64> => "litrosNetosLiquidados",
    kg_grasa: Option<crate::Decimal> => "kgGrasa",
    kg_proteina: Option<crate::Decimal> => "kgProteina",
    kg_solidos_utiles: Option<crate::Decimal> => "kgSolidosUtiles",
    porcentaje_grasa: Option<crate::Decimal> => "porcentajeGrasa",
    porcentaje_proteina: Option<crate::Decimal> => "porcentajeProteina",
    porcentaje_solidos_utiles: Option<crate::Decimal> => "porcentajeSolidosUtiles",
    porcentaje_kg_solidos_utiles_mi: Option<crate::Decimal> => "porcentajeKgSolidosUtilesMI",
    porcentaje_kg_solidos_utiles_me: Option<crate::Decimal> => "porcentajeKgSolidosUtilesME",
} []);

record!(ConceptosBasicosMercadoConsulta "ConceptosBasicosMercadoConsulta" [] {
    kg_produccion_gb: Option<crate::Decimal> => "kgProduccionGB",
    precio_por_kg_produccion_gb: Option<crate::Decimal> => "precioPorKgProduccionGB",
    importe_produccion_gb: Option<crate::Decimal> => "importeProduccionGB",
    kg_produccion_pr: Option<crate::Decimal> => "kgProduccionPR",
    precio_por_kg_produccion_pr: Option<crate::Decimal> => "precioPorKgProduccionPR",
    importe_produccion_pr: Option<crate::Decimal> => "importeProduccionPR",
} []);

record!(BonificacionPenalizacionConsulta "BonificacionPenalizacionConsulta" [] {
    codigo: Option<String> => "codigo",
    descripcion: Option<String> => "descripcion",
    detalle: Option<String> => "detalle",
    resultado: Option<String> => "resultado",
    porcentaje: Option<crate::Decimal> => "porcentaje",
    importe: Option<crate::Decimal> => "importe",
} []);

record!(OtroImpuestoConsulta "OtroImpuestoConsulta" [] {
    codigo: Option<String> => "codigo",
    descripcion: Option<String> => "descripcion",
    alicuota: Option<crate::Decimal> => "alicuota",
    base_imponible: Option<crate::Decimal> => "baseImponible",
    detalle: Option<String> => "detalle",
    importe: Option<crate::Decimal> => "importe",
} []);

record!(ResumenKgRemitidos "ResumenKgRemitidos" [] {
    porcentaje_total_bonificaciones_por_calidad: Option<crate::Decimal> => "porcentajeTotalBonificacionesPorCalidad",
    porcentaje_total_penalizaciones_por_calidad: Option<crate::Decimal> => "porcentajeTotalPenalizacionesPorCalidad",
    porcentaje_total_bonificaciones_comerciales: Option<crate::Decimal> => "porcentajeTotalBonificacionesComerciales",
    porcentaje_total_debitos_comerciales: Option<crate::Decimal> => "porcentajeTotalDebitosComerciales",
    kg_solidos_utiles_mi: Option<crate::Decimal> => "kgSolidosUtilesMI",
    precio_promedio_por_kg_mi: Option<crate::Decimal> => "precioPromedioPorKgMI",
    importe_solidos_utiles_mi: Option<crate::Decimal> => "importeSolidosUtilesMI",
    kg_solidos_utiles_me: Option<crate::Decimal> => "kgSolidosUtilesME",
    precio_promedio_por_kg_me: Option<crate::Decimal> => "precioPromedioPorKgME",
    importe_solidos_utiles_me: Option<crate::Decimal> => "importeSolidosUtilesME",
    precio_promedio_por_kg_liquidacion: Option<crate::Decimal> => "precioPromedioPorKgLiquidacion",
} []);

record!(ResumenTotalesLiquidacion "ResumenTotalesLiquidacion" [] {
    total_basico: Option<crate::Decimal> => "totalBasico",
    total_bonificaciones_calidad: Option<crate::Decimal> => "totalBonificacionesCalidad",
    total_penalizaciones_calidad: Option<crate::Decimal> => "totalPenalizacionesCalidad",
    total_bonificaciones_comerciales: Option<crate::Decimal> => "totalBonificacionesComerciales",
    total_debitos_comerciales: Option<crate::Decimal> => "totalDebitosComerciales",
    total_otros_impuestos: Option<crate::Decimal> => "totalOtrosImpuestos",
    total_liquidacion: Option<crate::Decimal> => "totalLiquidacion",
    alicuota_iva: Option<crate::Decimal> => "alicuotaIVA",
    importe_iva: Option<crate::Decimal> => "importeIVA",
    total_neto_liquidacion: Option<crate::Decimal> => "totalNetoLiquidacion",
} []);

record!(ConsultarPuntosVenta "ConsultarPuntosVentaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarPuntosVentaResponse "ConsultarPuntosVentaResp" [] {
    respuesta: ConsultarPuntosVentaRespuesta => "respuesta",
} []);

record!(ConsultarPuntosVentaRespuesta "ConsultarPuntosVentaRespuesta" [] {
    punto_venta: Vec<CodigoDescripcion> => "puntoVenta",
    errores: Option<Errores> => "errores",
} []);

record!(ConsultarBonificacionesPenalizaciones "ConsultarBonificacionesPenalizacionesReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarBonificacionesPenalizacionesResponse "ConsultarBonificacionesPenalizacionesResp" [] {
    respuesta: ConsultarBonificacionesPenalizacionesRespuesta => "respuesta",
} []);

record!(ConsultarBonificacionesPenalizacionesRespuesta "ConsultarBonificacionesPenalizacionesRespuesta" [] {
    tipo: Vec<TipoBonificacionPenalizacionRespuesta> => "tipo",
    errores: Option<Errores> => "errores",
} []);

record!(TipoBonificacionPenalizacionRespuesta "TipoBonificacionPenalizacionRespuesta" [] {
    codigo: Option<String> => "codigo",
    descripcion: Option<String> => "descripcion",
    subtipo: Vec<SubTipoBonificacionPenalizacion> => "subtipo",
} []);

record!(SubTipoBonificacionPenalizacion "SubTipoBonificacionPenalizacion" [] {
    codigo: Option<String> => "codigo",
    descripcion: Option<String> => "descripcion",
    valor: Option<String> => "valor",
    signo: Option<String> => "signo",
} []);

record!(ConsultarOtrosImpuestos "ConsultarOtrosImpuestosReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarOtrosImpuestosResponse "ConsultarOtrosImpuestosResp" [] {
    respuesta: ConsultarOtrosImpuestosRespuesta => "respuesta",
} []);

record!(ConsultarOtrosImpuestosRespuesta "ConsultarOtrosImpuestosRespuesta" [] {
    otro_impuesto: Vec<CodigoDescripcion> => "otroImpuesto",
    errores: Option<Errores> => "errores",
} []);

record!(ConsultarLiquidacionPorCae "ConsultarLiquidacionPorCaeReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarLiquidacionPorCaeSolicitud => "solicitud",
} []);

record!(ConsultarLiquidacionPorCaeSolicitud "ConsultarLiquidacionPorCaeSolicitud" [] {
    cae: i64 => "cae",
    pdf: bool => "pdf",
} []);

record!(ConsultarLiquidacionPorCaeResponse "ConsultarLiquidacionPorCaeResp" [] {
    respuesta: LiquidacionDetalleRespuesta => "respuesta",
} []);

record!(ConsultarLiquidacionPorNroComprobante "ConsultarLiquidacionPorNroComprobanteReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarLiquidacionPorNroComprobanteSolicitud => "solicitud",
} []);

record!(ConsultarLiquidacionPorNroComprobanteSolicitud "ConsultarLiquidacionPorNroComprobanteSolicitud" [] {
    cuit_comprador: i64 => "cuitComprador",
    punto_venta: i32 => "puntoVenta",
    tipo_comprobante: i16 => "tipoComprobante",
    nro_comprobante: i32 => "nroComprobante",
    pdf: bool => "pdf",
} []);

record!(ConsultarLiquidacionPorNroComprobanteResponse "ConsultarLiquidacionPorNroComprobanteResp" [] {
    respuesta: LiquidacionDetalleRespuesta => "respuesta",
} []);

record!(ConsultarUltimoNroComprobantePorPtoVta "ConsultarUltimoNroComprobantePorPtoVtaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarUltNroComprobantePorPtoVtaSolicitud => "solicitud",
} []);

record!(ConsultarUltNroComprobantePorPtoVtaSolicitud "ConsultarUltNroComprobantePorPtoVtaSolicitud" [] {
    punto_venta: i32 => "puntoVenta",
    tipo_comprobante: i16 => "tipoComprobante",
} []);

record!(ConsultarUltimoNroComprobantePorPtoVtaResponse "ConsultarUltimoNroComprobantePorPtoVtaResp" [] {
    respuesta: ConsultarUltimoNroComprobantePorPtoVtaRespuesta => "respuesta",
} []);

record!(ConsultarUltimoNroComprobantePorPtoVtaRespuesta "ConsultarUltimoNroComprobantePorPtoVtaRespuesta" [] {
    nro_comprobante: i32 => "nroComprobante",
    errores: Option<Errores> => "errores",
} []);

operation!(Dummy => DummyResponse, "dummy", "", "DummyResp", "http://serviciosjava.afip.gob.ar/wslum/dummy", false, false);
operation!(ConsultarProvincias => ConsultarProvinciasResponse, "consultarProvincias", "m:ConsultarProvinciasReq", "ConsultarProvinciasResp", "http://serviciosjava.afip.gob.ar/wslum/consultarProvincias", true, false);
operation!(ConsultarLocalidadesPorProvincia => ConsultarLocalidadesPorProvinciaResponse, "consultarLocalidadesPorProvincia", "m:ConsultarLocalidadesPorProvinciaReq", "ConsultarLocalidadesPorProvinciaResp", "http://serviciosjava.afip.gob.ar/wslum/consultarLocalidadesPorProvincia", true, false);
operation!(GenerarLiquidacion => GenerarLiquidacionResponse, "generarLiquidacion", "m:GenerarLiquidacionReq", "GenerarLiquidacionResp", "http://serviciosjava.afip.gob.ar/wslum/generarLiquidacion", true, true);
operation!(ConsultarPuntosVenta => ConsultarPuntosVentaResponse, "consultarPuntosVenta", "m:ConsultarPuntosVentaReq", "ConsultarPuntosVentaResp", "http://serviciosjava.afip.gob.ar/wslum/consultarPuntosVenta", true, false);
operation!(ConsultarBonificacionesPenalizaciones => ConsultarBonificacionesPenalizacionesResponse, "consultarBonificacionesPenalizaciones", "m:ConsultarBonificacionesPenalizacionesReq", "ConsultarBonificacionesPenalizacionesResp", "http://serviciosjava.afip.gob.ar/wslum/consultarBonificacionesPenalizaciones", true, false);
operation!(ConsultarOtrosImpuestos => ConsultarOtrosImpuestosResponse, "consultarOtrosImpuestos", "m:ConsultarOtrosImpuestosReq", "ConsultarOtrosImpuestosResp", "http://serviciosjava.afip.gob.ar/wslum/consultarOtrosImpuestos", true, false);
operation!(ConsultarLiquidacionPorCae => ConsultarLiquidacionPorCaeResponse, "consultarLiquidacionPorCae", "m:ConsultarLiquidacionPorCaeReq", "ConsultarLiquidacionPorCaeResp", "http://serviciosjava.afip.gob.ar/wslum/consultarLiquidacionPorCae", true, false);
operation!(ConsultarLiquidacionPorNroComprobante => ConsultarLiquidacionPorNroComprobanteResponse, "consultarLiquidacionPorNroComprobante", "m:ConsultarLiquidacionPorNroComprobanteReq", "ConsultarLiquidacionPorNroComprobanteResp", "http://serviciosjava.afip.gob.ar/wslum/consultarLiquidacionPorNroComprobante", true, false);
operation!(ConsultarUltimoNroComprobantePorPtoVta => ConsultarUltimoNroComprobantePorPtoVtaResponse, "consultarUltimoNroComprobantePorPtoVta", "m:ConsultarUltimoNroComprobantePorPtoVtaReq", "ConsultarUltimoNroComprobantePorPtoVtaResp", "http://serviciosjava.afip.gob.ar/wslum/consultarUltimoNroComprobantePorPtoVta", true, false);
