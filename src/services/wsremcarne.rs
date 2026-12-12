//! Typed wsremcarne requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wsremcarne",
    namespace: "http://ar.gob.afip.wsremcarne/RemCarneService/",
    sandbox: "https://fwshomo.afip.gov.ar/wsremcarne/RemCarneService",
    production: "https://serviciosjava.afip.gob.ar/wsremcarne/RemCarneService",
    ticket: "wsremcarne",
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
    id_req: i64 => "idReq",
    remito: RemitoType => "remito",
} []);

record!(RemitoType "RemitoType" [] {
    cod_remito: Option<i64> => "codRemito",
    tipo_comprobante: i16 => "tipoComprobante",
    tipo_movimiento: String => "tipoMovimiento",
    categoria_emisor: Option<i16> => "categoriaEmisor",
    punto_emision: Option<i32> => "puntoEmision",
    cuit_titular_mercaderia: Option<i64> => "cuitTitularMercaderia",
    cuit_depositario: Option<i64> => "cuitDepositario",
    tipo_receptor: Option<String> => "tipoReceptor",
    categoria_receptor: Option<i16> => "categoriaReceptor",
    cuit_receptor: Option<i64> => "cuitReceptor",
    cod_dom_origen: Option<i32> => "codDomOrigen",
    cod_dom_destino: Option<i32> => "codDomDestino",
    viaje: Option<ViajeType> => "viaje",
    array_mercaderias: ArrayMercaderiasType => "arrayMercaderias",
    estado: Option<String> => "estado",
    datos_emision: Option<DatosEmisionType> => "datosEmision",
    cod_rem_redestinado: Option<i64> => "codRemRedestinado",
    array_contingencias: Option<ArrayContingenciasType> => "arrayContingencias",
} []);

record!(ViajeType "ViajeType" [] {
    cuit_transportista: Option<i64> => "cuitTransportista",
    cuit_conductor: Option<i64> => "cuitConductor",
    fecha_inicio_viaje: String => "fechaInicioViaje",
    distancia_km: crate::FixedDecimal => "distanciaKm",
    vehiculo: Option<VehiculoType> => "vehiculo",
} []);

record!(VehiculoType "VehiculoType" [] {
    dominio_vehiculo: String => "dominioVehiculo",
    dominio_acoplado: Option<String> => "dominioAcoplado",
} []);

record!(ArrayMercaderiasType "ArrayMercaderiasType" [] {
    mercaderia: Vec<MercaderiaType> => "mercaderia",
} [] validate_cardinality {
    occurs(mercaderia, 1..);
});

record!(MercaderiaType "MercaderiaType" [] {
    orden: i32 => "orden",
    cod_tipo_prod: String => "codTipoProd",
    tropa: Option<i64> => "tropa",
    kilos: Option<crate::FixedDecimal> => "kilos",
    unidades: Option<crate::FixedDecimal> => "unidades",
    kilos_rec: Option<crate::FixedDecimal> => "kilosRec",
    unidades_rec: Option<crate::FixedDecimal> => "unidadesRec",
} []);

record!(DatosEmisionType "DatosEmisionType" [] {
    nro_remito: i64 => "nroRemito",
    cod_autorizacion: i64 => "codAutorizacion",
    fecha_emision: String => "fechaEmision",
    fecha_vencimiento: String => "fechaVencimiento",
} []);

record!(ArrayContingenciasType "ArrayContingenciasType" [] {
    contingencia: Vec<ContingenciaType> => "contingencia",
} [] validate_cardinality {
    occurs(contingencia, 1..);
});

record!(ContingenciaType "ContingenciaType" [] {
    tipo_contingencia: i64 => "tipoContingencia",
    observacion: Option<String> => "observacion",
} []);

record!(GenerarRemitoResponse "generarRemitoResponse" [] {
    generar_remito_return: RemitoReturnType => "generarRemitoReturn",
} []);

record!(RemitoReturnType "RemitoReturnType" [] {
    cod_remito: Option<i64> => "codRemito",
    tipo_comprobante: Option<i16> => "tipoComprobante",
    punto_emision: Option<i32> => "puntoEmision",
    datos_emision: Option<DatosEmisionType> => "datosEmision",
    estado: Option<String> => "estado",
    qr: Option<String> => "qr",
    resultado: String => "resultado",
    evento: Option<CodigoDescripcionType> => "evento",
    array_resultado_receptores_validos: Option<ArrayCodigosDescripcionesType> => "arrayResultadoReceptoresValidos",
    array_observaciones: Option<ArrayCodigosDescripcionesType> => "arrayObservaciones",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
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
    autorizar_remito_return: AutorizarRemitoReturnType => "autorizarRemitoReturn",
} []);

