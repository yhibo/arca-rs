//! Typed wslpg requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wslpg",
    namespace: "http://serviciosjava.afip.gob.ar/wslpg/",
    sandbox: "https://fwshomo.afip.gov.ar/wslpg/LpgService",
    production: "https://serviciosjava.afip.gob.ar/wslpg/LpgService",
    ticket: "wslpg",
    extra_namespaces: "",
    soap12: false,
};

record!(Dummy "dummy" [] {

} []);

record!(DummyResponse "dummyResp" [] {
    return_value: ReturnDummyRespType => "return",
} []);

record!(ReturnDummyRespType "returnDummyRespType" [] {
    appserver: String => "appserver",
    authserver: String => "authserver",
    dbserver: String => "dbserver",
} []);

record!(LiquidacionAutorizar "liquidacionReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    liquidacion: LpgLiquidacionBaseType => "liquidacion",
    deducciones: Option<LpgArrDeduccionType> => "deducciones",
    retenciones: Option<LpgArrRetencionType> => "retenciones",
    percepciones: Option<LpgArrPercepcionType> => "percepciones",
} []);

record!(LpgLiquidacionBaseType "LpgLiquidacionBaseType" [] {
    pto_emision: i64 => "ptoEmision",
    nro_orden: i64 => "nroOrden",
    numero_contrato: Option<i64> => "numeroContrato",
    cuit_comprador: i64 => "cuitComprador",
    nro_act_comprador: i64 => "nroActComprador",
    nro_ing_bruto_comprador: i64 => "nroIngBrutoComprador",
    cod_tipo_operacion: String => "codTipoOperacion",
    es_liquidacion_propia: Option<String> => "esLiquidacionPropia",
    es_canje: Option<String> => "esCanje",
    cod_puerto: i64 => "codPuerto",
    des_puerto_localidad: Option<String> => "desPuertoLocalidad",
    cod_grano: i64 => "codGrano",
    peso_neto_sin_certificado: Option<i64> => "pesoNetoSinCertificado",
    cod_localidad_procedencia_sin_certificado: Option<i64> => "codLocalidadProcedenciaSinCertificado",
    cod_prov_procedencia_sin_certificado: Option<i16> => "codProvProcedenciaSinCertificado",
    cuit_vendedor: i64 => "cuitVendedor",
    nro_ing_bruto_vendedor: i64 => "nroIngBrutoVendedor",
    actua_corredor: Option<String> => "actuaCorredor",
    liquida_corredor: String => "liquidaCorredor",
    cuit_corredor: Option<i64> => "cuitCorredor",
    comision_corredor: Option<crate::FixedDecimal> => "comisionCorredor",
    nro_ing_bruto_corredor: Option<i64> => "nroIngBrutoCorredor",
    fecha_precio_operacion: String => "fechaPrecioOperacion",
    precio_ref_tn: crate::FixedDecimal => "precioRefTn",
    cod_grado_ref: Option<String> => "codGradoRef",
    cod_grado_ent: Option<String> => "codGradoEnt",
    val_grado_ent: Option<crate::FixedDecimal> => "valGradoEnt",
    factor_ent: Option<crate::FixedDecimal> => "factorEnt",
    precio_flete_tn: crate::FixedDecimal => "precioFleteTn",
    cont_proteico: Option<crate::FixedDecimal> => "contProteico",
    alic_iva_operacion: Option<crate::FixedDecimal> => "alicIvaOperacion",
    campania_p_pal: i64 => "campaniaPPal",
    cod_localidad_procedencia: i64 => "codLocalidadProcedencia",
    cod_prov_procedencia: i16 => "codProvProcedencia",
    datos_adicionales: Option<String> => "datosAdicionales",
    certificados: Option<LpgArrCertType> => "certificados",
    opcionales: Option<LpgArrOpcionalType> => "opcionales",
} []);

record!(LpgArrCertType "LpgArrCertType" [] {
    certificado: Vec<LpgCertType> => "certificado",
} [] validate_cardinality {
    occurs(certificado, 1..);
});

record!(LpgCertType "LpgCertType" [] {
    tipo_certificado_deposito: String => "tipoCertificadoDeposito",
    nro_certificado_deposito: i64 => "nroCertificadoDeposito",
    peso_neto: i64 => "pesoNeto",
    peso_neto_total_certificado: Option<i64> => "pesoNetoTotalCertificado",
    cod_localidad_procedencia: i64 => "codLocalidadProcedencia",
    cod_prov_procedencia: i16 => "codProvProcedencia",
    campania: i64 => "campania",
    fecha_cierre: String => "fechaCierre",
} []);

record!(LpgArrOpcionalType "LpgArrOpcionalType" [] {
    opcional: Vec<LpgCodigoDescripcionType> => "opcional",
} [] validate_cardinality {
    occurs(opcional, 1..);
});

record!(LpgCodigoDescripcionType "LpgCodigoDescripcionType" [] {
    codigo: String => "codigo",
    descripcion: String => "descripcion",
} []);

record!(LpgArrDeduccionType "LpgArrDeduccionType" [] {
    deduccion: Vec<LpgDeduccionType> => "deduccion",
} [] validate_cardinality {
    occurs(deduccion, 1..);
});

record!(LpgDeduccionType "LpgDeduccionType" [] {
    codigo_concepto: String => "codigoConcepto",
    detalle_aclaratorio: Option<String> => "detalleAclaratorio",
    dias_almacenaje: Option<i64> => "diasAlmacenaje",
    precio_pk_gdiario: Option<crate::FixedDecimal> => "precioPKGdiario",
    comision_gastos_adm: Option<crate::FixedDecimal> => "comisionGastosAdm",
    base_calculo: Option<crate::FixedDecimal> => "baseCalculo",
    alicuota_iva: crate::FixedDecimal => "alicuotaIva",
} []);

record!(LpgArrRetencionType "LpgArrRetencionType" [] {
    retencion: Vec<LpgRetencionType> => "retencion",
} [] validate_cardinality {
    occurs(retencion, 1..);
});

record!(LpgRetencionType "LpgRetencionType" [] {
    codigo_concepto: String => "codigoConcepto",
    detalle_aclaratorio: Option<String> => "detalleAclaratorio",
    base_calculo: Option<crate::FixedDecimal> => "baseCalculo",
    alicuota: crate::FixedDecimal => "alicuota",
    nro_certificado_retencion: Option<i64> => "nroCertificadoRetencion",
    fecha_certificado_retencion: Option<String> => "fechaCertificadoRetencion",
    importe_certificado_retencion: Option<crate::FixedDecimal> => "importeCertificadoRetencion",
} []);

record!(LpgArrPercepcionType "LpgArrPercepcionType" [] {
    percepcion: Vec<LpgPercepcionType> => "percepcion",
} [] validate_cardinality {
    occurs(percepcion, 1..);
});

record!(LpgPercepcionType "LpgPercepcionType" [] {
    descripcion: String => "descripcion",
    importe_final: crate::FixedDecimal => "importeFinal",
} []);

record!(LiquidacionAutorizarResponse "liquidacionResp" [] {
    liq_return: LpgLiqReturnType => "liqReturn",
} []);

record!(LpgLiqReturnType "LpgLiqReturnType" [] {
    autorizacion: Option<LpgLiquidacionRespType> => "autorizacion",
    errores: Option<LpgArrErrorType> => "errores",
    errores_formato: Option<LpgArrErrorType> => "erroresFormato",
    eventos: Option<LpgArrEventoType> => "eventos",
} []);

record!(LpgLiquidacionRespType "LpgLiquidacionRespType" [] {
    pto_emision: i64 => "ptoEmision",
    nro_orden: i64 => "nroOrden",
    cod_tipo_operacion: String => "codTipoOperacion",
    cod_tipo_ajuste: Option<String> => "codTipoAjuste",
    nro_op_comercial: Option<i64> => "nroOpComercial",
    fecha_liquidacion: Option<String> => "fechaLiquidacion",
    precio_operacion: Option<crate::FixedDecimal> => "precioOperacion",
    sub_total: Option<crate::FixedDecimal> => "subTotal",
    importe_iva: Option<crate::FixedDecimal> => "importeIva",
    operacion_con_iva: Option<crate::FixedDecimal> => "operacionConIva",
    total_peso_neto: Option<i64> => "totalPesoNeto",
    percepciones: Option<LpgArrPercepcionRespType> => "percepciones",
    total_percepcion: Option<crate::FixedDecimal> => "totalPercepcion",
    deducciones: Option<LpgArrDeduccionRespType> => "deducciones",
    total_deduccion: Option<crate::FixedDecimal> => "totalDeduccion",
    retenciones: Option<LpgArrRetencionRespType> => "retenciones",
    total_retencion: Option<crate::FixedDecimal> => "totalRetencion",
    total_retencion_afip: Option<crate::FixedDecimal> => "totalRetencionAfip",
    total_otras_retenciones: Option<crate::FixedDecimal> => "totalOtrasRetenciones",
    total_neto_a_pagar: Option<crate::FixedDecimal> => "totalNetoAPagar",
    total_iva_rg4310_18: Option<crate::FixedDecimal> => "totalIvaRg4310_18",
    total_pago_segun_condicion: Option<crate::FixedDecimal> => "totalPagoSegunCondicion",
    coe: Option<i64> => "coe",
    coe_ajustado: Option<i64> => "coeAjustado",
    numero_contrato: Option<i64> => "numeroContrato",
    estado: Option<String> => "estado",
} []);

record!(LpgArrPercepcionRespType "LpgArrPercepcionRespType" [] {
    percepcion: Vec<LpgPercepcionReturnType> => "percepcion",
} [] validate_cardinality {
    occurs(percepcion, 1..);
});

record!(LpgPercepcionReturnType "LpgPercepcionReturnType" [] {
    descripcion: Option<String> => "descripcion",
    base_calculo: Option<crate::Decimal> => "baseCalculo",
    alicuota: Option<crate::Decimal> => "alicuota",
    importe_final: Option<crate::FixedDecimal> => "importeFinal",
} []);

record!(LpgArrDeduccionRespType "LpgArrDeduccionRespType" [] {
    deduccion_return: Vec<LpgDeduccionReturnType> => "deduccionReturn",
} [] validate_cardinality {
    occurs(deduccion_return, 1..);
});

record!(LpgDeduccionReturnType "LpgDeduccionReturnType" [] {
    deduccion: LpgDeduccionType => "deduccion",
    importe_iva: crate::FixedDecimal => "importeIva",
    importe_deduccion: crate::FixedDecimal => "importeDeduccion",
} []);

record!(LpgArrRetencionRespType "LpgArrRetencionRespType" [] {
    retencion_return: Vec<LpgRetencionReturnType> => "retencionReturn",
} [] validate_cardinality {
    occurs(retencion_return, 1..);
});

record!(LpgRetencionReturnType "LpgRetencionReturnType" [] {
    retencion: LpgRetencionType => "retencion",
    importe_retencion: crate::FixedDecimal => "importeRetencion",
} []);

record!(LpgArrErrorType "LpgArrErrorType" [] {
    error: Vec<LpgCodigoDescripcionType> => "error",
} [] validate_cardinality {
    occurs(error, 1..);
});

