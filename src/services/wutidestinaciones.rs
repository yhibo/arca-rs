//! The ten detail lookups in section b of the [manual](https://www.arca.gob.ar/genericos/documentos/ManualDesarrollo_WutiDestinaciones.pdf#page=11)
//! can remove notifications from the pending queue. Reconcile uncertain outcomes.
//!
//! Typed wutidestinaciones requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wutidestinaciones",
    namespace: "ar.gov.afip.dia.serviciosweb.wutiDestinaciones",
    sandbox: "https://testdia.afip.gov.ar/Dia/Ws/wutiDestinaciones/wutiDestinaciones.asmx",
    production: "https://servicios3.arca.gob.ar/Dia/Ws/wutiDestinaciones/wutiDestinaciones.asmx",
    ticket: "",
    extra_namespaces: "",
    soap12: false,
};

record!(ListaSumariaNroVuelo "ListaSumariaNroVuelo" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arglista_sumaria_nro_vuelo: Option<ArgumentoSumaria> => "m:arglistaSumariaNroVuelo",
} []);

record!(Autenticacion "Autenticacion" ["m:Token" => "token", "m:Sign" => "sign", "m:Cuit" => "cuit"] {
    tipo_agente: Option<String> => "m:TipoAgente",
    rol: Option<String> => "m:Rol",
} []);

record!(ArgumentoSumaria "ArgumentoSumaria" [] {
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    id_sumaria: Option<String> => "m:IdSumaria",
} []);

record!(ListaSumariaNroVueloResponse "ListaSumariaNroVueloResponse" [] {
    lista_sumaria_nro_vuelo_result: Option<RtaListaSumariaNroVuelo> => "m:ListaSumariaNroVueloResult",
} []);

record!(RtaListaSumariaNroVuelo "RtaListaSumariaNroVuelo" [] {
    recibo: Option<Recibo> => "m:Recibo",
    sl_sumaria_nro_vuelo: Option<SlSumariaNroVuelo> => "m:SlSumariaNroVuelo",
} []);

record!(Recibo "Recibo" [] {
    cod_err: i32 => "m:CodErr",
    des_error: Option<String> => "m:DesError",
    desc_adic_err: Option<String> => "m:DescAdicErr",
} []);

record!(SlSumariaNroVuelo "SlSumariaNroVuelo" [] {
    identificador: Option<String> => "m:Identificador",
    numero_vuelo: Option<String> => "m:NumeroVuelo",
    aeropuerto_origen: Option<String> => "m:AeropuertoOrigen",
    fecha_partida: String => "m:FechaPartida",
    aeropuerto_llegada: Option<String> => "m:AeropuertoLlegada",
} []);

record!(ListaSumariaNoRel "ListaSumariaNoRel" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arglista_sumaria_no_rel: Option<ArgumentoSumaria> => "m:arglistaSumariaNoRel",
} []);

record!(ListaSumariaNoRelResponse "ListaSumariaNoRelResponse" [] {
    lista_sumaria_no_rel_result: Option<RtaListaSumariaNoRel> => "m:ListaSumariaNoRelResult",
} []);

record!(RtaListaSumariaNoRel "RtaListaSumariaNoRel" [] {
    recibo: Option<Recibo> => "m:Recibo",
    sl_sumaria_no_rel: Option<SlSumariaNoRel> => "m:SlSumariaNoRel",
} []);

record!(SlSumariaNoRel "SlSumariaNoRel" [] {
    identificador: Option<String> => "m:Identificador",
    codigo_habilitado: Option<String> => "m:CodigoHabilitado",
    cuit_habilitado: Option<String> => "m:CuitHabilitado",
    nombre_habilitado: Option<String> => "m:NombreHabilitado",
    medio_transporte: Option<String> => "m:MedioTransporte",
    indicador_desconsolidacion: Option<String> => "m:IndicadorDesconsolidacion",
    manifiesto_madre: Option<String> => "m:ManifiestoMadre",
    titulo_consolidado: Option<String> => "m:TituloConsolidado",
    fecha_arribo: String => "m:FechaArribo",
    indicador_transporte_vacio: Option<String> => "m:IndicadorTransporteVacio",
    indicador_mercaderia_bordo: Option<String> => "m:IndicadorMercaderiaBordo",
    pais_procedencia: Option<String> => "m:PaisProcedencia",
    nombre_transportista: Option<String> => "m:NombreTransportista",
    pais_transportista: Option<String> => "m:PaisTransportista",
    pais_medio_transporte: Option<String> => "m:PaisMedioTransporte",
    nombre_buque: Option<String> => "m:NombreBuque",
    matricula_medio_transporte: Option<String> => "m:MatriculaMedioTransporte",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    lugar_operativo_destino: Option<String> => "m:LugarOperativoDestino",
    lugar_giro: Option<String> => "m:LugarGiro",
    comentario: Option<String> => "m:Comentario",
    codigo_aduana_registro: Option<String> => "m:CodigoAduanaRegistro",
    codigo_aduana_o_deposito_destino: Option<String> => "m:CodigoAduanaODepositoDestino",
    codigo_estado: Option<String> => "m:CodigoEstado",
    ind_salida_bloqueada: Option<String> => "m:IndSalidaBloqueada",
    nro_viaje: Option<String> => "m:NroViaje",
    pem_as_asoc: Option<ArrayOfSlPemaAsoc> => "m:PEMAsAsoc",
    salidas_asociadas: Option<ArrayOfSlSalida> => "m:SalidasAsociadas",
    titulos: Option<ArrayOfSlTituloBase> => "m:Titulos",
    contenedores: Option<ArrayOfSlContenedor> => "m:Contenedores",
    linea_merca: Option<ArrayOfSlLineaMercaderia> => "m:LineaMerca",
} []);

record!(ArrayOfSlPemaAsoc "ArrayOfSlPEMAAsoc" [] {
    sl_pema_asoc: Vec<crate::Nillable<SlPemaAsoc>> => "m:SlPEMAAsoc",
} []);

record!(SlPemaAsoc "SlPEMAAsoc" [] {
    nro_pema: Option<String> => "m:NroPEMA",
    medio_transportador: Option<String> => "m:MedioTransportador",
} []);

record!(ArrayOfSlSalida "ArrayOfSlSalida" [] {
    sl_salida: Vec<crate::Nillable<SlSalida>> => "m:SlSalida",
} []);

record!(SlSalida "SlSalida" [] {
    nro_salida: Option<String> => "m:NroSalida",
    estado: Option<String> => "m:Estado",
    fecha: String => "m:Fecha",
    nro_pema: Option<String> => "m:NroPEMA",
    patentes: Option<SlPatentes> => "m:Patentes",
    cargas: Option<ArrayOfSlCarga> => "m:Cargas",
} []);

record!(SlPatentes "SlPatentes" [] {
    camion: Option<String> => "m:Camion",
    acoplado: Option<String> => "m:Acoplado",
    otros_vehiculos: Option<String> => "m:OtrosVehiculos",
    codigo_pais_camion: Option<String> => "m:CodigoPaisCamion",
} []);

record!(ArrayOfSlCarga "ArrayOfSlCarga" [] {
    sl_carga: Vec<crate::Nillable<SlCarga>> => "m:SlCarga",
} []);

record!(SlCarga "SlCarga" [] {
    ind_carga_suelta: Option<String> => "m:IndCargaSuelta",
    identificador_contenedor: Option<String> => "m:IdentificadorContenedor",
    tipo_embalaje: Option<String> => "m:TipoEmbalaje",
} []);

record!(ArrayOfSlTituloBase "ArrayOfSlTituloBase" [] {
    sl_titulo_base: Vec<crate::Nillable<SlTituloBase>> => "m:SlTituloBase",
} []);

