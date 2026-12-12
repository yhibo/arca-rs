//! Typed wgesinformacionanticipada requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wgesinformacionanticipada",
    namespace: "Ar.Gob.Afip.Dga.Org.wgesinformacionanticipada",
    sandbox: "https://wsaduhomoext.afip.gob.ar/DIAV2/wgesinformacionanticipada/wgesinformacionanticipada.asmx",
    production: "https://webservicesadu.afip.gob.ar/DIAV2/wgesinformacionanticipada/wgesinformacionanticipada.asmx",
    ticket: "",
    extra_namespaces: "",
    soap12: false,
};

record!(RegistrarViaje "RegistrarViaje" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_registrar_viaje: Option<RegistrarViajeParams> => "m:argRegistrarViaje",
} []);

record!(WsAutenticacionEmpresa "WSAutenticacionEmpresa" ["m:Token" => "token", "m:Sign" => "sign", "m:CuitEmpresaConectada" => "cuit"] {
    tipo_agente: Option<String> => "m:TipoAgente",
    rol: Option<String> => "m:Rol",
} []);

record!(RegistrarViajeParams "RegistrarViajeParams" [] {
    id_transaccion: Option<String> => "m:IdTransaccion",
    informacion_anticipada_maritima_doc: Option<RegistrarViajeDoc> => "m:InformacionAnticipadaMaritimaDoc",
} []);

record!(RegistrarViajeDoc "RegistrarViajeDoc" [] {
    identificador_viaje_anterior: Option<String> => "m:IdentificadorViajeAnterior",
    identificador_medio_transporte: Option<String> => "m:IdentificadorMedioTransporte",
    codigo_pais_procedencia: Option<String> => "m:CodigoPaisProcedencia",
    codigo_puerto_origen: Option<String> => "m:CodigoPuertoOrigen",
    codigo_pais_fin_viaje: Option<String> => "m:CodigoPaisFinViaje",
    indicador_importacion_exportacion: Option<String> => "m:IndicadorImportacionExportacion",
    fecha_inicio_viaje: String => "m:FechaInicioViaje",
    fecha_arribo: String => "m:FechaArribo",
    indicador_transporte_vacio: Option<String> => "m:IndicadorTransporteVacio",
    indicador_mercaderia_abordo: Option<String> => "m:IndicadorMercaderiaAbordo",
    designacion_transportista: Option<String> => "m:DesignacionTransportista",
    codigo_pais_transportista: Option<String> => "m:CodigoPaisTransportista",
    codigo_nacionalidad_mediode_transporte: Option<String> => "m:CodigoNacionalidadMediodeTransporte",
    codigo_lugar_operativo: Option<String> => "m:CodigoLugarOperativo",
    codigo_aduana: Option<String> => "m:CodigoAduana",
    nombre_capitan_buque: Option<String> => "m:NombreCapitanBuque",
    tipo_identificador_capitan: Option<String> => "m:TipoIdentificadorCapitan",
    numero_identificador_capitan: Option<String> => "m:NumeroIdentificadorCapitan",
    codigo_pais_emisor_identificador_capitan: Option<String> => "m:CodigoPaisEmisorIdentificadorCapitan",
    comentario: Option<String> => "m:Comentario",
    ata_cbc_viaje: Option<ArrayOfAtaCbc> => "m:AtaCbcViaje",
    contenedores_vacios_correo: Option<ArrayOfContenedor> => "m:ContenedoresVaciosCorreo",
} []);

record!(ArrayOfAtaCbc "ArrayOfAtaCbc" [] {
    ata_cbc: Vec<crate::Nillable<AtaCbc>> => "m:AtaCbc",
} []);

record!(AtaCbc "AtaCbc" [] {
    cuit_ata_cbc: i64 => "m:CuitAtaCbc",
} []);

record!(ArrayOfContenedor "ArrayOfContenedor" [] {
    contenedor: Vec<crate::Nillable<Contenedor>> => "m:Contenedor",
} []);

