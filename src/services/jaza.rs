//! Typed jaza requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "jaza",
    namespace: "http://ar.gob.afip.wsjaza/JAZAService/",
    sandbox: "https://fwshomo.afip.gov.ar/wsjaza/JAZAService",
    production: "https://serviciosjava.afip.gob.ar/wsjaza/JAZAService",
    ticket: "",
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

record!(InformarResumenDiaMe "informarResumenDiaMERequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    nro_punto_explotacion: i16 => "nroPuntoExplotacion",
    fecha_presentacion: String => "fechaPresentacion",
    nro_presentacion: i16 => "nroPresentacion",
    detalle_maquina_electronica: DetalleMaquinaElectronicaType => "detalleMaquinaElectronica",
} []);

record!(DetalleMaquinaElectronicaType "DetalleMaquinaElectronicaType" [] {
    id_maquina: String => "idMaquina",
    secuencia: i16 => "secuencia",
    fecha_hora_secuencia_inicio: String => "fechaHoraSecuenciaInicio",
    fecha_hora_secuencia_fin: String => "fechaHoraSecuenciaFin",
    denom_contabilidad: crate::FixedDecimal => "denomContabilidad",
    contadores_inicial: GrupoContadoresMeType => "contadoresInicial",
    contadores_final: GrupoContadoresMeType => "contadoresFinal",
} []);

record!(GrupoContadoresMeType "GrupoContadoresMEType" [] {
    juegos_jugados: i64 => "juegosJugados",
    coin_in: i64 => "coinIn",
    coin_out: i64 => "coinOut",
    jackpot: i64 => "jackpot",
} []);

record!(InformarResumenDiaMeResponse "informarResumenDiaMEResponse" [] {
    informar_resumen_dia_me_return: InformarResumenDiaMeReturnType => "informarResumenDiaMEReturn",
} []);