record!(AutorizarRemitoReturnType "AutorizarRemitoReturnType" [] {
    cod_remito: i64 => "codRemito",
    resultado: String => "resultado",
    evento: Option<CodigoDescripcionType> => "evento",
    array_observaciones: Option<ArrayCodigosDescripcionesType> => "arrayObservaciones",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(AnularRemito "anularRemitoRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    cod_remito: i64 => "codRemito",
} []);

record!(AnularRemitoResponse "anularRemitoResponse" [] {
    anular_remito_return: AnularRemitoReturnType => "anularRemitoReturn",
} []);

record!(AnularRemitoReturnType "AnularRemitoReturnType" [] {
    cod_remito: i64 => "codRemito",
    resultado: String => "resultado",
    evento: Option<CodigoDescripcionType> => "evento",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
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
    estado: String => "estado",
    array_recepcion_mercaderia: Option<ArrayRecepcionMercaderiaType> => "arrayRecepcionMercaderia",
    categoria_receptor: i16 => "categoriaReceptor",
} []);

record!(ArrayRecepcionMercaderiaType "ArrayRecepcionMercaderiaType" [] {
    recepcion_mercaderia: Vec<RecepcionMercaderiaType> => "recepcionMercaderia",
} [] validate_cardinality {
    occurs(recepcion_mercaderia, 1..);
});

record!(RecepcionMercaderiaType "RecepcionMercaderiaType" [] {
    orden: i32 => "orden",
    kilos: crate::FixedDecimal => "kilos",
    unidades: crate::FixedDecimal => "unidades",
} []);

record!(RegistrarRecepcionResponse "registrarRecepcionResponse" [] {
    registrar_recepcion_return: RegistrarRecepcionReturnType => "registrarRecepcionReturn",
} []);

record!(RegistrarRecepcionReturnType "RegistrarRecepcionReturnType" [] {
    cod_remito: i64 => "codRemito",
    resultado: String => "resultado",
    evento: Option<CodigoDescripcionType> => "evento",
    array_observaciones: Option<ArrayCodigosDescripcionesType> => "arrayObservaciones",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ModificarViaje "modificarViajeRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    cod_remito: i64 => "codRemito",
    cuit_transportista: i64 => "cuitTransportista",
    cuit_conductor: Option<i64> => "cuitConductor",
    vehiculo: VehiculoType => "vehiculo",
} []);

record!(ModificarViajeResponse "modificarViajeResponse" [] {
    modificar_viaje_return: ModificarViajeReturnType => "modificarViajeReturn",
} []);

record!(ModificarViajeReturnType "ModificarViajeReturnType" [] {
    cod_remito: i64 => "codRemito",
    resultado: String => "resultado",
    evento: Option<CodigoDescripcionType> => "evento",
    array_observaciones: Option<ArrayCodigosDescripcionesType> => "arrayObservaciones",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(InformarContingencia "informarContingenciaRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    cod_remito: i64 => "codRemito",
    contingencia: ContingenciaType => "contingencia",
} []);

record!(InformarContingenciaResponse "informarContingenciaResponse" [] {
    informar_contingencia_return: InformarContingenciaReturnType => "informarContingenciaReturn",
} []);

record!(InformarContingenciaReturnType "InformarContingenciaReturnType" [] {
    cod_remito: i64 => "codRemito",
    resultado: String => "resultado",
    evento: Option<CodigoDescripcionType> => "evento",
    array_observaciones: Option<ArrayCodigosDescripcionesType> => "arrayObservaciones",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarUltimoRemitoEmitido "consultarUltimoRemitoEmitidoRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    tipo_comprobante: i16 => "tipoComprobante",
    punto_emision: i32 => "puntoEmision",
} []);

record!(ConsultarUltimoRemitoEmitidoResponse "consultarUltimoRemitoEmitidoResponse" [] {
    consultar_ultimo_remito_return: ConsultarRemitoReturnType => "consultarUltimoRemitoReturn",
} []);

record!(ConsultarRemitoReturnType "ConsultarRemitoReturnType" [] {
    id_req: Option<i64> => "idReq",
    remito: Option<RemitoType> => "remito",
    qr: Option<String> => "qr",
    evento: Option<CodigoDescripcionType> => "evento",
    array_observaciones: Option<ArrayCodigosDescripcionesType> => "arrayObservaciones",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarRemito "consultarRemitoRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    cod_remito: Option<i64> => "codRemito",
    id_req: Option<i64> => "idReq",
    cuit_emisor: Option<i64> => "cuitEmisor",
    tipo_comprobante: Option<i16> => "tipoComprobante",
    punto_emision: Option<i32> => "puntoEmision",
    nro_comprobante: Option<i64> => "nroComprobante",
} []);

record!(ConsultarRemitoResponse "consultarRemitoResponse" [] {
    consultar_remito_return: ConsultarRemitoReturnType => "consultarRemitoReturn",
} []);

record!(ConsultarTiposComprobante "consultarTiposComprobanteRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposComprobanteResponse "consultarTiposComprobanteResponse" [] {
    consultar_tipos_comprobante_return: ConsultarTiposComprobanteReturnType => "consultarTiposComprobanteReturn",
} []);

record!(ConsultarTiposComprobanteReturnType "ConsultarTiposComprobanteReturnType" [] {
    array_tipos_comprobante: Option<ArrayCodigosDescripcionesType> => "arrayTiposComprobante",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarTiposEstado "consultarTiposEstadoRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposEstadoResponse "consultarTiposEstadoResponse" [] {
    consultar_tipos_estado_return: Option<ConsultarTiposEstadoReturnType> => "consultarTiposEstadoReturn",
} []);

record!(ConsultarTiposEstadoReturnType "ConsultarTiposEstadoReturnType" [] {
    array_tipos_estado: Option<ArrayCodigosDescripcionesStringType> => "arrayTiposEstado",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarTiposCategoriaReceptor "consultarTiposCategoriaReceptorRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposCategoriaReceptorResponse "consultarTiposCategoriaReceptorResponse" [] {
    consultar_categorias_receptor_return: ConsultarCategoriasReceptorReturnType => "consultarCategoriasReceptorReturn",
} []);

record!(ConsultarCategoriasReceptorReturnType "ConsultarCategoriasReceptorReturnType" [] {
    array_categorias_receptor: Option<ArrayCodigosDescripcionesStringType> => "arrayCategoriasReceptor",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarTiposCategoriaEmisor "consultarTiposCategoriaEmisorRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposCategoriaEmisorResponse "consultarTiposCategoriaEmisorResponse" [] {
    consultar_categorias_emisor_return: ConsultarCategoriasEmisorReturnType => "consultarCategoriasEmisorReturn",
} []);

record!(ConsultarCategoriasEmisorReturnType "ConsultarCategoriasEmisorReturnType" [] {
    array_categorias_emisor: Option<ArrayCodigosDescripcionesStringType> => "arrayCategoriasEmisor",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarTiposContingencia "consultarTiposContingenciaRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarTiposContingenciaResponse "consultarTiposContingenciaResponse" [] {
    consultar_tipos_contingencia_return: ConsultarTiposContingenciaReturnType => "consultarTiposContingenciaReturn",
} []);

record!(ConsultarTiposContingenciaReturnType "ConsultarTiposContingenciaReturnType" [] {
    array_tipos_contingencia: Option<ArrayCodigosDescripcionesType> => "arrayTiposContingencia",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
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

record!(ConsultarTiposCarne "consultarTiposCarneRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    cod_grupo_carne: String => "codGrupoCarne",
} []);

record!(ConsultarTiposCarneResponse "consultarTiposCarneResponse" [] {
    consultar_tipos_carne_return: ConsultarTiposCarneReturnType => "consultarTiposCarneReturn",
} []);

record!(ConsultarTiposCarneReturnType "ConsultarTiposCarneReturnType" [] {
    array_tipos_carne: Option<ArrayCodigosDescripcionesStringType> => "arrayTiposCarne",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarGruposCarne "consultarGruposCarneRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {

} []);

record!(ConsultarGruposCarneResponse "consultarGruposCarneResponse" [] {
    consultar_grupos_carne_return: ConsultarGruposCarneReturnType => "consultarGruposCarneReturn",
} []);

record!(ConsultarGruposCarneReturnType "ConsultarGruposCarneReturnType" [] {
    array_grupos_carne: Option<ArrayCodigosDescripcionesStringType> => "arrayGruposCarne",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarRemitosEmisor "consultarRemitosEmisorRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    rango_fechas: RangoFechasType => "rangoFechas",
    punto_emision: i32 => "puntoEmision",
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
    array_remitos: Option<ArrayRemitosConsultaType> => "arrayRemitos",
    nro_pagina: Option<i16> => "nroPagina",
    hay_mas: Option<String> => "hayMas",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ArrayRemitosConsultaType "ArrayRemitosConsultaType" [] {
    remitos_consulta: Vec<RemitoConsultaType> => "remitosConsulta",
} [] validate_cardinality {
    occurs(remitos_consulta, 1..);
});

record!(RemitoConsultaType "RemitoConsultaType" [] {
    cuit_emisor: i64 => "cuitEmisor",
    cod_remito: i64 => "codRemito",
    punto_emision: i32 => "puntoEmision",
    tipo_comprobante: i16 => "tipoComprobante",
    nro_remito: Option<i64> => "nroRemito",
    id_req: Option<i64> => "idReq",
    estado_actual: String => "estadoActual",
    fecha_oper: Option<String> => "fechaOper",
} []);

record!(ConsultarRemitosAutorizador "consultarRemitosAutorizadorRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    rol_autorizador: String => "rolAutorizador",
    estado_autorizacion: String => "estadoAutorizacion",
    rango_fechas: Option<RangoFechasType> => "rangoFechas",
    cuit_emisor: Option<i64> => "cuitEmisor",
    nro_pagina: Option<i16> => "nroPagina",
} []);

record!(ConsultarRemitosAutorizadorResponse "consultarRemitosAutorizadorResponse" [] {
    consultar_remitos_return: ConsultarRemitosReturnType => "consultarRemitosReturn",
} []);

record!(ConsultarRemitosReceptor "consultarRemitosReceptorRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    estado_recepcion: String => "estadoRecepcion",
    cuit_emisor: Option<i64> => "cuitEmisor",
    rango_fechas: Option<RangoFechasType> => "rangoFechas",
    nro_pagina: Option<i16> => "nroPagina",
} []);

record!(ConsultarRemitosReceptorResponse "consultarRemitosReceptorResponse" [] {
    consultar_remitos_return: ConsultarRemitosReturnType => "consultarRemitosReturn",
} []);

record!(ConsultarEstadosRemito "consultarEstadosRemitoRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    cod_remito: Option<i64> => "codRemito",
    id_req: Option<i64> => "idReq",
    cuit_emisor: Option<i64> => "cuitEmisor",
    tipo_comprobante: Option<i16> => "tipoComprobante",
    punto_emision: Option<i32> => "puntoEmision",
    nro_comprobante: Option<i64> => "nroComprobante",
} []);

