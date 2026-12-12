//! Typed wutigopdeclaraciones requests and responses. Submit a request with [crate::Client::execute].
// Generated from a pinned schema. See docs/sources.md for provenance.

const SERVICE: crate::client::Service = crate::client::Service {
    id: "wutigopdeclaraciones",
    namespace: "ar.gov.afip.dia.serviciosweb.WutiGOPDeclaraciones",
    sandbox: "https://testdia.afip.gov.ar/Dia/Ws/wutiGopDeclaraciones/wutiGopDeclaraciones.asmx",
    production: "https://servicios3.arca.gob.ar/Dia/Ws/wutiGopDeclaraciones/wutiGopDeclaraciones.asmx",
    ticket: "",
    extra_namespaces: "",
    soap12: false,
};

record!(PndListaGopDetallada "PndListaGOPDetallada" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_pnd_lista_gop_detallada: Option<ReqPndListaGopDetallada> => "m:argPndListaGOPDetallada",
} []);

record!(Autenticacion "Autenticacion" ["m:Token" => "token", "m:Sign" => "sign", "m:Cuit" => "cuit"] {
    tipo_agente: Option<String> => "m:TipoAgente",
    rol: Option<String> => "m:Rol",
} []);

record!(ReqPndListaGopDetallada "ReqPndListaGOPDetallada" [] {
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
} []);

record!(PndListaGopDetalladaResponse "PndListaGOPDetalladaResponse" [] {
    pnd_lista_gop_detallada_result: Option<RtaPndListaGopDetallada> => "m:PndListaGOPDetalladaResult",
} []);

record!(RtaPndListaGopDetallada "RtaPndListaGOPDetallada" [] {
    recibo: Option<Recibo> => "m:Recibo",
    pendientes: Option<ArrayOfPendiente> => "m:Pendientes",
} []);

record!(Recibo "Recibo" [] {
    cod_err: i32 => "m:CodErr",
    des_error: Option<String> => "m:DesError",
    desc_adic_err: Option<String> => "m:DescAdicErr",
} []);

record!(ArrayOfPendiente "ArrayOfPendiente" [] {
    pendiente: Vec<crate::Nillable<Pendiente>> => "m:Pendiente",
} []);

record!(Pendiente "Pendiente" [] {
    id_decla: Option<String> => "m:IdDecla",
} []);

record!(ListaGopCaratDeta "ListaGOPCaratDeta" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_lista_gop_carat_deta: Option<ReqListaGopCaratDeta> => "m:argListaGOPCaratDeta",
} []);

record!(ReqListaGopCaratDeta "ReqListaGOPCaratDeta" [] {
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    id_decla: Option<String> => "m:IdDecla",
} []);

record!(ListaGopCaratDetaResponse "ListaGOPCaratDetaResponse" [] {
    lista_gop_carat_deta_result: Option<RtaListaGopCaratDeta> => "m:ListaGOPCaratDetaResult",
} []);

record!(RtaListaGopCaratDeta "RtaListaGOPCaratDeta" [] {
    recibo: Option<Recibo> => "m:Recibo",
    declaracion: Option<Declaracion> => "m:Declaracion",
} []);

