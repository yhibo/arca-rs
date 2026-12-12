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
    id: Option<String> => "i:ID",
    name: Option<String> => "i:Name",
    type_code: Option<String> => "i:TypeCode",
    issue_date_time: String => "i:IssueDateTime",
    purpose_code: Option<String> => "i:PurposeCode",
    version_id: Option<String> => "i:VersionID",
    conversation_id: Option<String> => "i:ConversationID",
    sender_party: Vec<SenderPartyType> => "i:SenderParty",
    recipient_party: Vec<RecipientPartyType> => "i:RecipientParty",
} []);

record!(SenderPartyType "SenderPartyType" [] {
    primary_id: Option<String> => "i:PrimaryID",
} []);

record!(RecipientPartyType "RecipientPartyType" [] {
    primary_id: Option<String> => "i:PrimaryID",
} []);

record!(BusinessHeaderDocumentType "BusinessHeaderDocumentType" [] {
    id: Option<String> => "i:ID",
    included_header_note: Vec<HeaderNoteType> => "i:IncludedHeaderNote",
    signatory_consignor_authentication: Option<ConsignorAuthenticationType> => "i:SignatoryConsignorAuthentication",
    signatory_carrier_authentication: Option<CarrierAuthenticationType> => "i:SignatoryCarrierAuthentication",
} []);

record!(HeaderNoteType "HeaderNoteType" [] {
    content_code: Option<String> => "i:ContentCode",
    content: Option<String> => "i:Content",
} []);

record!(ConsignorAuthenticationType "ConsignorAuthenticationType" [] {
    signatory: Option<String> => "i:Signatory",
} []);

record!(CarrierAuthenticationType "CarrierAuthenticationType" [] {
    actual_date_time: String => "i:ActualDateTime",
    signatory: Option<String> => "i:Signatory",
    issue_authentication_location: Option<AuthenticationLocationType> => "i:IssueAuthenticationLocation",
} []);

record!(AuthenticationLocationType "AuthenticationLocationType" [] {
    name: Option<String> => "i:Name",
} []);

record!(MasterConsignmentType "MasterConsignmentType" [] {
    included_tare_gross_weight_measure: Option<crate::Decimal> => "i:IncludedTareGrossWeightMeasure",
    total_piece_quantity: Option<crate::Decimal> => "i:TotalPieceQuantity",
    transport_contract_document: Option<TransportContractDocumentType> => "i:TransportContractDocument",
    origin_location: Option<OriginLocationType> => "i:OriginLocation",
    final_destination_location: Option<FinalDestinationLocationType> => "i:FinalDestinationLocation",
    included_house_consignment: Option<HouseConsignmentType> => "i:IncludedHouseConsignment",
} []);

record!(TransportContractDocumentType "TransportContractDocumentType" [] {
    id: Option<String> => "i:ID",
} []);

record!(OriginLocationType "OriginLocationType" [] {
    id: Option<String> => "i:ID",
    name: Option<String> => "i:Name",
} []);

record!(FinalDestinationLocationType "FinalDestinationLocationType" [] {
    id: Option<String> => "i:ID",
    name: Option<String> => "i:Name",
} []);

