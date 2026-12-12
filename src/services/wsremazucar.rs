//! Typed wsremazucar requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wsremazucar",
    namespace: "http://ar.gob.afip.wsremazucar/RemAzucarService/",
    sandbox: "https://fwshomo.afip.gov.ar/wsremazucar/RemAzucarService",
    production: "https://serviciosjava.afip.gob.ar/wsremazucar/RemAzucarService",
    ticket: "wsremazucar",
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
    es_entrega_mostrador: Option<String> => "esEntregaMostrador",
    punto_emision: i32 => "puntoEmision",
    cuit_titular_mercaderia: Option<i64> => "cuitTitularMercaderia",
    tipo_titular_mercaderia: i32 => "tipoTitularMercaderia",
    numero_maquila: Option<i64> => "numeroMaquila",
    cuit_autorizado_retirar: Option<i64> => "cuitAutorizadoRetirar",
    receptor: ReceptorComplexType => "receptor",
    viaje: Option<ViajeType> => "viaje",
    array_mercaderias: ArrayMercaderiaAltaType => "arrayMercaderias",
    importe_cot: Option<String> => "importeCot",
    comentarios: Option<String> => "comentarios",
} []);

record!(ReceptorComplexType "ReceptorComplexType" [] {
    cuit_pais_receptor: i64 => "cuitPaisReceptor",
    receptor_nacional: Option<ReceptorNacionalComplexType> => "receptorNacional",
    receptor_extranjero: Option<ReceptorExtranjeroComplexType> => "receptorExtranjero",
} [] validate_cardinality {
    choice(receptor_nacional, receptor_extranjero);
});

record!(ReceptorNacionalComplexType "ReceptorNacionalComplexType" [] {
    cuit_receptor: i64 => "cuitReceptor",
    cod_dom_receptor: Option<i32> => "codDomReceptor",
} []);

record!(ReceptorExtranjeroComplexType "ReceptorExtranjeroComplexType" [] {
    denominacion_receptor: String => "denominacionReceptor",
    domicilio_receptor: String => "domicilioReceptor",
    cuit_despachante: i64 => "cuitDespachante",
    codigo_aduana: String => "codigoAduana",
    numero_factura: Option<String> => "numeroFactura",
} []);

record!(ViajeType "ViajeType" [] {
    fecha_inicio_viaje: String => "fechaInicioViaje",
    km_distancia: Option<crate::FixedDecimal> => "kmDistancia",
    tramo: Vec<TramoComplexType> => "tramo",
} [] validate_cardinality {
    occurs(tramo, 1..);
});

record!(TramoComplexType "TramoComplexType" [] {
    ferroviario: Option<FerroviarioType> => "ferroviario",
    automotor: Option<AutomotorType> => "automotor",
    ducto: Option<String> => "ducto",
} [] validate_cardinality {
    choice(ferroviario, automotor, ducto);
});

record!(FerroviarioType "FerroviarioType" [] {
    red_operativa: String => "redOperativa",
    cuit_operador: i64 => "cuitOperador",
    numero_locomotora: String => "numeroLocomotora",
} []);

record!(AutomotorType "AutomotorType" [] {
    cod_pais_transportista: i32 => "codPaisTransportista",
    transporte_nacional: Option<TransporteNacionalComplexType> => "transporteNacional",
    transporte_extranjero: Option<TransporteExtranjeroComplexType> => "transporteExtranjero",
    dominio_vehiculo: String => "dominioVehiculo",
    dominio_acoplado: Option<String> => "dominioAcoplado",
} [] validate_cardinality {
    choice(transporte_nacional, transporte_extranjero);
});

record!(TransporteNacionalComplexType "TransporteNacionalComplexType" [] {
    cuit_transportista: i64 => "cuitTransportista",
    cuit_conductor: i64 => "cuitConductor",
} []);

record!(TransporteExtranjeroComplexType "TransporteExtranjeroComplexType" [] {
    denom_transportista: String => "denomTransportista",
    id_impositivo: String => "idImpositivo",
    cedula_conductor: String => "cedulaConductor",
    nombre_conductor: String => "nombreConductor",
    apellido_conductor: String => "apellidoConductor",
} []);

