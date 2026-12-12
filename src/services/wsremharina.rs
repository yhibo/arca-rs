//! Typed wsremharina requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wsremharina",
    namespace: "http://ar.gob.afip.wsremharina/RemHarinaService/",
    sandbox: "https://fwshomo.afip.gov.ar/wsremharina/RemHarinaService",
    production: "https://serviciosjava.afip.gob.ar/wsremharina/RemHarinaService",
    ticket: "wsremharina",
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

record!(GenerarRemito "generarRemitoRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    id_req_cliente: i64 => "idReqCliente",
    remito: RemitoBaseType => "remito",
} []);

record!(RemitoBaseType "RemitoBaseType" [] {
    tipo_movimiento: String => "tipoMovimiento",
    tipo_cmp: Option<i16> => "tipoCmp",
    es_entrega_mostrador: Option<String> => "esEntregaMostrador",
    es_mercaderia_en_consignacion: Option<String> => "esMercaderiaEnConsignacion",
    tipo_emisor: String => "tipoEmisor",
    ruca_est_emisor: Option<i64> => "rucaEstEmisor",
    punto_emision: i32 => "puntoEmision",
    cuit_titular: i64 => "cuitTitular",
    depositario: DepositarioType => "depositario",
    receptor: Option<ReceptorComplexType> => "receptor",
    viaje: Option<ViajeType> => "viaje",
    array_mercaderia: ArrayMercaderiaType => "arrayMercaderia",
    cod_rem_redestinar: Option<i64> => "codRemRedestinar",
    reingresado: Option<String> => "reingresado",
    importe_cot: Option<String> => "importeCot",
    observaciones: Option<String> => "observaciones",
} []);

record!(DepositarioType "DepositarioType" [] {
    tipo_depositario: String => "tipoDepositario",
    cuit_depositario: Option<i64> => "cuitDepositario",
    ruca_est_depositario: Option<i64> => "rucaEstDepositario",
    tipo_dom_origen: Option<i64> => "tipoDomOrigen",
    cod_dom_origen: Option<i32> => "codDomOrigen",
} []);

record!(ReceptorComplexType "ReceptorComplexType" [] {
    cuit_pais_receptor: i64 => "cuitPaisReceptor",
    receptor_nacional: Option<ReceptorNacionalComplexType> => "receptorNacional",
    receptor_nacional_no_categ: Option<ReceptorNacionalNoCategComplexType> => "receptorNacionalNoCateg",
    receptor_extranjero: Option<ReceptorExtranjeroComplexType> => "receptorExtranjero",
} [] validate_cardinality {
    choice(receptor_nacional, receptor_nacional_no_categ, receptor_extranjero);
});

record!(ReceptorNacionalComplexType "ReceptorNacionalComplexType" [] {
    cuit_receptor: i64 => "cuitReceptor",
    tipo_dom_receptor: i32 => "tipoDomReceptor",
    cod_dom_receptor: i32 => "codDomReceptor",
} []);

record!(ReceptorNacionalNoCategComplexType "ReceptorNacionalNoCategComplexType" [] {
    documento: i64 => "documento",
    razon_social: String => "razonSocial",
    dom_destino_calle: String => "domDestinoCalle",
    dom_destino_numero: String => "domDestinoNumero",
    dom_destino_cp: String => "domDestinoCp",
    dom_destino_loc: String => "domDestinoLoc",
    dom_destino_id_pcia: i32 => "domDestinoIdPcia",
} []);

record!(ReceptorExtranjeroComplexType "ReceptorExtranjeroComplexType" [] {
    denominacion_receptor: String => "denominacionReceptor",
    domicilio_receptor: String => "domicilioReceptor",
    cuit_despachante: i64 => "cuitDespachante",
    codigo_aduana: String => "codigoAduana",
} []);

record!(ViajeType "ViajeType" [] {
    transportista: TransportistaComplexType => "transportista",
    fecha_inicio_viaje: String => "fechaInicioViaje",
    distancia_km: crate::FixedDecimal => "distanciaKm",
    vehiculo: VehiculoType => "vehiculo",
} []);

