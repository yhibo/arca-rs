//! Typed wdepmovimientos requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wdepmovimientos",
    namespace: "ar.gov.afip.dia.serviciosweb.wdepMovimientos.wdepMovimientos",
    sandbox: "https://testdia.afip.gov.ar/dia/ws/wdepMovimientos/wdepMovimientos.asmx",
    production: "https://servicios3.arca.gob.ar/dia/ws/wdepMovimientos/wdepMovimientos.asmx",
    ticket: "wDepMovimientos",
    extra_namespaces: "",
    soap12: false,
};

record!(WdepIngresos "WdepIngresos" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    argwdep_ingresos: Option<ArgIngresoEntrada> => "m:argwdepIngresos",
} []);

record!(Autenticacion "Autenticacion" ["m:Token" => "token", "m:Sign" => "sign", "m:Cuit" => "cuit"] {
    tipo_agente: Option<String> => "m:TipoAgente",
    rol: Option<String> => "m:Rol",
} []);

record!(ArgIngresoEntrada "argIngresoEntrada" [] {
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    aduana_destino: Option<String> => "m:AduanaDestino",
    lugar_operativo_destino: Option<String> => "m:LugarOperativoDestino",
    nro_transaccion: i64 => "m:NroTransaccion",
    carga: Option<WdepIngresoEntrada> => "m:Carga",
} []);

record!(WdepIngresoEntrada "wdepIngresoEntrada" [] {
    id_deposito: Option<String> => "m:IdDeposito",
    nom_mat_medio: Option<String> => "m:NomMatMedio",
    id_declaracion: Option<String> => "m:IdDeclaracion",
    titulo_transporte: Option<String> => "m:TituloTransporte",
    nro_salida: Option<String> => "m:NroSalida",
    cierre_ingreso: Option<String> => "m:CierreIngreso",
    cant_total: i32 => "m:CantTotal",
    peso_total: crate::Decimal => "m:PesoTotal",
    conocimiento_embarque: Option<String> => "m:ConocimientoEmbarque",
    lineas_mercaderia: Option<ArrayOfIzpLineaMercaderia> => "m:LineasMercaderia",
    contenedores: Option<ArrayOfIzpContenedor> => "m:Contenedores",
} []);

record!(ArrayOfIzpLineaMercaderia "ArrayOfIZPLineaMercaderia" [] {
    izp_linea_mercaderia: Vec<IzpLineaMercaderia> => "m:IZPLineaMercaderia",
} []);

record!(IzpLineaMercaderia "IZPLineaMercaderia" [] {
    nro_linea: i32 => "m:NroLinea",
    cod_embalaje: Option<String> => "m:CodEmbalaje",
    tipo_embalaje: Option<String> => "m:TipoEmbalaje",
    localizacion_en_deposito: Option<String> => "m:LocalizacionEnDeposito",
    cantidad_ingresada: crate::Decimal => "m:CantidadIngresada",
    peso_ingresado: crate::Decimal => "m:PesoIngresado",
    cantidad_averiada: crate::Decimal => "m:CantidadAveriada",
} []);

record!(ArrayOfIzpContenedor "ArrayOfIZPContenedor" [] {
    izp_contenedor: Vec<IzpContenedor> => "m:IZPContenedor",
} []);

record!(IzpContenedor "IZPContenedor" [] {
    id_contenedor: Option<String> => "m:IdContenedor",
} []);

record!(WdepIngresosResponse "WdepIngresosResponse" [] {
    wdep_ingresos_result: Option<Recibo> => "m:WdepIngresosResult",
} []);

record!(Recibo "Recibo" [] {
    cod_err: i32 => "m:CodErr",
    des_error: Option<String> => "m:DesError",
    desc_adic_err: Option<String> => "m:DescAdicErr",
} []);

record!(WdepSalidas "WdepSalidas" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    argwdep_salidas: Option<ArgSzpEntrada> => "m:argwdepSalidas",
} []);

record!(ArgSzpEntrada "argSZPEntrada" [] {
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    aduana_destino: Option<String> => "m:AduanaDestino",
    lugar_operativo_destino: Option<String> => "m:LugarOperativoDestino",
    nro_transaccion: i64 => "m:NroTransaccion",
    carga: Option<WdepSzpEntrada> => "m:Carga",
} []);

record!(WdepSzpEntrada "wdepSZPEntrada" [] {
    salida: SzpSalida => "m:Salida",
    titulos: Option<ArrayOfSzpTitulo> => "m:Titulos",
} []);