record!(Contenedor "Contenedor" [] {
    cuit_ata_operador_contenedor: i64 => "m:CuitAtaOperadorContenedor",
    caracteristicas_contenedor: Option<String> => "m:CaracteristicasContenedor",
    identificador_contenedor: Option<String> => "m:IdentificadorContenedor",
    condicion_contenedor: Option<String> => "m:CondicionContenedor",
    tara: i64 => "m:Tara",
    peso_bruto: crate::FixedDecimal => "m:PesoBruto",
    numero_precinto_origen: Option<String> => "m:NumeroPrecintoOrigen",
    fecha_vencimiento_contenedor: String => "m:FechaVencimientoContenedor",
    acep: Option<String> => "m:Acep",
    codigo_puerto_embarque: Option<String> => "m:CodigoPuertoEmbarque",
    fecha_embarque: String => "m:FechaEmbarque",
    fecha_carga_lugar_origen: String => "m:FechaCargaLugarOrigen",
    codigo_lugar_origen: Option<String> => "m:CodigoLugarOrigen",
    codigo_pais_lugar_origen: Option<String> => "m:CodigoPaisLugarOrigen",
    codigo_puerto_descarga: Option<String> => "m:CodigoPuertoDescarga",
    fecha_descarga: String => "m:FechaDescarga",
    comentario: Option<String> => "m:Comentario",
    codigo_aduana: Option<String> => "m:CodigoAduana",
    codigo_lugar_operativo_descarga: Option<String> => "m:CodigoLugarOperativoDescarga",
} []);

record!(RegistrarViajeResponse "RegistrarViajeResponse" [] {
    registrar_viaje_result: Option<InfoAnticipadaMaritimaRta> => "m:RegistrarViajeResult",
} []);

record!(InfoAnticipadaMaritimaRta "InfoAnticipadaMaritimaRta" [] {
    lista_errores: Option<ArrayOfDgaMensajeSistemaReducido> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
    identificador_viaje: Option<String> => "m:IdentificadorViaje",
} []);

record!(ArrayOfDgaMensajeSistemaReducido "ArrayOfDgaMensajeSistemaReducido" [] {
    detalle_error: Vec<crate::Nillable<DgaMensajeSistemaReducido>> => "m:DetalleError",
} []);

record!(DgaMensajeSistemaReducido "DgaMensajeSistemaReducido" [] {
    codigo: crate::Nillable<i32> => "m:Codigo",
    descripcion: Option<String> => "m:Descripcion",
    descripcion_adicional: Option<String> => "m:DescripcionAdicional",
} []);

record!(RectificarViaje "RectificarViaje" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_rectificar_viaje: Option<RectificarViajeParams> => "m:argRectificarViaje",
} []);

record!(RectificarViajeParams "RectificarViajeParams" [] {
    id_transaccion: Option<String> => "m:IdTransaccion",
    informacion_anticipada_maritima_doc: Option<RectificarViajeDoc> => "m:InformacionAnticipadaMaritimaDoc",
} []);

record!(RectificarViajeDoc "RectificarViajeDoc" [] {
    identificador_viaje_anterior: Option<String> => "m:IdentificadorViajeAnterior",
    identificador_medio_transporte: Option<String> => "m:IdentificadorMedioTransporte",
    codigo_pais_procedencia: Option<String> => "m:CodigoPaisProcedencia",
    codigo_puerto_origen: Option<String> => "m:CodigoPuertoOrigen",
    codigo_pais_fin_viaje: Option<String> => "m:CodigoPaisFinViaje",
    indicador_importacion_exportacion: Option<String> => "m:IndicadorImportacionExportacion",
    fecha_inicio_viaje: String => "m:FechaInicioViaje",
    fecha_arribo: String => "m:FechaArribo",
    indicador_transporte_vacio: Option<String> => "m:IndicadorTransporteVacio",
    indicador_mercaderia_abordo: Option<String> => "m:IndicadorMercaderiaAbordo",
    designacion_transportista: Option<String> => "m:DesignacionTransportista",
    codigo_pais_transportista: Option<String> => "m:CodigoPaisTransportista",
    codigo_nacionalidad_mediode_transporte: Option<String> => "m:CodigoNacionalidadMediodeTransporte",
    codigo_lugar_operativo: Option<String> => "m:CodigoLugarOperativo",
    codigo_aduana: Option<String> => "m:CodigoAduana",
    nombre_capitan_buque: Option<String> => "m:NombreCapitanBuque",
    tipo_identificador_capitan: Option<String> => "m:TipoIdentificadorCapitan",
    numero_identificador_capitan: Option<String> => "m:NumeroIdentificadorCapitan",
    codigo_pais_emisor_identificador_capitan: Option<String> => "m:CodigoPaisEmisorIdentificadorCapitan",
    comentario: Option<String> => "m:Comentario",
    ata_cbc_viaje: Option<ArrayOfAtaCbc> => "m:AtaCbcViaje",
    contenedores_vacios_correo: Option<ArrayOfContenedor> => "m:ContenedoresVaciosCorreo",
    identificador_viaje: Option<String> => "m:IdentificadorViaje",
} []);