record!(LpgArrEventoType "LpgArrEventoType" [] {
    evento: Vec<LpgCodigoDescripcionType> => "evento",
} [] validate_cardinality {
    occurs(evento, 1..);
});

record!(ProvinciasConsultar "provinciasReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(ProvinciasConsultarResponse "provinciasResp" [] {
    provincias_return: LpgProvinciasReturnType => "provinciasReturn",
} []);

record!(LpgProvinciasReturnType "LpgProvinciasReturnType" [] {
    provincias: Option<LpgArrCodigoDescripcionType> => "provincias",
    errores: Option<LpgArrErrorType> => "errores",
    errores_formato: Option<LpgArrErrorType> => "erroresFormato",
    eventos: Option<LpgArrEventoType> => "eventos",
} []);

record!(LpgArrCodigoDescripcionType "LpgArrCodigoDescripcionType" [] {
    codigo_descripcion: Vec<LpgCodigoDescripcionType> => "codigoDescripcion",
} [] validate_cardinality {
    occurs(codigo_descripcion, 1..);
});

record!(LocalidadXProvinciaConsultar "localidadReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    cod_provincia: String => "codProvincia",
} []);

record!(LocalidadXProvinciaConsultarResponse "localidadResp" [] {
    localidades_return: LpgLocalidadesReturnType => "localidadesReturn",
} []);

record!(LpgLocalidadesReturnType "LpgLocalidadesReturnType" [] {
    localidades: Option<LpgArrCodigoDescripcionType> => "localidades",
    errores: Option<LpgArrErrorType> => "errores",
    errores_formato: Option<LpgArrErrorType> => "erroresFormato",
    eventos: Option<LpgArrEventoType> => "eventos",
} []);

record!(TipoOperacionXActividadConsultar "tipoOperacionReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    nro_act_liquida: i64 => "nroActLiquida",
} []);

record!(TipoOperacionXActividadConsultarResponse "tipoOperacionResp" [] {
    tipo_operacion_return: LpgTipoOperacionReturnType => "tipoOperacionReturn",
} []);

record!(LpgTipoOperacionReturnType "LpgTipoOperacionReturnType" [] {
    tipos_operacion: Option<LpgArrCodigoDescripcionType> => "tiposOperacion",
    errores: Option<LpgArrErrorType> => "errores",
    errores_formato: Option<LpgArrErrorType> => "erroresFormato",
    eventos: Option<LpgArrEventoType> => "eventos",
} []);

record!(PuertoConsultar "puertoReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(PuertoConsultarResponse "puertoResp" [] {
    puerto_return: LpgPuertoReturnType => "puertoReturn",
} []);

record!(LpgPuertoReturnType "LpgPuertoReturnType" [] {
    puertos: Option<LpgArrCodigoDescripcionType> => "puertos",
    errores: Option<LpgArrErrorType> => "errores",
    errores_formato: Option<LpgArrErrorType> => "erroresFormato",
    eventos: Option<LpgArrEventoType> => "eventos",
} []);

record!(TipoActividadConsultar "tipoActividadReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(TipoActividadConsultarResponse "tipoActividadResp" [] {
    tipo_actividad_return: LpgTipoActividadReturnType => "tipoActividadReturn",
} []);

record!(LpgTipoActividadReturnType "LpgTipoActividadReturnType" [] {
    tipos_actividad: Option<LpgArrCodigoDescripcionType> => "tiposActividad",
    errores: Option<LpgArrErrorType> => "errores",
    errores_formato: Option<LpgArrErrorType> => "erroresFormato",
    eventos: Option<LpgArrEventoType> => "eventos",
} []);

record!(TipoActividadRepresentadoConsultar "tipoActividadRepresentadoReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(TipoActividadRepresentadoConsultarResponse "tipoActividadRepresentadoResp" [] {
    tipo_actividad_return: LpgTipoActividadReturnType => "tipoActividadReturn",
} []);

record!(TipoCertificadoDepositoConsultar "tipoCertificadoDepReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(TipoCertificadoDepositoConsultarResponse "tipoCertificadoDepResp" [] {
    tipo_cert_dep_return: LpgTipoCertDepReturnType => "tipoCertDepReturn",
} []);

record!(LpgTipoCertDepReturnType "LpgTipoCertDepReturnType" [] {
    tipos_cert_dep: Option<LpgArrCodigoDescripcionType> => "tiposCertDep",
    errores: Option<LpgArrErrorType> => "errores",
    errores_formato: Option<LpgArrErrorType> => "erroresFormato",
    eventos: Option<LpgArrEventoType> => "eventos",
} []);

record!(TipoRetencionConsultar "tipoRetencionReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(TipoRetencionConsultarResponse "tipoRetencionResp" [] {
    tipo_retencion_return: LpgTipoRetencionReturnType => "tipoRetencionReturn",
} []);

record!(LpgTipoRetencionReturnType "LpgTipoRetencionReturnType" [] {
    tipos_retencion: Option<LpgArrCodigoDescripcionType> => "tiposRetencion",
    errores: Option<LpgArrErrorType> => "errores",
    errores_formato: Option<LpgArrErrorType> => "erroresFormato",
    eventos: Option<LpgArrEventoType> => "eventos",
} []);

record!(TipoDeduccionConsultar "tipoDeduccionReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(TipoDeduccionConsultarResponse "tipoDeduccionResp" [] {
    tipo_deduccion_return: LpgTipoDeduccionReturnType => "tipoDeduccionReturn",
} []);

record!(LpgTipoDeduccionReturnType "LpgTipoDeduccionReturnType" [] {
    tipos_deduccion: Option<LpgArrCodigoDescripcionType> => "tiposDeduccion",
    errores: Option<LpgArrErrorType> => "errores",
    errores_formato: Option<LpgArrErrorType> => "erroresFormato",
    eventos: Option<LpgArrEventoType> => "eventos",
} []);

record!(TipoGranoConsultar "tipoGranoReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(TipoGranoConsultarResponse "tipoGranoResp" [] {
    tipo_grano_return: LpgTipoGranoReturnType => "tipoGranoReturn",
} []);

record!(LpgTipoGranoReturnType "LpgTipoGranoReturnType" [] {
    granos: Option<LpgArrCodigoDescripcionType> => "granos",
    errores: Option<LpgArrErrorType> => "errores",
    errores_formato: Option<LpgArrErrorType> => "erroresFormato",
    eventos: Option<LpgArrEventoType> => "eventos",
} []);

record!(CodigoGradoReferenciaConsultar "gradoReferenciaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(CodigoGradoReferenciaConsultarResponse "gradoReferenciaResp" [] {
    grado_ref_return: LpgGradoRefReturnType => "gradoRefReturn",
} []);

record!(LpgGradoRefReturnType "LpgGradoRefReturnType" [] {
    grados_ref: Option<LpgArrCodigoDescripcionType> => "gradosRef",
    errores: Option<LpgArrErrorType> => "errores",
    errores_formato: Option<LpgArrErrorType> => "erroresFormato",
    eventos: Option<LpgArrEventoType> => "eventos",
} []);

record!(CodigoGradoEntregadoXTipoGranoConsultar "gradoEntregadoReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    cod_grano: i64 => "codGrano",
} []);

record!(CodigoGradoEntregadoXTipoGranoConsultarResponse "gradoEntregadoResp" [] {
    grado_ent_return: LpgGradoEntReturnType => "gradoEntReturn",
} []);

record!(LpgGradoEntReturnType "LpgGradoEntReturnType" [] {
    grado_ent: Option<LpgArrGradoEntType> => "gradoEnt",
    errores: Option<LpgArrErrorType> => "errores",
    errores_formato: Option<LpgArrErrorType> => "erroresFormato",
    eventos: Option<LpgArrEventoType> => "eventos",
} []);

record!(LpgArrGradoEntType "LpgArrGradoEntType" [] {
    grado_ent: Vec<LpgGradoEntType> => "gradoEnt",
} [] validate_cardinality {
    occurs(grado_ent, 1..);
});

record!(LpgGradoEntType "LpgGradoEntType" [] {
    codigo_descripcion: LpgCodigoDescripcionType => "codigoDescripcion",
    valor: crate::FixedDecimal => "valor",
} []);

record!(CampaniasConsultar "campaniaReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {

} []);

record!(CampaniasConsultarResponse "campaniaResp" [] {
    campania_return: LpgCampaniaReturnType => "campaniaReturn",
} []);

record!(LpgCampaniaReturnType "LpgCampaniaReturnType" [] {
    campanias: Option<LpgArrCodigoDescripcionType> => "campanias",
    errores: Option<LpgArrErrorType> => "errores",
    errores_formato: Option<LpgArrErrorType> => "erroresFormato",
    eventos: Option<LpgArrEventoType> => "eventos",
} []);

record!(LiquidacionXCoeConsultar "liqConsXCoeReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    coe: i64 => "coe",
    pdf: Option<String> => "pdf",
} []);

record!(LiquidacionXCoeConsultarResponse "liqConsXCoeResp" [] {
    liq_cons_return: LpgLiqConsReturnType => "liqConsReturn",
} []);

record!(LpgLiqConsReturnType "LpgLiqConsReturnType" [] {
    liquidacion: Option<LpgLiquidacionBaseType> => "liquidacion",
    autorizacion: Option<LpgLiquidacionRespType> => "autorizacion",
    pdf: Option<String> => "pdf",
    errores: Option<LpgArrErrorType> => "errores",
    errores_formato: Option<LpgArrErrorType> => "erroresFormato",
    eventos: Option<LpgArrEventoType> => "eventos",
} []);

record!(LiquidacionXNroOrdenConsultar "liqConsXNroOrdenReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    pto_emision: i64 => "ptoEmision",
    nro_orden: i64 => "nroOrden",
} []);

record!(LiquidacionXNroOrdenConsultarResponse "liqConsXNroOrdenResp" [] {
    liq_cons_return: LpgLiqConsReturnType => "liqConsReturn",
} []);

record!(LiquidacionUltimoNroOrdenConsultar "liqUltNroOrdenReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    pto_emision: i64 => "ptoEmision",
} []);

record!(LiquidacionUltimoNroOrdenConsultarResponse "liqUltNroOrdenResp" [] {
    liq_ult_nro_orden_return: LpgLiqUltNroOrdenReturnType => "liqUltNroOrdenReturn",
} []);

record!(LpgLiqUltNroOrdenReturnType "LpgLiqUltNroOrdenReturnType" [] {
    nro_orden: Option<i64> => "nroOrden",
    errores: Option<LpgArrErrorType> => "errores",
    errores_formato: Option<LpgArrErrorType> => "erroresFormato",
    eventos: Option<LpgArrEventoType> => "eventos",
} []);

record!(LiquidacionAnular "anulacionReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    coe: i64 => "coe",
} []);

record!(LiquidacionAnularResponse "anulacionResp" [] {
    anulacion_return: LpgAnulacionReturnType => "anulacionReturn",
} []);

record!(LpgAnulacionReturnType "LpgAnulacionReturnType" [] {
    coe: Option<i64> => "coe",
    resultado: Option<String> => "resultado",
    pdf: Option<String> => "pdf",
    errores: Option<LpgArrErrorType> => "errores",
    errores_formato: Option<LpgArrErrorType> => "erroresFormato",
    eventos: Option<LpgArrEventoType> => "eventos",
} []);

