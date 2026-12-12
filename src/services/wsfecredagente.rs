//! Typed wsfecredagente requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wsfecredagente",
    namespace: "http://ar.gob.afip.wsfecredagente/FECredAgenteService/",
    sandbox: "https://fwshomo.afip.gov.ar/wsfecredagente/FECredAgenteService",
    production: "https://serviciosjava.afip.gob.ar/wsfecredagente/FECredAgenteService",
    ticket: "wsfecredagente",
    extra_namespaces: "",
    soap12: false,
};

record!(Dummy "dummy" [] {

} []);

record!(DummyResponse "dummyResponse" [] {
    resultado: DummyReturnType => "resultado",
} []);

record!(DummyReturnType "DummyReturnType" [] {
    appserver: String => "appserver",
    authserver: String => "authserver",
    dbserver: String => "dbserver",
} []);

record!(ConsultarFacturasInformadas "consultarFacturasInformadasRequest" ["autenticacion" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "autenticacion" => "close"] {
    estado_informe: Option<String> => "estadoInforme",
    nro_pagina: i16 => "nroPagina",
    cuit_emisor: Option<i64> => "cuitEmisor",
    filtro_fechas: FiltroFechasFacturasType => "filtroFechas",
} []);

record!(FiltroFechasFacturasType "FiltroFechasFacturasType" [] {
    tipo: String => "tipo",
    desde: String => "desde",
    hasta: String => "hasta",
} []);

record!(ConsultarFacturasInformadasResponse "consultarFacturasInformadasResponse" [] {
    resultado: ConsultarFacturasInformadasAgenteReturnType => "resultado",
} []);

record!(ConsultarFacturasInformadasAgenteReturnType "ConsultarFacturasInformadasAgenteReturnType" [] {
    facturas_informadas: ArrayFacturasInformadasType => "facturasInformadas",
    nro_pagina: i16 => "nroPagina",
    hay_mas: String => "hayMas",
    evento: Option<CodigoDescripcionType> => "evento",
    observaciones: Option<ArrayCodigosDescripcionesType> => "observaciones",
    errores: Option<ArrayCodigosDescripcionesType> => "errores",
    errores_formato: Option<ArrayCodigosDescripcionesStringType> => "erroresFormato",
} []);

record!(ArrayFacturasInformadasType "ArrayFacturasInformadasType" [] {
    factura_informada: Vec<FacturaInformadaType> => "facturaInformada",
} []);

record!(FacturaInformadaType "FacturaInformadaType" [] {
    id_factura: IdComprobanteType => "idFactura",
    cuit_comprador: i64 => "cuitComprador",
    razon_social_comprador: String => "razonSocialComprador",
    fecha_emision: String => "fechaEmision",
    fecha_vencimiento_pago: String => "fechaVencimientoPago",
    saldo_negociable: crate::FixedDecimal => "saldoNegociable",
    cod_moneda: String => "codMoneda",
    cuenta_agente: CuentaAgenteType => "cuentaAgente",
    estado_informe: String => "estadoInforme",
    fecha_hora_disponible: String => "fechaHoraDisponible",
    fecha_hora_lectura_agente: Option<String> => "fechaHoraLecturaAgente",
    fecha_hora_confirmacion_agente: Option<String> => "fechaHoraConfirmacionAgente",
} []);

record!(IdComprobanteType "IdComprobanteType" [] {
    cuit_emisor: i64 => "cuitEmisor",
    tipo_cmp: i16 => "tipoCmp",
    pto_vta: i32 => "ptoVta",
    nro_cmp: i64 => "nroCmp",
} []);

record!(CuentaAgenteType "CuentaAgenteType" [] {
    cuit_titular: i64 => "cuitTitular",
    cuenta_id: String => "cuentaId",
    denominacion: Option<String> => "denominacion",
} []);

