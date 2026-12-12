//! Typed wgesinfantiataxfwb requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wgesinfantiataxfwb",
    namespace: "ar.gob.afip.dia.serviciosWeb.wGesInfAntIataXFWB",
    sandbox: "https://testdia.afip.gob.ar/Dia/Ws/wGesInfAntIataXFWB/wGesInfAntIataXFWB.asmx",
    production: "https://servicios1.afip.gob.ar/Dia/Ws/wGesInfAntIataXFWB/wGesInfAntIataXFWB.asmx",
    ticket: "wgesinfantiataxfwb",
    extra_namespaces: " xmlns:i=\"iata:datamodel:3\" xmlns:wb=\"iata:waybill:1\"",
    soap12: false,
};

record!(InfAntIataXfwb "InfAntIataXFWB" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    req_inf_ant_iata_xfwb: Option<ReqInfAntIataXfwb> => "wb:ReqInfAntIataXFWB",
} []);

record!(Autenticacion "Autenticacion" ["m:Token" => "token", "m:Sign" => "sign", "m:Cuit" => "cuit"] {
    tipo_agente: Option<String> => "m:TipoAgente",
    rol: Option<String> => "m:Rol",
} []);

record!(ReqInfAntIataXfwb "ReqInfAntIataXFWB" [] {
    nro_transaccion: i64 => "wb:NroTransaccion",
    waybill: Option<WaybillType> => "wb:Waybill",
} []);

record!(WaybillType "WaybillType" [] {
    message_header_document: Option<MessageHeaderDocumentType> => "wb:MessageHeaderDocument",
    business_header_document: Option<BusinessHeaderDocumentType> => "wb:BusinessHeaderDocument",
    master_consignment: Option<MasterConsignmentType> => "wb:MasterConsignment",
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
    sender_assigned_id: Option<String> => "i:SenderAssignedID",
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
    id: Option<String> => "i:ID",
    additional_id: Option<String> => "i:AdditionalID",
    freight_forwarder_assigned_id: Option<String> => "i:FreightForwarderAssignedID",
    associated_reference_id: Option<String> => "i:AssociatedReferenceID",
    nil_carriage_value_indicator: Option<bool> => "i:NilCarriageValueIndicator",
    declared_value_for_carriage_amount: Option<crate::Decimal> => "i:DeclaredValueForCarriageAmount",
    nil_customs_value_indicator: Option<bool> => "i:NilCustomsValueIndicator",
    declared_value_for_customs_amount: Option<crate::Decimal> => "i:DeclaredValueForCustomsAmount",
    nil_insurance_value_indicator: Option<bool> => "i:NilInsuranceValueIndicator",
    insurance_value_amount: Option<crate::Decimal> => "i:InsuranceValueAmount",
    total_charge_prepaid_indicator: bool => "i:TotalChargePrepaidIndicator",
    total_disbursement_prepaid_indicator: bool => "i:TotalDisbursementPrepaidIndicator",
    included_tare_gross_weight_measure: Option<crate::Decimal> => "i:IncludedTareGrossWeightMeasure",
    gross_volume_measure: Option<crate::Decimal> => "i:GrossVolumeMeasure",
    density_group_code: Option<String> => "i:DensityGroupCode",
    package_quantity: Option<crate::Decimal> => "i:PackageQuantity",
    total_piece_quantity: Option<crate::Decimal> => "i:TotalPieceQuantity",
    product_id: Option<String> => "i:ProductID",
    consignor_party: Option<ConsignorPartyType> => "i:ConsignorParty",
    consignee_party: Option<ConsigneePartyType> => "i:ConsigneeParty",
    freight_forwarder_party: Option<FreightForwarderPartyType> => "i:FreightForwarderParty",
    associated_party: Vec<AssociatedPartyType> => "i:AssociatedParty",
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
    applicable_logistics_allowance_charge: Vec<LogisticsAllowanceChargeType> => "i:ApplicableLogisticsAllowanceCharge",
    applicable_rating: Vec<RatingType> => "i:ApplicableRating",
    applicable_total_rating: Vec<TotalRatingType> => "i:ApplicableTotalRating",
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
    cargo_agent_id: Option<String> => "i:CargoAgentID",
    freight_forwarder_address: Option<FreightForwarderAddressType> => "i:FreightForwarderAddress",
    specified_cargo_agent_location: Option<CargoAgentLocationType> => "i:SpecifiedCargoAgentLocation",
    defined_trade_contact: Vec<TradeContactType> => "i:DefinedTradeContact",
} []);