record!(SzpSalida "SZPSalida" [] {
    id_declaracion: Option<String> => "m:IdDeclaracion",
    ruta: Option<String> => "m:Ruta",
    custodio: Option<String> => "m:Custodio",
    cierre_salida: Option<String> => "m:CierreSalida",
    tip_num_sal: SzpTipNumSal => "m:TipNumSal",
    salida_anulada: SzpSalidaAnulada => "m:SalidaAnulada",
    id_temporal_sin_transformacion: Option<String> => "m:IdTemporalSinTransformacion",
    id_temporal_con_transformacion: Option<String> => "m:IdTemporalConTransformacion",
    nom_medio_transporte: Option<String> => "m:NomMedioTransporte",
    lot_destino_transito: Option<String> => "m:LotDestinoTransito",
    ata: Szpata => "m:ATA",
    transportista: SzpTransportista => "m:Transportista",
    transporte: SzpTransporte => "m:Transporte",
    precintos: Option<String> => "m:Precintos",
    conductor: SzpConductor => "m:Conductor",
    portador: SzpPortador => "m:Portador",
} []);

record!(SzpTipNumSal "SZPTipNumSal" [] {
    tipo_salida: Option<String> => "m:TipoSalida",
    nro_salida: Option<String> => "m:NroSalida",
} []);

record!(SzpSalidaAnulada "SZPSalidaAnulada" [] {
    nro_salida_reemplazada: Option<String> => "m:NroSalidaReemplazada",
    observaciones: Option<String> => "m:Observaciones",
} []);

record!(Szpata "SZPATA" [] {
    id_ata: Option<String> => "m:IdATA",
    cuit_ata: Option<String> => "m:CuitATA",
} []);

record!(SzpTransportista "SZPTransportista" [] {
    nombre_transportista: Option<String> => "m:NombreTransportista",
    pais_transportista: Option<String> => "m:PaisTransportista",
    cuit_transportista: Option<String> => "m:CuitTransportista",
} []);

record!(SzpTransporte "SZPTransporte" [] {
    medio_transporte: Option<String> => "m:MedioTransporte",
    pais_medio_transporte: Option<String> => "m:PaisMedioTransporte",
    dominio_camion: Option<String> => "m:DominioCamion",
    id_pema_camion: Option<String> => "m:IdPEMACamion",
    pais_acoplado: Option<String> => "m:PaisAcoplado",
    dominio_acoplado: Option<String> => "m:DominioAcoplado",
    id_pema_acoplado: Option<String> => "m:IdPEMAAcoplado",
    dominio_otro: Option<String> => "m:DominioOtro",
} []);

record!(SzpConductor "SZPConductor" [] {
    nombre_conductor: Option<String> => "m:NombreConductor",
    tipo_doc_conductor: Option<String> => "m:TipoDocConductor",
    nro_doc_conductor: Option<String> => "m:NroDocConductor",
    nro_lic_conductor: Option<String> => "m:NroLicConductor",
    telefono_contacto: Option<String> => "m:TelefonoContacto",
} []);

record!(SzpPortador "SZPPortador" [] {
    nombre_portador: Option<String> => "m:NombrePortador",
    tipo_doc_portador: Option<String> => "m:TipoDocPortador",
    nro_doc_portador: Option<String> => "m:NroDocPortador",
} []);

record!(ArrayOfSzpTitulo "ArrayOfSZPTitulo" [] {
    szp_titulo: Vec<SzpTitulo> => "m:SZPTitulo",
} []);

record!(SzpTitulo "SZPTitulo" [] {
    id_titulo: Option<String> => "m:IdTitulo",
    lineas_mercaderia: Option<ArrayOfSzpLineaMercaderia> => "m:LineasMercaderia",
    contenedores: Option<ArrayOfSzpContenedor> => "m:Contenedores",
} []);

record!(ArrayOfSzpLineaMercaderia "ArrayOfSZPLineaMercaderia" [] {
    szp_linea_mercaderia: Vec<SzpLineaMercaderia> => "m:SZPLineaMercaderia",
} []);

record!(SzpLineaMercaderia "SZPLineaMercaderia" [] {
    nro_linea: i32 => "m:NroLinea",
    cod_embalaje: Option<String> => "m:CodEmbalaje",
    tipo_embalaje: Option<String> => "m:TipoEmbalaje",
    cantidad_egresada: i32 => "m:CantidadEgresada",
    peso_egresado: crate::Decimal => "m:PesoEgresado",
} []);