record!(Declaracion "Declaracion" [] {
    id_decla: Option<String> => "m:IdDecla",
    cod_adu_reg: Option<String> => "m:CodAduReg",
    cod_tip_decla: Option<String> => "m:CodTipDecla",
    cod_impo_expo: Option<String> => "m:CodImpoExpo",
    nom_impo_expo: Option<String> => "m:NomImpoExpo",
    cuit_impo_expo: Option<String> => "m:CuitImpoExpo",
    cuit_desp: Option<String> => "m:CuitDesp",
    cuit_transp: Option<String> => "m:CuitTransp",
    nom_prov_dest: Option<String> => "m:NomProvDest",
    cod_via_med_transp: Option<String> => "m:CodViaMedTransp",
    id_dec_sumaria: Option<String> => "m:IdDecSumaria",
    id_depo_almac: Option<String> => "m:IdDepoAlmac",
    cod_adu_orig_dest: Option<String> => "m:CodAduOrigDest",
    cod_pais_orig_dest: Option<String> => "m:CodPaisOrigDest",
    cod_divisa_seg: Option<String> => "m:CodDivisaSeg",
    cod_divisa_fle: Option<String> => "m:CodDivisaFle",
    cod_divisa_fob: Option<String> => "m:CodDivisaFob",
    facilidad_pago: Option<String> => "m:FacilidadPago",
    fech_cierre_vta: String => "m:FechCierreVta",
    fech_ofic: String => "m:FechOfic",
    fech_cump: String => "m:FechCump",
    mot_anulac: Option<String> => "m:MotAnulac",
    cod_cond_vta: Option<String> => "m:CodCondVta",
    monto_fob_tot_dol: crate::Decimal => "m:MontoFobTotDol",
    monto_fob: crate::Decimal => "m:MontoFob",
    monto_seg: crate::Decimal => "m:MontoSeg",
    monto_flete: crate::Decimal => "m:MontoFlete",
    cod_cond_ins_iva: Option<String> => "m:CodCondInsIva",
    mot_dest_susp: Option<String> => "m:MotDestSusp",
    cant_dias_aut_dest_susp: i32 => "m:CantDiasAutDestSusp",
    cant_dias_prorr_dest_susp: i32 => "m:CantDiasProrrDestSusp",
    fech_venc_dest_susp: String => "m:FechVencDestSusp",
    cant_bultos: i32 => "m:CantBultos",
    peso_bruto_bultos: crate::Decimal => "m:PesoBrutoBultos",
    cod_deposito: Option<String> => "m:CodDeposito",
    mat_med_transp: Option<String> => "m:MatMedTransp",
    cod_pais_med_transp: Option<String> => "m:CodPaisMedTransp",
    cod_puerto_comp_aerea: Option<String> => "m:CodPuertoCompAerea",
    nro_guia: Option<String> => "m:NroGuia",
    fech_lleg_med_transp: String => "m:FechLlegMedTransp",
    cod_est_decla: Option<String> => "m:CodEstDecla",
    monto_base_imponible: crate::Decimal => "m:MontoBaseImponible",
    ind_falta_sob: Option<String> => "m:IndFaltaSob",
    ind_afec_tran: Option<String> => "m:IndAfecTran",
    cod_tip_proc: Option<String> => "m:CodTipProc",
    cotiz_divisa: crate::Decimal => "m:CotizDivisa",
    id_pre_despacho: Option<String> => "m:IdPreDespacho",
    embarques: Option<ArrayOfEmbarque> => "m:Embarques",
    marcas_y_numeros: Option<ArrayOfBulto> => "m:MarcasYNumeros",
    documentos: Option<ArrayOfDocumento> => "m:Documentos",
    datos_complementarios: Option<ArrayOfDatoComplementario> => "m:DatosComplementarios",
    terceros: Option<ArrayOfTercero> => "m:Terceros",
    beneficios: Option<ArrayOfBeneficio> => "m:Beneficios",
    reintegros: Option<ArrayOfReintegro> => "m:Reintegros",
} []);

record!(ArrayOfEmbarque "ArrayOfEmbarque" [] {
    embarque: Vec<crate::Nillable<Embarque>> => "m:Embarque",
} []);

record!(Embarque "Embarque" [] {
    id_doc_transp: Option<String> => "m:IdDocTransp",
    id_vehiculo: Option<String> => "m:IdVehiculo",
    fech_emb: Option<String> => "m:FechEmb",
} []);

record!(ArrayOfBulto "ArrayOfBulto" [] {
    bulto: Vec<crate::Nillable<Bulto>> => "m:Bulto",
} []);

record!(Bulto "Bulto" [] {
    nro_linea: i32 => "m:NroLinea",
    cod_embalaje: Option<String> => "m:CodEmbalaje",
    cod_tip_embalaje: Option<String> => "m:CodTipEmbalaje",
    nro_bultos: Option<String> => "m:NroBultos",
    cant_decla: i32 => "m:CantDecla",
    cant_cump: i32 => "m:CantCump",
    cant_dispo: i32 => "m:CantDispo",
    peso_precum: crate::Decimal => "m:PesoPrecum",
    peso_cump: crate::Decimal => "m:PesoCump",
    cod_uni_medida: Option<String> => "m:CodUniMedida",
} []);

record!(ArrayOfDocumento "ArrayOfDocumento" [] {
    documento: Vec<crate::Nillable<Documento>> => "m:Documento",
} []);

