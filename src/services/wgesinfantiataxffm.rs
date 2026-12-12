//! Typed wgesinfantiataxffm requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wgesinfantiataxffm",
    namespace: "ar.gob.afip.dia.serviciosWeb.wGesInfAntIataXFFM",
    sandbox: "https://testdia.afip.gob.ar/Dia/Ws/wGesInfAntIataXFFM/wGesInfAntIataXFFM.asmx",
    production: "https://servicios1.afip.gob.ar/Dia/Ws/wGesInfAntIataXFFM/wGesInfAntIataXFFM.asmx",
    ticket: "wgesinfantiataxffm",
    extra_namespaces: " xmlns:i=\"iata:datamodel:3\" xmlns:fm=\"iata:flightmanifest:1\"",
    soap12: false,
};

record!(InfAntIataXffm "InfAntIataXFFM" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    req_inf_ant_iata_xffm: Option<ReqInfAntIataXffm> => "fm:ReqInfAntIataXFFM",
} []);

record!(Autenticacion "Autenticacion" ["m:Token" => "token", "m:Sign" => "sign", "m:Cuit" => "cuit"] {
    tipo_agente: Option<String> => "m:TipoAgente",
    rol: Option<String> => "m:Rol",
} []);

record!(ReqInfAntIataXffm "ReqInfAntIataXFFM" [] {
    nro_transaccion: i64 => "fm:NroTransaccion",
    flight_manifest: Option<FlightManifestType> => "fm:FlightManifest",
} []);

record!(FlightManifestType "FlightManifestType" [] {
    message_header_document: Option<MessageHeaderDocumentType> => "fm:MessageHeaderDocument",
    business_header_document: Option<BusinessHeaderDocumentType> => "fm:BusinessHeaderDocument",
    logistics_transport_movement: Option<LogisticsTransportMovementType> => "fm:LogisticsTransportMovement",
    arrival_event: Vec<ArrivalEventType> => "fm:ArrivalEvent",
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
    included_header_note: Vec<HeaderNoteType> => "i:IncludedHeaderNote",
} []);

record!(HeaderNoteType "HeaderNoteType" [] {
    content_code: Option<crate::attributes::Code> => "i:ContentCode",
    content: Option<crate::attributes::Text> => "i:Content",
} []);

record!(LogisticsTransportMovementType "LogisticsTransportMovementType" [] {
    stage_code: Option<crate::attributes::Code> => "i:StageCode",
    mode_code: Option<crate::attributes::TransportModeCode> => "i:ModeCode",
    mode: Option<crate::attributes::Text> => "i:Mode",
    id: Option<crate::attributes::Identifier> => "i:ID",
    sequence_numeric: crate::FixedDecimal => "i:SequenceNumeric",
    total_gross_weight_measure: Option<crate::attributes::Measure> => "i:TotalGrossWeightMeasure",
    total_gross_volume_measure: Option<crate::attributes::Measure> => "i:TotalGrossVolumeMeasure",
    total_package_quantity: Option<crate::attributes::Quantity> => "i:TotalPackageQuantity",
    total_piece_quantity: Option<crate::attributes::Quantity> => "i:TotalPieceQuantity",
    master_responsible_transport_person: Option<TransportPersonType> => "i:MasterResponsibleTransportPerson",
    used_logistics_transport_means: Option<LogisticsTransportMeansType> => "i:UsedLogisticsTransportMeans",
    departure_event: Option<DepartureEventType> => "i:DepartureEvent",
    included_customs_note: Vec<CustomsNoteType> => "i:IncludedCustomsNote",
    related_consignment_customs_procedure: Option<ConsignmentCustomsProcedureType> => "i:RelatedConsignmentCustomsProcedure",
} []);

record!(TransportPersonType "TransportPersonType" [] {
    name: Option<crate::attributes::Text> => "i:Name",
} []);

record!(LogisticsTransportMeansType "LogisticsTransportMeansType" [] {
    name: Option<crate::attributes::Text> => "i:Name",
    registration_country: Option<RegistrationCountryType> => "i:RegistrationCountry",
} []);

record!(RegistrationCountryType "RegistrationCountryType" [] {
    id: Option<crate::attributes::CountryId> => "i:ID",
} []);

record!(DepartureEventType "DepartureEventType" [] {
    departure_occurrence_date_time: String => "i:DepartureOccurrenceDateTime",
    departure_date_time_type_code: Option<crate::attributes::Code> => "i:DepartureDateTimeTypeCode",
    occurrence_departure_location: Option<DepartureLocationType> => "i:OccurrenceDepartureLocation",
} []);

