//! Typed wsfecredsca requests and responses. Submit a request with [crate::Client::execute].
//!
//! Querying accepted invoices can move available invoices into pending receipt.
//! Check the pending state before repeating this operation. See the [SCA manual](https://servicioscf.afip.gob.ar/facturadecreditoelectronica/documentos/Manual_Desarrollador_WSFECREDSCA-1.3.0.pdf#page=22).
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wsfecredsca",
    namespace: "http://ar.gob.afip.wsfecredsca/FECredSCAService/",
    sandbox: "https://fwshomo.afip.gov.ar/wsfecredsca/FECredSCAService",
    production: "https://serviciosjava.afip.gob.ar/wsfecredsca/FECredSCAService",
    ticket: "wsfecredsca",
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

record!(ConsultarFacturasAceptadas "consultarFacturasAceptadasRequest" ["autenticacion" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "autenticacion" => "close"] {
    estado_factura: Option<String> => "estadoFactura",
    nro_pagina: i16 => "nroPagina",
    cuit_emisor: Option<i64> => "cuitEmisor",
    cuit_receptor: Option<i64> => "cuitReceptor",
    filtro_fechas: FiltroFechasFacturasType => "filtroFechas",
} []);

record!(FiltroFechasFacturasType "FiltroFechasFacturasType" [] {
    tipo: String => "tipo",
    desde: String => "desde",
    hasta: String => "hasta",
} []);

record!(ConsultarFacturasAceptadasResponse "consultarFacturasAceptadasResponse" [] {
    resultado: ConsultarFacturasAceptadasReturnType => "resultado",
} []);

record!(ConsultarFacturasAceptadasReturnType "ConsultarFacturasAceptadasReturnType" [] {
    facturas: ArrayFacturasType => "facturas",
    nro_pagina: i16 => "nroPagina",
    hay_mas: String => "hayMas",
    evento: Option<CodigoDescripcionType> => "evento",
    observaciones: Option<ArrayCodigosDescripcionesType> => "observaciones",
    errores: Option<ArrayCodigosDescripcionesType> => "errores",
    errores_formato: Option<ArrayCodigosDescripcionesStringType> => "erroresFormato",
} []);

record!(ArrayFacturasType "ArrayFacturasType" [] {
    factura: Vec<FacturaType> => "factura",
} []);

record!(FacturaType "FacturaType" [] {
    id_factura: IdComprobanteType => "idFactura",
    tipo_aceptacion: String => "tipoAceptacion",
    razon_social_emisor: String => "razonSocialEmisor",
    cbu_emisor: Option<String> => "cbuEmisor",
    alias_cbu_emisor: Option<String> => "aliasCBUEmisor",
    cuit_comprador: i64 => "cuitComprador",
    razon_social_comprador: String => "razonSocialComprador",
    informa_cbu_comprador: String => "informaCbuComprador",
    cbu_validada: Option<String> => "cbuValidada",
    cbu_comprador: Option<String> => "cbuComprador",
    error_validacion_cbu: Option<i64> => "errorValidacionCbu",
    fecha_emision: String => "fechaEmision",
    fecha_vencimiento_pago: String => "fechaVencimientoPago",
    saldo_aceptado: crate::FixedDecimal => "saldoAceptado",
    cod_moneda: String => "codMoneda",
    estado_factura: String => "estadoFactura",
    fecha_hora_disponible: String => "fechaHoraDisponible",
    fecha_hora_lectura_sca: Option<String> => "fechaHoraLecturaSCA",
    fecha_hora_confirmacion_sca: Option<String> => "fechaHoraConfirmacionSCA",
} []);

record!(IdComprobanteType "IdComprobanteType" [] {
    cuit_emisor: i64 => "cuitEmisor",
    tipo_cmp: i16 => "tipoCmp",
    pto_vta: i32 => "ptoVta",
    nro_cmp: i64 => "nroCmp",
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

record!(ConfirmarRecepcionFacturas "confirmarRecepcionFacturasRequest" ["autenticacion" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "autenticacion" => "close"] {
    facturas: ArrayFacturasRecibidasType => "facturas",
} []);

record!(ArrayFacturasRecibidasType "ArrayFacturasRecibidasType" [] {
    factura: Vec<FacturaRecibidaType> => "factura",
} [] validate_cardinality {
    occurs(factura, 1..);
});

record!(FacturaRecibidaType "FacturaRecibidaType" [] {
    id_factura: IdComprobanteType => "idFactura",
} []);

record!(ConfirmarRecepcionFacturasResponse "confirmarRecepcionFacturasResponse" [] {
    resultado: ConfirmarFacturasRecibidasReturnType => "resultado",
} []);

record!(ConfirmarFacturasRecibidasReturnType "ConfirmarFacturasRecibidasReturnType" [] {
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

operation!(Dummy => DummyResponse, "dummy", "", "dummyResponse", "http://ar.gob.afip.wsfecredsca/FECredSCAService/dummy", false, false);
operation!(ConsultarFacturasAceptadas => ConsultarFacturasAceptadasResponse, "consultarFacturasAceptadas", "m:consultarFacturasAceptadasRequest", "consultarFacturasAceptadasResponse", "http://ar.gob.afip.wsfecredsca/FECredSCAService/consultarFacturasAceptadas", true, true);
operation!(ConfirmarRecepcionFacturas => ConfirmarRecepcionFacturasResponse, "confirmarRecepcionFacturas", "m:confirmarRecepcionFacturasRequest", "confirmarRecepcionFacturasResponse", "http://ar.gob.afip.wsfecredsca/FECredSCAService/confirmarRecepcionFacturas", true, true);