record!(TransportistaComplexType "TransportistaComplexType" [] {
    cod_pais_transportista: i32 => "codPaisTransportista",
    transporte_nacional: Option<TransporteNacionalComplexType> => "transporteNacional",
    transporte_extranjero: Option<TransporteExtranjeroComplexType> => "transporteExtranjero",
} [] validate_cardinality {
    choice(transporte_nacional, transporte_extranjero);
});

record!(TransporteNacionalComplexType "TransporteNacionalComplexType" [] {
    cuit_transportista: Option<i64> => "cuitTransportista",
    cuit_conductor: Option<i64> => "cuitConductor",
} []);

record!(TransporteExtranjeroComplexType "TransporteExtranjeroComplexType" [] {
    denom_transportista: Option<String> => "denomTransportista",
    cedula_conductor: Option<String> => "cedulaConductor",
    nombre_conductor: Option<String> => "nombreConductor",
    apellido_conductor: Option<String> => "apellidoConductor",
} []);

record!(VehiculoType "VehiculoType" [] {
    ferroviario: Option<FerroviarioType> => "ferroviario",
    automotor: Option<AutomotorType> => "automotor",
} [] validate_cardinality {
    choice(ferroviario, automotor);
});

record!(FerroviarioType "FerroviarioType" [] {
    array_id_locomotora: ArrayIdStringType => "arrayIdLocomotora",
    array_id_vagon: ArrayIdStringType => "arrayIdVagon",
} []);

record!(ArrayIdStringType "ArrayIdStringType" [] {
    identificador: Vec<String> => "identificador",
} [] validate_cardinality {
    occurs(identificador, 1..);
});

record!(AutomotorType "AutomotorType" [] {
    dominio_vehiculo: String => "dominioVehiculo",
    array_dominio_acoplado: Option<ArrayIdStringType> => "arrayDominioAcoplado",
} []);

record!(ArrayMercaderiaType "ArrayMercaderiaType" [] {
    mercaderia: Vec<MercaderiaType> => "mercaderia",
} [] validate_cardinality {
    occurs(mercaderia, 1..);
});

record!(MercaderiaType "MercaderiaType" [] {
    orden: i32 => "orden",
    cod_tipo: i16 => "codTipo",
    cod_comer: Option<String> => "codComer",
    desc_comer: Option<String> => "descComer",
    cod_tipo_emb: i16 => "codTipoEmb",
    cantidad_emb: i32 => "cantidadEmb",
    cod_tipo_unidad: i16 => "codTipoUnidad",
    cantidad_unidad: crate::FixedDecimal => "cantidadUnidad",
    peso_neto_kg: Option<crate::FixedDecimal> => "pesoNetoKg",
    peso_neto_rec_kg: Option<crate::FixedDecimal> => "pesoNetoRecKg",
    peso_neto_per_kg: Option<crate::FixedDecimal> => "pesoNetoPerKg",
    peso_neto_red_kg: Option<crate::FixedDecimal> => "pesoNetoRedKg",
    peso_neto_rei_kg: Option<crate::FixedDecimal> => "pesoNetoReiKg",
} []);

record!(GenerarRemitoResponse "generarRemitoResponse" [] {
    generar_remito_return: RemitoReturnType => "generarRemitoReturn",
} []);

