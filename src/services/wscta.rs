//! Typed wscta requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wscta",
    namespace: "http://impl.service.cta.afip.gov.ar/CertificadoDNRPAService/",
    sandbox: "https://fwshomo.afip.gov.ar/wscta/services/CertificadoDNRPAService",
    production: "https://serviciosjava.afip.gob.ar/wscta/services/CertificadoDNRPAService",
    ticket: "wscta",
    extra_namespaces: "",
    soap12: false,
};

record!(Dummy "dummy" [] {

} []);

record!(DummyResponse "dummyResponse" [] {
    return_value: Option<DummyResponseData> => "return",
} []);

record!(DummyResponseData "DummyResponse" [] {
    appserver: String => "appserver",
    authserver: String => "authserver",
    dbserver: String => "dbserver",
} []);

record!(GetCertificadoPdf "getCertificadoPDF" ["token" => "token", "sign" => "sign"] {
    nro_certificado: i64 => "nroCertificado" + "cuitRepresentado",
    nro_dominio: String => "nroDominio",
} []);

record!(GetCertificadoPdfResponse "getCertificadoPDFResponse" [] {
    return_value: Option<CertificadoDto> => "return",
} []);

record!(CertificadoDto "CertificadoDTO" [] {
    documento_pdf: String => "documentoPDF",
    id_log: i64 => "idLog",
} []);

record!(RechazarCertificado "rechazarCertificado" ["token" => "token", "sign" => "sign"] {
    nro_certificado: i64 => "nroCertificado" + "cuitRepresentado",
    registro_seccional_dnrpa: String => "registroSeccionalDNRPA",
} []);

record!(RechazarCertificadoResponse "rechazarCertificadoResponse" [] {
    id_log: i64 => "idLog",
} []);

record!(AprobarCertificado "aprobarCertificado" ["token" => "token", "sign" => "sign"] {
    nro_certificado: i64 => "nroCertificado" + "cuitRepresentado",
    registro_seccional_dnrpa: String => "registroSeccionalDNRPA",
} []);

record!(AprobarCertificadoResponse "aprobarCertificadoResponse" [] {
    id_log: i64 => "idLog",
} []);

operation!(Dummy => DummyResponse, "dummy", "", "dummyResponse", "http://impl.service.cta.afip.gov.ar/CertificadoDNRPAService/dummy", false, false);
operation!(GetCertificadoPdf => GetCertificadoPdfResponse, "getCertificadoPDF", "m:getCertificadoPDF", "getCertificadoPDFResponse", "http://impl.service.cta.afip.gov.ar/CertificadoDNRPAService/getCertificadoPDF", true, false);
operation!(RechazarCertificado => RechazarCertificadoResponse, "rechazarCertificado", "m:rechazarCertificado", "rechazarCertificadoResponse", "http://impl.service.cta.afip.gov.ar/CertificadoDNRPAService/rechazarCertificado", true, true);
operation!(AprobarCertificado => AprobarCertificadoResponse, "aprobarCertificado", "m:aprobarCertificado", "aprobarCertificadoResponse", "http://impl.service.cta.afip.gov.ar/CertificadoDNRPAService/aprobarCertificado", true, true);