record!(SlTituloBase "SlTituloBase" [] {
    identificador_titulo: Option<String> => "m:IdentificadorTitulo",
    puerto: Option<String> => "m:Puerto",
    codigo_cia_aerea: Option<String> => "m:CodigoCiaAerea",
    aduana: Option<String> => "m:Aduana",
    conocimiento: Option<String> => "m:Conocimiento",
    carta_porte: Option<String> => "m:CartaPorte",
    marca_bultos: Option<String> => "m:MarcaBultos",
    cuit_consignatario: Option<String> => "m:CuitConsignatario",
    destinatario_mercaderia: Option<String> => "m:DestinatarioMercaderia",
    notificar_a: Option<String> => "m:NotificarA",
    indic_consolidado: Option<String> => "m:IndicConsolidado",
    indic_transito_transbordo: Option<String> => "m:IndicTransitoTransbordo",
    comentario: Option<String> => "m:Comentario",
    indic_tram: Option<String> => "m:IndicTRAM",
    posicion_arancelaria: Option<String> => "m:PosicionArancelaria",
    identificador_destinatario_mercaderia: Option<String> => "m:IdentificadorDestinatarioMercaderia",
    identificador_vigente_destinatario_mercaderia: Option<String> => "m:IdentificadorVigenteDestinatarioMercaderia",
    destinacion_asociada: Option<SlTituloDestinacionAsociada> => "m:DestinacionAsociada",
    eventos_asociados: Option<ArrayOfSlEventoAsociado> => "m:EventosAsociados",
    salidas_asociadas: Option<ArrayOfSlSalida> => "m:SalidasAsociadas",
} []);

record!(SlTituloDestinacionAsociada "SlTituloDestinacionAsociada" [] {
    identificador_destinacion: Option<String> => "m:IdentificadorDestinacion",
    canal: Option<String> => "m:Canal",
} []);

record!(ArrayOfSlEventoAsociado "ArrayOfSlEventoAsociado" [] {
    sl_evento_asociado: Vec<crate::Nillable<SlEventoAsociado>> => "m:SlEventoAsociado",
} []);

record!(SlEventoAsociado "SlEventoAsociado" [] {
    codigo_evento: Option<String> => "m:CodigoEvento",
    fecha: String => "m:Fecha",
    id_evento: Option<String> => "m:IdEvento",
} []);

record!(ArrayOfSlContenedor "ArrayOfSlContenedor" [] {
    sl_contenedor: Vec<crate::Nillable<SlContenedor>> => "m:SlContenedor",
} []);

record!(SlContenedor "SlContenedor" [] {
    identificador_titulo: Option<String> => "m:IdentificadorTitulo",
    identificador_contenedor: Option<String> => "m:IdentificadorContenedor",
    medida_contenedor: Option<String> => "m:MedidaContenedor",
    condicion_contenedor: Option<String> => "m:CondicionContenedor",
    comentario: Option<String> => "m:Comentario",
} []);

record!(ArrayOfSlLineaMercaderia "ArrayOfSlLineaMercaderia" [] {
    sl_linea_mercaderia: Vec<crate::Nillable<SlLineaMercaderia>> => "m:SlLineaMercaderia",
} []);

record!(SlLineaMercaderia "SlLineaMercaderia" [] {
    identificador_titulo: Option<String> => "m:IdentificadorTitulo",
    numero_linea: i32 => "m:NumeroLinea",
    codigo_embalaje: Option<String> => "m:CodigoEmbalaje",
    tipo_embalaje: Option<String> => "m:TipoEmbalaje",
    condicion_contenedor: Option<String> => "m:CondicionContenedor",
    cantidad_total_mercaderia: crate::Decimal => "m:CantidadTotalMercaderia",
    cantidad_parcial: crate::Decimal => "m:CantidadParcial",
    peso_volumen_manifiesto: crate::Decimal => "m:PesoVolumenManifiesto",
    tipo_mercaderia: Option<String> => "m:TipoMercaderia",
    numeros_bultos: Option<String> => "m:NumerosBultos",
    comentario: Option<String> => "m:Comentario",
} []);

record!(ListaSumariaSoloCaratula "ListaSumariaSoloCaratula" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arglista_sumaria_solo_caratula: Option<ArgumentoSumaria> => "m:arglistaSumariaSoloCaratula",
} []);

record!(ListaSumariaSoloCaratulaResponse "ListaSumariaSoloCaratulaResponse" [] {
    lista_sumaria_solo_caratula_result: Option<RtaListaSumariaSoloCaratula> => "m:ListaSumariaSoloCaratulaResult",
} []);

record!(RtaListaSumariaSoloCaratula "RtaListaSumariaSoloCaratula" [] {
    recibo: Option<Recibo> => "m:Recibo",
    sl_sumaria_no_rel: Option<SlSumariaBase> => "m:SlSumariaNoRel",
} []);

record!(SlSumariaBase "SlSumariaBase" [] {
    identificador: Option<String> => "m:Identificador",
    codigo_habilitado: Option<String> => "m:CodigoHabilitado",
    cuit_habilitado: Option<String> => "m:CuitHabilitado",
    nombre_habilitado: Option<String> => "m:NombreHabilitado",
    medio_transporte: Option<String> => "m:MedioTransporte",
    indicador_desconsolidacion: Option<String> => "m:IndicadorDesconsolidacion",
    manifiesto_madre: Option<String> => "m:ManifiestoMadre",
    titulo_consolidado: Option<String> => "m:TituloConsolidado",
    fecha_arribo: String => "m:FechaArribo",
    indicador_transporte_vacio: Option<String> => "m:IndicadorTransporteVacio",
    indicador_mercaderia_bordo: Option<String> => "m:IndicadorMercaderiaBordo",
    pais_procedencia: Option<String> => "m:PaisProcedencia",
    nombre_transportista: Option<String> => "m:NombreTransportista",
    pais_transportista: Option<String> => "m:PaisTransportista",
    pais_medio_transporte: Option<String> => "m:PaisMedioTransporte",
    nombre_buque: Option<String> => "m:NombreBuque",
    matricula_medio_transporte: Option<String> => "m:MatriculaMedioTransporte",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    lugar_operativo_destino: Option<String> => "m:LugarOperativoDestino",
    lugar_giro: Option<String> => "m:LugarGiro",
    comentario: Option<String> => "m:Comentario",
    codigo_aduana_registro: Option<String> => "m:CodigoAduanaRegistro",
    codigo_aduana_o_deposito_destino: Option<String> => "m:CodigoAduanaODepositoDestino",
    codigo_estado: Option<String> => "m:CodigoEstado",
    ind_salida_bloqueada: Option<String> => "m:IndSalidaBloqueada",
    nro_viaje: Option<String> => "m:NroViaje",
    pem_as_asoc: Option<ArrayOfSlPemaAsoc> => "m:PEMAsAsoc",
    salidas_asociadas: Option<ArrayOfSlSalida> => "m:SalidasAsociadas",
} []);

record!(ListaSumariaTitulos "ListaSumariaTitulos" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arglista_sumaria_titulos: Option<ArgumentoSumaria> => "m:arglistaSumariaTitulos",
} []);

record!(ListaSumariaTitulosResponse "ListaSumariaTitulosResponse" [] {
    lista_sumaria_titulos_result: Option<RtaListaSumariaTitulos> => "m:ListaSumariaTitulosResult",
} []);

record!(RtaListaSumariaTitulos "RtaListaSumariaTitulos" [] {
    recibo: Option<Recibo> => "m:Recibo",
    sl_sumaria_titulos: Option<SlSumariaTitulos> => "m:SlSumariaTitulos",
} []);

record!(SlSumariaTitulos "SlSumariaTitulos" [] {
    identificador: Option<String> => "m:Identificador",
    titulos: Option<ArrayOfSlTituloBase> => "m:Titulos",
} []);

record!(ListaSumariaContenedores "ListaSumariaContenedores" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arglista_sumaria_contenedores: Option<ArgumentoSumaria> => "m:arglistaSumariaContenedores",
} []);

record!(ListaSumariaContenedoresResponse "ListaSumariaContenedoresResponse" [] {
    lista_sumaria_contenedores_result: Option<RtaListaSumariaContenedores> => "m:ListaSumariaContenedoresResult",
} []);

