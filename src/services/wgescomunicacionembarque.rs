//! Typed wgescomunicacionembarque requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wgescomunicacionembarque",
    namespace: "Ar.Gob.Afip.Dga.wgescomunicacionembarque",
    sandbox: "https://wsaduhomoext.afip.gob.ar/DIAV2/wgescomunicacionembarque/wgescomunicacionembarque.asmx",
    production: "https://webservicesadu.arca.gob.ar/DIAV2/wgescomunicacionembarque/wgescomunicacionembarque.asmx",
    ticket: "",
    extra_namespaces: "",
    soap12: false,
};

record!(RegistrarCaratula "RegistrarCaratula" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_registrar_caratula: Option<RegistrarCaratulaRequest> => "m:argRegistrarCaratula",
} []);

record!(WsAutenticacionEmpresa "WSAutenticacionEmpresa" ["m:Token" => "token", "m:Sign" => "sign", "m:CuitEmpresaConectada" => "cuit"] {
    tipo_agente: Option<String> => "m:TipoAgente",
    rol: Option<String> => "m:Rol",
} []);

record!(RegistrarCaratulaRequest "RegistrarCaratulaRequest" [] {
    caratula: Option<Caratula> => "m:Caratula",
} []);

record!(Caratula "Caratula" [] {
    identificador_buque: Option<String> => "m:IdentificadorBuque",
    codigo_aduana: Option<String> => "m:CodigoAduana",
    codigo_lugar_operativo: Option<String> => "m:CodigoLugarOperativo",
    fecha_arribo: String => "m:FechaArribo",
    fecha_zarpada: String => "m:FechaZarpada",
    via: Option<String> => "m:Via",
    nombre_medio_transporte: Option<String> => "m:NombreMedioTransporte",
    puerto_destino: Option<String> => "m:PuertoDestino",
    numero_viaje: Option<String> => "m:NumeroViaje",
    itinerario: Option<ArrayOfPuerto> => "m:Itinerario",
} []);

record!(ArrayOfPuerto "ArrayOfPuerto" [] {
    puerto: Vec<crate::Nillable<Puerto>> => "m:Puerto",
} []);

record!(Puerto "Puerto" [] {
    codigo_puerto: Option<String> => "m:CodigoPuerto",
} []);

record!(RegistrarCaratulaResponse "RegistrarCaratulaResponse" [] {
    registrar_caratula_result: Option<RegistrarEmbarqueRta> => "m:RegistrarCaratulaResult",
} []);

record!(RegistrarEmbarqueRta "RegistrarEmbarqueRta" [] {
    lista_errores: Option<ArrayOfDgaMensajeSistemaReducido> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
} []);

record!(ArrayOfDgaMensajeSistemaReducido "ArrayOfDgaMensajeSistemaReducido" [] {
    detalle_error: Vec<crate::Nillable<DgaMensajeSistemaReducido>> => "m:DetalleError",
} []);

record!(DgaMensajeSistemaReducido "DgaMensajeSistemaReducido" [] {
    codigo: crate::Nillable<i32> => "m:Codigo",
    descripcion: Option<String> => "m:Descripcion",
    descripcion_adicional: Option<String> => "m:DescripcionAdicional",
} []);

record!(RectificarCaratula "RectificarCaratula" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_rectificar_caratula: Option<RectificarCaratulaRequest> => "m:argRectificarCaratula",
} []);

record!(RectificarCaratulaRequest "RectificarCaratulaRequest" [] {
    caratula: Option<Caratula> => "m:Caratula",
    identificador_caratula: Option<String> => "m:IdentificadorCaratula",
} []);

record!(RectificarCaratulaResponse "RectificarCaratulaResponse" [] {
    rectificar_caratula_result: Option<RectificarEmbarqueRta> => "m:RectificarCaratulaResult",
} []);

record!(RectificarEmbarqueRta "RectificarEmbarqueRta" [] {
    lista_errores: Option<ArrayOfDgaMensajeSistemaReducido> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
} []);