record!(Documento "Documento" [] {
    cod_doc: Option<String> => "m:CodDoc",
    pres_doc_presenta: Option<String> => "m:PresDocPresenta",
    ref_doc: Option<String> => "m:RefDoc",
} []);

record!(ArrayOfDatoComplementario "ArrayOfDatoComplementario" [] {
    dato_complementario: Vec<crate::Nillable<DatoComplementario>> => "m:DatoComplementario",
} []);

record!(DatoComplementario "DatoComplementario" [] {
    cod_dato: Option<String> => "m:CodDato",
    suf_val_dato_comp: Option<String> => "m:SufValDatoComp",
    valor: Option<String> => "m:Valor",
} []);

record!(ArrayOfTercero "ArrayOfTercero" [] {
    tercero: Vec<crate::Nillable<Tercero>> => "m:Tercero",
} []);

record!(Tercero "Tercero" [] {
    cod_tip_doc: Option<String> => "m:CodTipDoc",
    nro_doc: Option<String> => "m:NroDoc",
    nombre: Option<String> => "m:Nombre",
    domicilio: Option<String> => "m:Domicilio",
} []);

record!(ArrayOfBeneficio "ArrayOfBeneficio" [] {
    beneficio: Vec<crate::Nillable<Beneficio>> => "m:Beneficio",
} []);

record!(Beneficio "Beneficio" [] {
    cod_concep: Option<String> => "m:CodConcep",
    monto_benef: crate::Decimal => "m:MontoBenef",
    aut_pago: Option<String> => "m:AutPago",
} []);

record!(ArrayOfReintegro "ArrayOfReintegro" [] {
    reintegro: Vec<crate::Nillable<Reintegro>> => "m:Reintegro",
} []);

record!(Reintegro "Reintegro" [] {
    id_devo: Option<String> => "m:IdDevo",
    nro_comp_devo: i32 => "m:NroCompDevo",
    cod_tip_comp_devo: Option<String> => "m:CodTipCompDevo",
    cod_clas_devo: Option<String> => "m:CodClasDevo",
    cod_mot_devo: Option<String> => "m:CodMotDevo",
    fech_crea: String => "m:FechCrea",
    fech_estado: String => "m:FechEstado",
    cod_divisa: Option<String> => "m:CodDivisa",
    imp_devo: crate::Decimal => "m:ImpDevo",
} []);

record!(ListaGopItemsDeta "ListaGOPItemsDeta" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_lista_gop_items_deta: Option<ReqListaGopItemsDeta> => "m:argListaGOPItemsDeta",
} []);

record!(ReqListaGopItemsDeta "ReqListaGOPItemsDeta" [] {
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    nro_lote: crate::FixedDecimal => "m:NroLote",
    id_decla: Option<String> => "m:IdDecla",
} []);

record!(ListaGopItemsDetaResponse "ListaGOPItemsDetaResponse" [] {
    lista_gop_items_deta_result: Option<RtaListaGopItemsDeta> => "m:ListaGOPItemsDetaResult",
} []);

record!(RtaListaGopItemsDeta "RtaListaGOPItemsDeta" [] {
    recibo: Option<Recibo> => "m:Recibo",
    items: Option<Items> => "m:Items",
} []);

record!(Items "Items" [] {
    id_decla: Option<String> => "m:IdDecla",
    nro_lote: i32 => "m:NroLote",
    ind_ult_lote: Option<String> => "m:IndUltLote",
    items: Option<ArrayOfItem> => "m:Items",
} []);

record!(ArrayOfItem "ArrayOfItem" [] {
    item: Vec<crate::Nillable<Item>> => "m:Item",
} []);

