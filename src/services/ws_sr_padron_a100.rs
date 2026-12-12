//! Typed ws_sr_padron_a100 requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "ws_sr_padron_a100",
    namespace: "http://a100.soap.ws.server.pucParam.sr/",
    sandbox: "https://awshomo.afip.gov.ar/sr-parametros/webservices/parameterServiceA100",
    production: "https://aws.afip.gov.ar/sr-parametros/webservices/parameterServiceA100",
    ticket: "ws_sr_padron_a100",
    extra_namespaces: "",
    soap12: false,
};

record!(Dummy "dummy" [] {

} []);

record!(DummyResponse "dummyResponse" [] {
    return_value: Option<DummyReturn> => "return",
} []);

record!(DummyReturn "dummyReturn" [] {
    appserver: Option<String> => "appserver",
    authserver: Option<String> => "authserver",
    dbserver: Option<String> => "dbserver",
} []);

record!(GetParameterCollectionByName "getParameterCollectionByName" ["token" => "token", "sign" => "sign", "cuitRepresentada" => "cuit"] {
    collection_name: String => "collectionName",
} []);

record!(GetParameterCollectionByNameResponse "getParameterCollectionByNameResponse" [] {
    parameter_collection_return: Option<ParameterCollectionReturn> => "parameterCollectionReturn",
} []);

record!(ParameterCollectionReturn "parameterCollectionReturn" [] {
    metadata: Option<Metadata> => "metadata",
    parameter_collection: Option<ParameterCollection> => "parameterCollection",
} []);

record!(Metadata "metadata" [] {
    fecha_hora: Option<String> => "fechaHora",
    servidor: Option<String> => "servidor",
} []);

record!(ParameterCollection "parameterCollection" [] {
    name: Option<String> => "name",
    parameter_list: Vec<crate::Nillable<Parameter>> => "parameterList",
} []);

record!(Parameter "parameter" [] {
    attribute_list: Vec<crate::Nillable<ParameterAttribute>> => "attributeList",
    description: Option<String> => "description",
    id: Option<String> => "id",
} []);

record!(ParameterAttribute "parameterAttribute" [] {
    name: Option<String> => "name",
    value: Option<String> => "value",
} []);

operation!(Dummy => DummyResponse, "dummy", "m:dummy", "dummyResponse", "", false, false);
operation!(GetParameterCollectionByName => GetParameterCollectionByNameResponse, "getParameterCollectionByName", "m:getParameterCollectionByName", "getParameterCollectionByNameResponse", "", true, false);