record!(HouseConsignmentType "HouseConsignmentType" [] {
    id: Option<String> => "i:ID",
    additional_id: Option<String> => "i:AdditionalID",
    associated_reference_id: Option<String> => "i:AssociatedReferenceID",
    nil_carriage_value_indicator: Option<bool> => "i:NilCarriageValueIndicator",
    declared_value_for_carriage_amount: Option<crate::Decimal> => "i:DeclaredValueForCarriageAmount",
    nil_customs_value_indicator: Option<bool> => "i:NilCustomsValueIndicator",
    declared_value_for_customs_amount: Option<crate::Decimal> => "i:DeclaredValueForCustomsAmount",
    nil_insurance_value_indicator: Option<bool> => "i:NilInsuranceValueIndicator",
    insurance_value_amount: Option<crate::Decimal> => "i:InsuranceValueAmount",
    total_charge_prepaid_indicator: Option<bool> => "i:TotalChargePrepaidIndicator",
    weight_total_charge_amount: Option<crate::Decimal> => "i:WeightTotalChargeAmount",
    valuation_total_charge_amount: Option<crate::Decimal> => "i:ValuationTotalChargeAmount",
    tax_total_charge_amount: Option<crate::Decimal> => "i:TaxTotalChargeAmount",
    total_disbursement_prepaid_indicator: Option<bool> => "i:TotalDisbursementPrepaidIndicator",
    agent_total_disbursement_amount: Option<crate::Decimal> => "i:AgentTotalDisbursementAmount",
    carrier_total_disbursement_amount: Option<crate::Decimal> => "i:CarrierTotalDisbursementAmount",
    total_prepaid_charge_amount: Option<crate::Decimal> => "i:TotalPrepaidChargeAmount",
    total_collect_charge_amount: Option<crate::Decimal> => "i:TotalCollectChargeAmount",
    included_tare_gross_weight_measure: Option<crate::Decimal> => "i:IncludedTareGrossWeightMeasure",
    gross_volume_measure: Option<crate::Decimal> => "i:GrossVolumeMeasure",
    density_group_code: Option<String> => "i:DensityGroupCode",
    consignment_item_quantity: Option<crate::Decimal> => "i:ConsignmentItemQuantity",
    package_quantity: Option<crate::Decimal> => "i:PackageQuantity",
    total_piece_quantity: Option<crate::Decimal> => "i:TotalPieceQuantity",
    summary_description: Option<String> => "i:SummaryDescription",
    freight_rate_type_code: Option<String> => "i:FreightRateTypeCode",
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
    primary_id: Option<String> => "i:PrimaryID",
    additional_id: Option<String> => "i:AdditionalID",
    name: Option<String> => "i:Name",
    account_id: Option<String> => "i:AccountID",
    postal_structured_address: Option<StructuredAddressType> => "i:PostalStructuredAddress",
    defined_trade_contact: Vec<TradeContactType> => "i:DefinedTradeContact",
} []);

record!(StructuredAddressType "StructuredAddressType" [] {
    postcode_code: Option<String> => "i:PostcodeCode",
    street_name: Option<String> => "i:StreetName",
    city_name: Option<String> => "i:CityName",
    country_id: Option<String> => "i:CountryID",
    country_name: Option<String> => "i:CountryName",
    country_sub_division_name: Option<String> => "i:CountrySubDivisionName",
    post_office_box: Option<String> => "i:PostOfficeBox",
    city_id: Option<String> => "i:CityID",
    country_sub_division_id: Option<String> => "i:CountrySubDivisionID",
    specified_address_location: Option<AddressLocationType> => "i:SpecifiedAddressLocation",
} []);

record!(AddressLocationType "AddressLocationType" [] {
    id: Option<String> => "i:ID",
    name: Option<String> => "i:Name",
    type_code: Option<String> => "i:TypeCode",
} []);

record!(TradeContactType "TradeContactType" [] {
    person_name: Option<String> => "i:PersonName",
    department_name: Option<String> => "i:DepartmentName",
    direct_telephone_communication: Option<TelephoneCommunicationType> => "i:DirectTelephoneCommunication",
    fax_communication: Option<FaxCommunicationType> => "i:FaxCommunication",
    uri_email_communication: Option<EmailCommunicationType> => "i:URIEmailCommunication",
    telex_communication: Option<TelexCommunicationType> => "i:TelexCommunication",
} []);

record!(TelephoneCommunicationType "TelephoneCommunicationType" [] {
    complete_number: Option<String> => "i:CompleteNumber",
} []);

record!(FaxCommunicationType "FaxCommunicationType" [] {
    complete_number: Option<String> => "i:CompleteNumber",
} []);

record!(EmailCommunicationType "EmailCommunicationType" [] {
    uriid: Option<String> => "i:URIID",
} []);

record!(TelexCommunicationType "TelexCommunicationType" [] {
    complete_number: Option<String> => "i:CompleteNumber",
} []);

record!(ConsigneePartyType "ConsigneePartyType" [] {
    primary_id: Option<String> => "i:PrimaryID",
    additional_id: Option<String> => "i:AdditionalID",
    name: Option<String> => "i:Name",
    account_id: Option<String> => "i:AccountID",
    postal_structured_address: Option<StructuredAddressType> => "i:PostalStructuredAddress",
    defined_trade_contact: Vec<TradeContactType> => "i:DefinedTradeContact",
} []);

record!(FreightForwarderPartyType "FreightForwarderPartyType" [] {
    primary_id: Option<String> => "i:PrimaryID",
    additional_id: Option<String> => "i:AdditionalID",
    name: Option<String> => "i:Name",
    account_id: Option<String> => "i:AccountID",
    postal_structured_address: Option<StructuredAddressType> => "i:PostalStructuredAddress",
    defined_trade_contact: Vec<TradeContactType> => "i:DefinedTradeContact",
} []);