record!(Item "Item" [] {
    nro_item: i32 => "m:NroItem",
    pos_arancelaria: Option<String> => "m:PosArancelaria",
    cod_uni_decla: Option<String> => "m:CodUniDecla",
    cant_uni_decla: crate::Decimal => "m:CantUniDecla",
    monto_fob_divisa: crate::Decimal => "m:MontoFobDivisa",
    monto_fob_dol: crate::Decimal => "m:MontoFobDol",
    precio_unitario: crate::Decimal => "m:PrecioUnitario",
    peso_neto_kilos: crate::Decimal => "m:PesoNetoKilos",
    cod_pais_orig_dest: Option<String> => "m:CodPaisOrigDest",
    cod_pais_proc: Option<String> => "m:CodPaisProc",
    cod_est_mercad: Option<String> => "m:CodEstMercad",
    pos_aranc_gatt_naladisa: Option<String> => "m:PosArancGattNaladisa",
    acuerdo: Option<String> => "m:Acuerdo",
    monto_flete_divisa: crate::Decimal => "m:MontoFleteDivisa",
    monto_seguro_divisa: crate::Decimal => "m:MontoSeguroDivisa",
    monto_ajuste_incluir_dol: crate::Decimal => "m:MontoAjusteIncluirDol",
    monto_ajuste_deducir_dol: crate::Decimal => "m:MontoAjusteDeducirDol",
    cod_uni_estad: Option<String> => "m:CodUniEstad",
    monto_base_imp_dol: crate::Decimal => "m:MontoBaseImpDol",
    cant_uni_derecho_especif: crate::Decimal => "m:CantUniDerechoEspecif",
    cant_estadistica: crate::Decimal => "m:CantEstadistica",
    cod_uni_derecho_especif: Option<String> => "m:CodUniDerechoEspecif",
    insumos_imp_temp: crate::Decimal => "m:InsumosImpTemp",
    insumos_imp_a_consumo: crate::Decimal => "m:InsumosImpAConsumo",
    coef_expo: crate::Decimal => "m:CoefExpo",
    ind_calidad_dist_stand: Option<String> => "m:IndCalidadDistStand",
    ind_pago_regalias: Option<String> => "m:IndPagoRegalias",
    cod_tip_item: Option<String> => "m:CodTipItem",
    cod_producto: Option<String> => "m:CodProducto",
    nro_item_cancel: i32 => "m:NroItemCancel",
    decla_cancel: Option<String> => "m:DeclaCancel",
    pos_aranc_cancel: Option<String> => "m:PosArancCancel",
    fech_mom_imp: String => "m:FechMomImp",
    cant_cancel: crate::Decimal => "m:CantCancel",
    base_imponible_divisa: crate::Decimal => "m:BaseImponibleDivisa",
    precio_oficial_dol: crate::Decimal => "m:PrecioOficialDol",
    cod_uni_precio_oficial: Option<String> => "m:CodUniPrecioOficial",
    monto_dispo_a_cancelar: crate::Decimal => "m:MontoDispoACancelar",
    documentos_item: Option<ArrayOfDocumentoItem> => "m:DocumentosItem",
    datos_complementarios_item: Option<ArrayOfDatoComplementarioItem> => "m:DatosComplementariosItem",
    beneficios_item: Option<ArrayOfBeneficioItem> => "m:BeneficiosItem",
    liquidaciones_item: Option<ArrayOfLiquidacionItem> => "m:LiquidacionesItem",
    ventajas_item: Option<ArrayOfVentajaItem> => "m:VentajasItem",
    sub_items: Option<ArrayOfSubitem> => "m:SubItems",
} []);

record!(ArrayOfDocumentoItem "ArrayOfDocumentoItem" [] {
    documento_item: Vec<crate::Nillable<DocumentoItem>> => "m:DocumentoItem",
} []);

record!(DocumentoItem "DocumentoItem" [] {
    cod_doc: Option<String> => "m:CodDoc",
    pres_doc_presenta: Option<String> => "m:PresDocPresenta",
    ref_doc: Option<String> => "m:RefDoc",
} []);

record!(ArrayOfDatoComplementarioItem "ArrayOfDatoComplementarioItem" [] {
    dato_complementario_item: Vec<crate::Nillable<DatoComplementarioItem>> => "m:DatoComplementarioItem",
} []);

record!(DatoComplementarioItem "DatoComplementarioItem" [] {
    cod_dato: Option<String> => "m:CodDato",
    suf_val_dato_comp: Option<String> => "m:SufValDatoComp",
    valor: Option<String> => "m:Valor",
} []);

record!(ArrayOfBeneficioItem "ArrayOfBeneficioItem" [] {
    beneficio_item: Vec<crate::Nillable<BeneficioItem>> => "m:BeneficioItem",
} []);

record!(BeneficioItem "BeneficioItem" [] {
    cod_concep: Option<String> => "m:CodConcep",
    monto_benef: crate::Decimal => "m:MontoBenef",
    aut_pago: Option<String> => "m:AutPago",
} []);