record!(CodigoDescripcionType "CodigoDescripcionType" [] {
    codigo: i64 => "codigo",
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

record!(ConfirmarFacturasInformadas "confirmarFacturasInformadasRequest" ["autenticacion" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "autenticacion" => "close"] {
    facturas: ArrayFacturasAConfirmarType => "facturas",
} []);

record!(ArrayFacturasAConfirmarType "ArrayFacturasAConfirmarType" [] {
    factura: Vec<FacturaAConfirmarType> => "factura",
} [] validate_cardinality {
    occurs(factura, 1..);
});

record!(FacturaAConfirmarType "FacturaAConfirmarType" [] {
    id_factura: IdComprobanteType => "idFactura",
    aceptada: String => "aceptada",
    cod_rechazo: Option<i16> => "codRechazo",
} []);

record!(ConfirmarFacturasInformadasResponse "confirmarFacturasInformadasResponse" [] {
    resultado: ConfirmarFacturaInformadaAgenteReturnType => "resultado",
} []);

record!(ConfirmarFacturaInformadaAgenteReturnType "ConfirmarFacturaInformadaAgenteReturnType" [] {
    evento: Option<CodigoDescripcionType> => "evento",
    errores: Option<ArrayCodigosDescripcionesType> => "errores",
    errores_formato: Option<ArrayCodigosDescripcionesStringType> => "erroresFormato",
    resultados: ArrayResultadosConfirmacionFacturasType => "resultados",
} []);

record!(ArrayResultadosConfirmacionFacturasType "ArrayResultadosConfirmacionFacturasType" [] {
    resultado: Vec<ConfirmacionFacturaResultadoType> => "resultado",
} []);

record!(ConfirmacionFacturaResultadoType "ConfirmacionFacturaResultadoType" [] {
    id_factura: IdComprobanteType => "idFactura",
    resultado: String => "resultado",
    errores: Option<ArrayCodigosDescripcionesType> => "errores",
} []);

record!(ConsultarCuentasAgente "consultarCuentasAgenteRequest" ["autenticacion" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "autenticacion" => "close"] {
    estado_cuenta: Option<String> => "estadoCuenta",
    nro_pagina: i16 => "nroPagina",
    cuit_titular: Option<i64> => "cuitTitular",
    filtro_fechas: FiltroFechasCuentasType => "filtroFechas",
} []);

record!(FiltroFechasCuentasType "FiltroFechasCuentasType" [] {
    tipo: String => "tipo",
    desde: String => "desde",
    hasta: String => "hasta",
} []);

record!(ConsultarCuentasAgenteResponse "consultarCuentasAgenteResponse" [] {
    resultado: ConsultarCuentasAgenteReturnType => "resultado",
} []);

record!(ConsultarCuentasAgenteReturnType "ConsultarCuentasAgenteReturnType" [] {
    cuentas_agente: ArrayCuentasAgenteType => "cuentasAgente",
    nro_pagina: i16 => "nroPagina",
    hay_mas: String => "hayMas",
    evento: Option<CodigoDescripcionType> => "evento",
    observaciones: Option<ArrayCodigosDescripcionesType> => "observaciones",
    errores: Option<ArrayCodigosDescripcionesType> => "errores",
    errores_formato: Option<ArrayCodigosDescripcionesStringType> => "erroresFormato",
} []);

record!(ArrayCuentasAgenteType "ArrayCuentasAgenteType" [] {
    cuenta: Vec<CuentaAgenteType> => "cuenta",
} []);

record!(AltaCuentasAgente "altaCuentasAgenteRequest" ["autenticacion" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "autenticacion" => "close"] {
    cuentas: ArrayCuentasAgenteAOperarType => "cuentas",
} []);

record!(ArrayCuentasAgenteAOperarType "ArrayCuentasAgenteAOperarType" [] {
    cuenta: Vec<CuentaAgenteAOperarType> => "cuenta",
} [] validate_cardinality {
    occurs(cuenta, 1..);
});

record!(CuentaAgenteAOperarType "CuentaAgenteAOperarType" [] {
    cuit_titular: i64 => "cuitTitular",
    cuenta_id: String => "cuentaId",
    denominacion: Option<String> => "denominacion",
} []);

record!(AltaCuentasAgenteResponse "altaCuentasAgenteResponse" [] {
    resultado: OperacionCuentaAgenteReturnType => "resultado",
} []);

record!(OperacionCuentaAgenteReturnType "OperacionCuentaAgenteReturnType" [] {
    evento: Option<CodigoDescripcionType> => "evento",
    errores: Option<ArrayCodigosDescripcionesType> => "errores",
    errores_formato: Option<ArrayCodigosDescripcionesStringType> => "erroresFormato",
    resultados: ArrayResultadosCuentaAgenteType => "resultados",
} []);

record!(ArrayResultadosCuentaAgenteType "ArrayResultadosCuentaAgenteType" [] {
    resultado: Vec<ResultadoOperacionCuentaAgenteType> => "resultado",
} []);

record!(ResultadoOperacionCuentaAgenteType "ResultadoOperacionCuentaAgenteType" [] {
    cuenta_agente: CuentaAgenteType => "cuentaAgente",
    resultado: String => "resultado",
    errores: Option<ArrayCodigosDescripcionesType> => "errores",
} []);

record!(BajaCuentasAgente "bajaCuentasAgenteRequest" ["autenticacion" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "autenticacion" => "close"] {
    cuentas: ArrayCuentasAgenteAOperarType => "cuentas",
} []);

record!(BajaCuentasAgenteResponse "bajaCuentasAgenteResponse" [] {
    resultado: OperacionCuentaAgenteReturnType => "resultado",
} []);

record!(ObtenerMotivosRechazo "obtenerMotivosRechazoRequest" ["autenticacion" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "autenticacion" => "close"] {

} []);

record!(ObtenerMotivosRechazoResponse "obtenerMotivosRechazoResponse" [] {
    resultado: ConsultaParametricaReturnType => "resultado",
} []);

record!(ConsultaParametricaReturnType "ConsultaParametricaReturnType" [] {
    parametros: Option<ArrayParametrosType> => "parametros",
    evento: Option<CodigoDescripcionType> => "evento",
    errores: Option<ArrayCodigosDescripcionesType> => "errores",
    errores_formato: Option<ArrayCodigosDescripcionesStringType> => "erroresFormato",
} []);

record!(ArrayParametrosType "ArrayParametrosType" [] {
    parametros_tipo_codigos_descripciones: Option<ArrayCodigosDescripcionesType> => "parametrosTipoCodigosDescripciones",
    parametros_tipo_codigos_descripciones_string: Option<ArrayCodigosDescripcionesStringType> => "parametrosTipoCodigosDescripcionesString",
    parametros_tipo_codigos: Option<ArrayCodigosType> => "parametrosTipoCodigos",
    parametros_tipo_codigos_string: Option<ArrayCodigosStringType> => "parametrosTipoCodigosString",
} [] validate_cardinality {
    choice(parametros_tipo_codigos_descripciones, parametros_tipo_codigos_descripciones_string, parametros_tipo_codigos, parametros_tipo_codigos_string);
});

record!(ArrayCodigosType "ArrayCodigosType" [] {
    codigo: Vec<i64> => "codigo",
} [] validate_cardinality {
    occurs(codigo, 1..);
});

record!(ArrayCodigosStringType "ArrayCodigosStringType" [] {
    codigo: Vec<String> => "codigo",
} [] validate_cardinality {
    occurs(codigo, 1..);
});

operation!(Dummy => DummyResponse, "dummy", "", "dummyResponse", "http://ar.gob.afip.wsfecredagente/FECredAgenteService/dummy", false, false);
operation!(ConsultarFacturasInformadas => ConsultarFacturasInformadasResponse, "consultarFacturasInformadas", "m:consultarFacturasInformadasRequest", "consultarFacturasInformadasResponse", "http://ar.gob.afip.wsfecredagente/FECredAgenteService/consultarFacturasInformadas", true, false);
operation!(ConfirmarFacturasInformadas => ConfirmarFacturasInformadasResponse, "confirmarFacturasInformadas", "m:confirmarFacturasInformadasRequest", "confirmarFacturasInformadasResponse", "http://ar.gob.afip.wsfecredagente/FECredAgenteService/confirmarFacturasInformadas", true, true);
operation!(ConsultarCuentasAgente => ConsultarCuentasAgenteResponse, "consultarCuentasAgente", "m:consultarCuentasAgenteRequest", "consultarCuentasAgenteResponse", "http://ar.gob.afip.wsfecredagente/FECredAgenteService/consultarCuentasAgente", true, false);
operation!(AltaCuentasAgente => AltaCuentasAgenteResponse, "altaCuentasAgente", "m:altaCuentasAgenteRequest", "altaCuentasAgenteResponse", "http://ar.gob.afip.wsfecredagente/FECredAgenteService/altaCuentasAgente", true, true);
operation!(BajaCuentasAgente => BajaCuentasAgenteResponse, "bajaCuentasAgente", "m:bajaCuentasAgenteRequest", "bajaCuentasAgenteResponse", "http://ar.gob.afip.wsfecredagente/FECredAgenteService/bajaCuentasAgente", true, true);
operation!(ObtenerMotivosRechazo => ObtenerMotivosRechazoResponse, "obtenerMotivosRechazo", "m:obtenerMotivosRechazoRequest", "obtenerMotivosRechazoResponse", "http://ar.gob.afip.wsfecredagente/FECredAgenteService/obtenerMotivosRechazo", true, false);
