//! Typed wenysa requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wenysa",
    namespace: "Ar.Gov.Afip.Dia.ServiciosWeb.ServiciosEnysa",
    sandbox: "https://testdia.afip.gov.ar/DIA/WS/wEnysa/wEnysa.asmx",
    production: "https://servicios3.arca.gob.ar/DIA/WS/wEnysa/wEnysa.asmx",
    ticket: "wEnysa",
    extra_namespaces: "",
    soap12: false,
};

record!(CargaDatosVehiculo "CargaDatosVehiculo" [] {
    autenticacion: Autenticacion => "m:autenticacion",
    datos_vehiculo: Option<DatosVehiculo> => "m:datosVehiculo",
} []);

record!(Autenticacion "Autenticacion" [] {
    tipo_agente: Option<String> => "m:tipoAgente",
    usu_rol: Option<String> => "m:usuRol",
    usu_aduana: Option<String> => "m:usuAduana",
    lug_oper: Option<String> => "m:lugOper",
} ["m:token" => "token", "m:firma" => "sign"]);

record!(DatosVehiculo "DatosVehiculo" [] {
    anio_fabricacion: Option<String> => "m:anioFabricacion",
    color: Option<String> => "m:color",
    aduana_formulario: Option<String> => "m:aduanaFormulario",
    anio_formulario: Option<String> => "m:anioFormulario",
    apellido_materno: Option<String> => "m:apellidoMaterno",
    apellido_paterno: Option<String> => "m:apellidoPaterno",
    arrastre_si_no: Option<String> => "m:arrastreSiNo",
    codigo_aduana_movimiento: Option<String> => "m:codigoAduanaMovimiento",
    codigo_pais: Option<String> => "m:codigoPais",
    codigo_pais_vehiculo: Option<String> => "m:codigoPaisVehiculo",
    codigo_resguardo: Option<String> => "m:codigoResguardo",
    direccion: Option<String> => "m:direccion",
    fecha_documento_aut: Option<String> => "m:fechaDocumentoAut",
    fecha_movimiento: Option<String> => "m:fechaMovimiento",
    fecha_origen_documento: Option<String> => "m:fechaOrigenDocumento",
    fecha_vencimiento: Option<String> => "m:fechaVencimiento",
    marca: Option<String> => "m:marca",
    marca_modelo: Option<String> => "m:marcaModelo",
    modelo: Option<String> => "m:modelo",
    nacionalidad: Option<String> => "m:nacionalidad",
    nombres: Option<String> => "m:nombres",
    numero_chasis: Option<String> => "m:numeroChasis",
    numero_documento: Option<String> => "m:numeroDocumento",
    numero_formulario: Option<String> => "m:numeroFormulario",
    numero_motor: Option<String> => "m:numeroMotor",
    observaciones: Option<String> => "m:observaciones",
    pasajeros: i32 => "m:pasajeros",
    patente: Option<String> => "m:patente",
    propietario: Option<String> => "m:propietario",
    tipo_documento: Option<String> => "m:tipoDocumento",
    tipo_documento_aut: Option<String> => "m:tipoDocumentoAut",
    tipo_vehiculo: Option<String> => "m:tipoVehiculo",
    datos_alquiler: Option<DatosAlquiler> => "m:datosAlquiler",
} []);

record!(DatosAlquiler "DatosAlquiler" [] {
    tipo_contrato: Option<String> => "m:tipoContrato",
    numero_documento_empresa: Option<String> => "m:numeroDocumentoEmpresa",
    razon_social_empresa: Option<String> => "m:razonSocialEmpresa",
    domicilio_empresa: Option<String> => "m:domicilioEmpresa",
    tipo_documento_empresa: Option<String> => "m:tipoDocumentoEmpresa",
    numero_contrato: Option<String> => "m:numeroContrato",
    fecha_vencimiento_contrato: Option<String> => "m:fechaVencimientoContrato",
    datos_conductores: Option<ArrayOfDatosConductor> => "m:DatosConductores",
    seguros: Option<ArrayOfSeguro> => "m:Seguros",
} []);

record!(ArrayOfDatosConductor "ArrayOfDatosConductor" [] {
    datos_conductor: Vec<crate::Nillable<DatosConductor>> => "m:DatosConductor",
} []);

record!(DatosConductor "DatosConductor" [] {
    tipo_documento_conductor: Option<String> => "m:tipoDocumentoConductor",
    numero_documento_conductor: Option<String> => "m:numeroDocumentoConductor",
    nacionalidad: Option<String> => "m:nacionalidad",
    numero_licencia_conducir: Option<String> => "m:numeroLicenciaConducir",
    apellido_materno_conductor: Option<String> => "m:apellidoMaternoConductor",
    apellido_paterno_conductor: Option<String> => "m:apellidoPaternoConductor",
    nombre_conductor: Option<String> => "m:nombreConductor",
    titular: Option<String> => "m:titular",
} []);

record!(ArrayOfSeguro "ArrayOfSeguro" [] {
    seguro: Vec<crate::Nillable<Seguro>> => "m:Seguro",
} []);

record!(Seguro "Seguro" [] {
    numero_seguro: Option<String> => "m:numeroSeguro",
    fecha_inicio: Option<String> => "m:fechaInicio",
    fecha_fin: Option<String> => "m:fechaFin",
    razon_social_aseguradora: Option<String> => "m:razonSocialAseguradora",
} []);

record!(CargaDatosVehiculoResponse "CargaDatosVehiculoResponse" [] {
    carga_datos_vehiculo_result: Option<MsgError> => "m:CargaDatosVehiculoResult",
} []);

record!(MsgError "MsgError" [] {
    codigo_error: i32 => "m:codigoError",
    descripcion: Option<String> => "m:descripcion",
    descripcion_adicional: Option<String> => "m:descripcionAdicional",
} []);