record!(ArrayOfLiquidacionItem "ArrayOfLiquidacionItem" [] {
    liquidacion_item: Vec<crate::Nillable<LiquidacionItem>> => "m:LiquidacionItem",
} []);

record!(LiquidacionItem "LiquidacionItem" [] {
    cod_concep: Option<String> => "m:CodConcep",
    cod_tip_oblig: Option<String> => "m:CodTipOblig",
    cod_mot_gar: Option<String> => "m:CodMotGar",
    base_imp_conc: crate::Decimal => "m:BaseImpConc",
    coef_concep: crate::FixedDecimal => "m:CoefConcep",
    monto_concep: crate::Decimal => "m:MontoConcep",
} []);

record!(ArrayOfVentajaItem "ArrayOfVentajaItem" [] {
    ventaja_item: Vec<crate::Nillable<VentajaItem>> => "m:VentajaItem",
} []);

record!(VentajaItem "VentajaItem" [] {
    cod_ven: Option<String> => "m:CodVen",
} []);

record!(ArrayOfSubitem "ArrayOfSubitem" [] {
    subitem: Vec<crate::Nillable<Subitem>> => "m:Subitem",
} []);

record!(Subitem "Subitem" [] {
    nro_subitem: i32 => "m:NroSubitem",
    monto_fob: crate::Decimal => "m:MontoFob",
    cant_decla: crate::Decimal => "m:CantDecla",
    prec_uni_dol: crate::Decimal => "m:PrecUniDol",
    sufijos_val: Option<String> => "m:SufijosVal",
    cant_uni_dere_especif: Option<String> => "m:CantUniDereEspecif",
    cod_producto: Option<String> => "m:CodProducto",
    subitem_ref: i32 => "m:SubitemRef",
    monto_fob_dol: crate::Decimal => "m:MontoFobDol",
    cant_estadistica: crate::Decimal => "m:CantEstadistica",
    marca_mod_ver: Option<String> => "m:MarcaModVer",
} []);

record!(ListaGopLiquiDeta "ListaGOPLiquiDeta" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_lista_gop_liqui_deta: Option<ReqListaGopLiquiDeta> => "m:argListaGOPLiquiDeta",
} []);

record!(ReqListaGopLiquiDeta "ReqListaGOPLiquiDeta" [] {
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    id_decla: Option<String> => "m:IdDecla",
} []);

record!(ListaGopLiquiDetaResponse "ListaGOPLiquiDetaResponse" [] {
    lista_gop_liqui_deta_result: Option<RtaListaGopLiquiDeta> => "m:ListaGOPLiquiDetaResult",
} []);

record!(RtaListaGopLiquiDeta "RtaListaGOPLiquiDeta" [] {
    recibo: Option<Recibo> => "m:Recibo",
    liquidaciones: Option<Liquidaciones> => "m:Liquidaciones",
} []);

record!(Liquidaciones "Liquidaciones" [] {
    id_decla: Option<String> => "m:IdDecla",
    liquidaciones: Option<ArrayOfLiquidacion> => "m:Liquidaciones",
} []);

record!(ArrayOfLiquidacion "ArrayOfLiquidacion" [] {
    liquidacion: Vec<crate::Nillable<Liquidacion>> => "m:Liquidacion",
} []);

record!(Liquidacion "Liquidacion" [] {
    nro_liq: Option<String> => "m:NroLiq",
    monto_pagar: crate::FixedDecimal => "m:MontoPagar",
    monto_garan: crate::FixedDecimal => "m:MontoGaran",
    cod_divisa: Option<String> => "m:CodDivisa",
    cod_estado: Option<String> => "m:CodEstado",
    liq_car_lineas: Option<ArrayOfLiqCarLinea> => "m:LiqCarLineas",
} []);

record!(ArrayOfLiqCarLinea "ArrayOfLiqCarLinea" [] {
    liq_car_linea: Vec<crate::Nillable<LiqCarLinea>> => "m:LiqCarLinea",
} []);

record!(LiqCarLinea "LiqCarLinea" [] {
    cod_concep: Option<String> => "m:CodConcep",
    cod_tip_oblig: Option<String> => "m:CodTipOblig",
    cod_mot_gar: Option<String> => "m:CodMotGar",
    monto_concep: crate::FixedDecimal => "m:MontoConcep",
    pag_lineas: Option<ArrayOfPagLinea> => "m:PagLineas",
    garantia_lineas: Option<ArrayOfGarantiaLinea> => "m:GarantiaLineas",
} []);