record!(LiquidacionAjustarUnificado "ajustarUnificadoReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    ajuste_base: LpgAjusteUnifBaseType => "ajusteBase",
    ajuste_credito: Option<LpgAjusteCreditoType> => "ajusteCredito",
    ajuste_debito: Option<LpgAjusteDebitoType> => "ajusteDebito",
} []);

record!(LpgAjusteUnifBaseType "LpgAjusteUnifBaseType" [] {
    pto_emision: i64 => "ptoEmision",
    nro_orden: i64 => "nroOrden",
    coe_ajustado: i64 => "coeAjustado",
    certificados: Option<LpgArrCertType> => "certificados",
    cod_localidad: i64 => "codLocalidad",
    cod_prov: i16 => "codProv",
    fusion: Option<LpgFusionType> => "fusion",
} []);

record!(LpgFusionType "LpgFusionType" [] {
    nro_ing_brutos: i64 => "nroIngBrutos",
    nro_actividad: i64 => "nroActividad",
} []);

record!(LpgAjusteCreditoType "LpgAjusteCreditoType" [] {
    certificados: Option<LpgArrCertPesoAjusteType> => "certificados",
    diferencia_peso_neto: i64 => "diferenciaPesoNeto",
    diferencia_precio_operacion: crate::FixedDecimal => "diferenciaPrecioOperacion",
    cod_grado: Option<String> => "codGrado",
    val_grado: Option<crate::FixedDecimal> => "valGrado",
    factor: Option<crate::FixedDecimal> => "factor",
    diferencia_precio_flete_tn: crate::FixedDecimal => "diferenciaPrecioFleteTn",
    datos_adicionales: Option<String> => "datosAdicionales",
    opcionales: Option<LpgArrOpcionalType> => "opcionales",
    concepto_importe_iva0: Option<String> => "conceptoImporteIva0",
    importe_ajustar_iva0: Option<crate::FixedDecimal> => "importeAjustarIva0",
    concepto_importe_iva105: Option<String> => "conceptoImporteIva105",
    importe_ajustar_iva105: Option<crate::FixedDecimal> => "importeAjustarIva105",
    concepto_importe_iva21: Option<String> => "conceptoImporteIva21",
    importe_ajustar_iva21: Option<crate::FixedDecimal> => "importeAjustarIva21",
    deducciones: Option<LpgArrDeduccionType> => "deducciones",
    retenciones: Option<LpgArrRetencionType> => "retenciones",
} []);

record!(LpgArrCertPesoAjusteType "LpgArrCertPesoAjusteType" [] {
    certificado: Vec<LpgCertPesoAjusteType> => "certificado",
} [] validate_cardinality {
    occurs(certificado, 1..);
});

record!(LpgCertPesoAjusteType "LpgCertPesoAjusteType" [] {
    coe: i64 => "coe",
    peso_ajustado: i64 => "pesoAjustado",
} []);

record!(LpgAjusteDebitoType "LpgAjusteDebitoType" [] {
    certificados: Option<LpgArrCertPesoAjusteType> => "certificados",
    diferencia_peso_neto: i64 => "diferenciaPesoNeto",
    diferencia_precio_operacion: crate::FixedDecimal => "diferenciaPrecioOperacion",
    cod_grado: Option<String> => "codGrado",
    val_grado: Option<crate::FixedDecimal> => "valGrado",
    factor: Option<crate::FixedDecimal> => "factor",
    diferencia_precio_flete_tn: crate::FixedDecimal => "diferenciaPrecioFleteTn",
    datos_adicionales: Option<String> => "datosAdicionales",
    opcionales: Option<LpgArrOpcionalType> => "opcionales",
    concepto_importe_iva0: Option<String> => "conceptoImporteIva0",
    importe_ajustar_iva0: Option<crate::FixedDecimal> => "importeAjustarIva0",
    concepto_importe_iva105: Option<String> => "conceptoImporteIva105",
    importe_ajustar_iva105: Option<crate::FixedDecimal> => "importeAjustarIva105",
    concepto_importe_iva21: Option<String> => "conceptoImporteIva21",
    importe_ajustar_iva21: Option<crate::FixedDecimal> => "importeAjustarIva21",
    deducciones: Option<LpgArrDeduccionType> => "deducciones",
    retenciones: Option<LpgArrRetencionType> => "retenciones",
} []);

record!(LiquidacionAjustarUnificadoResponse "ajustarUnificadoResp" [] {
    ajuste_unif_return: LpgAjusteUnificadoReturnType => "ajusteUnifReturn",
} []);

record!(LpgAjusteUnificadoReturnType "LpgAjusteUnificadoReturnType" [] {
    ajuste_unificado: Option<LpgAjusteUnificadoRespType> => "ajusteUnificado",
    errores: Option<LpgArrErrorType> => "errores",
    errores_formato: Option<LpgArrErrorType> => "erroresFormato",
    eventos: Option<LpgArrEventoType> => "eventos",
} []);

record!(LpgAjusteUnificadoRespType "LpgAjusteUnificadoRespType" [] {
    pto_emision: i64 => "ptoEmision",
    nro_orden: i64 => "nroOrden",
    nro_contrato: Option<i64> => "nroContrato",
    coe_ajustado: Option<i64> => "coeAjustado",
    cod_tipo_operacion: String => "codTipoOperacion",
    ajuste_credito: LpgAjusteCreditoRespType => "ajusteCredito",
    ajuste_debito: LpgAjusteDebitoRespType => "ajusteDebito",
    totales_unificados: LpgTotalesUnifcadosType => "totalesUnificados",
    coe: Option<i64> => "coe",
    estado: Option<String> => "estado",
} []);

record!(LpgAjusteCreditoRespType "LpgAjusteCreditoRespType" [] {
    nro_op_comercial: Option<i64> => "nroOpComercial",
    fecha_liquidacion: Option<String> => "fechaLiquidacion",
    precio_operacion: Option<crate::FixedDecimal> => "precioOperacion",
    sub_total: Option<crate::FixedDecimal> => "subTotal",
    importe_iva: Option<crate::FixedDecimal> => "importeIva",
    operacion_con_iva: Option<crate::FixedDecimal> => "operacionConIva",
    total_peso_neto: Option<i64> => "totalPesoNeto",
    importes: Option<LpgArrImportesType> => "importes",
    deducciones: Option<LpgArrDeduccionRespType> => "deducciones",
    total_deduccion: Option<crate::FixedDecimal> => "totalDeduccion",
    retenciones: Option<LpgArrRetencionRespType> => "retenciones",
    total_retencion: Option<crate::FixedDecimal> => "totalRetencion",
    total_retencion_afip: Option<crate::FixedDecimal> => "totalRetencionAfip",
    total_otras_retenciones: Option<crate::FixedDecimal> => "totalOtrasRetenciones",
    total_neto_a_pagar: Option<crate::FixedDecimal> => "totalNetoAPagar",
    total_iva_rg4310_18: Option<crate::FixedDecimal> => "totalIvaRg4310_18",
    total_pago_segun_condicion: Option<crate::FixedDecimal> => "totalPagoSegunCondicion",
} []);

record!(LpgArrImportesType "LpgArrImportesType" [] {
    importe_return: Vec<LpgImportesNetoAjustadoType> => "importeReturn",
} [] validate_cardinality {
    occurs(importe_return, 1..);
});

record!(LpgImportesNetoAjustadoType "LpgImportesNetoAjustadoType" [] {
    importe: crate::FixedDecimal => "importe",
    concepto: String => "concepto",
    alicuota: crate::FixedDecimal => "alicuota",
    iva_calculado: crate::FixedDecimal => "ivaCalculado",
} []);

record!(LpgAjusteDebitoRespType "LpgAjusteDebitoRespType" [] {
    nro_op_comercial: Option<i64> => "nroOpComercial",
    fecha_liquidacion: Option<String> => "fechaLiquidacion",
    precio_operacion: Option<crate::FixedDecimal> => "precioOperacion",
    sub_total: Option<crate::FixedDecimal> => "subTotal",
    importe_iva: Option<crate::FixedDecimal> => "importeIva",
    operacion_con_iva: Option<crate::FixedDecimal> => "operacionConIva",
    total_peso_neto: Option<i64> => "totalPesoNeto",
    importes: Option<LpgArrImportesType> => "importes",
    deducciones: Option<LpgArrDeduccionRespType> => "deducciones",
    total_deduccion: Option<crate::FixedDecimal> => "totalDeduccion",
    retenciones: Option<LpgArrRetencionRespType> => "retenciones",
    total_retencion: Option<crate::FixedDecimal> => "totalRetencion",
    total_retencion_afip: Option<crate::FixedDecimal> => "totalRetencionAfip",
    total_otras_retenciones: Option<crate::FixedDecimal> => "totalOtrasRetenciones",
    total_neto_a_pagar: Option<crate::FixedDecimal> => "totalNetoAPagar",
    total_iva_rg4310_18: Option<crate::FixedDecimal> => "totalIvaRg4310_18",
    total_pago_segun_condicion: Option<crate::FixedDecimal> => "totalPagoSegunCondicion",
} []);

record!(LpgTotalesUnifcadosType "LpgTotalesUnifcadosType" [] {
    sub_total_deb_cred: crate::FixedDecimal => "subTotalDebCred",
    total_base_deducciones: crate::FixedDecimal => "totalBaseDeducciones",
    sub_total_general: crate::FixedDecimal => "subTotalGeneral",
    iva_deducciones: crate::FixedDecimal => "ivaDeducciones",
    iva105: crate::FixedDecimal => "iva105",
    iva21: crate::FixedDecimal => "iva21",
    retenciones_ganancias: crate::FixedDecimal => "retencionesGanancias",
    retenciones_iva: crate::FixedDecimal => "retencionesIVA",
    importe_otras_retenciones: crate::FixedDecimal => "importeOtrasRetenciones",
    importe_neto: crate::FixedDecimal => "importeNeto",
    iva_rg4310_18: crate::FixedDecimal => "ivaRG4310_18",
    pago_s_condicion: crate::FixedDecimal => "pagoSCondicion",
} []);

record!(LiquidacionAjustarContrato "ajustarContratoReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    ajuste_base: LpgAjusteContratoBaseType => "ajusteBase",
    ajuste_credito: Option<LpgAjustePorImporteType> => "ajusteCredito",
    ajuste_debito: Option<LpgAjustePorImporteType> => "ajusteDebito",
} []);

record!(LpgAjusteContratoBaseType "LpgAjusteContratoBaseType" [] {
    pto_emision: i64 => "ptoEmision",
    nro_orden: i64 => "nroOrden",
    nro_contrato: i64 => "nroContrato",
    certificados: Option<LpgArrCertType> => "certificados",
    actividad: i64 => "actividad",
    cod_grano: i64 => "codGrano",
    cuit_vendedor: i64 => "cuitVendedor",
    cuit_corredor: Option<i64> => "cuitCorredor",
    cuit_comprador: i64 => "cuitComprador",
    precio_ref_tn: crate::FixedDecimal => "precioRefTn",
    cod_grado_ent: String => "codGradoEnt",
    val_grado_ent: crate::FixedDecimal => "valGradoEnt",
    precio_flete_tn: crate::FixedDecimal => "precioFleteTn",
    cod_puerto: i64 => "codPuerto",
    des_puerto_localidad: Option<String> => "desPuertoLocalidad",
    cod_localidad: i64 => "codLocalidad",
    cod_prov: i16 => "codProv",
} []);

