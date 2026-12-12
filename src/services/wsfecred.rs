//! Typed wsfecred requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wsfecred",
    namespace: "http://ar.gob.afip.wsfecred/FECredService/",
    sandbox: "https://fwshomo.afip.gov.ar/wsfecred/FECredService",
    production: "https://serviciosjava.afip.gob.ar/wsfecred/FECredService",
    ticket: "wsfecred",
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

record!(ConsultarComprobantes "consultarComprobantesRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    rol_cuit_representada: String => "rolCUITRepresentada",
    cuit_contraparte: Option<i64> => "CUITContraparte",
    cod_tipo_cmp: Option<i16> => "codTipoCmp",
    estado_cmp: Option<String> => "estadoCmp",
    fecha: Option<FiltroFechaType> => "fecha",
    cod_cta_cte: Option<i64> => "codCtaCte",
    estado_cta_cte: Option<String> => "estadoCtaCte",
    nro_pagina: Option<i16> => "nroPagina",
} []);

record!(FiltroFechaType "FiltroFechaType" [] {
    tipo: String => "tipo",
    desde: String => "desde",
    hasta: String => "hasta",
} []);

record!(ConsultarComprobantesResponse "consultarComprobantesResponse" [] {
    consultar_cmp_return: ConsultarCmpReturnType => "consultarCmpReturn",
} []);