record!(ArrayOfPagLinea "ArrayOfPagLinea" [] {
    pag_linea: Vec<crate::Nillable<PagLinea>> => "m:PagLinea",
} []);

record!(PagLinea "PagLinea" [] {
    cod_tip_subcuenta: Option<String> => "m:CodTipSubcuenta",
    cod_med_depo: Option<String> => "m:CodMedDepo",
    nro_med_depo: Option<String> => "m:NroMedDepo",
    imp_depo: crate::FixedDecimal => "m:ImpDepo",
} []);

record!(ArrayOfGarantiaLinea "ArrayOfGarantiaLinea" [] {
    garantia_linea: Vec<crate::Nillable<GarantiaLinea>> => "m:GarantiaLinea",
} []);

record!(GarantiaLinea "GarantiaLinea" [] {
    id_gar: Option<String> => "m:IdGar",
    cod_mot_gar: Option<String> => "m:CodMotGar",
    imp_afect: crate::Decimal => "m:ImpAfect",
} []);

record!(ListaGopCancelaA "ListaGOPCancelaA" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_lista_gop_cancela_a: Option<ReqListaGopCancelaA> => "m:argListaGOPCancelaA",
} []);

record!(ReqListaGopCancelaA "ReqListaGOPCancelaA" [] {
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    id_decla: Option<String> => "m:IdDecla",
    nro_item: i32 => "m:NroItem",
} []);

record!(ListaGopCancelaAResponse "ListaGOPCancelaAResponse" [] {
    lista_gop_cancela_a_result: Option<RtaCancelacionesA> => "m:ListaGOPCancelaAResult",
} []);

record!(RtaCancelacionesA "RtaCancelacionesA" [] {
    recibo: Option<Recibo> => "m:Recibo",
    cancelaciones_a: Option<CancelacionesA> => "m:CancelacionesA",
} []);

record!(CancelacionesA "CancelacionesA" [] {
    id_decla: Option<String> => "m:IdDecla",
    nro_item: i32 => "m:NroItem",
    cancela_a: Option<ArrayOfCancelaA> => "m:CancelaA",
} []);

record!(ArrayOfCancelaA "ArrayOfCancelaA" [] {
    cancela_a: Vec<crate::Nillable<CancelaA>> => "m:CancelaA",
} []);

record!(CancelaA "CancelaA" [] {
    id_decla: Option<String> => "m:IdDecla",
    nro_item_cancel: i32 => "m:NroItemCancel",
    pos_aran_cancel: Option<String> => "m:PosAranCancel",
    cant_cancel: crate::Decimal => "m:CantCancel",
    cod_est_cancel: Option<String> => "m:CodEstCancel",
    fech_est_cancel: String => "m:FechEstCancel",
    expediente: Option<String> => "m:Expediente",
    nro_orden: i32 => "m:NroOrden",
    nro_resol: Option<String> => "m:NroResol",
    nro_subitem_cancel: i32 => "m:NroSubitemCancel",
} []);

record!(ListaGopItemsCancelados "ListaGOPItemsCancelados" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_lista_gop_items_cancelados: Option<ReqListaGopItemsCancelados> => "m:argListaGOPItemsCancelados",
} []);

record!(ReqListaGopItemsCancelados "ReqListaGOPItemsCancelados" [] {
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    id_decla: Option<String> => "m:IdDecla",
    nro_item: i32 => "m:NroItem",
} []);

record!(ListaGopItemsCanceladosResponse "ListaGOPItemsCanceladosResponse" [] {
    lista_gop_items_cancelados_result: Option<RtaListaGopItemsCancelados> => "m:ListaGOPItemsCanceladosResult",
} []);

record!(RtaListaGopItemsCancelados "RtaListaGOPItemsCancelados" [] {
    recibo: Option<Recibo> => "m:Recibo",
    cancelaciones_por: Option<CancelacionesPor> => "m:CancelacionesPor",
} []);

record!(CancelacionesPor "CancelacionesPor" [] {
    id_decla: Option<String> => "m:IdDecla",
    nro_item: i32 => "m:NroItem",
    cancelada_por: Option<ArrayOfCanceladaPor> => "m:CanceladaPor",
} []);

