//! Typed wsltv requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wsltv",
    namespace: "http://serviciosjava.afip.gob.ar/wsltv/",
    sandbox: "https://fwshomo.afip.gov.ar/wsltv/LtvService",
    production: "https://serviciosjava.arca.gov.ar/wsltv/LtvService",
    ticket: "wsltv",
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

record!(ConsultarPuntosVentas "ConsultarPuntosVentasReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarPuntosVentasResponse "ConsultarPuntosVentasResp" [] {
    respuesta: ConsultarPuntosVentasRespuesta => "respuesta",
} []);

record!(ConsultarPuntosVentasRespuesta "ConsultarPuntosVentasRespuesta" [] {
    punto_venta: Vec<CodigoDescripcion> => "puntoVenta",
    errores: Option<Errores> => "errores",
} []);

record!(ConsultarCondicionesVenta "ConsultarCondicionesVentaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarCondicionesVentaResponse "ConsultarCondicionesVentaResp" [] {
    respuesta: ConsultarCondicionesVentaRespuesta => "respuesta",
} []);

record!(ConsultarCondicionesVentaRespuesta "ConsultarCondicionesVentaRespuesta" [] {
    condicion_venta: Vec<CodigoDescripcion> => "condicionVenta",
    errores: Option<Errores> => "errores",
} []);

record!(ConsultarDepositosAcopio "ConsultarDepositosAcopioReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarDepositosAcopioResponse "ConsultarDepositosAcopioResp" [] {
    respuesta: ConsultarDepositosAcopioRespuesta => "respuesta",
} []);

record!(ConsultarDepositosAcopioRespuesta "ConsultarDepositosAcopioRespuesta" [] {
    acopio: Vec<AcopioDetalle> => "acopio",
    errores: Option<Errores> => "errores",
} []);

record!(AcopioDetalle "AcopioDetalle" [] {
    codigo: Option<String> => "codigo",
    direccion: Option<String> => "direccion",
    localidad: Option<String> => "localidad",
    codigo_postal: Option<String> => "codigoPostal",
} []);

record!(ConsultarUltimoComprobanteXPuntoVenta "ConsultarUltimoComprobanteXPuntoVentaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarUltCompXPtoVtaSolicitud => "solicitud",
} []);

record!(ConsultarUltCompXPtoVtaSolicitud "ConsultarUltCompXPtoVtaSolicitud" [] {
    punto_venta: i32 => "puntoVenta",
    tipo_comprobante: String => "tipoComprobante",
} []);

record!(ConsultarUltimoComprobanteXPuntoVentaResponse "ConsultarUltimoComprobanteXPuntoVentaResp" [] {
    respuesta: ConsultarUltCompXPtoVtaRespuesta => "respuesta",
} []);

record!(ConsultarUltCompXPtoVtaRespuesta "ConsultarUltCompXPtoVtaRespuesta" [] {
    nro_comprobante: Option<i32> => "nroComprobante",
    errores: Option<Errores> => "errores",
} []);

record!(ConsultarVariedadesClasesTabaco "ConsultarVariedadesClasesTabacoReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarVariedadesClasesTabacoResponse "ConsultarVariedadesClasesTabacoResp" [] {
    respuesta: ConsultarVariedadesClasesTabacoRespuesta => "respuesta",
} []);

record!(ConsultarVariedadesClasesTabacoRespuesta "ConsultarVariedadesClasesTabacoRespuesta" [] {
    variedad: Vec<VariedadTabaco> => "variedad",
    errores: Option<Errores> => "errores",
} []);

record!(VariedadTabaco "VariedadTabaco" [] {
    codigo: Option<String> => "codigo",
    descripcion: Option<String> => "descripcion",
    clase: Vec<CodigoDescripcion> => "clase",
} []);

record!(ConsultarRetencionesTabacaleras "ConsultarRetencionesTabacalerasReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarRetencionesTabacalerasResponse "ConsultarRetencionesTabacalerasResp" [] {
    respuesta: ConsultarRetencionesTabacalerasRespuesta => "respuesta",
} []);

record!(ConsultarRetencionesTabacalerasRespuesta "ConsultarRetencionesTabacalerasRespuesta" [] {
    retencion: Vec<CodigoDescripcion> => "retencion",
    errores: Option<Errores> => "errores",
} []);

record!(ConsultarTributos "ConsultarTributosReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarTributosResponse "ConsultarTributosResp" [] {
    respuesta: ConsultarTributosRespuesta => "respuesta",
} []);