record!(ConsultarCmpReturnType "ConsultarCmpReturnType" [] {
    array_comprobantes: Option<ArrayComprobantesType> => "arrayComprobantes",
    nro_pagina: Option<i16> => "nroPagina",
    hay_mas: Option<String> => "hayMas",
    evento: Option<CodigoDescripcionType> => "evento",
    array_observaciones: Option<ArrayCodigosDescripcionesType> => "arrayObservaciones",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ArrayComprobantesType "ArrayComprobantesType" [] {
    comprobante: Vec<ComprobanteType> => "comprobante",
} [] validate_cardinality {
    occurs(comprobante, 1..);
});

record!(ComprobanteType "ComprobanteType" [] {
    cuit_emisor: i64 => "cuitEmisor",
    razon_social_emi: String => "razonSocialEmi",
    cod_tipo_cmp: i16 => "codTipoCmp",
    ptovta: i32 => "ptovta",
    nro_cmp: i64 => "nroCmp",
    cuit_receptor: i64 => "cuitReceptor",
    razon_social_recep: String => "razonSocialRecep",
    tipo_cod_auto: String => "tipoCodAuto",
    cod_autorizacion: i64 => "codAutorizacion",
    fecha_emision: String => "fechaEmision",
    fecha_puesta_dispo: Option<String> => "fechaPuestaDispo",
    fecha_ven_pago: Option<String> => "fechaVenPago",
    fecha_ven_acep: Option<String> => "fechaVenAcep",
    importe_total: crate::FixedDecimal => "importeTotal",
    cod_moneda: String => "codMoneda",
    cotizacion_moneda: crate::FixedDecimal => "cotizacionMoneda",
    cbu_emisor: Option<String> => "CBUEmisor",
    alias_emisor: Option<String> => "AliasEmisor",
    es_anulacion: Option<String> => "esAnulacion",
    es_post_aceptacion: Option<String> => "esPostAceptacion",
    id_comprobante_asociado: Option<IdComprobanteType> => "idComprobanteAsociado",
    referencias_comerciales: Option<ArrayTexto250SimpleType> => "referenciasComerciales",
    array_subtotales_iva: Option<ArraySubtotalesIvaType> => "arraySubtotalesIVA",
    array_otros_tributos: Option<ArrayOtrosTributosType> => "arrayOtrosTributos",
    array_items: Option<ArrayItemsType> => "arrayItems",
    datos_generales: Option<String> => "datosGenerales",
    datos_comerciales: Option<String> => "datosComerciales",
    leyenda_comercial: Option<String> => "leyendaComercial",
    cod_cta_cte: i64 => "codCtaCte",
    estado: EstadoCmpType => "estado",
    tipo_acep: Option<String> => "tipoAcep",
    fecha_hora_acep: Option<String> => "fechaHoraAcep",
    array_motivos_rechazo: Option<ArrayMotivosRechazoType> => "arrayMotivosRechazo",
    opcion_transferencia: Option<String> => "opcionTransferencia",
    info_transferencia: Option<InfoTransferenciaType> => "infoTransferencia",
} []);

record!(IdComprobanteType "IdComprobanteType" [] {
    cuit_emisor: i64 => "CUITEmisor",
    cod_tipo_cmp: i16 => "codTipoCmp",
    pto_vta: i32 => "ptoVta",
    nro_cmp: i64 => "nroCmp",
} []);

record!(ArrayTexto250SimpleType "ArrayTexto250SimpleType" [] {
    texto: Vec<String> => "texto",
} [] validate_cardinality {
    occurs(texto, 1..);
});

record!(ArraySubtotalesIvaType "ArraySubtotalesIVAType" [] {
    subtotal_iva: Vec<SubtotalIvaType> => "subtotalIVA",
} [] validate_cardinality {
    occurs(subtotal_iva, 1..);
});

record!(SubtotalIvaType "SubtotalIVAType" [] {
    codigo: i16 => "codigo",
    base_imponible: crate::FixedDecimal => "baseImponible",
    importe: crate::FixedDecimal => "importe",
} []);

record!(ArrayOtrosTributosType "ArrayOtrosTributosType" [] {
    otro_tributo: Vec<OtroTributoType> => "otroTributo",
} [] validate_cardinality {
    occurs(otro_tributo, 1..);
});

record!(OtroTributoType "OtroTributoType" [] {
    codigo: i16 => "codigo",
    detalle: Option<String> => "detalle",
    base_imponible: crate::FixedDecimal => "baseImponible",
    importe: crate::FixedDecimal => "importe",
} []);

record!(ArrayItemsType "ArrayItemsType" [] {
    item: Vec<ItemType> => "item",
} [] validate_cardinality {
    occurs(item, 1..);
});

record!(ItemType "ItemType" [] {
    orden: i32 => "orden",
    unidades_mtx: Option<i32> => "unidadesMtx",
    codigo_mtx: Option<String> => "codigoMtx",
    codigo: Option<String> => "codigo",
    descripcion: String => "descripcion",
    cod_nom_mercosur: Option<String> => "codNomMercosur",
    cantidad: Option<crate::FixedDecimal> => "cantidad",
    codigo_unidad_medida: Option<i16> => "codigoUnidadMedida",
    precio_unitario: Option<crate::FixedDecimal> => "precioUnitario",
    importe_bonificacion: Option<crate::FixedDecimal> => "importeBonificacion",
    codigo_condicion_iva: i16 => "codigoCondicionIVA",
    importe_iva: Option<crate::FixedDecimal> => "importeIVA",
    importe_item: crate::FixedDecimal => "importeItem",
} []);

record!(EstadoCmpType "EstadoCmpType" [] {
    estado: String => "estado",
    fecha_hora_estado: String => "fechaHoraEstado",
} []);

record!(ArrayMotivosRechazoType "ArrayMotivosRechazoType" [] {
    motivo_rechazo: Vec<MotivoRechazoType> => "motivoRechazo",
} [] validate_cardinality {
    occurs(motivo_rechazo, 1..);
});

record!(MotivoRechazoType "MotivoRechazoType" [] {
    cod_motivo: i16 => "codMotivo",
    desc_motivo: String => "descMotivo",
    justificacion: String => "justificacion",
} []);

record!(InfoTransferenciaType "InfoTransferenciaType" [] {
    info_agt_dpto_cltv: Option<InfoAgtDptoCltvType> => "infoAgtDptoCltv",
    info_sca: Option<InfoScaType> => "infoSCA",
} [] validate_cardinality {
    choice(info_agt_dpto_cltv, info_sca);
});

record!(InfoAgtDptoCltvType "InfoAgtDptoCltvType" [] {
    fecha_info: String => "fechaInfo",
    cta_agente: CuentaEnAgenteType => "ctaAgente",
    recibida: String => "recibida",
    fecha_lectura: Option<String> => "fechaLectura",
    fecha_recep: Option<String> => "fechaRecep",
    aceptada: Option<String> => "aceptada",
    motivo_rechazo: Option<String> => "motivoRechazo",
    id_pago_agt_dpto_cltv: Option<String> => "idPagoAgtDptoCltv",
    cbu_agt_dpto_cltv: Option<String> => "CBUAgtDptoCltv",
} []);

record!(CuentaEnAgenteType "CuentaEnAgenteType" [] {
    cuit_agente: i64 => "cuitAgente",
    razon_social_agente: Option<String> => "razonSocialAgente",
    id_cuenta: String => "idCuenta",
    denominacion: Option<String> => "denominacion",
} []);

record!(InfoScaType "InfoSCAType" [] {
    fecha_aceptacion_factura: String => "fechaAceptacionFactura",
    informa_cbu_receptor: String => "informaCBUReceptor",
    cbu_receptor: Option<String> => "CBUReceptor",
    cbu_validada: Option<String> => "CBUValidada",
    fecha_lectura_sca: Option<String> => "fechaLecturaSCA",
} []);

record!(CodigoDescripcionType "CodigoDescripcionType" [] {
    codigo: i16 => "codigo",
    descripcion: String => "descripcion",
} []);

record!(ArrayCodigosDescripcionesType "ArrayCodigosDescripcionesType" [] {
    codigo_descripcion: Vec<CodigoDescripcionType> => "codigoDescripcion",
} [] validate_cardinality {
    occurs(codigo_descripcion, 1..);
});

record!(ArrayCodigosDescripcionesStringType "ArrayCodigosDescripcionesStringType" [] {
    codigo_descripcion_string: Vec<CodigoDescripcionStringType> => "codigoDescripcionString",
} [] validate_cardinality {
    occurs(codigo_descripcion_string, 1..);
});

record!(CodigoDescripcionStringType "CodigoDescripcionStringType" [] {
    codigo: String => "codigo",
    descripcion: String => "descripcion",
} []);

record!(RechazarNotaDc "rechazarNotaDCRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    id_comprobante: IdComprobanteType => "idComprobante",
    array_motivos_rechazo: ArrayMotivosRechazoType => "arrayMotivosRechazo",
} []);