record!(RemitoReturnType "RemitoReturnType" [] {
    remito_output: Option<RemitoOutputType> => "remitoOutput",
    resultado: String => "resultado",
    evento: Option<CodigoDescripcionType> => "evento",
    array_observaciones: Option<ArrayCodigosDescripcionesType> => "arrayObservaciones",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(RemitoOutputType "RemitoOutputType" [] {
    cod_remito: i64 => "codRemito",
    id_req_cliente: Option<i64> => "idReqCliente",
    cuit_emisor: i64 => "cuitEmisor",
    remito: RemitoBaseType => "remito",
    datos_aut_afip: Option<DatosAutAfipType> => "datosAutAFIP",
    estado_remito: String => "estadoRemito",
    qr: Option<String> => "qr",
    array_leyendas: Option<ArrayLeyendasType> => "arrayLeyendas",
    array_contingencias: Option<ArrayContingenciasType> => "arrayContingencias",
    fecha_aut: Option<String> => "fechaAut",
    fecha_rec: Option<String> => "fechaRec",
} []);

record!(DatosAutAfipType "DatosAutAFIPType" [] {
    nro_remito: i64 => "nroRemito",
    cod_autorizacion: i64 => "codAutorizacion",
    fecha_emision: String => "fechaEmision",
    fecha_vencimiento: String => "fechaVencimiento",
} []);

record!(ArrayLeyendasType "ArrayLeyendasType" [] {
    leyenda: Vec<LeyendaType> => "leyenda",
} [] validate_cardinality {
    occurs(leyenda, 1..);
});

record!(LeyendaType "LeyendaType" [] {
    cod_leyenda: i32 => "codLeyenda",
    descripcion: String => "descripcion",
    grupo: String => "grupo",
} []);

record!(ArrayContingenciasType "ArrayContingenciasType" [] {
    contingencia: Vec<ContingenciaType> => "contingencia",
} [] validate_cardinality {
    occurs(contingencia, 1..);
});

record!(ContingenciaType "ContingenciaType" [] {
    cod_tipo_contingencia: i16 => "codTipoContingencia",
    fecha: String => "fecha",
    array_mercaderia_perdida: Option<ArrayMercaderiaKgType> => "arrayMercaderiaPerdida",
    observacion: Option<String> => "observacion",
} []);

record!(ArrayMercaderiaKgType "ArrayMercaderiaKgType" [] {
    recepcion_mercaderia: Vec<MercaderiaKgType> => "recepcionMercaderia",
} [] validate_cardinality {
    occurs(recepcion_mercaderia, 1..);
});

record!(MercaderiaKgType "MercaderiaKgType" [] {
    orden: i32 => "orden",
    peso_neto_kg: crate::FixedDecimal => "pesoNetoKG",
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

record!(AutorizarRemito "autorizarRemitoRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    cod_remito: i64 => "codRemito",
    estado: String => "estado",
} []);

record!(AutorizarRemitoResponse "autorizarRemitoResponse" [] {
    operacion_return: OperacionReturnType => "operacionReturn",
} []);

record!(OperacionReturnType "OperacionReturnType" [] {
    cod_remito: i64 => "codRemito",
    resultado: String => "resultado",
    evento: Option<CodigoDescripcionType> => "evento",
    array_observaciones: Option<ArrayCodigosDescripcionesType> => "arrayObservaciones",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(AnularRemito "anularRemitoRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    cod_remito: i64 => "codRemito",
    observacion: Option<String> => "observacion",
} []);

record!(AnularRemitoResponse "anularRemitoResponse" [] {
    operacion_return: OperacionReturnType => "operacionReturn",
} []);

record!(EmitirRemito "emitirRemitoRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    cod_remito: i64 => "codRemito",
    viaje: Option<ViajeType> => "viaje",
} []);

record!(EmitirRemitoResponse "emitirRemitoResponse" [] {
    emitir_remito_return: RemitoReturnType => "emitirRemitoReturn",
} []);

record!(RegistrarRecepcion "registrarRecepcionRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    cod_remito: i64 => "codRemito",
    fecha: String => "fecha",
    aceptado: String => "aceptado",
    array_recepcion_mercaderia: Option<ArrayMercaderiaKgType> => "arrayRecepcionMercaderia",
} []);

record!(RegistrarRecepcionResponse "registrarRecepcionResponse" [] {
    operacion_return: OperacionReturnType => "operacionReturn",
} []);

record!(ModificarViaje "modificarViajeRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    cod_remito: i64 => "codRemito",
    viaje: ViajeType => "viaje",
} []);

record!(ModificarViajeResponse "modificarViajeResponse" [] {
    operacion_return: OperacionReturnType => "operacionReturn",
} []);

record!(InformarContingencia "informarContingenciaRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    cod_remito: i64 => "codRemito",
    contingencia: ContingenciaType => "contingencia",
} []);

record!(InformarContingenciaResponse "informarContingenciaResponse" [] {
    operacion_return: OperacionReturnType => "operacionReturn",
} []);

record!(ConsultarUltimoRemitoEmitido "consultarUltimoRemitoEmitidoRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    tipo_comprobante: i16 => "tipoComprobante",
    punto_emision: i32 => "puntoEmision",
} []);

