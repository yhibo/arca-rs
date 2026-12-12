//! Typed trabajo_f931 requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "trabajo_f931",
    namespace: "http://tempuri.org/",
    sandbox: "https://testdia.afip.gov.ar/diirss/trabajoF931/F931.asmx",
    production: "https://servicios1.afip.gov.ar/diirss/trabajof931/f931.asmx",
    ticket: "trabajo_f931",
    extra_namespaces: "",
    soap12: false,
};

record!(Dummy "dummy" [] {

} []);

record!(DummyResponse "dummyResponse" [] {
    dummy_result: Option<DummyResponseData> => "m:dummyResult",
} []);

record!(DummyResponseData "DummyResponse" [] {
    appserver: Option<String> => "m:appserver",
    dbserver: Option<String> => "m:dbserver",
    authserver: Option<String> => "m:authserver",
} []);

record!(GetRemEmpleado "getRemEmpleado" ["m:credencial" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:CUITDelegado" => "nestedcuit", "m:credencial" => "close"] {
    cuit_empleador: Option<String> => "m:cuitEmpleador",
    cuil_empleado: Option<String> => "m:cuilEmpleado",
    periodo: Option<String> => "m:periodo",
} []);

record!(GetRemEmpleadoResponse "getRemEmpleadoResponse" [] {
    get_rem_empleado_result: Option<Nominativa> => "m:getRemEmpleadoResult",
} []);

record!(Nominativa "Nominativa" [] {
    codigo_respuesta: Option<String> => "m:CodigoRespuesta",
    cuil: Option<String> => "m:Cuil",
    descripcion_respuesta: Option<String> => "m:DescripcionRespuesta",
    periodo_fiscal: Option<String> => "m:PeriodoFiscal",
    remuneracion_total: crate::FixedDecimal => "m:RemuneracionTotal",
    remuneracion_imponible_apss: crate::FixedDecimal => "m:RemuneracionImponibleAPSS",
    remuneracion_imponible_coss: crate::FixedDecimal => "m:RemuneracionImponibleCOSS",
} []);

record!(GetDeterminativa "getDeterminativa" ["m:credencial" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:CUITDelegado" => "nestedcuit", "m:credencial" => "close"] {
    cuit_empleador: Option<String> => "m:cuitEmpleador",
    periodo: Option<String> => "m:periodo",
} []);

record!(GetDeterminativaResponse "getDeterminativaResponse" [] {
    get_determinativa_result: Option<Determinativa> => "m:getDeterminativaResult",
} []);

record!(Determinativa "Determinativa" [] {
    codigo_respuesta: Option<String> => "m:CodigoRespuesta",
    descripcion_respuesta: Option<String> => "m:DescripcionRespuesta",
    periodo_fiscal: Option<String> => "m:PeriodoFiscal",
    remuneracion_total: crate::FixedDecimal => "m:RemuneracionTotal",
    remuneracion_imponible_apss: crate::FixedDecimal => "m:RemuneracionImponibleAPSS",
    cantidad_empleados: i64 => "m:CantidadEmpleados",
} []);

record!(GetRemEmpleadoV2 "getRemEmpleadoV2" ["m:credencial" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:CUITDelegado" => "nestedcuit", "m:credencial" => "close"] {
    cuit_empleador: Option<String> => "m:cuitEmpleador",
    trabajadores: Option<ArrayOfTrabajador> => "m:trabajadores",
    periodo: Option<String> => "m:periodo",
} []);

record!(ArrayOfTrabajador "ArrayOfTrabajador" [] {
    trabajador: Vec<crate::Nillable<Trabajador>> => "m:Trabajador",
} []);

record!(Trabajador "Trabajador" [] {
    cuil: Option<String> => "m:Cuil",
    periodo: i32 => "m:Periodo",
} []);

record!(GetRemEmpleadoV2Response "getRemEmpleadoV2Response" [] {
    get_rem_empleado_v2_result: Option<ArrayOfNominativa> => "m:getRemEmpleadoV2Result",
} []);

record!(ArrayOfNominativa "ArrayOfNominativa" [] {
    nominativa: Vec<crate::Nillable<Nominativa>> => "m:Nominativa",
} []);

record!(GetDeterminativaV2 "getDeterminativaV2" ["m:credencial" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:CUITDelegado" => "nestedcuit", "m:credencial" => "close"] {
    cuit_empleador: Option<String> => "m:cuitEmpleador",
    periodo: Option<String> => "m:periodo",
} []);