record!(RechazarNotaDcResponse "rechazarNotaDCResponse" [] {
    rechazar_nota_dc_return: RechazarNotaDcReturnType => "rechazarNotaDCReturn",
} []);

record!(RechazarNotaDcReturnType "RechazarNotaDCReturnType" [] {
    id_comprobante: IdComprobanteType => "idComprobante",
    resultado: String => "resultado",
    evento: Option<CodigoDescripcionType> => "evento",
    array_observaciones: Option<ArrayCodigosDescripcionesType> => "arrayObservaciones",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarCtasCtes "consultarCtasCtesRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    rol_cuit_representada: String => "rolCUITRepresentada",
    cuit_contraparte: Option<i64> => "CUITContraparte",
    fecha: Option<FiltroFechaType> => "fecha",
    estado_cta_cte: Option<String> => "estadoCtaCte",
    nro_pagina: Option<i16> => "nroPagina",
    opcion_transferencia: Option<String> => "opcionTransferencia",
} []);

record!(ConsultarCtasCtesResponse "consultarCtasCtesResponse" [] {
    consultar_ctas_ctes_return: ConsultarCtasCtesReturnType => "consultarCtasCtesReturn",
} []);

record!(ConsultarCtasCtesReturnType "ConsultarCtasCtesReturnType" [] {
    array_infos_cta_cte: Option<ArrayInfosCtaCteType> => "arrayInfosCtaCte",
    nro_pagina: Option<i16> => "nroPagina",
    hay_mas: Option<String> => "hayMas",
    evento: Option<CodigoDescripcionType> => "evento",
    array_observaciones: Option<ArrayCodigosDescripcionesType> => "arrayObservaciones",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ArrayInfosCtaCteType "ArrayInfosCtaCteType" [] {
    info_cta_cte: Vec<InfoCtaCteType> => "infoCtaCte",
} [] validate_cardinality {
    occurs(info_cta_cte, 1..);
});

record!(InfoCtaCteType "InfoCtaCteType" [] {
    cod_cta_cte: i64 => "codCtaCte",
    estado_cta_cte: EstadoCtaCteType => "estadoCtaCte",
    id_factura_credito: IdComprobanteType => "idFacturaCredito",
    importe_total_fc: crate::FixedDecimal => "importeTotalFC",
    saldo: crate::FixedDecimal => "saldo",
    saldo_aceptado: Option<crate::FixedDecimal> => "saldoAceptado",
    cod_moneda: String => "codMoneda",
    opcion_transferencia: String => "opcionTransferencia",
} []);

record!(EstadoCtaCteType "EstadoCtaCteType" [] {
    estado: String => "estado",
    fecha_hora_estado: String => "fechaHoraEstado",
} []);

record!(ConsultarCtaCte "consultarCtaCteRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    id_cta_cte: IdCtaCteType => "idCtaCte",
} []);

record!(IdCtaCteType "IdCtaCteType" [] {
    cod_cta_cte: Option<i64> => "codCtaCte",
    id_factura: Option<IdComprobanteType> => "idFactura",
} [] validate_cardinality {
    choice(cod_cta_cte, id_factura);
});