record!(RtaListaSumariaContenedores "RtaListaSumariaContenedores" [] {
    recibo: Option<Recibo> => "m:Recibo",
    sl_sumaria_contenedores: Option<SlSumariaContenedores> => "m:SlSumariaContenedores",
} []);

record!(SlSumariaContenedores "SlSumariaContenedores" [] {
    identificador: Option<String> => "m:Identificador",
    contenedores: Option<ArrayOfSlContenedor> => "m:Contenedores",
} []);

record!(ListaSumariaLineaMercaderia "ListaSumariaLineaMercaderia" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arglista_sumaria_linea_mercaderia: Option<ArgumentoSumaria> => "m:arglistaSumariaLineaMercaderia",
} []);

record!(ListaSumariaLineaMercaderiaResponse "ListaSumariaLineaMercaderiaResponse" [] {
    lista_sumaria_linea_mercaderia_result: Option<RtaListaSumariaLineaMercaderia> => "m:ListaSumariaLineaMercaderiaResult",
} []);

record!(RtaListaSumariaLineaMercaderia "RtaListaSumariaLineaMercaderia" [] {
    recibo: Option<Recibo> => "m:Recibo",
    sl_sumaria_linea_mercaderia: Option<SlSumariaLineaMercaderia> => "m:SlSumariaLineaMercaderia",
} []);

record!(SlSumariaLineaMercaderia "SlSumariaLineaMercaderia" [] {
    identificador: Option<String> => "m:Identificador",
    linea_merca: Option<ArrayOfSlLineaMercaderia> => "m:LineaMerca",
} []);

record!(ListaSumaria "ListaSumaria" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arglista_sumaria: Option<ArgumentoSumaria> => "m:arglistaSumaria",
} []);

record!(ListaSumariaResponse "ListaSumariaResponse" [] {
    lista_sumaria_result: Option<RtaListaSumaria> => "m:ListaSumariaResult",
} []);

record!(RtaListaSumaria "RtaListaSumaria" [] {
    recibo: Option<Recibo> => "m:Recibo",
    sl_sumaria: Option<SlSumaria> => "m:SlSumaria",
} []);

record!(SlSumaria "SlSumaria" [] {
    identificador: Option<String> => "m:Identificador",
    codigo_habilitado: Option<String> => "m:CodigoHabilitado",
    cuit_habilitado: Option<String> => "m:CuitHabilitado",
    nombre_habilitado: Option<String> => "m:NombreHabilitado",
    medio_transporte: Option<String> => "m:MedioTransporte",
    indicador_desconsolidacion: Option<String> => "m:IndicadorDesconsolidacion",
    manifiesto_madre: Option<String> => "m:ManifiestoMadre",
    titulo_consolidado: Option<String> => "m:TituloConsolidado",
    fecha_arribo: String => "m:FechaArribo",
    indicador_transporte_vacio: Option<String> => "m:IndicadorTransporteVacio",
    indicador_mercaderia_bordo: Option<String> => "m:IndicadorMercaderiaBordo",
    pais_procedencia: Option<String> => "m:PaisProcedencia",
    nombre_transportista: Option<String> => "m:NombreTransportista",
    pais_transportista: Option<String> => "m:PaisTransportista",
    pais_medio_transporte: Option<String> => "m:PaisMedioTransporte",
    nombre_buque: Option<String> => "m:NombreBuque",
    matricula_medio_transporte: Option<String> => "m:MatriculaMedioTransporte",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    lugar_operativo_destino: Option<String> => "m:LugarOperativoDestino",
    lugar_giro: Option<String> => "m:LugarGiro",
    comentario: Option<String> => "m:Comentario",
    codigo_aduana_registro: Option<String> => "m:CodigoAduanaRegistro",
    codigo_aduana_o_deposito_destino: Option<String> => "m:CodigoAduanaODepositoDestino",
    codigo_estado: Option<String> => "m:CodigoEstado",
    ind_salida_bloqueada: Option<String> => "m:IndSalidaBloqueada",
    nro_viaje: Option<String> => "m:NroViaje",
    pem_as_asoc: Option<ArrayOfSlPemaAsoc> => "m:PEMAsAsoc",
    salidas_asociadas: Option<ArrayOfSlSalida> => "m:SalidasAsociadas",
    titulos: Option<ArrayOfSlTitulo> => "m:Titulos",
    contenedores: Option<ArrayOfSlContenedor> => "m:Contenedores",
} []);

record!(ArrayOfSlTitulo "ArrayOfSlTitulo" [] {
    sl_titulo: Vec<crate::Nillable<SlTitulo>> => "m:SlTitulo",
} []);

record!(SlTitulo "SlTitulo" [] {
    identificador_titulo: Option<String> => "m:IdentificadorTitulo",
    puerto: Option<String> => "m:Puerto",
    codigo_cia_aerea: Option<String> => "m:CodigoCiaAerea",
    aduana: Option<String> => "m:Aduana",
    conocimiento: Option<String> => "m:Conocimiento",
    carta_porte: Option<String> => "m:CartaPorte",
    marca_bultos: Option<String> => "m:MarcaBultos",
    cuit_consignatario: Option<String> => "m:CuitConsignatario",
    destinatario_mercaderia: Option<String> => "m:DestinatarioMercaderia",
    notificar_a: Option<String> => "m:NotificarA",
    indic_consolidado: Option<String> => "m:IndicConsolidado",
    indic_transito_transbordo: Option<String> => "m:IndicTransitoTransbordo",
    comentario: Option<String> => "m:Comentario",
    indic_tram: Option<String> => "m:IndicTRAM",
    posicion_arancelaria: Option<String> => "m:PosicionArancelaria",
    identificador_destinatario_mercaderia: Option<String> => "m:IdentificadorDestinatarioMercaderia",
    identificador_vigente_destinatario_mercaderia: Option<String> => "m:IdentificadorVigenteDestinatarioMercaderia",
    destinacion_asociada: Option<SlTituloDestinacionAsociada> => "m:DestinacionAsociada",
    eventos_asociados: Option<ArrayOfSlEventoAsociado> => "m:EventosAsociados",
    salidas_asociadas: Option<ArrayOfSlSalida> => "m:SalidasAsociadas",
    linea_merca: Option<ArrayOfSlLineaMercaderia> => "m:LineaMerca",
    contenedores: Option<ArrayOfSlContenedor> => "m:Contenedores",
} []);

record!(ListaContenedoresExpo "ListaContenedoresExpo" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arglista_contenedores_expo: Option<ArgumentoContenedor> => "m:arglistaContenedoresExpo",
} []);

record!(ArgumentoContenedor "ArgumentoContenedor" [] {
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    id_destinacion: Option<String> => "m:IdDestinacion",
    id_contenedor: Option<String> => "m:IdContenedor",
} []);

record!(ListaContenedoresExpoResponse "ListaContenedoresExpoResponse" [] {
    lista_contenedores_expo_result: Option<RtaListaContenedoresExpo> => "m:ListaContenedoresExpoResult",
} []);

record!(RtaListaContenedoresExpo "RtaListaContenedoresExpo" [] {
    recibo: Option<Recibo> => "m:Recibo",
    sl_contenedores_expo: Option<SlContenedoresExpo> => "m:SlContenedoresExpo",
} []);

record!(SlContenedoresExpo "SlContenedoresExpo" [] {
    id_contenedor: Option<String> => "m:IdContenedor",
    id_destinacion: Option<String> => "m:IdDestinacion",
    contenedores: Option<ArrayOfSlContenedoresExpoBase> => "m:Contenedores",
} []);

record!(ArrayOfSlContenedoresExpoBase "ArrayOfSlContenedoresExpoBase" [] {
    sl_contenedores_expo_base: Vec<crate::Nillable<SlContenedoresExpoBase>> => "m:SlContenedoresExpoBase",
} []);