record!(AnularCaratula "AnularCaratula" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_anular_caratula: Option<AnularCaratulaRequest> => "m:argAnularCaratula",
} []);

record!(AnularCaratulaRequest "AnularCaratulaRequest" [] {
    identificador_caratula: Option<String> => "m:IdentificadorCaratula",
} []);

record!(AnularCaratulaResponse "AnularCaratulaResponse" [] {
    anular_caratula_result: Option<AnularEmbarqueRta> => "m:AnularCaratulaResult",
} []);

record!(AnularEmbarqueRta "AnularEmbarqueRta" [] {
    lista_errores: Option<ArrayOfDgaMensajeSistemaReducido> => "m:ListaErrores",
    server: Option<String> => "m:Server",
    time_stamp: String => "m:TimeStamp",
} []);

record!(RegistrarCoem "RegistrarCOEM" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_registrar_coem: Option<RegistrarCoemRequest> => "m:argRegistrarCOEM",
} []);

record!(RegistrarCoemRequest "RegistrarCOEMRequest" [] {
    identificador_caratula: Option<String> => "m:IdentificadorCaratula",
    coem: Option<Coem> => "m:Coem",
} []);

record!(Coem "Coem" [] {
    contenedores_con_carga: Option<ArrayOfContenedorCarga> => "m:ContenedoresConCarga",
    contenedores_vacios: Option<ArrayOfContenedorVacio> => "m:ContenedoresVacios",
    mercaderias_sueltas: Option<ArrayOfMercaderiaSuelta> => "m:MercaderiasSueltas",
} []);

record!(ArrayOfContenedorCarga "ArrayOfContenedorCarga" [] {
    contenedor_carga: Vec<crate::Nillable<ContenedorCarga>> => "m:ContenedorCarga",
} []);

record!(ContenedorCarga "ContenedorCarga" [] {
    identificador_contenedor: Option<String> => "m:IdentificadorContenedor",
    cuit_ata: Option<String> => "m:CuitATA",
    tipo: Option<String> => "m:Tipo",
    peso: crate::FixedDecimal => "m:Peso",
    precintos: Option<ArrayOfPrecinto> => "m:Precintos",
    declaraciones: Option<ArrayOfDeclaracion> => "m:Declaraciones",
} []);

record!(ArrayOfPrecinto "ArrayOfPrecinto" [] {
    precinto: Vec<crate::Nillable<Precinto>> => "m:Precinto",
} []);

record!(Precinto "Precinto" [] {
    identificador_precinto: Option<String> => "m:IdentificadorPrecinto",
} []);

record!(ArrayOfDeclaracion "ArrayOfDeclaracion" [] {
    declaracion: Vec<crate::Nillable<Declaracion>> => "m:Declaracion",
} []);

record!(Declaracion "Declaracion" [] {
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
} []);

record!(ArrayOfContenedorVacio "ArrayOfContenedorVacio" [] {
    contenedor_vacio: Vec<crate::Nillable<ContenedorVacio>> => "m:ContenedorVacio",
} []);

record!(ContenedorVacio "ContenedorVacio" [] {
    identificador_contenedor: Option<String> => "m:IdentificadorContenedor",
    tipo: Option<String> => "m:Tipo",
    cuit_ata: Option<String> => "m:CuitATA",
    codigo_pais: Option<String> => "m:CodigoPais",
} []);

record!(ArrayOfMercaderiaSuelta "ArrayOfMercaderiaSuelta" [] {
    mercaderia_suelta: Vec<crate::Nillable<MercaderiaSuelta>> => "m:MercaderiaSuelta",
} []);

record!(MercaderiaSuelta "MercaderiaSuelta" [] {
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    cuit_ata: Option<String> => "m:CuitATA",
    autorizada_no_pre_cum: Option<String> => "m:AutorizadaNoPreCum",
    embalajes: Option<ArrayOfEmbalaje> => "m:Embalajes",
} []);

record!(ArrayOfEmbalaje "ArrayOfEmbalaje" [] {
    embalaje: Vec<crate::Nillable<Embalaje>> => "m:Embalaje",
} []);