record!(ArrayOfSzpContenedor "ArrayOfSZPContenedor" [] {
    szp_contenedor: Vec<SzpContenedor> => "m:SZPContenedor",
} []);

record!(SzpContenedor "SZPContenedor" [] {
    id_contenedor: Option<String> => "m:IdContenedor",
    precintos: Option<String> => "m:Precintos",
    id_des: Option<String> => "m:IdDES",
    cond_ctd: Option<String> => "m:CondCtd",
    peso_egresado: crate::Decimal => "m:PesoEgresado",
} []);

record!(WdepSalidasResponse "WdepSalidasResponse" [] {
    wdep_salidas_result: Option<RtaWdepSalidas> => "m:WdepSalidasResult",
} []);

record!(RtaWdepSalidas "RtaWdepSalidas" [] {
    recibo: Option<Recibo> => "m:Recibo",
    nro_salida: Option<String> => "m:NroSalida",
} []);

record!(WdepSalidasPorMt "WdepSalidasPorMT" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    argwdep_salidas: Option<ArgSzpEntradaMt> => "m:argwdepSalidas",
} []);

record!(ArgSzpEntradaMt "argSZPEntradaMT" [] {
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    aduana_destino: Option<String> => "m:AduanaDestino",
    lugar_operativo_destino: Option<String> => "m:LugarOperativoDestino",
    nro_transaccion: i64 => "m:NroTransaccion",
    carga: Option<WdepSzpEntradaMt> => "m:Carga",
} []);

record!(WdepSzpEntradaMt "wdepSZPEntradaMT" [] {
    salida_mt: Option<WdepBaseSalida> => "m:SalidaMT",
    carga_suelta: Option<ArrayOfWdepBaseDeclaracion> => "m:CargaSuelta",
    contenedores: Option<ArrayOfWdepBaseContenedor> => "m:Contenedores",
} []);

record!(WdepBaseSalida "wdepBaseSalida" [] {
    ruta: Option<String> => "m:Ruta",
    custodio: Option<String> => "m:Custodio",
    tip_num_sal: Option<WdepBaseTipNumSal> => "m:TipNumSal",
    salida_anulada: Option<WdepBaseSalidaAnulada> => "m:SalidaAnulada",
    ata: Option<WdepBaseAta> => "m:ATA",
    transportista: Option<WdepBaseTransportista> => "m:Transportista",
    transporte: Option<WdepBaseTransporte> => "m:Transporte",
    precintos: Option<String> => "m:Precintos",
    conductor: Option<WdepBaseConductor> => "m:Conductor",
    peso_egresado: crate::FixedDecimal => "m:PesoEgresado",
} []);

record!(WdepBaseTipNumSal "wdepBaseTipNumSal" [] {
    tipo_salida: Option<String> => "m:TipoSalida",
    nro_salida: Option<String> => "m:NroSalida",
} []);

record!(WdepBaseSalidaAnulada "wdepBaseSalidaAnulada" [] {
    nro_salida_reemplazada: Option<String> => "m:NroSalidaReemplazada",
    observaciones: Option<String> => "m:Observaciones",
} []);

record!(WdepBaseAta "wdepBaseAta" [] {
    cuit_ata: Option<String> => "m:CuitATA",
} []);

record!(WdepBaseTransportista "wdepBaseTransportista" [] {
    cuit_transportista: Option<String> => "m:CuitTransportista",
    nombre_transportista: Option<String> => "m:NombreTransportista",
    pais_transportista: Option<String> => "m:PaisTransportista",
} []);

record!(WdepBaseTransporte "wdepBaseTransporte" [] {
    pais_camion: Option<String> => "m:PaisCamion",
    dominio_camion: Option<String> => "m:DominioCamion",
    pais_acoplado: Option<String> => "m:PaisAcoplado",
    dominio_acoplado: Option<String> => "m:DominioAcoplado",
} []);

record!(WdepBaseConductor "wdepBaseConductor" [] {
    nombre_conductor: Option<String> => "m:NombreConductor",
    tipo_doc_conductor: Option<String> => "m:TipoDocConductor",
    nro_doc_conductor: Option<String> => "m:NroDocConductor",
    nro_lic_conductor: Option<String> => "m:NroLicConductor",
    telefono_contacto: Option<String> => "m:TelefonoContacto",
} []);

record!(ArrayOfWdepBaseDeclaracion "ArrayOfWdepBaseDeclaracion" [] {
    declaracion: Vec<crate::Nillable<WdepBaseDeclaracion>> => "m:Declaracion",
} []);