record!(SlContenedoresExpoBase "SlContenedoresExpoBase" [] {
    id_contenedor: Option<String> => "m:IdContenedor",
    id_destinacion: Option<String> => "m:IdDestinacion",
    ind_puesta_bordo: Option<String> => "m:IndPuestaBordo",
    cantidad_cumplida: crate::Decimal => "m:CantidadCumplida",
    peso_cumplido: crate::Decimal => "m:PesoCumplido",
    aduana: Option<String> => "m:Aduana",
    ind_salida: Option<String> => "m:IndSalida",
    numero_salida: Option<String> => "m:NumeroSalida",
    tipo_salida: Option<String> => "m:TipoSalida",
    precinto: Option<String> => "m:Precinto",
} []);

record!(ListaDetallada "ListaDetallada" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arglista_detallada: Option<ArgumentoDestinacion> => "m:arglistaDetallada",
} []);

record!(ArgumentoDestinacion "ArgumentoDestinacion" [] {
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    id_destinacion: Option<String> => "m:IdDestinacion",
} []);

record!(ListaDetalladaResponse "ListaDetalladaResponse" [] {
    lista_detallada_result: Option<RtaListaDetallada> => "m:ListaDetalladaResult",
} []);

record!(RtaListaDetallada "RtaListaDetallada" [] {
    recibo: Option<Recibo> => "m:Recibo",
    sl_detallada_caratula: Option<SlDetalladaCaratula> => "m:SlDetalladaCaratula",
} []);

record!(SlDetalladaCaratula "SlDetalladaCaratula" [] {
    id_destinacion: Option<String> => "m:IdDestinacion",
    id_titulo: Option<String> => "m:IdTitulo",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    raz_soc_despachante: Option<String> => "m:RazSocDespachante",
    cuit_importador_exportador: Option<String> => "m:CuitImportadorExportador",
    raz_soc_importador_exportador: Option<String> => "m:RazSocImportadorExportador",
    cuit_agente_transporte: Option<String> => "m:CuitAgenteTransporte",
    impo_expo: Option<String> => "m:ImpoExpo",
    canal: Option<String> => "m:Canal",
    deposito_almacenamiento: Option<String> => "m:DepositoAlmacenamiento",
    pais_destino: Option<String> => "m:PaisDestino",
    aduana_destino: Option<String> => "m:AduanaDestino",
    lugar_operativo_destino: Option<String> => "m:LugarOperativoDestino",
    cantidad_bultos: crate::Decimal => "m:CantidadBultos",
    peso_bultos: crate::Decimal => "m:PesoBultos",
    monto_fob_divisa: crate::Decimal => "m:MontoFobDivisa",
    monto_a_pagar: crate::Decimal => "m:MontoAPagar",
    cantidad_items: i32 => "m:CantidadItems",
    fecha_oficializacion: String => "m:FechaOficializacion",
    fecha_vto_embarque: String => "m:FechaVtoEmbarque",
    estado: Option<String> => "m:Estado",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    ind_aviso_carga: Option<String> => "m:IndAvisoCarga",
    ind_estampillas_asociadas: Option<String> => "m:IndEstampillasAsociadas",
    ind_salida_bloqueada: Option<String> => "m:IndSalidaBloqueada",
    manifiesto: Option<SlDetalladaManifiesto> => "m:Manifiesto",
    fracciones: Option<ArrayOfSlDetalladaFracciones> => "m:Fracciones",
    items: Option<ArrayOfSlDetalladaItems> => "m:Items",
    bultos: Option<ArrayOfSlDetalladaBulto> => "m:Bultos",
    salidas_asociadas: Option<ArrayOfSlSalida> => "m:SalidasAsociadas",
    pem_as_asoc: Option<ArrayOfSlPemaAsoc> => "m:PEMAsAsoc",
} []);

record!(SlDetalladaManifiesto "SlDetalladaManifiesto" [] {
    id_manifiesto: Option<String> => "m:IdManifiesto",
    cantidad_declarada: crate::Decimal => "m:CantidadDeclarada",
    unidad_medida: Option<String> => "m:UnidadMedida",
    peso_neto_kilos: crate::Decimal => "m:PesoNetoKilos",
} []);

record!(ArrayOfSlDetalladaFracciones "ArrayOfSlDetalladaFracciones" [] {
    sl_detallada_fracciones: Vec<crate::Nillable<SlDetalladaFracciones>> => "m:SlDetalladaFracciones",
} []);

record!(SlDetalladaFracciones "SlDetalladaFracciones" [] {
    id_manifiesto: Option<String> => "m:IdManifiesto",
    cant_disp: i32 => "m:CantDisp",
    peso: crate::Decimal => "m:Peso",
} []);

record!(ArrayOfSlDetalladaItems "ArrayOfSlDetalladaItems" [] {
    sl_detallada_items: Vec<crate::Nillable<SlDetalladaItems>> => "m:SlDetalladaItems",
} []);

record!(SlDetalladaItems "SlDetalladaItems" [] {
    nro_item: i32 => "m:NroItem",
    posicion_arancelaria: Option<String> => "m:PosicionArancelaria",
    peso_neto_kilos: crate::Decimal => "m:PesoNetoKilos",
    monto_fob_divisa: crate::Decimal => "m:MontoFobDivisa",
    monto_fob_dolar: crate::Decimal => "m:MontoFobDolar",
    pais_origen: Option<String> => "m:PaisOrigen",
    pais_procedencia: Option<String> => "m:PaisProcedencia",
} []);

record!(ArrayOfSlDetalladaBulto "ArrayOfSlDetalladaBulto" [] {
    sl_detallada_bulto: Vec<crate::Nillable<SlDetalladaBulto>> => "m:SlDetalladaBulto",
} []);

record!(SlDetalladaBulto "SlDetalladaBulto" [] {
    nro_linea: i32 => "m:NroLinea",
    cod_embalaje: Option<String> => "m:CodEmbalaje",
    tipo_embalaje: Option<String> => "m:TipoEmbalaje",
    nro_bultos: Option<String> => "m:NroBultos",
    cant_declarada: i32 => "m:CantDeclarada",
} []);

record!(PndListaSumariaConFecha "PndListaSumariaConFecha" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    argpnd_lista_sumaria_con_fecha: Option<ArgumentoPendiente> => "m:argpndListaSumariaConFecha",
} []);

record!(ArgumentoPendiente "ArgumentoPendiente" [] {
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    pendiente: Option<String> => "m:Pendiente",
    fecha_proceso: Option<String> => "m:FechaProceso",
} []);

record!(PndListaSumariaConFechaResponse "PndListaSumariaConFechaResponse" [] {
    pnd_lista_sumaria_con_fecha_result: Option<RtaPendientes> => "m:PndListaSumariaConFechaResult",
} []);

record!(RtaPendientes "RtaPendientes" [] {
    recibo: Option<Recibo> => "m:Recibo",
    sl_pendientes: Option<SlPendientes> => "m:SlPendientes",
} []);

record!(SlPendientes "SlPendientes" [] {
    pendientes: Option<ArrayOfSlPendiente> => "m:Pendientes",
} []);

record!(ArrayOfSlPendiente "ArrayOfSlPendiente" [] {
    sl_pendiente: Vec<crate::Nillable<SlPendiente>> => "m:SlPendiente",
} []);

record!(SlPendiente "SlPendiente" [] {
    id_sumaria: Option<String> => "m:IdSumaria",
    id_detallada: Option<String> => "m:IdDetallada",
    clma: Option<String> => "m:Clma",
    id_titulo_new: Option<String> => "m:IdTituloNew",
    lugar_operativo: Option<String> => "m:LugarOperativo",
} []);

record!(PndListaSumaria "PndListaSumariaSinFecha" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    argpnd_lista_sumaria: Option<Argumento> => "m:argpndListaSumaria",
} []);

record!(Argumento "Argumento" [] {
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
} []);

record!(PndListaSumariaResponse "PndListaSumariaSinFechaResponse" [] {
    pnd_lista_sumaria_sin_fecha_result: Option<RtaPendientes> => "m:PndListaSumariaSinFechaResult",
} []);