record!(ConsultarEstadosRemitoResponse "consultarEstadosRemitoResponse" [] {
    estados_remitos_return: ConsultarEstadosRemitoReturnType => "estadosRemitosReturn",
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
    desc_usuario: String => "descUsuario",
} []);

record!(GenerarRemitoRecNoCateg "generarRemitoRecNoCategRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    id_req: i64 => "idReq",
    remito: RemitoNoCategType => "remito",
} []);

record!(RemitoNoCategType "RemitoNoCategType" [] {
    tipo_movimiento: String => "tipoMovimiento",
    categoria_emisor: Option<i16> => "categoriaEmisor",
    punto_emision: Option<i32> => "puntoEmision",
    cuit_titular_mercaderia: Option<i64> => "cuitTitularMercaderia",
    cuit_depositario: Option<i64> => "cuitDepositario",
    cod_dom_origen: Option<i32> => "codDomOrigen",
    tipo_receptor: Option<String> => "tipoReceptor",
    categoria_receptor: Option<i16> => "categoriaReceptor",
    documento_receptor: i64 => "documentoReceptor",
    denom_receptor: String => "denomReceptor",
    dom_destino_calle: String => "domDestinoCalle",
    dom_destino_numero: String => "domDestinoNumero",
    dom_destino_cp: String => "domDestinoCp",
    dom_destino_loc: String => "domDestinoLoc",
    dom_destino_id_pcia: i32 => "domDestinoIdPcia",
    viaje: Option<ViajeType> => "viaje",
    array_mercaderias: ArrayMercaderiasType => "arrayMercaderias",
    cod_rem_redestinado: Option<i64> => "codRemRedestinado",
} []);

