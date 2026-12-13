//! Typed wstabaco requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wstabaco",
    namespace: "http://ar.gob.afip.wstabaco/TabacoService/",
    sandbox: "https://fwshomo.afip.gov.ar/wstabaco/TabacoService",
    production: "https://serviciosjava.afip.gob.ar/wstabaco/TabacoService",
    ticket: "wstabaco",
    extra_namespaces: "",
    soap12: false,
};

record!(Dummy "dummy" [] {

} []);

record!(DummyResponse "dummyResponse" [] {
    return_value: DummyReturnType => "return",
} []);

record!(DummyReturnType "DummyReturnType" [] {
    appserver: String => "appserver",
    authserver: String => "authserver",
    dbserver: String => "dbserver",
} []);

record!(ConsultarTiposComprobante "consultarTiposComprobanteRequest" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarTiposComprobanteResponse "consultarTiposComprobanteResponse" [] {
    array_tipos_comprobante: ArrayCodigoDescripcionType => "arrayTiposComprobante",
    eventos: Option<ArrayCodigoDescripcionType> => "eventos",
} []);

record!(ArrayCodigoDescripcionType "ArrayCodigoDescripcionType" [] {
    codigo_descripcion: Vec<CodigoDescripcionType> => "codigoDescripcion",
} [] validate_cardinality {
    occurs(codigo_descripcion, 1..);
});

record!(CodigoDescripcionType "CodigoDescripcionType" [] {
    codigo: String => "codigo",
    descripcion: String => "descripcion",
} []);

record!(ConsultarTiposMercaderia "consultarTiposMercaderiaRequest" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarTiposMercaderiaResponse "consultarTiposMercaderiaResponse" [] {
    array_tipos_mercaderia: ArrayCodigoDescripcionType => "arrayTiposMercaderia",
    eventos: Option<ArrayCodigoDescripcionType> => "eventos",
} []);

record!(ConsultarTiposProductoElaborado "consultarTiposProductoElaboradoRequest" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarTiposProductoElaboradoResponse "consultarTiposProductoElaboradoResponse" [] {
    array_tipos_producto_elaborado: ArrayCodigoDescripcionType => "arrayTiposProductoElaborado",
    eventos: Option<ArrayCodigoDescripcionType> => "eventos",
} []);

record!(InformarParametrosProductivos "informarParametrosProductivosRequest" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    array_parametros: ArrayParametrosProductivosType => "arrayParametros",
    operacion: String => "operacion",
} []);

record!(ArrayParametrosProductivosType "ArrayParametrosProductivosType" [] {
    parametros: Vec<ParametrosProductivosType> => "parametros",
} [] validate_cardinality {
    occurs(parametros, 1..);
});

record!(ParametrosProductivosType "ParametrosProductivosType" [] {
    deposito: i64 => "deposito",
    kilos: crate::FixedDecimal => "kilos",
    cantidad: i64 => "cantidad",
} []);

record!(InformarParametrosProductivosResponse "informarParametrosProductivosResponse" [] {
    resultado: String => "resultado",
    observaciones: Option<ArrayCodigoDescripcionType> => "observaciones",
    errores: Option<ArrayCodigoDescripcionType> => "errores",
    eventos: Option<ArrayCodigoDescripcionType> => "eventos",
} []);

record!(InformarExistenciaInicialCata "informarExistenciaInicialCataRequest" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    array_existencias_cata: ArrayExistenciasCataType => "arrayExistenciasCata",
} []);

record!(ArrayExistenciasCataType "ArrayExistenciasCataType" [] {
    datos_cata: Vec<DatosCataType> => "datosCata",
} [] validate_cardinality {
    occurs(datos_cata, 1..);
});

record!(DatosCataType "DatosCataType" [] {
    cata: i64 => "cata",
    deposito: i64 => "deposito",
    kilos: crate::FixedDecimal => "kilos",
} []);

record!(InformarExistenciaInicialCataResponse "informarExistenciaInicialCataResponse" [] {
    resultado: String => "resultado",
    errores: Option<ArrayCodigoDescripcionType> => "errores",
    eventos: Option<ArrayCodigoDescripcionType> => "eventos",
} []);

record!(SolicitarCathesTabacoElaborado "solicitarCathesTabacoElaboradoRequest" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    inicial: Option<String> => "inicial",
    deposito: i64 => "deposito",
    cantidad: i64 => "cantidad",
} []);

record!(SolicitarCathesTabacoElaboradoResponse "solicitarCathesTabacoElaboradoResponse" [] {
    resultado: String => "resultado",
    array_cathes: Option<ArrayCathesType> => "arrayCathes",
    observaciones: Option<ArrayCodigoDescripcionType> => "observaciones",
    errores: Option<ArrayCodigoDescripcionType> => "errores",
    eventos: Option<ArrayCodigoDescripcionType> => "eventos",
} []);