record!(GetDeterminativaV2Response "getDeterminativaV2Response" [] {
    get_determinativa_v2_result: Option<Determinativa> => "m:getDeterminativaV2Result",
} []);

record!(GetDatosEmpleadorRepro "getDatosEmpleadorREPRO" ["m:credencial" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:CUITDelegado" => "nestedcuit", "m:credencial" => "close"] {
    cuit: Option<String> => "m:cuit",
    periodoinicial: i32 => "m:periodoinicial",
    parametro: i32 => "m:parametro",
} []);

record!(GetDatosEmpleadorReproResponse "getDatosEmpleadorREPROResponse" [] {
    get_datos_empleador_repro_result: Option<DatosEmpleador> => "m:getDatosEmpleadorREPROResult",
} []);

record!(DatosEmpleador "DatosEmpleador" [] {
    codigo_respuesta: Option<String> => "m:CodigoRespuesta",
    descripcion_respuesta: Option<String> => "m:DescripcionRespuesta",
    periodo_inicial: i32 => "m:PeriodoInicial",
    parametro: i32 => "m:Parametro",
    cuit: i32 => "m:Cuit",
    periodo_ultimo: Option<String> => "m:PeriodoUltimo",
    nomina_ultima: Option<String> => "m:NominaUltima",
    moneda_extranjera: i32 => "m:MonedaExtranjera",
    dbcr_fiscal_ano1: crate::Decimal => "m:DbcrFiscalAno1",
    dbcr_fiscal_ano2: crate::Decimal => "m:DbcrFiscalAno2",
    dbcr_fiscal_ano3: crate::Decimal => "m:DbcrFiscalAno3",
    exportacion_ano1: crate::Decimal => "m:ExportacionAno1",
    exportacion_monto1: crate::Decimal => "m:ExportacionMonto1",
    exportacion_texto1: Option<String> => "m:ExportacionTexto1",
    exportacion_ano2: crate::Decimal => "m:ExportacionAno2",
    exportacion_monto2: crate::Decimal => "m:ExportacionMonto2",
    exportacion_texto2: Option<String> => "m:ExportacionTexto2",
    exportacion_ano3: crate::Decimal => "m:ExportacionAno3",
    exportacion_monto3: crate::Decimal => "m:ExportacionMonto3",
    exportacion_texto3: Option<String> => "m:ExportacionTexto3",
    cumplimiento_fiscal: i32 => "m:CumplimientoFiscal",
    denominacion: Option<String> => "m:Denominacion",
    nomina_inicial: Option<String> => "m:NominaInicial",
    variacion_ventas: crate::Decimal => "m:VariacionVentas",
    dbcr_fiscal_ratio1: crate::Decimal => "m:DbcrFiscalRatio1",
    dbcr_fiscal_ratio2: crate::Decimal => "m:DbcrFiscalRatio2",
    dbcr_fiscal_ratio3: crate::Decimal => "m:DbcrFiscalRatio3",
} []);

operation!(Dummy => DummyResponse, "dummy", "m:dummy", "dummyResponse", "http://tempuri.org/dummy", false, false);
operation!(GetRemEmpleado => GetRemEmpleadoResponse, "getRemEmpleado", "m:getRemEmpleado", "getRemEmpleadoResponse", "http://tempuri.org/getRemEmpleado", true, false);
operation!(GetDeterminativa => GetDeterminativaResponse, "getDeterminativa", "m:getDeterminativa", "getDeterminativaResponse", "http://tempuri.org/getDeterminativa", true, false);
operation!(GetRemEmpleadoV2 => GetRemEmpleadoV2Response, "getRemEmpleadoV2", "m:getRemEmpleadoV2", "getRemEmpleadoV2Response", "http://tempuri.org/getRemEmpleadoV2", true, false);
operation!(GetDeterminativaV2 => GetDeterminativaV2Response, "getDeterminativaV2", "m:getDeterminativaV2", "getDeterminativaV2Response", "http://tempuri.org/getDeterminativaV2", true, false);
operation!(GetDatosEmpleadorRepro => GetDatosEmpleadorReproResponse, "getDatosEmpleadorREPRO", "m:getDatosEmpleadorREPRO", "getDatosEmpleadorREPROResponse", "http://tempuri.org/getDatosEmpleadorREPRO", true, false);