record!(RectificarViajeResponse "RectificarViajeResponse" [] {
    rectificar_viaje_result: Option<InfoAnticipadaMaritimaRta> => "m:RectificarViajeResult",
} []);

record!(RegistrarTitulosCbc "RegistrarTitulosCbc" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_registrar_titulos_cbc: Option<RegistrarTitulosCbcParams> => "m:argRegistrarTitulosCBC",
} []);

record!(RegistrarTitulosCbcParams "RegistrarTitulosCbcParams" [] {
    id_transaccion: Option<String> => "m:IdTransaccion",
    informacion_titulos_doc: Option<InformacionTitulosDoc> => "m:InformacionTitulosDoc",
} []);

record!(InformacionTitulosDoc "InformacionTitulosDoc" [] {
    identificador_viaje: Option<String> => "m:IdentificadorViaje",
    titulos: Option<ArrayOfTitulo> => "m:Titulos",
    contenedores_vacios_correo: Option<ArrayOfContenedor> => "m:ContenedoresVaciosCorreo",
} []);

record!(ArrayOfTitulo "ArrayOfTitulo" [] {
    titulo: Vec<crate::Nillable<Titulo>> => "m:Titulo",
} []);

record!(Titulo "Titulo" [] {
    fecha_embarque: String => "m:FechaEmbarque",
    codigo_puerto_embarque: Option<String> => "m:CodigoPuertoEmbarque",
    fecha_carga_lugar_origen: String => "m:FechaCargaLugarOrigen",
    lugar_origen: Option<String> => "m:LugarOrigen",
    codigo_pais_lugar_origen: Option<String> => "m:CodigoPaisLugarOrigen",
    numero_conocimiento: Option<String> => "m:NumeroConocimiento",
    codigo_puerto_trasbordo: Option<String> => "m:CodigoPuertoTrasbordo",
    codigo_puerto_descarga: Option<String> => "m:CodigoPuertoDescarga",
    fecha_descarga: String => "m:FechaDescarga",
    codigo_pais_destino: Option<String> => "m:CodigoPaisDestino",
    marca_bultos: Option<String> => "m:MarcaBultos",
    consignatario: Option<String> => "m:Consignatario",
    notificar_a: Option<String> => "m:NotificarA",
    indicador_consolidado: Option<String> => "m:IndicadorConsolidado",
    indicador_transito_trasbordo: Option<String> => "m:IndicadorTransitoTrasbordo",
    tipo_documento_destinatario_mercaderia: Option<String> => "m:TipoDocumentoDestinatarioMercaderia",
    identificador_destinatario_mercaderia: i64 => "m:IdentificadorDestinatarioMercaderia",
    codigo_pais_emision_pasaporte_destinatario: Option<String> => "m:CodigoPaisEmisionPasaporteDestinatario",
    posicion_arancelaria: Option<String> => "m:PosicionArancelaria",
    indicador_operador_logistico_seguro: Option<String> => "m:IndicadorOperadorLogisticoSeguro",
    indicador_transito_monitoreado: Option<String> => "m:IndicadorTransitoMonitoreado",
    indicador_renar: Option<String> => "m:IndicadorRenar",
    razon_social_fowarder_exterior: Option<String> => "m:RazonSocialFowarderExterior",
    indicador_tributario_forwarder_exterior: Option<String> => "m:IndicadorTributarioForwarderExterior",
    codigo_pais_emisor_identificador_forwarder_exterior: Option<String> => "m:CodigoPaisEmisorIdentificadorForwarderExterior",
    comentario: Option<String> => "m:Comentario",
    codigo_lugar_operativo_descarga: Option<String> => "m:CodigoLugarOperativoDescarga",
    codigo_aduana_descarga: Option<String> => "m:CodigoAduanaDescarga",
    mercaderias: Option<ArrayOfLineaMercaderia> => "m:Mercaderias",
    contenedores: Option<ArrayOfContenedor> => "m:Contenedores",
} []);

record!(ArrayOfLineaMercaderia "ArrayOfLineaMercaderia" [] {
    linea_mercaderia: Vec<crate::Nillable<LineaMercaderia>> => "m:LineaMercaderia",
} []);

