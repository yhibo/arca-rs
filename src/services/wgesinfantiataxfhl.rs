//! Typed wgesinfantiataxfhl requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wgesinfantiataxfhl",
    namespace: "ar.gob.afip.dia.serviciosWeb.wGesInfAntIataXFHL",
    sandbox: "https://testdia.afip.gob.ar/Dia/Ws/wGesInfAntIataXFHL/wGesInfAntIataXFHL.asmx",
    production: "https://servicios1.afip.gob.ar/Dia/Ws/wGesInfAntIataXFHL/wGesInfAntIataXFHL.asmx",
    ticket: "wgesinfantiataxfhl",
    extra_namespaces: " xmlns:i=\"iata:datamodel:3\" xmlns:hm=\"iata:housemanifest:1\"",
    soap12: false,
};

record!(InfAntIataXfhl "InfAntIataXFHL" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    req_inf_ant_iata_xfhl: Option<ReqInfAntIataXfhl> => "hm:ReqInfAntIataXFHL",
} []);

record!(Autenticacion "Autenticacion" ["m:Token" => "token", "m:Sign" => "sign", "m:Cuit" => "cuit"] {
    tipo_agente: Option<String> => "m:TipoAgente",
    rol: Option<String> => "m:Rol",
} []);

record!(ReqInfAntIataXfhl "ReqInfAntIataXFHL" [] {
    nro_transaccion: i64 => "hm:NroTransaccion",
    house_manifest: Option<HouseManifestType> => "hm:HouseManifest",
} []);

record!(HouseManifestType "HouseManifestType" [] {
    message_header_document: Option<MessageHeaderDocumentType> => "hm:MessageHeaderDocument",
    business_header_document: Option<BusinessHeaderDocumentType> => "hm:BusinessHeaderDocument",
    master_consignment: Option<MasterConsignmentType> => "hm:MasterConsignment",
} []);

record!(MessageHeaderDocumentType "MessageHeaderDocumentType" [] {
    id: Option<crate::attributes::Identifier> => "i:ID",
    name: Option<crate::attributes::Text> => "i:Name",
    type_code: Option<crate::attributes::DocumentCode> => "i:TypeCode",
    issue_date_time: String => "i:IssueDateTime",
    purpose_code: Option<crate::attributes::Code> => "i:PurposeCode",
    version_id: Option<crate::attributes::Identifier> => "i:VersionID",
    conversation_id: Option<crate::attributes::Identifier> => "i:ConversationID",
    sender_party: Vec<SenderPartyType> => "i:SenderParty",
    recipient_party: Vec<RecipientPartyType> => "i:RecipientParty",
} []);

record!(SenderPartyType "SenderPartyType" [] {
    primary_id: Option<crate::attributes::Identifier> => "i:PrimaryID",
} []);

record!(RecipientPartyType "RecipientPartyType" [] {
    primary_id: Option<crate::attributes::Identifier> => "i:PrimaryID",
} []);

record!(BusinessHeaderDocumentType "BusinessHeaderDocumentType" [] {
    id: Option<crate::attributes::Identifier> => "i:ID",
} []);

record!(MasterConsignmentType "MasterConsignmentType" [] {
    included_tare_gross_weight_measure: Option<crate::attributes::Measure> => "i:IncludedTareGrossWeightMeasure",
    consignment_item_quantity: Option<crate::attributes::Quantity> => "i:ConsignmentItemQuantity",
    package_quantity: Option<crate::attributes::Quantity> => "i:PackageQuantity",
    total_piece_quantity: Option<crate::attributes::Quantity> => "i:TotalPieceQuantity",
    product_id: Option<crate::attributes::Identifier> => "i:ProductID",
    transport_contract_document: Option<TransportContractDocumentType> => "i:TransportContractDocument",
    origin_location: Option<OriginLocationType> => "i:OriginLocation",
    final_destination_location: Option<FinalDestinationLocationType> => "i:FinalDestinationLocation",
    included_customs_note: Vec<CustomsNoteType> => "i:IncludedCustomsNote",
    included_house_consignment: Vec<HouseConsignmentType> => "i:IncludedHouseConsignment",
} []);