record!(ConsultarCtaCteResponse "consultarCtaCteResponse" [] {
    consultar_cta_cte_return: ConsultarCtaCteReturnType => "consultarCtaCteReturn",
} []);

record!(ConsultarCtaCteReturnType "ConsultarCtaCteReturnType" [] {
    cta_cte: Option<CuentaCorrienteType> => "ctaCte",
    evento: Option<CodigoDescripcionType> => "evento",
    array_observaciones: Option<ArrayCodigosDescripcionesType> => "arrayObservaciones",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(CuentaCorrienteType "CuentaCorrienteType" [] {
    cod_cta_cte: i64 => "codCtaCte",
    estado_cta_cte: EstadoCtaCteType => "estadoCtaCte",
    factura: ComprobanteType => "factura",
    array_notas_dc_asociadas: Option<ArrayComprobantesType> => "arrayNotasDCAsociadas",
    array_formas_cancelacion: Option<ArrayCodigosDescripcionesType> => "arrayFormasCancelacion",
    array_retenciones: Option<ArrayRetencionesType> => "arrayRetenciones",
    array_ajustes_operacion: Option<ArrayAjustesOperacionType> => "arrayAjustesOperacion",
    importe_inicial: crate::FixedDecimal => "importeInicial",
    importe_total_notas_dc: Option<crate::FixedDecimal> => "importeTotalNotasDC",
    importe_cancelado: Option<crate::FixedDecimal> => "importeCancelado",
    importe_total_ret_pesos: Option<crate::FixedDecimal> => "importeTotalRetPesos",
    importe_embargo_pesos: Option<crate::FixedDecimal> => "importeEmbargoPesos",
    saldo_aceptado: Option<crate::FixedDecimal> => "saldoAceptado",
    saldo: crate::FixedDecimal => "saldo",
    cod_moneda: String => "codMoneda",
    cotizacion_moneda_ult: crate::FixedDecimal => "cotizacionMonedaUlt",
} []);

record!(ArrayRetencionesType "ArrayRetencionesType" [] {
    retencion: Vec<RetencionType> => "retencion",
} [] validate_cardinality {
    occurs(retencion, 1..);
});

record!(RetencionType "RetencionType" [] {
    cod_tipo: i16 => "codTipo",
    importe: crate::FixedDecimal => "importe",
    porcentaje: crate::FixedDecimal => "porcentaje",
    desc_motivo: Option<String> => "descMotivo",
} []);

record!(ArrayAjustesOperacionType "ArrayAjustesOperacionType" [] {
    ajuste: Vec<AjusteOperacionType> => "ajuste",
} [] validate_cardinality {
    occurs(ajuste, 1..);
});

record!(AjusteOperacionType "AjusteOperacionType" [] {
    codigo: i16 => "codigo",
    importe: crate::FixedDecimal => "importe",
} []);

record!(InformarCancelacionTotalFeCred "informarCancelacionTotalFECredRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    id_cta_cte: IdCtaCteType => "idCtaCte",
    array_formas_cancelacion: ArrayCodigosDescripcionesType => "arrayFormasCancelacion",
    importe_cancelacion: crate::FixedDecimal => "importeCancelacion",
} []);

record!(InformarCancelacionTotalFeCredResponse "informarCancelacionTotalFECredResponse" [] {
    operacion_fe_cred_return: OperacionFeCredReturnType => "operacionFECredReturn",
} []);

record!(OperacionFeCredReturnType "OperacionFECredReturnType" [] {
    resultado: String => "resultado",
    id_cta_cte: IdCtaCteType => "idCtaCte",
    evento: Option<CodigoDescripcionType> => "evento",
    array_observaciones: Option<ArrayCodigosDescripcionesType> => "arrayObservaciones",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(AceptarFeCred "aceptarFECredRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    id_cta_cte: IdCtaCteType => "idCtaCte",
    array_confirmar_notas_dc: Option<ArrayConfirmarNotasType> => "arrayConfirmarNotasDC",
    array_formas_cancelacion: Option<ArrayCodigosDescripcionesType> => "arrayFormasCancelacion",
    array_retenciones: Option<ArrayRetencionesType> => "arrayRetenciones",
    array_ajustes_operacion: Option<ArrayAjustesOperacionType> => "arrayAjustesOperacion",
    tipo_cancelacion: Option<String> => "tipoCancelacion",
    importe_cancelado: Option<crate::FixedDecimal> => "importeCancelado",
    importe_total_ret_pesos: Option<crate::FixedDecimal> => "importeTotalRetPesos",
    importe_embargo_pesos: Option<crate::FixedDecimal> => "importeEmbargoPesos",
    saldo_aceptado: crate::FixedDecimal => "saldoAceptado",
    cod_moneda: String => "codMoneda",
    cotizacion_moneda_ult: crate::FixedDecimal => "cotizacionMonedaUlt",
    informa_cbu: Option<String> => "informaCBU",
    cbu_comprador: Option<String> => "CBUComprador",
} []);

record!(ArrayConfirmarNotasType "ArrayConfirmarNotasType" [] {
    confirmar_nota: Vec<ConfirmarNotaDcType> => "confirmarNota",
} [] validate_cardinality {
    occurs(confirmar_nota, 1..);
});

record!(ConfirmarNotaDcType "ConfirmarNotaDCType" [] {
    acepta: String => "acepta",
    id_nota: IdComprobanteType => "idNota",
} []);

record!(AceptarFeCredResponse "aceptarFECredResponse" [] {
    operacion_fe_cred_return: OperacionFeCredReturnType => "operacionFECredReturn",
} []);

record!(RechazarFeCred "rechazarFECredRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    id_cta_cte: IdCtaCteType => "idCtaCte",
    array_motivos_rechazo: ArrayMotivosRechazoType => "arrayMotivosRechazo",
} []);

record!(RechazarFeCredResponse "rechazarFECredResponse" [] {
    operacion_fe_cred_return: OperacionFeCredReturnType => "operacionFECredReturn",
} []);

record!(InformarFacturaAgtDptoCltv "informarFacturaAgtDptoCltvRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    id_cta_cte: IdCtaCteType => "idCtaCte",
    cta_agente: CuentaEnAgenteType => "ctaAgente",
} []);