record!(LineaMercaderia "LineaMercaderia" [] {
    numero_linea: i32 => "m:NumeroLinea",
    codigo_embalaje: Option<String> => "m:CodigoEmbalaje",
    tipo_embalaje: Option<String> => "m:TipoEmbalaje",
    condicion_contenedor: Option<String> => "m:CondicionContenedor",
    cantidad_manifestada: i32 => "m:CantidadManifestada",
    peso_volumen_manifestado: crate::FixedDecimal => "m:PesoVolumenManifestado",
    descripcion_mercaderia: Option<String> => "m:DescripcionMercaderia",
    numero_bultos: Option<String> => "m:NumeroBultos",
    tipo_carga: Option<String> => "m:TipoCarga",
    comentario: Option<String> => "m:Comentario",
} []);

record!(RegistrarTitulosCbcResponse "RegistrarTitulosCbcResponse" [] {
    registrar_titulos_cbc_result: Option<InfoAnticipadaMaritimaRta> => "m:RegistrarTitulosCbcResult",
} []);

record!(RectificarTitulosCbc "RectificarTitulosCbc" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_rectificar_titulos_cbc: Option<RectificarTitulosCbcParams> => "m:argRectificarTitulosCBC",
} []);

record!(RectificarTitulosCbcParams "RectificarTitulosCbcParams" [] {
    id_transaccion: Option<String> => "m:IdTransaccion",
    informacion_titulos_doc: Option<InformacionTitulosDoc> => "m:InformacionTitulosDoc",
} []);

record!(RectificarTitulosCbcResponse "RectificarTitulosCbcResponse" [] {
    rectificar_titulos_cbc_result: Option<InfoAnticipadaMaritimaRta> => "m:RectificarTitulosCbcResult",
} []);

record!(EliminarTitulosCbc "EliminarTitulosCbc" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_eliminar_titulos_cbc: Option<EliminarTitulosCbcParams> => "m:argEliminarTitulosCbc",
} []);

record!(EliminarTitulosCbcParams "EliminarTitulosCbcParams" [] {
    id_transaccion: Option<String> => "m:IdTransaccion",
    informacion_titulos_doc: Option<EliminarTitulosCbcDoc> => "m:InformacionTitulosDoc",
} []);

record!(EliminarTitulosCbcDoc "EliminarTitulosCbcDoc" [] {
    identificador_viaje: Option<String> => "m:IdentificadorViaje",
    puertos_conocimientos: Option<ArrayOfPuertoConocimiento> => "m:PuertosConocimientos",
    identificadores_contenedores_vacios_correo: Option<ArrayOfIdentificadorContenedorVacioCorreo> => "m:IdentificadoresContenedoresVaciosCorreo",
} []);

record!(ArrayOfPuertoConocimiento "ArrayOfPuertoConocimiento" [] {
    puerto_conocimiento: Vec<crate::Nillable<PuertoConocimiento>> => "m:PuertoConocimiento",
} []);

record!(PuertoConocimiento "PuertoConocimiento" [] {
    codigo_puerto_embarque: Option<String> => "m:CodigoPuertoEmbarque",
    numero_conocimiento: Option<String> => "m:NumeroConocimiento",
} []);

record!(ArrayOfIdentificadorContenedorVacioCorreo "ArrayOfIdentificadorContenedorVacioCorreo" [] {
    identificador_contenedor_vacio_correo: Vec<crate::Nillable<IdentificadorContenedorVacioCorreo>> => "m:IdentificadorContenedorVacioCorreo",
} []);

record!(IdentificadorContenedorVacioCorreo "IdentificadorContenedorVacioCorreo" [] {
    id: Option<String> => "m:Id",
} []);

record!(EliminarTitulosCbcResponse "EliminarTitulosCbcResponse" [] {
    eliminar_titulos_cbc_result: Option<InfoAnticipadaMaritimaRta> => "m:EliminarTitulosCbcResult",
} []);

record!(RegistrarTitulosDesconsolidador "RegistrarTitulosDesconsolidador" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_registrar_titulos_desconsolidador: Option<RegistrarTitulosDesconsolidadorParams> => "m:argRegistrarTitulosDesconsolidador",
} []);