record!(ArrayMercaderiaAltaType "ArrayMercaderiaAltaType" [] {
    mercaderia: Vec<MercaderiaAltaType> => "mercaderia",
} [] validate_cardinality {
    occurs(mercaderia, 1..);
});

record!(MercaderiaAltaType "MercaderiaAltaType" [] {
    orden: i32 => "orden",
    anio_zafra: i32 => "anioZafra",
    cantidad: i32 => "cantidad",
    tipo_producto: String => "tipoProducto",
    unidad_medida: String => "unidadMedida",
    tipo_embalaje: String => "tipoEmbalaje",
} []);

record!(GenerarRemitoResponse "generarRemitoResponse" [] {
    generar_remito_return: RemitoReturnType => "generarRemitoReturn",
} []);

record!(RemitoReturnType "RemitoReturnType" [] {
    resultado: String => "resultado",
    remito_datos_autorizacion: Option<RemitoDatosAutorizacionType> => "remitoDatosAutorizacion",
    array_observaciones: Option<ArrayCodigosDescripcionesType> => "arrayObservaciones",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(RemitoDatosAutorizacionType "RemitoDatosAutorizacionType" [] {
    codigo_remito: Option<i64> => "codigoRemito",
    nro_comprobante: Option<i64> => "nroComprobante",
    id_tipo_comprobante: i64 => "idTipoComprobante",
    codigo_autorizacion: Option<i64> => "codigoAutorizacion",
    fecha_emision: Option<String> => "fechaEmision",
    fecha_vencimiento: String => "fechaVencimiento",
    estado: String => "estado",
} []);

record!(ArrayCodigosDescripcionesType "ArrayCodigosDescripcionesType" [] {
    codigo_descripcion: Vec<CodigoDescripcionType> => "codigoDescripcion",
} []);

record!(CodigoDescripcionType "CodigoDescripcionType" [] {
    codigo: i64 => "codigo",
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

record!(EmitirRemito "emitirRemitoRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    emitir_remito: EmitirRemitoType => "emitirRemito",
} []);

record!(EmitirRemitoType "EmitirRemitoType" [] {
    codigo_remito: i64 => "codigoRemito",
    transporte: Option<TransporteType> => "transporte",
    fecha_inicio_viaje: Option<String> => "fechaInicioViaje",
} []);

record!(TransporteType "TransporteType" [] {
    conductor: ConductorRequestType => "conductor",
    dominio_vehiculo: String => "dominioVehiculo",
    dominio_acoplado: Option<String> => "dominioAcoplado",
} []);

record!(ConductorRequestType "ConductorRequestType" [] {
    conductor_nacional: Option<ConductorNacionalRequestType> => "conductorNacional",
    conductor_extranjero: Option<ConductorExtranjeroRequestType> => "conductorExtranjero",
} [] validate_cardinality {
    choice(conductor_nacional, conductor_extranjero);
});

record!(ConductorNacionalRequestType "ConductorNacionalRequestType" [] {
    cuit_conductor: i64 => "cuitConductor",
} []);

record!(ConductorExtranjeroRequestType "ConductorExtranjeroRequestType" [] {
    cedula_conductor: String => "cedulaConductor",
    nombre_conductor: String => "nombreConductor",
    apellido_conductor: String => "apellidoConductor",
} []);

record!(EmitirRemitoResponse "emitirRemitoResponse" [] {
    emitir_remito_return: RemitoReturnType => "emitirRemitoReturn",
} []);

record!(AutorizarRemitoTitular "autorizarRemitoTitularRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    autorizar_remito_titular: AutorizarRemitoTitularType => "autorizarRemitoTitular",
} []);

record!(AutorizarRemitoTitularType "AutorizarRemitoTitularType" [] {
    codigo_remito: i64 => "codigoRemito",
    autorizar: String => "autorizar",
} []);

record!(AutorizarRemitoTitularResponse "autorizarRemitoTitularResponse" [] {
    autorizar_remito_return: AutorizarRemitoReturnType => "autorizarRemitoReturn",
} []);

record!(AutorizarRemitoReturnType "AutorizarRemitoReturnType" [] {
    resultado: String => "resultado",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConfirmarRecepcionMercaderia "confirmarRecepcionMercaderiaRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    codigo_remito: i64 => "codigoRemito",
    array_mercaderia_recibida: Option<ArrayMercaderiaRecibidaType> => "arrayMercaderiaRecibida",
    acepta_recepcion: String => "aceptaRecepcion",
    observacion: Option<String> => "observacion",
} []);

record!(ArrayMercaderiaRecibidaType "ArrayMercaderiaRecibidaType" [] {
    mercaderia: Vec<MercaderiaOrdenCantidadType> => "mercaderia",
} [] validate_cardinality {
    occurs(mercaderia, 1..);
});

record!(MercaderiaOrdenCantidadType "MercaderiaOrdenCantidadType" [] {
    orden: i32 => "orden",
    cantidad: i64 => "cantidad",
} []);

record!(ConfirmarRecepcionMercaderiaResponse "confirmarRecepcionMercaderiaResponse" [] {
    confirmar_recepcion_mercaderia_return: ConfirmarRecepcionMercaderiaReturnType => "confirmarRecepcionMercaderiaReturn",
} []);

record!(ConfirmarRecepcionMercaderiaReturnType "ConfirmarRecepcionMercaderiaReturnType" [] {
    resultado: String => "resultado",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ModificarConductor "modificarConductorRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    modificar_conductor: ModificarConductorType => "modificarConductor",
} []);

record!(ModificarConductorType "ModificarConductorType" [] {
    cod_remito: i64 => "codRemito",
    conductor: ConductorRequestType => "conductor",
    dominio_vehiculo: Option<String> => "dominioVehiculo",
    dominio_acoplado: Option<String> => "dominioAcoplado",
} []);

record!(ModificarConductorResponse "modificarConductorResponse" [] {
    modificar_conductor_return: ModificarConductorReturnType => "modificarConductorReturn",
} []);

record!(ModificarConductorReturnType "ModificarConductorReturnType" [] {
    resultado: String => "resultado",
    array_observaciones: Option<ArrayCodigosDescripcionesType> => "arrayObservaciones",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(InformarContingencia "informarContingenciaRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    informar_contingencia: InformarContingenciaType => "informarContingencia",
} []);

record!(InformarContingenciaType "InformarContingenciaType" [] {
    codigo_remito: i64 => "codigoRemito",
    tipo_contingencia: i32 => "tipoContingencia",
    array_mercaderia_perdida: Option<ArrayMercaderiaContingencia> => "arrayMercaderiaPerdida",
    observaciones: String => "observaciones",
} []);

record!(ArrayMercaderiaContingencia "ArrayMercaderiaContingencia" [] {
    mercaderia: Vec<MercaderiaOrdenCantidadType> => "mercaderia",
} [] validate_cardinality {
    occurs(mercaderia, 1..);
});

record!(InformarContingenciaResponse "informarContingenciaResponse" [] {
    informar_contingencia_return: InformarContingenciaReturnType => "informarContingenciaReturn",
} []);

record!(InformarContingenciaReturnType "InformarContingenciaReturnType" [] {
    resultado: String => "resultado",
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

record!(ConsultarRemitoReturnType "ConsultarRemitoReturnType" [] {
    resultado: String => "resultado",
    remito: Option<RemitoOutputType> => "remito",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(RemitoOutputType "RemitoOutputType" [] {
    cod_remito: i64 => "codRemito",
    id_request: Option<i64> => "idRequest",
    estado: String => "estado",
    cuit_emisor: i64 => "cuitEmisor",
    es_entrega_mostrador: Option<String> => "esEntregaMostrador",
    punto_emision: i32 => "puntoEmision",
    cuit_titular_mercaderia: Option<i64> => "cuitTitularMercaderia",
    tipo_titular_mercaderia: i32 => "tipoTitularMercaderia",
    numero_maquila: Option<i64> => "numeroMaquila",
    cuit_productor_contrato: Option<i64> => "cuitProductorContrato",
    cuit_autorizado_retirar: Option<i64> => "cuitAutorizadoRetirar",
    receptor: ReceptorComplexType => "receptor",
    viaje: Option<ViajeType> => "viaje",
    array_mercaderias: ArrayMercaderiasType => "arrayMercaderias",
    array_contingencias: Option<ArrayContingenciasType> => "arrayContingencias",
    datos_autorizacion: Option<RemitoAutorizacionType> => "datosAutorizacion",
    importe_cot: Option<String> => "importeCot",
    comentarios: Option<String> => "comentarios",
} []);

record!(ArrayMercaderiasType "ArrayMercaderiasType" [] {
    mercaderia: Vec<MercaderiaType> => "mercaderia",
} [] validate_cardinality {
    occurs(mercaderia, 1..);
});

record!(MercaderiaType "MercaderiaType" [] {
    orden: Option<i32> => "orden",
    anio_zafra: i32 => "anioZafra",
    cantidad_enviada: i32 => "cantidadEnviada",
    cantidad_recibida: Option<i32> => "cantidadRecibida",
    cantidad_perdida: Option<i32> => "cantidadPerdida",
    tipo_producto: String => "tipoProducto",
    unidad_medida: String => "unidadMedida",
    tipo_embalaje: String => "tipoEmbalaje",
} []);

record!(ArrayContingenciasType "ArrayContingenciasType" [] {
    contingencia: Vec<ContingenciaType> => "contingencia",
} [] validate_cardinality {
    occurs(contingencia, 1..);
});

record!(ContingenciaType "ContingenciaType" [] {
    tipo_contingencia: i32 => "tipoContingencia",
    array_mercaderia_perdida: Vec<MercaderiaOrdenCantidadType> => "arrayMercaderiaPerdida",
    observaciones: String => "observaciones",
} []);

record!(RemitoAutorizacionType "RemitoAutorizacionType" [] {
    nro_comprobante: Option<i64> => "nroComprobante",
    id_tipo_comprobante: i64 => "idTipoComprobante",
    codigo_autorizacion: Option<i64> => "codigoAutorizacion",
    fecha_emision: Option<String> => "fechaEmision",
    fecha_vencimiento: String => "fechaVencimiento",
} []);

record!(ConsultarTiposComprobante "consultarTiposComprobanteRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposComprobanteResponse "consultarTiposComprobanteResponse" [] {
    consultar_tipos_comprobante_return: ConsultarTiposComprobanteReturnType => "consultarTiposComprobanteReturn",
} []);

record!(ConsultarTiposComprobanteReturnType "ConsultarTiposComprobanteReturnType" [] {
    array_tipos_comprobante: Option<ArrayCodigosDescripcionesType> => "arrayTiposComprobante",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarTiposEmbalaje "consultarTiposEmbalajeRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposEmbalajeResponse "consultarTiposEmbalajeResponse" [] {
    codigo_descripcion_return: ConsultarCodigoDescripcionReturnType => "codigoDescripcionReturn",
} []);

record!(ConsultarCodigoDescripcionReturnType "ConsultarCodigoDescripcionReturnType" [] {
    array_codigo_descripcion: Option<ArrayCodigosDescripcionesType> => "arrayCodigoDescripcion",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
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

record!(ConsultarTiposEstado "consultarTiposEstadoRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposEstadoResponse "consultarTiposEstadoResponse" [] {
    consultar_tipos_estado_return: Option<ConsultarTiposEstadoReturnType> => "consultarTiposEstadoReturn",
} []);

record!(ConsultarTiposEstadoReturnType "ConsultarTiposEstadoReturnType" [] {
    array_tipos_estado: Option<ArrayCodigosDescripcionesStringType> => "arrayTiposEstado",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConvalidarEmisor "convalidarEmisorRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    convalida_rechazo_receptor: ConvalidaRechazoReceptorType => "convalidaRechazoReceptor",
} []);

record!(ConvalidaRechazoReceptorType "ConvalidaRechazoReceptorType" [] {
    codigo_remito: i64 => "codigoRemito",
    convalida: String => "convalida",
    observaciones: Option<String> => "observaciones",
} []);

record!(ConvalidarEmisorResponse "convalidarEmisorResponse" [] {
    convalidar_emisor_return: ConvalidarEmisorReturnType => "convalidarEmisorReturn",
} []);

record!(ConvalidarEmisorReturnType "ConvalidarEmisorReturnType" [] {
    resultado: String => "resultado",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarUnidadesMedida "consultarUnidadesMedidaRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarUnidadesMedidaResponse "consultarUnidadesMedidaResponse" [] {
    codigo_descripcion_return: ConsultarCodigoDescripcionReturnType => "codigoDescripcionReturn",
} []);

record!(ConsultarTiposMercaderia "consultarTiposMercaderiaRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposMercaderiaResponse "consultarTiposMercaderiaResponse" [] {
    codigo_descripcion_return: ConsultarCodigoDescripcionReturnType => "codigoDescripcionReturn",
} []);

record!(ConsultarRemitosEmisor "consultarRemitosEmisorRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    fecha_desde: String => "fechaDesde",
    fecha_hasta: String => "fechaHasta",
    estado: Option<String> => "estado",
    cuit_titular: Option<i64> => "cuitTitular",
    cuit_receptor: Option<i64> => "cuitReceptor",
    tipo_comprobante: Option<i16> => "tipoComprobante",
    numero_pagina: Option<i16> => "numeroPagina",
} []);

record!(ConsultarRemitosEmisorResponse "consultarRemitosEmisorResponse" [] {
    consultar_remitos_emisor_return: ConsultarRemitosReturnType => "consultarRemitosEmisorReturn",
} []);

record!(ConsultarRemitosReturnType "ConsultarRemitosReturnType" [] {
    resultado: String => "resultado",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
    array_remitos: Option<ArrayItemsRemitoType> => "arrayRemitos",
    numero_pagina: i16 => "numeroPagina",
    max_paginas: i16 => "maxPaginas",
    max_registros: i64 => "maxRegistros",
} []);

record!(ArrayItemsRemitoType "ArrayItemsRemitoType" [] {
    remito: Vec<RemitoItemReturnType> => "remito",
} [] validate_cardinality {
    occurs(remito, 1..);
});

record!(RemitoItemReturnType "RemitoItemReturnType" [] {
    codigo_remito: i64 => "codigoRemito",
    estado_remito: String => "estadoRemito",
    punto_emision: i32 => "puntoEmision",
    cuit_receptor: Option<i64> => "cuitReceptor",
    cuit_titular_mercaderia: Option<i64> => "cuitTitularMercaderia",
    id_tipo_comprobante: i64 => "idTipoComprobante",
} []);

record!(ConsultarRemitosTitular "consultarRemitosTitularRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    fecha_desde: String => "fechaDesde",
    fecha_hasta: String => "fechaHasta",
    estado: Option<String> => "estado",
    cuit_emisor: Option<i64> => "cuitEmisor",
    cuit_receptor: Option<i64> => "cuitReceptor",
    tipo_comprobante: Option<i16> => "tipoComprobante",
    numero_pagina: Option<i16> => "numeroPagina",
} []);

record!(ConsultarRemitosTitularResponse "consultarRemitosTitularResponse" [] {
    consultar_remitos_titular_return: ConsultarRemitosReturnType => "consultarRemitosTitularReturn",
} []);

record!(ConsultarRemitosReceptor "consultarRemitosReceptorRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    fecha_desde: String => "fechaDesde",
    fecha_hasta: String => "fechaHasta",
    estado: Option<String> => "estado",
    cuit_emisor: Option<i64> => "cuitEmisor",
    tipo_comprobante: Option<i16> => "tipoComprobante",
    numero_pagina: Option<i16> => "numeroPagina",
} []);

record!(ConsultarRemitosReceptorResponse "consultarRemitosReceptorResponse" [] {
    consultar_remitos_receptor_return: ConsultarRemitosReturnType => "consultarRemitosReceptorReturn",
} []);

record!(ConsultarTiposContingencia "consultarTiposContingenciaRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposContingenciaResponse "consultarTiposContingenciaResponse" [] {
    codigo_descripcion_return: ConsultarCodigoDescripcionReturnType => "codigoDescripcionReturn",
} []);

record!(ConsultarTiposTitular "consultarTiposTitularRequest" ["token" => "token", "sign" => "sign", "cuitRepresentada" => "cuit"] {

} []);

record!(ConsultarTiposTitularResponse "consultarTiposTitularResponse" [] {
    codigo_descripcion_return: ConsultarCodigoDescripcionReturnType => "codigoDescripcionReturn",
} []);

record!(ConsultarEstadosRemito "consultarEstadosRemitoRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    cod_remito: i64 => "codRemito",
} []);

record!(ConsultarEstadosRemitoResponse "consultarEstadosRemitoResponse" [] {
    consultar_estados_remito_return: ConsultarEstadosRemitoReturnType => "consultarEstadosRemitoReturn",
} []);

record!(ConsultarEstadosRemitoReturnType "ConsultarEstadosRemitoReturnType" [] {
    array_estados_remito: ArrayHistorialRemitoType => "arrayEstadosRemito",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
} []);

record!(ArrayHistorialRemitoType "ArrayHistorialRemitoType" [] {
    historial_acciones: Vec<HistorialRemitoType> => "historialAcciones",
} []);

record!(HistorialRemitoType "HistorialRemitoType" [] {
    fecha: String => "fecha",
    estado: String => "estado",
    activo: String => "activo",
} []);

record!(CorregirConvalidacionEmisor "CorregirConvalidacionEmisorRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    cod_remito: i64 => "codRemito",
} []);