record!(InformarResumenDiaMeReturnType "InformarResumenDiaMEReturnType" [] {
    resultado: String => "resultado",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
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

record!(InformarResumenDiaOtros "informarResumenDiaOtrosRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    nro_punto_explotacion: i16 => "nroPuntoExplotacion",
    fecha_presentacion: String => "fechaPresentacion",
    nro_presentacion: i16 => "nroPresentacion",
    array_detalle_partidas_bingo: Option<ArrayDetallesPartidasBingoType> => "arrayDetallePartidasBingo",
    array_cajas_consolidada_mesas_vivas: Option<ArrayCajasConsolidadasMesasVivasType> => "arrayCajasConsolidadaMesasVivas",
    caja_consolidada_bingos: Option<CajaConsolidadaBingosType> => "cajaConsolidadaBingos",
} []);

record!(ArrayDetallesPartidasBingoType "ArrayDetallesPartidasBingoType" [] {
    detalle_partida_bingo: Vec<DetallePartidaBingoType> => "detallePartidaBingo",
} []);

record!(DetallePartidaBingoType "DetallePartidaBingoType" [] {
    nro_partida: i32 => "nroPartida",
    fecha_hora_inicio: String => "fechaHoraInicio",
    valor_carton: crate::FixedDecimal => "valorCarton",
    nro_serie: Option<i32> => "nroSerie",
    cantidad_cartones_serie: i32 => "cantidadCartonesSerie",
    cantidad_cartones_vendidos: i32 => "cantidadCartonesVendidos",
    nro_primer_carton_vendido: i32 => "nroPrimerCartonVendido",
    nro_ultimo_carton_vendido: i32 => "nroUltimoCartonVendido",
    total_premios_pagados: crate::FixedDecimal => "totalPremiosPagados",
} []);

record!(ArrayCajasConsolidadasMesasVivasType "ArrayCajasConsolidadasMesasVivasType" [] {
    caja_consolidada_mesas_vivas: Vec<CajaConsolidadaMesasVivasType> => "cajaConsolidadaMesasVivas",
} []);

record!(CajaConsolidadaMesasVivasType "CajaConsolidadaMesasVivasType" [] {
    tipo_mesa: i16 => "tipoMesa",
    cantidad_mesas: i16 => "cantidadMesas",
    efectivo_apertura: crate::FixedDecimal => "efectivoApertura",
    efectivo_cierre: crate::FixedDecimal => "efectivoCierre",
    importe_eq_fichas_apertura: crate::FixedDecimal => "importeEqFichasApertura",
    importe_eq_fichas_cierre: crate::FixedDecimal => "importeEqFichasCierre",
    total_retiros: crate::FixedDecimal => "totalRetiros",
    total_reposiciones: crate::FixedDecimal => "totalReposiciones",
    total_retiros_eq_fichas: crate::FixedDecimal => "totalRetirosEqFichas",
    total_reposiciones_eq_fichas: crate::FixedDecimal => "totalReposicionesEqFichas",
    total_ventas: crate::FixedDecimal => "totalVentas",
    total_pagos: crate::FixedDecimal => "totalPagos",
    diferencia_caja: crate::FixedDecimal => "diferenciaCaja",
    total_eq_tickets_fond_prom_otorg: crate::FixedDecimal => "totalEqTicketsFondPromOtorg",
    total_eq_tickets_fond_prom_recup: crate::FixedDecimal => "totalEqTicketsFondPromRecup",
} []);

record!(CajaConsolidadaBingosType "CajaConsolidadaBingosType" [] {
    efectivo_apertura: crate::FixedDecimal => "efectivoApertura",
    efectivo_cierre: crate::FixedDecimal => "efectivoCierre",
    total_ventas: crate::FixedDecimal => "totalVentas",
    total_pagos: crate::FixedDecimal => "totalPagos",
    diferencia_caja: crate::FixedDecimal => "diferenciaCaja",
} []);

record!(InformarResumenDiaOtrosResponse "informarResumenDiaOtrosResponse" [] {
    informar_resumen_dia_otros_return: InformarResumenDiaOtrosReturnType => "informarResumenDiaOtrosReturn",
} []);

record!(InformarResumenDiaOtrosReturnType "InformarResumenDiaOtrosReturnType" [] {
    resultado: String => "resultado",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarMeInformada "consultarMEInformadaRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    nro_punto_explotacion: i16 => "nroPuntoExplotacion",
    fecha_presentacion: String => "fechaPresentacion",
    id_maquina: String => "idMaquina",
} []);

record!(ConsultarMeInformadaResponse "consultarMEInformadaResponse" [] {
    consultar_me_informada_return: ConsultarMeInformadaReturnType => "consultarMEInformadaReturn",
} []);

record!(ConsultarMeInformadaReturnType "ConsultarMEInformadaReturnType" [] {
    array_detalle_maquinas_electronicas: Option<ArrayDetallesMaquinasElectronicasType> => "arrayDetalleMaquinasElectronicas",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ArrayDetallesMaquinasElectronicasType "ArrayDetallesMaquinasElectronicasType" [] {
    detalle_maquina_electronica: Vec<DetalleMaquinaElectronicaType> => "detalleMaquinaElectronica",
} []);

record!(ConsultarIdsMeInformadas "consultarIdsMEInformadasRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    nro_punto_explotacion: i16 => "nroPuntoExplotacion",
    fecha_presentacion: Option<String> => "fechaPresentacion",
} []);

record!(ConsultarIdsMeInformadasResponse "consultarIdsMEInformadasResponse" [] {
    consultar_ids_me_informadas_return: ConsultarIdsMeInformadasReturnType => "consultarIdsMEInformadasReturn",
} []);

record!(ConsultarIdsMeInformadasReturnType "ConsultarIdsMEInformadasReturnType" [] {
    nro_punto_explotacion: Option<i16> => "nroPuntoExplotacion",
    fecha_presentacion: Option<String> => "fechaPresentacion",
    array_ids_maquinas_electronicas: Option<ArrayIdsMaquinasElectronicasType> => "arrayIdsMaquinasElectronicas",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ArrayIdsMaquinasElectronicasType "ArrayIdsMaquinasElectronicasType" [] {
    id_maquina: Vec<String> => "idMaquina",
} []);

record!(ConsultarIdsMePendientes "consultarIdsMEPendientesRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    nro_punto_explotacion: i16 => "nroPuntoExplotacion",
} []);

record!(ConsultarIdsMePendientesResponse "consultarIdsMEPendientesResponse" [] {
    consultar_ids_me_pendientes_return: ConsultarIdsMePendientesReturnType => "consultarIdsMEPendientesReturn",
} []);

record!(ConsultarIdsMePendientesReturnType "ConsultarIdsMEPendientesReturnType" [] {
    nro_punto_explotacion: Option<i16> => "nroPuntoExplotacion",
    array_ids_fechas_maquinas_electronicas: Option<ArrayIdsFechasMaquinasElectronicasType> => "arrayIdsFechasMaquinasElectronicas",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ArrayIdsFechasMaquinasElectronicasType "ArrayIdsFechasMaquinasElectronicasType" [] {
    id_fecha_maquina: Vec<IdFechaMaquinaElectronicaType> => "idFechaMaquina",
} []);

record!(IdFechaMaquinaElectronicaType "IdFechaMaquinaElectronicaType" [] {
    id_maquina: String => "idMaquina",
    fecha: String => "fecha",
} []);

record!(RemoverResumenDiaMe "removerResumenDiaMERequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    nro_punto_explotacion: i16 => "nroPuntoExplotacion",
    fecha_presentacion: String => "fechaPresentacion",
    id_maquina: String => "idMaquina",
} []);

record!(RemoverResumenDiaMeResponse "removerResumenDiaMEResponse" [] {
    remover_resumen_dia_me_return: RemoverResumenDiaMeReturnType => "removerResumenDiaMEReturn",
} []);

record!(RemoverResumenDiaMeReturnType "RemoverResumenDiaMEReturnType" [] {
    resultado: String => "resultado",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ResponderSolicitudMe "responderSolicitudMERequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    id_solicitud: i64 => "idSolicitud",
    estado: String => "estado",
    detalle_maquina_electronica: Option<DetalleMaquinaElectronicaType> => "detalleMaquinaElectronica",
} []);

record!(ResponderSolicitudMeResponse "responderSolicitudMEResponse" [] {
    responder_solicitud_me_return: ResponderSolicitudMeReturnType => "responderSolicitudMEReturn",
} []);

record!(ResponderSolicitudMeReturnType "ResponderSolicitudMEReturnType" [] {
    resultado: String => "resultado",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarResumenDiaOtros "consultarResumenDiaOtrosRequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    nro_punto_explotacion: i16 => "nroPuntoExplotacion",
    fecha_presentacion: String => "fechaPresentacion",
} []);

record!(ConsultarResumenDiaOtrosResponse "consultarResumenDiaOtrosResponse" [] {
    consultar_resumen_dia_otros_return: ConsultarResumenDiaOtrosReturnType => "consultarResumenDiaOtrosReturn",
} []);

record!(ConsultarResumenDiaOtrosReturnType "ConsultarResumenDiaOtrosReturnType" [] {
    array_detalle_partidas_bingo: Option<ArrayDetallesPartidasBingoType> => "arrayDetallePartidasBingo",
    array_cajas_consolidada_mesas_vivas: Option<ArrayCajasConsolidadasMesasVivasType> => "arrayCajasConsolidadaMesasVivas",
    caja_consolidada_bingos: Option<CajaConsolidadaBingosType> => "cajaConsolidadaBingos",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(InformarLoteMe "informarLoteMERequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    pto_explotacion: i64 => "ptoExplotacion",
    array_me: ArrayMeType => "arrayME",
} []);

record!(ArrayMeType "ArrayMEType" [] {
    me: Vec<MeType> => "me",
} [] validate_cardinality {
    occurs(me, 1..);
});

record!(MeType "METype" [] {
    oper: i32 => "oper",
    uid: String => "uid",
    cod_tipo_maquina: Option<i32> => "codTipoMaquina",
    cod_marca: Option<i32> => "codMarca",
    desc_tipo_marca: Option<String> => "descTipoMarca",
    cod_modelo: Option<i32> => "codModelo",
    desc_modelo: Option<String> => "descModelo",
    cod_juego: Option<i32> => "codJuego",
    desc_juego: Option<String> => "descJuego",
    nro_serie: Option<String> => "nroSerie",
    software: Option<String> => "software",
    multipuesto: Option<String> => "multipuesto",
    partic_o_arrend: Option<String> => "particOArrend",
    cuit_arrend: Option<i64> => "cuitArrend",
    cod_tipo_comision: Option<i32> => "codTipoComision",
    porc_comision: Option<crate::Decimal> => "porcComision",
    cannon_comision: Option<crate::Decimal> => "cannonComision",
    observ_comision: Option<String> => "observComision",
    fec_ini_op: Option<String> => "fecIniOp",
    cod_baja: Option<i32> => "codBaja",
    desc_baja: Option<String> => "descBaja",
    fecha_baja: Option<String> => "fechaBaja",
} []);

record!(InformarLoteMeResponse "informarLoteMEResponse" [] {
    nro_lote: i64 => "nroLote",
    resultado: String => "resultado",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
} []);

record!(ConsultarLoteMe "consultarLoteMERequest" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    pto_explotacion: i64 => "ptoExplotacion",
    nro_lote_desde: Option<i64> => "nroLoteDesde",
    nro_lote_hasta: Option<i64> => "nroLoteHasta",
    fecha_desde: Option<String> => "fechaDesde",
    fecha_hasta: Option<String> => "fechaHasta",
} []);

record!(ConsultarLoteMeResponse "consultarLoteMEResponse" [] {
    resultado: String => "resultado",
    array_errores: Option<ArrayCodigosDescripcionesType> => "arrayErrores",
    array_errores_formato: Option<ArrayCodigosDescripcionesStringType> => "arrayErroresFormato",
    array_lotes_me: Option<ArrayLotesMeType> => "arrayLotesME",
} []);

record!(ArrayLotesMeType "ArrayLotesMEType" [] {
    lote_me: Vec<LoteMeType> => "loteME",
} []);

record!(LoteMeType "LoteMEType" [] {
    nro_lote: i64 => "nroLote",
    estado: String => "estado",
    fecha_envio: String => "fechaEnvio",
    origen: String => "origen",
    observaciones: Option<String> => "observaciones",
    array_errores: Option<ArrayErroresMeType> => "arrayErrores",
} []);

record!(ArrayErroresMeType "ArrayErroresMEType" [] {
    error_me: Vec<ErrorMeType> => "errorME",
} []);

record!(ErrorMeType "ErrorMEType" [] {
    nro_linea: i32 => "nroLinea",
    errores_linea: ErroresLineaMeType => "erroresLinea",
} []);

record!(ErroresLineaMeType "ErroresLineaMEType" [] {
    error_linea_me: Vec<ErrorLineaMeType> => "errorLineaME",
} [] validate_cardinality {
    occurs(error_linea_me, 1..);
});

record!(ErrorLineaMeType "ErrorLineaMEType" [] {
    cod_error: i32 => "codError",
    desc_error: Option<String> => "descError",
} []);

operation!(Dummy => DummyResponse, "dummy", "", "dummyResponse", "http://ar.gob.afip.wsjaza/JAZAService/dummy", false, false);
operation!(InformarResumenDiaMe => InformarResumenDiaMeResponse, "informarResumenDiaME", "m:informarResumenDiaMERequest", "informarResumenDiaMEResponse", "http://ar.gob.afip.wsjaza/JAZAService/informarResumenDiaME", true, true);
operation!(InformarResumenDiaOtros => InformarResumenDiaOtrosResponse, "informarResumenDiaOtros", "m:informarResumenDiaOtrosRequest", "informarResumenDiaOtrosResponse", "http://ar.gob.afip.wsjaza/JAZAService/informarResumenDiaOtros", true, true);
operation!(ConsultarMeInformada => ConsultarMeInformadaResponse, "consultarMEInformada", "m:consultarMEInformadaRequest", "consultarMEInformadaResponse", "http://ar.gob.afip.wsjaza/JAZAService/consultarMEInformada", true, false);
operation!(ConsultarIdsMeInformadas => ConsultarIdsMeInformadasResponse, "consultarIdsMEInformadas", "m:consultarIdsMEInformadasRequest", "consultarIdsMEInformadasResponse", "http://ar.gob.afip.wsjaza/JAZAService/consultarIdsMEInformadas", true, false);
operation!(ConsultarIdsMePendientes => ConsultarIdsMePendientesResponse, "consultarIdsMEPendientes", "m:consultarIdsMEPendientesRequest", "consultarIdsMEPendientesResponse", "http://ar.gob.afip.wsjaza/JAZAService/consultarIdsMEPendientes", true, false);
operation!(RemoverResumenDiaMe => RemoverResumenDiaMeResponse, "removerResumenDiaME", "m:removerResumenDiaMERequest", "removerResumenDiaMEResponse", "http://ar.gob.afip.wsjaza/JAZAService/removerResumenDiaME", true, true);
operation!(ResponderSolicitudMe => ResponderSolicitudMeResponse, "responderSolicitudME", "m:responderSolicitudMERequest", "responderSolicitudMEResponse", "http://ar.gob.afip.wsjaza/JAZAService/responderSolicitudME", true, true);
operation!(ConsultarResumenDiaOtros => ConsultarResumenDiaOtrosResponse, "consultarResumenDiaOtros", "m:consultarResumenDiaOtrosRequest", "consultarResumenDiaOtrosResponse", "http://ar.gob.afip.wsjaza/JAZAService/consultarResumenDiaOtros", true, false);
operation!(InformarLoteMe => InformarLoteMeResponse, "informarLoteME", "m:informarLoteMERequest", "informarLoteMEResponse", "http://ar.gob.afip.wsjaza/JAZAService/informarLoteME", true, true);
operation!(ConsultarLoteMe => ConsultarLoteMeResponse, "consultarLoteME", "m:consultarLoteMERequest", "consultarLoteMEResponse", "http://ar.gob.afip.wsjaza/JAZAService/consultarLoteME", true, false);