record!(Embalaje "Embalaje" [] {
    codigo_embalaje: Option<String> => "m:CodigoEmbalaje",
    peso: crate::FixedDecimal => "m:Peso",
    cantidad_bultos: i32 => "m:CantidadBultos",
    cantidad_real: i64 => "m:CantidadReal",
} []);

record!(RegistrarCoemResponse "RegistrarCOEMResponse" [] {
    registrar_coem_result: Option<RegistrarEmbarqueRta> => "m:RegistrarCOEMResult",
} []);

record!(RectificarCoem "RectificarCOEM" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_rectificar_coem: Option<RectificarCoemRequest> => "m:argRectificarCOEM",
} []);

record!(RectificarCoemRequest "RectificarCOEMRequest" [] {
    identificador_caratula: Option<String> => "m:IdentificadorCaratula",
    identificador_coem: Option<String> => "m:IdentificadorCOEM",
    coem: Option<Coem> => "m:Coem",
} []);

record!(RectificarCoemResponse "RectificarCOEMResponse" [] {
    rectificar_coem_result: Option<RectificarEmbarqueRta> => "m:RectificarCOEMResult",
} []);

record!(AnularCoem "AnularCOEM" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_anular_coem: Option<AnularCoemRequest> => "m:argAnularCOEM",
} []);

record!(AnularCoemRequest "AnularCOEMRequest" [] {
    identificador_caratula: Option<String> => "m:IdentificadorCaratula",
    identificador_coem: Option<String> => "m:IdentificadorCOEM",
} []);

record!(AnularCoemResponse "AnularCOEMResponse" [] {
    anular_coem_result: Option<AnularEmbarqueRta> => "m:AnularCOEMResult",
} []);

record!(AnularSolicitud "AnularSolicitud" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_anular_solicitud: Option<AnularSolicitudRequest> => "m:argAnularSolicitud",
} []);

record!(AnularSolicitudRequest "AnularSolicitudRequest" [] {
    identificador_solicitud: i64 => "m:IdentificadorSolicitud",
    identificador_caratula: Option<String> => "m:IdentificadorCaratula",
    motivo_anulacion: Option<String> => "m:motivoAnulacion",
} []);

record!(AnularSolicitudResponse "AnularSolicitudResponse" [] {
    anular_solicitud_result: Option<AnularEmbarqueRta> => "m:AnularSolicitudResult",
} []);

record!(CerrarCoem "CerrarCOEM" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_cerrar_coem: Option<CerrarCoemRequest> => "m:argCerrarCOEM",
} []);

record!(CerrarCoemRequest "CerrarCOEMRequest" [] {
    identificador_caratula: Option<String> => "m:IdentificadorCaratula",
    identificador_coem: Option<String> => "m:IdentificadorCOEM",
} []);

record!(CerrarCoemResponse "CerrarCOEMResponse" [] {
    cerrar_coem_result: Option<RegistrarEmbarqueRta> => "m:CerrarCOEMResult",
} []);

record!(SolicitarCambioBuque "SolicitarCambioBuque" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_solicitar_cambio_buque: Option<SolicitarCambioBuqueRequest> => "m:argSolicitarCambioBuque",
} []);

record!(SolicitarCambioBuqueRequest "SolicitarCambioBuqueRequest" [] {
    identificador_caratula: Option<String> => "m:IdentificadorCaratula",
    identificador_buque: Option<String> => "m:IdentificadorBuque",
    nombre_medio_transporte: Option<String> => "m:NombreMedioTransporte",
} []);

record!(SolicitarCambioBuqueResponse "SolicitarCambioBuqueResponse" [] {
    solicitar_cambio_buque_result: Option<RegistrarEmbarqueRta> => "m:SolicitarCambioBuqueResult",
} []);

record!(SolicitarCambioFechas "SolicitarCambioFechas" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_solicitar_cambio_fechas: Option<SolicitarCambioFechasRequest> => "m:argSolicitarCambioFechas",
} []);