record!(ArrayCathesType "ArrayCathesType" [] {
    cathe: Vec<i64> => "cathe",
} [] validate_cardinality {
    occurs(cathe, 1..);
});

record!(SolicitarCathesTabacoImportado "solicitarCathesTabacoImportadoRequest" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    inicial: Option<String> => "inicial",
    nro_despacho_imp: String => "nroDespachoImp",
    cuit_despachante: i64 => "cuitDespachante",
    cant_bultos: i64 => "cantBultos",
    array_cant_solicitadas: ArrayCantidadesPorDepositoType => "arrayCantSolicitadas",
} []);

record!(ArrayCantidadesPorDepositoType "ArrayCantidadesPorDepositoType" [] {
    cant_por_deposito: Vec<CantidadPorDepositoType> => "cantPorDeposito",
} [] validate_cardinality {
    occurs(cant_por_deposito, 1..);
});

record!(CantidadPorDepositoType "CantidadPorDepositoType" [] {
    deposito: i64 => "deposito",
    cantidad: i64 => "cantidad",
} []);

record!(SolicitarCathesTabacoImportadoResponse "solicitarCathesTabacoImportadoResponse" [] {
    resultado: String => "resultado",
    array_cathes: Option<ArrayCathesGeneradosType> => "arrayCathes",
    observaciones: Option<ArrayCodigoDescripcionType> => "observaciones",
    errores: Option<ArrayCodigoDescripcionType> => "errores",
    eventos: Option<ArrayCodigoDescripcionType> => "eventos",
} []);

record!(ArrayCathesGeneradosType "ArrayCathesGeneradosType" [] {
    datos_cathes: Vec<CathesGeneradosType> => "datosCathes",
} [] validate_cardinality {
    occurs(datos_cathes, 1..);
});

record!(CathesGeneradosType "CathesGeneradosType" [] {
    cathe: i64 => "cathe",
    deposito: i64 => "deposito",
} []);

record!(VincularCathesTabacoElaborado "vincularCathesTabacoElaboradoRequest" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    recupero: String => "recupero",
    tipo_mercaderia: i16 => "tipoMercaderia",
    fecha_elaboracion: Option<String> => "fechaElaboracion",
    nro_orden_produccion: Option<String> => "nroOrdenProduccion",
    array_cathes_elaborados: ArrayCathesElaboradosType => "arrayCathesElaborados",
    array_cathes_usados: Option<ArrayCathesUsadosType> => "arrayCathesUsados",
    array_catas_usados: Option<ArrayCatasUsadosType> => "arrayCatasUsados",
} []);

record!(ArrayCathesElaboradosType "ArrayCathesElaboradosType" [] {
    datos_tabaco_elaborado: Vec<DatosTabacoElaboradoType> => "datosTabacoElaborado",
} [] validate_cardinality {
    occurs(datos_tabaco_elaborado, 1..);
});

record!(DatosTabacoElaboradoType "DatosTabacoElaboradoType" [] {
    cathe: i64 => "cathe",
    cuit_titular: i64 => "cuitTitular",
    kilos_brutos: crate::FixedDecimal => "kilosBrutos",
    kilos_netos: crate::FixedDecimal => "kilosNetos",
} []);

record!(ArrayCathesUsadosType "ArrayCathesUsadosType" [] {
    datos_cathe_usado: Vec<DatosCatheUsadoType> => "datosCatheUsado",
} [] validate_cardinality {
    occurs(datos_cathe_usado, 1..);
});

record!(DatosCatheUsadoType "DatosCatheUsadoType" [] {
    cathe: i64 => "cathe",
    kilos_netos: crate::FixedDecimal => "kilosNetos",
} []);

record!(ArrayCatasUsadosType "ArrayCatasUsadosType" [] {
    datos_cata_usado: Vec<DatosCataUsadoType> => "datosCataUsado",
} [] validate_cardinality {
    occurs(datos_cata_usado, 1..);
});

record!(DatosCataUsadoType "DatosCataUsadoType" [] {
    cata: i64 => "cata",
    kilos_netos: crate::FixedDecimal => "kilosNetos",
} []);

record!(VincularCathesTabacoElaboradoResponse "vincularCathesTabacoElaboradoResponse" [] {
    resultado: String => "resultado",
    observaciones: Option<ArrayCodigoDescripcionType> => "observaciones",
    errores: Option<ArrayCodigoDescripcionType> => "errores",
    eventos: Option<ArrayCodigoDescripcionType> => "eventos",
} []);