record!(ConsultarUltimoRemitoEmitidoResponse "consultarUltimoRemitoEmitidoResponse" [] {
    consultar_ultimo_remito_return: ConsultarRemitoReturnType => "consultarUltimoRemitoReturn",
} []);

record!(ConsultarRemitoReturnType "ConsultarRemitoReturnType" [] {
    remito_output: Option<RemitoOutputType> => "remitoOutput",
    evento: Option<CodigoDescripcionType> => "evento",
    array_observaciones: Option<ArrayCodigosDescripcionesType> => "arrayObservaciones",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarRemito "consultarRemitoRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    cod_remito: Option<i64> => "codRemito",
    id_req_cliente: Option<i64> => "idReqCliente",
    tipo_comprobante: Option<i16> => "tipoComprobante",
    punto_emision: Option<i32> => "puntoEmision",
    nro_comprobante: Option<i64> => "nroComprobante",
    cuit_emisor: Option<i64> => "cuitEmisor",
} []);

record!(ConsultarRemitoResponse "consultarRemitoResponse" [] {
    consultar_remito_return: ConsultarRemitoReturnType => "consultarRemitoReturn",
} []);

record!(ConsultarTiposComprobante "consultarTiposComprobanteRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposComprobanteResponse "consultarTiposComprobanteResponse" [] {
    codigo_descripcion_return: ConsultarCodigoDescripcionReturnType => "codigoDescripcionReturn",
} []);

record!(ConsultarCodigoDescripcionReturnType "ConsultarCodigoDescripcionReturnType" [] {
    array_codigo_descripcion: Option<ArrayCodigosDescripcionesType> => "arrayCodigoDescripcion",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
} []);

record!(ConsultarTiposEstado "consultarTiposEstadoRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposEstadoResponse "consultarTiposEstadoResponse" [] {
    codigo_descripcion_return: ConsultarCodigoDescripcionStringReturnType => "codigoDescripcionReturn",
} []);

record!(ConsultarCodigoDescripcionStringReturnType "ConsultarCodigoDescripcionStringReturnType" [] {
    array_codigo_descripcion: Option<ArrayCodigosDescripcionesStringType> => "arrayCodigoDescripcion",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
} []);

record!(ConsultarTiposContingencia "consultarTiposContingenciaRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposContingenciaResponse "consultarTiposContingenciaResponse" [] {
    codigo_descripcion_return: ConsultarCodigoDescripcionReturnType => "codigoDescripcionReturn",
} []);

record!(ConsultarCodigosDomicilio "consultarCodigosDomicilioRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    cuit_titular_domicilio: i64 => "cuitTitularDomicilio",
} []);

record!(ConsultarCodigosDomicilioResponse "consultarCodigosDomicilioResponse" [] {
    consultar_codigos_domicilio_return: ConsultarCodigosDomicilioReturnType => "consultarCodigosDomicilioReturn",
} []);

record!(ConsultarCodigosDomicilioReturnType "ConsultarCodigosDomicilioReturnType" [] {
    array_domicilios: Option<ArrayCodigosDescripcionesType> => "arrayDomicilios",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarPuntosEmision "consultarPuntosEmisionRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarPuntosEmisionResponse "consultarPuntosEmisionResponse" [] {
    consultar_puntos_emision_return: ConsultarPuntosEmisionReturnType => "consultarPuntosEmisionReturn",
} []);

record!(ConsultarPuntosEmisionReturnType "ConsultarPuntosEmisionReturnType" [] {
    array_puntos_emision: Option<ArrayCodigosDescripcionesType> => "arrayPuntosEmision",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarTiposMercaderia "consultarTiposMercaderiaRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposMercaderiaResponse "consultarTiposMercaderiaResponse" [] {
    codigo_descripcion_return: ConsultarCodigoDescripcionReturnType => "codigoDescripcionReturn",
} []);

record!(ConsultarUnidadesVenta "consultarUnidadesVentaRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarUnidadesVentaResponse "consultarUnidadesVentaResponse" [] {
    codigo_descripcion_return: ConsultarCodigoDescripcionReturnType => "codigoDescripcionReturn",
} []);