record!(SolicitarCambioFechasRequest "SolicitarCambioFechasRequest" [] {
    identificador_caratula: Option<String> => "m:IdentificadorCaratula",
    fecha_arribo: String => "m:FechaArribo",
    fecha_zarpada: String => "m:FechaZarpada",
    codigo_motivo: Option<String> => "m:CodigoMotivo",
    descripcion_motivo: Option<String> => "m:DescripcionMotivo",
} []);

record!(SolicitarCambioFechasResponse "SolicitarCambioFechasResponse" [] {
    solicitar_cambio_fechas_result: Option<RegistrarEmbarqueRta> => "m:SolicitarCambioFechasResult",
} []);

record!(SolicitarCambioLot "SolicitarCambioLOT" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_solicitar_cambio_lot: Option<SolicitarCambioLotRequest> => "m:argSolicitarCambioLOT",
} []);

record!(SolicitarCambioLotRequest "SolicitarCambioLOTRequest" [] {
    identificador_caratula: Option<String> => "m:IdentificadorCaratula",
    codigo_lugar_operativo: Option<String> => "m:CodigoLugarOperativo",
} []);

record!(SolicitarCambioLotResponse "SolicitarCambioLOTResponse" [] {
    solicitar_cambio_lot_result: Option<RegistrarEmbarqueRta> => "m:SolicitarCambioLOTResult",
} []);

record!(SolicitarNoABordo "SolicitarNoABordo" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_solicitar_no_a_bordo: Option<SolicitarNoABordoRequest> => "m:argSolicitarNoABordo",
} []);

record!(SolicitarNoABordoRequest "SolicitarNoABordoRequest" [] {
    identificador_caratula: Option<String> => "m:IdentificadorCaratula",
    identificador_coem: Option<String> => "m:IdentificadorCOEM",
    codigo_motivo: Option<String> => "m:CodigoMotivo",
    descripcion_motivo: Option<String> => "m:DescripcionMotivo",
    identificadores_contenedores_vacios: Option<ArrayOfContenedor> => "m:IdentificadoresContenedoresVacios",
    identificadores_contenedor_carga: Option<ArrayOfContenedor> => "m:IdentificadoresContenedorCarga",
    identificadores_declaraciones_mercaderia_suelta: Option<ArrayOfDeclaracion> => "m:IdentificadoresDeclaracionesMercaderiaSuelta",
} []);

record!(ArrayOfContenedor "ArrayOfContenedor" [] {
    contenedor: Vec<crate::Nillable<Contenedor>> => "m:Contenedor",
} []);

record!(Contenedor "Contenedor" [] {
    identificador_contenedor: Option<String> => "m:IdentificadorContenedor",
} []);

record!(SolicitarNoABordoResponse "SolicitarNoABordoResponse" [] {
    solicitar_no_a_bordo_result: Option<RegistrarEmbarqueRta> => "m:SolicitarNoABordoResult",
} []);

record!(SolicitarCierreCargaContoBulto "SolicitarCierreCargaContoBulto" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_solicitar_cierre_carga_conto_bulto: Option<SolicitarCierreCargaContoBultoRequest> => "m:argSolicitarCierreCargaContoBulto",
} []);

record!(SolicitarCierreCargaContoBultoRequest "SolicitarCierreCargaContoBultoRequest" [] {
    identificador_caratula: Option<String> => "m:IdentificadorCaratula",
    fecha_zarpada: String => "m:FechaZarpada",
    numero_viaje: Option<String> => "m:numeroViaje",
    declaraciones: Option<ArrayOfDeclaracionCont> => "m:Declaraciones",
} []);

record!(ArrayOfDeclaracionCont "ArrayOfDeclaracionCont" [] {
    declaracion_cont: Vec<crate::Nillable<DeclaracionCont>> => "m:DeclaracionCont",
} []);

record!(DeclaracionCont "DeclaracionCont" [] {
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    fecha_embarque: String => "m:FechaEmbarque",
} []);