record!(InformarFacturaAgtDptoCltvResponse "informarFacturaAgtDptoCltvResponse" [] {
    operacion_fe_cred_return: OperacionFeCredReturnType => "operacionFECredReturn",
} []);

record!(ConsultarFacturasAgtDptoCltv "consultarFacturasAgtDptoCltvRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    id_cta_cte: Option<IdCtaCteType> => "idCtaCte",
    filtro_fecha: Option<FiltroFechaType> => "filtroFecha",
} []);

record!(ConsultarFacturasAgtDptoCltvResponse "consultarFacturasAgtDptoCltvResponse" [] {
    consultar_facturas_agt_dpto_cltv_return: ConsultarFacturasAgtDptoCltvReturnType => "consultarFacturasAgtDptoCltvReturn",
} []);

record!(ConsultarFacturasAgtDptoCltvReturnType "ConsultarFacturasAgtDptoCltvReturnType" [] {
    array_facturas_agt_dpto_cltv: Option<ArrayFacturasAgtDptoCltvType> => "arrayFacturasAgtDptoCltv",
    evento: Option<CodigoDescripcionType> => "evento",
    array_observaciones: Option<ArrayCodigosDescripcionesType> => "arrayObservaciones",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ArrayFacturasAgtDptoCltvType "ArrayFacturasAgtDptoCltvType" [] {
    factura_informada: Vec<FacturaInformadaAgtDptoCltvType> => "facturaInformada",
} [] validate_cardinality {
    occurs(factura_informada, 1..);
});

record!(FacturaInformadaAgtDptoCltvType "FacturaInformadaAgtDptoCltvType" [] {
    id_factura: IdComprobanteType => "idFactura",
    info_agt_dpto_cltv: InfoAgtDptoCltvType => "infoAgtDptoCltv",
} []);

record!(ConsultarCuentasEnAgtDptoCltv "consultarCuentasEnAgtDptoCltvRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarCuentasEnAgtDptoCltvResponse "consultarCuentasEnAgtDptoCltvResponse" [] {
    consultar_cuentas_en_agt_dpto_cltv_return: ConsultarCuentasEnAgtDptoCltvReturnType => "consultarCuentasEnAgtDptoCltvReturn",
} []);

record!(ConsultarCuentasEnAgtDptoCltvReturnType "ConsultarCuentasEnAgtDptoCltvReturnType" [] {
    array_cuentas_en_agente: Option<ArrayCuentasEnAgenteType> => "arrayCuentasEnAgente",
    array_observacion: Option<ArrayCodigosDescripcionesType> => "arrayObservacion",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ArrayCuentasEnAgenteType "ArrayCuentasEnAgenteType" [] {
    cuenta_en_agente: Vec<CuentaEnAgenteType> => "cuentaEnAgente",
} [] validate_cardinality {
    occurs(cuenta_en_agente, 1..);
});

record!(ConsultarObligadoRecepcion "consultarObligadoRecepcionRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    cuit_consultada: i64 => "cuitConsultada",
} []);