record!(GenerarRemitoRecNoCategResponse "GenerarRemitoRecNoCategResponse" [] {
    generar_remito_return: RemitoReturnType => "generarRemitoReturn",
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

record!(GenerarRemitoRecNoCategImporte "generarRemitoRecNoCategImporteRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    id_req: i64 => "idReq",
    remito: RemitoNoCategImporteType => "remito",
} []);

record!(RemitoNoCategImporteType "RemitoNoCategImporteType" [] {
    tipo_movimiento: String => "tipoMovimiento",
    categoria_emisor: Option<i16> => "categoriaEmisor",
    punto_emision: Option<i32> => "puntoEmision",
    cuit_titular_mercaderia: Option<i64> => "cuitTitularMercaderia",
    cuit_depositario: Option<i64> => "cuitDepositario",
    cod_dom_origen: Option<i32> => "codDomOrigen",
    tipo_receptor: Option<String> => "tipoReceptor",
    categoria_receptor: Option<i16> => "categoriaReceptor",
    documento_receptor: i64 => "documentoReceptor",
    denom_receptor: String => "denomReceptor",
    dom_destino_calle: String => "domDestinoCalle",
    dom_destino_numero: String => "domDestinoNumero",
    dom_destino_cp: String => "domDestinoCp",
    dom_destino_loc: String => "domDestinoLoc",
    dom_destino_id_pcia: i32 => "domDestinoIdPcia",
    viaje: Option<ViajeType> => "viaje",
    array_mercaderias: ArrayMercaderiasType => "arrayMercaderias",
    cod_rem_redestinado: Option<i64> => "codRemRedestinado",
    importe_cot: Option<String> => "importeCot",
} []);

record!(GenerarRemitoRecNoCategImporteResponse "generarRemitoRecNoCategImporteResponse" [] {
    generar_remito_return: RemitoReturnType => "generarRemitoReturn",
} []);

record!(GenerarRemitoImporte "generarRemitoImporteRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    id_req: i64 => "idReq",
    remito: RemitoImporteType => "remito",
} []);