record!(RegistrarTitulosDesconsolidadorParams "RegistrarTitulosDesconsolidadorParams" [] {
    id_transaccion: Option<String> => "m:IdTransaccion",
    informacion_titulos_desconsolidador_doc: Option<RegistrarTitulosDesconsolidadorDoc> => "m:InformacionTitulosDesconsolidadorDoc",
} []);

record!(RegistrarTitulosDesconsolidadorDoc "RegistrarTitulosDesconsolidadorDoc" [] {
    identificador_viaje: Option<String> => "m:IdentificadorViaje",
    titulos_desconsolidador: Option<ArrayOfTituloDesconsolidador> => "m:TitulosDesconsolidador",
} []);

record!(ArrayOfTituloDesconsolidador "ArrayOfTituloDesconsolidador" [] {
    titulo_desconsolidador: Vec<crate::Nillable<TituloDesconsolidador>> => "m:TituloDesconsolidador",
} []);

record!(TituloDesconsolidador "TituloDesconsolidador" [] {
    fecha_embarque: String => "m:FechaEmbarque",
    codigo_puerto_embarque: Option<String> => "m:CodigoPuertoEmbarque",
    fecha_carga_lugar_origen: String => "m:FechaCargaLugarOrigen",
    lugar_origen: Option<String> => "m:LugarOrigen",
    codigo_pais_lugar_origen: Option<String> => "m:CodigoPaisLugarOrigen",
    numero_conocimiento: Option<String> => "m:NumeroConocimiento",
    codigo_puerto_trasbordo: Option<String> => "m:CodigoPuertoTrasbordo",
    codigo_puerto_descarga: Option<String> => "m:CodigoPuertoDescarga",
    fecha_descarga: String => "m:FechaDescarga",
    codigo_pais_destino: Option<String> => "m:CodigoPaisDestino",
    marca_bultos: Option<String> => "m:MarcaBultos",
    consignatario: Option<String> => "m:Consignatario",
    notificar_a: Option<String> => "m:NotificarA",
    indicador_consolidado: Option<String> => "m:IndicadorConsolidado",
    indicador_transito_trasbordo: Option<String> => "m:IndicadorTransitoTrasbordo",
    tipo_documento_destinatario_mercaderia: Option<String> => "m:TipoDocumentoDestinatarioMercaderia",
    identificador_destinatario_mercaderia: i64 => "m:IdentificadorDestinatarioMercaderia",
    codigo_pais_emision_pasaporte_destinatario: Option<String> => "m:CodigoPaisEmisionPasaporteDestinatario",
    posicion_arancelaria: Option<String> => "m:PosicionArancelaria",
    indicador_operador_logistico_seguro: Option<String> => "m:IndicadorOperadorLogisticoSeguro",
    indicador_transito_monitoreado: Option<String> => "m:IndicadorTransitoMonitoreado",
    indicador_renar: Option<String> => "m:IndicadorRenar",
    razon_social_fowarder_exterior: Option<String> => "m:RazonSocialFowarderExterior",
    indicador_tributario_forwarder_exterior: Option<String> => "m:IndicadorTributarioForwarderExterior",
    codigo_pais_emisor_identificador_forwarder_exterior: Option<String> => "m:CodigoPaisEmisorIdentificadorForwarderExterior",
    comentario: Option<String> => "m:Comentario",
    codigo_lugar_operativo_descarga: Option<String> => "m:CodigoLugarOperativoDescarga",
    codigo_aduana_descarga: Option<String> => "m:CodigoAduanaDescarga",
    mercaderias: Option<ArrayOfLineaMercaderia> => "m:Mercaderias",
    contenedores: Option<ArrayOfContenedor> => "m:Contenedores",
    identificador_titulo_madre: Option<String> => "m:IdentificadorTituloMadre",
} []);

record!(RegistrarTitulosDesconsolidadorResponse "RegistrarTitulosDesconsolidadorResponse" [] {
    registrar_titulos_desconsolidador_result: Option<InfoAnticipadaMaritimaRta> => "m:RegistrarTitulosDesconsolidadorResult",
} []);

record!(RectificarTitulosDesconsolidador "RectificarTitulosDesconsolidador" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_rectificar_titulos_desconsolidador: Option<RectificarTitulosDesconsolidadorParams> => "m:argRectificarTitulosDesconsolidador",
} []);

record!(RectificarTitulosDesconsolidadorParams "RectificarTitulosDesconsolidadorParams" [] {
    id_transaccion: Option<String> => "m:IdTransaccion",
    informacion_titulos_desconsolidador_doc: Option<RectificarTitulosDesconsolidadorDoc> => "m:InformacionTitulosDesconsolidadorDoc",
} []);

