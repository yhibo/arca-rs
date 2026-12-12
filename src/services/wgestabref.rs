//! Typed wgestabref requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wgestabref",
    namespace: "ar.gov.afip.dia.serviciosweb.wgesTabRef",
    sandbox: "https://testdia.afip.gov.ar/Dia/ws/wgesTabRef/wgesTabRef.asmx",
    production: "https://servicios3.arca.gob.ar/Dia/ws/wgesTabRef/wgesTabRef.asmx",
    ticket: "",
    extra_namespaces: "",
    soap12: false,
};

record!(ListaDescripcion "ListaDescripcion" [] {
    autentica: Autenticacion => "m:Autentica",
    id_referencia: Option<String> => "m:IdReferencia",
} []);

record!(Autenticacion "Autenticacion" ["m:Cuit" => "cuit"] {
    tipo_agente: Option<String> => "m:TipoAgente",
    rol: Option<String> => "m:Rol",
} ["m:Token" => "token", "m:Sign" => "sign"]);

record!(ListaDescripcionResponse "ListaDescripcionResponse" [] {
    lista_descripcion_result: Option<Descripciones> => "m:ListaDescripcionResult",
} []);

record!(Descripciones "Descripciones" [] {
    cod_error: i32 => "m:CodError",
    info_adicional: Option<String> => "m:InfoAdicional",
    id_referencia: Option<String> => "m:IdReferencia",
    descripciones: Option<ArrayOfDescripcion> => "m:Descripciones",
} []);

record!(ArrayOfDescripcion "ArrayOfDescripcion" [] {
    descripcion: Vec<crate::Nillable<Descripcion>> => "m:Descripcion",
} []);

record!(Descripcion "Descripcion" [] {
    codigo: Option<String> => "m:Codigo",
    descripcion: Option<String> => "m:Descripcion",
} []);

record!(ListaVigencias "ListaVigencias" [] {
    autentica: Autenticacion => "m:Autentica",
    id_referencia: Option<String> => "m:IdReferencia",
} []);

record!(ListaVigenciasResponse "ListaVigenciasResponse" [] {
    lista_vigencias_result: Option<Vigencias> => "m:ListaVigenciasResult",
} []);

record!(Vigencias "Vigencias" [] {
    cod_error: i32 => "m:CodError",
    info_adicional: Option<String> => "m:InfoAdicional",
    id_referencia: Option<String> => "m:IdReferencia",
    vigencias: Option<ArrayOfVigencia> => "m:Vigencias",
} []);

record!(ArrayOfVigencia "ArrayOfVigencia" [] {
    vigencia: Vec<crate::Nillable<Vigencia>> => "m:Vigencia",
} []);

record!(Vigencia "Vigencia" [] {
    codigo: Option<String> => "m:Codigo",
    descripcion: Option<String> => "m:Descripcion",
    vigencia_desde: Option<String> => "m:VigenciaDesde",
    vigencia_hasta: Option<String> => "m:VigenciaHasta",
} []);

record!(DocumentosVigentes "DocumentosVigentes" [] {
    autentica: Autenticacion => "m:Autentica",
} []);

record!(DocumentosVigentesResponse "DocumentosVigentesResponse" [] {
    documentos_vigentes_result: Option<VigenciasIndicador> => "m:DocumentosVigentesResult",
} []);

record!(VigenciasIndicador "VigenciasIndicador" [] {
    cod_error: i32 => "m:CodError",
    info_adicional: Option<String> => "m:InfoAdicional",
    vigencias_indicador: Option<ArrayOfVigenciaIndicador> => "m:VigenciasIndicador",
} []);

record!(ArrayOfVigenciaIndicador "ArrayOfVigenciaIndicador" [] {
    vigencia_indicador: Vec<crate::Nillable<VigenciaIndicador>> => "m:VigenciaIndicador",
} []);

record!(VigenciaIndicador "VigenciaIndicador" [] {
    codigo: Option<String> => "m:Codigo",
    descripcion: Option<String> => "m:Descripcion",
    vigencia_desde: Option<String> => "m:VigenciaDesde",
    vigencia_hasta: Option<String> => "m:VigenciaHasta",
    indicador: Option<String> => "m:Indicador",
} []);

record!(ListaPaisesAduanas "ListaPaisesAduanas" [] {
    autentica: Autenticacion => "m:Autentica",
    id_referencia: Option<String> => "m:IdReferencia",
} []);