record!(WdepBaseDeclaracion "wdepBaseDeclaracion" [] {
    id_declaracion: Option<String> => "m:IdDeclaracion",
    titulos: Option<ArrayOfWdepBaseTitulo> => "m:Titulos",
} []);

record!(ArrayOfWdepBaseTitulo "ArrayOfWdepBaseTitulo" [] {
    titulo: Vec<crate::Nillable<WdepBaseTitulo>> => "m:Titulo",
} []);

record!(WdepBaseTitulo "wdepBaseTitulo" [] {
    id_titulo: Option<String> => "m:IdTitulo",
    lineas_mercaderia: Option<ArrayOfWdepBaseLineaMercaderia> => "m:LineasMercaderia",
} []);

record!(ArrayOfWdepBaseLineaMercaderia "ArrayOfWdepBaseLineaMercaderia" [] {
    linea_mercaderia: Vec<crate::Nillable<WdepBaseLineaMercaderia>> => "m:LineaMercaderia",
} []);

record!(WdepBaseLineaMercaderia "wdepBaseLineaMercaderia" [] {
    nro_linea: i64 => "m:NroLinea",
    cod_embalaje: Option<String> => "m:CodEmbalaje",
    tipo_embalaje: Option<String> => "m:TipoEmbalaje",
    cantidad_egresada: crate::FixedDecimal => "m:CantidadEgresada",
    peso_egresado: crate::FixedDecimal => "m:PesoEgresado",
} []);

record!(ArrayOfWdepBaseContenedor "ArrayOfWdepBaseContenedor" [] {
    contenedor: Vec<crate::Nillable<WdepBaseContenedor>> => "m:Contenedor",
} []);

record!(WdepBaseContenedor "wdepBaseContenedor" [] {
    id_contenedor: Option<String> => "m:IdContenedor",
    precintos: Option<String> => "m:Precintos",
    peso_egresado: crate::FixedDecimal => "m:PesoEgresado",
    declaraciones: Option<ArrayOfWdepBaseContenedorDeclaracion> => "m:Declaraciones",
} []);

record!(ArrayOfWdepBaseContenedorDeclaracion "ArrayOfWdepBaseContenedorDeclaracion" [] {
    declaracion_contenedor: Vec<crate::Nillable<WdepBaseContenedorDeclaracion>> => "m:DeclaracionContenedor",
} []);

record!(WdepBaseContenedorDeclaracion "wdepBaseContenedorDeclaracion" [] {
    id_declaracion: Option<String> => "m:IdDeclaracion",
    titulos: Option<ArrayOfWdepBaseContenedorDeclaracionTitulo> => "m:Titulos",
} []);

record!(ArrayOfWdepBaseContenedorDeclaracionTitulo "ArrayOfWdepBaseContenedorDeclaracionTitulo" [] {
    titulo_contenedor: Vec<crate::Nillable<WdepBaseContenedorDeclaracionTitulo>> => "m:TituloContenedor",
} []);

record!(WdepBaseContenedorDeclaracionTitulo "wdepBaseContenedorDeclaracionTitulo" [] {
    id_titulo: Option<String> => "m:IdTitulo",
    peso: crate::FixedDecimal => "m:Peso",
} []);

record!(WdepSalidasPorMtResponse "WdepSalidasPorMTResponse" [] {
    wdep_salidas_por_mt_result: Option<RtaWdepSalidas> => "m:WdepSalidasPorMTResult",
} []);

record!(WdepListarRutas "WdepListarRutas" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    argwdep_listar_rutas: Option<ArgListarRutas> => "m:argwdepListarRutas",
} []);

record!(ArgListarRutas "argListarRutas" [] {
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    aduana_destino: Option<String> => "m:AduanaDestino",
    lugar_operativo_destino: Option<String> => "m:LugarOperativoDestino",
} []);

record!(WdepListarRutasResponse "WdepListarRutasResponse" [] {
    wdep_listar_rutas_result: Option<RtaWdepListarRutas> => "m:WdepListarRutasResult",
} []);

record!(RtaWdepListarRutas "RtaWdepListarRutas" [] {
    recibo: Option<Recibo> => "m:Recibo",
    lista_rutas: Option<ArrayOfWdepHojaRuta> => "m:ListaRutas",
} []);