record!(ConsultarTributosRespuesta "ConsultarTributosRespuesta" [] {
    tributo: Vec<TributoRespuesta> => "tributo",
    errores: Option<Errores> => "errores",
} []);

record!(TributoRespuesta "TributoRespuesta" [] {
    codigo: Option<String> => "codigo",
    descripcion: Option<String> => "descripcion",
} []);

record!(ConsultarLiquidacionXcae "ConsultarLiquidacionXCAEReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarLiquidacionXcaeSolicitud => "solicitud",
} []);

record!(ConsultarLiquidacionXcaeSolicitud "ConsultarLiquidacionXCAESolicitud" [] {
    cae: i64 => "cae",
    pdf: bool => "pdf",
} []);

record!(ConsultarLiquidacionXcaeResponse "ConsultarLiquidacionXCAEResp" [] {
    respuesta: LiquidacionDetalleRespuesta => "respuesta",
} []);

record!(LiquidacionDetalleRespuesta "LiquidacionDetalleRespuesta" [] {
    liquidacion: Option<LiquidacionDetalle> => "liquidacion",
    errores: Option<Errores> => "errores",
} []);

record!(LiquidacionDetalle "LiquidacionDetalle" [] {
    cabecera: Option<CabeceraLiquidacion> => "cabecera",
    emisor: Option<EmisorDetalle> => "emisor",
    receptor: Option<ReceptorDetalle> => "receptor",
    titular_compra: Option<TitularCompraType> => "titularCompra",
    datos_operacion: Option<DatosOperacionDetalle> => "datosOperacion",
    detalle_operacion: Option<DetalleOperacionLiquidacion> => "detalleOperacion",
    retencion: Vec<RetencionDetalle> => "retencion",
    tributo: Vec<TributoDetalle> => "tributo",
    totales_operacion: Option<TotalesOperacion> => "totalesOperacion",
    flete: Option<FleteDetalle> => "flete",
    bonificacion: Option<BonificacionDetalle> => "bonificacion",
    cae_ajustado: Vec<i64> => "caeAjustado",
    pdf: Option<String> => "pdf",
} []);

record!(CabeceraLiquidacion "CabeceraLiquidacion" [] {
    tipo_comprobante: Option<String> => "tipoComprobante",
    fecha_liquidacion: Option<String> => "fechaLiquidacion",
    fecha_vencimiento: Option<String> => "fechaVencimiento",
    punto_venta: Option<i16> => "puntoVenta",
    domicilio_punto_venta: Option<String> => "domicilioPuntoVenta",
    cod_deposito_acopio: Option<i32> => "codDepositoAcopio",
    domicilio_deposito_acopio: Option<String> => "domicilioDepositoAcopio",
    nro_comprobante: Option<i32> => "nroComprobante",
    cae: Option<i64> => "cae",
    tipo_ajuste: Option<String> => "tipoAjuste",
} []);

record!(EmisorDetalle "EmisorDetalle" [] {
    cuit: Option<i64> => "cuit",
    razon_social: Option<String> => "razonSocial",
    situacion_iva: Option<String> => "situacionIVA",
    domicilio: Option<String> => "domicilio",
    nombre_localidad: Option<String> => "nombreLocalidad",
    cod_provincia: Option<i32> => "codProvincia",
    iibb: Option<String> => "iibb",
    fecha_inicio_actividad: Option<String> => "fechaInicioActividad",
} []);

record!(ReceptorDetalle "ReceptorDetalle" [] {
    cuit: Option<i64> => "cuit",
    razon_social: Option<String> => "razonSocial",
    situacion_iva: Option<String> => "situacionIVA",
    domicilio: Option<String> => "domicilio",
    nombre_localidad: Option<String> => "nombreLocalidad",
    cod_provincia: Option<i32> => "codProvincia",
    iibb: Option<String> => "iibb",
    nro_socio: Option<String> => "nroSocio",
    nro_fet: Option<String> => "nroFET",
} []);

record!(TitularCompraType "TitularCompraType" [] {
    cuit: i64 => "cuit",
    porcentaje: crate::FixedDecimal => "porcentaje",
} []);

