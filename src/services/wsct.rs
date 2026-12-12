//! Typed wsct requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wsct",
    namespace: "http://ar.gob.afip.wsct/CTService/",
    sandbox: "https://fwshomo.afip.gov.ar/wsct/CTService",
    production: "https://serviciosjava.afip.gob.ar/wsct/CTService",
    ticket: "wsct",
    extra_namespaces: "",
    soap12: false,
};

record!(Dummy "dummy" [] {

} []);

record!(DummyResponse "dummyResponse" [] {
    dummy_return: DummyReturnType => "dummyReturn",
} []);

record!(DummyReturnType "DummyReturnType" [] {
    appserver: String => "appserver",
    authserver: String => "authserver",
    dbserver: String => "dbserver",
} []);

record!(AutorizarComprobante "autorizarComprobanteRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    comprobante_request: ComprobanteType => "comprobanteRequest",
} []);

record!(ComprobanteType "ComprobanteType" [] {
    codigo_tipo_comprobante: i16 => "codigoTipoComprobante",
    numero_punto_venta: i16 => "numeroPuntoVenta",
    numero_comprobante: i64 => "numeroComprobante",
    fecha_emision: Option<String> => "fechaEmision",
    codigo_tipo_autorizacion: Option<String> => "codigoTipoAutorizacion",
    codigo_autorizacion: Option<i64> => "codigoAutorizacion",
    fecha_vencimiento: Option<String> => "fechaVencimiento",
    codigo_tipo_documento: i16 => "codigoTipoDocumento",
    numero_documento: String => "numeroDocumento",
    id_impositivo: String => "idImpositivo",
    codigo_pais: Option<i16> => "codigoPais",
    domicilio_receptor: Option<String> => "domicilioReceptor",
    codigo_relacion_emisor_receptor: i16 => "codigoRelacionEmisorReceptor",
    importe_gravado: Option<crate::FixedDecimal> => "importeGravado",
    importe_no_gravado: Option<crate::FixedDecimal> => "importeNoGravado",
    importe_exento: Option<crate::FixedDecimal> => "importeExento",
    importe_otros_tributos: Option<crate::FixedDecimal> => "importeOtrosTributos",
    importe_reintegro: Option<crate::FixedDecimal> => "importeReintegro",
    importe_total: crate::FixedDecimal => "importeTotal",
    codigo_moneda: String => "codigoMoneda",
    cotizacion_moneda: Option<crate::FixedDecimal> => "cotizacionMoneda",
    cancela_en_misma_moneda_extranjera: Option<String> => "cancelaEnMismaMonedaExtranjera",
    observaciones: Option<String> => "observaciones",
    array_items: ArrayItemsType => "arrayItems",
    array_comprobantes_asociados: Option<ArrayComprobantesAsociadosType> => "arrayComprobantesAsociados",
    array_otros_tributos: Option<ArrayOtrosTributosType> => "arrayOtrosTributos",
    array_subtotales_iva: Option<ArraySubtotalesIvaType> => "arraySubtotalesIVA",
    array_datos_adicionales: Option<ArrayTiposDatosAdicionalesType> => "arrayDatosAdicionales",
    array_formas_pago: Option<ArrayFormasPagoType> => "arrayFormasPago",
} []);

record!(ArrayItemsType "ArrayItemsType" [] {
    item: Vec<ItemType> => "item",
} [] validate_cardinality {
    occurs(item, 1..);
});

record!(ItemType "ItemType" [] {
    tipo: i16 => "tipo",
    codigo_turismo: Option<i16> => "codigoTurismo",
    codigo: Option<String> => "codigo",
    descripcion: String => "descripcion",
    codigo_alicuota_iva: i16 => "codigoAlicuotaIVA",
    importe_iva: crate::FixedDecimal => "importeIVA",
    importe_item: crate::FixedDecimal => "importeItem",
} []);

record!(ArrayComprobantesAsociadosType "ArrayComprobantesAsociadosType" [] {
    comprobante_asociado: Vec<ComprobanteAsociadoType> => "comprobanteAsociado",
} [] validate_cardinality {
    occurs(comprobante_asociado, 1..);
});