record!(FreightForwarderAddressType "FreightForwarderAddressType" [] {
    postcode_code: Option<String> => "i:PostcodeCode",
    street_name: Option<String> => "i:StreetName",
    city_name: Option<String> => "i:CityName",
    country_id: Option<String> => "i:CountryID",
    country_name: Option<String> => "i:CountryName",
    country_sub_division_name: Option<String> => "i:CountrySubDivisionName",
    post_office_box: Option<String> => "i:PostOfficeBox",
    city_id: Option<String> => "i:CityID",
    country_sub_division_id: Option<String> => "i:CountrySubDivisionID",
} []);

record!(CargoAgentLocationType "CargoAgentLocationType" [] {
    id: Option<String> => "i:ID",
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

record!(OriginLocationType "OriginLocationType" [] {
    id: Option<String> => "i:ID",
    name: Option<String> => "i:Name",
} []);

record!(FinalDestinationLocationType "FinalDestinationLocationType" [] {
    id: Option<String> => "i:ID",
    name: Option<String> => "i:Name",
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
    conversion_rate: crate::Decimal => "i:ConversionRate",
} []);

record!(LogisticsServiceChargeType "LogisticsServiceChargeType" [] {
    transport_payment_method_code: Option<String> => "i:TransportPaymentMethodCode",
    service_type_code: Option<String> => "i:ServiceTypeCode",
} []);

record!(LogisticsAllowanceChargeType "LogisticsAllowanceChargeType" [] {
    id: Option<String> => "i:ID",
    additional_id: Option<String> => "i:AdditionalID",
    prepaid_indicator: bool => "i:PrepaidIndicator",
    location_type_code: Option<String> => "i:LocationTypeCode",
    reason: Option<String> => "i:Reason",
    party_type_code: Option<String> => "i:PartyTypeCode",
    actual_amount: Option<crate::Decimal> => "i:ActualAmount",
    time_basis_quantity: Option<crate::Decimal> => "i:TimeBasisQuantity",
    item_basis_quantity: Option<crate::Decimal> => "i:ItemBasisQuantity",
    service_date: Option<String> => "i:ServiceDate",
    special_service_description: Option<String> => "i:SpecialServiceDescription",
    special_service_time: Option<String> => "i:SpecialServiceTime",
} []);

record!(RatingType "RatingType" [] {
    type_code: Option<String> => "i:TypeCode",
    total_charge_amount: Option<crate::Decimal> => "i:TotalChargeAmount",
    consignment_item_quantity: Option<crate::Decimal> => "i:ConsignmentItemQuantity",
    included_master_consignment_item: Vec<MasterConsignmentItemType> => "i:IncludedMasterConsignmentItem",
} []);

record!(MasterConsignmentItemType "MasterConsignmentItemType" [] {
    sequence_numeric: crate::Decimal => "i:SequenceNumeric",
    type_code: Vec<String> => "i:TypeCode",
    gross_weight_measure: Option<crate::Decimal> => "i:GrossWeightMeasure",
    gross_volume_measure: Option<crate::Decimal> => "i:GrossVolumeMeasure",
    package_quantity: Option<crate::Decimal> => "i:PackageQuantity",
    piece_quantity: Option<crate::Decimal> => "i:PieceQuantity",
    volumetric_factor: Option<String> => "i:VolumetricFactor",
    information: Option<String> => "i:Information",
    nature_identification_transport_cargo: Option<TransportCargoType> => "i:NatureIdentificationTransportCargo",
    origin_country: Option<OriginCountryType> => "i:OriginCountry",
    associated_unit_load_transport_equipment: Vec<UnitLoadTransportEquipmentType> => "i:AssociatedUnitLoadTransportEquipment",
    transport_logistics_package: Vec<LogisticsPackageType> => "i:TransportLogisticsPackage",
    applicable_freight_rate_service_charge: Option<FreightRateServiceChargeType> => "i:ApplicableFreightRateServiceCharge",
    specified_rate_combination_point_location: Option<RateCombinationPointLocationType> => "i:SpecifiedRateCombinationPointLocation",
    applicable_unit_load_device_rate_class: Option<UnitLoadDeviceRateClassType> => "i:ApplicableUnitLoadDeviceRateClass",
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
    applied_rate: crate::Decimal => "i:AppliedRate",
    applied_amount: Option<crate::Decimal> => "i:AppliedAmount",
} []);

record!(RateCombinationPointLocationType "RateCombinationPointLocationType" [] {
    id: Option<String> => "i:ID",
} []);

record!(UnitLoadDeviceRateClassType "UnitLoadDeviceRateClassType" [] {
    type_code: Option<String> => "i:TypeCode",
    basis_code: Option<String> => "i:BasisCode",
    applied_percent: Option<crate::Decimal> => "i:AppliedPercent",
    reference_id: Option<String> => "i:ReferenceID",
    reference_type_code: Option<String> => "i:ReferenceTypeCode",
} []);

record!(TotalRatingType "TotalRatingType" [] {
    type_code: Option<String> => "i:TypeCode",
    applicable_destination_currency_service_charge: Option<DestinationCurrencyServiceChargeType> => "i:ApplicableDestinationCurrencyServiceCharge",
    applicable_prepaid_collect_monetary_summation: Vec<PrepaidCollectMonetarySummationType> => "i:ApplicablePrepaidCollectMonetarySummation",
} []);

record!(DestinationCurrencyServiceChargeType "DestinationCurrencyServiceChargeType" [] {
    collect_applied_amount: Option<crate::Decimal> => "i:CollectAppliedAmount",
    destination_applied_amount: Option<crate::Decimal> => "i:DestinationAppliedAmount",
    total_applied_amount: Option<crate::Decimal> => "i:TotalAppliedAmount",
} []);

record!(PrepaidCollectMonetarySummationType "PrepaidCollectMonetarySummationType" [] {
    prepaid_indicator: bool => "i:PrepaidIndicator",
    weight_charge_total_amount: Option<crate::Decimal> => "i:WeightChargeTotalAmount",
    valuation_charge_total_amount: Option<crate::Decimal> => "i:ValuationChargeTotalAmount",
    tax_total_amount: Option<crate::Decimal> => "i:TaxTotalAmount",
    agent_total_due_payable_amount: Option<crate::Decimal> => "i:AgentTotalDuePayableAmount",
    carrier_total_due_payable_amount: Option<crate::Decimal> => "i:CarrierTotalDuePayableAmount",
    grand_total_amount: Option<crate::Decimal> => "i:GrandTotalAmount",
} []);

record!(InfAntIataXfwbResponse "InfAntIataXFWBResponse" [] {
    inf_ant_iata_xfwb_result: Option<String> => "m:InfAntIataXFWBResult",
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

operation!(InfAntIataXfwb => InfAntIataXfwbResponse, "InfAntIataXFWB", "m:InfAntIataXFWB", "InfAntIataXFWBResponse", "ar.gob.afip.dia.serviciosWeb.wGesInfAntIataXFWB/InfAntIataXFWB", true, true);
operation!(Dummy => DummyResponse, "Dummy", "m:Dummy", "DummyResponse", "ar.gob.afip.dia.serviciosWeb.wGesInfAntIataXFWB/Dummy", false, false);
