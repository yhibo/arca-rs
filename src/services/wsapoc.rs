//! Typed wsapoc requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wsapoc",
    namespace: "http://tempuri.org/",
    sandbox: "https://eapoc-ws-qaext.afip.gob.ar/Service.asmx",
    production: "https://eapoc-ws.afip.gob.ar/service.asmx",
    ticket: "wsapoc",
    extra_namespaces: "",
    soap12: false,
};

record!(Dummy "Dummy" [] {

} []);

record!(DummyResponse "DummyResponse" [] {
    dummy_result: Option<DummyResponseType> => "m:DummyResult",
} []);

record!(DummyResponseType "DummyResponseType" [] {
    appserver: Option<String> => "m:appserver",
    dbserver: Option<String> => "m:dbserver",
    authserver: Option<String> => "m:authserver",
} []);

record!(GetAll "GetAll" ["m:Credencial" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:CUITDelegado" => "nestedcuit", "m:Credencial" => "close"] {

} []);

record!(GetAllResponse "GetAllResponse" [] {
    get_all_result: Option<MessageResponse> => "m:GetAllResult",
} []);

record!(MessageResponse "MessageResponse" [] {
    codigo: Option<String> => "m:codigo",
    descripcion: Option<String> => "m:descripcion",
    resultados: Option<crate::Nillable<ArrayOfPublicacionApoc>> => "m:resultados",
} []);

record!(ArrayOfPublicacionApoc "ArrayOfPublicacionAPOC" [] {
    publicacion_apoc: Vec<crate::Nillable<PublicacionApoc>> => "m:PublicacionAPOC",
} []);

record!(PublicacionApoc "PublicacionAPOC" [] {
    cuit: i64 => "m:Cuit",
    descripcion: Option<String> => "m:Descripcion",
    fecha_condicion: Option<String> => "m:FechaCondicion",
    fecha_publicacion: Option<String> => "m:FechaPublicacion",
} []);

record!(GetPublicacionApoc "GetPublicacionAPOC" ["m:Credencial" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:CUITDelegado" => "nestedcuit", "m:Credencial" => "close"] {
    cuit: i64 => "m:cuit",
} []);

record!(GetPublicacionApocResponse "GetPublicacionAPOCResponse" [] {
    get_publicacion_apoc_result: Option<MessageResponse> => "m:GetPublicacionAPOCResult",
} []);

record!(GetAllByPublicacion "GetAllByPublicacion" ["m:Credencial" => "open", "m:Token" => "nestedtoken", "m:Sign" => "nestedsign", "m:CUITDelegado" => "nestedcuit", "m:Credencial" => "close"] {
    desde: Option<String> => "m:desde",
    hasta: Option<String> => "m:hasta",
} []);

record!(GetAllByPublicacionResponse "GetAllByPublicacionResponse" [] {
    get_all_by_publicacion_result: Option<MessageResponse> => "m:GetAllByPublicacionResult",
} []);

operation!(Dummy => DummyResponse, "Dummy", "m:Dummy", "DummyResponse", "http://tempuri.org/Service/Dummy", false, false);
operation!(GetAll => GetAllResponse, "GetAll", "m:GetAll", "GetAllResponse", "http://tempuri.org/Service/GetAll", true, false);
operation!(GetPublicacionApoc => GetPublicacionApocResponse, "GetPublicacionAPOC", "m:GetPublicacionAPOC", "GetPublicacionAPOCResponse", "http://tempuri.org/Service/GetPublicacionAPOC", true, false);
operation!(GetAllByPublicacion => GetAllByPublicacionResponse, "GetAllByPublicacion", "m:GetAllByPublicacion", "GetAllByPublicacionResponse", "http://tempuri.org/Service/GetAllByPublicacion", true, false);