record!(RectificarTitulosDesconsolidadorDoc "RectificarTitulosDesconsolidadorDoc" [] {
    identificador_viaje: Option<String> => "m:IdentificadorViaje",
    titulos_desconsolidador: Option<ArrayOfTituloDesconsolidador> => "m:TitulosDesconsolidador",
} []);

record!(RectificarTitulosDesconsolidadorResponse "RectificarTitulosDesconsolidadorResponse" [] {
    rectificar_titulos_desconsolidador_result: Option<InfoAnticipadaMaritimaRta> => "m:RectificarTitulosDesconsolidadorResult",
} []);

record!(EliminarTitulosDesconsolidador "EliminarTitulosDesconsolidador" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_eliminar_titulos_desconsolidador: Option<EliminarTitulosDesconsolidadorParams> => "m:argEliminarTitulosDesconsolidador",
} []);

record!(EliminarTitulosDesconsolidadorParams "EliminarTitulosDesconsolidadorParams" [] {
    id_transaccion: Option<String> => "m:IdTransaccion",
    informacion_titulos_desconsolidador_doc: Option<EliminarTitulosDesconsolidadorDoc> => "m:InformacionTitulosDesconsolidadorDoc",
} []);

record!(EliminarTitulosDesconsolidadorDoc "EliminarTitulosDesconsolidadorDoc" [] {
    identificador_viaje: Option<String> => "m:IdentificadorViaje",
    puertos_conocimientos: Option<ArrayOfPuertoConocimiento> => "m:PuertosConocimientos",
} []);

record!(EliminarTitulosDesconsolidadorResponse "EliminarTitulosDesconsolidadorResponse" [] {
    eliminar_titulos_desconsolidador_result: Option<InfoAnticipadaMaritimaRta> => "m:EliminarTitulosDesconsolidadorResult",
} []);

record!(CerrarViaje "CerrarViaje" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_cerrar_viaje: Option<CerrarViajeParams> => "m:argCerrarViaje",
} []);

record!(CerrarViajeParams "CerrarViajeParams" [] {
    id_transaccion: Option<String> => "m:IdTransaccion",
    informacion_cierre_doc: Option<InformacionCierreDoc> => "m:InformacionCierreDoc",
} []);

record!(InformacionCierreDoc "InformacionCierreDoc" [] {
    identificador_viaje: Option<String> => "m:IdentificadorViaje",
} []);

record!(CerrarViajeResponse "CerrarViajeResponse" [] {
    cerrar_viaje_result: Option<InfoAnticipadaMaritimaRta> => "m:CerrarViajeResult",
} []);

record!(RegistrarPeboMgc "RegistrarPeboMGC" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_registrar_pebo_mgc: Option<RegistrarPeboMgcParams> => "m:argRegistrarPeboMGC",
} []);

record!(RegistrarPeboMgcParams "RegistrarPeboMGCParams" [] {
    id_transaccion: Option<String> => "m:IdTransaccion",
    informacion_titulos_pebo_mgc_doc: Option<InformacionTitulosPeboMgcDoc> => "m:InformacionTitulosPeboMGCDoc",
} []);

record!(InformacionTitulosPeboMgcDoc "InformacionTitulosPeboMGCDoc" [] {
    identificador_viaje: Option<String> => "m:IdentificadorViaje",
    titulos: Option<ArrayOfTituloPeboMgc> => "m:Titulos",
    contenedores_vacios_correo: Option<ArrayOfContenedorPeboMgc> => "m:ContenedoresVaciosCorreo",
} []);

record!(ArrayOfTituloPeboMgc "ArrayOfTituloPeboMGC" [] {
    titulo_pebo_mgc: Vec<crate::Nillable<TituloPeboMgc>> => "m:TituloPeboMGC",
} []);