record!(SolicitarCierreCargaContoBultoResponse "SolicitarCierreCargaContoBultoResponse" [] {
    solicitar_cierre_carga_conto_bulto_result: Option<RegistrarEmbarqueRta> => "m:SolicitarCierreCargaContoBultoResult",
} []);

record!(SolicitarCierreCargaGranel "SolicitarCierreCargaGranel" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_solicitar_cierre_carga_granel: Option<SolicitarCierreCargaGranelRequest> => "m:argSolicitarCierreCargaGranel",
} []);

record!(SolicitarCierreCargaGranelRequest "SolicitarCierreCargaGranelRequest" [] {
    identificador_caratula: Option<String> => "m:IdentificadorCaratula",
    fecha_zarpada: String => "m:FechaZarpada",
    numero_viaje: Option<String> => "m:numeroViaje",
    coems: Option<ArrayOfCoemGranel> => "m:Coems",
} []);

record!(ArrayOfCoemGranel "ArrayOfCoemGranel" [] {
    coem_granel: Vec<crate::Nillable<CoemGranel>> => "m:CoemGranel",
} []);

record!(CoemGranel "CoemGranel" [] {
    identificador_coem: Option<String> => "m:IdentificadorCoem",
    declaraciones: Option<ArrayOfDeclaracionGranel> => "m:Declaraciones",
} []);

record!(ArrayOfDeclaracionGranel "ArrayOfDeclaracionGranel" [] {
    declaracion_granel: Vec<crate::Nillable<DeclaracionGranel>> => "m:DeclaracionGranel",
} []);

record!(DeclaracionGranel "DeclaracionGranel" [] {
    identificador_declaracion: Option<String> => "m:IdentificadorDeclaracion",
    fecha_embarque: String => "m:FechaEmbarque",
    identificador_cierre_cumplido: Option<String> => "m:IdentificadorCierreCumplido",
    items: Option<ArrayOfItem> => "m:Items",
} []);

record!(ArrayOfItem "ArrayOfItem" [] {
    item: Vec<crate::Nillable<Item>> => "m:Item",
} []);

record!(Item "Item" [] {
    numero_item: i32 => "m:numeroItem",
    cantidad_real: crate::FixedDecimal => "m:cantidadReal",
    bultos: crate::FixedDecimal => "m:bultos",
    kilos: crate::FixedDecimal => "m:kilos",
    tipo_embalaje_item: Option<String> => "m:tipoEmbalajeItem",
} []);

record!(SolicitarCierreCargaGranelResponse "SolicitarCierreCargaGranelResponse" [] {
    solicitar_cierre_carga_granel_result: Option<RegistrarEmbarqueRta> => "m:SolicitarCierreCargaGranelResult",
} []);

record!(SolicitarAnulacionCoem "SolicitarAnulacionCOEM" [] {
    arg_ws_autenticacion_empresa: WsAutenticacionEmpresa => "m:argWSAutenticacionEmpresa",
    arg_solicitar_anulacion_coem: Option<SolicitarAnulacionCoemRequest> => "m:argSolicitarAnulacionCOEM",
} []);

record!(SolicitarAnulacionCoemRequest "SolicitarAnulacionCOEMRequest" [] {
    identificador_caratula: Option<String> => "m:IdentificadorCaratula",
    identificador_coem: Option<String> => "m:IdentificadorCOEM",
} []);

