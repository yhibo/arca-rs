//! Typed wdiautides requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wdiautides",
    namespace: "ar.gov.afip.dia.serviciosWeb.WDiaUtiDES",
    sandbox: "https://testdia.afip.gov.ar/dia/ws/WDiaUtiDES/WDiaUtiDES.asmx",
    production: "https://servicios3.arca.gob.ar/Dia/Ws/WDiaUtiDES/WDiaUtiDES.asmx",
    ticket: "",
    extra_namespaces: "",
    soap12: false,
};

record!(ConsultaDispositivo "ConsultaDispositivo" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_identificador_dispositivo: Option<String> => "m:argIdentificadorDispositivo",
} []);

record!(Autenticacion "Autenticacion" ["m:Token" => "token", "m:Sign" => "sign", "m:Cuit" => "cuit"] {
    tipo_agente: Option<String> => "m:TipoAgente",
    rol: Option<String> => "m:Rol",
} []);

record!(ConsultaDispositivoResponse "ConsultaDispositivoResponse" [] {
    consulta_dispositivo_result: Option<RtaConsultaDispositivo> => "m:ConsultaDispositivoResult",
} []);

record!(RtaConsultaDispositivo "RtaConsultaDispositivo" [] {
    recibo: Option<Recibo> => "m:Recibo",
    dispositivos: Option<ArrayOfDispositivo> => "m:Dispositivos",
} []);

record!(Recibo "Recibo" [] {
    cod_err: i32 => "m:CodErr",
    des_error: Option<String> => "m:DesError",
    desc_adic_err: Option<String> => "m:DescAdicErr",
} []);

record!(ArrayOfDispositivo "ArrayOfDispositivo" [] {
    dispositivo: Vec<crate::Nillable<Dispositivo>> => "m:Dispositivo",
} []);

record!(Dispositivo "Dispositivo" [] {
    cuit_prestador: Option<String> => "m:CuitPrestador",
    identificador_dispositivo: Option<String> => "m:IdentificadorDispositivo",
    estado_operacion: Option<String> => "m:EstadoOperacion",
    fecha_estado_operacion: Option<String> => "m:FechaEstadoOperacion",
    identificador_destinacion: Option<String> => "m:IdentificadorDestinacion",
    identificador_contenedor: Option<String> => "m:IdentificadorContenedor",
    identificador_aduana: Option<String> => "m:IdentificadorAduana",
    identificador_salida: Option<String> => "m:IdentificadorSalida",
} []);

record!(ConsultaContenedor "ConsultaContenedor" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_contenedor: Option<InContenedor> => "m:argContenedor",
} []);

record!(InContenedor "InContenedor" [] {
    identificador_destinacion: Option<String> => "m:IdentificadorDestinacion",
    identificador_dispositivo: Option<String> => "m:IdentificadorDispositivo",
    identificador_contenedor: Option<String> => "m:IdentificadorContenedor",
    estado_operacion: Option<String> => "m:EstadoOperacion",
    aduana_origen: Option<String> => "m:AduanaOrigen",
} []);

record!(ConsultaContenedorResponse "ConsultaContenedorResponse" [] {
    consulta_contenedor_result: Option<RtaConsultaContenedor> => "m:ConsultaContenedorResult",
} []);

record!(RtaConsultaContenedor "RtaConsultaContenedor" [] {
    recibo: Option<Recibo> => "m:Recibo",
    contenedores: Option<ArrayOfContenedor> => "m:Contenedores",
} []);

record!(ArrayOfContenedor "ArrayOfContenedor" [] {
    contenedor: Vec<crate::Nillable<Contenedor>> => "m:Contenedor",
} []);