record!(ConsultarTiposEmbalaje "consultarTiposEmbalajeRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposEmbalajeResponse "consultarTiposEmbalajeResponse" [] {
    codigo_descripcion_return: ConsultarCodigoDescripcionReturnType => "codigoDescripcionReturn",
} []);

record!(ConsultarRemitosEmisor "consultarRemitosEmisorRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    rango_fecha: RangoFechasType => "rangoFecha",
    pto_emision: i32 => "ptoEmision",
    tipo_comprobante: Option<i16> => "tipoComprobante",
    estado: Option<String> => "estado",
    nro_pagina: Option<i16> => "nroPagina",
} []);

record!(RangoFechasType "RangoFechasType" [] {
    fecha_desde: String => "fechaDesde",
    fecha_hasta: String => "fechaHasta",
} []);

record!(ConsultarRemitosEmisorResponse "consultarRemitosEmisorResponse" [] {
    consultar_remitos_return: ConsultarRemitosReturnType => "consultarRemitosReturn",
} []);

record!(ConsultarRemitosReturnType "ConsultarRemitosReturnType" [] {
    array_remitos: Option<ArrayRemitosInfoType> => "arrayRemitos",
    nro_pagina: Option<i16> => "nroPagina",
    hay_mas: Option<String> => "hayMas",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ArrayRemitosInfoType "ArrayRemitosInfoType" [] {
    info_remito: Vec<InfoRemitoType> => "infoRemito",
} [] validate_cardinality {
    occurs(info_remito, 1..);
});

record!(InfoRemitoType "InfoRemitoType" [] {
    cuit_emisor: i64 => "cuitEmisor",
    cod_remito: i64 => "codRemito",
    punto_emision: i32 => "puntoEmision",
    tipo_cmp: i16 => "tipoCmp",
    nro_remito: Option<i64> => "nroRemito",
    id_req_cliente: Option<i64> => "idReqCliente",
    estado_actual: String => "estadoActual",
    fecha_oper: Option<String> => "fechaOper",
} []);

record!(ConsultarRemitosAutorizador "consultarRemitosAutorizadorRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    rol_autorizador: String => "rolAutorizador",
    estado_autorizacion: String => "estadoAutorizacion",
    rango_fecha: Option<RangoFechasType> => "rangoFecha",
    cuit_emisor: Option<i64> => "cuitEmisor",
    nro_pagina: Option<i16> => "nroPagina",
} []);

record!(ConsultarRemitosAutorizadorResponse "consultarRemitosAutorizadorResponse" [] {
    consultar_remitos_return: ConsultarRemitosReturnType => "consultarRemitosReturn",
} []);

record!(ConsultarRemitosReceptor "consultarRemitosReceptorRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    estado_recepcion: String => "estadoRecepcion",
    cuit_emisor: Option<i64> => "cuitEmisor",
    rango_fecha: Option<RangoFechasType> => "rangoFecha",
    nro_pagina: Option<i16> => "nroPagina",
} []);

record!(ConsultarRemitosReceptorResponse "consultarRemitosReceptorResponse" [] {
    consultar_remitos_return: ConsultarRemitosReturnType => "consultarRemitosReturn",
} []);

record!(ConsultarEstadosRemito "consultarEstadosRemitoRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    cod_remito: Option<i64> => "codRemito",
    id_req_cliente: Option<i64> => "idReqCliente",
    tipo_comprobante: Option<i16> => "tipoComprobante",
    punto_emision: Option<i32> => "puntoEmision",
    nro_comprobante: Option<i64> => "nroComprobante",
    cuit_emisor: Option<i64> => "cuitEmisor",
} []);

record!(ConsultarEstadosRemitoResponse "consultarEstadosRemitoResponse" [] {
    estados_remito_return: ConsultarEstadosRemitoReturnType => "estadosRemitoReturn",
} []);