record!(TransportContractDocumentType "TransportContractDocumentType" [] {
    id: Option<crate::attributes::Identifier> => "i:ID",
} []);

record!(OriginLocationType "OriginLocationType" [] {
    id: Option<crate::attributes::Identifier> => "i:ID",
    name: Option<crate::attributes::Text> => "i:Name",
} []);

record!(FinalDestinationLocationType "FinalDestinationLocationType" [] {
    id: Option<crate::attributes::Identifier> => "i:ID",
    name: Option<crate::attributes::Text> => "i:Name",
} []);

record!(CustomsNoteType "CustomsNoteType" [] {
    content_code: Option<crate::attributes::Code> => "i:ContentCode",
    content: Option<crate::attributes::Text> => "i:Content",
    subject_code: Option<crate::attributes::Code> => "i:SubjectCode",
    country_id: Option<crate::attributes::CountryId> => "i:CountryID",
} []);

record!(HouseConsignmentType "HouseConsignmentType" [] {
    sequence_numeric: crate::FixedDecimal => "i:SequenceNumeric",
    gross_weight_measure: Option<crate::attributes::Measure> => "i:GrossWeightMeasure",
    package_quantity: Option<crate::attributes::Quantity> => "i:PackageQuantity",
    total_piece_quantity: Option<crate::attributes::Quantity> => "i:TotalPieceQuantity",
    summary_description: Option<crate::attributes::Text> => "i:SummaryDescription",
    transport_contract_document: Option<TransportContractDocumentType> => "i:TransportContractDocument",
    origin_location: Option<OriginLocationType> => "i:OriginLocation",
    final_destination_location: Option<FinalDestinationLocationType> => "i:FinalDestinationLocation",
    handling_sph_instructions: Vec<SphInstructionsType> => "i:HandlingSPHInstructions",
    handling_ssr_instructions: Vec<SsrInstructionsType> => "i:HandlingSSRInstructions",
    handling_osi_instructions: Vec<OsiInstructionsType> => "i:HandlingOSIInstructions",
    included_customs_note: Vec<CustomsNoteType> => "i:IncludedCustomsNote",
    associated_reference_document: Vec<ReferenceDocumentType> => "i:AssociatedReferenceDocument",
} []);

record!(SphInstructionsType "SPHInstructionsType" [] {
    description: Option<crate::attributes::Text> => "i:Description",
    description_code: Option<crate::attributes::Code> => "i:DescriptionCode",
} []);

record!(SsrInstructionsType "SSRInstructionsType" [] {
    description: Option<crate::attributes::Text> => "i:Description",
    description_code: Option<crate::attributes::Code> => "i:DescriptionCode",
} []);

record!(OsiInstructionsType "OSIInstructionsType" [] {
    description: Option<crate::attributes::Text> => "i:Description",
    description_code: Option<crate::attributes::Code> => "i:DescriptionCode",
} []);

record!(ReferenceDocumentType "ReferenceDocumentType" [] {
    id: Option<crate::attributes::Identifier> => "i:ID",
    issue_date_time: Option<String> => "i:IssueDateTime",
    type_code: Option<crate::attributes::DocumentCode> => "i:TypeCode",
    name: Option<crate::attributes::Text> => "i:Name",
    copy_indicator: Option<bool> => "i:CopyIndicator",
} []);

record!(InfAntIataXfhlResponse "InfAntIataXFHLResponse" [] {
    inf_ant_iata_xfhl_result: Option<String> => "m:InfAntIataXFHLResult",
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

operation!(InfAntIataXfhl => InfAntIataXfhlResponse, "InfAntIataXFHL", "m:InfAntIataXFHL", "InfAntIataXFHLResponse", "ar.gob.afip.dia.serviciosWeb.wGesInfAntIataXFHL/InfAntIataXFHL", true, true);
operation!(Dummy => DummyResponse, "Dummy", "m:Dummy", "DummyResponse", "ar.gob.afip.dia.serviciosWeb.wGesInfAntIataXFHL/Dummy", false, false);