record!(ConsultarObligadoRecepcionResponse "consultarObligadoRecepcionResponse" [] {
    consultar_obligado_recepcion_return: ConsultarObligadoRecepcionReturnType => "consultarObligadoRecepcionReturn",
} []);

record!(ConsultarObligadoRecepcionReturnType "consultarObligadoRecepcionReturnType" [] {
    respuesta: Option<String> => "respuesta",
    desde: Option<String> => "desde",
    array_observacion: Option<ArrayCodigosDescripcionesType> => "arrayObservacion",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarTiposRetenciones "consultarTiposRetencionesRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposRetencionesResponse "consultarTiposRetencionesResponse" [] {
    consultar_tipos_retenciones_return: ConsultarTiposRetencionesReturnType => "consultarTiposRetencionesReturn",
} []);

record!(ConsultarTiposRetencionesReturnType "ConsultarTiposRetencionesReturnType" [] {
    array_tipos_retenciones: Option<ArrayTiposRetencionesType> => "arrayTiposRetenciones",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ArrayTiposRetencionesType "ArrayTiposRetencionesType" [] {
    tipo_retencion: Vec<TipoRetencionType> => "tipoRetencion",
} [] validate_cardinality {
    occurs(tipo_retencion, 1..);
});

record!(TipoRetencionType "TipoRetencionType" [] {
    codigo_jurisdiccion: i16 => "codigoJurisdiccion",
    descripcion_jurisdiccion: String => "descripcionJurisdiccion",
    porcentaje_retencion: crate::FixedDecimal => "porcentajeRetencion",
} []);

record!(ConsultarTiposMotivosRechazo "consultarTiposMotivosRechazoRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposMotivosRechazoResponse "consultarTiposMotivosRechazoResponse" [] {
    codigo_descripcion_return: ConsultarCodigoDescripcionReturnType => "codigoDescripcionReturn",
} []);

record!(ConsultarCodigoDescripcionReturnType "ConsultarCodigoDescripcionReturnType" [] {
    array_codigo_descripcion: Option<ArrayCodigosDescripcionesType> => "arrayCodigoDescripcion",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarTiposFormasCancelacion "consultarTiposFormasCancelacionRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposFormasCancelacionResponse "consultarTiposFormasCancelacionResponse" [] {
    codigo_descripcion_return: ConsultarCodigoDescripcionReturnType => "codigoDescripcionReturn",
} []);

record!(ObtenerRemitos "obtenerRemitosRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    id_comprobante: IdComprobanteType => "idComprobante",
} []);

record!(ObtenerRemitosResponse "obtenerRemitosResponse" [] {
    obtener_remitos_return: ObtenerRemitosReturnType => "obtenerRemitosReturn",
} []);

record!(ObtenerRemitosReturnType "ObtenerRemitosReturnType" [] {
    array_ids_remitos: Option<ArrayIdsComprobantesType> => "arrayIdsRemitos",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ArrayIdsComprobantesType "ArrayIdsComprobantesType" [] {
    ids_comprobantes: Vec<IdComprobanteType> => "idsComprobantes",
} [] validate_cardinality {
    occurs(ids_comprobantes, 1..);
});

record!(ConsultarHistorialEstadosComprobante "consultarHistorialEstadosComprobanteRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    id_comprobante: IdComprobanteType => "idComprobante",
} []);

record!(ConsultarHistorialEstadosComprobanteResponse "consultarHistorialEstadosComprobanteResponse" [] {
    consultar_historial_estados_comprobante_return: ConsultarHistorialEstadosComprobanteReturnType => "consultarHistorialEstadosComprobanteReturn",
} []);

record!(ConsultarHistorialEstadosComprobanteReturnType "ConsultarHistorialEstadosComprobanteReturnType" [] {
    id_comprobante: IdComprobanteType => "idComprobante",
    array_historial_estados: ArrayHistorialEstadosComprobanteType => "arrayHistorialEstados",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ArrayHistorialEstadosComprobanteType "ArrayHistorialEstadosComprobanteType" [] {
    estado_historico: Vec<EstadoCmpType> => "estadoHistorico",
} [] validate_cardinality {
    occurs(estado_historico, 1..);
});

record!(ConsultarHistorialEstadosCtaCte "consultarHistorialEstadosCtaCteRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    id_cta_cte: IdCtaCteType => "idCtaCte",
} []);