record!(SolicitarAnulacionCoemResponse "SolicitarAnulacionCOEMResponse" [] {
    solicitar_anulacion_coem_result: Option<RegistrarEmbarqueRta> => "m:SolicitarAnulacionCOEMResult",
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

operation!(RegistrarCaratula => RegistrarCaratulaResponse, "RegistrarCaratula", "m:RegistrarCaratula", "RegistrarCaratulaResponse", "Ar.Gob.Afip.Dga.wgescomunicacionembarque/RegistrarCaratula", true, true);
operation!(RectificarCaratula => RectificarCaratulaResponse, "RectificarCaratula", "m:RectificarCaratula", "RectificarCaratulaResponse", "Ar.Gob.Afip.Dga.wgescomunicacionembarque/RectificarCaratula", true, true);
operation!(AnularCaratula => AnularCaratulaResponse, "AnularCaratula", "m:AnularCaratula", "AnularCaratulaResponse", "Ar.Gob.Afip.Dga.wgescomunicacionembarque/AnularCaratula", true, true);
operation!(RegistrarCoem => RegistrarCoemResponse, "RegistrarCOEM", "m:RegistrarCOEM", "RegistrarCOEMResponse", "Ar.Gob.Afip.Dga.wgescomunicacionembarque/RegistrarCOEM", true, true);
operation!(RectificarCoem => RectificarCoemResponse, "RectificarCOEM", "m:RectificarCOEM", "RectificarCOEMResponse", "Ar.Gob.Afip.Dga.wgescomunicacionembarque/RectificarCOEM", true, true);
operation!(AnularCoem => AnularCoemResponse, "AnularCOEM", "m:AnularCOEM", "AnularCOEMResponse", "Ar.Gob.Afip.Dga.wgescomunicacionembarque/AnularCOEM", true, true);
operation!(AnularSolicitud => AnularSolicitudResponse, "AnularSolicitud", "m:AnularSolicitud", "AnularSolicitudResponse", "Ar.Gob.Afip.Dga.wgescomunicacionembarque/AnularSolicitud", true, true);
operation!(CerrarCoem => CerrarCoemResponse, "CerrarCOEM", "m:CerrarCOEM", "CerrarCOEMResponse", "Ar.Gob.Afip.Dga.wgescomunicacionembarque/CerrarCOEM", true, true);
operation!(SolicitarCambioBuque => SolicitarCambioBuqueResponse, "SolicitarCambioBuque", "m:SolicitarCambioBuque", "SolicitarCambioBuqueResponse", "Ar.Gob.Afip.Dga.wgescomunicacionembarque/SolicitarCambioBuque", true, true);
operation!(SolicitarCambioFechas => SolicitarCambioFechasResponse, "SolicitarCambioFechas", "m:SolicitarCambioFechas", "SolicitarCambioFechasResponse", "Ar.Gob.Afip.Dga.wgescomunicacionembarque/SolicitarCambioFechas", true, true);
operation!(SolicitarCambioLot => SolicitarCambioLotResponse, "SolicitarCambioLOT", "m:SolicitarCambioLOT", "SolicitarCambioLOTResponse", "Ar.Gob.Afip.Dga.wgescomunicacionembarque/SolicitarCambioLOT", true, true);
operation!(SolicitarNoABordo => SolicitarNoABordoResponse, "SolicitarNoABordo", "m:SolicitarNoABordo", "SolicitarNoABordoResponse", "Ar.Gob.Afip.Dga.wgescomunicacionembarque/SolicitarNoABordo", true, true);
operation!(SolicitarCierreCargaContoBulto => SolicitarCierreCargaContoBultoResponse, "SolicitarCierreCargaContoBulto", "m:SolicitarCierreCargaContoBulto", "SolicitarCierreCargaContoBultoResponse", "Ar.Gob.Afip.Dga.wgescomunicacionembarque/SolicitarCierreCargaContoBulto", true, true);
operation!(SolicitarCierreCargaGranel => SolicitarCierreCargaGranelResponse, "SolicitarCierreCargaGranel", "m:SolicitarCierreCargaGranel", "SolicitarCierreCargaGranelResponse", "Ar.Gob.Afip.Dga.wgescomunicacionembarque/SolicitarCierreCargaGranel", true, true);
operation!(SolicitarAnulacionCoem => SolicitarAnulacionCoemResponse, "SolicitarAnulacionCOEM", "m:SolicitarAnulacionCOEM", "SolicitarAnulacionCOEMResponse", "Ar.Gob.Afip.Dga.wgescomunicacionembarque/SolicitarAnulacionCOEM", true, true);
operation!(Dummy => DummyResponse, "Dummy", "m:Dummy", "DummyResponse", "Ar.Gob.Afip.Dga.wgescomunicacionembarque/Dummy", false, false);