record!(Contenedor "Contenedor" [] {
    identificador_destinacion: Option<String> => "m:IdentificadorDestinacion",
    identificador_dispositivo: Option<String> => "m:IdentificadorDispositivo",
    identificador_contenedor: Option<String> => "m:IdentificadorContenedor",
    estado_contenedor: Option<String> => "m:EstadoContenedor",
    identificador_salida: Option<String> => "m:IdentificadorSalida",
    identificador_aduana: Option<String> => "m:IdentificadorAduana",
    ind_usa_des: Option<String> => "m:IndUsaDES",
    cuit_prestador: Option<String> => "m:CUITPrestador",
    estado_operacion: Option<String> => "m:EstadoOperacion",
    fecha_estado_operacion: Option<String> => "m:FechaEstadoOperacion",
    fecha_estado_contenedor: Option<String> => "m:FechaEstadoContenedor",
} []);

record!(ActualizaDispositivo "ActualizaDispositivo" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_dispositivo: Option<InActualizaDispositivo> => "m:argDispositivo",
} []);

record!(InActualizaDispositivo "InActualizaDispositivo" [] {
    identificador_dispositivo: Option<String> => "m:IdentificadorDispositivo",
    identificador_destinacion: Option<String> => "m:IdentificadorDestinacion",
    contenedor: Option<String> => "m:Contenedor",
    estado: Option<String> => "m:Estado",
    fecha_estado: Option<String> => "m:FechaEstado",
} []);

record!(ActualizaDispositivoResponse "ActualizaDispositivoResponse" [] {
    actualiza_dispositivo_result: Option<Recibo> => "m:ActualizaDispositivoResult",
} []);

record!(InicioCargaSuelta "InicioCargaSuelta" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_inicio_carga_suelta: Option<InInicioCargaSuelta> => "m:argInicioCargaSuelta",
} []);

record!(InInicioCargaSuelta "InInicioCargaSuelta" [] {
    identificador_dispositivo: Option<String> => "m:IdentificadorDispositivo",
    identificador_destinacion: Option<String> => "m:IdentificadorDestinacion",
    pais_patente: Option<String> => "m:PaisPatente",
    fecha: Option<String> => "m:Fecha",
} []);

record!(InicioCargaSueltaResponse "InicioCargaSueltaResponse" [] {
    inicio_carga_suelta_result: Option<Recibo> => "m:InicioCargaSueltaResult",
} []);

record!(ConsultaDatosAta "ConsultaDatosATA" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_cuit_ata: Option<String> => "m:argCuitATA",
} []);

record!(ConsultaDatosAtaResponse "ConsultaDatosATAResponse" [] {
    consulta_datos_ata_result: Option<RtaConsultaDatosAta> => "m:ConsultaDatosATAResult",
} []);

record!(RtaConsultaDatosAta "RtaConsultaDatosATA" [] {
    recibo: Option<Recibo> => "m:Recibo",
    datos_ata: Option<DatosAta> => "m:DatosATA",
} []);

record!(DatosAta "DatosATA" [] {
    cuit_ata: Option<String> => "m:CuitATA",
    codigo_estado: Option<String> => "m:CodigoEstado",
    razon_social: Option<String> => "m:RazonSocial",
} []);

record!(NovedadDispositivo "NovedadDispositivo" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_novedad_dispositivo: Option<InNovedadDispositivo> => "m:argNovedadDispositivo",
} []);

record!(InNovedadDispositivo "InNovedadDispositivo" [] {
    identificador_dispositivo: Option<String> => "m:IdentificadorDispositivo",
    tipo_dispositivo: Option<String> => "m:TipoDispositivo",
    identificador_dispositivo_interno: Option<String> => "m:IdentificadorDispositivoInterno",
    modelo_dispositivo: Option<String> => "m:ModeloDispositivo",
    novedad: Option<String> => "m:Novedad",
    identificador_dispositivo_satelital: Option<String> => "m:IdentificadorDispositivoSatelital",
    identificador_dispositivo_nuevo: Option<String> => "m:IdentificadorDispositivoNuevo",
} []);

record!(NovedadDispositivoResponse "NovedadDispositivoResponse" [] {
    novedad_dispositivo_result: Option<Recibo> => "m:NovedadDispositivoResult",
} []);