record!(DepartureLocationType "DepartureLocationType" [] {
    id: Option<crate::attributes::Identifier> => "i:ID",
    name: Option<crate::attributes::Text> => "i:Name",
    type_code: Option<crate::attributes::Code> => "i:TypeCode",
} []);

record!(CustomsNoteType "CustomsNoteType" [] {
    content_code: Option<crate::attributes::Code> => "i:ContentCode",
    content: Option<crate::attributes::Text> => "i:Content",
    subject_code: Option<crate::attributes::Code> => "i:SubjectCode",
    country_id: Option<crate::attributes::CountryId> => "i:CountryID",
} []);

record!(ConsignmentCustomsProcedureType "ConsignmentCustomsProcedureType" [] {
    goods_status_code: Option<crate::attributes::Code> => "i:GoodsStatusCode",
} []);

record!(ArrivalEventType "ArrivalEventType" [] {
    arrival_occurrence_date_time: Option<String> => "i:ArrivalOccurrenceDateTime",
    arrival_date_time_type_code: Option<crate::attributes::Code> => "i:ArrivalDateTimeTypeCode",
    departure_occurrence_date_time: Option<String> => "i:DepartureOccurrenceDateTime",
    departure_date_time_type_code: Option<crate::attributes::Code> => "i:DepartureDateTimeTypeCode",
    occurrence_arrival_location: Option<ArrivalLocationType> => "i:OccurrenceArrivalLocation",
    associated_transport_cargo: Vec<TransportCargoType> => "i:AssociatedTransportCargo",
} []);

record!(ArrivalLocationType "ArrivalLocationType" [] {
    id: Option<crate::attributes::Identifier> => "i:ID",
    name: Option<crate::attributes::Text> => "i:Name",
    type_code: Option<crate::attributes::Code> => "i:TypeCode",
    first_arrival_country_id: Option<crate::attributes::Identifier> => "i:FirstArrivalCountryID",
} []);

record!(TransportCargoType "TransportCargoType" [] {
    type_code: Option<crate::attributes::Code> => "i:TypeCode",
    utilized_unit_load_transport_equipment: Option<UnitLoadTransportEquipmentType> => "i:UtilizedUnitLoadTransportEquipment",
    included_master_consignment: Vec<MasterConsignmentType> => "i:IncludedMasterConsignment",
} []);

record!(UnitLoadTransportEquipmentType "UnitLoadTransportEquipmentType" [] {
    id: Option<crate::attributes::Identifier> => "i:ID",
    gross_weight_measure: Option<crate::attributes::Measure> => "i:GrossWeightMeasure",
    gross_volume_measure: Option<crate::attributes::Measure> => "i:GrossVolumeMeasure",
    piece_quantity: Option<crate::attributes::Quantity> => "i:PieceQuantity",
    build_type_code: Option<crate::attributes::Code> => "i:BuildTypeCode",
    characteristic_code: Option<crate::attributes::Code> => "i:CharacteristicCode",
    used_capacity_code: Option<crate::attributes::Code> => "i:UsedCapacityCode",
    operational_status_code: Option<crate::attributes::Code> => "i:OperationalStatusCode",
    loading_remark: Option<crate::attributes::Text> => "i:LoadingRemark",
    positioning_event: Option<PositioningEventType> => "i:PositioningEvent",
    operating_party: Option<OperatingPartyType> => "i:OperatingParty",
    on_carriage_transport_movement: Option<OnCarriageTransportMovementType> => "i:OnCarriageTransportMovement",
} []);

record!(PositioningEventType "PositioningEventType" [] {
    occurrence_positioning_location: Option<PositioningLocationType> => "i:OccurrencePositioningLocation",
} []);

record!(PositioningLocationType "PositioningLocationType" [] {
    id: Option<crate::attributes::Identifier> => "i:ID",
} []);

record!(OperatingPartyType "OperatingPartyType" [] {
    primary_id: Option<crate::attributes::Identifier> => "i:PrimaryID",
} []);

record!(OnCarriageTransportMovementType "OnCarriageTransportMovementType" [] {
    id: Option<crate::attributes::Identifier> => "i:ID",
    carrier_party: Option<CarrierPartyType> => "i:CarrierParty",
    on_carriage_event: Option<OnCarriageEventType> => "i:OnCarriageEvent",
    arrival_destination_event: Option<DestinationEventType> => "i:ArrivalDestinationEvent",
} []);