record!(VincularCathesTabacoImportado "vincularCathesTabacoImportadoRequest" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    array_cathes_imp: ArrayDatosTabacoImportadoType => "arrayCathesImp",
} []);

record!(ArrayDatosTabacoImportadoType "ArrayDatosTabacoImportadoType" [] {
    datos_tabaco_importado: Vec<DatosTabacoImportadoType> => "datosTabacoImportado",
} [] validate_cardinality {
    occurs(datos_tabaco_importado, 1..);
});

record!(DatosTabacoImportadoType "DatosTabacoImportadoType" [] {
    cathe: i64 => "cathe",
    tipo_mercaderia: i16 => "tipoMercaderia",
    fecha_ingreso: String => "fechaIngreso",
    cuit_titular: i64 => "cuitTitular",
    kilos_brutos: crate::FixedDecimal => "kilosBrutos",
    kilos_netos: crate::FixedDecimal => "kilosNetos",
} []);

record!(VincularCathesTabacoImportadoResponse "vincularCathesTabacoImportadoResponse" [] {
    resultado: String => "resultado",
    observaciones: Option<ArrayCodigoDescripcionType> => "observaciones",
    errores: Option<ArrayCodigoDescripcionType> => "errores",
    eventos: Option<ArrayCodigoDescripcionType> => "eventos",
} []);

record!(InformarElaboracionProductos "informarElaboracionProductosRequest" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    deposito: i64 => "deposito",
    fecha_elaboracion: String => "fechaElaboracion",
    rectificativa: i16 => "rectificativa",
    array_cathes: ArrayCathesProductosType => "arrayCathes",
} []);

record!(ArrayCathesProductosType "ArrayCathesProductosType" [] {
    datos_cathe_producto: Vec<DatosCatheProductoType> => "datosCatheProducto",
} [] validate_cardinality {
    occurs(datos_cathe_producto, 1..);
});

record!(DatosCatheProductoType "DatosCatheProductoType" [] {
    cathe: i64 => "cathe",
    tipo_producto: i16 => "tipoProducto",
    descripcion_otro_producto: Option<String> => "descripcionOtroProducto",
} []);

record!(InformarElaboracionProductosResponse "informarElaboracionProductosResponse" [] {
    resultado: String => "resultado",
    observaciones: Option<ArrayCodigoDescripcionType> => "observaciones",
    errores: Option<ArrayCodigoDescripcionType> => "errores",
    eventos: Option<ArrayCodigoDescripcionType> => "eventos",
} []);

record!(SolicitarDesnaturalizacion "solicitarDesnaturalizacionRequest" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    deposito: i64 => "deposito",
    fecha: String => "fecha",
    motivo: String => "motivo",
    array_cathes: ArrayCathesType => "arrayCathes",
} []);

record!(SolicitarDesnaturalizacionResponse "solicitarDesnaturalizacionResponse" [] {
    resultado: String => "resultado",
    id_solicitud: Option<i64> => "idSolicitud",
    observaciones: Option<ArrayCodigoDescripcionType> => "observaciones",
    errores: Option<ArrayCodigoDescripcionType> => "errores",
    eventos: Option<ArrayCodigoDescripcionType> => "eventos",
} []);

record!(ConsultarSolicitudDesnaturalizacion "consultarSolicitudDesnaturalizacionRequest" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    id_solicitud: i64 => "idSolicitud",
} []);

record!(ConsultarSolicitudDesnaturalizacionResponse "consultarSolicitudDesnaturalizacionResponse" [] {
    id_solicitud: Option<i64> => "idSolicitud",
    deposito: Option<i64> => "deposito",
    fecha_desnat: Option<String> => "fechaDesnat",
    motivo: Option<String> => "motivo",
    array_cathes_desnat: Option<ArrayEstadoCathesType> => "arrayCathesDesnat",
    resultado_solicitud: Option<String> => "resultadoSolicitud",
    fecha_resultado: Option<String> => "fechaResultado",
    errores: Option<ArrayCodigoDescripcionType> => "errores",
    eventos: Option<ArrayCodigoDescripcionType> => "eventos",
} []);

record!(ArrayEstadoCathesType "ArrayEstadoCathesType" [] {
    estado_cathe: Vec<CatheADesnaturalizarType> => "estadoCathe",
} [] validate_cardinality {
    occurs(estado_cathe, 1..);
});

record!(CatheADesnaturalizarType "CatheADesnaturalizarType" [] {
    cathe: i64 => "cathe",
    estado: String => "estado",
} []);