record!(ConsultarEstadosRemitoReturnType "ConsultarEstadosRemitoReturnType" [] {
    cod_remito: Option<i64> => "codRemito",
    array_estados: Option<ArrayInfoEstadosRemitoType> => "arrayEstados",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ArrayInfoEstadosRemitoType "ArrayInfoEstadosRemitoType" [] {
    estados: Vec<InfoEstadoRemitoType> => "estados",
} [] validate_cardinality {
    occurs(estados, 1..);
});

record!(InfoEstadoRemitoType "InfoEstadoRemitoType" [] {
    estado: String => "estado",
    fecha: String => "fecha",
    cuit_usuario: i64 => "cuitUsuario",
    cuit_desc: String => "cuitDesc",
} []);

record!(RegistrarReingreso "registrarReingresoRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    id_req_cliente: i64 => "idReqCliente",
    cod_remito: i64 => "codRemito",
} []);

record!(RegistrarReingresoResponse "registrarReingresoResponse" [] {
    operacion_return: OperacionReturnType => "operacionReturn",
} []);

record!(RegistrarRedestino "registrarRedestinoRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    id_req_cliente: i64 => "idReqCliente",
    cod_remito: i64 => "codRemito",
    cuit_receptor: i64 => "cuitReceptor",
    tipo_dom_receptor: i64 => "tipoDomReceptor",
    cod_dom_receptor: i32 => "codDomReceptor",
    array_redestino_mercaderia: ArrayMercaderiaKgType => "arrayRedestinoMercaderia",
} []);

record!(RegistrarRedestinoResponse "registrarRedestinoResponse" [] {
    registrar_redestino_return: RemitoReturnType => "registrarRedestinoReturn",
} []);

record!(ConsultarPaises "consultarPaisesRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarPaisesResponse "consultarPaisesResponse" [] {
    consultar_codigos_pais_return: ConsultarPaisesReturnType => "consultarCodigosPaisReturn",
} []);

record!(ConsultarPaisesReturnType "ConsultarPaisesReturnType" [] {
    array_paises: Option<ArrayPaisesType> => "arrayPaises",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ArrayPaisesType "ArrayPaisesType" [] {
    pais: Vec<PaisType> => "pais",
} [] validate_cardinality {
    occurs(pais, 1..);
});

record!(PaisType "PaisType" [] {
    codigo: i64 => "codigo",
    cuit: i64 => "cuit",
    nombre: String => "nombre",
    tipo_sujeto: String => "tipoSujeto",
} []);

record!(ConsultarAduanas "consultarAduanasRequest" ["token" => "token", "sign" => "sign", "cuitRepresentada" => "cuit"] {

} []);

record!(ConsultarAduanasResponse "consultarAduanasResponse" [] {
    codigo_descripcion_return: ConsultarCodigoDescripcionReturnType => "codigoDescripcionReturn",
} []);

record!(ConsultarProvincias "consultarProvinciasRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarProvinciasResponse "consultarProvinciasResponse" [] {
    consultar_provincias_return: ConsultarProvinciasReturnType => "consultarProvinciasReturn",
} []);

record!(ConsultarProvinciasReturnType "ConsultarProvinciasReturnType" [] {
    array_provincias: Option<ArrayCodigosDescripcionesStringType> => "arrayProvincias",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
} []);

record!(RegistrarExportacion "registrarExportacionRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    cod_remito: i64 => "codRemito",
    fecha: String => "fecha",
    aceptado: String => "aceptado",
    array_recepcion_mercaderia: Option<ArrayMercaderiaKgType> => "arrayRecepcionMercaderia",
} []);

record!(RegistrarExportacionResponse "registrarExportacionResponse" [] {
    operacion_return: OperacionReturnType => "operacionReturn",
} []);

record!(ConsultarReceptoresValidos "consultarReceptoresValidosRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    array_receptores: ArrayReceptoresType => "arrayReceptores",
} []);

record!(ArrayReceptoresType "ArrayReceptoresType" [] {
    receptores: Vec<ReceptoresType> => "receptores",
} [] validate_cardinality {
    occurs(receptores, 1..);
});

record!(ReceptoresType "ReceptoresType" [] {
    cuit_receptor: i64 => "cuitReceptor",
} []);

record!(ConsultarReceptoresValidosResponse "consultarReceptoresValidosResponse" [] {
    consultar_receptores_validos_return: ConsultarReceptoresValidosReturnType => "consultarReceptoresValidosReturn",
} []);