record!(LpgAjustePorImporteType "LpgAjustePorImporteType" [] {
    datos_adicionales: Option<String> => "datosAdicionales",
    opcionales: Option<LpgArrOpcionalType> => "opcionales",
    concepto_importe_iva0: Option<String> => "conceptoImporteIva0",
    importe_ajustar_iva0: Option<crate::FixedDecimal> => "importeAjustarIva0",
    concepto_importe_iva105: Option<String> => "conceptoImporteIva105",
    importe_ajustar_iva105: Option<crate::FixedDecimal> => "importeAjustarIva105",
    concepto_importe_iva21: Option<String> => "conceptoImporteIva21",
    importe_ajustar_iva21: Option<crate::FixedDecimal> => "importeAjustarIva21",
    deducciones: Option<LpgArrDeduccionType> => "deducciones",
    retenciones: Option<LpgArrRetencionType> => "retenciones",
} []);

record!(LiquidacionAjustarContratoResponse "ajustarContratoResp" [] {
    ajuste_contrato_return: LpgAjusteContratoReturnType => "ajusteContratoReturn",
} []);

record!(LpgAjusteContratoReturnType "LpgAjusteContratoReturnType" [] {
    ajuste_contrato: Option<LpgAjusteUnificadoRespType> => "ajusteContrato",
    errores: Option<LpgArrErrorType> => "errores",
    errores_formato: Option<LpgArrErrorType> => "erroresFormato",
    eventos: Option<LpgArrEventoType> => "eventos",
} []);

record!(AjusteXCoeConsultar "ajusteXCoeConsReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    coe: i64 => "coe",
    pdf: Option<String> => "pdf",
} []);

record!(AjusteXCoeConsultarResponse "ajusteXcoeConsResp" [] {
    ajuste_cons_return: LpgAjusteConsReturnType => "ajusteConsReturn",
} []);

record!(LpgAjusteConsReturnType "LpgAjusteConsReturnType" [] {
    ajuste_unificado: Option<LpgAjusteUnificadoRespType> => "ajusteUnificado",
    pdf: Option<String> => "pdf",
    errores: Option<LpgArrErrorType> => "errores",
    errores_formato: Option<LpgArrErrorType> => "erroresFormato",
    eventos: Option<LpgArrEventoType> => "eventos",
} []);

record!(AsociarLiquidacionAContrato "asociarLiqAContratoReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    coe: i64 => "coe",
    nro_contrato: i64 => "nroContrato",
    cuit_comprador: i64 => "cuitComprador",
    cuit_vendedor: i64 => "cuitVendedor",
    cuit_corredor: Option<i64> => "cuitCorredor",
    cod_grano: i64 => "codGrano",
} []);

record!(AsociarLiquidacionAContratoResponse "asociarLiqAContratoResp" [] {
    liquidacion: LpgLiqConsReturnType => "liquidacion",
} []);

record!(LiquidacionPorContratoConsultar "liquidacionPorContratoConsultarReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    nro_contrato: i64 => "nroContrato",
    cuit_comprador: i64 => "cuitComprador",
    cuit_vendedor: i64 => "cuitVendedor",
    cuit_corredor: Option<i64> => "cuitCorredor",
    cod_grano: i64 => "codGrano",
} []);

record!(LiquidacionPorContratoConsultarResponse "liquidacionPorContratoConsultarResp" [] {
    liq_por_contrato_cons: LpgLiqPorContratoConsReturnType => "liqPorContratoCons",
} []);

record!(LpgLiqPorContratoConsReturnType "LpgLiqPorContratoConsReturnType" [] {
    errores: Option<LpgArrErrorType> => "errores",
    errores_formato: Option<LpgArrErrorType> => "erroresFormato",
    eventos: Option<LpgArrEventoType> => "eventos",
    coe_relacionados: Option<LpgArrCoeType> => "coeRelacionados",
} []);

record!(LpgArrCoeType "LpgArrCoeType" [] {
    coe: Vec<i64> => "coe",
} [] validate_cardinality {
    occurs(coe, 1..);
});

record!(AjustePorContratoConsultar "ajustePorContratoConsultarReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    nro_contrato: i64 => "nroContrato",
} []);

record!(AjustePorContratoConsultarResponse "ajustePorContratoConsultarResp" [] {
    ajuste_contrato_return: LpgAjusteConsReturnType => "ajusteContratoReturn",
} []);

record!(AjusteXNroOrdenConsultar "ajusteXNroOrdenConsReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    pto_emision: i64 => "ptoEmision",
    nro_orden: i64 => "nroOrden",
} []);

record!(AjusteXNroOrdenConsultarResponse "ajusteXNroOrdenConsResp" [] {
    ajuste_x_nro_orden_cons_return: LpgAjusteConsReturnType => "ajusteXNroOrdenConsReturn",
} []);

record!(LsgAutorizar "lsgAutorizarReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    liq_secundaria_base: LsgLiqBaseType => "liqSecundariaBase",
    factura_papel: Option<LsgFacturaPapelBaseType> => "facturaPapel",
} []);

record!(LsgLiqBaseType "LsgLiqBaseType" [] {
    pto_emision: i64 => "ptoEmision",
    nro_orden: i64 => "nroOrden",
    numero_contrato: Option<i64> => "numeroContrato",
    cuit_comprador: i64 => "cuitComprador",
    nro_ing_bruto_comprador: i64 => "nroIngBrutoComprador",
    cod_puerto: i64 => "codPuerto",
    des_puerto_localidad: Option<String> => "desPuertoLocalidad",
    cod_grano: i64 => "codGrano",
    cantidad_tn: crate::FixedDecimal => "cantidadTn",
    cuit_vendedor: i64 => "cuitVendedor",
    nro_act_vendedor: i64 => "nroActVendedor",
    nro_ing_bruto_vendedor: i64 => "nroIngBrutoVendedor",
    actua_corredor: Option<String> => "actuaCorredor",
    liquida_corredor: String => "liquidaCorredor",
    cuit_corredor: Option<i64> => "cuitCorredor",
    nro_ing_bruto_corredor: Option<i64> => "nroIngBrutoCorredor",
    fecha_precio_operacion: String => "fechaPrecioOperacion",
    precio_ref_tn: crate::FixedDecimal => "precioRefTn",
    precio_operacion: crate::FixedDecimal => "precioOperacion",
    alic_iva_operacion: Option<crate::FixedDecimal> => "alicIvaOperacion",
    campania_p_pal: i64 => "campaniaPPal",
    cod_localidad: i64 => "codLocalidad",
    cod_provincia: i16 => "codProvincia",
    deduccion: Vec<LsgDeduccionType> => "deduccion",
    percepcion: Vec<LsgPercepcionType> => "percepcion",
    opcionales: Option<LpgArrOpcionalType> => "opcionales",
    datos_adicionales: Option<String> => "datosAdicionales",
} []);

record!(LsgDeduccionType "LsgDeduccionType" [] {
    detalle_aclaratoria: String => "detalleAclaratoria",
    base_calculo: crate::FixedDecimal => "baseCalculo",
    alicuota_iva: crate::FixedDecimal => "alicuotaIVA",
} []);

record!(LsgPercepcionType "LsgPercepcionType" [] {
    detalle_aclaratoria: String => "detalleAclaratoria",
    base_calculo: crate::FixedDecimal => "baseCalculo",
    alicuota: crate::FixedDecimal => "alicuota",
} []);

record!(LsgFacturaPapelBaseType "LsgFacturaPapelBaseType" [] {
    nro_cai: i64 => "nroCAI",
    nro_factura_papel: i64 => "nroFacturaPapel",
    fecha_factura: String => "fechaFactura",
    tipo_comprobante: String => "tipoComprobante",
} []);

record!(LsgAutorizarResponse "lsgAutorizarResp" [] {
    o_return: LsgReturnType => "oReturn",
} []);

record!(LsgReturnType "LsgReturnType" [] {
    autorizacion: Option<LsgAutorizacionRespType> => "autorizacion",
    errores: Option<LpgArrErrorType> => "errores",
    errores_formato: Option<LpgArrErrorType> => "erroresFormato",
    eventos: Option<LpgArrEventoType> => "eventos",
} []);

record!(LsgAutorizacionRespType "LsgAutorizacionRespType" [] {
    pto_emision: i64 => "ptoEmision",
    nro_orden: i64 => "nroOrden",
    fecha_liquidacion: Option<String> => "fechaLiquidacion",
    sub_total: Option<crate::FixedDecimal> => "subTotal",
    importe_iva: Option<crate::FixedDecimal> => "importeIva",
    operacion_con_iva: Option<crate::FixedDecimal> => "operacionConIva",
    coe: Option<i64> => "coe",
    total_deducciones: Option<crate::FixedDecimal> => "totalDeducciones",
    total_percepciones: Option<crate::FixedDecimal> => "totalPercepciones",
} []);

record!(LsgConsultarXCoe "lsgConsultarXCoeReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    coe: i64 => "coe",
    pdf: Option<String> => "pdf",
} []);

record!(LsgConsultarXCoeResponse "lsgConsultarXCoeResp" [] {
    o_return: LsgConsultaReturnType => "oReturn",
} []);

record!(LsgConsultaReturnType "LsgConsultaReturnType" [] {
    liquidaciones: Vec<LsgLiquidacionesType> => "liquidaciones",
    pdf: Option<String> => "pdf",
    errores: Option<LpgArrErrorType> => "errores",
    errores_formato: Option<LpgArrErrorType> => "erroresFormato",
    eventos: Option<LpgArrEventoType> => "eventos",
} []);

record!(LsgLiquidacionesType "LsgLiquidacionesType" [] {
    liquidacion: Option<LsgBaseType> => "liquidacion",
    autorizacion: Option<LsgResp2Type> => "autorizacion",
    ajuste: Option<LsgAjusteBaseRespType> => "ajuste",
} []);