record!(RemitoImporteType "RemitoImporteType" [] {
    cod_remito: Option<i64> => "codRemito",
    tipo_comprobante: i16 => "tipoComprobante",
    tipo_movimiento: String => "tipoMovimiento",
    categoria_emisor: Option<i16> => "categoriaEmisor",
    punto_emision: Option<i32> => "puntoEmision",
    cuit_titular_mercaderia: Option<i64> => "cuitTitularMercaderia",
    cuit_depositario: Option<i64> => "cuitDepositario",
    tipo_receptor: Option<String> => "tipoReceptor",
    categoria_receptor: Option<i16> => "categoriaReceptor",
    cuit_receptor: Option<i64> => "cuitReceptor",
    cod_dom_origen: Option<i32> => "codDomOrigen",
    cod_dom_destino: Option<i32> => "codDomDestino",
    viaje: Option<ViajeType> => "viaje",
    array_mercaderias: ArrayMercaderiasType => "arrayMercaderias",
    estado: Option<String> => "estado",
    datos_emision: Option<DatosEmisionType> => "datosEmision",
    cod_rem_redestinado: Option<i64> => "codRemRedestinado",
    array_contingencias: Option<ArrayContingenciasType> => "arrayContingencias",
    importe_cot: Option<String> => "importeCot",
} []);

record!(GenerarRemitoImporteResponse "generarRemitoImporteResponse" [] {
    generar_remito_return: RemitoReturnType => "generarRemitoReturn",
} []);

record!(ConsultarRemitoImporte "consultarRemitoImporteRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    cod_remito: Option<i64> => "codRemito",
    id_req: Option<i64> => "idReq",
    cuit_emisor: Option<i64> => "cuitEmisor",
    tipo_comprobante: Option<i16> => "tipoComprobante",
    punto_emision: Option<i32> => "puntoEmision",
    nro_comprobante: Option<i64> => "nroComprobante",
} []);

record!(ConsultarRemitoImporteResponse "consultarRemitoImporteResponse" [] {
    consultar_remito_importe_return: ConsultarRemitoImporteReturnType => "consultarRemitoImporteReturn",
} []);