record!(TituloPeboMgc "TituloPeboMGC" [] {
    fecha_embarque: String => "m:FechaEmbarque",
    codigo_puerto_embarque: Option<String> => "m:CodigoPuertoEmbarque",
    fecha_carga_lugar_origen: String => "m:FechaCargaLugarOrigen",
    lugar_origen: Option<String> => "m:LugarOrigen",
    codigo_pais_lugar_origen: Option<String> => "m:CodigoPaisLugarOrigen",
    numero_conocimiento: Option<String> => "m:NumeroConocimiento",
    codigo_puerto_trasbordo: Option<String> => "m:CodigoPuertoTrasbordo",
    codigo_puerto_descarga: Option<String> => "m:CodigoPuertoDescarga",
    fecha_descarga: String => "m:FechaDescarga",
    codigo_pais_destino: Option<String> => "m:CodigoPaisDestino",
    marca_bultos: Option<String> => "m:MarcaBultos",
    indicador_consolidado: Option<String> => "m:IndicadorConsolidado",
    indicador_transito_trasbordo: Option<String> => "m:IndicadorTransitoTrasbordo",
    posicion_arancelaria: Option<String> => "m:PosicionArancelaria",
    indicador_operador_logistico_seguro: Option<String> => "m:IndicadorOperadorLogisticoSeguro",
    indicador_transito_monitoreado: Option<String> => "m:IndicadorTransitoMonitoreado",
    indicador_renar: Option<String> => "m:IndicadorRenar",
    razon_social_fowarder_exterior: Option<String> => "m:RazonSocialFowarderExterior",
    indicador_tributario_forwarder_exterior: Option<String> => "m:IndicadorTributarioForwarderExterior",
    codigo_pais_emisor_identificador_forwarder_exterior: Option<String> => "m:CodigoPaisEmisorIdentificadorForwarderExterior",
    comentario: Option<String> => "m:Comentario",
    mercaderias: Option<ArrayOfLineaMercaderia> => "m:Mercaderias",
    contenedores: Option<ArrayOfContenedorPeboMgc> => "m:Contenedores",
} []);

record!(ArrayOfContenedorPeboMgc "ArrayOfContenedorPeboMGC" [] {
    contenedor_pebo_mgc: Vec<crate::Nillable<ContenedorPeboMgc>> => "m:ContenedorPeboMGC",
} []);

record!(ContenedorPeboMgc "ContenedorPeboMGC" [] {
    cuit_ata_operador_contenedor: i64 => "m:CuitAtaOperadorContenedor",
    caracteristicas_contenedor: Option<String> => "m:CaracteristicasContenedor",
    identificador_contenedor: Option<String> => "m:IdentificadorContenedor",
    condicion_contenedor: Option<String> => "m:CondicionContenedor",
    tara: i64 => "m:Tara",
    peso_bruto: crate::FixedDecimal => "m:PesoBruto",
    numero_precinto_origen: Option<String> => "m:NumeroPrecintoOrigen",
    fecha_vencimiento_contenedor: String => "m:FechaVencimientoContenedor",
    acep: Option<String> => "m:Acep",
    codigo_puerto_embarque: Option<String> => "m:CodigoPuertoEmbarque",
    fecha_embarque: String => "m:FechaEmbarque",
    fecha_carga_lugar_origen: String => "m:FechaCargaLugarOrigen",
    codigo_lugar_origen: Option<String> => "m:CodigoLugarOrigen",
    codigo_pais_lugar_origen: Option<String> => "m:CodigoPaisLugarOrigen",
    codigo_puerto_descarga: Option<String> => "m:CodigoPuertoDescarga",
    fecha_descarga: String => "m:FechaDescarga",
    comentario: Option<String> => "m:Comentario",
} []);

record!(RegistrarPeboMgcResponse "RegistrarPeboMGCResponse" [] {
    registrar_pebo_mgc_result: Option<InfoAnticipadaMaritimaRta> => "m:RegistrarPeboMGCResult",
} []);

record!(EliminarPeboMgc "EliminarPeboMGC" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_eliminar_pebo_mgc: Option<EliminarPeboMgcParams> => "m:argEliminarPeboMGC",
} []);

record!(EliminarPeboMgcParams "EliminarPeboMGCParams" [] {
    id_transaccion: Option<String> => "m:IdTransaccion",
    informacion_pebo_mgc_doc: Option<EliminarPeboMgcDoc> => "m:InformacionPeboMGCDoc",
} []);

record!(EliminarPeboMgcDoc "EliminarPeboMGCDoc" [] {
    identificador_viaje: Option<String> => "m:IdentificadorViaje",
    puertos_conocimientos: Option<ArrayOfPuertoConocimiento> => "m:PuertosConocimientos",
    identificadores_contenedores_vacios_correo: Option<ArrayOfIdentificadorContenedorVacioCorreo> => "m:IdentificadoresContenedoresVaciosCorreo",
} []);