record!(SolicitarCambioTitularSinMovFisico "solicitarCambioTitularSinMovFisicoRequest" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    cuit_comprador: i64 => "cuitComprador",
    cuit_vendedor: i64 => "cuitVendedor",
    fecha_cambio: String => "fechaCambio",
    modo_factura: String => "modoFactura",
    tipo_comprobante: String => "tipoComprobante",
    punto_venta: i64 => "puntoVenta",
    numero_comprobante: i64 => "numeroComprobante",
    importe_neto_gravado: crate::FixedDecimal => "importeNetoGravado",
    importe_total: crate::FixedDecimal => "importeTotal",
    array_cathes: ArrayCathesType => "arrayCathes",
} []);

record!(SolicitarCambioTitularSinMovFisicoResponse "solicitarCambioTitularSinMovFisicoResponse" [] {
    resultado: String => "resultado",
    id_solicitud: Option<i64> => "idSolicitud",
    estado: Option<String> => "estado",
    observaciones: Option<ArrayCodigoDescripcionType> => "observaciones",
    errores: Option<ArrayCodigoDescripcionType> => "errores",
    eventos: Option<ArrayCodigoDescripcionType> => "eventos",
} []);

record!(ConfirmarCambioTitularSinMovFisico "confirmarCambioTitularSinMovFisicoRequest" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    id_solicitud: i64 => "idSolicitud",
    confirma: String => "confirma",
} []);

record!(ConfirmarCambioTitularSinMovFisicoResponse "confirmarCambioTitularSinMovFisicoResponse" [] {
    resultado: String => "resultado",
    observaciones: Option<ArrayCodigoDescripcionType> => "observaciones",
    errores: Option<ArrayCodigoDescripcionType> => "errores",
    eventos: Option<ArrayCodigoDescripcionType> => "eventos",
} []);

record!(ConsultarSolicitudCambioTitular "consultarSolicitudCambioTitularRequest" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    id_solicitud: i64 => "idSolicitud",
} []);

record!(ConsultarSolicitudCambioTitularResponse "consultarSolicitudCambioTitularResponse" [] {
    id_solicitud: i64 => "idSolicitud",
    cuit_informante: Option<i64> => "cuitInformante",
    cuit_vendedor: Option<i64> => "cuitVendedor",
    cuit_comprador: Option<i64> => "cuitComprador",
    fecha_cambio: Option<String> => "fechaCambio",
    modo_factura: Option<String> => "modoFactura",
    tipo_comprobante: Option<String> => "tipoComprobante",
    punto_venta: Option<i64> => "puntoVenta",
    numero_comprobante: Option<i64> => "numeroComprobante",
    importe_neto_gravado: Option<crate::FixedDecimal> => "importeNetoGravado",
    importe_total: Option<crate::FixedDecimal> => "importeTotal",
    array_cathes: Option<ArrayCathesType> => "arrayCathes",
    estado: Option<String> => "estado",
    errores: Option<ArrayCodigoDescripcionType> => "errores",
    eventos: Option<ArrayCodigoDescripcionType> => "eventos",
} []);

record!(ConsultarSolicCambioTitularPendientes "consultarSolicCambioTitularPendientesRequest" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    fecha_desde: Option<String> => "fechaDesde",
    fecha_hasta: Option<String> => "fechaHasta",
} []);

record!(ConsultarSolicCambioTitularPendientesResponse "consultarSolicCambioTitularPendientesResponse" [] {
    resultado: String => "resultado",
    array_solicitudes: Option<ArraySolicitudesCambioTitularType> => "arraySolicitudes",
    errores: Option<ArrayCodigoDescripcionType> => "errores",
    observaciones: Option<ArrayCodigoDescripcionType> => "observaciones",
    eventos: Option<ArrayCodigoDescripcionType> => "eventos",
} []);

record!(ArraySolicitudesCambioTitularType "ArraySolicitudesCambioTitularType" [] {
    datos_solicitud: Vec<DatosSolicCambioTitularType> => "datosSolicitud",
} [] validate_cardinality {
    occurs(datos_solicitud, 1..);
});

record!(DatosSolicCambioTitularType "DatosSolicCambioTitularType" [] {
    id_solicitud: i64 => "idSolicitud",
    cuit_informante: i64 => "cuitInformante",
    cuit_comprador: i64 => "cuitComprador",
    cuit_vendedor: i64 => "cuitVendedor",
    fecha_cambio: String => "fechaCambio",
    tipo_comprobante: String => "tipoComprobante",
    punto_venta: i64 => "puntoVenta",
    numero_comprobante: i64 => "numeroComprobante",
    estado: String => "estado",
} []);

record!(ConsultarSolicCambioTitularAprobadas "consultarSolicCambioTitularAprobadasRequest" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    fecha_desde: Option<String> => "fechaDesde",
    fecha_hasta: Option<String> => "fechaHasta",
} []);