record!(ConsultarRemitoImporteReturnType "ConsultarRemitoImporteReturnType" [] {
    id_req: Option<i64> => "idReq",
    remito: Option<RemitoImporteType> => "remito",
    qr: Option<String> => "qr",
    evento: Option<CodigoDescripcionType> => "evento",
    array_observaciones: Option<ArrayCodigosDescripcionesType> => "arrayObservaciones",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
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

operation!(Dummy => DummyResponse, "dummy", "", "dummyResponse", "http://ar.gob.afip.wsremcarne/RemCarneService/dummy", false, false);
operation!(GenerarRemito => GenerarRemitoResponse, "generarRemito", "m:generarRemitoRequest", "generarRemitoResponse", "http://ar.gob.afip.wsremcarne/RemCarneService/generarRemito", true, true);
operation!(AutorizarRemito => AutorizarRemitoResponse, "autorizarRemito", "m:autorizarRemitoRequest", "autorizarRemitoResponse", "http://ar.gob.afip.wsremcarne/RemCarneService/autorizarRemito", true, true);
operation!(AnularRemito => AnularRemitoResponse, "anularRemito", "m:anularRemitoRequest", "anularRemitoResponse", "http://ar.gob.afip.wsremcarne/RemCarneService/anularRemito", true, true);
operation!(EmitirRemito => EmitirRemitoResponse, "emitirRemito", "m:emitirRemitoRequest", "emitirRemitoResponse", "http://ar.gob.afip.wsremcarne/RemCarneService/emitirRemito", true, true);
operation!(RegistrarRecepcion => RegistrarRecepcionResponse, "registrarRecepcion", "m:registrarRecepcionRequest", "registrarRecepcionResponse", "http://ar.gob.afip.wsremcarne/RemCarneService/registrarRecepcion", true, true);
operation!(ModificarViaje => ModificarViajeResponse, "modificarViaje", "m:modificarViajeRequest", "modificarViajeResponse", "http://ar.gob.afip.wsremcarne/RemCarneService/modificarViaje", true, true);
operation!(InformarContingencia => InformarContingenciaResponse, "informarContingencia", "m:informarContingenciaRequest", "informarContingenciaResponse", "http://ar.gob.afip.wsremcarne/RemCarneService/informarContingencia", true, true);
operation!(ConsultarUltimoRemitoEmitido => ConsultarUltimoRemitoEmitidoResponse, "consultarUltimoRemitoEmitido", "m:consultarUltimoRemitoEmitidoRequest", "consultarUltimoRemitoEmitidoResponse", "http://ar.gob.afip.wsremcarne/RemCarneService/consultarUltimoRemitoEmitido", true, false);
operation!(ConsultarRemito => ConsultarRemitoResponse, "consultarRemito", "m:consultarRemitoRequest", "consultarRemitoResponse", "http://ar.gob.afip.wsremcarne/RemCarneService/consultarRemito", true, false);
operation!(ConsultarTiposComprobante => ConsultarTiposComprobanteResponse, "consultarTiposComprobante", "m:consultarTiposComprobanteRequest", "consultarTiposComprobanteResponse", "http://ar.gob.afip.wsremcarne/RemCarneService/consultarTiposComprobante", true, false);
operation!(ConsultarTiposEstado => ConsultarTiposEstadoResponse, "consultarTiposEstado", "m:consultarTiposEstadoRequest", "consultarTiposEstadoResponse", "http://ar.gob.afip.wsremcarne/RemCarneService/consultarTiposEstado", true, false);
operation!(ConsultarTiposCategoriaReceptor => ConsultarTiposCategoriaReceptorResponse, "consultarTiposCategoriaReceptor", "m:consultarTiposCategoriaReceptorRequest", "consultarTiposCategoriaReceptorResponse", "http://ar.gob.afip.wsremcarne/RemCarneService/consultarTiposCategoriaReceptor", true, false);
operation!(ConsultarTiposCategoriaEmisor => ConsultarTiposCategoriaEmisorResponse, "consultarTiposCategoriaEmisor", "m:consultarTiposCategoriaEmisorRequest", "consultarTiposCategoriaEmisorResponse", "http://ar.gob.afip.wsremcarne/RemCarneService/consultarTiposCategoriaEmisor", true, false);
operation!(ConsultarTiposContingencia => ConsultarTiposContingenciaResponse, "consultarTiposContingencia", "m:consultarTiposContingenciaRequest", "consultarTiposContingenciaResponse", "http://ar.gob.afip.wsremcarne/RemCarneService/consultarTiposContingencia", true, false);
operation!(ConsultarCodigosDomicilio => ConsultarCodigosDomicilioResponse, "consultarCodigosDomicilio", "m:consultarCodigosDomicilioRequest", "consultarCodigosDomicilioResponse", "http://ar.gob.afip.wsremcarne/RemCarneService/consultarCodigosDomicilio", true, false);
operation!(ConsultarPuntosEmision => ConsultarPuntosEmisionResponse, "consultarPuntosEmision", "m:consultarPuntosEmisionRequest", "consultarPuntosEmisionResponse", "http://ar.gob.afip.wsremcarne/RemCarneService/consultarPuntosEmision", true, false);
operation!(ConsultarTiposCarne => ConsultarTiposCarneResponse, "consultarTiposCarne", "m:consultarTiposCarneRequest", "consultarTiposCarneResponse", "http://ar.gob.afip.wsremcarne/RemCarneService/consultarTiposCarne", true, false);
operation!(ConsultarGruposCarne => ConsultarGruposCarneResponse, "consultarGruposCarne", "m:consultarGruposCarneRequest", "consultarGruposCarneResponse", "http://ar.gob.afip.wsremcarne/RemCarneService/consultarGruposCarne", true, false);
operation!(ConsultarRemitosEmisor => ConsultarRemitosEmisorResponse, "consultarRemitosEmisor", "m:consultarRemitosEmisorRequest", "consultarRemitosEmisorResponse", "http://ar.gob.afip.wsremcarne/RemCarneService/consultarRemitosEmisor", true, false);
operation!(ConsultarRemitosAutorizador => ConsultarRemitosAutorizadorResponse, "consultarRemitosAutorizador", "m:consultarRemitosAutorizadorRequest", "consultarRemitosAutorizadorResponse", "http://ar.gob.afip.wsremcarne/RemCarneService/consultarRemitosAutorizador", true, false);
operation!(ConsultarRemitosReceptor => ConsultarRemitosReceptorResponse, "consultarRemitosReceptor", "m:consultarRemitosReceptorRequest", "consultarRemitosReceptorResponse", "http://ar.gob.afip.wsremcarne/RemCarneService/consultarRemitosReceptor", true, false);
operation!(ConsultarEstadosRemito => ConsultarEstadosRemitoResponse, "consultarEstadosRemito", "m:consultarEstadosRemitoRequest", "consultarEstadosRemitoResponse", "http://ar.gob.afip.wsremcarne/RemCarneService/consultarEstadosRemito", true, false);
operation!(GenerarRemitoRecNoCateg => GenerarRemitoRecNoCategResponse, "generarRemitoRecNoCateg", "m:generarRemitoRecNoCategRequest", "GenerarRemitoRecNoCategResponse", "http://ar.gob.afip.wsremcarne/RemCarneService/generarRemitoRecNoCateg", true, true);
operation!(ConsultarProvincias => ConsultarProvinciasResponse, "consultarProvincias", "m:consultarProvinciasRequest", "consultarProvinciasResponse", "http://ar.gob.afip.wsremcarne/RemCarneService/consultarProvincias", true, false);
operation!(GenerarRemitoRecNoCategImporte => GenerarRemitoRecNoCategImporteResponse, "generarRemitoRecNoCategImporte", "m:generarRemitoRecNoCategImporteRequest", "generarRemitoRecNoCategImporteResponse", "http://ar.gob.afip.wsremcarne/RemCarneService/generarRemitoRecNoCategImporte", true, true);
operation!(GenerarRemitoImporte => GenerarRemitoImporteResponse, "generarRemitoImporte", "m:generarRemitoImporteRequest", "generarRemitoImporteResponse", "http://ar.gob.afip.wsremcarne/RemCarneService/generarRemitoImporte", true, true);
operation!(ConsultarRemitoImporte => ConsultarRemitoImporteResponse, "consultarRemitoImporte", "m:consultarRemitoImporteRequest", "consultarRemitoImporteResponse", "http://ar.gob.afip.wsremcarne/RemCarneService/consultarRemitoImporte", true, false);
operation!(ConsultarReceptoresValidos => ConsultarReceptoresValidosResponse, "consultarReceptoresValidos", "m:consultarReceptoresValidosRequest", "consultarReceptoresValidosResponse", "http://ar.gob.afip.wsremcarne/RemCarneService/consultarReceptoresValidos", true, false);
