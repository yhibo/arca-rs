//! The batch consultation may notify the taxpayer digitally. Reconcile an
//! uncertain outcome before deciding whether to repeat it.
//! [ARCA manual, page 8](https://www.arca.gob.ar/ws/documentacion/manuales/manualdesarrolladorWSRGIVA.pdf#page=8).
//!
//! Typed wsrgiva requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wsrgiva",
    namespace: "http://impl.service.wsrgiva.afip.gov.ar/RegimenPercepcionIVAService/",
    sandbox: "https://fwshomo.afip.gov.ar/wsrgiva/services/RegimenPercepcionIVAService",
    production: "https://serviciosjava.arca.gob.ar/wsrgiva/services/RegimenPercepcionIVAService",
    ticket: "",
    extra_namespaces: "",
    soap12: false,
};

record!(Dummy "dummy" [] {

} []);

record!(DummyResponse "dummyResponse" [] {
    return_value: DummyResponseData => "return",
} []);

record!(DummyResponseData "DummyResponse" [] {
    appserver: String => "appserver",
    authserver: String => "authserver",
    dbserver: String => "dbserver",
} []);

// The consultation can trigger a digital notification. See the ARCA manual `2.2.
record!(ConsultarConstanciaPorLoteV2 "consultarConstanciaPorLote_v2Request" ["authRequest" => "open", "token" => "nestedtoken", "sign" => "nestedsign", "cuitRepresentada" => "nestedcuit", "authRequest" => "close"] {
    datos_transaccion_array: DatosTransaccionArrayType => "datosTransaccionArray",
} []);

record!(DatosTransaccionArrayType "DatosTransaccionArrayType" [] {
    datos_transaccion: Vec<DatosTransaccionType> => "datosTransaccion",
} [] validate_cardinality {
    occurs(datos_transaccion, 1..=100);
});

record!(DatosTransaccionType "DatosTransaccionType" [] {
    cuit_contribuyente: i64 => "cuitContribuyente",
    tipo_bienes_involucrados: u8 => "tipoBienesInvolucrados",
} []);

record!(ConsultarConstanciaPorLoteV2Response "consultarConstanciaPorLote_v2Response" [] {
    return_value: ConstanciaArrayType => "return",
} []);

record!(ConstanciaArrayType "ConstanciaArrayType" [] {
    constancia: Vec<ConstanciaType> => "constancia",
} [] validate_cardinality {
    occurs(constancia, 1..=100);
});

record!(ConstanciaType "ConstanciaType" [] {
    fecha_consulta: String => "fechaConsulta",
    id_contribuyente: i64 => "idContribuyente",
    descripcion_contribuyente: Option<String> => "descripcionContribuyente",
    vigencia: Option<String> => "vigencia",
    codigo_leyenda: Option<i32> => "codigoLeyenda",
    descripcion_leyenda: Option<String> => "descripcionLeyenda",
    codigo_seguridad: Option<String> => "codigoSeguridad",
    codigo_error: Option<i32> => "codigoError",
    descripcion_error: Option<String> => "descripcionError",
} []);

operation!(Dummy => DummyResponse, "dummy", "", "dummyResponse", "http://impl.service.wsrgiva.afip.gov.ar/RegimenPercepcionIVAService/dummy", false, false);
operation!(ConsultarConstanciaPorLoteV2 => ConsultarConstanciaPorLoteV2Response, "consultarConstanciaPorLote_v2", "m:consultarConstanciaPorLote_v2Request", "consultarConstanciaPorLote_v2Response", "http://impl.service.wsrgiva.afip.gov.ar/RegimenPercepcionIVAService/consultarConstanciaPorLote_v2", true, true);