record!(ConsultarSolicCambioTitularAprobadasResponse "consultarSolicCambioTitularAprobadasResponse" [] {
    resultado: String => "resultado",
    array_solicitudes: Option<ArraySolicitudesCambioTitularType> => "arraySolicitudes",
    errores: Option<ArrayCodigoDescripcionType> => "errores",
    observaciones: Option<ArrayCodigoDescripcionType> => "observaciones",
    eventos: Option<ArrayCodigoDescripcionType> => "eventos",
} []);

record!(ConsultarSolicCambioTitularRechazadas "consultarSolicCambioTitularRechazadasRequest" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    fecha_desde: Option<String> => "fechaDesde",
    fecha_hasta: Option<String> => "fechaHasta",
} []);

record!(ConsultarSolicCambioTitularRechazadasResponse "consultarSolicCambioTitularRechazadasResponse" [] {
    resultado: String => "resultado",
    array_solicitudes: Option<ArraySolicitudesCambioTitularType> => "arraySolicitudes",
    errores: Option<ArrayCodigoDescripcionType> => "errores",
    observaciones: Option<ArrayCodigoDescripcionType> => "observaciones",
    eventos: Option<ArrayCodigoDescripcionType> => "eventos",
} []);

record!(ConsultarParametrosProductivos "consultarParametrosProductivosRequest" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarParametrosProductivosResponse "consultarParametrosProductivosResponse" [] {
    array_parametros: Option<ArrayParametrosProductivosType> => "arrayParametros",
    errores: Option<ArrayCodigoDescripcionType> => "errores",
    eventos: Option<ArrayCodigoDescripcionType> => "eventos",
} []);

record!(ConsultarExistenciaInicialCata "consultarExistenciaInicialCataRequest" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    deposito: i64 => "deposito",
} []);

record!(ConsultarExistenciaInicialCataResponse "consultarExistenciaInicialCataResponse" [] {
    array_existencias_cata: Option<ArrayExistenciasCataType> => "arrayExistenciasCata",
    errores: Option<ArrayCodigoDescripcionType> => "errores",
    eventos: Option<ArrayCodigoDescripcionType> => "eventos",
} []);

record!(ConsultarTiposEstadoSolicitudCambioTitular "consultarTiposEstadoSolicitudCambioTitularRequest" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarTiposEstadoSolicitudCambioTitularResponse "consultarTiposEstadoSolicitudCambioTitularResponse" [] {
    array_tipos_estados: ArrayCodigoDescripcionType => "arrayTiposEstados",
    eventos: Option<ArrayCodigoDescripcionType> => "eventos",
} []);

record!(ConsultarTiposEstadoCathe "consultarTiposEstadoCatheRequest" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarTiposEstadoCatheResponse "consultarTiposEstadoCatheResponse" [] {
    array_tipos_estado: ArrayCodigoDescripcionType => "arrayTiposEstado",
    eventos: Option<ArrayCodigoDescripcionType> => "eventos",
} []);

record!(ConsultarTiposResultadoDesnaturalizacion "consultarTiposResultadoDesnaturalizacionRequest" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {

} []);

record!(ConsultarTiposResultadoDesnaturalizacionResponse "consultarTiposResultadoDesnaturalizacionResponse" [] {
    array_tipos_resultado: ArrayCodigoDescripcionType => "arrayTiposResultado",
    eventos: Option<ArrayCodigoDescripcionType> => "eventos",
} []);

record!(ConsultarSolicDesnatPendientes "consultarSolicDesnatPendientesRequest" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    fecha_desde: Option<String> => "fechaDesde",
    fecha_hasta: Option<String> => "fechaHasta",
} []);

record!(ConsultarSolicDesnatPendientesResponse "consultarSolicDesnatPendientesResponse" [] {
    resultado: String => "resultado",
    array_solicitudes: Option<ArraySolicDesnatPendientesType> => "arraySolicitudes",
    errores: Option<ArrayCodigoDescripcionType> => "errores",
    observaciones: Option<ArrayCodigoDescripcionType> => "observaciones",
    eventos: Option<ArrayCodigoDescripcionType> => "eventos",
} []);

record!(ArraySolicDesnatPendientesType "ArraySolicDesnatPendientesType" [] {
    datos_solicitud: Vec<DatosSolicDesnatPendienteType> => "datosSolicitud",
} [] validate_cardinality {
    occurs(datos_solicitud, 1..);
});

record!(DatosSolicDesnatPendienteType "DatosSolicDesnatPendienteType" [] {
    id_solicitud: i64 => "idSolicitud",
    deposito: i64 => "deposito",
    fecha_desnat: String => "fechaDesnat",
    motivo: String => "motivo",
} []);

record!(ConsultarSolicDesnatProcesadas "consultarSolicDesnatProcesadasRequest" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    fecha_desde: Option<String> => "fechaDesde",
    fecha_hasta: Option<String> => "fechaHasta",
} []);