record!(LsgBaseType "LsgBaseType" [] {
    pto_emision: i64 => "ptoEmision",
    nro_orden: i64 => "nroOrden",
    cuit_comprador: i64 => "cuitComprador",
    nro_ing_bruto_comprador: i64 => "nroIngBrutoComprador",
    cuit_vendedor: i64 => "cuitVendedor",
    nro_act_vendedor: i64 => "nroActVendedor",
    nro_ing_bruto_vendedor: i64 => "nroIngBrutoVendedor",
    actua_corredor: Option<String> => "actuaCorredor",
    liquida_corredor: String => "liquidaCorredor",
    cuit_corredor: Option<i64> => "cuitCorredor",
    nro_ing_bruto_corredor: Option<i64> => "nroIngBrutoCorredor",
    cod_grano: i64 => "codGrano",
    peso_neto_en_tn: crate::FixedDecimal => "pesoNetoEnTn",
    campania: i64 => "campania",
    fecha_precio_operacion: String => "fechaPrecioOperacion",
    cod_puerto: i64 => "codPuerto",
    descripcion_puerto_localidad: Option<String> => "descripcionPuertoLocalidad",
    otra_localidad: Option<String> => "otraLocalidad",
    precio_referencia_tn: crate::FixedDecimal => "precioReferenciaTn",
    precio_operacion_tn: crate::FixedDecimal => "precioOperacionTn",
    alicuota_iva_operacion: crate::FixedDecimal => "alicuotaIvaOperacion",
    deduccion: Vec<LsgDeduccionType> => "deduccion",
    percepcion: Vec<LsgPercepcionType> => "percepcion",
    total_deducciones: Option<crate::FixedDecimal> => "totalDeducciones",
    todal_percepciones: Option<crate::FixedDecimal> => "todalPercepciones",
    cod_provincia_operacion: i16 => "codProvinciaOperacion",
    cod_localidad_operacion: i64 => "codLocalidadOperacion",
    localidad_emision: String => "localidadEmision",
    nro_contrato: Option<i64> => "nroContrato",
    factura_papel: Option<LsgFacturaPapelBaseType> => "facturaPapel",
    estado: Option<String> => "estado",
    datos_adicionales: Option<String> => "datosAdicionales",
} []);

record!(LsgResp2Type "LsgResp2Type" [] {
    pto_emision: i64 => "ptoEmision",
    nro_orden: i64 => "nroOrden",
    fecha_liquidacion: Option<String> => "fechaLiquidacion",
    precio_operacion: Option<crate::FixedDecimal> => "precioOperacion",
    subtotal: Option<crate::FixedDecimal> => "subtotal",
    importe_iva: Option<crate::FixedDecimal> => "importeIva",
    operacion_con_iva: Option<crate::FixedDecimal> => "operacionConIva",
    coe: Option<i64> => "coe",
    coe_ajustado: Option<i64> => "coeAjustado",
    datos_adicionales: Option<String> => "datosAdicionales",
} []);

record!(LsgAjusteBaseRespType "LsgAjusteBaseRespType" [] {
    tipo_ajuste: Option<String> => "tipoAjuste",
    req: LsgAjusteBaseReqType => "req",
    coe_ajustado: Option<i64> => "coeAjustado",
    cod_localidad: Option<i64> => "codLocalidad",
    cod_provincia: Option<i16> => "codProvincia",
    totales_unificados: Option<LsgTotalesUnificadosType> => "totalesUnificados",
    estado: Option<String> => "estado",
} []);

record!(LsgAjusteBaseReqType "LsgAjusteBaseReqType" [] {
    concepto_iva0: Option<String> => "conceptoIva0",
    importe_ajustar0: Option<crate::FixedDecimal> => "importeAjustar0",
    concepto_iva10: Option<String> => "conceptoIva10",
    importe_ajustar10: Option<crate::FixedDecimal> => "importeAjustar10",
    concepto_iva21: Option<String> => "conceptoIva21",
    importe_ajustar21: Option<crate::FixedDecimal> => "importeAjustar21",
    percepcion: Vec<LsgPercepcionType> => "percepcion",
    datos_adicionales: Option<String> => "datosAdicionales",
} []);

record!(LsgTotalesUnificadosType "LsgTotalesUnificadosType" [] {
    subtotal_cred_deb: Option<crate::FixedDecimal> => "subtotalCredDeb",
    subtotal_general: Option<crate::FixedDecimal> => "subtotalGeneral",
    iva105: Option<crate::FixedDecimal> => "iva105",
    iva21: Option<crate::FixedDecimal> => "iva21",
    total_base_percepciones: Option<crate::FixedDecimal> => "totalBasePercepciones",
    importe_neto: Option<crate::FixedDecimal> => "importeNeto",
    pago_segun_condicion: Option<crate::FixedDecimal> => "pagoSegunCondicion",
} []);

record!(LsgConsultarXNroOrden "lsgConsultarXNroOrdenReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    pto_emision: i64 => "ptoEmision",
    nro_orden: i64 => "nroOrden",
} []);

record!(LsgConsultarXNroOrdenResponse "lsgConsultarXNroOrdenResp" [] {
    o_return: LsgConsultaReturnType => "oReturn",
} []);

record!(LsgConsultarUltimoNroOrden "lsgConsultarUltimoNroOrdenReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    pto_emision: i64 => "ptoEmision",
} []);

record!(LsgConsultarUltimoNroOrdenResponse "lsgConsultarUltimoNroOrdenResp" [] {
    liq_ult_nro_orden_return: LpgLiqUltNroOrdenReturnType => "liqUltNroOrdenReturn",
} []);

record!(LsgAnular "lsgAnularReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    coe: i64 => "coe",
    pdf: Option<String> => "pdf",
} []);

record!(LsgAnularResponse "lsgAnularResp" [] {
    anulacion_return: LpgAnulacionReturnType => "anulacionReturn",
} []);

record!(LsgAjustarXCoe "lsgAjustarXCoeReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    coe: i64 => "coe",
    pto_emision: i64 => "ptoEmision",
    nro_orden: i64 => "nroOrden",
    cod_localidad: i64 => "codLocalidad",
    cod_provincia: i16 => "codProvincia",
    ajuste_credito: Option<LsgAjusteBaseReqType> => "ajusteCredito",
    ajuste_debito: Option<LsgAjusteBaseReqType> => "ajusteDebito",
    fusion: Option<LsgFusionType> => "fusion",
} []);

record!(LsgFusionType "LsgFusionType" [] {
    nro_ing_brutos: i64 => "nroIngBrutos",
    nro_actividad: i64 => "nroActividad",
} []);

record!(LsgAjustarXCoeResponse "lsgAjustarXCoeResp" [] {
    o_return: LsgAjustarXCoeContratoReturnType => "oReturn",
} []);

record!(LsgAjustarXCoeContratoReturnType "LsgAjustarXCoeContratoReturnType" [] {
    errores: Option<LpgArrErrorType> => "errores",
    errores_formato: Option<LpgArrErrorType> => "erroresFormato",
    eventos: Option<LpgArrEventoType> => "eventos",
    pto_emision: Option<i64> => "ptoEmision",
    nro_orden: Option<i64> => "nroOrden",
    nro_contrato: Option<i64> => "nroContrato",
    coe_ajustado: Option<i64> => "coeAjustado",
    coe: Option<i64> => "coe",
    ajuste_credito: Option<LsgAjusteCredDebRespType> => "ajusteCredito",
    ajuste_debito: Option<LsgAjusteCredDebRespType> => "ajusteDebito",
    totales_unificados: Option<LsgTotalesUnificadosType> => "totalesUnificados",
    estado: Option<String> => "estado",
} []);

record!(LsgAjusteCredDebRespType "LsgAjusteCredDebRespType" [] {
    nro_op_comercial: Option<i64> => "nroOpComercial",
    fecha_liquidacion: Option<String> => "fechaLiquidacion",
    precio_operacion: Option<crate::FixedDecimal> => "precioOperacion",
    sub_total: Option<crate::FixedDecimal> => "subTotal",
    importe_iva: Option<crate::FixedDecimal> => "importeIVA",
    total_peso_neto: Option<i64> => "totalPesoNeto",
    importe: Vec<LpgImportesNetoAjustadoType> => "importe",
    percepcion: Vec<LsgPercepcionType> => "percepcion",
    total_percepcion: Option<crate::FixedDecimal> => "totalPercepcion",
    total_neto_a_pagar: Option<crate::FixedDecimal> => "totalNetoAPagar",
    total_pago_segun_condicion: Option<crate::FixedDecimal> => "totalPagoSegunCondicion",
} []);

record!(LsgAjustarXContrato "lsgAjustarXContratoReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    nro_contrato: i64 => "nroContrato",
    pto_emision: i64 => "ptoEmision",
    nro_orden: i64 => "nroOrden",
    cod_localidad: i64 => "codLocalidad",
    cod_provincia: i16 => "codProvincia",
    cuit_comprador: i64 => "cuitComprador",
    cuit_vendedor: i64 => "cuitVendedor",
    cuit_corredor: Option<i64> => "cuitCorredor",
    cod_grano: i64 => "codGrano",
    ajuste_credito: Option<LsgAjusteBaseReqType> => "ajusteCredito",
    ajuste_debito: Option<LsgAjusteBaseReqType> => "ajusteDebito",
} []);

record!(LsgAjustarXContratoResponse "lsgAjustarXContratoResp" [] {
    o_return: LsgAjustarXCoeContratoReturnType => "oReturn",
} []);

record!(LsgAsociarAContrato "lsgAsociarAContratoReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    coe: i64 => "coe",
    nro_contrato: i64 => "nroContrato",
    cuit_comprador: i64 => "cuitComprador",
    cuit_vendedor: i64 => "cuitVendedor",
    cuit_corredor: Option<i64> => "cuitCorredor",
    cod_grano: i64 => "codGrano",
} []);

record!(LsgAsociarAContratoResponse "lsgAsociarAContratoResp" [] {
    o_return: LsgConsultaReturnType => "oReturn",
} []);

record!(LsgConsultarXContrato "lsgConsultarXContratoReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    nro_contrato: i64 => "nroContrato",
    cuit_comprador: i64 => "cuitComprador",
    cuit_vendedor: i64 => "cuitVendedor",
    cuit_corredor: Option<i64> => "cuitCorredor",
    cod_grano: i64 => "codGrano",
} []);

record!(LsgConsultarXContratoResponse "lsgConsultarXContratoResp" [] {
    liq_por_contrato_cons: LpgLiqPorContratoConsReturnType => "liqPorContratoCons",
} []);

record!(CgAutorizar "cgAutorizarReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    cabecera: CgCabeceraAutorizarType => "cabecera",
    primaria: Option<CgAutorizarPrimariaType> => "primaria",
    retiro_transferencia: Option<CgAutorizarRetiroTransferenciaType> => "retiroTransferencia",
    preexistente: Option<CgAutorizarPreexistenteType> => "preexistente",
    preexistente_fusion: Option<CgAutorizarPreexistenteFusionType> => "preexistenteFusion",
} []);

record!(CgCabeceraAutorizarType "CgCabeceraAutorizarType" [] {
    tipo_certificado: String => "tipoCertificado",
    pto_emision: i64 => "ptoEmision",
    nro_orden: i64 => "nroOrden",
    nro_ing_bruto_depositario: i64 => "nroIngBrutoDepositario",
    titular_grano: String => "titularGrano",
    cuit_depositante: Option<i64> => "cuitDepositante",
    nro_ing_bruto_depositante: Option<i64> => "nroIngBrutoDepositante",
    cod_grano: i64 => "codGrano",
    campania: i64 => "campania",
    cuit_corredor: Option<i64> => "cuitCorredor",
    datos_adicionales: Option<String> => "datosAdicionales",
} []);