record!(AssociatedPartyType "AssociatedPartyType" [] {
    primary_id: Option<String> => "i:PrimaryID",
    additional_id: Option<String> => "i:AdditionalID",
    name: Option<String> => "i:Name",
    role_code: Option<String> => "i:RoleCode",
    role: Option<String> => "i:Role",
    postal_structured_address: Option<StructuredAddressType> => "i:PostalStructuredAddress",
    defined_trade_contact: Vec<TradeContactType> => "i:DefinedTradeContact",
} []);

record!(TransportCargoInsuranceType "TransportCargoInsuranceType" [] {
    coverage_insurance_party: Option<InsurancePartyType> => "i:CoverageInsuranceParty",
} []);

record!(InsurancePartyType "InsurancePartyType" [] {
    role: Option<String> => "i:Role",
} []);

record!(LogisticsTransportMovementType "LogisticsTransportMovementType" [] {
    stage_code: Option<String> => "i:StageCode",
    mode_code: Option<String> => "i:ModeCode",
    mode: Option<String> => "i:Mode",
    id: Option<String> => "i:ID",
    sequence_numeric: Option<crate::Decimal> => "i:SequenceNumeric",
    used_logistics_transport_means: Option<LogisticsTransportMeansType> => "i:UsedLogisticsTransportMeans",
    arrival_event: Option<ArrivalEventType> => "i:ArrivalEvent",
    departure_event: Option<DepartureEventType> => "i:DepartureEvent",
} []);

record!(LogisticsTransportMeansType "LogisticsTransportMeansType" [] {
    name: Option<String> => "i:Name",
} []);

record!(ArrivalEventType "ArrivalEventType" [] {
    scheduled_occurrence_date_time: Option<String> => "i:ScheduledOccurrenceDateTime",
    occurrence_arrival_location: Option<ArrivalLocationType> => "i:OccurrenceArrivalLocation",
} []);

record!(ArrivalLocationType "ArrivalLocationType" [] {
    id: Option<String> => "i:ID",
    name: Option<String> => "i:Name",
    type_code: Option<String> => "i:TypeCode",
} []);

record!(DepartureEventType "DepartureEventType" [] {
    scheduled_occurrence_date_time: Option<String> => "i:ScheduledOccurrenceDateTime",
    occurrence_departure_location: Option<DepartureLocationType> => "i:OccurrenceDepartureLocation",
} []);

record!(DepartureLocationType "DepartureLocationType" [] {
    id: Option<String> => "i:ID",
    name: Option<String> => "i:Name",
    type_code: Option<String> => "i:TypeCode",
} []);

record!(LogisticsTransportEquipmentType "LogisticsTransportEquipmentType" [] {
    id: Option<String> => "i:ID",
    characteristic_code: Option<String> => "i:CharacteristicCode",
    characteristic: Option<String> => "i:Characteristic",
    affixed_logistics_seal: Option<LogisticsSealType> => "i:AffixedLogisticsSeal",
} []);

record!(LogisticsSealType "LogisticsSealType" [] {
    id: Option<String> => "i:ID",
} []);

record!(SphInstructionsType "SPHInstructionsType" [] {
    description: Option<String> => "i:Description",
    description_code: Option<String> => "i:DescriptionCode",
} []);

record!(SsrInstructionsType "SSRInstructionsType" [] {
    description: Option<String> => "i:Description",
    description_code: Option<String> => "i:DescriptionCode",
} []);

record!(OsiInstructionsType "OSIInstructionsType" [] {
    description: Option<String> => "i:Description",
    description_code: Option<String> => "i:DescriptionCode",
} []);

record!(AccountingNoteType "AccountingNoteType" [] {
    content_code: Option<String> => "i:ContentCode",
    content: Option<String> => "i:Content",
} []);

record!(CustomsNoteType "CustomsNoteType" [] {
    content_code: Option<String> => "i:ContentCode",
    content: Option<String> => "i:Content",
    subject_code: Option<String> => "i:SubjectCode",
    country_id: Option<String> => "i:CountryID",
} []);

record!(ReferenceDocumentType "ReferenceDocumentType" [] {
    id: Option<String> => "i:ID",
    issue_date_time: Option<String> => "i:IssueDateTime",
    type_code: Option<String> => "i:TypeCode",
    name: Option<String> => "i:Name",
} []);

record!(ConsignmentCustomsProcedureType "ConsignmentCustomsProcedureType" [] {
    goods_status_code: Option<String> => "i:GoodsStatusCode",
} []);

record!(OriginCurrencyExchangeType "OriginCurrencyExchangeType" [] {
    source_currency_code: Option<String> => "i:SourceCurrencyCode",
} []);

