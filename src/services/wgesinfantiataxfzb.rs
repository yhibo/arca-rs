//! Typed wgesinfantiataxfzb requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wgesinfantiataxfzb",
    namespace: "ar.gob.afip.dia.serviciosWeb.wGesInfAntIataXFZB",
    sandbox: "https://testdia.afip.gob.ar/Dia/Ws/wGesInfAntIataXFZB/wGesInfAntIataXFZB.asmx",
    production: "https://servicios1.afip.gob.ar/Dia/Ws/wGesInfAntIataXFZB/wGesInfAntIataXFZB.asmx",
    ticket: "wgesinfantiataxfzb",
    extra_namespaces: " xmlns:i=\"iata:datamodel:3\" xmlns:hw=\"iata:housewaybill:1\"",
    soap12: false,
};

record!(InfAntIataXfzb "InfAntIataXFZB" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    req_inf_ant_iata_xfzb: Option<ReqInfAntIataXfzb> => "hw:ReqInfAntIataXFZB",
} []);

record!(Autenticacion "Autenticacion" ["m:Token" => "token", "m:Sign" => "sign", "m:Cuit" => "cuit"] {
    tipo_agente: Option<String> => "m:TipoAgente",
    rol: Option<String> => "m:Rol",
} []);

record!(ReqInfAntIataXfzb "ReqInfAntIataXFZB" [] {
    nro_transaccion: i64 => "hw:NroTransaccion",
    house_waybill: Option<HouseWaybillType> => "hw:HouseWaybill",
} []);

record!(HouseWaybillType "HouseWaybillType" [] {
    message_header_document: Option<MessageHeaderDocumentType> => "hw:MessageHeaderDocument",
    business_header_document: Option<BusinessHeaderDocumentType> => "hw:BusinessHeaderDocument",
    master_consignment: Option<MasterConsignmentType> => "hw:MasterConsignment",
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
    signatory_consignor_authentication: Option<ConsignorAuthenticationType> => "i:SignatoryConsignorAuthentication",
    signatory_carrier_authentication: Option<CarrierAuthenticationType> => "i:SignatoryCarrierAuthentication",
} []);

record!(HeaderNoteType "HeaderNoteType" [] {
    content_code: Option<crate::attributes::Code> => "i:ContentCode",
    content: Option<crate::attributes::Text> => "i:Content",
} []);

record!(ConsignorAuthenticationType "ConsignorAuthenticationType" [] {
    signatory: Option<crate::attributes::Text> => "i:Signatory",
} []);

record!(CarrierAuthenticationType "CarrierAuthenticationType" [] {
    actual_date_time: String => "i:ActualDateTime",
    signatory: Option<crate::attributes::Text> => "i:Signatory",
    issue_authentication_location: Option<AuthenticationLocationType> => "i:IssueAuthenticationLocation",
} []);

record!(AuthenticationLocationType "AuthenticationLocationType" [] {
    name: Option<crate::attributes::Text> => "i:Name",
} []);