record!(CgAutorizarPrimariaType "CgAutorizarPrimariaType" [] {
    nro_act_depositario: i64 => "nroActDepositario",
    ctg: Vec<CgCtgType> => "ctg",
    carta_porte_ferroviaria: Vec<CgCartaPorteFerroviariaType> => "cartaPorteFerroviaria",
    descripcion_tipo_grano: String => "descripcionTipoGrano",
    monto_almacenaje: crate::FixedDecimal => "montoAlmacenaje",
    monto_acarreo: crate::FixedDecimal => "montoAcarreo",
    monto_gastos_generales: crate::FixedDecimal => "montoGastosGenerales",
    monto_zarandeo: crate::FixedDecimal => "montoZarandeo",
    porcentaje_secado_de: crate::FixedDecimal => "porcentajeSecadoDe",
    porcentaje_secado_a: crate::FixedDecimal => "porcentajeSecadoA",
    monto_secado: crate::FixedDecimal => "montoSecado",
    monto_por_cada_punto_exceso: crate::FixedDecimal => "montoPorCadaPuntoExceso",
    monto_otros: crate::FixedDecimal => "montoOtros",
    calidad: Option<CgCalidadType> => "calidad",
    peso_neto_merma_volatil: crate::FixedDecimal => "pesoNetoMermaVolatil",
    servicios_forma_de_pago: Option<String> => "serviciosFormaDePago",
    servicios_otros: Option<crate::FixedDecimal> => "serviciosOtros",
    servicios_conceptos_no_gravados: Option<crate::FixedDecimal> => "serviciosConceptosNoGravados",
    servicios_percepciones_iva: Option<crate::FixedDecimal> => "serviciosPercepcionesIVA",
    servicios_otras_percepciones: Option<crate::FixedDecimal> => "serviciosOtrasPercepciones",
} []);

record!(CgCtgType "CgCTGType" [] {
    nro_ctg: i64 => "nroCTG",
    nro_carta_de_porte: String => "nroCartaDePorte",
    peso_neto_confirmado_definitivo: crate::FixedDecimal => "pesoNetoConfirmadoDefinitivo",
    porcentaje_secado_humedad: crate::FixedDecimal => "porcentajeSecadoHumedad",
    importe_secado: crate::FixedDecimal => "importeSecado",
    peso_neto_merma_secado: crate::FixedDecimal => "pesoNetoMermaSecado",
    tarifa_secado: crate::FixedDecimal => "tarifaSecado",
    importe_zarandeo: crate::FixedDecimal => "importeZarandeo",
    peso_neto_merma_zarandeo: crate::FixedDecimal => "pesoNetoMermaZarandeo",
    tarifa_zarandeo: crate::FixedDecimal => "tarifaZarandeo",
} []);

record!(CgCartaPorteFerroviariaType "CgCartaPorteFerroviariaType" [] {
    nro_carta_porte: i64 => "nroCartaPorte",
    peso_neto_confirmado_definitivo: crate::FixedDecimal => "pesoNetoConfirmadoDefinitivo",
    porcentaje_secado_humedad: crate::FixedDecimal => "porcentajeSecadoHumedad",
    importe_secado: crate::FixedDecimal => "importeSecado",
    peso_neto_merma_secado: crate::FixedDecimal => "pesoNetoMermaSecado",
    tarifa_secado: crate::FixedDecimal => "tarifaSecado",
    importe_zarandeo: crate::FixedDecimal => "importeZarandeo",
    peso_neto_merma_zarandeo: crate::FixedDecimal => "pesoNetoMermaZarandeo",
    tarifa_zarandeo: crate::FixedDecimal => "tarifaZarandeo",
} []);

record!(CgCalidadType "CgCalidadType" [] {
    analisis_muestra: i64 => "analisisMuestra",
    nro_boletin: i64 => "nroBoletin",
    cod_grado: Option<String> => "codGrado",
    valor_grado: Option<crate::FixedDecimal> => "valorGrado",
    valor_cont_proteico: crate::FixedDecimal => "valorContProteico",
    valor_factor: Option<crate::FixedDecimal> => "valorFactor",
    detalle_muestra_analisis: Vec<CgDetalleMuestraAnalisisType> => "detalleMuestraAnalisis",
} []);

record!(CgDetalleMuestraAnalisisType "CgDetalleMuestraAnalisisType" [] {
    descripcion_rubro: String => "descripcionRubro",
    tipo_rubro: String => "tipoRubro",
    porcentaje: crate::FixedDecimal => "porcentaje",
    valor: crate::FixedDecimal => "valor",
} []);

record!(CgAutorizarRetiroTransferenciaType "CgAutorizarRetiroTransferenciaType" [] {
    certificado_deposito: CgCertificadoDepositoType => "certificadoDeposito",
    nro_act_depositario: i64 => "nroActDepositario",
    cuit_receptor: Option<i64> => "cuitReceptor",
    nro_carta_porte_a_utilizar: Option<String> => "nroCartaPorteAUtilizar",
    nro_ctg: Option<i64> => "nroCTG",
    descripcion_causa_judicial: Option<String> => "descripcionCausaJudicial",
} []);

record!(CgCertificadoDepositoType "CgCertificadoDepositoType" [] {
    coe_certificado_deposito: i64 => "coeCertificadoDeposito",
    peso_neto: i64 => "pesoNeto",
} []);

record!(CgAutorizarPreexistenteType "CgAutorizarPreexistenteType" [] {
    nro_planta: i32 => "nroPlanta",
    tipo_certificado_deposito_preexistente: i32 => "tipoCertificadoDepositoPreexistente",
    nro_certificado_deposito_preexistente: i64 => "nroCertificadoDepositoPreexistente",
    cac_certificado_deposito_preexistente: i64 => "cacCertificadoDepositoPreexistente",
    fecha_emision_certificado_deposito_preexistente: String => "fechaEmisionCertificadoDepositoPreexistente",
    peso_neto: crate::FixedDecimal => "pesoNeto",
} []);

record!(CgAutorizarPreexistenteFusionType "CgAutorizarPreexistenteFusionType" [] {
    nro_planta: i32 => "nroPlanta",
    nro_certificado_deposito_preexistente: i64 => "nroCertificadoDepositoPreexistente",
    fecha_emision_certificado_deposito_preexistente: String => "fechaEmisionCertificadoDepositoPreexistente",
    peso_neto: crate::FixedDecimal => "pesoNeto",
} []);

record!(CgAutorizarResponse "cgAutorizarResp" [] {
    o_return: CgAutorizarReturnType => "oReturn",
} []);

record!(CgAutorizarReturnType "CgAutorizarReturnType" [] {
    autorizacion: CgAutorizacionType => "autorizacion",
    errores: Option<LpgArrErrorType> => "errores",
    errores_formato: Option<LpgArrErrorType> => "erroresFormato",
    eventos: Option<LpgArrEventoType> => "eventos",
} []);

record!(CgAutorizacionType "CgAutorizacionType" [] {
    pto_emision: i64 => "ptoEmision",
    nro_orden: i64 => "nroOrden",
    coe: i64 => "coe",
    estado: String => "estado",
    fecha_certificacion: String => "fechaCertificacion",
    pesos_resumen: Option<CgPesosResumenType> => "pesosResumen",
    servicios_resumen: Option<CgServiciosResumenType> => "serviciosResumen",
    planta: Option<CgPlantaType> => "planta",
} []);

record!(CgPesosResumenType "CgPesosResumenType" [] {
    peso_bruto_certificado: crate::FixedDecimal => "pesoBrutoCertificado",
    peso_merma_volatil: crate::FixedDecimal => "pesoMermaVolatil",
    peso_merma_secado: crate::FixedDecimal => "pesoMermaSecado",
    peso_merma_zarandeo: crate::FixedDecimal => "pesoMermaZarandeo",
    peso_neto_certificado: crate::FixedDecimal => "pesoNetoCertificado",
} []);

record!(CgServiciosResumenType "CgServiciosResumenType" [] {
    servicio_secado: crate::FixedDecimal => "servicioSecado",
    servicio_zarandeo: crate::FixedDecimal => "servicioZarandeo",
    servicio_otros: crate::FixedDecimal => "servicioOtros",
    servicio_gastos_generales: crate::FixedDecimal => "servicioGastosGenerales",
    importe_iva: crate::FixedDecimal => "importeIVA",
    servicio_total: crate::FixedDecimal => "servicioTotal",
} []);

record!(CgPlantaType "CgPlantaType" [] {
    nro_planta: Option<i32> => "nroPlanta",
    cuit_titular_planta: Option<i64> => "cuitTitularPlanta",
    razon_social_titular_planta: Option<String> => "razonSocialTitularPlanta",
} []);

record!(CgBuscarCtg "cgBuscarCtgReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    tipo_certificado: String => "tipoCertificado",
    cuit_depositante: i64 => "cuitDepositante",
    nro_planta: Option<i32> => "nroPlanta",
    cod_grano: i64 => "codGrano",
    campania: i64 => "campania",
    nro_ctg: Option<i64> => "nroCtg",
    tipo_ctg: Option<String> => "tipoCtg",
    nro_carta_porte: Option<String> => "nroCartaPorte",
    fecha_confirmacion_ctg_des: Option<String> => "fechaConfirmacionCtgDes",
    fecha_confirmacion_ctg_has: Option<String> => "fechaConfirmacionCtgHas",
} []);

record!(CgBuscarCtgResponse "cgBuscarCtgResp" [] {
    o_return: CgBuscarCtgReturnType => "oReturn",
} []);

record!(CgBuscarCtgReturnType "CgBuscarCtgReturnType" [] {
    ctg: Vec<CgCartaDePorteType> => "ctg",
    errores: Option<LpgArrErrorType> => "errores",
    errores_formato: Option<LpgArrErrorType> => "erroresFormato",
    eventos: Option<LpgArrEventoType> => "eventos",
} [] validate_cardinality {
    occurs(ctg, 1..);
});

record!(CgCartaDePorteType "CgCartaDePorteType" [] {
    campania: i64 => "campania",
    nro_planta: i32 => "nroPlanta",
    nro_ctg: i64 => "nroCtg",
    tipo_ctg: String => "tipoCtg",
    nro_carta_porte: String => "nroCartaPorte",
    kilos_confirmados: i64 => "kilosConfirmados",
    fecha_confirmacion_ctg: String => "fechaConfirmacionCtg",
    cod_grano: i64 => "codGrano",
    cuit_remitente_comercial: Option<i64> => "cuitRemitenteComercial",
    cuit_liquida: i64 => "cuitLiquida",
    cuit_certifica: i64 => "cuitCertifica",
} []);

record!(CgBuscarCertConSaldoDisponible "cgBuscarCertConSaldoDisponibleReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    cuit_depositante: i64 => "cuitDepositante",
    cod_grano: i64 => "codGrano",
    campania: i64 => "campania",
    coe: Option<i64> => "coe",
    fecha_emision_des: Option<String> => "fechaEmisionDes",
    fecha_emision_has: Option<String> => "fechaEmisionHas",
} []);

record!(CgBuscarCertConSaldoDisponibleResponse "cgBuscarCertConSaldoDisponibleResp" [] {
    o_return: CgBuscarCertConSaldoDisponibleReturnType => "oReturn",
} []);