record!(ComprobanteAsociadoType "ComprobanteAsociadoType" [] {
    codigo_tipo_comprobante: i16 => "codigoTipoComprobante",
    numero_punto_venta: i16 => "numeroPuntoVenta",
    numero_comprobante: i64 => "numeroComprobante",
} []);

record!(ArrayOtrosTributosType "ArrayOtrosTributosType" [] {
    otro_tributo: Vec<OtroTributoType> => "otroTributo",
} [] validate_cardinality {
    occurs(otro_tributo, 1..);
});

record!(OtroTributoType "OtroTributoType" [] {
    codigo: i16 => "codigo",
    descripcion: Option<String> => "descripcion",
    base_imponible: Option<crate::FixedDecimal> => "baseImponible",
    importe: crate::FixedDecimal => "importe",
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

record!(ArrayTiposDatosAdicionalesType "ArrayTiposDatosAdicionalesType" [] {
    tipo_dato_adicional: Vec<TipoDatoAdicionalType> => "tipoDatoAdicional",
} [] validate_cardinality {
    occurs(tipo_dato_adicional, 1..);
});

record!(TipoDatoAdicionalType "TipoDatoAdicionalType" [] {
    t: i16 => "t",
    c1: Option<String> => "c1",
    c2: Option<String> => "c2",
    c3: Option<String> => "c3",
    c4: Option<String> => "c4",
    c5: Option<String> => "c5",
    c6: Option<String> => "c6",
} []);

record!(ArrayFormasPagoType "ArrayFormasPagoType" [] {
    forma_pago: Vec<FormaPagoType> => "formaPago",
} [] validate_cardinality {
    occurs(forma_pago, 1..);
});

record!(FormaPagoType "FormaPagoType" [] {
    codigo: i16 => "codigo",
    tipo_tarjeta: Option<i16> => "tipoTarjeta",
    numero_tarjeta: Option<i64> => "numeroTarjeta",
    swift_code: Option<String> => "swiftCode",
    tipo_cuenta: Option<i16> => "tipoCuenta",
    numero_cuenta: Option<crate::FixedDecimal> => "numeroCuenta",
} []);

record!(AutorizarComprobanteResponse "autorizarComprobanteResponse" [] {
    autorizar_comprobante_return: AutorizarComprobanteReturnType => "autorizarComprobanteReturn",
} []);

record!(AutorizarComprobanteReturnType "AutorizarComprobanteReturnType" [] {
    comprobante_response: Option<ComprobanteResponseType> => "comprobanteResponse",
    array_observaciones: Option<ArrayCodigosDescripcionesType> => "arrayObservaciones",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
    resultado: String => "resultado",
} []);

record!(ComprobanteResponseType "ComprobanteResponseType" [] {
    cuit: i64 => "cuit",
    codigo_tipo_comprobante: i16 => "codigoTipoComprobante",
    numero_punto_venta: i16 => "numeroPuntoVenta",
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

record!(ArrayCodigosDescripcionesStringType "ArrayCodigosDescripcionesStringType" [] {
    codigo_descripcion_string: Vec<CodigoDescripcionStringType> => "codigoDescripcionString",
} [] validate_cardinality {
    occurs(codigo_descripcion_string, 1..);
});

record!(CodigoDescripcionStringType "CodigoDescripcionStringType" [] {
    codigo: String => "codigo",
    descripcion: String => "descripcion",
} []);

record!(ConsultarUltimoComprobanteAutorizado "consultarUltimoComprobanteAutorizadoRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    codigo_tipo_comprobante: i16 => "codigoTipoComprobante",
    numero_punto_venta: i16 => "numeroPuntoVenta",
} []);

record!(ConsultarUltimoComprobanteAutorizadoResponse "consultarUltimoComprobanteAutorizadoResponse" [] {
    consultar_ultimo_comprobante_autorizado_return: ConsultarUltimoComprobanteAutorizadoReturnType => "consultarUltimoComprobanteAutorizadoReturn",
} []);

record!(ConsultarUltimoComprobanteAutorizadoReturnType "ConsultarUltimoComprobanteAutorizadoReturnType" [] {
    numero_comprobante: Option<i64> => "numeroComprobante",
    fecha_emision: Option<String> => "fechaEmision",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarComprobanteTipoPVentaNro "consultarComprobanteTipoPVentaNroRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    codigo_tipo_comprobante: i16 => "codigoTipoComprobante",
    numero_punto_venta: i16 => "numeroPuntoVenta",
    numero_comprobante: i64 => "numeroComprobante",
} []);

record!(ConsultarComprobanteTipoPVentaNroResponse "consultarComprobanteTipoPVentaNroResponse" [] {
    consultar_comprobante_return: ConsultarComprobanteReturnType => "consultarComprobanteReturn",
} []);

record!(ConsultarComprobanteReturnType "ConsultarComprobanteReturnType" [] {
    comprobante: Option<ComprobanteType> => "comprobante",
    array_observaciones: Option<ArrayCodigosDescripcionesType> => "arrayObservaciones",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarPuntosVenta "consultarPuntosVentaRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarPuntosVentaResponse "consultarPuntosVentaResponse" [] {
    consultar_puntos_venta_return: ConsultarPuntosVentaReturnType => "consultarPuntosVentaReturn",
} []);

record!(ConsultarPuntosVentaReturnType "ConsultarPuntosVentaReturnType" [] {
    array_puntos_venta: Option<ArrayPuntosVentaType> => "arrayPuntosVenta",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ArrayPuntosVentaType "ArrayPuntosVentaType" [] {
    punto_venta: Vec<PuntosVentaType> => "puntoVenta",
} [] validate_cardinality {
    occurs(punto_venta, 1..);
});

record!(PuntosVentaType "PuntosVentaType" [] {
    numero_punto_venta: i16 => "numeroPuntoVenta",
    bloqueado: String => "bloqueado",
    fecha_baja: Option<String> => "fechaBaja",
} []);

record!(ConsultarTiposComprobantes "consultarTiposComprobantesRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposComprobantesResponse "consultarTiposComprobantesResponse" [] {
    consultar_tipos_comprobantes_return: ConsultarTiposComprobantesReturnType => "consultarTiposComprobantesReturn",
} []);

record!(ConsultarTiposComprobantesReturnType "ConsultarTiposComprobantesReturnType" [] {
    array_tipos_comprobantes: Option<ArrayCodigosDescripcionesType> => "arrayTiposComprobantes",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarMonedas "consultarMonedasRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarMonedasResponse "consultarMonedasResponse" [] {
    consultar_monedas_return: ConsultarMonedasReturnType => "consultarMonedasReturn",
} []);

record!(ConsultarMonedasReturnType "ConsultarMonedasReturnType" [] {
    array_tipos_moneda: Option<ArrayCodigosDescripcionesStringType> => "arrayTiposMoneda",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarCotizacion "consultarCotizacionRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    codigo_moneda: String => "codigoMoneda",
    fecha_cotizacion: String => "fechaCotizacion",
} []);

record!(ConsultarCotizacionResponse "consultarCotizacionResponse" [] {
    consultar_cotizacion_return: ConsultarCotizacionReturnType => "consultarCotizacionReturn",
} []);

record!(ConsultarCotizacionReturnType "ConsultarCotizacionReturnType" [] {
    cotizacion_moneda: Option<crate::FixedDecimal> => "cotizacionMoneda",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarTiposDocumento "consultarTiposDocumentoRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposDocumentoResponse "consultarTiposDocumentoResponse" [] {
    consultar_tipos_documento_return: ConsultarTiposDocumentoReturnType => "consultarTiposDocumentoReturn",
} []);

record!(ConsultarTiposDocumentoReturnType "ConsultarTiposDocumentoReturnType" [] {
    array_tipos_documento: Option<ArrayCodigosDescripcionesType> => "arrayTiposDocumento",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarPaises "consultarPaisesRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarPaisesResponse "consultarPaisesResponse" [] {
    consultar_paises_return: ConsultarPaisesReturnType => "consultarPaisesReturn",
} []);

record!(ConsultarPaisesReturnType "ConsultarPaisesReturnType" [] {
    array_paises: Option<ArrayCodigosDescripcionesStringType> => "arrayPaises",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarCuiTsPaises "consultarCUITsPaisesRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarCuiTsPaisesResponse "consultarCUITsPaisesResponse" [] {
    consultar_cui_ts_paises_return: ConsultarCuitPaisesReturnType => "consultarCUITsPaisesReturn",
} []);

record!(ConsultarCuitPaisesReturnType "ConsultarCuitPaisesReturnType" [] {
    array_cuit_paises: Option<ArrayCodigosDescripcionesStringType> => "arrayCuitPaises",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarTiposIva "consultarTiposIVARequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposIvaResponse "consultarTiposIVAResponse" [] {
    consultar_tipos_iva_return: ConsultarTiposIvaReturnType => "consultarTiposIVAReturn",
} []);

record!(ConsultarTiposIvaReturnType "ConsultarTiposIVAReturnType" [] {
    array_tipos_iva: Option<ArrayCodigosDescripcionesStringType> => "arrayTiposIVA",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarTiposDatosAdicionales "consultarTiposDatosAdicionalesRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposDatosAdicionalesResponse "consultarTiposDatosAdicionalesResponse" [] {
    consultar_tipos_datos_adicionales_return: ConsultarTiposDatosAdicionalesReturnType => "consultarTiposDatosAdicionalesReturn",
} []);

record!(ConsultarTiposDatosAdicionalesReturnType "ConsultarTiposDatosAdicionalesReturnType" [] {
    array_tipos_datos_adicionales: Option<ArrayCodigosDescripcionesStringType> => "arrayTiposDatosAdicionales",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarTiposTributo "consultarTiposTributoRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposTributoResponse "consultarTiposTributoResponse" [] {
    consultar_tipos_tributo_return: ConsultarTiposTributoReturnType => "consultarTiposTributoReturn",
} []);

record!(ConsultarTiposTributoReturnType "ConsultarTiposTributoReturnType" [] {
    array_tipos_tributo: Option<ArrayCodigosDescripcionesStringType> => "arrayTiposTributo",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarCondicionesIva "consultarCondicionesIVARequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarCondicionesIvaResponse "consultarCondicionesIVAResponse" [] {
    consultar_condiciones_iva_return: ConsultarCondicionesIvaReturnType => "consultarCondicionesIVAReturn",
} []);

record!(ConsultarCondicionesIvaReturnType "ConsultarCondicionesIVAReturnType" [] {
    array_condiciones_iva: Option<ArrayCodigosDescripcionesStringType> => "arrayCondicionesIVA",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarNovedades "consultarNovedadesRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarNovedadesResponse "consultarNovedadesResponse" [] {
    consultar_novedades_return: ConsultarNovedadesReturnType => "ConsultarNovedadesReturn",
} []);

record!(ConsultarNovedadesReturnType "ConsultarNovedadesReturnType" [] {
    array_novedades: Option<ArrayCodigosDescripcionesStringType> => "arrayNovedades",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarFormasPago "consultarFormasPagoRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarFormasPagoResponse "consultarFormasPagoResponse" [] {
    consultar_formas_pago_return: ConsultarFormasPagoReturnType => "consultarFormasPagoReturn",
} []);

record!(ConsultarFormasPagoReturnType "ConsultarFormasPagoReturnType" [] {
    array_formas_pago: Option<ArrayCodigosDescripcionesType> => "arrayFormasPago",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarTiposItem "consultarTiposItemRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposItemResponse "consultarTiposItemResponse" [] {
    consultar_tipos_item_return: ConsultarTiposItemReturnType => "consultarTiposItemReturn",
} []);

record!(ConsultarTiposItemReturnType "ConsultarTiposItemReturnType" [] {
    array_tipos_item: Option<ArrayCodigosDescripcionesType> => "arrayTiposItem",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarCodigosItemTurismo "consultarCodigosItemTurismoRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarCodigosItemTurismoResponse "consultarCodigosItemTurismoResponse" [] {
    consultar_codigos_item_turismo_return: ConsultarCodigosItemTurismoReturnType => "consultarCodigosItemTurismoReturn",
} []);

record!(ConsultarCodigosItemTurismoReturnType "ConsultarCodigosItemTurismoReturnType" [] {
    array_codigos_item: Option<ArrayCodigosDescripcionesType> => "arrayCodigosItem",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarRelacionEmisorReceptor "consultarRelacionEmisorReceptorRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarRelacionEmisorReceptorResponse "consultarRelacionEmisorReceptorResponse" [] {
    consultar_relacion_emisor_receptor_return: ConsultarRelacionEmisorReceptorReturnType => "consultarRelacionEmisorReceptorReturn",
} []);

record!(ConsultarRelacionEmisorReceptorReturnType "ConsultarRelacionEmisorReceptorReturnType" [] {
    array_relaciones_emisor_receptor: Option<ArrayCodigosDescripcionesType> => "arrayRelacionesEmisorReceptor",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarTiposCuenta "consultarTiposCuentaRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposCuentaResponse "consultarTiposCuentaResponse" [] {
    consultar_tipos_cuenta_return: ConsultarTiposCuentaReturnType => "consultarTiposCuentaReturn",
} []);

record!(ConsultarTiposCuentaReturnType "ConsultarTiposCuentaReturnType" [] {
    array_tipos_cuenta: Option<ArrayCodigosDescripcionesType> => "arrayTiposCuenta",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarTiposTarjeta "consultarTiposTarjetaRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    forma_pago: i16 => "formaPago",
} []);

record!(ConsultarTiposTarjetaResponse "consultarTiposTarjetaResponse" [] {
    consultar_tipos_tarjeta_return: ConsultarTiposTarjetaReturnType => "consultarTiposTarjetaReturn",
} []);

record!(ConsultarTiposTarjetaReturnType "ConsultarTiposTarjetaReturnType" [] {
    array_tipos_tarjeta: Option<ArrayCodigosDescripcionesType> => "arrayTiposTarjeta",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

operation!(Dummy => DummyResponse, "dummy", "", "dummyResponse", "http://ar.gob.afip.wsct/CTService/dummy", false, false);
operation!(AutorizarComprobante => AutorizarComprobanteResponse, "autorizarComprobante", "m:autorizarComprobanteRequest", "autorizarComprobanteResponse", "http://ar.gob.afip.wsct/CTService/autorizarComprobante", true, true);
operation!(ConsultarUltimoComprobanteAutorizado => ConsultarUltimoComprobanteAutorizadoResponse, "consultarUltimoComprobanteAutorizado", "m:consultarUltimoComprobanteAutorizadoRequest", "consultarUltimoComprobanteAutorizadoResponse", "http://ar.gob.afip.wsct/CTService/consultarUltimoComprobanteAutorizado", true, false);
operation!(ConsultarComprobanteTipoPVentaNro => ConsultarComprobanteTipoPVentaNroResponse, "consultarComprobanteTipoPVentaNro", "m:consultarComprobanteTipoPVentaNroRequest", "consultarComprobanteTipoPVentaNroResponse", "http://ar.gob.afip.wsct/CTService/consultarComprobanteTipoPVentaNro", true, false);
operation!(ConsultarPuntosVenta => ConsultarPuntosVentaResponse, "consultarPuntosVenta", "m:consultarPuntosVentaRequest", "consultarPuntosVentaResponse", "http://ar.gob.afip.wsct/CTService/consultarPuntosVenta", true, false);
operation!(ConsultarTiposComprobantes => ConsultarTiposComprobantesResponse, "consultarTiposComprobantes", "m:consultarTiposComprobantesRequest", "consultarTiposComprobantesResponse", "http://ar.gob.afip.wsct/CTService/consultarTiposComprobantes", true, false);
operation!(ConsultarMonedas => ConsultarMonedasResponse, "consultarMonedas", "m:consultarMonedasRequest", "consultarMonedasResponse", "http://ar.gob.afip.wsct/CTService/consultarMonedas", true, false);
operation!(ConsultarCotizacion => ConsultarCotizacionResponse, "consultarCotizacion", "m:consultarCotizacionRequest", "consultarCotizacionResponse", "http://ar.gob.afip.wsct/CTService/consultarCotizacion", true, false);
operation!(ConsultarTiposDocumento => ConsultarTiposDocumentoResponse, "consultarTiposDocumento", "m:consultarTiposDocumentoRequest", "consultarTiposDocumentoResponse", "http://ar.gob.afip.wsct/CTService/consultarTiposDocumento", true, false);
operation!(ConsultarPaises => ConsultarPaisesResponse, "consultarPaises", "m:consultarPaisesRequest", "consultarPaisesResponse", "http://ar.gob.afip.wsct/CTService/consultarPaises", true, false);
operation!(ConsultarCuiTsPaises => ConsultarCuiTsPaisesResponse, "consultarCUITsPaises", "m:consultarCUITsPaisesRequest", "consultarCUITsPaisesResponse", "http://ar.gob.afip.wsct/CTService/consultarCUITsPaises", true, false);
operation!(ConsultarTiposIva => ConsultarTiposIvaResponse, "consultarTiposIVA", "m:consultarTiposIVARequest", "consultarTiposIVAResponse", "http://ar.gob.afip.wsct/CTService/consultarTiposIVA", true, false);
operation!(ConsultarTiposDatosAdicionales => ConsultarTiposDatosAdicionalesResponse, "consultarTiposDatosAdicionales", "m:consultarTiposDatosAdicionalesRequest", "consultarTiposDatosAdicionalesResponse", "http://ar.gob.afip.wsct/CTService/consultarTiposDatosAdicionales", true, false);
operation!(ConsultarTiposTributo => ConsultarTiposTributoResponse, "consultarTiposTributo", "m:consultarTiposTributoRequest", "consultarTiposTributoResponse", "http://ar.gob.afip.wsct/CTService/consultarTiposTributo", true, false);
operation!(ConsultarCondicionesIva => ConsultarCondicionesIvaResponse, "consultarCondicionesIVA", "m:consultarCondicionesIVARequest", "consultarCondicionesIVAResponse", "http://ar.gob.afip.wsct/CTService/consultarCondicionesIVA", true, false);
operation!(ConsultarNovedades => ConsultarNovedadesResponse, "consultarNovedades", "m:consultarNovedadesRequest", "consultarNovedadesResponse", "http://ar.gob.afip.wsct/CTService/consultarNovedades", true, false);
operation!(ConsultarFormasPago => ConsultarFormasPagoResponse, "consultarFormasPago", "m:consultarFormasPagoRequest", "consultarFormasPagoResponse", "http://ar.gob.afip.wsct/CTService/consultarFormasPago", true, false);
operation!(ConsultarTiposItem => ConsultarTiposItemResponse, "consultarTiposItem", "m:consultarTiposItemRequest", "consultarTiposItemResponse", "http://ar.gob.afip.wsct/CTService/consultarTiposItem", true, false);
operation!(ConsultarCodigosItemTurismo => ConsultarCodigosItemTurismoResponse, "consultarCodigosItemTurismo", "m:consultarCodigosItemTurismoRequest", "consultarCodigosItemTurismoResponse", "http://ar.gob.afip.wsct/CTService/consultarCodigosItemTurismo", true, false);
operation!(ConsultarRelacionEmisorReceptor => ConsultarRelacionEmisorReceptorResponse, "consultarRelacionEmisorReceptor", "m:consultarRelacionEmisorReceptorRequest", "consultarRelacionEmisorReceptorResponse", "http://ar.gob.afip.wsct/CTService/consultarRelacionEmisorReceptor", true, false);
operation!(ConsultarTiposCuenta => ConsultarTiposCuentaResponse, "consultarTiposCuenta", "m:consultarTiposCuentaRequest", "consultarTiposCuentaResponse", "http://ar.gob.afip.wsct/CTService/consultarTiposCuenta", true, false);
operation!(ConsultarTiposTarjeta => ConsultarTiposTarjetaResponse, "consultarTiposTarjeta", "m:consultarTiposTarjetaRequest", "consultarTiposTarjetaResponse", "http://ar.gob.afip.wsct/CTService/consultarTiposTarjeta", true, false);