record!(ConsultarReceptoresValidosReturnType "consultarReceptoresValidosReturnType" [] {
    resultado: String => "resultado",
    array_observaciones: Option<ArrayCodigosDescripcionesType> => "arrayObservaciones",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

operation!(Dummy => DummyResponse, "dummy", "", "dummyResponse", "http://ar.gob.afip.wsremharina/RemHarinaService/dummy", false, false);
operation!(GenerarRemito => GenerarRemitoResponse, "generarRemito", "m:generarRemitoRequest", "generarRemitoResponse", "http://ar.gob.afip.wsremharina/RemHarinaService/generarRemito", true, true);
operation!(AutorizarRemito => AutorizarRemitoResponse, "autorizarRemito", "m:autorizarRemitoRequest", "autorizarRemitoResponse", "http://ar.gob.afip.wsremharina/RemHarinaService/autorizarRemito", true, true);
operation!(AnularRemito => AnularRemitoResponse, "anularRemito", "m:anularRemitoRequest", "anularRemitoResponse", "http://ar.gob.afip.wsremharina/RemHarinaService/anularRemito", true, true);
operation!(EmitirRemito => EmitirRemitoResponse, "emitirRemito", "m:emitirRemitoRequest", "emitirRemitoResponse", "http://ar.gob.afip.wsremharina/RemHarinaService/emitirRemito", true, true);
operation!(RegistrarRecepcion => RegistrarRecepcionResponse, "registrarRecepcion", "m:registrarRecepcionRequest", "registrarRecepcionResponse", "http://ar.gob.afip.wsremharina/RemHarinaService/registrarRecepcion", true, true);
operation!(ModificarViaje => ModificarViajeResponse, "modificarViaje", "m:modificarViajeRequest", "modificarViajeResponse", "http://ar.gob.afip.wsremharina/RemHarinaService/modificarViaje", true, true);
operation!(InformarContingencia => InformarContingenciaResponse, "informarContingencia", "m:informarContingenciaRequest", "informarContingenciaResponse", "http://ar.gob.afip.wsremharina/RemHarinaService/informarContingencia", true, true);
operation!(ConsultarUltimoRemitoEmitido => ConsultarUltimoRemitoEmitidoResponse, "consultarUltimoRemitoEmitido", "m:consultarUltimoRemitoEmitidoRequest", "consultarUltimoRemitoEmitidoResponse", "http://ar.gob.afip.wsremharina/RemHarinaService/consultarUltimoRemitoEmitido", true, false);
operation!(ConsultarRemito => ConsultarRemitoResponse, "consultarRemito", "m:consultarRemitoRequest", "consultarRemitoResponse", "http://ar.gob.afip.wsremharina/RemHarinaService/consultarRemito", true, false);
operation!(ConsultarTiposComprobante => ConsultarTiposComprobanteResponse, "consultarTiposComprobante", "m:consultarTiposComprobanteRequest", "consultarTiposComprobanteResponse", "http://ar.gob.afip.wsremharina/RemHarinaService/consultarTiposComprobante", true, false);
operation!(ConsultarTiposEstado => ConsultarTiposEstadoResponse, "consultarTiposEstado", "m:consultarTiposEstadoRequest", "consultarTiposEstadoResponse", "http://ar.gob.afip.wsremharina/RemHarinaService/consultarTiposEstado", true, false);
operation!(ConsultarTiposContingencia => ConsultarTiposContingenciaResponse, "consultarTiposContingencia", "m:consultarTiposContingenciaRequest", "consultarTiposContingenciaResponse", "http://ar.gob.afip.wsremharina/RemHarinaService/consultarTiposContingencia", true, false);
operation!(ConsultarCodigosDomicilio => ConsultarCodigosDomicilioResponse, "consultarCodigosDomicilio", "m:consultarCodigosDomicilioRequest", "consultarCodigosDomicilioResponse", "http://ar.gob.afip.wsremharina/RemHarinaService/consultarCodigosDomicilio", true, false);
operation!(ConsultarPuntosEmision => ConsultarPuntosEmisionResponse, "consultarPuntosEmision", "m:consultarPuntosEmisionRequest", "consultarPuntosEmisionResponse", "http://ar.gob.afip.wsremharina/RemHarinaService/consultarPuntosEmision", true, false);
operation!(ConsultarTiposMercaderia => ConsultarTiposMercaderiaResponse, "consultarTiposMercaderia", "m:consultarTiposMercaderiaRequest", "consultarTiposMercaderiaResponse", "http://ar.gob.afip.wsremharina/RemHarinaService/consultarTiposMercaderia", true, false);
operation!(ConsultarUnidadesVenta => ConsultarUnidadesVentaResponse, "consultarUnidadesVenta", "m:consultarUnidadesVentaRequest", "consultarUnidadesVentaResponse", "http://ar.gob.afip.wsremharina/RemHarinaService/consultarUnidadesVenta", true, false);
operation!(ConsultarTiposEmbalaje => ConsultarTiposEmbalajeResponse, "consultarTiposEmbalaje", "m:consultarTiposEmbalajeRequest", "consultarTiposEmbalajeResponse", "http://ar.gob.afip.wsremharina/RemHarinaService/consultarTiposEmbalaje", true, false);
operation!(ConsultarRemitosEmisor => ConsultarRemitosEmisorResponse, "consultarRemitosEmisor", "m:consultarRemitosEmisorRequest", "consultarRemitosEmisorResponse", "http://ar.gob.afip.wsremharina/RemHarinaService/consultarRemitosEmisor", true, false);
operation!(ConsultarRemitosAutorizador => ConsultarRemitosAutorizadorResponse, "consultarRemitosAutorizador", "m:consultarRemitosAutorizadorRequest", "consultarRemitosAutorizadorResponse", "http://ar.gob.afip.wsremharina/RemHarinaService/consultarRemitosAutorizador", true, false);
operation!(ConsultarRemitosReceptor => ConsultarRemitosReceptorResponse, "consultarRemitosReceptor", "m:consultarRemitosReceptorRequest", "consultarRemitosReceptorResponse", "http://ar.gob.afip.wsremharina/RemHarinaService/consultarRemitosReceptor", true, false);
operation!(ConsultarEstadosRemito => ConsultarEstadosRemitoResponse, "consultarEstadosRemito", "m:consultarEstadosRemitoRequest", "consultarEstadosRemitoResponse", "http://ar.gob.afip.wsremharina/RemHarinaService/consultarEstadosRemito", true, false);
operation!(RegistrarReingreso => RegistrarReingresoResponse, "registrarReingreso", "m:registrarReingresoRequest", "registrarReingresoResponse", "http://ar.gob.afip.wsremharina/RemHarinaService/registrarReingreso", true, true);
operation!(RegistrarRedestino => RegistrarRedestinoResponse, "registrarRedestino", "m:registrarRedestinoRequest", "registrarRedestinoResponse", "http://ar.gob.afip.wsremharina/RemHarinaService/registrarRedestino", true, true);
operation!(ConsultarPaises => ConsultarPaisesResponse, "consultarPaises", "m:consultarPaisesRequest", "consultarPaisesResponse", "http://ar.gob.afip.wsremharina/RemHarinaService/consultarPaises", true, false);
operation!(ConsultarAduanas => ConsultarAduanasResponse, "consultarAduanas", "m:consultarAduanasRequest", "consultarAduanasResponse", "http://ar.gob.afip.wsremharina/RemHarinaService/consultarAduanas", true, false);
operation!(ConsultarProvincias => ConsultarProvinciasResponse, "consultarProvincias", "m:consultarProvinciasRequest", "consultarProvinciasResponse", "http://ar.gob.afip.wsremharina/RemHarinaService/consultarProvincias", true, false);
operation!(RegistrarExportacion => RegistrarExportacionResponse, "registrarExportacion", "m:registrarExportacionRequest", "registrarExportacionResponse", "http://ar.gob.afip.wsremharina/RemHarinaService/registrarExportacion", true, true);
operation!(ConsultarReceptoresValidos => ConsultarReceptoresValidosResponse, "consultarReceptoresValidos", "m:consultarReceptoresValidosRequest", "consultarReceptoresValidosResponse", "http://ar.gob.afip.wsremharina/RemHarinaService/consultarReceptoresValidos", true, false);