record!(ListaPaisesAduanasResponse "ListaPaisesAduanasResponse" [] {
    lista_paises_aduanas_result: Option<PaisesAduanas> => "m:ListaPaisesAduanasResult",
} []);

record!(PaisesAduanas "PaisesAduanas" [] {
    cod_error: i32 => "m:CodError",
    info_adicional: Option<String> => "m:InfoAdicional",
    id_referencia: Option<String> => "m:IdReferencia",
    paises_aduanas: Option<ArrayOfPaisAduana> => "m:PaisesAduanas",
} []);

record!(ArrayOfPaisAduana "ArrayOfPaisAduana" [] {
    pais_aduana: Vec<crate::Nillable<PaisAduana>> => "m:PaisAduana",
} []);

record!(PaisAduana "PaisAduana" [] {
    codigo: Option<String> => "m:Codigo",
    descripcion: Option<String> => "m:Descripcion",
    vigencia_desde: Option<String> => "m:VigenciaDesde",
    vigencia_hasta: Option<String> => "m:VigenciaHasta",
    pais: Option<String> => "m:Pais",
    aduana: Option<String> => "m:Aduana",
} []);

record!(ListaEmpresas "ListaEmpresas" [] {
    autentica: Autenticacion => "m:Autentica",
    id_referencia: Option<String> => "m:IdReferencia",
} []);

record!(ListaEmpresasResponse "ListaEmpresasResponse" [] {
    lista_empresas_result: Option<Empresas> => "m:ListaEmpresasResult",
} []);

record!(Empresas "Empresas" [] {
    cod_error: i32 => "m:CodError",
    info_adicional: Option<String> => "m:InfoAdicional",
    id_referencia: Option<String> => "m:IdReferencia",
    empresas: Option<ArrayOfEmpresa> => "m:Empresas",
} []);

record!(ArrayOfEmpresa "ArrayOfEmpresa" [] {
    empresa: Vec<crate::Nillable<Empresa>> => "m:Empresa",
} []);

record!(Empresa "Empresa" [] {
    cuit: Option<String> => "m:Cuit",
    razon_social: Option<String> => "m:RazonSocial",
} []);

record!(ListaArancel "ListaArancel" [] {
    autentica: Autenticacion => "m:Autentica",
    id_referencia: Option<String> => "m:IdReferencia",
} []);

record!(ListaArancelResponse "ListaArancelResponse" [] {
    lista_arancel_result: Option<Opciones> => "m:ListaArancelResult",
} []);

record!(Opciones "Opciones" [] {
    cod_error: i32 => "m:CodError",
    info_adicional: Option<String> => "m:InfoAdicional",
    id_referencia: Option<String> => "m:IdReferencia",
    opciones: Option<ArrayOfOpcion> => "m:Opciones",
} []);

record!(ArrayOfOpcion "ArrayOfOpcion" [] {
    opcion: Vec<crate::Nillable<Opcion>> => "m:Opcion",
} []);

record!(Opcion "Opcion" [] {
    codigo: Option<String> => "m:Codigo",
    descripcion: Option<String> => "m:Descripcion",
    vigencia_desde: Option<String> => "m:VigenciaDesde",
    vigencia_hasta: Option<String> => "m:VigenciaHasta",
    opcion: Option<String> => "m:Opcion",
} []);

record!(ListaLugaresOperativos "ListaLugaresOperativos" [] {
    autentica: Autenticacion => "m:Autentica",
    id_referencia: Option<String> => "m:IdReferencia",
} []);

record!(ListaLugaresOperativosResponse "ListaLugaresOperativosResponse" [] {
    lista_lugares_operativos_result: Option<LugaresOperativos> => "m:ListaLugaresOperativosResult",
} []);

record!(LugaresOperativos "LugaresOperativos" [] {
    cod_error: i32 => "m:CodError",
    info_adicional: Option<String> => "m:InfoAdicional",
    id_referencia: Option<String> => "m:IdReferencia",
    lugares_operativos: Option<ArrayOfLugarOperativo> => "m:LugaresOperativos",
} []);

record!(ArrayOfLugarOperativo "ArrayOfLugarOperativo" [] {
    lugar_operativo: Vec<crate::Nillable<LugarOperativo>> => "m:LugarOperativo",
} []);