record!(MasterConsignmentType "MasterConsignmentType" [] {
    included_tare_gross_weight_measure: Option<crate::attributes::Measure> => "i:IncludedTareGrossWeightMeasure",
    total_piece_quantity: Option<crate::attributes::Quantity> => "i:TotalPieceQuantity",
    transport_contract_document: Option<TransportContractDocumentType> => "i:TransportContractDocument",
    origin_location: Option<OriginLocationType> => "i:OriginLocation",
    final_destination_location: Option<FinalDestinationLocationType> => "i:FinalDestinationLocation",
    included_house_consignment: Option<HouseConsignmentType> => "i:IncludedHouseConsignment",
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

record!(HouseConsignmentType "HouseConsignmentType" [] {
    id: Option<crate::attributes::Identifier> => "i:ID",
    additional_id: Option<crate::attributes::Identifier> => "i:AdditionalID",
    associated_reference_id: Option<crate::attributes::Identifier> => "i:AssociatedReferenceID",
    nil_carriage_value_indicator: Option<bool> => "i:NilCarriageValueIndicator",
    declared_value_for_carriage_amount: Option<crate::attributes::Amount> => "i:DeclaredValueForCarriageAmount",
    nil_customs_value_indicator: Option<bool> => "i:NilCustomsValueIndicator",
    declared_value_for_customs_amount: Option<crate::attributes::Amount> => "i:DeclaredValueForCustomsAmount",
    nil_insurance_value_indicator: Option<bool> => "i:NilInsuranceValueIndicator",
    insurance_value_amount: Option<crate::attributes::Amount> => "i:InsuranceValueAmount",
    total_charge_prepaid_indicator: Option<bool> => "i:TotalChargePrepaidIndicator",
    weight_total_charge_amount: Option<crate::attributes::Amount> => "i:WeightTotalChargeAmount",
    valuation_total_charge_amount: Option<crate::attributes::Amount> => "i:ValuationTotalChargeAmount",
    tax_total_charge_amount: Option<crate::attributes::Amount> => "i:TaxTotalChargeAmount",
    total_disbursement_prepaid_indicator: Option<bool> => "i:TotalDisbursementPrepaidIndicator",
    agent_total_disbursement_amount: Option<crate::attributes::Amount> => "i:AgentTotalDisbursementAmount",
    carrier_total_disbursement_amount: Option<crate::attributes::Amount> => "i:CarrierTotalDisbursementAmount",
    total_prepaid_charge_amount: Option<crate::attributes::Amount> => "i:TotalPrepaidChargeAmount",
    total_collect_charge_amount: Option<crate::attributes::Amount> => "i:TotalCollectChargeAmount",
    included_tare_gross_weight_measure: Option<crate::attributes::Measure> => "i:IncludedTareGrossWeightMeasure",
    gross_volume_measure: Option<crate::attributes::Measure> => "i:GrossVolumeMeasure",
    density_group_code: Option<crate::attributes::Code> => "i:DensityGroupCode",
    consignment_item_quantity: Option<crate::attributes::Quantity> => "i:ConsignmentItemQuantity",
    package_quantity: Option<crate::attributes::Quantity> => "i:PackageQuantity",
    total_piece_quantity: Option<crate::attributes::Quantity> => "i:TotalPieceQuantity",
    summary_description: Option<crate::attributes::Text> => "i:SummaryDescription",
    freight_rate_type_code: Option<crate::attributes::Code> => "i:FreightRateTypeCode",
    consignor_party: Option<ConsignorPartyType> => "i:ConsignorParty",
    consignee_party: Option<ConsigneePartyType> => "i:ConsigneeParty",
    freight_forwarder_party: Option<FreightForwarderPartyType> => "i:FreightForwarderParty",
    associated_party: Vec<AssociatedPartyType> => "i:AssociatedParty",
    applicable_transport_cargo_insurance: Option<TransportCargoInsuranceType> => "i:ApplicableTransportCargoInsurance",
    origin_location: Option<OriginLocationType> => "i:OriginLocation",
    final_destination_location: Option<FinalDestinationLocationType> => "i:FinalDestinationLocation",
    specified_logistics_transport_movement: Vec<LogisticsTransportMovementType> => "i:SpecifiedLogisticsTransportMovement",
    utilized_logistics_transport_equipment: Vec<LogisticsTransportEquipmentType> => "i:UtilizedLogisticsTransportEquipment",
    handling_sph_instructions: Vec<SphInstructionsType> => "i:HandlingSPHInstructions",
    handling_ssr_instructions: Vec<SsrInstructionsType> => "i:HandlingSSRInstructions",
    handling_osi_instructions: Vec<OsiInstructionsType> => "i:HandlingOSIInstructions",
    included_accounting_note: Vec<AccountingNoteType> => "i:IncludedAccountingNote",
    included_customs_note: Vec<CustomsNoteType> => "i:IncludedCustomsNote",
    associated_reference_document: Vec<ReferenceDocumentType> => "i:AssociatedReferenceDocument",
    associated_consignment_customs_procedure: Option<ConsignmentCustomsProcedureType> => "i:AssociatedConsignmentCustomsProcedure",
    applicable_origin_currency_exchange: Option<OriginCurrencyExchangeType> => "i:ApplicableOriginCurrencyExchange",
    applicable_destination_currency_exchange: Option<DestinationCurrencyExchangeType> => "i:ApplicableDestinationCurrencyExchange",
    applicable_logistics_service_charge: Option<LogisticsServiceChargeType> => "i:ApplicableLogisticsServiceCharge",
    applicable_logistics_allowance_charge: Option<LogisticsAllowanceChargeType> => "i:ApplicableLogisticsAllowanceCharge",
    included_house_consignment_item: Vec<HouseConsignmentItemType> => "i:IncludedHouseConsignmentItem",
} []);

record!(ConsignorPartyType "ConsignorPartyType" [] {
    primary_id: Option<crate::attributes::Identifier> => "i:PrimaryID",
    additional_id: Option<crate::attributes::Identifier> => "i:AdditionalID",
    name: Option<crate::attributes::Text> => "i:Name",
    account_id: Option<crate::attributes::Identifier> => "i:AccountID",
    postal_structured_address: Option<StructuredAddressType> => "i:PostalStructuredAddress",
    defined_trade_contact: Vec<TradeContactType> => "i:DefinedTradeContact",
} []);

record!(StructuredAddressType "StructuredAddressType" [] {
    postcode_code: Option<crate::attributes::Code> => "i:PostcodeCode",
    street_name: Option<crate::attributes::Text> => "i:StreetName",
    city_name: Option<crate::attributes::Text> => "i:CityName",
    country_id: Option<crate::attributes::CountryId> => "i:CountryID",
    country_name: Option<crate::attributes::Text> => "i:CountryName",
    country_sub_division_name: Option<crate::attributes::Text> => "i:CountrySubDivisionName",
    post_office_box: Option<crate::attributes::Text> => "i:PostOfficeBox",
    city_id: Option<crate::attributes::Identifier> => "i:CityID",
    country_sub_division_id: Option<crate::attributes::Identifier> => "i:CountrySubDivisionID",
    specified_address_location: Option<AddressLocationType> => "i:SpecifiedAddressLocation",
} []);

record!(AddressLocationType "AddressLocationType" [] {
    id: Option<crate::attributes::Identifier> => "i:ID",
    name: Option<crate::attributes::Text> => "i:Name",
    type_code: Option<crate::attributes::Code> => "i:TypeCode",
} []);

record!(TradeContactType "TradeContactType" [] {
    person_name: Option<crate::attributes::Text> => "i:PersonName",
    department_name: Option<crate::attributes::Text> => "i:DepartmentName",
    direct_telephone_communication: Option<TelephoneCommunicationType> => "i:DirectTelephoneCommunication",
    fax_communication: Option<FaxCommunicationType> => "i:FaxCommunication",
    uri_email_communication: Option<EmailCommunicationType> => "i:URIEmailCommunication",
    telex_communication: Option<TelexCommunicationType> => "i:TelexCommunication",
} []);

record!(TelephoneCommunicationType "TelephoneCommunicationType" [] {
    complete_number: Option<crate::attributes::Text> => "i:CompleteNumber",
} []);

record!(FaxCommunicationType "FaxCommunicationType" [] {
    complete_number: Option<crate::attributes::Text> => "i:CompleteNumber",
} []);

record!(EmailCommunicationType "EmailCommunicationType" [] {
    uriid: Option<crate::attributes::Identifier> => "i:URIID",
} []);

record!(TelexCommunicationType "TelexCommunicationType" [] {
    complete_number: Option<crate::attributes::Text> => "i:CompleteNumber",
} []);

record!(ConsigneePartyType "ConsigneePartyType" [] {
    primary_id: Option<crate::attributes::Identifier> => "i:PrimaryID",
    additional_id: Option<crate::attributes::Identifier> => "i:AdditionalID",
    name: Option<crate::attributes::Text> => "i:Name",
    account_id: Option<crate::attributes::Identifier> => "i:AccountID",
    postal_structured_address: Option<StructuredAddressType> => "i:PostalStructuredAddress",
    defined_trade_contact: Vec<TradeContactType> => "i:DefinedTradeContact",
} []);

record!(FreightForwarderPartyType "FreightForwarderPartyType" [] {
    primary_id: Option<crate::attributes::Identifier> => "i:PrimaryID",
    additional_id: Option<crate::attributes::Identifier> => "i:AdditionalID",
    name: Option<crate::attributes::Text> => "i:Name",
    account_id: Option<crate::attributes::Identifier> => "i:AccountID",
    postal_structured_address: Option<StructuredAddressType> => "i:PostalStructuredAddress",
    defined_trade_contact: Vec<TradeContactType> => "i:DefinedTradeContact",
} []);

record!(AssociatedPartyType "AssociatedPartyType" [] {
    primary_id: Option<crate::attributes::Identifier> => "i:PrimaryID",
    additional_id: Option<crate::attributes::Identifier> => "i:AdditionalID",
    name: Option<crate::attributes::Text> => "i:Name",
    role_code: Option<crate::attributes::PartyRoleCode> => "i:RoleCode",
    role: Option<crate::attributes::Text> => "i:Role",
    postal_structured_address: Option<StructuredAddressType> => "i:PostalStructuredAddress",
    defined_trade_contact: Vec<TradeContactType> => "i:DefinedTradeContact",
} []);

record!(TransportCargoInsuranceType "TransportCargoInsuranceType" [] {
    coverage_insurance_party: Option<InsurancePartyType> => "i:CoverageInsuranceParty",
} []);

record!(InsurancePartyType "InsurancePartyType" [] {
    role: Option<crate::attributes::Text> => "i:Role",
} []);

record!(LogisticsTransportMovementType "LogisticsTransportMovementType" [] {
    stage_code: Option<crate::attributes::Code> => "i:StageCode",
    mode_code: Option<crate::attributes::TransportModeCode> => "i:ModeCode",
    mode: Option<crate::attributes::Text> => "i:Mode",
    id: Option<crate::attributes::Identifier> => "i:ID",
    sequence_numeric: Option<crate::FixedDecimal> => "i:SequenceNumeric",
    used_logistics_transport_means: Option<LogisticsTransportMeansType> => "i:UsedLogisticsTransportMeans",
    arrival_event: Option<ArrivalEventType> => "i:ArrivalEvent",
    departure_event: Option<DepartureEventType> => "i:DepartureEvent",
} []);

record!(LogisticsTransportMeansType "LogisticsTransportMeansType" [] {
    name: Option<crate::attributes::Text> => "i:Name",
} []);

record!(ArrivalEventType "ArrivalEventType" [] {
    scheduled_occurrence_date_time: Option<String> => "i:ScheduledOccurrenceDateTime",
    occurrence_arrival_location: Option<ArrivalLocationType> => "i:OccurrenceArrivalLocation",
} []);

record!(ArrivalLocationType "ArrivalLocationType" [] {
    id: Option<crate::attributes::Identifier> => "i:ID",
    name: Option<crate::attributes::Text> => "i:Name",
    type_code: Option<crate::attributes::Code> => "i:TypeCode",
} []);

record!(DepartureEventType "DepartureEventType" [] {
    scheduled_occurrence_date_time: Option<String> => "i:ScheduledOccurrenceDateTime",
    occurrence_departure_location: Option<DepartureLocationType> => "i:OccurrenceDepartureLocation",
} []);

record!(DepartureLocationType "DepartureLocationType" [] {
    id: Option<crate::attributes::Identifier> => "i:ID",
    name: Option<crate::attributes::Text> => "i:Name",
    type_code: Option<crate::attributes::Code> => "i:TypeCode",
} []);

record!(LogisticsTransportEquipmentType "LogisticsTransportEquipmentType" [] {
    id: Option<crate::attributes::Identifier> => "i:ID",
    characteristic_code: Option<crate::attributes::Code> => "i:CharacteristicCode",
    characteristic: Option<crate::attributes::Text> => "i:Characteristic",
    affixed_logistics_seal: Option<LogisticsSealType> => "i:AffixedLogisticsSeal",
} []);

record!(LogisticsSealType "LogisticsSealType" [] {
    id: Option<crate::attributes::Identifier> => "i:ID",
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

record!(AccountingNoteType "AccountingNoteType" [] {
    content_code: Option<crate::attributes::Code> => "i:ContentCode",
    content: Option<crate::attributes::Text> => "i:Content",
} []);

record!(CustomsNoteType "CustomsNoteType" [] {
    content_code: Option<crate::attributes::Code> => "i:ContentCode",
    content: Option<crate::attributes::Text> => "i:Content",
    subject_code: Option<crate::attributes::Code> => "i:SubjectCode",
    country_id: Option<crate::attributes::CountryId> => "i:CountryID",
} []);

record!(ReferenceDocumentType "ReferenceDocumentType" [] {
    id: Option<crate::attributes::Identifier> => "i:ID",
    issue_date_time: Option<String> => "i:IssueDateTime",
    type_code: Option<crate::attributes::DocumentCode> => "i:TypeCode",
    name: Option<crate::attributes::Text> => "i:Name",
} []);

record!(ConsignmentCustomsProcedureType "ConsignmentCustomsProcedureType" [] {
    goods_status_code: Option<crate::attributes::Code> => "i:GoodsStatusCode",
} []);

record!(OriginCurrencyExchangeType "OriginCurrencyExchangeType" [] {
    source_currency_code: Option<crate::attributes::CurrencyCode> => "i:SourceCurrencyCode",
} []);

record!(DestinationCurrencyExchangeType "DestinationCurrencyExchangeType" [] {
    target_currency_code: Option<crate::attributes::CurrencyCode> => "i:TargetCurrencyCode",
    market_id: Option<crate::attributes::Identifier> => "i:MarketID",
    conversion_rate: Option<crate::FixedDecimal> => "i:ConversionRate",
} []);

record!(LogisticsServiceChargeType "LogisticsServiceChargeType" [] {
    service_type_code: Option<crate::attributes::Code> => "i:ServiceTypeCode",
} []);

record!(LogisticsAllowanceChargeType "LogisticsAllowanceChargeType" [] {
    id: Option<crate::attributes::Identifier> => "i:ID",
    reason: Option<crate::attributes::Text> => "i:Reason",
    actual_amount: Option<crate::attributes::Amount> => "i:ActualAmount",
    party_type_code: Option<crate::attributes::Code> => "i:PartyTypeCode",
} []);

record!(HouseConsignmentItemType "HouseConsignmentItemType" [] {
    sequence_numeric: Option<crate::FixedDecimal> => "i:SequenceNumeric",
    type_code: Vec<crate::attributes::Code> => "i:TypeCode",
    gross_weight_measure: Option<crate::attributes::Measure> => "i:GrossWeightMeasure",
    gross_volume_measure: Option<crate::attributes::Measure> => "i:GrossVolumeMeasure",
    total_charge_amount: Option<crate::attributes::Amount> => "i:TotalChargeAmount",
    package_quantity: Option<crate::attributes::Quantity> => "i:PackageQuantity",
    piece_quantity: Option<crate::attributes::Quantity> => "i:PieceQuantity",
    volumetric_factor: Option<crate::attributes::Text> => "i:VolumetricFactor",
    information: Option<crate::attributes::Text> => "i:Information",
    nature_identification_transport_cargo: Option<TransportCargoType> => "i:NatureIdentificationTransportCargo",
    origin_country: Option<OriginCountryType> => "i:OriginCountry",
    associated_unit_load_transport_equipment: Option<UnitLoadTransportEquipmentType> => "i:AssociatedUnitLoadTransportEquipment",
    transport_logistics_package: Vec<LogisticsPackageType> => "i:TransportLogisticsPackage",
    applicable_freight_rate_service_charge: Vec<FreightRateServiceChargeType> => "i:ApplicableFreightRateServiceCharge",
    associated_reference_document: Vec<ReferenceDocumentType> => "i:AssociatedReferenceDocument",
    specified_rate_combination_point_location: Option<RateCombinationPointLocationType> => "i:SpecifiedRateCombinationPointLocation",
} []);

record!(TransportCargoType "TransportCargoType" [] {
    identification: Option<crate::attributes::Text> => "i:Identification",
} []);

record!(OriginCountryType "OriginCountryType" [] {
    id: Option<crate::attributes::CountryId> => "i:ID",
} []);

record!(UnitLoadTransportEquipmentType "UnitLoadTransportEquipmentType" [] {
    id: Option<crate::attributes::Identifier> => "i:ID",
    tare_weight_measure: Option<crate::attributes::Measure> => "i:TareWeightMeasure",
    loaded_package_quantity: Option<crate::attributes::Quantity> => "i:LoadedPackageQuantity",
    characteristic_code: Option<crate::attributes::Code> => "i:CharacteristicCode",
    operating_party: Option<OperatingPartyType> => "i:OperatingParty",
} []);

record!(OperatingPartyType "OperatingPartyType" [] {
    primary_id: Option<crate::attributes::Identifier> => "i:PrimaryID",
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

record!(FreightRateServiceChargeType "FreightRateServiceChargeType" [] {
    category_code: Option<crate::attributes::Code> => "i:CategoryCode",
    commodity_item_id: Option<crate::attributes::Identifier> => "i:CommodityItemID",
    chargeable_weight_measure: Option<crate::attributes::Measure> => "i:ChargeableWeightMeasure",
    applied_rate: Option<crate::FixedDecimal> => "i:AppliedRate",
    applied_amount: Option<crate::attributes::Amount> => "i:AppliedAmount",
} []);

record!(RateCombinationPointLocationType "RateCombinationPointLocationType" [] {
    id: Option<crate::attributes::Identifier> => "i:ID",
} []);

record!(InfAntIataXfzbResponse "InfAntIataXFZBResponse" [] {
    inf_ant_iata_xfzb_result: Option<String> => "m:InfAntIataXFZBResult",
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

operation!(InfAntIataXfzb => InfAntIataXfzbResponse, "InfAntIataXFZB", "m:InfAntIataXFZB", "InfAntIataXFZBResponse", "ar.gob.afip.dia.serviciosWeb.wGesInfAntIataXFZB/InfAntIataXFZB", true, true);
operation!(Dummy => DummyResponse, "Dummy", "m:Dummy", "DummyResponse", "ar.gob.afip.dia.serviciosWeb.wGesInfAntIataXFZB/Dummy", false, false);