record!(CgBuscarCertConSaldoDisponibleReturnType "CgBuscarCertConSaldoDisponibleReturnType" [] {
    certificado: Vec<CgCertificadoType> => "certificado",
    errores: Option<LpgArrErrorType> => "errores",
    errores_formato: Option<LpgArrErrorType> => "erroresFormato",
    eventos: Option<LpgArrEventoType> => "eventos",
} [] validate_cardinality {
    occurs(certificado, 1..);
});

record!(CgCertificadoType "CgCertificadoType" [] {
    coe: i64 => "coe",
    tipo_certificado: String => "tipoCertificado",
    campania: i64 => "campania",
    cuit_depositante: i64 => "cuitDepositante",
    cuit_depositario: i64 => "cuitDepositario",
    nro_planta: i32 => "nroPlanta",
    kilos_disponibles: i64 => "kilosDisponibles",
    cod_grano: i64 => "codGrano",
} []);

record!(CgConsultarUltimoNroOrden "cgConsultarUltimoNroOrdenReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    pto_emision: i64 => "ptoEmision",
} []);

record!(CgConsultarUltimoNroOrdenResponse "cgConsultarUltimoNroOrdenResp" [] {
    liq_ult_nro_orden_return: LpgLiqUltNroOrdenReturnType => "liqUltNroOrdenReturn",
} []);

record!(CgSolicitarAnulacion "cgSolicitarAnulacionReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    coe: i64 => "coe",
    pdf: Option<String> => "pdf",
} []);

record!(CgSolicitarAnulacionResponse "cgSolicitarAnulacionResp" [] {
    o_return: CgSolicitarAnulacionReturnType => "oReturn",
} []);

record!(CgSolicitarAnulacionReturnType "CgSolicitarAnulacionReturnType" [] {
    errores: Option<LpgArrErrorType> => "errores",
    errores_formato: Option<LpgArrErrorType> => "erroresFormato",
    eventos: Option<LpgArrEventoType> => "eventos",
    estado_certificado: Option<String> => "estadoCertificado",
    pdf: Option<String> => "pdf",
} []);

record!(CgConfirmarAnulacion "cgConfirmarAnulacionReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    coe: i64 => "coe",
    pdf: Option<String> => "pdf",
} []);

record!(CgConfirmarAnulacionResponse "cgConfirmarAnulacionResp" [] {
    o_return: CgSolicitarAnulacionReturnType => "oReturn",
} []);

record!(CgConsultarXCoe "cgConsultarXCoeReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    coe: i64 => "coe",
    pdf: Option<String> => "pdf",
} []);

record!(CgConsultarXCoeResponse "cgConsultarXCoeResp" [] {
    o_return: CgConsultarReturnType => "oReturn",
} []);

record!(CgConsultarReturnType "CgConsultarReturnType" [] {
    autorizacion: CgAutorizacionType => "autorizacion",
    cabecera: CgCabeceraAutorizarType => "cabecera",
    primaria: Option<CgAutorizarPrimariaType> => "primaria",
    retiro_transferencia: Option<CgAutorizarRetiroTransferenciaType> => "retiroTransferencia",
    preexistente: Option<CgAutorizarPreexistenteType> => "preexistente",
    nro_planta: Option<i32> => "nroPlanta",
    cuit_depositario: Option<i64> => "cuitDepositario",
    alicuota_iva: Option<crate::FixedDecimal> => "alicuotaIVA",
    cuit_remitente_comercial: Option<i64> => "cuitRemitenteComercial",
    cod_localidad: Option<i64> => "codLocalidad",
    cod_provincia: Option<i16> => "codProvincia",
    kilos_disponible: Option<crate::FixedDecimal> => "kilosDisponible",
    pdf: Option<String> => "pdf",
    errores: Option<LpgArrErrorType> => "errores",
    errores_formato: Option<LpgArrErrorType> => "erroresFormato",
    eventos: Option<LpgArrEventoType> => "eventos",
} []);

record!(CgConsultarXNroOrden "CgConsultarXNroOrdenReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    pto_emision: i64 => "ptoEmision",
    nro_orden: i64 => "nroOrden",
} []);

record!(CgConsultarXNroOrdenResponse "CgConsultarXNroOrdenResp" [] {
    o_return: CgConsultarReturnType => "oReturn",
} []);

record!(CgInformarCalidad "CgInformarCalidadReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    coe: i64 => "coe",
    calidad: CgCalidadType => "calidad",
} []);

record!(CgInformarCalidadResponse "CgInformarCalidadResp" [] {
    o_return: CgConsultarReturnType => "oReturn",
} []);

record!(LpgAutorizarAnticipo "LpgAutorizarAnticipoReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    anticipo: LpgAutorizarAnticipoType => "anticipo",
} []);

record!(LpgAutorizarAnticipoType "LpgAutorizarAnticipoType" [] {
    liquidacion: LpgLiquidacionAnticipoBaseType => "liquidacion",
    retenciones: Option<LpgArrRetencionType> => "retenciones",
    deducciones: Option<LpgArrDeduccionType> => "deducciones",
} []);

record!(LpgLiquidacionAnticipoBaseType "LpgLiquidacionAnticipoBaseType" [] {
    pto_emision: i64 => "ptoEmision",
    nro_orden: i64 => "nroOrden",
    cuit_comprador: i64 => "cuitComprador",
    nro_act_comprador: i64 => "nroActComprador",
    nro_ing_bruto_comprador: i64 => "nroIngBrutoComprador",
    cod_tipo_operacion: String => "codTipoOperacion",
    nro_contrato: Option<i64> => "nroContrato",
    cod_puerto: i64 => "codPuerto",
    desc_puerto_localidad: Option<String> => "descPuertoLocalidad",
    cod_grano: i64 => "codGrano",
    peso_neto_sin_certificado: i64 => "pesoNetoSinCertificado",
    cuit_vendedor: i64 => "cuitVendedor",
    nro_ing_bruto_vendedor: i64 => "nroIngBrutoVendedor",
    actua_corredor: Option<String> => "actuaCorredor",
    liquida_corredor: String => "liquidaCorredor",
    cuit_corredor: Option<i64> => "cuitCorredor",
    comision_corredor: Option<crate::FixedDecimal> => "comisionCorredor",
    nro_ing_bruto_corredor: Option<i64> => "nroIngBrutoCorredor",
    fecha_precio_operacion: String => "fechaPrecioOperacion",
    precio_ref_tn: crate::FixedDecimal => "precioRefTn",
    alic_iva_operacion: Option<crate::FixedDecimal> => "alicIvaOperacion",
    campania_ppal: i64 => "campaniaPpal",
    cod_loc_procedencia: i64 => "codLocProcedencia",
    cod_prov_procedencia: i16 => "codProvProcedencia",
    datos_adicionales: Option<String> => "datosAdicionales",
    opcionales: Option<LpgArrOpcionalType> => "opcionales",
} []);

record!(LpgAutorizarAnticipoResponse "LpgAutorizarAnticipoResp" [] {
    liq_return: LpgLiqReturnType => "liqReturn",
} []);

record!(LpgCancelarAnticipo "LpgCancelarAnticipoReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    coe: i64 => "coe",
    pto_emision: i64 => "ptoEmision",
    nro_orden: i64 => "nroOrden",
    pdf: String => "pdf",
} []);

record!(LpgCancelarAnticipoResponse "LpgCancelarAnticipoResp" [] {
    liq_cons_return: LpgLiqConsReturnType => "liqConsReturn",
} []);

record!(LpgAnularContraDocumento "LpgAnularContraDocumentoReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    anulacion_base: LpgAnulacionBaseType => "anulacionBase",
} []);

record!(LpgAnulacionBaseType "LpgAnulacionBaseType" [] {
    punto_emision: i64 => "puntoEmision",
    nro_orden: i64 => "nroOrden",
    coe_anular: i64 => "coeAnular",
} []);

record!(LpgAnularContraDocumentoResponse "LpgAnularContraDocumentoResp" [] {
    liq_cons_return: LpgLiqConsReturnType => "liqConsReturn",
} []);

record!(LsgAnularContraDocumento "LsgAnularContraDocumentoReq" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuit" => "nestedcuit", "auth" => "close"] {
    anulacion_base: LpgAnulacionBaseType => "anulacionBase",
} []);

record!(LsgAnularContraDocumentoResponse "LsgAnularContraDocumentoResp" [] {
    liq_cons_return: LpgLiqConsReturnType => "liqConsReturn",
} []);