record!(PndListaDetalladaConFecha "PndListaDetalladaConFecha" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    argpnd_lista_detallada_con_fecha: Option<ArgumentoPendiente> => "m:argpndListaDetalladaConFecha",
} []);

record!(PndListaDetalladaConFechaResponse "PndListaDetalladaConFechaResponse" [] {
    pnd_lista_detallada_con_fecha_result: Option<RtaPendientes> => "m:PndListaDetalladaConFechaResult",
} []);

record!(PndListaDetallada "PndListaDetalladaSinFecha" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    argpnd_lista_detallada: Option<Argumento> => "m:argpndListaDetallada",
} []);

record!(PndListaDetalladaResponse "PndListaDetalladaSinFechaResponse" [] {
    pnd_lista_detallada_sin_fecha_result: Option<RtaPendientes> => "m:PndListaDetalladaSinFechaResult",
} []);

record!(PndListaTitulosConFecha "PndListaTitulosConFecha" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    argpnd_lista_titulos_con_fecha: Option<ArgumentoPendiente> => "m:argpndListaTitulosConFecha",
} []);

record!(PndListaTitulosConFechaResponse "PndListaTitulosConFechaResponse" [] {
    pnd_lista_titulos_con_fecha_result: Option<RtaPendientes> => "m:PndListaTitulosConFechaResult",
} []);

record!(PndListaTitulos "PndListaTitulosSinFecha" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    argpnd_lista_titulos: Option<Argumento> => "m:argpndListaTitulos",
} []);

record!(PndListaTitulosResponse "PndListaTitulosSinFechaResponse" [] {
    pnd_lista_titulos_sin_fecha_result: Option<RtaPendientes> => "m:PndListaTitulosSinFechaResult",
} []);

record!(PndListaContenedoresConFecha "PndListaContenedoresConFecha" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    argpnd_lista_contenedores_con_fecha: Option<ArgumentoPendiente> => "m:argpndListaContenedoresConFecha",
} []);

record!(PndListaContenedoresConFechaResponse "PndListaContenedoresConFechaResponse" [] {
    pnd_lista_contenedores_con_fecha_result: Option<RtaPendientes> => "m:PndListaContenedoresConFechaResult",
} []);

record!(PndListaContenedores "PndListaContenedoresSinFecha" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    argpnd_lista_contenedores: Option<Argumento> => "m:argpndListaContenedores",
} []);

record!(PndListaContenedoresResponse "PndListaContenedoresSinFechaResponse" [] {
    pnd_lista_contenedores_sin_fecha_result: Option<RtaPendientes> => "m:PndListaContenedoresSinFechaResult",
} []);

record!(PndListaDepositoConFecha "PndListaDepositoConFecha" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    argpnd_lista_deposito_con_fecha: Option<ArgumentoPendiente> => "m:argpndListaDepositoConFecha",
} []);

record!(PndListaDepositoConFechaResponse "PndListaDepositoConFechaResponse" [] {
    pnd_lista_deposito_con_fecha_result: Option<RtaPendientes> => "m:PndListaDepositoConFechaResult",
} []);

record!(PndListaDeposito "PndListaDepositoSinFecha" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    argpnd_lista_deposito: Option<Argumento> => "m:argpndListaDeposito",
} []);

record!(PndListaDepositoResponse "PndListaDepositoSinFechaResponse" [] {
    pnd_lista_deposito_sin_fecha_result: Option<RtaPendientes> => "m:PndListaDepositoSinFechaResult",
} []);

record!(ListaTitulo "ListaTitulo" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arglista_titulo: Option<ArgumentoTitulo> => "m:arglistaTitulo",
} []);

record!(ArgumentoTitulo "ArgumentoTitulo" [] {
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    id_sumaria: Option<String> => "m:IdSumaria",
    id_titulo: Option<String> => "m:IdTitulo",
    id_deposito: Option<String> => "m:IdDeposito",
} []);

record!(ListaTituloResponse "ListaTituloResponse" [] {
    lista_titulo_result: Option<RtaListaTitulo> => "m:ListaTituloResult",
} []);

record!(RtaListaTitulo "RtaListaTitulo" [] {
    recibo: Option<Recibo> => "m:Recibo",
    sl_titulo_deposito: Option<SlTituloDeposito> => "m:SlTituloDeposito",
} []);

record!(SlTituloDeposito "SlTituloDeposito" [] {
    identificador_titulo: Option<String> => "m:IdentificadorTitulo",
    puerto: Option<String> => "m:Puerto",
    codigo_cia_aerea: Option<String> => "m:CodigoCiaAerea",
    aduana: Option<String> => "m:Aduana",
    conocimiento: Option<String> => "m:Conocimiento",
    carta_porte: Option<String> => "m:CartaPorte",
    marca_bultos: Option<String> => "m:MarcaBultos",
    cuit_consignatario: Option<String> => "m:CuitConsignatario",
    destinatario_mercaderia: Option<String> => "m:DestinatarioMercaderia",
    notificar_a: Option<String> => "m:NotificarA",
    indic_consolidado: Option<String> => "m:IndicConsolidado",
    indic_transito_transbordo: Option<String> => "m:IndicTransitoTransbordo",
    comentario: Option<String> => "m:Comentario",
    indic_tram: Option<String> => "m:IndicTRAM",
    posicion_arancelaria: Option<String> => "m:PosicionArancelaria",
    identificador_destinatario_mercaderia: Option<String> => "m:IdentificadorDestinatarioMercaderia",
    identificador_vigente_destinatario_mercaderia: Option<String> => "m:IdentificadorVigenteDestinatarioMercaderia",
    destinacion_asociada: Option<SlTituloDestinacionAsociada> => "m:DestinacionAsociada",
    eventos_asociados: Option<ArrayOfSlEventoAsociado> => "m:EventosAsociados",
    salidas_asociadas: Option<ArrayOfSlSalida> => "m:SalidasAsociadas",
    linea_merca: Option<ArrayOfSlLineaMercaderia> => "m:LineaMerca",
    contenedores: Option<ArrayOfSlContenedor> => "m:Contenedores",
    depositos: Option<ArrayOfSlLineaDeposito> => "m:Depositos",
} []);

record!(ArrayOfSlLineaDeposito "ArrayOfSlLineaDeposito" [] {
    sl_linea_deposito: Vec<crate::Nillable<SlLineaDeposito>> => "m:SlLineaDeposito",
} []);

record!(SlLineaDeposito "SlLineaDeposito" [] {
    id_titulo: Option<String> => "m:IdTitulo",
    codigo_deposito: Option<String> => "m:CodigoDeposito",
    naturaleza_embalaje: Option<String> => "m:NaturalezaEmbalaje",
    tipo_embalaje: Option<String> => "m:TipoEmbalaje",
    numero_linea: i32 => "m:NumeroLinea",
    numero_bultos: Option<String> => "m:NumeroBultos",
    cantidad_ingresada: crate::Decimal => "m:CantidadIngresada",
    cantidad_egresada: crate::Decimal => "m:CantidadEgresada",
    peso_volumen: crate::Decimal => "m:PesoVolumen",
    unidad_medida: Option<String> => "m:UnidadMedida",
    cantidad_averiada: crate::Decimal => "m:CantidadAveriada",
    cantidad_faltante: crate::Decimal => "m:CantidadFaltante",
    cantidad_sob_fal: crate::Decimal => "m:CantidadSobFal",
    indic_positivo_negativo: Option<String> => "m:IndicPositivoNegativo",
    localizacion_en_deposito: Option<String> => "m:LocalizacionEnDeposito",
} []);

record!(ListaDepositos "ListaDepositos" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arglista_depositos: Option<ArgumentoTitulo> => "m:arglistaDepositos",
} []);

record!(ListaDepositosResponse "ListaDepositosResponse" [] {
    lista_depositos_result: Option<RtaListaDepositos> => "m:ListaDepositosResult",
} []);