record!(DestinationCurrencyExchangeType "DestinationCurrencyExchangeType" [] {
    target_currency_code: Option<String> => "i:TargetCurrencyCode",
    market_id: Option<String> => "i:MarketID",
    conversion_rate: Option<crate::Decimal> => "i:ConversionRate",
} []);

record!(LogisticsServiceChargeType "LogisticsServiceChargeType" [] {
    service_type_code: Option<String> => "i:ServiceTypeCode",
} []);

record!(LogisticsAllowanceChargeType "LogisticsAllowanceChargeType" [] {
    id: Option<String> => "i:ID",
    reason: Option<String> => "i:Reason",
    actual_amount: Option<crate::Decimal> => "i:ActualAmount",
    party_type_code: Option<String> => "i:PartyTypeCode",
} []);

record!(HouseConsignmentItemType "HouseConsignmentItemType" [] {
    sequence_numeric: Option<crate::Decimal> => "i:SequenceNumeric",
    type_code: Vec<String> => "i:TypeCode",
    gross_weight_measure: Option<crate::Decimal> => "i:GrossWeightMeasure",
    gross_volume_measure: Option<crate::Decimal> => "i:GrossVolumeMeasure",
    total_charge_amount: Option<crate::Decimal> => "i:TotalChargeAmount",
    package_quantity: Option<crate::Decimal> => "i:PackageQuantity",
    piece_quantity: Option<crate::Decimal> => "i:PieceQuantity",
    volumetric_factor: Option<String> => "i:VolumetricFactor",
    information: Option<String> => "i:Information",
    nature_identification_transport_cargo: Option<TransportCargoType> => "i:NatureIdentificationTransportCargo",
    origin_country: Option<OriginCountryType> => "i:OriginCountry",
    associated_unit_load_transport_equipment: Option<UnitLoadTransportEquipmentType> => "i:AssociatedUnitLoadTransportEquipment",
    transport_logistics_package: Vec<LogisticsPackageType> => "i:TransportLogisticsPackage",
    applicable_freight_rate_service_charge: Vec<FreightRateServiceChargeType> => "i:ApplicableFreightRateServiceCharge",
    associated_reference_document: Vec<ReferenceDocumentType> => "i:AssociatedReferenceDocument",
    specified_rate_combination_point_location: Option<RateCombinationPointLocationType> => "i:SpecifiedRateCombinationPointLocation",
} []);

record!(TransportCargoType "TransportCargoType" [] {
    identification: Option<String> => "i:Identification",
} []);

record!(OriginCountryType "OriginCountryType" [] {
    id: Option<String> => "i:ID",
} []);

record!(UnitLoadTransportEquipmentType "UnitLoadTransportEquipmentType" [] {
    id: Option<String> => "i:ID",
    tare_weight_measure: Option<crate::Decimal> => "i:TareWeightMeasure",
    loaded_package_quantity: Option<crate::Decimal> => "i:LoadedPackageQuantity",
    characteristic_code: Option<String> => "i:CharacteristicCode",
    operating_party: Option<OperatingPartyType> => "i:OperatingParty",
} []);

record!(OperatingPartyType "OperatingPartyType" [] {
    primary_id: Option<String> => "i:PrimaryID",
} []);

record!(LogisticsPackageType "LogisticsPackageType" [] {
    item_quantity: Option<crate::Decimal> => "i:ItemQuantity",
    gross_weight_measure: Option<crate::Decimal> => "i:GrossWeightMeasure",
    linear_spatial_dimension: Option<SpatialDimensionType> => "i:LinearSpatialDimension",
} []);

record!(SpatialDimensionType "SpatialDimensionType" [] {
    width_measure: Option<crate::Decimal> => "i:WidthMeasure",
    length_measure: Option<crate::Decimal> => "i:LengthMeasure",
    height_measure: Option<crate::Decimal> => "i:HeightMeasure",
} []);

record!(FreightRateServiceChargeType "FreightRateServiceChargeType" [] {
    category_code: Option<String> => "i:CategoryCode",
    commodity_item_id: Option<String> => "i:CommodityItemID",
    chargeable_weight_measure: Option<crate::Decimal> => "i:ChargeableWeightMeasure",
    applied_rate: Option<crate::Decimal> => "i:AppliedRate",
    applied_amount: Option<crate::Decimal> => "i:AppliedAmount",
} []);

record!(RateCombinationPointLocationType "RateCombinationPointLocationType" [] {
    id: Option<String> => "i:ID",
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