record!(LugarOperativo "LugarOperativo" [] {
    codigo: Option<String> => "m:Codigo",
    descripcion: Option<String> => "m:Descripcion",
    vigencia_desde: Option<String> => "m:VigenciaDesde",
    vigencia_hasta: Option<String> => "m:VigenciaHasta",
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
} []);

record!(ListaTablasReferencia "ListaTablasReferencia" [] {
    autentica: Autenticacion => "m:Autentica",
} []);

record!(ListaTablasReferenciaResponse "ListaTablasReferenciaResponse" [] {
    lista_tablas_referencia_result: Option<TablasReferencia> => "m:ListaTablasReferenciaResult",
} []);

record!(TablasReferencia "TablasReferencia" [] {
    cod_error: i32 => "m:CodError",
    info_adicional: Option<String> => "m:InfoAdicional",
    tablas_referencia: Option<ArrayOfTablaReferencia> => "m:TablasReferencia",
} []);

record!(ArrayOfTablaReferencia "ArrayOfTablaReferencia" [] {
    tabla_referencia: Vec<crate::Nillable<TablaReferencia>> => "m:TablaReferencia",
} []);

record!(TablaReferencia "TablaReferencia" [] {
    id_tab_ref: Option<String> => "m:IdTabRef",
    tab_ref_desc: Option<String> => "m:TabRefDesc",
    web_method: Option<String> => "m:WebMethod",
} []);

record!(ListaTablasReferenciaServicio "ListaTablasReferenciaServicio" [] {
    autentica: Autenticacion => "m:Autentica",
    id_servicio: Option<String> => "m:IdServicio",
} []);

record!(ListaTablasReferenciaServicioResponse "ListaTablasReferenciaServicioResponse" [] {
    lista_tablas_referencia_servicio_result: Option<TablasReferencia> => "m:ListaTablasReferenciaServicioResult",
} []);

record!(ListaDescripcionDecodificacion "ListaDescripcionDecodificacion" [] {
    autentica: Autenticacion => "m:Autentica",
    id_referencia: Option<String> => "m:IdReferencia",
} []);

record!(ListaDescripcionDecodificacionResponse "ListaDescripcionDecodificacionResponse" [] {
    lista_descripcion_decodificacion_result: Option<DescripcionesCodificaciones> => "m:ListaDescripcionDecodificacionResult",
} []);

record!(DescripcionesCodificaciones "DescripcionesCodificaciones" [] {
    cod_error: i32 => "m:CodError",
    info_adicional: Option<String> => "m:InfoAdicional",
    id_referencia: Option<String> => "m:IdReferencia",
    descripciones_codificaciones: Option<ArrayOfDescripcionCodificacion> => "m:DescripcionesCodificaciones",
} []);

record!(ArrayOfDescripcionCodificacion "ArrayOfDescripcionCodificacion" [] {
    descripcion_codificacion: Vec<crate::Nillable<DescripcionCodificacion>> => "m:DescripcionCodificacion",
} []);

record!(DescripcionCodificacion "DescripcionCodificacion" [] {
    codigo: Option<String> => "m:Codigo",
    descripcion: Option<String> => "m:Descripcion",
    codigo_iso: Option<String> => "m:CodigoIso",
} []);

record!(ListaDatoComplementario "ListaDatoComplementario" [] {
    autentica: Autenticacion => "m:Autentica",
    id_referencia: Option<String> => "m:IdReferencia",
} []);

record!(ListaDatoComplementarioResponse "ListaDatoComplementarioResponse" [] {
    lista_dato_complementario_result: Option<DatosComplementarios> => "m:ListaDatoComplementarioResult",
} []);

record!(DatosComplementarios "DatosComplementarios" [] {
    cod_error: i32 => "m:CodError",
    info_adicional: Option<String> => "m:InfoAdicional",
    id_referencia: Option<String> => "m:IdReferencia",
    datos_complementarios: Option<ArrayOfDatoComplementario> => "m:DatosComplementarios",
} []);

record!(ArrayOfDatoComplementario "ArrayOfDatoComplementario" [] {
    dato_complementario: Vec<crate::Nillable<DatoComplementario>> => "m:DatoComplementario",
} []);

record!(DatoComplementario "DatoComplementario" [] {
    codigo: Option<String> => "m:Codigo",
    descripcion: Option<String> => "m:Descripcion",
    vigencia_desde: Option<String> => "m:VigenciaDesde",
    vigencia_hasta: Option<String> => "m:VigenciaHasta",
    indicador: Option<String> => "m:Indicador",
    formato: Option<String> => "m:Formato",
} []);