record!(ConsultarSolicDesnatProcesadasResponse "consultarSolicDesnatProcesadasResponse" [] {
    resultado: String => "resultado",
    array_solicitudes: Option<ArraySolicDesnatProcesadasType> => "arraySolicitudes",
    errores: Option<ArrayCodigoDescripcionType> => "errores",
    observaciones: Option<ArrayCodigoDescripcionType> => "observaciones",
    eventos: Option<ArrayCodigoDescripcionType> => "eventos",
} []);

record!(ArraySolicDesnatProcesadasType "ArraySolicDesnatProcesadasType" [] {
    datos_solicitud: Vec<DatosSolicDesnatProcesadaType> => "datosSolicitud",
} [] validate_cardinality {
    occurs(datos_solicitud, 1..);
});

record!(DatosSolicDesnatProcesadaType "DatosSolicDesnatProcesadaType" [] {
    id_solicitud: i64 => "idSolicitud",
    deposito: i64 => "deposito",
    fecha_desnat: String => "fechaDesnat",
    motivo: String => "motivo",
    resultado: String => "resultado",
    fecha_resultado: String => "fechaResultado",
} []);

record!(ConsultarElaboracionProductos "consultarElaboracionProductosRequest" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    deposito: i64 => "deposito",
    fecha: String => "fecha",
} []);

record!(ConsultarElaboracionProductosResponse "consultarElaboracionProductosResponse" [] {
    resultado: String => "resultado",
    deposito: Option<i64> => "deposito",
    fecha_elaboracion: Option<String> => "fechaElaboracion",
    fecha_informacion: Option<String> => "fechaInformacion",
    array_cathes: Option<ArrayCathesProductosType> => "arrayCathes",
    errores: Option<ArrayCodigoDescripcionType> => "errores",
    observaciones: Option<ArrayCodigoDescripcionType> => "observaciones",
    eventos: Option<ArrayCodigoDescripcionType> => "eventos",
} []);

record!(ConsultarCathesSolicitados "consultarCathesSolicitadosRequest" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    deposito: Option<i64> => "deposito",
    nro_despacho_imp: Option<String> => "nroDespachoImp",
    fecha_desde: Option<String> => "fechaDesde",
    fecha_hasta: Option<String> => "fechaHasta",
} []);

record!(ConsultarCathesSolicitadosResponse "consultarCathesSolicitadosResponse" [] {
    resultado: String => "resultado",
    array_cathes: Option<ArrayConsultaCathesType> => "arrayCathes",
    errores: Option<ArrayCodigoDescripcionType> => "errores",
    observaciones: Option<ArrayCodigoDescripcionType> => "observaciones",
    eventos: Option<ArrayCodigoDescripcionType> => "eventos",
} []);

record!(ArrayConsultaCathesType "ArrayConsultaCathesType" [] {
    datos_cathe: Vec<DatosConsultaCatheType> => "datosCathe",
} [] validate_cardinality {
    occurs(datos_cathe, 1..);
});

record!(DatosConsultaCatheType "DatosConsultaCatheType" [] {
    cathe: i64 => "cathe",
    deposito: i64 => "deposito",
    nro_despacho_imp: Option<String> => "nroDespachoImp",
} []);

record!(ConsultarCathesVinculados "consultarCathesVinculadosRequest" ["auth" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "auth" => "close"] {
    deposito: Option<i64> => "deposito",
    nro_despacho_imp: Option<String> => "nroDespachoImp",
    fecha_desde: Option<String> => "fechaDesde",
    fecha_hasta: Option<String> => "fechaHasta",
} []);

record!(ConsultarCathesVinculadosResponse "consultarCathesVinculadosResponse" [] {
    resultado: String => "resultado",
    array_cathes: Option<ArrayConsultaCathesType> => "arrayCathes",
    errores: Option<ArrayCodigoDescripcionType> => "errores",
    observaciones: Option<ArrayCodigoDescripcionType> => "observaciones",
    eventos: Option<ArrayCodigoDescripcionType> => "eventos",
} []);