record!(CargaEventoEntradaSalida "CargaEventoEntradaSalida" [] {
    autenticacion: Autenticacion => "m:autenticacion",
    evento_entrada_salida: Option<EventoEntradaSalida> => "m:eventoEntradaSalida",
} []);

record!(EventoEntradaSalida "EventoEntradaSalida" [] {
    aduana_evento: Option<String> => "m:aduanaEvento",
    aduana_formulario: Option<String> => "m:aduanaFormulario",
    anio_formulario: Option<String> => "m:anioFormulario",
    codigo_aduana_movimiento: Option<String> => "m:codigoAduanaMovimiento",
    codigo_pais: Option<String> => "m:codigoPais",
    codigo_resguardo: Option<String> => "m:codigoResguardo",
    fecha_cancelacion_documento: Option<String> => "m:fechaCancelacionDocumento",
    fecha_evento: Option<String> => "m:fechaEvento",
    fecha_movimiento: Option<String> => "m:fechaMovimiento",
    fecha_origen_documento: Option<String> => "m:fechaOrigenDocumento",
    fecha_vencimiento: Option<String> => "m:fechaVencimiento",
    numero_documento: Option<String> => "m:numeroDocumento",
    numero_formulario: Option<String> => "m:numeroFormulario",
    pasajeros: i32 => "m:pasajeros",
    patente: Option<String> => "m:patente",
    tipo_transaccion: Option<String> => "m:tipoTransaccion",
} []);

record!(CargaEventoEntradaSalidaResponse "CargaEventoEntradaSalidaResponse" [] {
    carga_evento_entrada_salida_result: Option<MsgError> => "m:CargaEventoEntradaSalidaResult",
} []);

record!(NotificaSalidaObservada "NotificaSalidaObservada" [] {
    autenticacion: Autenticacion => "m:autenticacion",
    salida_observada: Option<SalidaObservada> => "m:salidaObservada",
} []);

record!(SalidaObservada "SalidaObservada" [] {
    codigo_aduana_movimiento: Option<String> => "m:codigoAduanaMovimiento",
    codigo_resguardo: Option<String> => "m:codigoResguardo",
    fecha_movimiento: Option<String> => "m:fechaMovimiento",
    codigo_pais_vehiculo: Option<String> => "m:codigoPaisVehiculo",
    patente: Option<String> => "m:patente",
} []);

record!(NotificaSalidaObservadaResponse "NotificaSalidaObservadaResponse" [] {
    notifica_salida_observada_result: Option<MsgError> => "m:NotificaSalidaObservadaResult",
} []);

record!(ConsultaDatosVehiculo "ConsultaDatosVehiculo" [] {
    autenticacion: Autenticacion => "m:autenticacion",
    anio_formulario: Option<String> => "m:anioFormulario",
    tipo_transaccion: Option<String> => "m:tipoTransaccion",
    aduana_formulario: Option<String> => "m:aduanaFormulario",
    numero_formulario: Option<String> => "m:numeroFormulario",
} []);

record!(ConsultaDatosVehiculoResponse "ConsultaDatosVehiculoResponse" [] {
    consulta_datos_vehiculo_result: Option<DatosVehiculoResponse> => "m:ConsultaDatosVehiculoResult",
} []);

record!(DatosVehiculoResponse "DatosVehiculoResponse" [] {
    aduana_formulario: Option<String> => "m:aduanaFormulario",
    anio_formulario: Option<String> => "m:anioFormulario",
    datos_vehiculo: Option<DatosVehiculo> => "m:datosVehiculo",
    msg_error: Option<MsgError> => "m:msgError",
    numero_formulario: Option<String> => "m:numeroFormulario",
    tipo_transaccion: Option<String> => "m:tipoTransaccion",
} []);

record!(GetVersion "GetVersion" [] {

} []);

record!(GetVersionResponse "GetVersionResponse" [] {
    get_version_result: Option<String> => "m:GetVersionResult",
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

operation!(CargaDatosVehiculo => CargaDatosVehiculoResponse, "CargaDatosVehiculo", "m:CargaDatosVehiculo", "CargaDatosVehiculoResponse", "Ar.Gov.Afip.Dia.ServiciosWeb.ServiciosEnysa/CargaDatosVehiculo", true, true);
operation!(CargaEventoEntradaSalida => CargaEventoEntradaSalidaResponse, "CargaEventoEntradaSalida", "m:CargaEventoEntradaSalida", "CargaEventoEntradaSalidaResponse", "Ar.Gov.Afip.Dia.ServiciosWeb.ServiciosEnysa/CargaEventoEntradaSalida", true, true);
operation!(NotificaSalidaObservada => NotificaSalidaObservadaResponse, "NotificaSalidaObservada", "m:NotificaSalidaObservada", "NotificaSalidaObservadaResponse", "Ar.Gov.Afip.Dia.ServiciosWeb.ServiciosEnysa/NotificaSalidaObservada", true, true);
operation!(ConsultaDatosVehiculo => ConsultaDatosVehiculoResponse, "ConsultaDatosVehiculo", "m:ConsultaDatosVehiculo", "ConsultaDatosVehiculoResponse", "Ar.Gov.Afip.Dia.ServiciosWeb.ServiciosEnysa/ConsultaDatosVehiculo", true, false);
operation!(GetVersion => GetVersionResponse, "GetVersion", "m:GetVersion", "GetVersionResponse", "Ar.Gov.Afip.Dia.ServiciosWeb.ServiciosEnysa/GetVersion", false, false);
operation!(Dummy => DummyResponse, "Dummy", "m:Dummy", "DummyResponse", "Ar.Gov.Afip.Dia.ServiciosWeb.ServiciosEnysa/Dummy", false, false);