record!(ArrayOfCanceladaPor "ArrayOfCanceladaPor" [] {
    cancelada_por: Vec<crate::Nillable<CanceladaPor>> => "m:CanceladaPor",
} []);

record!(CanceladaPor "CanceladaPor" [] {
    nro_subitem_cancel: i32 => "m:NroSubitemCancel",
    declaracion: Option<DeclaCancel> => "m:Declaracion",
} []);

record!(DeclaCancel "DeclaCancel" [] {
    id_decla: Option<String> => "m:IdDecla",
    nro_item_cancel: i32 => "m:NroItemCancel",
    pos_aran_cancel: Option<String> => "m:PosAranCancel",
    cant_cancel: crate::Decimal => "m:CantCancel",
    cod_est_cancel: Option<String> => "m:CodEstCancel",
    fech_est_cancel: String => "m:FechEstCancel",
    expediente: Option<String> => "m:Expediente",
    nro_orden: i32 => "m:NroOrden",
    nro_resol: Option<String> => "m:NroResol",
} []);

record!(PndListaGopEstados "PndListaGOPEstados" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_pnd_lista_gop_estados: Option<ReqPndListaGopEstados> => "m:argPndListaGOPEstados",
} []);

record!(ReqPndListaGopEstados "ReqPndListaGOPEstados" [] {
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
} []);

record!(PndListaGopEstadosResponse "PndListaGOPEstadosResponse" [] {
    pnd_lista_gop_estados_result: Option<RtaPndListaGopEstados> => "m:PndListaGOPEstadosResult",
} []);

record!(RtaPndListaGopEstados "RtaPndListaGOPEstados" [] {
    recibo: Option<Recibo> => "m:Recibo",
    pendientes: Option<ArrayOfPendiente> => "m:Pendientes",
} []);

record!(ListaGopEstados "ListaGOPEstados" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_lista_gop_estados: Option<ReqListaGopEstados> => "m:argListaGOPEstados",
} []);

record!(ReqListaGopEstados "ReqListaGOPEstados" [] {
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    id_decla: Option<String> => "m:IdDecla",
} []);

record!(ListaGopEstadosResponse "ListaGOPEstadosResponse" [] {
    lista_gop_estados_result: Option<RtaListaGopEstados> => "m:ListaGOPEstadosResult",
} []);

record!(RtaListaGopEstados "RtaListaGOPEstados" [] {
    recibo: Option<Recibo> => "m:Recibo",
    estados_declaracion: Option<EstadosDeclaracion> => "m:EstadosDeclaracion",
} []);

record!(EstadosDeclaracion "EstadosDeclaracion" [] {
    id_decla: Option<String> => "m:IdDecla",
    cuit_impo_expo: Option<String> => "m:CuitImpoExpo",
    cod_est_decla: Option<String> => "m:CodEstDecla",
    cod_canal: Option<String> => "m:CodCanal",
    fech_ofic: String => "m:FechOfic",
    fech_presen: String => "m:FechPresen",
    fech_obt_autoriza: String => "m:FechObtAutoriza",
    fech_cancel: String => "m:FechCancel",
    fech_cump: String => "m:FechCump",
    fech_sal: String => "m:FechSal",
    fech_emb: String => "m:FechEmb",
    ind_estado_rein: Option<String> => "m:IndEstadoRein",
    fech_precum: String => "m:FechPrecum",
    fech_aut_rein: String => "m:FechAutRein",
    fech_crea_dev: String => "m:FechCreaDev",
    fech_pag_dev: String => "m:FechPagDev",
} []);

record!(ListaGopBloqueos "ListaGOPBloqueos" [] {
    arg_autentica: Autenticacion => "m:argAutentica",
    arg_lista_bloqueos: Option<ReqListaBloqueos> => "m:argListaBloqueos",
} []);

record!(ReqListaBloqueos "ReqListaBloqueos" [] {
    aduana: Option<String> => "m:Aduana",
    lugar_operativo: Option<String> => "m:LugarOperativo",
    id_decla: Option<String> => "m:IdDecla",
} []);

record!(ListaGopBloqueosResponse "ListaGOPBloqueosResponse" [] {
    lista_gop_bloqueos_result: Option<RtaListaBloqueos> => "m:ListaGOPBloqueosResult",
} []);