operation!(Dummy => DummyResponse, "dummy", "", "dummyResp", "http://serviciosjava.afip.gob.ar/wslpg/dummy", false, false);
operation!(LiquidacionAutorizar => LiquidacionAutorizarResponse, "liquidacionAutorizar", "m:liquidacionReq", "liquidacionResp", "http://serviciosjava.afip.gob.ar/wslpg/liquidacionAutorizar", true, true);
operation!(ProvinciasConsultar => ProvinciasConsultarResponse, "provinciasConsultar", "m:provinciasReq", "provinciasResp", "http://serviciosjava.afip.gob.ar/wslpg/provinciasConsultar", true, false);
operation!(LocalidadXProvinciaConsultar => LocalidadXProvinciaConsultarResponse, "localidadXProvinciaConsultar", "m:localidadReq", "localidadResp", "http://serviciosjava.afip.gob.ar/wslpg/localidadXProvinciaConsultar", true, false);
operation!(TipoOperacionXActividadConsultar => TipoOperacionXActividadConsultarResponse, "tipoOperacionXActividadConsultar", "m:tipoOperacionReq", "tipoOperacionResp", "http://serviciosjava.afip.gob.ar/wslpg/tipoOperacionXActividadConsultar", true, false);
operation!(PuertoConsultar => PuertoConsultarResponse, "puertoConsultar", "m:puertoReq", "puertoResp", "http://serviciosjava.afip.gob.ar/wslpg/puertoConsultar", true, false);
operation!(TipoActividadConsultar => TipoActividadConsultarResponse, "tipoActividadConsultar", "m:tipoActividadReq", "tipoActividadResp", "http://serviciosjava.afip.gob.ar/wslpg/tipoActividadConsultar", true, false);
operation!(TipoActividadRepresentadoConsultar => TipoActividadRepresentadoConsultarResponse, "tipoActividadRepresentadoConsultar", "m:tipoActividadRepresentadoReq", "tipoActividadRepresentadoResp", "http://serviciosjava.afip.gob.ar/wslpg/tipoActividadRepresentadoConsultar", true, false);
operation!(TipoCertificadoDepositoConsultar => TipoCertificadoDepositoConsultarResponse, "tipoCertificadoDepositoConsultar", "m:tipoCertificadoDepReq", "tipoCertificadoDepResp", "http://serviciosjava.afip.gob.ar/wslpg/tipoCertificadoDepositoConsultar", true, false);
operation!(TipoRetencionConsultar => TipoRetencionConsultarResponse, "tipoRetencionConsultar", "m:tipoRetencionReq", "tipoRetencionResp", "http://serviciosjava.afip.gob.ar/wslpg/tipoRetencionConsultar", true, false);
operation!(TipoDeduccionConsultar => TipoDeduccionConsultarResponse, "tipoDeduccionConsultar", "m:tipoDeduccionReq", "tipoDeduccionResp", "http://serviciosjava.afip.gob.ar/wslpg/tipoDeduccionConsultar", true, false);
operation!(TipoGranoConsultar => TipoGranoConsultarResponse, "tipoGranoConsultar", "m:tipoGranoReq", "tipoGranoResp", "http://serviciosjava.afip.gob.ar/wslpg/tipoGranoConsultar", true, false);
operation!(CodigoGradoReferenciaConsultar => CodigoGradoReferenciaConsultarResponse, "codigoGradoReferenciaConsultar", "m:gradoReferenciaReq", "gradoReferenciaResp", "http://serviciosjava.afip.gob.ar/wslpg/codigoGradoReferenciaConsultar", true, false);
operation!(CodigoGradoEntregadoXTipoGranoConsultar => CodigoGradoEntregadoXTipoGranoConsultarResponse, "codigoGradoEntregadoXTipoGranoConsultar", "m:gradoEntregadoReq", "gradoEntregadoResp", "http://serviciosjava.afip.gob.ar/wslpg/codigoGradoEntregadoXTipoGranoConsultar", true, false);
operation!(CampaniasConsultar => CampaniasConsultarResponse, "campaniasConsultar", "m:campaniaReq", "campaniaResp", "http://serviciosjava.afip.gob.ar/wslpg/campaniasConsultar", true, false);
operation!(LiquidacionXCoeConsultar => LiquidacionXCoeConsultarResponse, "liquidacionXCoeConsultar", "m:liqConsXCoeReq", "liqConsXCoeResp", "http://serviciosjava.afip.gob.ar/wslpg/liquidacionXCoeConsultar", true, false);
operation!(LiquidacionXNroOrdenConsultar => LiquidacionXNroOrdenConsultarResponse, "liquidacionXNroOrdenConsultar", "m:liqConsXNroOrdenReq", "liqConsXNroOrdenResp", "http://serviciosjava.afip.gob.ar/wslpg/liquidacionXNroOrdenConsultar", true, false);
operation!(LiquidacionUltimoNroOrdenConsultar => LiquidacionUltimoNroOrdenConsultarResponse, "liquidacionUltimoNroOrdenConsultar", "m:liqUltNroOrdenReq", "liqUltNroOrdenResp", "http://serviciosjava.afip.gob.ar/wslpg/liquidacionUltimoNroOrdenConsultar", true, false);
operation!(LiquidacionAnular => LiquidacionAnularResponse, "liquidacionAnular", "m:anulacionReq", "anulacionResp", "http://serviciosjava.afip.gob.ar/wslpg/liquidacionAnular", true, true);
operation!(LiquidacionAjustarUnificado => LiquidacionAjustarUnificadoResponse, "liquidacionAjustarUnificado", "m:ajustarUnificadoReq", "ajustarUnificadoResp", "http://serviciosjava.afip.gob.ar/wslpg/liquidacionAjustarUnificado", true, true);
operation!(LiquidacionAjustarContrato => LiquidacionAjustarContratoResponse, "liquidacionAjustarContrato", "m:ajustarContratoReq", "ajustarContratoResp", "http://serviciosjava.afip.gob.ar/wslpg/liquidacionAjustarContrato", true, true);
operation!(AjusteXCoeConsultar => AjusteXCoeConsultarResponse, "ajusteXCoeConsultar", "m:ajusteXCoeConsReq", "ajusteXcoeConsResp", "http://serviciosjava.afip.gob.ar/wslpg/ajusteXCoeConsultar", true, false);
operation!(AsociarLiquidacionAContrato => AsociarLiquidacionAContratoResponse, "asociarLiquidacionAContrato", "m:asociarLiqAContratoReq", "asociarLiqAContratoResp", "http://serviciosjava.afip.gob.ar/wslpg/asociarLiquidacionAContrato", true, true);
operation!(LiquidacionPorContratoConsultar => LiquidacionPorContratoConsultarResponse, "liquidacionPorContratoConsultar", "m:liquidacionPorContratoConsultarReq", "liquidacionPorContratoConsultarResp", "http://serviciosjava.afip.gob.ar/wslpg/liquidacionPorContratoConsultar", true, false);
operation!(AjustePorContratoConsultar => AjustePorContratoConsultarResponse, "ajustePorContratoConsultar", "m:ajustePorContratoConsultarReq", "ajustePorContratoConsultarResp", "http://serviciosjava.afip.gob.ar/wslpg/ajustePorContratoConsultar", true, false);
operation!(AjusteXNroOrdenConsultar => AjusteXNroOrdenConsultarResponse, "ajusteXNroOrdenConsultar", "m:ajusteXNroOrdenConsReq", "ajusteXNroOrdenConsResp", "http://serviciosjava.afip.gob.ar/wslpg/ajusteXNroOrdenConsultar", true, false);
operation!(LsgAutorizar => LsgAutorizarResponse, "lsgAutorizar", "m:lsgAutorizarReq", "lsgAutorizarResp", "http://serviciosjava.afip.gob.ar/wslpg/lsgAutorizar", true, true);
operation!(LsgConsultarXCoe => LsgConsultarXCoeResponse, "lsgConsultarXCoe", "m:lsgConsultarXCoeReq", "lsgConsultarXCoeResp", "http://serviciosjava.afip.gob.ar/wslpg/lsgConsultarXCoe", true, false);
operation!(LsgConsultarXNroOrden => LsgConsultarXNroOrdenResponse, "lsgConsultarXNroOrden", "m:lsgConsultarXNroOrdenReq", "lsgConsultarXNroOrdenResp", "http://serviciosjava.afip.gob.ar/wslpg/lsgConsultarXNroOrden", true, false);
operation!(LsgConsultarUltimoNroOrden => LsgConsultarUltimoNroOrdenResponse, "lsgConsultarUltimoNroOrden", "m:lsgConsultarUltimoNroOrdenReq", "lsgConsultarUltimoNroOrdenResp", "http://serviciosjava.afip.gob.ar/wslpg/lsgConsultarUltimoNroOrden", true, false);
operation!(LsgAnular => LsgAnularResponse, "lsgAnular", "m:lsgAnularReq", "lsgAnularResp", "http://serviciosjava.afip.gob.ar/wslpg/lsgAnular", true, true);
operation!(LsgAjustarXCoe => LsgAjustarXCoeResponse, "lsgAjustarXCoe", "m:lsgAjustarXCoeReq", "lsgAjustarXCoeResp", "http://serviciosjava.afip.gob.ar/wslpg/lsgAjustarXCoe", true, true);
operation!(LsgAjustarXContrato => LsgAjustarXContratoResponse, "lsgAjustarXContrato", "m:lsgAjustarXContratoReq", "lsgAjustarXContratoResp", "http://serviciosjava.afip.gob.ar/wslpg/lsgAjustarXContrato", true, true);
operation!(LsgAsociarAContrato => LsgAsociarAContratoResponse, "lsgAsociarAContrato", "m:lsgAsociarAContratoReq", "lsgAsociarAContratoResp", "http://serviciosjava.afip.gob.ar/wslpg/lsgAsociarAContrato", true, true);
operation!(LsgConsultarXContrato => LsgConsultarXContratoResponse, "lsgConsultarXContrato", "m:lsgConsultarXContratoReq", "lsgConsultarXContratoResp", "http://serviciosjava.afip.gob.ar/wslpg/lsgConsultarXContrato", true, false);
operation!(CgAutorizar => CgAutorizarResponse, "cgAutorizar", "m:cgAutorizarReq", "cgAutorizarResp", "http://serviciosjava.afip.gob.ar/wslpg/cgAutorizar", true, true);
operation!(CgBuscarCtg => CgBuscarCtgResponse, "cgBuscarCtg", "m:cgBuscarCtgReq", "cgBuscarCtgResp", "http://serviciosjava.afip.gob.ar/wslpg/cgBuscarCtg", true, false);
operation!(CgBuscarCertConSaldoDisponible => CgBuscarCertConSaldoDisponibleResponse, "cgBuscarCertConSaldoDisponible", "m:cgBuscarCertConSaldoDisponibleReq", "cgBuscarCertConSaldoDisponibleResp", "http://serviciosjava.afip.gob.ar/wslpg/cgBuscarCertConSaldoDisponible", true, false);
operation!(CgConsultarUltimoNroOrden => CgConsultarUltimoNroOrdenResponse, "cgConsultarUltimoNroOrden", "m:cgConsultarUltimoNroOrdenReq", "cgConsultarUltimoNroOrdenResp", "http://serviciosjava.afip.gob.ar/wslpg/cgConsultarUltimoNroOrden", true, false);
operation!(CgSolicitarAnulacion => CgSolicitarAnulacionResponse, "cgSolicitarAnulacion", "m:cgSolicitarAnulacionReq", "cgSolicitarAnulacionResp", "http://serviciosjava.afip.gob.ar/wslpg/cgSolicitarAnulacion", true, true);
operation!(CgConfirmarAnulacion => CgConfirmarAnulacionResponse, "cgConfirmarAnulacion", "m:cgConfirmarAnulacionReq", "cgConfirmarAnulacionResp", "http://serviciosjava.afip.gob.ar/wslpg/cgConfirmarAnulacion", true, true);
operation!(CgConsultarXCoe => CgConsultarXCoeResponse, "cgConsultarXCoe", "m:cgConsultarXCoeReq", "cgConsultarXCoeResp", "http://serviciosjava.afip.gob.ar/wslpg/cgConsultarXCoe", true, false);
operation!(CgConsultarXNroOrden => CgConsultarXNroOrdenResponse, "cgConsultarXNroOrden", "m:CgConsultarXNroOrdenReq", "CgConsultarXNroOrdenResp", "http://serviciosjava.afip.gob.ar/wslpg/cgConsultarXNroOrden", true, false);
operation!(CgInformarCalidad => CgInformarCalidadResponse, "cgInformarCalidad", "m:CgInformarCalidadReq", "CgInformarCalidadResp", "http://serviciosjava.afip.gob.ar/wslpg/cgInformarCalidad", true, true);
operation!(LpgAutorizarAnticipo => LpgAutorizarAnticipoResponse, "lpgAutorizarAnticipo", "m:LpgAutorizarAnticipoReq", "LpgAutorizarAnticipoResp", "http://serviciosjava.afip.gob.ar/wslpg/lpgAutorizarAnticipo", true, true);
operation!(LpgCancelarAnticipo => LpgCancelarAnticipoResponse, "lpgCancelarAnticipo", "m:LpgCancelarAnticipoReq", "LpgCancelarAnticipoResp", "http://serviciosjava.afip.gob.ar/wslpg/lpgCancelarAnticipo", true, true);
operation!(LpgAnularContraDocumento => LpgAnularContraDocumentoResponse, "lpgAnularContraDocumento", "m:LpgAnularContraDocumentoReq", "LpgAnularContraDocumentoResp", "http://serviciosjava.afip.gob.ar/wslpg/lpgAnularContraDocumento", true, true);
operation!(LsgAnularContraDocumento => LsgAnularContraDocumentoResponse, "lsgAnularContraDocumento", "m:LsgAnularContraDocumentoReq", "LsgAnularContraDocumentoResp", "http://serviciosjava.afip.gob.ar/wslpg/lsgAnularContraDocumento", true, true);