record!(ConsultarHistorialEstadosCtaCteResponse "consultarHistorialEstadosCtaCteResponse" [] {
    consultar_historial_estados_cta_cte_return: ConsultarHistorialEstadosCtaCteReturnType => "consultarHistorialEstadosCtaCteReturn",
} []);

record!(ConsultarHistorialEstadosCtaCteReturnType "consultarHistorialEstadosCtaCteReturnType" [] {
    id_cta_cte: IdCtaCteType => "idCtaCte",
    array_historial_estados: ArrayHistorialEstadosCtaCteType => "arrayHistorialEstados",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ArrayHistorialEstadosCtaCteType "ArrayHistorialEstadosCtaCteType" [] {
    estado_historico: Vec<EstadoCtaCteType> => "estadoHistorico",
} [] validate_cardinality {
    occurs(estado_historico, 1..);
});

record!(ConsultarTiposAjustesOperacion "consultarTiposAjustesOperacionRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposAjustesOperacionResponse "consultarTiposAjustesOperacionResponse" [] {
    codigo_descripcion_return: ConsultarCodigoDescripcionReturnType => "codigoDescripcionReturn",
} []);

record!(ConsultarMontoObligadoRecepcion "consultarMontoObligadoRecepcionRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    cuit_consultada: i64 => "cuitConsultada",
    fecha_emision: String => "fechaEmision",
} []);

record!(ConsultarMontoObligadoRecepcionResponse "consultarMontoObligadoRecepcionResponse" [] {
    consultar_monto_obligado_recepcion_return: ConsultarMontoObligadoRecepcionReturnType => "consultarMontoObligadoRecepcionReturn",
} []);

record!(ConsultarMontoObligadoRecepcionReturnType "ConsultarMontoObligadoRecepcionReturnType" [] {
    obligado: Option<String> => "obligado",
    monto_desde: Option<crate::FixedDecimal> => "montoDesde",
    array_observacion: Option<ArrayCodigosDescripcionesType> => "arrayObservacion",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ModificarOpcionTransferencia "modificarOpcionTransferenciaRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    id_cta_cte: IdCtaCteType => "idCtaCte",
    opcion_transferencia: String => "opcionTransferencia",
} []);

record!(ModificarOpcionTransferenciaResponse "modificarOpcionTransferenciaResponse" [] {
    operacion_fe_cred_return: OperacionFeCredReturnType => "operacionFECredReturn",
} []);