record!(ArrayOfWdepHojaRuta "ArrayOfWdepHojaRuta" [] {
    wdep_hoja_ruta: Vec<WdepHojaRuta> => "m:wdepHojaRuta",
} []);

record!(WdepHojaRuta "wdepHojaRuta" [] {
    codigo: Option<String> => "m:Codigo",
    descripcion: Option<String> => "m:Descripcion",
    hoja_ruta: Option<String> => "m:HojaRuta",
} []);

record!(WdepListaTitulosPorContenedor "WdepListaTitulosPorContenedor" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    argwdep_lista_titulos_por_contenedor: Option<ArgListaTitulosPorContenedor> => "m:argwdepListaTitulosPorContenedor",
} []);

record!(ArgListaTitulosPorContenedor "argListaTitulosPorContenedor" [] {
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    id_contenedor: Option<String> => "m:IdContenedor",
} []);

record!(WdepListaTitulosPorContenedorResponse "WdepListaTitulosPorContenedorResponse" [] {
    wdep_lista_titulos_por_contenedor_result: Option<RtaWdepListaTitulosPorContenedor> => "m:WdepListaTitulosPorContenedorResult",
} []);

record!(RtaWdepListaTitulosPorContenedor "RtaWdepListaTitulosPorContenedor" [] {
    recibo: Option<Recibo> => "m:Recibo",
    contenedor: Option<WdepListaTitulosPorContenedorData> => "m:Contenedor",
} []);

record!(WdepListaTitulosPorContenedorData "wdepListaTitulosPorContenedor" [] {
    id_contenedor: Option<String> => "m:IdContenedor",
    declaraciones: Option<ArrayOfWdepListaTitulosPorContenedorItemDecla> => "m:Declaraciones",
} []);

record!(ArrayOfWdepListaTitulosPorContenedorItemDecla "ArrayOfWdepListaTitulosPorContenedorItemDecla" [] {
    declaracion: Vec<crate::Nillable<WdepListaTitulosPorContenedorItemDecla>> => "m:Declaracion",
} []);

record!(WdepListaTitulosPorContenedorItemDecla "wdepListaTitulosPorContenedorItemDecla" [] {
    id_declaracion: Option<String> => "m:IdDeclaracion",
    titulos: Option<ArrayOfWdepListaTitulosPorContenedorItemTit> => "m:Titulos",
} []);

record!(ArrayOfWdepListaTitulosPorContenedorItemTit "ArrayOfWdepListaTitulosPorContenedorItemTit" [] {
    titulo: Vec<crate::Nillable<WdepListaTitulosPorContenedorItemTit>> => "m:Titulo",
} []);

record!(WdepListaTitulosPorContenedorItemTit "wdepListaTitulosPorContenedorItemTit" [] {
    id_titulo: Option<String> => "m:IdTitulo",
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

operation!(WdepIngresos => WdepIngresosResponse, "WdepIngresos", "m:WdepIngresos", "WdepIngresosResponse", "ar.gov.afip.dia.serviciosweb.wdepMovimientos.wdepMovimientos/WdepIngresos", true, true);
operation!(WdepSalidas => WdepSalidasResponse, "WdepSalidas", "m:WdepSalidas", "WdepSalidasResponse", "ar.gov.afip.dia.serviciosweb.wdepMovimientos.wdepMovimientos/WdepSalidas", true, true);
operation!(WdepSalidasPorMt => WdepSalidasPorMtResponse, "WdepSalidasPorMT", "m:WdepSalidasPorMT", "WdepSalidasPorMTResponse", "ar.gov.afip.dia.serviciosweb.wdepMovimientos.wdepMovimientos/WdepSalidasPorMT", true, true);
operation!(WdepListarRutas => WdepListarRutasResponse, "WdepListarRutas", "m:WdepListarRutas", "WdepListarRutasResponse", "ar.gov.afip.dia.serviciosweb.wdepMovimientos.wdepMovimientos/WdepListarRutas", true, false);
operation!(WdepListaTitulosPorContenedor => WdepListaTitulosPorContenedorResponse, "WdepListaTitulosPorContenedor", "m:WdepListaTitulosPorContenedor", "WdepListaTitulosPorContenedorResponse", "ar.gov.afip.dia.serviciosweb.wdepMovimientos.wdepMovimientos/WdepListaTitulosPorContenedor", true, false);
operation!(Dummy => DummyResponse, "Dummy", "m:Dummy", "DummyResponse", "ar.gov.afip.dia.serviciosweb.wdepMovimientos.wdepMovimientos/Dummy", false, false);