record!(RtaListaDepositos "RtaListaDepositos" [] {
    recibo: Option<Recibo> => "m:Recibo",
    sl_titulo_deposito: Option<SlTituloDeposito> => "m:SlTituloDeposito",
} []);

record!(ConsultaDesconsolidacion "ConsultaDesconsolidacion" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_in_consulta_desconsolidacion: Option<ArgumentoConsultaDesconsolidacion> => "m:argInConsultaDesconsolidacion",
} []);

record!(ArgumentoConsultaDesconsolidacion "ArgumentoConsultaDesconsolidacion" [] {
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    id_titulo: Option<String> => "m:IdTitulo",
    id_sumaria: Option<String> => "m:IdSumaria",
} []);

record!(ConsultaDesconsolidacionResponse "ConsultaDesconsolidacionResponse" [] {
    consulta_desconsolidacion_result: Option<RtaConsultaDesconsolidacion> => "m:ConsultaDesconsolidacionResult",
} []);

record!(RtaConsultaDesconsolidacion "RtaConsultaDesconsolidacion" [] {
    recibo: Option<Recibo> => "m:Recibo",
    titulo: Option<SlTituloDesconsolidado> => "m:Titulo",
} []);

record!(SlTituloDesconsolidado "SlTituloDesconsolidado" [] {
    id_titulo: Option<String> => "m:IdTitulo",
    id_sumaria: Option<String> => "m:IdSumaria",
    indicadores: Option<SlIndicadoresDesconsolidado> => "m:Indicadores",
    datos_titulo_madre: Option<SlTituloMadre> => "m:DatosTituloMadre",
    titulos_hijos: Option<ArrayOfSlTituloHijoDesconsolidado> => "m:TitulosHijos",
    informacion_adicional: Option<String> => "m:InformacionAdicional",
} []);

record!(SlIndicadoresDesconsolidado "SlIndicadoresDesconsolidado" [] {
    consolidado: Option<String> => "m:Consolidado",
    desconsolidado: Option<String> => "m:Desconsolidado",
} []);

record!(SlTituloMadre "SlTituloMadre" [] {
    id_titulo: Option<String> => "m:IdTitulo",
    id_sumaria: Option<String> => "m:IdSumaria",
} []);

record!(ArrayOfSlTituloHijoDesconsolidado "ArrayOfSlTituloHijoDesconsolidado" [] {
    sl_titulo_hijo_desconsolidado: Vec<crate::Nillable<SlTituloHijoDesconsolidado>> => "m:SlTituloHijoDesconsolidado",
} []);

record!(SlTituloHijoDesconsolidado "SlTituloHijoDesconsolidado" [] {
    id_titulo: Option<String> => "m:IdTitulo",
    id_sumaria: Option<String> => "m:IdSumaria",
} []);

record!(ConsultaPorContenedor "ConsultaPorContenedor" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_consulta_por_contenedor: Option<ReqConsultaPorContenedor> => "m:argConsultaPorContenedor",
} []);

record!(ReqConsultaPorContenedor "ReqConsultaPorContenedor" [] {
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    id_contenedor: Option<String> => "m:IdContenedor",
} []);

record!(ConsultaPorContenedorResponse "ConsultaPorContenedorResponse" [] {
    consulta_por_contenedor_result: Option<RtaConsultaPorContenedor> => "m:ConsultaPorContenedorResult",
} []);

record!(RtaConsultaPorContenedor "RtaConsultaPorContenedor" [] {
    recibo: Option<Recibo> => "m:Recibo",
    manifiestos: Option<ArrayOfSlManifiesto> => "m:Manifiestos",
} []);

record!(ArrayOfSlManifiesto "ArrayOfSlManifiesto" [] {
    sl_manifiesto: Vec<crate::Nillable<SlManifiesto>> => "m:SlManifiesto",
} []);

record!(SlManifiesto "SlManifiesto" [] {
    identificador: Option<String> => "m:Identificador",
    contenedor: Option<SlContenedorBasicInfo> => "m:Contenedor",
    lugar_operativo_origen: Option<String> => "m:LugarOperativoOrigen",
    lugar_operativo_destino: Option<String> => "m:LugarOperativoDestino",
    medio_transporte: Option<SlMedioTransporte> => "m:MedioTransporte",
    conocimientos: Option<ArrayOfSlConocimiento> => "m:Conocimientos",
} []);

record!(SlContenedorBasicInfo "SlContenedorBasicInfo" [] {
    identificador_contenedor: Option<String> => "m:IdentificadorContenedor",
    medida_contenedor: Option<String> => "m:MedidaContenedor",
    condicion_contenedor: Option<String> => "m:CondicionContenedor",
    estado: Option<String> => "m:Estado",
} []);

record!(SlMedioTransporte "SlMedioTransporte" [] {
    nombre: Option<String> => "m:Nombre",
    fecha_arribo: String => "m:FechaArribo",
    transportista: Option<String> => "m:Transportista",
} []);

record!(ArrayOfSlConocimiento "ArrayOfSlConocimiento" [] {
    sl_conocimiento: Vec<crate::Nillable<SlConocimiento>> => "m:SlConocimiento",
} []);

record!(SlConocimiento "SlConocimiento" [] {
    identificador: Option<String> => "m:Identificador",
    manifiesto: Option<String> => "m:Manifiesto",
    consignatario: Option<String> => "m:Consignatario",
    indicador_consolidado: Option<String> => "m:IndicadorConsolidado",
    eventos_asociados: Option<ArrayOfSlEventoAsociado> => "m:EventosAsociados",
} []);

record!(ConsultaPorNroSalida "ConsultaPorNroSalida" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_consulta_por_nro_salida: Option<ReqConsultaPorNroSalida> => "m:argConsultaPorNroSalida",
} []);

record!(ReqConsultaPorNroSalida "ReqConsultaPorNroSalida" [] {
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    nro_salida: Option<String> => "m:NroSalida",
    tipo_salida: Option<String> => "m:TipoSalida",
} []);

record!(ConsultaPorNroSalidaResponse "ConsultaPorNroSalidaResponse" [] {
    consulta_por_nro_salida_result: Option<RtaConsultaPorNroSalida> => "m:ConsultaPorNroSalidaResult",
} []);

record!(RtaConsultaPorNroSalida "RtaConsultaPorNroSalida" [] {
    recibo: Option<Recibo> => "m:Recibo",
    sl_salida: Option<SlSalidaZonaPrimaria> => "m:SlSalida",
} []);

record!(SlSalidaZonaPrimaria "SlSalidaZonaPrimaria" [] {
    estado: Option<String> => "m:Estado",
    id_aut_egreso: Option<String> => "m:IdAutEgreso",
    cod_emb: Option<String> => "m:CodEmb",
    total_bultos: i32 => "m:TotalBultos",
    peso_bruto: crate::FixedDecimal => "m:PesoBruto",
    fech_conf_sal: String => "m:FechConfSal",
    nro_sal_anul: Option<String> => "m:NroSalAnul",
    obs: Option<String> => "m:Obs",
    cod_lug_oper_transito: Option<String> => "m:CodLugOperTransito",
    fech_arri: String => "m:FechArri",
    cod_via: Option<String> => "m:CodVia",
    ata: Option<SlAta> => "m:ATA",
    transportista: Option<SlTransportista> => "m:Transportista",
    est_cump: Option<String> => "m:EstCump",
    est_transf: Option<String> => "m:EstTransf",
    ind_cierre_arri: Option<String> => "m:IndCierreArri",
    mani_recup: Option<String> => "m:ManiRecup",
    dep_origen: Option<SlDepOrigen> => "m:DepOrigen",
    verificacion: Option<SlVerificacion> => "m:Verificacion",
    vehiculo: Option<SlVehiculo> => "m:Vehiculo",
    conductor: Option<SlConductor> => "m:Conductor",
    portador: Option<SlPortador> => "m:Portador",
    titulos: Option<ArrayOfSlTituloRel> => "m:Titulos",
    contenedores: Option<ArrayOfSlContenedorRel> => "m:Contenedores",
} []);