record!(CorregirConvalidacionEmisorResponse "corregirConvalidacionEmisorResponse" [] {
    convalidar_emisor_return: ConvalidarEmisorReturnType => "convalidarEmisorReturn",
} []);

record!(ConfirmarExportacionMercaderia "confirmarExportacionMercaderiaRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    codigo_remito: i64 => "codigoRemito",
    array_mercaderia_recibida: Option<ArrayMercaderiaRecibidaType> => "arrayMercaderiaRecibida",
    acepta_recepcion: String => "aceptaRecepcion",
    numero_despacho: Option<String> => "numeroDespacho",
    observacion: Option<String> => "observacion",
} []);

record!(ConfirmarExportacionMercaderiaResponse "confirmarExportacionMercaderiaResponse" [] {
    confirmar_recepcion_mercaderia_return: ConfirmarRecepcionMercaderiaReturnType => "confirmarRecepcionMercaderiaReturn",
} []);

record!(ConsultarAduanas "consultarAduanasRequest" ["token" => "token", "sign" => "sign", "cuitRepresentada" => "cuit"] {

} []);

record!(ConsultarAduanasResponse "consultarAduanasResponse" [] {
    codigo_descripcion_return: ConsultarCodigoDescripcionReturnType => "codigoDescripcionReturn",
} []);