record!(DatosOperacionDetalle "DatosOperacionDetalle" [] {
    tipo_compra: Option<String> => "tipoCompra",
    variedad_tabaco: Option<String> => "variedadTabaco",
    puerta: Option<String> => "puerta",
    nro_tarjeta: Option<String> => "nroTarjeta",
    horas: Option<String> => "horas",
    control: Option<String> => "control",
    nro_interno: Option<String> => "nroInterno",
    cod_provincia_origen_tabaco: Option<i16> => "codProvinciaOrigenTabaco",
    condicion_venta: Vec<CondicionVenta> => "condicionVenta",
} []);

record!(CondicionVenta "CondicionVenta" [] {
    codigo: i16 => "codigo",
    descripcion: Option<String> => "descripcion",
} []);

record!(DetalleOperacionLiquidacion "DetalleOperacionLiquidacion" [] {
    romaneo: Vec<RomaneoDetalleLiquidacion> => "romaneo",
    clase_ajuste: Vec<ClaseLiquidacionDetalle> => "claseAjuste",
    cantidad_total_fardos: Option<i32> => "cantidadTotalFardos",
    peso_total_fardos_kg: Option<i32> => "pesoTotalFardosKg",
} []);

record!(RomaneoDetalleLiquidacion "RomaneoDetalleLiquidacion" [] {
    nro_romaneo: Option<i64> => "nroRomaneo",
    fecha_romaneo: Option<String> => "fechaRomaneo",
    detalle_clase: Vec<ClaseLiquidacionDetalle> => "detalleClase",
} []);

record!(ClaseLiquidacionDetalle "ClaseLiquidacionDetalle" [] {
    cod_clase: Option<i16> => "codClase",
    cantidad_fardos: Option<i32> => "cantidadFardos",
    peso_fardos_kg: Option<i16> => "pesoFardosKg",
    precio_x_kg_fardo: Option<crate::Decimal> => "precioXKgFardo",
    importe: Option<crate::Decimal> => "importe",
} []);

record!(RetencionDetalle "RetencionDetalle" [] {
    codigo: Option<String> => "codigo",
    descripcion: Option<String> => "descripcion",
    importe: Option<crate::Decimal> => "importe",
} []);

record!(TributoDetalle "TributoDetalle" [] {
    codigo: Option<String> => "codigo",
    descripcion: Option<String> => "descripcion",
    base_imponible: Option<crate::Decimal> => "baseImponible",
    alicuota: Option<crate::Decimal> => "alicuota",
    importe: Option<crate::Decimal> => "importe",
} []);

record!(TotalesOperacion "TotalesOperacion" [] {
    importe_flete: Option<crate::Decimal> => "importeFlete",
    importe_bonificacion: Option<crate::Decimal> => "importeBonificacion",
    importe_neto: Option<crate::Decimal> => "importeNeto",
    alicuota_iva: Option<crate::Decimal> => "alicuotaIVA",
    importe_iva: Option<crate::Decimal> => "importeIVA",
    subtotal: Option<crate::Decimal> => "subtotal",
    total_retenciones: Option<crate::Decimal> => "totalRetenciones",
    total_tributos: Option<crate::Decimal> => "totalTributos",
    total: Option<crate::Decimal> => "total",
} []);

record!(FleteDetalle "FleteDetalle" [] {
    descripcion: String => "descripcion",
    importe: crate::FixedDecimal => "importe",
} []);

record!(BonificacionDetalle "BonificacionDetalle" [] {
    porcentaje: crate::FixedDecimal => "porcentaje",
    importe: crate::FixedDecimal => "importe",
} []);

record!(ConsultarLiquidacionXNroComprobante "ConsultarLiquidacionXNroComprobanteReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarLiquidacionXNroComprobanteSolicitud => "solicitud",
} []);

record!(ConsultarLiquidacionXNroComprobanteSolicitud "ConsultarLiquidacionXNroComprobanteSolicitud" [] {
    punto_venta: i32 => "puntoVenta",
    tipo_comprobante: String => "tipoComprobante",
    nro_comprobante: i32 => "nroComprobante",
    pdf: bool => "pdf",
} []);

record!(ConsultarLiquidacionXNroComprobanteResponse "ConsultarLiquidacionXNroComprobanteResp" [] {
    respuesta: LiquidacionDetalleRespuesta => "respuesta",
} []);

record!(GenerarLiquidacion "GenerarLiquidacionReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    solicitud: GenerarLiquidacionSolicitud => "solicitud",
} []);