record!(RtaListaBloqueos "RtaListaBloqueos" [] {
    recibo: Option<Recibo> => "m:Recibo",
    bloqueos: Option<Bloqueos> => "m:Bloqueos",
} []);

record!(Bloqueos "Bloqueos" [] {
    destinacion: Option<String> => "m:Destinacion",
    lista_bloqueos: Option<ArrayOfBloqueo> => "m:ListaBloqueos",
} []);

record!(ArrayOfBloqueo "ArrayOfBloqueo" [] {
    bloqueo: Vec<crate::Nillable<Bloqueo>> => "m:Bloqueo",
} []);

record!(Bloqueo "Bloqueo" [] {
    cuit_importador: Option<String> => "m:CuitImportador",
    cuit_despachante: Option<String> => "m:CuitDespachante",
    codigo_bloqueo: Option<String> => "m:CodigoBloqueo",
    fecha_bloqueo: Option<String> => "m:FechaBloqueo",
    fecha_desbloqueo: Option<String> => "m:FechaDesbloqueo",
    observaciones: Option<String> => "m:Observaciones",
    fecha_denegacion: Option<String> => "m:FechaDenegacion",
    causa_denegacion: Option<String> => "m:CausaDenegacion",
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

operation!(PndListaGopDetallada => PndListaGopDetalladaResponse, "PndListaGOPDetallada", "m:PndListaGOPDetallada", "PndListaGOPDetalladaResponse", "ar.gov.afip.dia.serviciosweb.WutiGOPDeclaraciones/PndListaGOPDetallada", true, false);
operation!(ListaGopCaratDeta => ListaGopCaratDetaResponse, "ListaGOPCaratDeta", "m:ListaGOPCaratDeta", "ListaGOPCaratDetaResponse", "ar.gov.afip.dia.serviciosweb.WutiGOPDeclaraciones/ListaGOPCaratDeta", true, false);
operation!(ListaGopItemsDeta => ListaGopItemsDetaResponse, "ListaGOPItemsDeta", "m:ListaGOPItemsDeta", "ListaGOPItemsDetaResponse", "ar.gov.afip.dia.serviciosweb.WutiGOPDeclaraciones/ListaGOPItemsDeta", true, false);
operation!(ListaGopLiquiDeta => ListaGopLiquiDetaResponse, "ListaGOPLiquiDeta", "m:ListaGOPLiquiDeta", "ListaGOPLiquiDetaResponse", "ar.gov.afip.dia.serviciosweb.WutiGOPDeclaraciones/ListaGOPLiquiDeta", true, false);
operation!(ListaGopCancelaA => ListaGopCancelaAResponse, "ListaGOPCancelaA", "m:ListaGOPCancelaA", "ListaGOPCancelaAResponse", "ar.gov.afip.dia.serviciosweb.WutiGOPDeclaraciones/ListaGOPCancelaA", true, false);
operation!(ListaGopItemsCancelados => ListaGopItemsCanceladosResponse, "ListaGOPItemsCancelados", "m:ListaGOPItemsCancelados", "ListaGOPItemsCanceladosResponse", "ar.gov.afip.dia.serviciosweb.WutiGOPDeclaraciones/ListaGOPItemsCancelados", true, false);
operation!(PndListaGopEstados => PndListaGopEstadosResponse, "PndListaGOPEstados", "m:PndListaGOPEstados", "PndListaGOPEstadosResponse", "ar.gov.afip.dia.serviciosweb.WutiGOPDeclaraciones/PndListaGOPEstados", true, false);
operation!(ListaGopEstados => ListaGopEstadosResponse, "ListaGOPEstados", "m:ListaGOPEstados", "ListaGOPEstadosResponse", "ar.gov.afip.dia.serviciosweb.WutiGOPDeclaraciones/ListaGOPEstados", true, false);
operation!(ListaGopBloqueos => ListaGopBloqueosResponse, "ListaGOPBloqueos", "m:ListaGOPBloqueos", "ListaGOPBloqueosResponse", "ar.gov.afip.dia.serviciosweb.WutiGOPDeclaraciones/ListaGOPBloqueos", true, false);
operation!(Dummy => DummyResponse, "Dummy", "m:Dummy", "DummyResponse", "ar.gov.afip.dia.serviciosweb.WutiGOPDeclaraciones/Dummy", false, false);
