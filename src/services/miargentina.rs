//! Typed miargentina requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "miargentina",
    namespace: "https://serviciosnet.afip.gob.ar/miargentina-ws/",
    sandbox: "https://webserviceshomoext.afip.gob.ar/miargentina-ws/servicios.asmx",
    production: "https://wswss.afip.gob.ar/miargentina-ws/servicios.asmx",
    ticket: "miargentina-ws",
    extra_namespaces: "",
    soap12: false,
};

record!(Dummy "Dummy" [] {

} []);

record!(DummyResponse "DummyResponse" [] {
    dummy_result: Option<DummyResponseModel> => "m:DummyResult",
} []);

record!(DummyResponseModel "DummyResponseModel" [] {
    app_server: Option<String> => "m:AppServer",
    db_server: Option<String> => "m:DBServer",
    auth_server: Option<String> => "m:AuthServer",
} []);

record!(ObtenerInformacionLaboral "ObtenerInformacionLaboral" ["m:credencial" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:CUITrepresentada" => "nestedcuit", "m:credencial" => "close"] {
    cuil: i64 => "m:cuil",
} []);

record!(ObtenerInformacionLaboralResponse "ObtenerInformacionLaboralResponse" [] {
    obtener_informacion_laboral_result: Option<ItemRespuestaOfInformacionLaboralModel> => "m:ObtenerInformacionLaboralResult",
} []);

record!(ItemRespuestaOfInformacionLaboralModel "ItemRespuestaOfInformacionLaboralModel" [] {
    estado_transaccion: Option<ItemRespuestaEstado> => "m:EstadoTransaccion",
    datos: Option<InformacionLaboralModel> => "m:Datos",
} []);

record!(ItemRespuestaEstado "ItemRespuestaEstado" [] {
    id: Option<String> => "m:Id",
    codigo: i64 => "m:Codigo",
    descripcion: Option<String> => "m:Descripcion",
} []);

record!(InformacionLaboralModel "InformacionLaboralModel" [] {
    cuil: i64 => "m:Cuil",
    nombre: Option<String> => "m:Nombre",
    apellido: Option<String> => "m:Apellido",
    codigo_mensaje: i32 => "m:CodigoMensaje",
    mensaje: Option<String> => "m:Mensaje",
    mis_aportes: Option<ArrayOfMisAportesModel> => "m:MisAportes",
    mis_aportes_casas_particulares: Option<ArrayOfMisAportesCasasParticularesModel> => "m:MisAportesCasasParticulares",
} []);

record!(ArrayOfMisAportesModel "ArrayOfMisAportesModel" [] {
    item: Vec<crate::Nillable<MisAportesModel>> => "m:Item",
} []);

record!(MisAportesModel "MisAportesModel" [] {
    codigo_mensaje: i32 => "m:CodigoMensaje",
    mensaje: Option<String> => "m:Mensaje",
    cuit: Option<String> => "m:Cuit",
    razon_social: Option<String> => "m:RazonSocial",
    fecha_inicio_relacion_laboral: Option<String> => "m:FechaInicioRelacionLaboral",
    domicilio_laboral: Option<String> => "m:DomicilioLaboral",
    codigo_domicilio_laboral: Option<String> => "m:CodigoDomicilioLaboral",
    ultima_vez_que_fuiste_declarado_por_este_empleador: Option<String> => "m:UltimaVezQueFuisteDeclaradoPorEsteEmpleador",
    modalidad_contratacion: Option<String> => "m:ModalidadContratacion",
    estado_aportes_seguridad_social: Option<String> => "m:EstadoAportesSeguridadSocial",
    estado_aportes_obra_social: Option<String> => "m:EstadoAportesObraSocial",
    estado_contribuciones_obra_social: Option<String> => "m:EstadoContribucionesObraSocial",
} []);

record!(ArrayOfMisAportesCasasParticularesModel "ArrayOfMisAportesCasasParticularesModel" [] {
    item: Vec<crate::Nillable<MisAportesCasasParticularesModel>> => "m:Item",
} []);

record!(MisAportesCasasParticularesModel "MisAportesCasasParticularesModel" [] {
    codigo_mensaje: i32 => "m:CodigoMensaje",
    mensaje: Option<String> => "m:Mensaje",
    cuit: Option<String> => "m:Cuit",
    razon_social: Option<String> => "m:RazonSocial",
    obra_social: Option<String> => "m:ObraSocial",
    fecha_inicio_relacion_laboral: Option<String> => "m:FechaInicioRelacionLaboral",
    domicilio_laboral: Option<String> => "m:DomicilioLaboral",
    categoria_profesional: Option<String> => "m:CategoriaProfesional",
    horas_semanales: Option<String> => "m:HorasSemanales",
    modalidad_contratacion: Option<String> => "m:ModalidadContratacion",
    aseguradora_de_riesgos_del_trabajo: Option<String> => "m:AseguradoraDeRiesgosDelTrabajo",
    ultimo_pago_registrado: Option<String> => "m:UltimoPagoRegistrado",
} []);

operation!(Dummy => DummyResponse, "Dummy", "m:Dummy", "DummyResponse", "https://serviciosnet.afip.gob.ar/miargentina-ws/Dummy", false, false);
operation!(ObtenerInformacionLaboral => ObtenerInformacionLaboralResponse, "ObtenerInformacionLaboral", "m:ObtenerInformacionLaboral", "ObtenerInformacionLaboralResponse", "https://serviciosnet.afip.gob.ar/miargentina-ws/ObtenerInformacionLaboral", true, false);