record!(GenerarLiquidacionSolicitud "GenerarLiquidacionSolicitud" [] {
    liquidacion: LiquidacionSolicitud => "liquidacion",
    receptor: ReceptorSolicitud => "receptor",
    romaneo: Vec<RomaneoSolicitud> => "romaneo",
    precio_clase: Vec<PrecioClaseSolicitud> => "precioClase",
    retencion: Vec<RetencionSolicitud> => "retencion",
    tributo: Vec<TributoSolicitud> => "tributo",
    flete: Option<FleteDetalle> => "flete",
    bonificacion: Option<BonificacionDetalle> => "bonificacion",
} [] validate_cardinality {
    occurs(romaneo, 1..);
    occurs(precio_clase, 1..);
});

record!(LiquidacionSolicitud "LiquidacionSolicitud" [] {
    tipo_comprobante: String => "tipoComprobante",
    nro_comprobante: i32 => "nroComprobante",
    punto_venta: i32 => "puntoVenta",
    iibb_emisor: Option<String> => "iibbEmisor",
    cod_deposito_acopio: i64 => "codDepositoAcopio",
    fecha_liquidacion: String => "fechaLiquidacion",
    tipo_compra: String => "tipoCompra",
    titular_compra: Option<TitularCompraType> => "titularCompra",
    condicion_venta: Vec<CondicionVenta> => "condicionVenta",
    variedad_tabaco: String => "variedadTabaco",
    cod_provincia_origen_tabaco: i16 => "codProvinciaOrigenTabaco",
    puerta: Option<String> => "puerta",
    nro_tarjeta: Option<String> => "nroTarjeta",
    horas: Option<String> => "horas",
    control: Option<String> => "control",
    nro_interno: Option<String> => "nroInterno",
    fecha_inicio_actividad: String => "fechaInicioActividad",
} [] validate_cardinality {
    occurs(condicion_venta, 1..);
});

record!(ReceptorSolicitud "ReceptorSolicitud" [] {
    cuit: i64 => "cuit",
    iibb: Option<String> => "iibb",
    nro_socio: Option<String> => "nroSocio",
    nro_fet: Option<String> => "nroFET",
} []);

record!(RomaneoSolicitud "RomaneoSolicitud" [] {
    nro_romaneo: i64 => "nroRomaneo",
    fecha_romaneo: String => "fechaRomaneo",
    fardo: Vec<FardoSolicitud> => "fardo",
} [] validate_cardinality {
    occurs(fardo, 1..);
});

record!(FardoSolicitud "FardoSolicitud" [] {
    cod_trazabilidad: String => "codTrazabilidad",
    clase_tabaco: i16 => "claseTabaco",
    peso: i16 => "peso",
} []);

record!(PrecioClaseSolicitud "PrecioClaseSolicitud" [] {
    clase_tabaco: i16 => "claseTabaco",
    precio: crate::FixedDecimal => "precio",
} []);

record!(RetencionSolicitud "RetencionSolicitud" [] {
    cod_retencion: i16 => "codRetencion",
    descripcion: Option<String> => "descripcion",
    importe: crate::FixedDecimal => "importe",
} []);

record!(TributoSolicitud "TributoSolicitud" [] {
    codigo_tributo: i16 => "codigoTributo",
    descripcion: Option<String> => "descripcion",
    base_imponible: crate::FixedDecimal => "baseImponible",
    alicuota: crate::FixedDecimal => "alicuota",
    importe: crate::FixedDecimal => "importe",
} []);

record!(GenerarLiquidacionResponse "GenerarLiquidacionResp" [] {
    respuesta: LiquidacionDetalleRespuesta => "respuesta",
} []);

record!(AjustarLiquidacion "AjustarLiquidacionReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    solicitud: AjustarLiquidacionSolicitud => "solicitud",
} []);

record!(AjustarLiquidacionSolicitud "AjustarLiquidacionSolicitud" [] {
    liquidacion_ajuste: LiquidacionAjusteSolicitud => "liquidacionAjuste",
    precio_clase: Vec<PrecioClaseAjusteSolicitud> => "precioClase",
    retencion: Vec<RetencionSolicitud> => "retencion",
    tributo: Vec<TributoSolicitud> => "tributo",
} [] validate_cardinality {
    occurs(precio_clase, 1..);
});

