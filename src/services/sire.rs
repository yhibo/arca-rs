//! Typed sire requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "sire",
    namespace: "http://www.afip.gob.ar/sire/c2005/",
    sandbox: "https://ws-aplicativos-reca.homo.afip.gob.ar/sire/ws/v1/c2005/2005",
    production: "https://ws-aplicativos-reca.afip.gob.ar/sire/ws/v1/c2005/2005",
    ticket: "sire-ws",
    extra_namespaces: "",
    soap12: false,
};

record!(Dummy "dummy" [] {

} []);

record!(DummyResponse "dummyResponse" [] {
    appserver: crate::Nillable<String> => "appserver",
    authserver: crate::Nillable<String> => "authserver",
    dbserver: crate::Nillable<String> => "dbserver",
} []);

record!(Emitir "emitir" ["token" => "token", "sign" => "sign", "cuitAgente" => "cuit"] {
    certificado: Certificado => "certificado",
} []);

record!(Certificado "certificado" [] {
    version: i32 => "version",
    codigo_trazabilidad: Option<String> => "codigoTrazabilidad",
    impuesto: i32 => "impuesto",
    regimen: i32 => "regimen",
    fecha_retencion: String => "fechaRetencion",
    condicion: Option<i32> => "condicion",
    imposibilidad_retencion: bool => "imposibilidadRetencion",
    motivo_no_retencion: Option<String> => "motivoNoRetencion",
    importe_retencion: crate::Decimal => "importeRetencion",
    importe_base_calculo: crate::Decimal => "importeBaseCalculo",
    regimen_exclusion: bool => "regimenExclusion",
    porcentaje_exclusion: Option<crate::Decimal> => "porcentajeExclusion",
    fecha_publicacion: Option<String> => "fechaPublicacion",
    tipo_comprobante: i32 => "tipoComprobante",
    fecha_comprobante: String => "fechaComprobante",
    numero_comprobante: Option<String> => "numeroComprobante",
    coe: Option<String> => "coe",
    coe_original: Option<String> => "coeOriginal",
    cae: Option<String> => "cae",
    importe_comprobante: crate::Decimal => "importeComprobante",
    motivo_emision_nota_credito: Option<String> => "motivoEmisionNotaCredito",
    cuit_retenido: i64 => "cuitRetenido",
    numero_certificado_original: Option<String> => "numeroCertificadoOriginal",
    fecha_retencion_certificado_original: Option<String> => "fechaRetencionCertificadoOriginal",
    importe_certificado_original: Option<crate::Decimal> => "importeCertificadoOriginal",
    motivo_anulacion: Option<i32> => "motivoAnulacion",
} []);

record!(EmitirResponse "emitirResponse" [] {
    certificado_nro: String => "certificadoNro",
    codigo_seguridad: String => "codigoSeguridad",
} []);

record!(Anular "anular" ["token" => "token", "sign" => "sign", "cuitAgente" => "cuit"] {
    certificado_anulacion: CertificadoAnulacion => "certificadoAnulacion",
} []);

record!(CertificadoAnulacion "certificadoAnulacion" [] {
    version: i32 => "version",
    codigo_trazabilidad: Option<String> => "codigoTrazabilidad",
    impuesto: i32 => "impuesto",
    numero_certificado: String => "numeroCertificado",
    motivo_anulacion: i32 => "motivoAnulacion",
} []);

record!(AnularResponse "anularResponse" [] {
    certificado_nro: String => "certificadoNro",
    codigo_seguridad: String => "codigoSeguridad",
} []);

record!(ConsultarCertificadoPorNumero "consultarCertificadoPorNumero" ["token" => "token", "sign" => "sign", "cuitAgente" => "cuit"] {
    numero_certificado: String => "numeroCertificado",
} []);

record!(ConsultarCertificadoPorNumeroResponse "consultarCertificadoPorNumeroResponse" [] {
    certificados: Vec<Certificado> => "certificados",
} []);

record!(ConsultarCertificadoPorComprobante "consultarCertificadoPorComprobante" ["token" => "token", "sign" => "sign", "cuitAgente" => "cuit"] {
    periodo: String => "periodo",
    tipo_comprobante: i32 => "tipoComprobante",
    numero_comprobante: String => "numeroComprobante",
} []);

record!(ConsultarCertificadoPorComprobanteResponse "consultarCertificadoPorComprobanteResponse" [] {
    certificados: Vec<Certificado> => "certificados",
} []);

operation!(Dummy => DummyResponse, "dummy", "m:dummy", "dummyResponse", "", false, false);
operation!(Emitir => EmitirResponse, "emitir", "m:emitir", "emitirResponse", "", true, true);
operation!(Anular => AnularResponse, "anular", "m:anular", "anularResponse", "", true, true);
operation!(ConsultarCertificadoPorNumero => ConsultarCertificadoPorNumeroResponse, "consultarCertificadoPorNumero", "m:consultarCertificadoPorNumero", "consultarCertificadoPorNumeroResponse", "", true, false);
operation!(ConsultarCertificadoPorComprobante => ConsultarCertificadoPorComprobanteResponse, "consultarCertificadoPorComprobante", "m:consultarCertificadoPorComprobante", "consultarCertificadoPorComprobanteResponse", "", true, false);