record!(SlAta "SlATA" [] {
    id: Option<String> => "m:Id",
    nom_raz_soc: Option<String> => "m:NomRazSoc",
} []);

record!(SlTransportista "SlTransportista" [] {
    cod_pais: Option<String> => "m:CodPais",
    nom_raz_soc: Option<String> => "m:NomRazSoc",
} []);

record!(SlDepOrigen "SlDepOrigen" [] {
    cod_dep: Option<String> => "m:CodDep",
    descrip: Option<String> => "m:Descrip",
    ubicacion: Option<SlUbicacion> => "m:Ubicacion",
} []);

record!(SlUbicacion "SlUbicacion" [] {
    direccion: Option<String> => "m:Direccion",
    localidad: Option<String> => "m:Localidad",
    ciudad: Option<String> => "m:Ciudad",
    provincia: Option<String> => "m:Provincia",
} []);

record!(SlVerificacion "SlVerificacion" [] {
    canal: Option<String> => "m:Canal",
    result: Option<String> => "m:Result",
} []);

record!(SlVehiculo "SlVehiculo" [] {
    patentes: Option<SlPatentes> => "m:Patentes",
    precintos: Option<String> => "m:Precintos",
    custodio: Option<String> => "m:Custodio",
    ruta_pema: Option<String> => "m:RutaPEMA",
} []);

record!(SlConductor "SlConductor" [] {
    nombre: Option<String> => "m:Nombre",
    tip_doc: Option<String> => "m:TipDoc",
    nro_doc: Option<String> => "m:NroDoc",
    nro_lic: Option<String> => "m:NroLic",
} []);

record!(SlPortador "SlPortador" [] {
    nombre: Option<String> => "m:Nombre",
    tip_doc: Option<String> => "m:TipDoc",
    nro_doc: Option<String> => "m:NroDoc",
} []);

record!(ArrayOfSlTituloRel "ArrayOfSlTituloRel" [] {
    sl_titulo_rel: Vec<crate::Nillable<SlTituloRel>> => "m:SlTituloRel",
} []);

record!(SlTituloRel "SlTituloRel" [] {
    id_titulo: Option<String> => "m:IdTitulo",
    id_autorizacion_egreso: Option<String> => "m:IdAutorizacionEgreso",
    marcas_y_nros_bul: Option<String> => "m:MarcasYNrosBul",
    cant_bultos: i32 => "m:CantBultos",
} []);

record!(ArrayOfSlContenedorRel "ArrayOfSlContenedorRel" [] {
    sl_contenedor_rel: Vec<crate::Nillable<SlContenedorRel>> => "m:SlContenedorRel",
} []);

record!(SlContenedorRel "SlContenedorRel" [] {
    id: Option<String> => "m:ID",
    ind_pema: Option<String> => "m:IndPEMA",
    nro_pema: Option<String> => "m:NroPEMA",
    precintos: Option<String> => "m:Precintos",
} []);

record!(ListaDestinacionesPorArribar "listaDestinacionesPorArribar" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_consulta_destinaciones_por_arribar: Option<ArgumentoFechas> => "m:argConsultaDestinacionesPorArribar",
} []);

record!(ArgumentoFechas "argumentoFechas" [] {
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    fecha_desde: Option<String> => "m:FechaDesde",
    fecha_hasta: Option<String> => "m:FechaHasta",
} []);

record!(ListaDestinacionesPorArribarResponse "listaDestinacionesPorArribarResponse" [] {
    lista_destinaciones_por_arribar_result: Option<RtaListaDestinacionesPorArribar> => "m:listaDestinacionesPorArribarResult",
} []);

record!(RtaListaDestinacionesPorArribar "RtaListaDestinacionesPorArribar" [] {
    recibo: Option<Recibo> => "m:Recibo",
    sl_lista_destinaciones_por_arribar: Option<SlListaDestinacionesPorArribar> => "m:SlListaDestinacionesPorArribar",
} []);

record!(SlListaDestinacionesPorArribar "SlListaDestinacionesPorArribar" [] {
    destinaciones_por_arribar: Option<ArrayOfSlDestinacionPorArribar> => "m:DestinacionesPorArribar",
    salidas_por_arribar: Option<ArrayOfSlSalidaPorArribar> => "m:SalidasPorArribar",
} []);

record!(ArrayOfSlDestinacionPorArribar "ArrayOfSlDestinacionPorArribar" [] {
    sl_destinacion_por_arribar: Vec<crate::Nillable<SlDestinacionPorArribar>> => "m:SlDestinacionPorArribar",
} []);

record!(SlDestinacionPorArribar "SlDestinacionPorArribar" [] {
    id_destinacion: Option<String> => "m:IdDestinacion",
    fecha_presentacion: String => "m:FechaPresentacion",
    lugar_operativo_origen: Option<String> => "m:LugarOperativoOrigen",
} []);

record!(ArrayOfSlSalidaPorArribar "ArrayOfSlSalidaPorArribar" [] {
    sl_salida_por_arribar: Vec<crate::Nillable<SlSalidaPorArribar>> => "m:SlSalidaPorArribar",
} []);

record!(SlSalidaPorArribar "SlSalidaPorArribar" [] {
    id_autorizacion_egreso: Option<String> => "m:IdAutorizacionEgreso",
    fecha_salida: String => "m:FechaSalida",
    nro_salida: Option<String> => "m:NroSalida",
    dominio_camion: Option<String> => "m:DominioCamion",
    dominio_acoplado: Option<String> => "m:DominioAcoplado",
    dominio_otro: Option<String> => "m:DominioOtro",
} []);

record!(ListaPemaPorMedioTransporte "listaPemaPorMedioTransporte" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_consulta_pema_por_medio_transporte: Option<ArgumentoMedioTransporte> => "m:argConsultaPemaPorMedioTransporte",
} []);

record!(ArgumentoMedioTransporte "argumentoMedioTransporte" [] {
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    medio_transporte: Option<String> => "m:MedioTransporte",
} []);

record!(ListaPemaPorMedioTransporteResponse "listaPemaPorMedioTransporteResponse" [] {
    lista_pema_por_medio_transporte_result: Option<RtaListaPemaPorMedioTransporte> => "m:listaPemaPorMedioTransporteResult",
} []);

record!(RtaListaPemaPorMedioTransporte "RtaListaPemaPorMedioTransporte" [] {
    recibo: Option<Recibo> => "m:Recibo",
    sl_lista_pema_por_medio_transporte: Option<SlListaPemaPorMedioTransporte> => "m:SlListaPemaPorMedioTransporte",
} []);

record!(SlListaPemaPorMedioTransporte "SlListaPemaPorMedioTransporte" [] {
    pema_por_medio_transporte: Option<ArrayOfSlPemaPorMedioTransporte> => "m:PemaPorMedioTransporte",
} []);

record!(ArrayOfSlPemaPorMedioTransporte "ArrayOfSlPemaPorMedioTransporte" [] {
    sl_pema_por_medio_transporte: Vec<crate::Nillable<SlPemaPorMedioTransporte>> => "m:SlPemaPorMedioTransporte",
} []);

record!(SlPemaPorMedioTransporte "SlPemaPorMedioTransporte" [] {
    identificador: Option<String> => "m:Identificador",
    medio_transporte: Option<String> => "m:MedioTransporte",
    dispositivo: Option<String> => "m:Dispositivo",
} []);

record!(Dummy "Dummy" [] {

} []);

record!(DummyResponse "DummyResponse" [] {
    dummy_result: Option<WsDummyResponse> => "m:DummyResult",
} []);

record!(WsDummyResponse "WsDummyResponse" [] {
    appserver: Option<String> => "m:appserver",
    dbserver: Option<String> => "m:dbserver",
    authserver: Option<String> => "m:authserver",
} []);