record!(EliminarPeboMgcResponse "EliminarPeboMGCResponse" [] {
    eliminar_pebo_mgc_result: Option<InfoAnticipadaMaritimaRta> => "m:EliminarPeboMGCResult",
} []);

record!(Dummy "Dummy" [] {

} []);

record!(DummyResponse "DummyResponse" [] {
    dummy_result: Option<ResultadoEjecucionDummy> => "m:DummyResult",
} []);

record!(ResultadoEjecucionDummy "ResultadoEjecucionDummy" [] {
    app_server: Option<String> => "m:AppServer",
    db_server: Option<String> => "m:DbServer",
    auth_server: Option<String> => "m:AuthServer",
} []);

operation!(RegistrarViaje => RegistrarViajeResponse, "RegistrarViaje", "m:RegistrarViaje", "RegistrarViajeResponse", "Ar.Gob.Afip.Dga.Org.wgesinformacionanticipada/RegistrarViaje", true, true);
operation!(RectificarViaje => RectificarViajeResponse, "RectificarViaje", "m:RectificarViaje", "RectificarViajeResponse", "Ar.Gob.Afip.Dga.Org.wgesinformacionanticipada/RectificarViaje", true, true);
operation!(RegistrarTitulosCbc => RegistrarTitulosCbcResponse, "RegistrarTitulosCbc", "m:RegistrarTitulosCbc", "RegistrarTitulosCbcResponse", "Ar.Gob.Afip.Dga.Org.wgesinformacionanticipada/RegistrarTitulosCbc", true, true);
operation!(RectificarTitulosCbc => RectificarTitulosCbcResponse, "RectificarTitulosCbc", "m:RectificarTitulosCbc", "RectificarTitulosCbcResponse", "Ar.Gob.Afip.Dga.Org.wgesinformacionanticipada/RectificarTitulosCbc", true, true);
operation!(EliminarTitulosCbc => EliminarTitulosCbcResponse, "EliminarTitulosCbc", "m:EliminarTitulosCbc", "EliminarTitulosCbcResponse", "Ar.Gob.Afip.Dga.Org.wgesinformacionanticipada/EliminarTitulosCbc", true, true);
operation!(RegistrarTitulosDesconsolidador => RegistrarTitulosDesconsolidadorResponse, "RegistrarTitulosDesconsolidador", "m:RegistrarTitulosDesconsolidador", "RegistrarTitulosDesconsolidadorResponse", "Ar.Gob.Afip.Dga.Org.wgesinformacionanticipada/RegistrarTitulosDesconsolidador", true, true);
operation!(RectificarTitulosDesconsolidador => RectificarTitulosDesconsolidadorResponse, "RectificarTitulosDesconsolidador", "m:RectificarTitulosDesconsolidador", "RectificarTitulosDesconsolidadorResponse", "Ar.Gob.Afip.Dga.Org.wgesinformacionanticipada/RectificarTitulosDesconsolidador", true, true);
operation!(EliminarTitulosDesconsolidador => EliminarTitulosDesconsolidadorResponse, "EliminarTitulosDesconsolidador", "m:EliminarTitulosDesconsolidador", "EliminarTitulosDesconsolidadorResponse", "Ar.Gob.Afip.Dga.Org.wgesinformacionanticipada/EliminarTitulosDesconsolidador", true, true);
operation!(CerrarViaje => CerrarViajeResponse, "CerrarViaje", "m:CerrarViaje", "CerrarViajeResponse", "Ar.Gob.Afip.Dga.Org.wgesinformacionanticipada/CerrarViaje", true, true);
operation!(RegistrarPeboMgc => RegistrarPeboMgcResponse, "RegistrarPeboMGC", "m:RegistrarPeboMGC", "RegistrarPeboMGCResponse", "Ar.Gob.Afip.Dga.Org.wgesinformacionanticipada/RegistrarPeboMGC", true, true);
operation!(EliminarPeboMgc => EliminarPeboMgcResponse, "EliminarPeboMGC", "m:EliminarPeboMGC", "EliminarPeboMGCResponse", "Ar.Gob.Afip.Dga.Org.wgesinformacionanticipada/EliminarPeboMGC", true, true);
operation!(Dummy => DummyResponse, "Dummy", "m:Dummy", "DummyResponse", "Ar.Gob.Afip.Dga.Org.wgesinformacionanticipada/Dummy", false, false);