record!(LiquidacionAjusteSolicitud "LiquidacionAjusteSolicitud" [] {
    tipo_comprobante: String => "tipoComprobante",
    nro_comprobante: i32 => "nroComprobante",
    fecha_ajuste_liquidacion: String => "fechaAjusteLiquidacion",
    punto_venta: i32 => "puntoVenta",
    iibb_emisor: Option<String> => "iibbEmisor",
    cod_deposito_acopio: i64 => "codDepositoAcopio",
    tipo_ajuste: String => "tipoAjuste",
    comprobante_a_ajustar: Vec<ComprobanteAAjustar> => "comprobanteAAjustar",
    cuit_receptor: i64 => "cuitReceptor",
    iibb_receptor: Option<String> => "iibbReceptor",
    fecha_inicio_actividad: String => "fechaInicioActividad",
} [] validate_cardinality {
    occurs(comprobante_a_ajustar, 1..);
});

record!(ComprobanteAAjustar "ComprobanteAAjustar" [] {
    tipo_comprobante: String => "tipoComprobante",
    punto_venta: i32 => "puntoVenta",
    nro_comprobante: i32 => "nroComprobante",
} []);

record!(PrecioClaseAjusteSolicitud "PrecioClaseAjusteSolicitud" [] {
    clase_tabaco: i16 => "claseTabaco",
    total_kilos: i32 => "totalKilos",
    total_fardos: i32 => "totalFardos",
    precio: crate::FixedDecimal => "precio",
} []);

record!(AjustarLiquidacionResponse "AjustarLiquidacionResp" [] {
    respuesta: LiquidacionDetalleRespuesta => "respuesta",
} []);

record!(ConsultarTotalesDeClasesPorComprobantesParaAjustar "ConsultarTotalesDeClasesPorComprobantesParaAjustarReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    solicitud: ConsultarTotalesDeClasesPorComprobantesParaAjustarSolicitud => "solicitud",
} []);

record!(ConsultarTotalesDeClasesPorComprobantesParaAjustarSolicitud "ConsultarTotalesDeClasesPorComprobantesParaAjustarSolicitud" [] {
    comprobante: Vec<ComprobanteAAjustar> => "comprobante",
} [] validate_cardinality {
    occurs(comprobante, 1..);
});

record!(ConsultarTotalesDeClasesPorComprobantesParaAjustarResponse "ConsultarTotalesDeClasesPorComprobantesParaAjustarResp" [] {
    respuesta: ConsultarTotalesDeClasesPorComprobantesParaAjustarRespuesta => "respuesta",
} []);

record!(ConsultarTotalesDeClasesPorComprobantesParaAjustarRespuesta "ConsultarTotalesDeClasesPorComprobantesParaAjustarRespuesta" [] {
    detalle_total_clase: Vec<TotalesPorPrecioClaseRespuesta> => "detalleTotalClase",
    errores: Option<Errores> => "errores",
} []);

record!(TotalesPorPrecioClaseRespuesta "TotalesPorPrecioClaseRespuesta" [] {
    cod_clase: Option<String> => "codClase",
    descripcion_clase: Option<String> => "descripcionClase",
    total_fardos: Option<i32> => "totalFardos",
    total_kilos: Option<i32> => "totalKilos",
    precio_x_kilo: Option<crate::Decimal> => "precioXKilo",
} []);

record!(GenerarAjusteFisico "GenerarAjusteFisicoReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    solicitud: GenerarAjusteFisicoSolicitud => "solicitud",
} []);

record!(GenerarAjusteFisicoSolicitud "GenerarAjusteFisicoSolicitud" [] {
    tipo_comprobante: String => "tipoComprobante",
    punto_venta: i32 => "puntoVenta",
    nro_comprobante: i32 => "nroComprobante",
    fecha_liquidacion: String => "fechaLiquidacion",
    fecha_inicio_actividad: String => "fechaInicioActividad",
    comprobante_a_ajustar: ComprobanteAAjustar => "comprobanteAAjustar",
} []);

record!(GenerarAjusteFisicoResponse "GenerarAjusteFisicoResp" [] {
    respuesta: LiquidacionDetalleRespuesta => "respuesta",
} []);