operation!(Dummy => DummyResponse, "dummy", "", "dummyResponse", "http://ar.gob.afip.wstabaco/TabacoService/dummy", false, false);
operation!(ConsultarTiposComprobante => ConsultarTiposComprobanteResponse, "consultarTiposComprobante", "m:consultarTiposComprobanteRequest", "consultarTiposComprobanteResponse", "http://ar.gob.afip.wstabaco/TabacoService/consultarTiposComprobante", true, false);
operation!(ConsultarTiposMercaderia => ConsultarTiposMercaderiaResponse, "consultarTiposMercaderia", "m:consultarTiposMercaderiaRequest", "consultarTiposMercaderiaResponse", "http://ar.gob.afip.wstabaco/TabacoService/consultarTiposMercaderia", true, false);
operation!(ConsultarTiposProductoElaborado => ConsultarTiposProductoElaboradoResponse, "consultarTiposProductoElaborado", "m:consultarTiposProductoElaboradoRequest", "consultarTiposProductoElaboradoResponse", "http://ar.gob.afip.wstabaco/TabacoService/consultarTiposProductoElaborado", true, false);
operation!(InformarParametrosProductivos => InformarParametrosProductivosResponse, "informarParametrosProductivos", "m:informarParametrosProductivosRequest", "informarParametrosProductivosResponse", "http://ar.gob.afip.wstabaco/TabacoService/informarParametrosProductivos", true, true);
operation!(InformarExistenciaInicialCata => InformarExistenciaInicialCataResponse, "informarExistenciaInicialCata", "m:informarExistenciaInicialCataRequest", "informarExistenciaInicialCataResponse", "http://ar.gob.afip.wstabaco/TabacoService/informarExistenciaInicialCata", true, true);
operation!(SolicitarCathesTabacoElaborado => SolicitarCathesTabacoElaboradoResponse, "solicitarCathesTabacoElaborado", "m:solicitarCathesTabacoElaboradoRequest", "solicitarCathesTabacoElaboradoResponse", "http://ar.gob.afip.wstabaco/TabacoService/solicitarCathesTabacoElaborado", true, true);
operation!(SolicitarCathesTabacoImportado => SolicitarCathesTabacoImportadoResponse, "solicitarCathesTabacoImportado", "m:solicitarCathesTabacoImportadoRequest", "solicitarCathesTabacoImportadoResponse", "http://ar.gob.afip.wstabaco/TabacoService/solicitarCathesTabacoImportado", true, true);
operation!(VincularCathesTabacoElaborado => VincularCathesTabacoElaboradoResponse, "vincularCathesTabacoElaborado", "m:vincularCathesTabacoElaboradoRequest", "vincularCathesTabacoElaboradoResponse", "http://ar.gob.afip.wstabaco/TabacoService/vincularCathesTabacoElaborado", true, true);
operation!(VincularCathesTabacoImportado => VincularCathesTabacoImportadoResponse, "vincularCathesTabacoImportado", "m:vincularCathesTabacoImportadoRequest", "vincularCathesTabacoImportadoResponse", "http://ar.gob.afip.wstabaco/TabacoService/vincularCathesTabacoImportado", true, true);
operation!(InformarElaboracionProductos => InformarElaboracionProductosResponse, "informarElaboracionProductos", "m:informarElaboracionProductosRequest", "informarElaboracionProductosResponse", "http://ar.gob.afip.wstabaco/TabacoService/informarElaboracionProductos", true, true);
operation!(SolicitarDesnaturalizacion => SolicitarDesnaturalizacionResponse, "solicitarDesnaturalizacion", "m:solicitarDesnaturalizacionRequest", "solicitarDesnaturalizacionResponse", "http://ar.gob.afip.wstabaco/TabacoService/solicitarDesnaturalizacion", true, true);
operation!(ConsultarSolicitudDesnaturalizacion => ConsultarSolicitudDesnaturalizacionResponse, "consultarSolicitudDesnaturalizacion", "m:consultarSolicitudDesnaturalizacionRequest", "consultarSolicitudDesnaturalizacionResponse", "http://ar.gob.afip.wstabaco/TabacoService/consultarSolicitudDesnaturalizacion", true, false);
operation!(SolicitarCambioTitularSinMovFisico => SolicitarCambioTitularSinMovFisicoResponse, "solicitarCambioTitularSinMovFisico", "m:solicitarCambioTitularSinMovFisicoRequest", "solicitarCambioTitularSinMovFisicoResponse", "http://ar.gob.afip.wstabaco/TabacoService/solicitarCambioTitularSinMovFisico", true, true);
operation!(ConfirmarCambioTitularSinMovFisico => ConfirmarCambioTitularSinMovFisicoResponse, "confirmarCambioTitularSinMovFisico", "m:confirmarCambioTitularSinMovFisicoRequest", "confirmarCambioTitularSinMovFisicoResponse", "http://ar.gob.afip.wstabaco/TabacoService/confirmarCambioTitularSinMovFisico", true, true);
operation!(ConsultarSolicitudCambioTitular => ConsultarSolicitudCambioTitularResponse, "consultarSolicitudCambioTitular", "m:consultarSolicitudCambioTitularRequest", "consultarSolicitudCambioTitularResponse", "http://ar.gob.afip.wstabaco/TabacoService/consultarSolicitudCambioTitular", true, false);
operation!(ConsultarSolicCambioTitularPendientes => ConsultarSolicCambioTitularPendientesResponse, "consultarSolicCambioTitularPendientes", "m:consultarSolicCambioTitularPendientesRequest", "consultarSolicCambioTitularPendientesResponse", "http://ar.gob.afip.wstabaco/TabacoService/consultarSolicCambioTitularPendientes", true, false);
operation!(ConsultarSolicCambioTitularAprobadas => ConsultarSolicCambioTitularAprobadasResponse, "consultarSolicCambioTitularAprobadas", "m:consultarSolicCambioTitularAprobadasRequest", "consultarSolicCambioTitularAprobadasResponse", "http://ar.gob.afip.wstabaco/TabacoService/consultarSolicCambioTitularAprobadas", true, false);
operation!(ConsultarSolicCambioTitularRechazadas => ConsultarSolicCambioTitularRechazadasResponse, "consultarSolicCambioTitularRechazadas", "m:consultarSolicCambioTitularRechazadasRequest", "consultarSolicCambioTitularRechazadasResponse", "http://ar.gob.afip.wstabaco/TabacoService/consultarSolicCambioTitularRechazadas", true, false);
operation!(ConsultarParametrosProductivos => ConsultarParametrosProductivosResponse, "consultarParametrosProductivos", "m:consultarParametrosProductivosRequest", "consultarParametrosProductivosResponse", "http://ar.gob.afip.wstabaco/TabacoService/consultarParametrosProductivos", true, false);
operation!(ConsultarExistenciaInicialCata => ConsultarExistenciaInicialCataResponse, "consultarExistenciaInicialCata", "m:consultarExistenciaInicialCataRequest", "consultarExistenciaInicialCataResponse", "http://ar.gob.afip.wstabaco/TabacoService/consultarExistenciaInicialCata", true, false);
operation!(ConsultarTiposEstadoSolicitudCambioTitular => ConsultarTiposEstadoSolicitudCambioTitularResponse, "consultarTiposEstadoSolicitudCambioTitular", "m:consultarTiposEstadoSolicitudCambioTitularRequest", "consultarTiposEstadoSolicitudCambioTitularResponse", "http://ar.gob.afip.wstabaco/TabacoService/consultarTiposEstadoSolicitudCambioTitular", true, false);
operation!(ConsultarTiposEstadoCathe => ConsultarTiposEstadoCatheResponse, "consultarTiposEstadoCathe", "m:consultarTiposEstadoCatheRequest", "consultarTiposEstadoCatheResponse", "http://ar.gob.afip.wstabaco/TabacoService/consultarTiposEstadoCathe", true, false);
operation!(ConsultarTiposResultadoDesnaturalizacion => ConsultarTiposResultadoDesnaturalizacionResponse, "consultarTiposResultadoDesnaturalizacion", "m:consultarTiposResultadoDesnaturalizacionRequest", "consultarTiposResultadoDesnaturalizacionResponse", "http://ar.gob.afip.wstabaco/TabacoService/consultarTiposResultadoDesnaturalizacion", true, false);
operation!(ConsultarSolicDesnatPendientes => ConsultarSolicDesnatPendientesResponse, "consultarSolicDesnatPendientes", "m:consultarSolicDesnatPendientesRequest", "consultarSolicDesnatPendientesResponse", "http://ar.gob.afip.wstabaco/TabacoService/consultarSolicDesnatPendientes", true, false);
operation!(ConsultarSolicDesnatProcesadas => ConsultarSolicDesnatProcesadasResponse, "consultarSolicDesnatProcesadas", "m:consultarSolicDesnatProcesadasRequest", "consultarSolicDesnatProcesadasResponse", "http://ar.gob.afip.wstabaco/TabacoService/consultarSolicDesnatProcesadas", true, false);
operation!(ConsultarElaboracionProductos => ConsultarElaboracionProductosResponse, "consultarElaboracionProductos", "m:consultarElaboracionProductosRequest", "consultarElaboracionProductosResponse", "http://ar.gob.afip.wstabaco/TabacoService/consultarElaboracionProductos", true, false);
operation!(ConsultarCathesSolicitados => ConsultarCathesSolicitadosResponse, "consultarCathesSolicitados", "m:consultarCathesSolicitadosRequest", "consultarCathesSolicitadosResponse", "http://ar.gob.afip.wstabaco/TabacoService/consultarCathesSolicitados", true, false);
operation!(ConsultarCathesVinculados => ConsultarCathesVinculadosResponse, "consultarCathesVinculados", "m:consultarCathesVinculadosRequest", "consultarCathesVinculadosResponse", "http://ar.gob.afip.wstabaco/TabacoService/consultarCathesVinculados", true, false);
