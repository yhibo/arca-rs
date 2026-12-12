//! Typed wslsp requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wslsp",
    namespace: "http://serviciosjava.afip.gob.ar/wslsp/",
    sandbox: "https://fwshomo.afip.gov.ar/wslsp/LspService",
    production: "https://serviciosjava.afip.gob.ar/wslsp/LspService",
    ticket: "wslsp",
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
    metadata: Option<Metadata> => "metadata",
} []);

record!(ConsultarPuntosVenta "ConsultarPuntosVentaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarPuntosVentaResponse "ConsultarPuntosVentaResp" [] {
    respuesta: ConsultarPuntosVentaRespuesta => "respuesta",
} []);

record!(ConsultarPuntosVentaRespuesta "ConsultarPuntosVentaRespuesta" [] {
    punto_venta: Vec<CodigoDescripcion> => "puntoVenta",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(ConsultarUltimoNroComprobantePorPtoVta "ConsultarUltimoNroComprobantePorPtoVtaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarUltNroComprobantePorPtoVtaSolicitud => "solicitud",
} []);

record!(ConsultarUltNroComprobantePorPtoVtaSolicitud "ConsultarUltNroComprobantePorPtoVtaSolicitud" [] {
    punto_venta: i32 => "puntoVenta",
    tipo_comprobante: i16 => "tipoComprobante",
} []);

record!(ConsultarUltimoNroComprobantePorPtoVtaResponse "ConsultarUltimoNroComprobantePorPtoVtaResp" [] {
    respuesta: ConsultarUltNroComprobantePorPtoVtaRespuesta => "respuesta",
} []);

record!(ConsultarUltNroComprobantePorPtoVtaRespuesta "ConsultarUltNroComprobantePorPtoVtaRespuesta" [] {
    nro_comprobante: i64 => "nroComprobante",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(ConsultarOperaciones "ConsultarOperacionesReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarOperacionesResponse "ConsultarOperacionesResp" [] {
    respuesta: ConsultarOperacionesRespuesta => "respuesta",
} []);

record!(ConsultarOperacionesRespuesta "ConsultarOperacionesRespuesta" [] {
    operacion: Vec<CodigoDescripcion> => "operacion",
    operacion_porcina: Vec<CodigoDescripcion> => "operacionPorcina",
    operacion_avicola: Vec<CodigoDescripcion> => "operacionAvicola",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(ConsultarTiposComprobante "ConsultarTiposComprobanteReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarTiposComprobanteResponse "ConsultarTiposComprobanteResp" [] {
    respuesta: ConsultarTiposComprobanteRespuesta => "respuesta",
} []);

record!(ConsultarTiposComprobanteRespuesta "ConsultarTiposComprobanteRespuesta" [] {
    tipo_comprobante: Vec<CodigoDescripcion> => "tipoComprobante",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(ConsultarTiposLiquidacion "ConsultarTiposLiquidacionReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarTiposLiquidacionResponse "ConsultarTiposLiquidacionResp" [] {
    respuesta: ConsultarTiposLiquidacionRespuesta => "respuesta",
} []);

record!(ConsultarTiposLiquidacionRespuesta "ConsultarTiposLiquidacionRespuesta" [] {
    tipo_liquidacion: Vec<CodigoDescripcion> => "tipoLiquidacion",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(ConsultarCaracteresParticipante "ConsultarCaracteresParticipanteReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarCaracteresParticipanteResponse "ConsultarCaracteresParticipanteResp" [] {
    respuesta: ConsultarCaracteresParticipanteRespuesta => "respuesta",
} []);

record!(ConsultarCaracteresParticipanteRespuesta "ConsultarCaracteresParticipanteRespuesta" [] {
    caracter: Vec<CodigoDescripcion> => "caracter",
    caracter_porcino: Vec<CodigoDescripcion> => "caracterPorcino",
    caracter_avicola: Vec<CodigoDescripcion> => "caracterAvicola",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(ConsultarCategorias "ConsultarCategoriasReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarCategoriasResponse "ConsultarCategoriasResp" [] {
    respuesta: ConsultarCategoriasRespuesta => "respuesta",
} []);

record!(ConsultarCategoriasRespuesta "ConsultarCategoriasRespuesta" [] {
    categoria: Vec<CodigoDescripcion> => "categoria",
    categoria_porcina: Vec<CodigoDescripcion> => "categoriaPorcina",
    categoria_avicola: Vec<CodigoDescripcion> => "categoriaAvicola",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(ConsultarCategoriasPorMotivo "ConsultarCategoriasPorMotivoReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarCategoriasPorMotivoSolicitud => "solicitud",
} []);

record!(ConsultarCategoriasPorMotivoSolicitud "ConsultarCategoriasPorMotivoSolicitud" [] {
    especie: i32 => "especie",
    motivo: i16 => "motivo",
} []);

record!(ConsultarCategoriasPorMotivoResponse "ConsultarCategoriasPorMotivoResp" [] {
    respuesta: ConsultarCategoriasRespuesta => "respuesta",
} []);

record!(ConsultarMotivos "ConsultarMotivosReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarMotivosResponse "ConsultarMotivosResp" [] {
    respuesta: ConsultarMotivosRespuesta => "respuesta",
} []);

record!(ConsultarMotivosRespuesta "ConsultarMotivosRespuesta" [] {
    motivo: Vec<CodigoDescripcion> => "motivo",
    motivo_porcino: Vec<CodigoDescripcion> => "motivoPorcino",
    motivo_avicola: Vec<CodigoDescripcion> => "motivoAvicola",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(ConsultarRazas "ConsultarRazasReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarRazasResponse "ConsultarRazasResp" [] {
    respuesta: ConsultarRazasRespuesta => "respuesta",
} []);

record!(ConsultarRazasRespuesta "ConsultarRazasRespuesta" [] {
    raza: Vec<CodigoDescripcion> => "raza",
    raza_porcina: Vec<CodigoDescripcion> => "razaPorcina",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(ConsultarCortes "ConsultarCortesReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarCortesResponse "ConsultarCortesResp" [] {
    respuesta: ConsultarCortesRespuesta => "respuesta",
} []);

record!(ConsultarCortesRespuesta "ConsultarCortesRespuesta" [] {
    corte: Vec<CodigoDescripcion> => "corte",
    corte_porcino: Vec<CodigoDescripcion> => "cortePorcino",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(ConsultarGastos "ConsultarGastosReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarGastosResponse "ConsultarGastosResp" [] {
    respuesta: ConsultarGastosRespuesta => "respuesta",
} []);

record!(ConsultarGastosRespuesta "ConsultarGastosRespuesta" [] {
    gasto: Vec<CodigoDescripcion> => "gasto",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(ConsultarTributos "ConsultarTributosReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarTributosResponse "ConsultarTributosResp" [] {
    respuesta: ConsultarTributosRespuesta => "respuesta",
} []);

record!(ConsultarTributosRespuesta "ConsultarTributosRespuesta" [] {
    tributo: Vec<CodigoDescripcion> => "tributo",
    tributo_porcino: Vec<CodigoDescripcion> => "tributoPorcino",
    tributo_avicola: Vec<CodigoDescripcion> => "tributoAvicola",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(GenerarLiquidacion "GenerarLiquidacionReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    solicitud: GenerarLiquidacionSolicitud => "solicitud",
} []);

record!(GenerarLiquidacionSolicitud "GenerarLiquidacionSolicitud" [] {
    cod_operacion: i16 => "codOperacion",
    emisor: EmisorSolicitud => "emisor",
    receptor: ReceptorSolicitud => "receptor",
    datos_liquidacion: DatosLiquidacionSolicitud => "datosLiquidacion",
    guia: Vec<GuiaSolicitud> => "guia",
    dte: Vec<DteSolicitud> => "dte",
    remito: Vec<RemitoSolicitud> => "remito",
    item_detalle_liquidacion: Vec<ItemDetalleLiquidacionSolicitud> => "itemDetalleLiquidacion",
    gasto: Vec<GastoSolicitud> => "gasto",
    tributo: Vec<TributoSolicitud> => "tributo",
    datos_adicionales: Option<String> => "datosAdicionales",
} [] validate_cardinality {
    occurs(item_detalle_liquidacion, 1..);
});

record!(EmisorSolicitud "EmisorSolicitud" [] {
    punto_venta: i32 => "puntoVenta",
    tipo_comprobante: i16 => "tipoComprobante",
    nro_comprobante: i32 => "nroComprobante",
    cod_caracter: i16 => "codCaracter",
    fecha_inicio_actividades: String => "fechaInicioActividades",
    iibb: Option<String> => "iibb",
    nro_ruca: Option<i64> => "nroRUCA",
    nro_renspa: Option<String> => "nroRenspa",
    cuit_autorizado: Option<i64> => "cuitAutorizado",
} []);

record!(ReceptorSolicitud "ReceptorSolicitud" [] {
    cod_caracter: i16 => "codCaracter",
    operador: ReceptorOperadorSolicitud => "operador",
} []);

record!(ReceptorOperadorSolicitud "ReceptorOperadorSolicitud" [] {
    cuit: i64 => "cuit",
    iibb: Option<String> => "iibb",
    nro_ruca: Option<i64> => "nroRUCA",
    nro_renspa: Option<String> => "nroRenspa",
    cuit_autorizado: Option<i64> => "cuitAutorizado",
} []);

record!(DatosLiquidacionSolicitud "DatosLiquidacionSolicitud" [] {
    fecha_comprobante: String => "fechaComprobante",
    fecha_operacion: String => "fechaOperacion",
    lugar_realizacion: Option<String> => "lugarRealizacion",
    cod_motivo: i16 => "codMotivo",
    fecha_recepcion: Option<String> => "fechaRecepcion",
    fecha_faena: Option<String> => "fechaFaena",
    frigorifico: Option<FrigorificoSolicitud> => "frigorifico",
} []);

record!(FrigorificoSolicitud "FrigorificoSolicitud" [] {
    cuit: i64 => "cuit",
    nro_planta: i32 => "nroPlanta",
} []);

record!(GuiaSolicitud "GuiaSolicitud" [] {
    nro_guia: String => "nroGuia",
} []);

record!(DteSolicitud "DTESolicitud" [] {
    nro_dte: String => "nroDTE",
    nro_renspa: Option<String> => "nroRenspa",
} []);

record!(RemitoSolicitud "RemitoSolicitud" [] {
    nro_remito: String => "nroRemito",
} []);

record!(ItemDetalleLiquidacionSolicitud "ItemDetalleLiquidacionSolicitud" [] {
    cuit_cliente: Option<i64> => "cuitCliente",
    cod_categoria: i64 => "codCategoria",
    tipo_liquidacion: i16 => "tipoLiquidacion",
    cantidad: i32 => "cantidad",
    precio_unitario: crate::FixedDecimal => "precioUnitario",
    alicuota_iva: Option<crate::FixedDecimal> => "alicuotaIVA",
    tipo_iva_nulo: Option<String> => "tipoIVANulo",
    cantidad_cabezas: Option<i32> => "cantidadCabezas",
    raza: Option<Raza> => "raza",
    nro_tropa: Option<i64> => "nroTropa",
    cod_corte: Option<i16> => "codCorte",
    cantidad_kg_vivo: Option<i32> => "cantidadKgVivo",
    cantidad_por_corte: Option<i32> => "cantidadPorCorte",
    precio_recupero: Option<crate::FixedDecimal> => "precioRecupero",
    liquidacion_compra_asociada: Vec<LiquidacionCompraAsociada> => "liquidacionCompraAsociada",
} []);

record!(Raza "Raza" [] {
    cod_raza: i16 => "codRaza",
    detalle: Option<String> => "detalle",
} []);

record!(LiquidacionCompraAsociada "LiquidacionCompraAsociada" [] {
    tipo_comprobante: i16 => "tipoComprobante",
    punto_venta: i32 => "puntoVenta",
    nro_comprobante: i32 => "nroComprobante",
    nro_item: i16 => "nroItem",
    cantidad_asociada: i32 => "cantidadAsociada",
} []);

record!(GastoSolicitud "GastoSolicitud" [] {
    cod_gasto: i16 => "codGasto",
    descripcion: Option<String> => "descripcion",
    base_imponible: Option<crate::FixedDecimal> => "baseImponible",
    alicuota: Option<crate::FixedDecimal> => "alicuota",
    importe: Option<crate::FixedDecimal> => "importe",
    alicuota_iva: Option<crate::FixedDecimal> => "alicuotaIVA",
    tipo_iva_nulo: Option<String> => "tipoIVANulo",
} []);

record!(TributoSolicitud "TributoSolicitud" [] {
    cod_tributo: i16 => "codTributo",
    descripcion: Option<String> => "descripcion",
    base_imponible: Option<crate::FixedDecimal> => "baseImponible",
    alicuota: Option<crate::FixedDecimal> => "alicuota",
    importe: Option<crate::FixedDecimal> => "importe",
} []);

record!(GenerarLiquidacionResponse "GenerarLiquidacionResp" [] {
    respuesta: LiquidacionDetalleRespuesta => "respuesta",
} []);

record!(LiquidacionDetalleRespuesta "LiquidacionDetalleRespuesta" [] {
    cabecera: Option<CabeceraLiquidacionRespuesta> => "cabecera",
    ajuste: Option<AjusteRespuesta> => "ajuste",
    emisor: Option<EmisorRespuesta> => "emisor",
    receptor: Option<ReceptorRespuesta> => "receptor",
    datos_liquidacion: Option<DatosLiquidacionRespuesta> => "datosLiquidacion",
    guia: Vec<GuiaRespuesta> => "guia",
    dte: Vec<DteRespuesta> => "dte",
    remito: Vec<RemitoRespuesta> => "remito",
    item_detalle_liquidacion: Vec<ItemDetalleLiquidacionRespuesta> => "itemDetalleLiquidacion",
    gasto: Vec<GastoRespuesta> => "gasto",
    tributo: Vec<TributoRespuesta> => "tributo",
    datos_adicionales: Option<String> => "datosAdicionales",
    resumen_totales: Option<ResumenTotalesRespuesta> => "resumenTotales",
    pdf: Option<String> => "pdf",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(CabeceraLiquidacionRespuesta "CabeceraLiquidacionRespuesta" [] {
    cod_operacion: Option<i32> => "codOperacion",
    cae: Option<i64> => "cae",
    fecha_vencimiento_cae: Option<String> => "fechaVencimientoCae",
    nro_codigo_barras: Option<String> => "nroCodigoBarras",
    fecha_proceso_afip: Option<String> => "fechaProcesoAFIP",
} []);

record!(AjusteRespuesta "AjusteRespuesta" [] {
    tipo_ajuste: Option<String> => "tipoAjuste",
    modo_ajuste: Option<String> => "modoAjuste",
    comprobante_ajustado: Option<ComprobanteAAjustar> => "comprobanteAjustado",
} []);

record!(ComprobanteAAjustar "ComprobanteAAjustar" [] {
    tipo_comprobante: i16 => "tipoComprobante",
    punto_venta: i32 => "puntoVenta",
    nro_comprobante: i32 => "nroComprobante",
} []);

record!(EmisorRespuesta "EmisorRespuesta" [] {
    punto_venta: Option<i32> => "puntoVenta",
    tipo_comprobante: Option<i32> => "tipoComprobante",
    nro_comprobante: Option<i32> => "nroComprobante",
    cod_caracter: Option<i32> => "codCaracter",
    fecha_inicio_actividades: Option<String> => "fechaInicioActividades",
    razon_social: Option<String> => "razonSocial",
    iibb: Option<String> => "iibb",
    domicilio_punto_venta: Option<String> => "domicilioPuntoVenta",
    situacion_iva: Option<String> => "situacionIVA",
    nro_ruca: Option<i32> => "nroRUCA",
    nro_renspa: Option<String> => "nroRenspa",
    cuit_autorizado: Option<i64> => "cuitAutorizado",
    nombre_autorizado: Option<String> => "nombreAutorizado",
} []);

record!(ReceptorRespuesta "ReceptorRespuesta" [] {
    cuit: Option<i64> => "cuit",
    nombre: Option<String> => "nombre",
    cod_caracter: Option<i32> => "codCaracter",
    iibb: Option<String> => "iibb",
    fecha_inicio_actividades: Option<String> => "fechaInicioActividades",
    nro_renspa: Option<String> => "nroRenspa",
    nro_ruca: Option<i32> => "nroRUCA",
    cuit_autorizado: Option<i64> => "cuitAutorizado",
    nombre_autorizado: Option<String> => "nombreAutorizado",
    situacion_iva: Option<String> => "situacionIVA",
    domicilio: Option<String> => "domicilio",
    nombre_localidad: Option<String> => "nombreLocalidad",
    cod_provincia: Option<i32> => "codProvincia",
    codigo_postal: Option<i32> => "codigoPostal",
} []);

record!(DatosLiquidacionRespuesta "DatosLiquidacionRespuesta" [] {
    fecha_comprobante: Option<String> => "fechaComprobante",
    fecha_operacion: Option<String> => "fechaOperacion",
    lugar_realizacion: Option<String> => "lugarRealizacion",
    cod_motivo: Option<i32> => "codMotivo",
    fecha_recepcion: Option<String> => "fechaRecepcion",
    fecha_faena: Option<String> => "fechaFaena",
    frigorifico: Option<FrigorificoRespuesta> => "frigorifico",
} []);

record!(FrigorificoRespuesta "FrigorificoRespuesta" [] {
    cuit: Option<i64> => "cuit",
    razon_social: Option<String> => "razonSocial",
    nro_planta: Option<i32> => "nroPlanta",
} []);

record!(GuiaRespuesta "GuiaRespuesta" [] {
    nro_guia: Option<String> => "nroGuia",
} []);

record!(DteRespuesta "DTERespuesta" [] {
    nro_dte: Option<String> => "nroDTE",
    nro_renspa: Option<String> => "nroRenspa",
} []);

record!(RemitoRespuesta "RemitoRespuesta" [] {
    nro_remito: Option<String> => "nroRemito",
} []);

record!(ItemDetalleLiquidacionRespuesta "ItemDetalleLiquidacionRespuesta" [] {
    nro_item: Option<i32> => "nroItem",
    cuit_cliente: Option<i64> => "cuitCliente",
    cod_categoria: Option<i32> => "codCategoria",
    cantidad: Option<i32> => "cantidad",
    cantidad_cabezas: Option<i32> => "cantidadCabezas",
    raza: Option<Raza> => "raza",
    tipo_liquidacion: Option<i32> => "tipoLiquidacion",
    precio_unitario: Option<crate::FixedDecimal> => "precioUnitario",
    alicuota_iva: Option<crate::Decimal> => "alicuotaIVA",
    tipo_iva_nulo: Option<String> => "tipoIVANulo",
    nro_tropa: Option<i64> => "nroTropa",
    cantidad_kg_vivo: Option<i32> => "cantidadKgVivo",
    cantidad_por_corte: Option<i32> => "cantidadPorCorte",
    precio_recupero: Option<crate::FixedDecimal> => "precioRecupero",
    cod_corte: Option<i32> => "codCorte",
    unidad_medida: Option<String> => "unidadMedida",
    importe_bruto: Option<crate::FixedDecimal> => "importeBruto",
    importe_iva: Option<crate::FixedDecimal> => "importeIVA",
    promedio_kg_vivo: Option<crate::FixedDecimal> => "promedioKgVivo",
    promedio_um: Option<crate::FixedDecimal> => "promedioUM",
    rinde: Option<crate::FixedDecimal> => "rinde",
    precio_kg_vivo: Option<crate::FixedDecimal> => "precioKgVivo",
    importe_total: Option<crate::FixedDecimal> => "importeTotal",
    liquidacion_compra_asociada: Vec<LiquidacionCompraAsociada> => "liquidacionCompraAsociada",
} []);

record!(GastoRespuesta "GastoRespuesta" [] {
    cod_gasto: Option<i32> => "codGasto",
    descripcion: Option<String> => "descripcion",
    base_imponible: Option<crate::FixedDecimal> => "baseImponible",
    alicuota: Option<crate::Decimal> => "alicuota",
    importe: Option<crate::FixedDecimal> => "importe",
    alicuota_iva: Option<crate::Decimal> => "alicuotaIVA",
    importe_iva: Option<crate::FixedDecimal> => "importeIVA",
    tipo_iva_nulo: Option<String> => "tipoIVANulo",
} []);

record!(TributoRespuesta "TributoRespuesta" [] {
    cod_tributo: Option<i32> => "codTributo",
    descripcion: Option<String> => "descripcion",
    base_imponible: Option<crate::FixedDecimal> => "baseImponible",
    alicuota: Option<crate::Decimal> => "alicuota",
    importe: Option<crate::FixedDecimal> => "importe",
} []);

record!(ResumenTotalesRespuesta "ResumenTotalesRespuesta" [] {
    importe_bruto: Option<crate::FixedDecimal> => "importeBruto",
    importe_iva_sobre_bruto: Option<crate::FixedDecimal> => "importeIVASobreBruto",
    importe_total_gastos: Option<crate::FixedDecimal> => "importeTotalGastos",
    importe_iva_sobre_gastos: Option<crate::FixedDecimal> => "importeIVASobreGastos",
    importe_total_tributos: Option<crate::FixedDecimal> => "importeTotalTributos",
    importe_bonificaciones: Option<crate::FixedDecimal> => "importeBonificaciones",
    importe_penalizaciones: Option<crate::FixedDecimal> => "importePenalizaciones",
    importe_total_neto: Option<crate::FixedDecimal> => "importeTotalNeto",
} []);

record!(ConsultarLiquidacionPorNroComprobante "ConsultarLiquidacionPorNroComprobanteReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarLiquidacionPorNroComprobanteSolicitud => "solicitud",
} []);

record!(ConsultarLiquidacionPorNroComprobanteSolicitud "ConsultarLiquidacionPorNroComprobanteSolicitud" [] {
    punto_venta: i32 => "puntoVenta",
    tipo_comprobante: i16 => "tipoComprobante",
    nro_comprobante: i32 => "nroComprobante",
} []);

record!(ConsultarLiquidacionPorNroComprobanteResponse "ConsultarLiquidacionPorNroComprobanteResp" [] {
    respuesta: LiquidacionDetalleRespuesta => "respuesta",
} []);

record!(GenerarAjuste "GenerarAjusteReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    solicitud: GenerarAjusteSolicitud => "solicitud",
} []);

record!(GenerarAjusteSolicitud "GenerarAjusteSolicitud" [] {
    tipo_ajuste: String => "tipoAjuste",
    fecha_comprobante: String => "fechaComprobante",
    emisor: EmisorAjusteSolicitud => "emisor",
    item_detalle_ajuste_liquidacion: Vec<ItemDetalleAjusteSolicitud> => "itemDetalleAjusteLiquidacion",
    ajuste_financiero: Option<AjusteFinancieroSolicitud> => "ajusteFinanciero",
    datos_adicionales: Option<String> => "datosAdicionales",
} []);

record!(EmisorAjusteSolicitud "EmisorAjusteSolicitud" [] {
    punto_venta: i32 => "puntoVenta",
    nro_comprobante: i32 => "nroComprobante",
    comprobante_a_ajustar: ComprobanteAAjustar => "comprobanteAAjustar",
} []);

record!(ItemDetalleAjusteSolicitud "ItemDetalleAjusteSolicitud" [] {
    nro_item_ajustar: i16 => "nroItemAjustar",
    ajuste_fisico: Option<AjusteFisicoSolicitud> => "ajusteFisico",
    ajuste_monetario: Option<AjusteMonetarioSolicitud> => "ajusteMonetario",
    ajuste_compra_asociada: Vec<LiquidacionCompraAsociada> => "ajusteCompraAsociada",
} []);

record!(AjusteFisicoSolicitud "AjusteFisicoSolicitud" [] {
    cantidad: i32 => "cantidad",
    cantidad_cabezas: Option<i32> => "cantidadCabezas",
    cantidad_kg_vivo: Option<i32> => "cantidadKgVivo",
    cantidad_por_corte: Option<i32> => "cantidadPorCorte",
} []);

record!(AjusteMonetarioSolicitud "AjusteMonetarioSolicitud" [] {
    precio_unitario: crate::FixedDecimal => "precioUnitario",
    precio_recupero: Option<crate::FixedDecimal> => "precioRecupero",
} []);

record!(AjusteFinancieroSolicitud "AjusteFinancieroSolicitud" [] {
    gasto: Vec<GastoSolicitud> => "gasto",
    tributo: Vec<TributoSolicitud> => "tributo",
} []);

record!(GenerarAjusteResponse "GenerarAjusteResp" [] {
    respuesta: LiquidacionDetalleRespuesta => "respuesta",
} []);

record!(ConsultarConceptosAvicola "ConsultarConceptosAvicolaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarConceptosAvicolaResponse "ConsultarConceptosAvicolaResp" [] {
    respuesta: ConsultarConceptosAvicolaRespuesta => "respuesta",
} []);

record!(ConsultarConceptosAvicolaRespuesta "ConsultarConceptosAvicolaRespuesta" [] {
    concepto: Vec<TipoConceptoAvicolaRespuesta> => "concepto",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(TipoConceptoAvicolaRespuesta "TipoConceptoAvicolaRespuesta" [] {
    codigo: Option<i32> => "codigo",
    tipo: Option<String> => "tipo",
    descripcion: Option<String> => "descripcion",
} []);

record!(GenerarLiquidacionAvicola "GenerarLiquidacionAvicolaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    solicitud: GenerarLiquidacionAvicolaSolicitud => "solicitud",
} []);

record!(GenerarLiquidacionAvicolaSolicitud "GenerarLiquidacionAvicolaSolicitud" [] {
    cod_operacion: i16 => "codOperacion",
    emisor: EmisorAvicolaSolicitud => "emisor",
    receptor: ReceptorAvicolaSolicitud => "receptor",
    datos_liquidacion: DatosLiquidacionAvicolaSolicitud => "datosLiquidacion",
    dte: Vec<DteAvicolaSolicitud> => "dte",
    remito: Vec<RemitoSolicitud> => "remito",
    item_detalle_liquidacion: Vec<ItemDetalleLiquidacionAvicolaSolicitud> => "itemDetalleLiquidacion",
    resultado_productivo: Option<ResultadoProductivoAvicolaSolicitud> => "resultadoProductivo",
    bonificaciones_penalizaciones: Vec<BonificacionPenalizacionAvicola> => "bonificacionesPenalizaciones",
    gasto: Vec<GastoSolicitud> => "gasto",
    tributo: Vec<TributoSolicitud> => "tributo",
    datos_adicionales: Option<String> => "datosAdicionales",
} [] validate_cardinality {
    occurs(item_detalle_liquidacion, 1..);
});

record!(EmisorAvicolaSolicitud "EmisorAvicolaSolicitud" [] {
    punto_venta: i32 => "puntoVenta",
    tipo_comprobante: i16 => "tipoComprobante",
    nro_comprobante: i32 => "nroComprobante",
    cod_caracter: i16 => "codCaracter",
    fecha_inicio_actividades: String => "fechaInicioActividades",
    iibb: Option<String> => "iibb",
    nro_ruca: Option<i64> => "nroRUCA",
    nro_renspa: Option<String> => "nroRenspa",
} []);

record!(ReceptorAvicolaSolicitud "ReceptorAvicolaSolicitud" [] {
    cod_caracter: i16 => "codCaracter",
    tipo_doc: i16 => "tipoDoc",
    nro_doc: i64 => "nroDoc",
    iibb: Option<String> => "iibb",
    nombre_apellido: Option<String> => "nombreApellido",
    domicilio: Option<String> => "domicilio",
    nombre_localidad: Option<String> => "nombreLocalidad",
    cod_provincia: Option<i16> => "codProvincia",
    codigo_postal: Option<i16> => "codigoPostal",
    nro_ruca: Option<i64> => "nroRUCA",
    nro_renspa: Option<String> => "nroRenspa",
} []);

record!(DatosLiquidacionAvicolaSolicitud "DatosLiquidacionAvicolaSolicitud" [] {
    fecha_comprobante: String => "fechaComprobante",
    fecha_operacion: String => "fechaOperacion",
    cod_motivo: i16 => "codMotivo",
    granja: Option<DatosGranjaAvicola> => "granja",
    condicion_venta: Vec<CondicionVentaSolicitud> => "condicionVenta",
} [] validate_cardinality {
    occurs(condicion_venta, 1..);
});

record!(DatosGranjaAvicola "DatosGranjaAvicola" [] {
    nro_granja: i64 => "nroGranja",
    denominacion_granja: String => "denominacionGranja",
    nro_lote_crianza: Option<i64> => "nroLoteCrianza",
    renspa_granja: String => "renspaGranja",
    domicilio_granja: String => "domicilioGranja",
    partido_granja: String => "partidoGranja",
    cod_localidad_granja: i32 => "codLocalidadGranja",
    cod_provincia_granja: i16 => "codProvinciaGranja",
    codigo_postal_granja: i16 => "codigoPostalGranja",
    latitud_granja: crate::FixedDecimal => "latitudGranja",
    longitud_granja: crate::FixedDecimal => "longitudGranja",
} []);

record!(CondicionVentaSolicitud "CondicionVentaSolicitud" [] {
    codigo: i32 => "codigo",
    detalle: Option<String> => "detalle",
} []);

record!(DteAvicolaSolicitud "DTEAvicolaSolicitud" [] {
    tipo_dte: String => "tipoDTE",
    nro_dte: String => "nroDTE",
} []);

record!(ItemDetalleLiquidacionAvicolaSolicitud "ItemDetalleLiquidacionAvicolaSolicitud" [] {
    cuit_cliente: Option<i64> => "cuitCliente",
    tipo_liquidacion: i16 => "tipoLiquidacion",
    cod_categoria: Option<i64> => "codCategoria",
    cantidad: i32 => "cantidad",
    cantidad_cabezas: Option<i32> => "cantidadCabezas",
    cantidad_kg_vivo: Option<i32> => "cantidadKgVivo",
    tipo_carne_aviar: Option<i16> => "tipoCarneAviar",
    precio_unitario: crate::FixedDecimal => "precioUnitario",
    alicuota_iva: Option<crate::FixedDecimal> => "alicuotaIVA",
    liquidacion_compra_asociada: Vec<LiquidacionCompraAsociada> => "liquidacionCompraAsociada",
} []);

record!(ResultadoProductivoAvicolaSolicitud "ResultadoProductivoAvicolaSolicitud" [] {
    bb_ingresados: i32 => "bbIngresados",
    cantidad_cabezas_aves_vivas_salidas: Option<i32> => "cantidadCabezasAvesVivasSalidas",
    cantidad_kilos_aves_vivas_salidas: Option<i32> => "cantidadKilosAvesVivasSalidas",
    cantidad_cabezas_aves_faenadas: i32 => "cantidadCabezasAvesFaenadas",
    cantidad_kilos_aves_faenadas: i32 => "cantidadKilosAvesFaenadas",
    edad: i16 => "edad",
    kilos_consumo_alimento_balanceado: i32 => "kilosConsumoAlimentoBalanceado",
    fep: crate::FixedDecimal => "fep",
} []);

record!(BonificacionPenalizacionAvicola "BonificacionPenalizacionAvicola" [] {
    codigo: i32 => "codigo",
    detalle: Option<String> => "detalle",
    importe: crate::FixedDecimal => "importe",
} []);

record!(GenerarLiquidacionAvicolaResponse "GenerarLiquidacionAvicolaResp" [] {
    respuesta: LiquidacionAvicolaDetalleRespuesta => "respuesta",
} []);

record!(LiquidacionAvicolaDetalleRespuesta "LiquidacionAvicolaDetalleRespuesta" [] {
    cabecera: Option<CabeceraLiquidacionRespuesta> => "cabecera",
    emisor: Option<EmisorAvicolaRespuesta> => "emisor",
    receptor: Option<ReceptorAvicolaRespuesta> => "receptor",
    datos_liquidacion: Option<DatosLiquidacionAvicolaRespuesta> => "datosLiquidacion",
    dte: Vec<DteAvicolaRespuesta> => "dte",
    remito: Vec<RemitoRespuesta> => "remito",
    item_detalle_liquidacion: Vec<ItemDetalleLiquidacionAvicolaRespuesta> => "itemDetalleLiquidacion",
    resultado_productivo: Option<ResultadoProductivoAvicolaRespuesta> => "resultadoProductivo",
    bonificacion_penalizacion: Vec<BonificacionPenalizacionAvicola> => "bonificacionPenalizacion",
    gasto: Vec<GastoRespuesta> => "gasto",
    tributo: Vec<TributoRespuesta> => "tributo",
    datos_adicionales: Option<String> => "datosAdicionales",
    resumen_totales: Option<ResumenTotalesRespuesta> => "resumenTotales",
    pdf: Option<String> => "pdf",
    errores: Option<Errores> => "errores",
    metadata: Option<Metadata> => "metadata",
} []);

record!(EmisorAvicolaRespuesta "EmisorAvicolaRespuesta" [] {
    punto_venta: Option<i32> => "puntoVenta",
    tipo_comprobante: Option<i32> => "tipoComprobante",
    nro_comprobante: Option<i32> => "nroComprobante",
    cod_caracter: Option<i32> => "codCaracter",
    fecha_inicio_actividades: Option<String> => "fechaInicioActividades",
    razon_social: Option<String> => "razonSocial",
    iibb: Option<String> => "iibb",
    domicilio_punto_venta: Option<String> => "domicilioPuntoVenta",
    situacion_iva: Option<String> => "situacionIVA",
    nro_ruca: Option<i32> => "nroRUCA",
    nro_renspa: Option<String> => "nroRenspa",
} []);

record!(ReceptorAvicolaRespuesta "ReceptorAvicolaRespuesta" [] {
    cod_caracter: Option<i32> => "codCaracter",
    tipo_doc: Option<String> => "tipoDoc",
    nro_doc: Option<i64> => "nroDoc",
    nombre: Option<String> => "nombre",
    situacion_iva: Option<String> => "situacionIVA",
    iibb: Option<String> => "iibb",
    domicilio: Option<String> => "domicilio",
    nombre_localidad: Option<String> => "nombreLocalidad",
    cod_provincia: Option<i32> => "codProvincia",
    codigo_postal: Option<i32> => "codigoPostal",
    nro_ruca: Option<i32> => "nroRUCA",
    nro_renspa: Option<String> => "nroRenspa",
} []);

record!(DatosLiquidacionAvicolaRespuesta "DatosLiquidacionAvicolaRespuesta" [] {
    fecha_comprobante: Option<String> => "fechaComprobante",
    fecha_operacion: Option<String> => "fechaOperacion",
    cod_motivo: Option<i32> => "codMotivo",
    condicion_venta: Vec<CondicionVentaRespuesta> => "condicionVenta",
    granja: Option<DatosGranjaAvicola> => "granja",
} []);

record!(CondicionVentaRespuesta "CondicionVentaRespuesta" [] {
    codigo: Option<i32> => "codigo",
    detalle: Option<String> => "detalle",
} []);

record!(DteAvicolaRespuesta "DTEAvicolaRespuesta" [] {
    tipo_dte: Option<String> => "tipoDTE",
    nro_dte: Option<String> => "nroDTE",
} []);

record!(ItemDetalleLiquidacionAvicolaRespuesta "ItemDetalleLiquidacionAvicolaRespuesta" [] {
    nro_item: Option<i32> => "nroItem",
    cuit_cliente: Option<i64> => "cuitCliente",
    cod_categoria: Option<i32> => "codCategoria",
    cantidad: Option<i32> => "cantidad",
    cantidad_cabezas: Option<i32> => "cantidadCabezas",
    tipo_liquidacion: Option<i32> => "tipoLiquidacion",
    precio_unitario: Option<crate::FixedDecimal> => "precioUnitario",
    alicuota_iva: Option<crate::Decimal> => "alicuotaIVA",
    cantidad_kg_vivo: Option<i32> => "cantidadKgVivo",
    cantidad_kg_carne: Option<i32> => "cantidadKgCarne",
    tipo_carne_aviar: Option<i32> => "tipoCarneAviar",
    rendimiento: Option<i32> => "rendimiento",
    importe_bruto: Option<crate::FixedDecimal> => "importeBruto",
    importe_iva: Option<crate::FixedDecimal> => "importeIVA",
    importe_total: Option<crate::FixedDecimal> => "importeTotal",
    liquidacion_compra_asociada: Vec<LiquidacionCompraAsociada> => "liquidacionCompraAsociada",
} []);

record!(ResultadoProductivoAvicolaRespuesta "ResultadoProductivoAvicolaRespuesta" [] {
    bb_ingresados: Option<i32> => "bbIngresados",
    cantidad_cabezas_aves_vivas_salidas: Option<i32> => "cantidadCabezasAvesVivasSalidas",
    cantidad_kilos_aves_vivas_salidas: Option<i32> => "cantidadKilosAvesVivasSalidas",
    peso_promedio: Option<crate::FixedDecimal> => "pesoPromedio",
    cantidad_cabezas_aves_faenadas: Option<i32> => "cantidadCabezasAvesFaenadas",
    cantidad_kilos_aves_faenadas: Option<i32> => "cantidadKilosAvesFaenadas",
    cantidad_cabezas_mortandad: Option<i32> => "cantidadCabezasMortandad",
    porcentaje_mortandad: Option<crate::FixedDecimal> => "porcentajeMortandad",
    edad: Option<i32> => "edad",
    diferencia_aves: Option<i32> => "diferenciaAves",
    porcentaje_diferencia_aves: Option<crate::FixedDecimal> => "porcentajeDiferenciaAves",
    kilos_consumo_alimento_balanceado: Option<i32> => "kilosConsumoAlimentoBalanceado",
    conversion: Option<crate::FixedDecimal> => "conversion",
    fep: Option<crate::FixedDecimal> => "fep",
} []);

record!(ConsultarLiquidacionAvicolaPorNroComp "ConsultarLiquidacionAvicolaPorNroCompReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarLiquidacionPorNroComprobanteSolicitud => "solicitud",
} []);

record!(ConsultarLiquidacionAvicolaPorNroCompResponse "ConsultarLiquidacionAvicolaPorNroCompResp" [] {
    respuesta: LiquidacionAvicolaDetalleRespuesta => "respuesta",
} []);

record!(GenerarAjusteAvicola "GenerarAjusteAvicolaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    solicitud: GenerarAjusteAvicolaSolicitud => "solicitud",
} []);

record!(GenerarAjusteAvicolaSolicitud "GenerarAjusteAvicolaSolicitud" [] {
    tipo_ajuste: String => "tipoAjuste",
    fecha_comprobante: String => "fechaComprobante",
    emisor: EmisorAjusteSolicitud => "emisor",
    item_detalle_ajuste_liquidacion: Vec<ItemDetalleAjusteAvicolaSolicitud> => "itemDetalleAjusteLiquidacion",
    bonificaciones_penalizaciones: Vec<BonificacionPenalizacionAvicola> => "bonificacionesPenalizaciones",
    ajuste_financiero: Option<AjusteFinancieroSolicitud> => "ajusteFinanciero",
    datos_adicionales: Option<String> => "datosAdicionales",
} []);

record!(ItemDetalleAjusteAvicolaSolicitud "ItemDetalleAjusteAvicolaSolicitud" [] {
    nro_item_ajustar: i16 => "nroItemAjustar",
    ajuste_fisico: Option<AjusteAvicolaFisicoSolicitud> => "ajusteFisico",
    ajuste_monetario: Option<AjusteAvicolaMonetarioSolicitud> => "ajusteMonetario",
    ajuste_compra_asociada: Vec<LiquidacionCompraAsociada> => "ajusteCompraAsociada",
} []);

record!(AjusteAvicolaFisicoSolicitud "AjusteAvicolaFisicoSolicitud" [] {
    cantidad: i32 => "cantidad",
    cantidad_cabezas: Option<i32> => "cantidadCabezas",
    cantidad_kg_vivo: Option<i32> => "cantidadKgVivo",
} []);

record!(AjusteAvicolaMonetarioSolicitud "AjusteAvicolaMonetarioSolicitud" [] {
    precio_unitario: crate::FixedDecimal => "precioUnitario",
} []);

record!(GenerarAjusteAvicolaResponse "GenerarAjusteAvicolaResp" [] {
    respuesta: LiquidacionAvicolaDetalleRespuesta => "respuesta",
} []);

operation!(Dummy => DummyResponse, "dummy", "", "DummyResp", "http://serviciosjava.afip.gob.ar/wslsp/dummy", false, false);
operation!(ConsultarProvincias => ConsultarProvinciasResponse, "consultarProvincias", "m:ConsultarProvinciasReq", "ConsultarProvinciasResp", "http://serviciosjava.afip.gob.ar/wslsp/consultarProvincias", true, false);
operation!(ConsultarLocalidadesPorProvincia => ConsultarLocalidadesPorProvinciaResponse, "consultarLocalidadesPorProvincia", "m:ConsultarLocalidadesPorProvinciaReq", "ConsultarLocalidadesPorProvinciaResp", "http://serviciosjava.afip.gob.ar/wslsp/consultarLocalidadesPorProvincia", true, false);
operation!(ConsultarPuntosVenta => ConsultarPuntosVentaResponse, "consultarPuntosVenta", "m:ConsultarPuntosVentaReq", "ConsultarPuntosVentaResp", "http://serviciosjava.afip.gob.ar/wslsp/consultarPuntosVenta", true, false);
operation!(ConsultarUltimoNroComprobantePorPtoVta => ConsultarUltimoNroComprobantePorPtoVtaResponse, "consultarUltimoNroComprobantePorPtoVta", "m:ConsultarUltimoNroComprobantePorPtoVtaReq", "ConsultarUltimoNroComprobantePorPtoVtaResp", "http://serviciosjava.afip.gob.ar/wslsp/consultarUltimoNroComprobantePorPtoVta", true, false);
operation!(ConsultarOperaciones => ConsultarOperacionesResponse, "consultarOperaciones", "m:ConsultarOperacionesReq", "ConsultarOperacionesResp", "http://serviciosjava.afip.gob.ar/wslsp/consultarOperaciones", true, false);
operation!(ConsultarTiposComprobante => ConsultarTiposComprobanteResponse, "consultarTiposComprobante", "m:ConsultarTiposComprobanteReq", "ConsultarTiposComprobanteResp", "http://serviciosjava.afip.gob.ar/wslsp/consultarTiposComprobante", true, false);
operation!(ConsultarTiposLiquidacion => ConsultarTiposLiquidacionResponse, "consultarTiposLiquidacion", "m:ConsultarTiposLiquidacionReq", "ConsultarTiposLiquidacionResp", "http://serviciosjava.afip.gob.ar/wslsp/consultarTiposLiquidacion", true, false);
operation!(ConsultarCaracteresParticipante => ConsultarCaracteresParticipanteResponse, "consultarCaracteresParticipante", "m:ConsultarCaracteresParticipanteReq", "ConsultarCaracteresParticipanteResp", "http://serviciosjava.afip.gob.ar/wslsp/consultarCaracteresParticipante", true, false);
operation!(ConsultarCategorias => ConsultarCategoriasResponse, "consultarCategorias", "m:ConsultarCategoriasReq", "ConsultarCategoriasResp", "http://serviciosjava.afip.gob.ar/wslsp/consultarCategorias", true, false);
operation!(ConsultarCategoriasPorMotivo => ConsultarCategoriasPorMotivoResponse, "consultarCategoriasPorMotivo", "m:ConsultarCategoriasPorMotivoReq", "ConsultarCategoriasPorMotivoResp", "http://serviciosjava.afip.gob.ar/wslsp/consultarCategoriasPorMotivo", true, false);
operation!(ConsultarMotivos => ConsultarMotivosResponse, "consultarMotivos", "m:ConsultarMotivosReq", "ConsultarMotivosResp", "http://serviciosjava.afip.gob.ar/wslsp/consultarMotivos", true, false);
operation!(ConsultarRazas => ConsultarRazasResponse, "consultarRazas", "m:ConsultarRazasReq", "ConsultarRazasResp", "http://serviciosjava.afip.gob.ar/wslsp/consultarRazas", true, false);
operation!(ConsultarCortes => ConsultarCortesResponse, "consultarCortes", "m:ConsultarCortesReq", "ConsultarCortesResp", "http://serviciosjava.afip.gob.ar/wslsp/consultarCortes", true, false);
operation!(ConsultarGastos => ConsultarGastosResponse, "consultarGastos", "m:ConsultarGastosReq", "ConsultarGastosResp", "http://serviciosjava.afip.gob.ar/wslsp/consultarGastos", true, false);
operation!(ConsultarTributos => ConsultarTributosResponse, "consultarTributos", "m:ConsultarTributosReq", "ConsultarTributosResp", "http://serviciosjava.afip.gob.ar/wslsp/consultarTributos", true, false);
operation!(GenerarLiquidacion => GenerarLiquidacionResponse, "generarLiquidacion", "m:GenerarLiquidacionReq", "GenerarLiquidacionResp", "http://serviciosjava.afip.gob.ar/wslsp/generarLiquidacion", true, true);
operation!(ConsultarLiquidacionPorNroComprobante => ConsultarLiquidacionPorNroComprobanteResponse, "consultarLiquidacionPorNroComprobante", "m:ConsultarLiquidacionPorNroComprobanteReq", "ConsultarLiquidacionPorNroComprobanteResp", "http://serviciosjava.afip.gob.ar/wslsp/consultarLiquidacionPorNroComprobante", true, false);
operation!(GenerarAjuste => GenerarAjusteResponse, "generarAjuste", "m:GenerarAjusteReq", "GenerarAjusteResp", "http://serviciosjava.afip.gob.ar/wslsp/generarAjuste", true, true);
operation!(ConsultarConceptosAvicola => ConsultarConceptosAvicolaResponse, "consultarConceptosAvicola", "m:ConsultarConceptosAvicolaReq", "ConsultarConceptosAvicolaResp", "http://serviciosjava.afip.gob.ar/wslsp/consultarConceptosAvicola", true, false);
operation!(GenerarLiquidacionAvicola => GenerarLiquidacionAvicolaResponse, "generarLiquidacionAvicola", "m:GenerarLiquidacionAvicolaReq", "GenerarLiquidacionAvicolaResp", "http://serviciosjava.afip.gob.ar/wslsp/generarLiquidacionAvicola", true, true);
operation!(ConsultarLiquidacionAvicolaPorNroComp => ConsultarLiquidacionAvicolaPorNroCompResponse, "consultarLiquidacionAvicolaPorNroComp", "m:ConsultarLiquidacionAvicolaPorNroCompReq", "ConsultarLiquidacionAvicolaPorNroCompResp", "http://serviciosjava.afip.gob.ar/wslsp/consultarLiquidacionAvicolaPorNroComp", true, false);
operation!(GenerarAjusteAvicola => GenerarAjusteAvicolaResponse, "generarAjusteAvicola", "m:GenerarAjusteAvicolaReq", "GenerarAjusteAvicolaResp", "http://serviciosjava.afip.gob.ar/wslsp/generarAjusteAvicola", true, true);