operation!(Dummy => DummyResponse, "dummy", "", "DummyResp", "http://serviciosjava.afip.gob.ar/wsltv/dummy", false, false);
operation!(ConsultarProvincias => ConsultarProvinciasResponse, "consultarProvincias", "m:ConsultarProvinciasReq", "ConsultarProvinciasResp", "http://serviciosjava.afip.gob.ar/wsltv/consultarProvincias", true, false);
operation!(ConsultarPuntosVentas => ConsultarPuntosVentasResponse, "consultarPuntosVentas", "m:ConsultarPuntosVentasReq", "ConsultarPuntosVentasResp", "http://serviciosjava.afip.gob.ar/wsltv/consultarPuntosVentas", true, false);
operation!(ConsultarCondicionesVenta => ConsultarCondicionesVentaResponse, "consultarCondicionesVenta", "m:ConsultarCondicionesVentaReq", "ConsultarCondicionesVentaResp", "http://serviciosjava.afip.gob.ar/wsltv/consultarCondicionesVenta", true, false);
operation!(ConsultarDepositosAcopio => ConsultarDepositosAcopioResponse, "consultarDepositosAcopio", "m:ConsultarDepositosAcopioReq", "ConsultarDepositosAcopioResp", "http://serviciosjava.afip.gob.ar/wsltv/consultarDepositosAcopio", true, false);
operation!(ConsultarUltimoComprobanteXPuntoVenta => ConsultarUltimoComprobanteXPuntoVentaResponse, "consultarUltimoComprobanteXPuntoVenta", "m:ConsultarUltimoComprobanteXPuntoVentaReq", "ConsultarUltimoComprobanteXPuntoVentaResp", "http://serviciosjava.afip.gob.ar/wsltv/consultarUltimoComprobanteXPuntoVenta", true, false);
operation!(ConsultarVariedadesClasesTabaco => ConsultarVariedadesClasesTabacoResponse, "consultarVariedadesClasesTabaco", "m:ConsultarVariedadesClasesTabacoReq", "ConsultarVariedadesClasesTabacoResp", "http://serviciosjava.afip.gob.ar/wsltv/consultarVariedadesClasesTabaco", true, false);
operation!(ConsultarRetencionesTabacaleras => ConsultarRetencionesTabacalerasResponse, "consultarRetencionesTabacaleras", "m:ConsultarRetencionesTabacalerasReq", "ConsultarRetencionesTabacalerasResp", "http://serviciosjava.afip.gob.ar/wsltv/consultarRetencionesTabacaleras", true, false);
operation!(ConsultarTributos => ConsultarTributosResponse, "consultarTributos", "m:ConsultarTributosReq", "ConsultarTributosResp", "http://serviciosjava.afip.gob.ar/wsltv/consultarTributos", true, false);
operation!(ConsultarLiquidacionXcae => ConsultarLiquidacionXcaeResponse, "consultarLiquidacionXCAE", "m:ConsultarLiquidacionXCAEReq", "ConsultarLiquidacionXCAEResp", "http://serviciosjava.afip.gob.ar/wsltv/consultarLiquidacionXCAE", true, false);
operation!(ConsultarLiquidacionXNroComprobante => ConsultarLiquidacionXNroComprobanteResponse, "consultarLiquidacionXNroComprobante", "m:ConsultarLiquidacionXNroComprobanteReq", "ConsultarLiquidacionXNroComprobanteResp", "http://serviciosjava.afip.gob.ar/wsltv/consultarLiquidacionXNroComprobante", true, false);
operation!(GenerarLiquidacion => GenerarLiquidacionResponse, "generarLiquidacion", "m:GenerarLiquidacionReq", "GenerarLiquidacionResp", "http://serviciosjava.afip.gob.ar/wsltv/generarLiquidacion", true, true);
operation!(AjustarLiquidacion => AjustarLiquidacionResponse, "ajustarLiquidacion", "m:AjustarLiquidacionReq", "AjustarLiquidacionResp", "http://serviciosjava.afip.gob.ar/wsltv/ajustarLiquidacion", true, true);
operation!(ConsultarTotalesDeClasesPorComprobantesParaAjustar => ConsultarTotalesDeClasesPorComprobantesParaAjustarResponse, "consultarTotalesDeClasesPorComprobantesParaAjustar", "m:ConsultarTotalesDeClasesPorComprobantesParaAjustarReq", "ConsultarTotalesDeClasesPorComprobantesParaAjustarResp", "http://serviciosjava.afip.gob.ar/wsltv/consultarTotalesDeClasesPorComprobantesParaAjustar", true, false);
operation!(GenerarAjusteFisico => GenerarAjusteFisicoResponse, "generarAjusteFisico", "m:GenerarAjusteFisicoReq", "GenerarAjusteFisicoResp", "http://serviciosjava.afip.gob.ar/wsltv/generarAjusteFisico", true, true);