operation!(Dummy => DummyResponse, "dummy", "", "dummyResponse", "http://ar.gob.afip.wsfecred/FECredService/dummy", false, false);
operation!(ConsultarComprobantes => ConsultarComprobantesResponse, "consultarComprobantes", "m:consultarComprobantesRequest", "consultarComprobantesResponse", "http://ar.gob.afip.wsfecred/FECredService/consultarComprobantes", true, false);
operation!(RechazarNotaDc => RechazarNotaDcResponse, "rechazarNotaDC", "m:rechazarNotaDCRequest", "rechazarNotaDCResponse", "http://ar.gob.afip.wsfecred/FECredService/rechazarNotaDC", true, true);
operation!(ConsultarCtasCtes => ConsultarCtasCtesResponse, "consultarCtasCtes", "m:consultarCtasCtesRequest", "consultarCtasCtesResponse", "http://ar.gob.afip.wsfecred/FECredService/consultarCtasCtes", true, false);
operation!(ConsultarCtaCte => ConsultarCtaCteResponse, "consultarCtaCte", "m:consultarCtaCteRequest", "consultarCtaCteResponse", "http://ar.gob.afip.wsfecred/FECredService/consultarCtaCte", true, false);
operation!(InformarCancelacionTotalFeCred => InformarCancelacionTotalFeCredResponse, "informarCancelacionTotalFECred", "m:informarCancelacionTotalFECredRequest", "informarCancelacionTotalFECredResponse", "http://ar.gob.afip.wsfecred/FECredService/informarCancelacionTotalFECred", true, true);
operation!(AceptarFeCred => AceptarFeCredResponse, "aceptarFECred", "m:aceptarFECredRequest", "aceptarFECredResponse", "http://ar.gob.afip.wsfecred/FECredService/aceptarFECred", true, true);
operation!(RechazarFeCred => RechazarFeCredResponse, "rechazarFECred", "m:rechazarFECredRequest", "rechazarFECredResponse", "http://ar.gob.afip.wsfecred/FECredService/rechazarFECred", true, true);
operation!(InformarFacturaAgtDptoCltv => InformarFacturaAgtDptoCltvResponse, "informarFacturaAgtDptoCltv", "m:informarFacturaAgtDptoCltvRequest", "informarFacturaAgtDptoCltvResponse", "http://ar.gob.afip.wsfecred/FECredService/informarFacturaAgtDptoCltv", true, true);
operation!(ConsultarFacturasAgtDptoCltv => ConsultarFacturasAgtDptoCltvResponse, "consultarFacturasAgtDptoCltv", "m:consultarFacturasAgtDptoCltvRequest", "consultarFacturasAgtDptoCltvResponse", "http://ar.gob.afip.wsfecred/FECredService/consultarFacturasAgtDptoCltv", true, false);
operation!(ConsultarCuentasEnAgtDptoCltv => ConsultarCuentasEnAgtDptoCltvResponse, "consultarCuentasEnAgtDptoCltv", "m:consultarCuentasEnAgtDptoCltvRequest", "consultarCuentasEnAgtDptoCltvResponse", "http://ar.gob.afip.wsfecred/FECredService/consultarCuentasEnAgtDptoCltv", true, false);
operation!(ConsultarObligadoRecepcion => ConsultarObligadoRecepcionResponse, "consultarObligadoRecepcion", "m:consultarObligadoRecepcionRequest", "consultarObligadoRecepcionResponse", "http://ar.gob.afip.wsfecred/FECredService/consultarObligadoRecepcion", true, false);
operation!(ConsultarTiposRetenciones => ConsultarTiposRetencionesResponse, "consultarTiposRetenciones", "m:consultarTiposRetencionesRequest", "consultarTiposRetencionesResponse", "http://ar.gob.afip.wsfecred/FECredService/consultarTiposRetenciones", true, false);
operation!(ConsultarTiposMotivosRechazo => ConsultarTiposMotivosRechazoResponse, "consultarTiposMotivosRechazo", "m:consultarTiposMotivosRechazoRequest", "consultarTiposMotivosRechazoResponse", "http://ar.gob.afip.wsfecred/FECredService/consultarTiposMotivosRechazo", true, false);
operation!(ConsultarTiposFormasCancelacion => ConsultarTiposFormasCancelacionResponse, "consultarTiposFormasCancelacion", "m:consultarTiposFormasCancelacionRequest", "consultarTiposFormasCancelacionResponse", "http://ar.gob.afip.wsfecred/FECredService/consultarTiposFormasCancelacion", true, false);
operation!(ObtenerRemitos => ObtenerRemitosResponse, "obtenerRemitos", "m:obtenerRemitosRequest", "obtenerRemitosResponse", "http://ar.gob.afip.wsfecred/FECredService/obtenerRemitos", true, false);
operation!(ConsultarHistorialEstadosComprobante => ConsultarHistorialEstadosComprobanteResponse, "consultarHistorialEstadosComprobante", "m:consultarHistorialEstadosComprobanteRequest", "consultarHistorialEstadosComprobanteResponse", "http://ar.gob.afip.wsfecred/FECredService/consultarHistorialEstadosComprobante", true, false);
operation!(ConsultarHistorialEstadosCtaCte => ConsultarHistorialEstadosCtaCteResponse, "consultarHistorialEstadosCtaCte", "m:consultarHistorialEstadosCtaCteRequest", "consultarHistorialEstadosCtaCteResponse", "http://ar.gob.afip.wsfecred/FECredService/consultarHistorialEstadosCtaCte", true, false);
operation!(ConsultarTiposAjustesOperacion => ConsultarTiposAjustesOperacionResponse, "consultarTiposAjustesOperacion", "m:consultarTiposAjustesOperacionRequest", "consultarTiposAjustesOperacionResponse", "http://ar.gob.afip.wsfecred/FECredService/consultarTiposAjustesOperacion", true, false);
operation!(ConsultarMontoObligadoRecepcion => ConsultarMontoObligadoRecepcionResponse, "consultarMontoObligadoRecepcion", "m:consultarMontoObligadoRecepcionRequest", "consultarMontoObligadoRecepcionResponse", "http://ar.gob.afip.wsfecred/FECredService/consultarMontoObligadoRecepcion", true, false);
operation!(ModificarOpcionTransferencia => ModificarOpcionTransferenciaResponse, "modificarOpcionTransferencia", "m:modificarOpcionTransferenciaRequest", "modificarOpcionTransferenciaResponse", "http://ar.gob.afip.wsfecred/FECredService/modificarOpcionTransferencia", true, true);