operation!(ListaSumariaNroVuelo => ListaSumariaNroVueloResponse, "ListaSumariaNroVuelo", "m:ListaSumariaNroVuelo", "ListaSumariaNroVueloResponse", "ar.gov.afip.dia.serviciosweb.wutiDestinaciones/ListaSumariaNroVuelo", true, false);
operation!(ListaSumariaNoRel => ListaSumariaNoRelResponse, "ListaSumariaNoRel", "m:ListaSumariaNoRel", "ListaSumariaNoRelResponse", "ar.gov.afip.dia.serviciosweb.wutiDestinaciones/ListaSumariaNoRel", true, true);
operation!(ListaSumariaSoloCaratula => ListaSumariaSoloCaratulaResponse, "ListaSumariaSoloCaratula", "m:ListaSumariaSoloCaratula", "ListaSumariaSoloCaratulaResponse", "ar.gov.afip.dia.serviciosweb.wutiDestinaciones/ListaSumariaSoloCaratula", true, true);
operation!(ListaSumariaTitulos => ListaSumariaTitulosResponse, "ListaSumariaTitulos", "m:ListaSumariaTitulos", "ListaSumariaTitulosResponse", "ar.gov.afip.dia.serviciosweb.wutiDestinaciones/ListaSumariaTitulos", true, true);
operation!(ListaSumariaContenedores => ListaSumariaContenedoresResponse, "ListaSumariaContenedores", "m:ListaSumariaContenedores", "ListaSumariaContenedoresResponse", "ar.gov.afip.dia.serviciosweb.wutiDestinaciones/ListaSumariaContenedores", true, true);
operation!(ListaSumariaLineaMercaderia => ListaSumariaLineaMercaderiaResponse, "ListaSumariaLineaMercaderia", "m:ListaSumariaLineaMercaderia", "ListaSumariaLineaMercaderiaResponse", "ar.gov.afip.dia.serviciosweb.wutiDestinaciones/ListaSumariaLineaMercaderia", true, true);
operation!(ListaSumaria => ListaSumariaResponse, "ListaSumaria", "m:ListaSumaria", "ListaSumariaResponse", "ar.gov.afip.dia.serviciosweb.wutiDestinaciones/ListaSumaria", true, true);
operation!(ListaContenedoresExpo => ListaContenedoresExpoResponse, "ListaContenedoresExpo", "m:ListaContenedoresExpo", "ListaContenedoresExpoResponse", "ar.gov.afip.dia.serviciosweb.wutiDestinaciones/ListaContenedoresExpo", true, true);
operation!(ListaDetallada => ListaDetalladaResponse, "ListaDetallada", "m:ListaDetallada", "ListaDetalladaResponse", "ar.gov.afip.dia.serviciosweb.wutiDestinaciones/ListaDetallada", true, true);
operation!(PndListaSumariaConFecha => PndListaSumariaConFechaResponse, "PndListaSumariaConFecha", "m:PndListaSumariaConFecha", "PndListaSumariaConFechaResponse", "ar.gov.afip.dia.serviciosweb.wutiDestinaciones/PndListaSumariaConFecha", true, false);
operation!(PndListaSumaria => PndListaSumariaResponse, "PndListaSumaria", "m:PndListaSumariaSinFecha", "PndListaSumariaSinFechaResponse", "ar.gov.afip.dia.serviciosweb.wutiDestinaciones/PndListaSumariaSinFecha", true, false);
operation!(PndListaDetalladaConFecha => PndListaDetalladaConFechaResponse, "PndListaDetalladaConFecha", "m:PndListaDetalladaConFecha", "PndListaDetalladaConFechaResponse", "ar.gov.afip.dia.serviciosweb.wutiDestinaciones/PndListaDetalladaConFecha", true, false);
operation!(PndListaDetallada => PndListaDetalladaResponse, "PndListaDetallada", "m:PndListaDetalladaSinFecha", "PndListaDetalladaSinFechaResponse", "ar.gov.afip.dia.serviciosweb.wutiDestinaciones/PndListaDetalladaSinFecha", true, false);
operation!(PndListaTitulosConFecha => PndListaTitulosConFechaResponse, "PndListaTitulosConFecha", "m:PndListaTitulosConFecha", "PndListaTitulosConFechaResponse", "ar.gov.afip.dia.serviciosweb.wutiDestinaciones/PndListaTitulosConFecha", true, false);
operation!(PndListaTitulos => PndListaTitulosResponse, "PndListaTitulos", "m:PndListaTitulosSinFecha", "PndListaTitulosSinFechaResponse", "ar.gov.afip.dia.serviciosweb.wutiDestinaciones/PndListaTitulosSinFecha", true, false);
operation!(PndListaContenedoresConFecha => PndListaContenedoresConFechaResponse, "PndListaContenedoresConFecha", "m:PndListaContenedoresConFecha", "PndListaContenedoresConFechaResponse", "ar.gov.afip.dia.serviciosweb.wutiDestinaciones/PndListaContenedoresConFecha", true, false);
operation!(PndListaContenedores => PndListaContenedoresResponse, "PndListaContenedores", "m:PndListaContenedoresSinFecha", "PndListaContenedoresSinFechaResponse", "ar.gov.afip.dia.serviciosweb.wutiDestinaciones/PndListaContenedoresSinFecha", true, false);
operation!(PndListaDepositoConFecha => PndListaDepositoConFechaResponse, "PndListaDepositoConFecha", "m:PndListaDepositoConFecha", "PndListaDepositoConFechaResponse", "ar.gov.afip.dia.serviciosweb.wutiDestinaciones/PndListaDepositoConFecha", true, false);
operation!(PndListaDeposito => PndListaDepositoResponse, "PndListaDeposito", "m:PndListaDepositoSinFecha", "PndListaDepositoSinFechaResponse", "ar.gov.afip.dia.serviciosweb.wutiDestinaciones/PndListaDepositoSinFecha", true, false);
operation!(ListaTitulo => ListaTituloResponse, "ListaTitulo", "m:ListaTitulo", "ListaTituloResponse", "ar.gov.afip.dia.serviciosweb.wutiDestinaciones/ListaTitulo", true, true);
operation!(ListaDepositos => ListaDepositosResponse, "ListaDepositos", "m:ListaDepositos", "ListaDepositosResponse", "ar.gov.afip.dia.serviciosweb.wutiDestinaciones/ListaDepositos", true, true);
operation!(ConsultaDesconsolidacion => ConsultaDesconsolidacionResponse, "ConsultaDesconsolidacion", "m:ConsultaDesconsolidacion", "ConsultaDesconsolidacionResponse", "ar.gov.afip.dia.serviciosweb.wutiDestinaciones/ConsultaDesconsolidacion", true, false);
operation!(ConsultaPorContenedor => ConsultaPorContenedorResponse, "ConsultaPorContenedor", "m:ConsultaPorContenedor", "ConsultaPorContenedorResponse", "ar.gov.afip.dia.serviciosweb.wutiDestinaciones/ConsultaPorContenedor", true, false);
operation!(ConsultaPorNroSalida => ConsultaPorNroSalidaResponse, "ConsultaPorNroSalida", "m:ConsultaPorNroSalida", "ConsultaPorNroSalidaResponse", "ar.gov.afip.dia.serviciosweb.wutiDestinaciones/ConsultaPorNroSalida", true, false);
operation!(ListaDestinacionesPorArribar => ListaDestinacionesPorArribarResponse, "listaDestinacionesPorArribar", "m:listaDestinacionesPorArribar", "listaDestinacionesPorArribarResponse", "ar.gov.afip.dia.serviciosweb.wutiDestinaciones/listaDestinacionesPorArribar", true, false);
operation!(ListaPemaPorMedioTransporte => ListaPemaPorMedioTransporteResponse, "listaPemaPorMedioTransporte", "m:listaPemaPorMedioTransporte", "listaPemaPorMedioTransporteResponse", "ar.gov.afip.dia.serviciosweb.wutiDestinaciones/listaPemaPorMedioTransporte", true, false);
operation!(Dummy => DummyResponse, "Dummy", "m:Dummy", "DummyResponse", "ar.gov.afip.dia.serviciosweb.wutiDestinaciones/Dummy", false, false);