record!(CarrierPartyType "CarrierPartyType" [] {
    primary_id: Option<crate::attributes::Identifier> => "i:PrimaryID",
} []);

record!(OnCarriageEventType "OnCarriageEventType" [] {
    departure_occurrence_date_time: String => "i:DepartureOccurrenceDateTime",
    departure_date_time_type_code: Option<crate::attributes::Code> => "i:DepartureDateTimeTypeCode",
} []);

record!(DestinationEventType "DestinationEventType" [] {
    occurrence_destination_location: Option<DestinationLocationType> => "i:OccurrenceDestinationLocation",
} []);

record!(DestinationLocationType "DestinationLocationType" [] {
    id: Option<crate::attributes::Identifier> => "i:ID",
    name: Option<crate::attributes::Text> => "i:Name",
} []);

record!(MasterConsignmentType "MasterConsignmentType" [] {
    gross_weight_measure: Option<crate::attributes::Measure> => "i:GrossWeightMeasure",
    gross_volume_measure: Option<crate::attributes::Measure> => "i:GrossVolumeMeasure",
    density_group_code: Option<crate::attributes::Code> => "i:DensityGroupCode",
    package_quantity: Option<crate::attributes::Quantity> => "i:PackageQuantity",
    total_piece_quantity: Option<crate::attributes::Quantity> => "i:TotalPieceQuantity",
    summary_description: Option<crate::attributes::Text> => "i:SummaryDescription",
    transport_split_description: Option<crate::attributes::Text> => "i:TransportSplitDescription",
    movement_priority_code: Option<crate::attributes::Code> => "i:MovementPriorityCode",
    transport_contract_document: Option<TransportContractDocumentType> => "i:TransportContractDocument",
    origin_location: Option<OriginLocationType> => "i:OriginLocation",
    final_destination_location: Option<FinalDestinationLocationType> => "i:FinalDestinationLocation",
    handling_sph_instructions: Vec<SphInstructionsType> => "i:HandlingSPHInstructions",
    handling_ssr_instructions: Vec<SsrInstructionsType> => "i:HandlingSSRInstructions",
    handling_osi_instructions: Vec<OsiInstructionsType> => "i:HandlingOSIInstructions",
    included_customs_note: Vec<CustomsNoteType> => "i:IncludedCustomsNote",
    associated_consignment_customs_procedure: Option<ConsignmentCustomsProcedureType> => "i:AssociatedConsignmentCustomsProcedure",
    transport_logistics_package: Vec<LogisticsPackageType> => "i:TransportLogisticsPackage",
    on_carriage_transport_movement: Vec<OnCarriageTransportMovementType> => "i:OnCarriageTransportMovement",
    included_master_consignment_item: Option<ArrayOfCodeType> => "i:IncludedMasterConsignmentItem",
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

record!(LogisticsPackageType "LogisticsPackageType" [] {
    item_quantity: Option<crate::attributes::Quantity> => "i:ItemQuantity",
    gross_weight_measure: Option<crate::attributes::Measure> => "i:GrossWeightMeasure",
    linear_spatial_dimension: Option<SpatialDimensionType> => "i:LinearSpatialDimension",
} []);

record!(SpatialDimensionType "SpatialDimensionType" [] {
    width_measure: Option<crate::attributes::Measure> => "i:WidthMeasure",
    length_measure: Option<crate::attributes::Measure> => "i:LengthMeasure",
    height_measure: Option<crate::attributes::Measure> => "i:HeightMeasure",
} []);

record!(ArrayOfCodeType "ArrayOfCodeType" [] {
    type_code: Vec<crate::attributes::Code> => "i:TypeCode",
} []);

record!(InfAntIataXffmResponse "InfAntIataXFFMResponse" [] {
    inf_ant_iata_xffm_result: Option<String> => "m:InfAntIataXFFMResult",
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

operation!(InfAntIataXffm => InfAntIataXffmResponse, "InfAntIataXFFM", "m:InfAntIataXFFM", "InfAntIataXFFMResponse", "ar.gob.afip.dia.serviciosWeb.wGesInfAntIataXFFM/InfAntIataXFFM", true, true);
operation!(Dummy => DummyResponse, "Dummy", "m:Dummy", "DummyResponse", "ar.gob.afip.dia.serviciosWeb.wGesInfAntIataXFFM/Dummy", false, false);