record!(ConsultaPemaPadron "ConsultaPemaPadron" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_consulta_pema_padron: Option<InConsultaPemaPadron> => "m:argConsultaPemaPadron",
} []);

record!(InConsultaPemaPadron "InConsultaPemaPadron" [] {
    identificador_dispositivo: Option<String> => "m:IdentificadorDispositivo",
    estado_dispositivo: Option<String> => "m:EstadoDispositivo",
    tipo_dispositivo: Option<String> => "m:TipoDispositivo",
} []);

record!(ConsultaPemaPadronResponse "ConsultaPemaPadronResponse" [] {
    consulta_pema_padron_result: Option<RtaConsultaPemaPadron> => "m:ConsultaPemaPadronResult",
} []);

record!(RtaConsultaPemaPadron "RtaConsultaPemaPadron" [] {
    recibo: Option<Recibo> => "m:Recibo",
    dispositivos_pema: Option<ArrayOfPema> => "m:DispositivosPema",
} []);

record!(ArrayOfPema "ArrayOfPema" [] {
    pema: Vec<crate::Nillable<Pema>> => "m:Pema",
} []);

record!(Pema "Pema" [] {
    identificador: Option<String> => "m:Identificador",
    tipo: Option<String> => "m:Tipo",
    estado: Option<String> => "m:Estado",
    fecha_estado: String => "m:FechaEstado",
    identificador_interno: Option<String> => "m:IdentificadorInterno",
    identificador_modelo: Option<String> => "m:IdentificadorModelo",
    fecha_alta: String => "m:FechaAlta",
    observaciones: Option<String> => "m:Observaciones",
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

operation!(ConsultaDispositivo => ConsultaDispositivoResponse, "ConsultaDispositivo", "m:ConsultaDispositivo", "ConsultaDispositivoResponse", "ar.gov.afip.dia.serviciosWeb.WDiaUtiDES/ConsultaDispositivo", true, false);
operation!(ConsultaContenedor => ConsultaContenedorResponse, "ConsultaContenedor", "m:ConsultaContenedor", "ConsultaContenedorResponse", "ar.gov.afip.dia.serviciosWeb.WDiaUtiDES/ConsultaContenedor", true, false);
operation!(ActualizaDispositivo => ActualizaDispositivoResponse, "ActualizaDispositivo", "m:ActualizaDispositivo", "ActualizaDispositivoResponse", "ar.gov.afip.dia.serviciosWeb.WDiaUtiDES/ActualizaDispositivo", true, true);
operation!(InicioCargaSuelta => InicioCargaSueltaResponse, "InicioCargaSuelta", "m:InicioCargaSuelta", "InicioCargaSueltaResponse", "ar.gov.afip.dia.serviciosWeb.WDiaUtiDES/InicioCargaSuelta", true, true);
operation!(ConsultaDatosAta => ConsultaDatosAtaResponse, "ConsultaDatosATA", "m:ConsultaDatosATA", "ConsultaDatosATAResponse", "ar.gov.afip.dia.serviciosWeb.WDiaUtiDES/ConsultaDatosATA", true, false);
operation!(NovedadDispositivo => NovedadDispositivoResponse, "NovedadDispositivo", "m:NovedadDispositivo", "NovedadDispositivoResponse", "ar.gov.afip.dia.serviciosWeb.WDiaUtiDES/NovedadDispositivo", true, true);
operation!(ConsultaPemaPadron => ConsultaPemaPadronResponse, "ConsultaPemaPadron", "m:ConsultaPemaPadron", "ConsultaPemaPadronResponse", "ar.gov.afip.dia.serviciosWeb.WDiaUtiDES/ConsultaPemaPadron", true, false);
operation!(Dummy => DummyResponse, "Dummy", "m:Dummy", "DummyResponse", "ar.gov.afip.dia.serviciosWeb.WDiaUtiDES/Dummy", false, false);