record!(ConsultarFechaUltAct "ConsultarFechaUltAct" [] {
    autentica: Autenticacion => "m:Autentica",
    id_referencia: Option<String> => "m:IdReferencia",
} []);

record!(ConsultarFechaUltActResponse "ConsultarFechaUltActResponse" [] {
    consultar_fecha_ult_act_result: Option<FechaUltAct> => "m:ConsultarFechaUltActResult",
} []);

record!(FechaUltAct "FechaUltAct" [] {
    cod_error: i32 => "m:CodError",
    info_adicional: Option<String> => "m:InfoAdicional",
    fecha: String => "m:Fecha",
    id_referencia: Option<String> => "m:IdReferencia",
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

operation!(ListaDescripcion => ListaDescripcionResponse, "ListaDescripcion", "m:ListaDescripcion", "ListaDescripcionResponse", "ar.gov.afip.dia.serviciosweb.wgesTabRef/ListaDescripcion", true, false);
operation!(ListaVigencias => ListaVigenciasResponse, "ListaVigencias", "m:ListaVigencias", "ListaVigenciasResponse", "ar.gov.afip.dia.serviciosweb.wgesTabRef/ListaVigencias", true, false);
operation!(DocumentosVigentes => DocumentosVigentesResponse, "DocumentosVigentes", "m:DocumentosVigentes", "DocumentosVigentesResponse", "ar.gov.afip.dia.serviciosweb.wgesTabRef/DocumentosVigentes", true, false);
operation!(ListaPaisesAduanas => ListaPaisesAduanasResponse, "ListaPaisesAduanas", "m:ListaPaisesAduanas", "ListaPaisesAduanasResponse", "ar.gov.afip.dia.serviciosweb.wgesTabRef/ListaPaisesAduanas", true, false);
operation!(ListaEmpresas => ListaEmpresasResponse, "ListaEmpresas", "m:ListaEmpresas", "ListaEmpresasResponse", "ar.gov.afip.dia.serviciosweb.wgesTabRef/ListaEmpresas", true, false);
operation!(ListaArancel => ListaArancelResponse, "ListaArancel", "m:ListaArancel", "ListaArancelResponse", "ar.gov.afip.dia.serviciosweb.wgesTabRef/ListaArancel", true, false);
operation!(ListaLugaresOperativos => ListaLugaresOperativosResponse, "ListaLugaresOperativos", "m:ListaLugaresOperativos", "ListaLugaresOperativosResponse", "ar.gov.afip.dia.serviciosweb.wgesTabRef/ListaLugaresOperativos", true, false);
operation!(ListaTablasReferencia => ListaTablasReferenciaResponse, "ListaTablasReferencia", "m:ListaTablasReferencia", "ListaTablasReferenciaResponse", "ar.gov.afip.dia.serviciosweb.wgesTabRef/ListaTablasReferencia", true, false);
operation!(ListaTablasReferenciaServicio => ListaTablasReferenciaServicioResponse, "ListaTablasReferenciaServicio", "m:ListaTablasReferenciaServicio", "ListaTablasReferenciaServicioResponse", "ar.gov.afip.dia.serviciosweb.wgesTabRef/ListaTablasReferenciaServicio", true, false);
operation!(ListaDescripcionDecodificacion => ListaDescripcionDecodificacionResponse, "ListaDescripcionDecodificacion", "m:ListaDescripcionDecodificacion", "ListaDescripcionDecodificacionResponse", "ar.gov.afip.dia.serviciosweb.wgesTabRef/ListaDescripcionDecodificacion", true, false);
operation!(ListaDatoComplementario => ListaDatoComplementarioResponse, "ListaDatoComplementario", "m:ListaDatoComplementario", "ListaDatoComplementarioResponse", "ar.gov.afip.dia.serviciosweb.wgesTabRef/ListaDatoComplementario", true, false);
operation!(ConsultarFechaUltAct => ConsultarFechaUltActResponse, "ConsultarFechaUltAct", "m:ConsultarFechaUltAct", "ConsultarFechaUltActResponse", "ar.gov.afip.dia.serviciosweb.wgesTabRef/ConsultarFechaUltAct", true, false);
operation!(Dummy => DummyResponse, "Dummy", "m:Dummy", "DummyResponse", "ar.gov.afip.dia.serviciosweb.wgesTabRef/Dummy", false, false);