record!(ConsultarRedesOperativasTrenes "consultarRedesOperativasTrenesRequest" ["token" => "token", "sign" => "sign", "cuitRepresentada" => "cuit"] {

} []);

record!(ConsultarRedesOperativasTrenesResponse "consultarRedesOperativasTrenesResponse" [] {
    codigo_descripcion_return: ConsultarCodigoDescripcionReturnType2 => "codigoDescripcionReturn",
} []);

record!(ConsultarCodigoDescripcionReturnType2 "ConsultarCodigoDescripcionReturnType2" [] {
    array_codigo_descripcion: Option<ArrayCodigosDescripcionesStringType> => "arrayCodigoDescripcion",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
} []);

operation!(Dummy => DummyResponse, "dummy", "", "dummyResponse", "http://ar.gob.afip.wsremazucar/RemAzucarService/dummy", false, false);
operation!(GenerarRemito => GenerarRemitoResponse, "generarRemito", "m:generarRemitoRequest", "generarRemitoResponse", "http://ar.gob.afip.wsremazucar/RemAzucarService/generarRemito", true, true);
operation!(EmitirRemito => EmitirRemitoResponse, "emitirRemito", "m:emitirRemitoRequest", "emitirRemitoResponse", "http://ar.gob.afip.wsremazucar/RemAzucarService/emitirRemito", true, true);
operation!(AutorizarRemitoTitular => AutorizarRemitoTitularResponse, "autorizarRemitoTitular", "m:autorizarRemitoTitularRequest", "autorizarRemitoTitularResponse", "http://ar.gob.afip.wsremazucar/RemAzucarService/autorizarRemitoTitular", true, true);
operation!(ConfirmarRecepcionMercaderia => ConfirmarRecepcionMercaderiaResponse, "confirmarRecepcionMercaderia", "m:confirmarRecepcionMercaderiaRequest", "confirmarRecepcionMercaderiaResponse", "http://ar.gob.afip.wsremazucar/RemAzucarService/confirmarRecepcionMercaderia", true, true);
operation!(ModificarConductor => ModificarConductorResponse, "modificarConductor", "m:modificarConductorRequest", "modificarConductorResponse", "http://ar.gob.afip.wsremazucar/RemAzucarService/modificarConductor", true, true);
operation!(InformarContingencia => InformarContingenciaResponse, "informarContingencia", "m:informarContingenciaRequest", "informarContingenciaResponse", "http://ar.gob.afip.wsremazucar/RemAzucarService/informarContingencia", true, true);
operation!(ConsultarRemito => ConsultarRemitoResponse, "consultarRemito", "m:consultarRemitoRequest", "consultarRemitoResponse", "http://ar.gob.afip.wsremazucar/RemAzucarService/consultarRemito", true, false);
operation!(ConsultarTiposComprobante => ConsultarTiposComprobanteResponse, "consultarTiposComprobante", "m:consultarTiposComprobanteRequest", "consultarTiposComprobanteResponse", "http://ar.gob.afip.wsremazucar/RemAzucarService/consultarTiposComprobante", true, false);
operation!(ConsultarTiposEmbalaje => ConsultarTiposEmbalajeResponse, "consultarTiposEmbalaje", "m:consultarTiposEmbalajeRequest", "consultarTiposEmbalajeResponse", "http://ar.gob.afip.wsremazucar/RemAzucarService/consultarTiposEmbalaje", true, false);
operation!(ConsultarCodigosDomicilio => ConsultarCodigosDomicilioResponse, "consultarCodigosDomicilio", "m:consultarCodigosDomicilioRequest", "consultarCodigosDomicilioResponse", "http://ar.gob.afip.wsremazucar/RemAzucarService/consultarCodigosDomicilio", true, false);
operation!(ConsultarPaises => ConsultarPaisesResponse, "consultarPaises", "m:consultarPaisesRequest", "consultarPaisesResponse", "http://ar.gob.afip.wsremazucar/RemAzucarService/consultarPaises", true, false);
operation!(ConsultarPuntosEmision => ConsultarPuntosEmisionResponse, "consultarPuntosEmision", "m:consultarPuntosEmisionRequest", "consultarPuntosEmisionResponse", "http://ar.gob.afip.wsremazucar/RemAzucarService/consultarPuntosEmision", true, false);
operation!(ConsultarTiposEstado => ConsultarTiposEstadoResponse, "consultarTiposEstado", "m:consultarTiposEstadoRequest", "consultarTiposEstadoResponse", "http://ar.gob.afip.wsremazucar/RemAzucarService/consultarTiposEstado", true, false);
operation!(ConvalidarEmisor => ConvalidarEmisorResponse, "convalidarEmisor", "m:convalidarEmisorRequest", "convalidarEmisorResponse", "http://ar.gob.afip.wsremazucar/RemAzucarService/convalidarEmisor", true, true);
operation!(ConsultarUnidadesMedida => ConsultarUnidadesMedidaResponse, "consultarUnidadesMedida", "m:consultarUnidadesMedidaRequest", "consultarUnidadesMedidaResponse", "http://ar.gob.afip.wsremazucar/RemAzucarService/consultarUnidadesMedida", true, false);
operation!(ConsultarTiposMercaderia => ConsultarTiposMercaderiaResponse, "consultarTiposMercaderia", "m:consultarTiposMercaderiaRequest", "consultarTiposMercaderiaResponse", "http://ar.gob.afip.wsremazucar/RemAzucarService/consultarTiposMercaderia", true, false);
operation!(ConsultarRemitosEmisor => ConsultarRemitosEmisorResponse, "consultarRemitosEmisor", "m:consultarRemitosEmisorRequest", "consultarRemitosEmisorResponse", "http://ar.gob.afip.wsremazucar/RemAzucarService/consultarRemitosEmisor", true, false);
operation!(ConsultarRemitosTitular => ConsultarRemitosTitularResponse, "consultarRemitosTitular", "m:consultarRemitosTitularRequest", "consultarRemitosTitularResponse", "http://ar.gob.afip.wsremazucar/RemAzucarService/consultarRemitosTitular", true, false);
operation!(ConsultarRemitosReceptor => ConsultarRemitosReceptorResponse, "consultarRemitosReceptor", "m:consultarRemitosReceptorRequest", "consultarRemitosReceptorResponse", "http://ar.gob.afip.wsremazucar/RemAzucarService/consultarRemitosReceptor", true, false);
operation!(ConsultarTiposContingencia => ConsultarTiposContingenciaResponse, "consultarTiposContingencia", "m:consultarTiposContingenciaRequest", "consultarTiposContingenciaResponse", "http://ar.gob.afip.wsremazucar/RemAzucarService/consultarTiposContingencia", true, false);
operation!(ConsultarTiposTitular => ConsultarTiposTitularResponse, "consultarTiposTitular", "m:consultarTiposTitularRequest", "consultarTiposTitularResponse", "http://ar.gob.afip.wsremazucar/RemAzucarService/consultarTiposTitular", true, false);
operation!(ConsultarEstadosRemito => ConsultarEstadosRemitoResponse, "consultarEstadosRemito", "m:consultarEstadosRemitoRequest", "consultarEstadosRemitoResponse", "http://ar.gob.afip.wsremazucar/RemAzucarService/consultarEstadosRemito", true, false);
operation!(CorregirConvalidacionEmisor => CorregirConvalidacionEmisorResponse, "corregirConvalidacionEmisor", "m:CorregirConvalidacionEmisorRequest", "corregirConvalidacionEmisorResponse", "http://ar.gob.afip.wsremazucar/RemAzucarService/corregirConvalidacionEmisor", true, true);
operation!(ConfirmarExportacionMercaderia => ConfirmarExportacionMercaderiaResponse, "confirmarExportacionMercaderia", "m:confirmarExportacionMercaderiaRequest", "confirmarExportacionMercaderiaResponse", "http://ar.gob.afip.wsremazucar/RemAzucarService/confirmarExportacionMercaderia", true, true);
operation!(ConsultarAduanas => ConsultarAduanasResponse, "consultarAduanas", "m:consultarAduanasRequest", "consultarAduanasResponse", "http://ar.gob.afip.wsremazucar/RemAzucarService/consultarAduanas", true, false);
operation!(ConsultarRedesOperativasTrenes => ConsultarRedesOperativasTrenesResponse, "consultarRedesOperativasTrenes", "m:consultarRedesOperativasTrenesRequest", "consultarRedesOperativasTrenesResponse", "http://ar.gob.afip.wsremazucar/RemAzucarService/consultarRedesOperativasTrenes", true, false);
