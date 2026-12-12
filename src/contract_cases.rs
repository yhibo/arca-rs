// Each vector contains synthetic request and response roots, separated by a tab.
#[cfg(feature = "registry")]
mod ws_sr_constancia_inscripcion {
    use crate::services::ws_sr_constancia_inscripcion;
    const CASES: &str = include_str!("../tests/fixtures/ws_sr_constancia_inscripcion.tsv");
    #[test]
    fn get_persona() {
        super::verify::<ws_sr_constancia_inscripcion::GetPersona>(CASES.lines().next().unwrap());
    }
    #[test]
    fn get_persona_list() {
        super::verify::<ws_sr_constancia_inscripcion::GetPersonaList>(
            CASES.lines().nth(1).unwrap(),
        );
    }
    #[test]
    fn get_persona_v2() {
        super::verify::<ws_sr_constancia_inscripcion::GetPersonaV2>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn dummy() {
        super::verify::<ws_sr_constancia_inscripcion::Dummy>(CASES.lines().nth(3).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(ws_sr_constancia_inscripcion::Dummy {}).await;
    }
    #[test]
    fn get_persona_v3() {
        super::verify::<ws_sr_constancia_inscripcion::GetPersonaV3>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn get_persona_list_v3() {
        super::verify::<ws_sr_constancia_inscripcion::GetPersonaListV3>(
            CASES.lines().nth(5).unwrap(),
        );
    }
    #[test]
    fn get_persona_list_v2() {
        super::verify::<ws_sr_constancia_inscripcion::GetPersonaListV2>(
            CASES.lines().nth(6).unwrap(),
        );
    }
}
#[cfg(feature = "registry")]
mod ws_sr_padron_a10 {
    use crate::services::ws_sr_padron_a10;
    const CASES: &str = include_str!("../tests/fixtures/ws_sr_padron_a10.tsv");
    #[test]
    fn get_persona() {
        super::verify::<ws_sr_padron_a10::GetPersona>(CASES.lines().next().unwrap());
    }
    #[test]
    fn dummy() {
        super::verify::<ws_sr_padron_a10::Dummy>(CASES.lines().nth(1).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(ws_sr_padron_a10::Dummy {}).await;
    }
}
#[cfg(feature = "registry")]
mod ws_sr_padron_a100 {
    use crate::services::ws_sr_padron_a100;
    const CASES: &str = include_str!("../tests/fixtures/ws_sr_padron_a100.tsv");
    #[test]
    fn dummy() {
        super::verify::<ws_sr_padron_a100::Dummy>(CASES.lines().next().unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(ws_sr_padron_a100::Dummy {}).await;
    }
    #[test]
    fn get_parameter_collection_by_name() {
        super::verify::<ws_sr_padron_a100::GetParameterCollectionByName>(
            CASES.lines().nth(1).unwrap(),
        );
    }
}
#[cfg(feature = "registry")]
mod ws_sr_padron_a13 {
    use crate::services::ws_sr_padron_a13;
    const CASES: &str = include_str!("../tests/fixtures/ws_sr_padron_a13.tsv");
    #[test]
    fn dummy() {
        super::verify::<ws_sr_padron_a13::Dummy>(CASES.lines().next().unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(ws_sr_padron_a13::Dummy {}).await;
    }
    #[test]
    fn get_id_persona_list_by_documento() {
        super::verify::<ws_sr_padron_a13::GetIdPersonaListByDocumento>(
            CASES.lines().nth(1).unwrap(),
        );
    }
    #[test]
    fn get_persona() {
        super::verify::<ws_sr_padron_a13::GetPersona>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn get_persona_v2() {
        super::verify::<ws_sr_padron_a13::GetPersonaV2>(CASES.lines().nth(3).unwrap());
    }
}
#[cfg(feature = "registry")]
mod ws_sr_padron_a4 {
    use crate::services::ws_sr_padron_a4;
    const CASES: &str = include_str!("../tests/fixtures/ws_sr_padron_a4.tsv");
    #[test]
    fn dummy() {
        super::verify::<ws_sr_padron_a4::Dummy>(CASES.lines().next().unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(ws_sr_padron_a4::Dummy {}).await;
    }
    #[test]
    fn get_persona() {
        super::verify::<ws_sr_padron_a4::GetPersona>(CASES.lines().nth(1).unwrap());
    }
}
#[cfg(feature = "invoicing")]
mod wsbfev1 {
    use crate::services::wsbfev1;
    const CASES: &str = include_str!("../tests/fixtures/wsbfev1.tsv");
    #[test]
    fn bfe_authorize() {
        super::verify::<wsbfev1::BfeAuthorize>(CASES.lines().next().unwrap());
    }
    #[test]
    fn bfe_get_cmp() {
        super::verify::<wsbfev1::BfeGetCmp>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn bfe_get_param_tipo_doc() {
        super::verify::<wsbfev1::BfeGetParamTipoDoc>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn bfe_get_param_tipo_iva() {
        super::verify::<wsbfev1::BfeGetParamTipoIva>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn bfe_get_param_tipo_opc() {
        super::verify::<wsbfev1::BfeGetParamTipoOpc>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn bfe_get_param_zonas() {
        super::verify::<wsbfev1::BfeGetParamZonas>(CASES.lines().nth(5).unwrap());
    }
    #[test]
    fn bfe_get_param_tipo_cbte() {
        super::verify::<wsbfev1::BfeGetParamTipoCbte>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn bfe_get_param_u_med() {
        super::verify::<wsbfev1::BfeGetParamUMed>(CASES.lines().nth(7).unwrap());
    }
    #[test]
    fn bfe_get_param_ncm() {
        super::verify::<wsbfev1::BfeGetParamNcm>(CASES.lines().nth(8).unwrap());
    }
    #[test]
    fn bfe_get_param_mon() {
        super::verify::<wsbfev1::BfeGetParamMon>(CASES.lines().nth(9).unwrap());
    }
    #[test]
    fn bfe_get_last_cmp() {
        super::verify::<wsbfev1::BfeGetLastCmp>(CASES.lines().nth(10).unwrap());
    }
    #[test]
    fn bfe_dummy() {
        super::verify::<wsbfev1::BfeDummy>(CASES.lines().nth(11).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wsbfev1::BfeDummy {}).await;
    }
    #[test]
    fn bfe_get_last_id() {
        super::verify::<wsbfev1::BfeGetLastId>(CASES.lines().nth(12).unwrap());
    }
    #[test]
    fn bfe_get_cotizacion() {
        super::verify::<wsbfev1::BfeGetCotizacion>(CASES.lines().nth(13).unwrap());
    }
    #[test]
    fn bfe_get_param_condicion_iva_receptor() {
        super::verify::<wsbfev1::BfeGetParamCondicionIvaReceptor>(CASES.lines().nth(14).unwrap());
    }
}
#[cfg(feature = "invoicing")]
mod wscdc {
    use crate::services::wscdc;
    const CASES: &str = include_str!("../tests/fixtures/wscdc.tsv");
    #[test]
    fn comprobantes_modalidad_consultar() {
        super::verify::<wscdc::ComprobantesModalidadConsultar>(CASES.lines().next().unwrap());
    }
    #[test]
    fn comprobantes_tipo_consultar() {
        super::verify::<wscdc::ComprobantesTipoConsultar>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn documentos_tipo_consultar() {
        super::verify::<wscdc::DocumentosTipoConsultar>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn opcionales_tipo_consultar() {
        super::verify::<wscdc::OpcionalesTipoConsultar>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn comprobante_constatar() {
        super::verify::<wscdc::ComprobanteConstatar>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn comprobante_dummy() {
        super::verify::<wscdc::ComprobanteDummy>(CASES.lines().nth(5).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wscdc::ComprobanteDummy {}).await;
    }
}
#[cfg(feature = "invoicing")]
mod wsct {
    use crate::services::wsct;
    const CASES: &str = include_str!("../tests/fixtures/wsct.tsv");
    #[test]
    fn dummy() {
        super::verify::<wsct::Dummy>(CASES.lines().next().unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wsct::Dummy {}).await;
    }
    #[test]
    fn autorizar_comprobante() {
        super::verify::<wsct::AutorizarComprobante>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn consultar_ultimo_comprobante_autorizado() {
        super::verify::<wsct::ConsultarUltimoComprobanteAutorizado>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn consultar_comprobante_tipo_p_venta_nro() {
        super::verify::<wsct::ConsultarComprobanteTipoPVentaNro>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn consultar_puntos_venta() {
        super::verify::<wsct::ConsultarPuntosVenta>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn consultar_tipos_comprobantes() {
        super::verify::<wsct::ConsultarTiposComprobantes>(CASES.lines().nth(5).unwrap());
    }
    #[test]
    fn consultar_monedas() {
        super::verify::<wsct::ConsultarMonedas>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn consultar_cotizacion() {
        super::verify::<wsct::ConsultarCotizacion>(CASES.lines().nth(7).unwrap());
    }
    #[test]
    fn consultar_tipos_documento() {
        super::verify::<wsct::ConsultarTiposDocumento>(CASES.lines().nth(8).unwrap());
    }
    #[test]
    fn consultar_paises() {
        super::verify::<wsct::ConsultarPaises>(CASES.lines().nth(9).unwrap());
    }
    #[test]
    fn consultar_cui_ts_paises() {
        super::verify::<wsct::ConsultarCuiTsPaises>(CASES.lines().nth(10).unwrap());
    }
    #[test]
    fn consultar_tipos_iva() {
        super::verify::<wsct::ConsultarTiposIva>(CASES.lines().nth(11).unwrap());
    }
    #[test]
    fn consultar_tipos_datos_adicionales() {
        super::verify::<wsct::ConsultarTiposDatosAdicionales>(CASES.lines().nth(12).unwrap());
    }
    #[test]
    fn consultar_tipos_tributo() {
        super::verify::<wsct::ConsultarTiposTributo>(CASES.lines().nth(13).unwrap());
    }
    #[test]
    fn consultar_condiciones_iva() {
        super::verify::<wsct::ConsultarCondicionesIva>(CASES.lines().nth(14).unwrap());
    }
    #[test]
    fn consultar_novedades() {
        super::verify::<wsct::ConsultarNovedades>(CASES.lines().nth(15).unwrap());
    }
    #[test]
    fn consultar_formas_pago() {
        super::verify::<wsct::ConsultarFormasPago>(CASES.lines().nth(16).unwrap());
    }
    #[test]
    fn consultar_tipos_item() {
        super::verify::<wsct::ConsultarTiposItem>(CASES.lines().nth(17).unwrap());
    }
    #[test]
    fn consultar_codigos_item_turismo() {
        super::verify::<wsct::ConsultarCodigosItemTurismo>(CASES.lines().nth(18).unwrap());
    }
    #[test]
    fn consultar_relacion_emisor_receptor() {
        super::verify::<wsct::ConsultarRelacionEmisorReceptor>(CASES.lines().nth(19).unwrap());
    }
    #[test]
    fn consultar_tipos_cuenta() {
        super::verify::<wsct::ConsultarTiposCuenta>(CASES.lines().nth(20).unwrap());
    }
    #[test]
    fn consultar_tipos_tarjeta() {
        super::verify::<wsct::ConsultarTiposTarjeta>(CASES.lines().nth(21).unwrap());
    }
}
#[cfg(feature = "invoicing")]
mod wsfecred {
    use crate::services::wsfecred;
    const CASES: &str = include_str!("../tests/fixtures/wsfecred.tsv");
    #[test]
    fn dummy() {
        super::verify::<wsfecred::Dummy>(CASES.lines().next().unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wsfecred::Dummy {}).await;
    }
    #[test]
    fn consultar_comprobantes() {
        super::verify::<wsfecred::ConsultarComprobantes>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn rechazar_nota_dc() {
        super::verify::<wsfecred::RechazarNotaDc>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn consultar_ctas_ctes() {
        super::verify::<wsfecred::ConsultarCtasCtes>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn consultar_cta_cte() {
        super::verify::<wsfecred::ConsultarCtaCte>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn informar_cancelacion_total_fe_cred() {
        super::verify::<wsfecred::InformarCancelacionTotalFeCred>(CASES.lines().nth(5).unwrap());
    }
    #[test]
    fn aceptar_fe_cred() {
        super::verify::<wsfecred::AceptarFeCred>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn rechazar_fe_cred() {
        super::verify::<wsfecred::RechazarFeCred>(CASES.lines().nth(7).unwrap());
    }
    #[test]
    fn informar_factura_agt_dpto_cltv() {
        super::verify::<wsfecred::InformarFacturaAgtDptoCltv>(CASES.lines().nth(8).unwrap());
    }
    #[test]
    fn consultar_facturas_agt_dpto_cltv() {
        super::verify::<wsfecred::ConsultarFacturasAgtDptoCltv>(CASES.lines().nth(9).unwrap());
    }
    #[test]
    fn consultar_cuentas_en_agt_dpto_cltv() {
        super::verify::<wsfecred::ConsultarCuentasEnAgtDptoCltv>(CASES.lines().nth(10).unwrap());
    }
    #[test]
    fn consultar_obligado_recepcion() {
        super::verify::<wsfecred::ConsultarObligadoRecepcion>(CASES.lines().nth(11).unwrap());
    }
    #[test]
    fn consultar_tipos_retenciones() {
        super::verify::<wsfecred::ConsultarTiposRetenciones>(CASES.lines().nth(12).unwrap());
    }
    #[test]
    fn consultar_tipos_motivos_rechazo() {
        super::verify::<wsfecred::ConsultarTiposMotivosRechazo>(CASES.lines().nth(13).unwrap());
    }
    #[test]
    fn consultar_tipos_formas_cancelacion() {
        super::verify::<wsfecred::ConsultarTiposFormasCancelacion>(CASES.lines().nth(14).unwrap());
    }
    #[test]
    fn obtener_remitos() {
        super::verify::<wsfecred::ObtenerRemitos>(CASES.lines().nth(15).unwrap());
    }
    #[test]
    fn consultar_historial_estados_comprobante() {
        super::verify::<wsfecred::ConsultarHistorialEstadosComprobante>(
            CASES.lines().nth(16).unwrap(),
        );
    }
    #[test]
    fn consultar_historial_estados_cta_cte() {
        super::verify::<wsfecred::ConsultarHistorialEstadosCtaCte>(CASES.lines().nth(17).unwrap());
    }
    #[test]
    fn consultar_tipos_ajustes_operacion() {
        super::verify::<wsfecred::ConsultarTiposAjustesOperacion>(CASES.lines().nth(18).unwrap());
    }
    #[test]
    fn consultar_monto_obligado_recepcion() {
        super::verify::<wsfecred::ConsultarMontoObligadoRecepcion>(CASES.lines().nth(19).unwrap());
    }
    #[test]
    fn modificar_opcion_transferencia() {
        super::verify::<wsfecred::ModificarOpcionTransferencia>(CASES.lines().nth(20).unwrap());
    }
}
#[cfg(feature = "invoicing")]
mod wsfecredagente {
    use crate::services::wsfecredagente;
    const CASES: &str = include_str!("../tests/fixtures/wsfecredagente.tsv");
    #[test]
    fn dummy() {
        super::verify::<wsfecredagente::Dummy>(CASES.lines().next().unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wsfecredagente::Dummy {}).await;
    }
    #[test]
    fn consultar_facturas_informadas() {
        super::verify::<wsfecredagente::ConsultarFacturasInformadas>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn confirmar_facturas_informadas() {
        super::verify::<wsfecredagente::ConfirmarFacturasInformadas>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn consultar_cuentas_agente() {
        super::verify::<wsfecredagente::ConsultarCuentasAgente>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn alta_cuentas_agente() {
        super::verify::<wsfecredagente::AltaCuentasAgente>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn baja_cuentas_agente() {
        super::verify::<wsfecredagente::BajaCuentasAgente>(CASES.lines().nth(5).unwrap());
    }
    #[test]
    fn obtener_motivos_rechazo() {
        super::verify::<wsfecredagente::ObtenerMotivosRechazo>(CASES.lines().nth(6).unwrap());
    }
}
#[cfg(feature = "invoicing")]
mod wsfecredsca {
    use crate::services::wsfecredsca;
    const CASES: &str = include_str!("../tests/fixtures/wsfecredsca.tsv");
    #[test]
    fn dummy() {
        super::verify::<wsfecredsca::Dummy>(CASES.lines().next().unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wsfecredsca::Dummy {}).await;
    }
    #[test]
    fn consultar_facturas_aceptadas() {
        super::verify::<wsfecredsca::ConsultarFacturasAceptadas>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn confirmar_recepcion_facturas() {
        super::verify::<wsfecredsca::ConfirmarRecepcionFacturas>(CASES.lines().nth(2).unwrap());
    }
}
mod wsfev1 {
    use crate::services::wsfev1;
    const CASES: &str = include_str!("../tests/fixtures/wsfev1.tsv");
    #[test]
    fn fe_cae_solicitar() {
        super::verify::<wsfev1::FeCaeSolicitar>(CASES.lines().next().unwrap());
    }
    #[test]
    fn fe_comp_tot_x_request() {
        super::verify::<wsfev1::FeCompTotXRequest>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn fe_dummy() {
        super::verify::<wsfev1::FeDummy>(CASES.lines().nth(2).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wsfev1::FeDummy {}).await;
    }
    #[test]
    fn fe_comp_ultimo_autorizado() {
        super::verify::<wsfev1::FeCompUltimoAutorizado>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn fe_comp_consultar() {
        super::verify::<wsfev1::FeCompConsultar>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn fe_caea_reg_informativo() {
        super::verify::<wsfev1::FeCaeaRegInformativo>(CASES.lines().nth(5).unwrap());
    }
    #[test]
    fn fe_caea_solicitar() {
        super::verify::<wsfev1::FeCaeaSolicitar>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn fe_caea_sin_movimiento_consultar() {
        super::verify::<wsfev1::FeCaeaSinMovimientoConsultar>(CASES.lines().nth(7).unwrap());
    }
    #[test]
    fn fe_caea_sin_movimiento_informar() {
        super::verify::<wsfev1::FeCaeaSinMovimientoInformar>(CASES.lines().nth(8).unwrap());
    }
    #[test]
    fn fe_caea_consultar() {
        super::verify::<wsfev1::FeCaeaConsultar>(CASES.lines().nth(9).unwrap());
    }
    #[test]
    fn fe_param_get_cotizacion() {
        super::verify::<wsfev1::FeParamGetCotizacion>(CASES.lines().nth(10).unwrap());
    }
    #[test]
    fn fe_param_get_tipos_tributos() {
        super::verify::<wsfev1::FeParamGetTiposTributos>(CASES.lines().nth(11).unwrap());
    }
    #[test]
    fn fe_param_get_tipos_monedas() {
        super::verify::<wsfev1::FeParamGetTiposMonedas>(CASES.lines().nth(12).unwrap());
    }
    #[test]
    fn fe_param_get_tipos_iva() {
        super::verify::<wsfev1::FeParamGetTiposIva>(CASES.lines().nth(13).unwrap());
    }
    #[test]
    fn fe_param_get_tipos_opcional() {
        super::verify::<wsfev1::FeParamGetTiposOpcional>(CASES.lines().nth(14).unwrap());
    }
    #[test]
    fn fe_param_get_tipos_concepto() {
        super::verify::<wsfev1::FeParamGetTiposConcepto>(CASES.lines().nth(15).unwrap());
    }
    #[test]
    fn fe_param_get_ptos_venta() {
        super::verify::<wsfev1::FeParamGetPtosVenta>(CASES.lines().nth(16).unwrap());
    }
    #[test]
    fn fe_param_get_tipos_cbte() {
        super::verify::<wsfev1::FeParamGetTiposCbte>(CASES.lines().nth(17).unwrap());
    }
    #[test]
    fn fe_param_get_condicion_iva_receptor() {
        super::verify::<wsfev1::FeParamGetCondicionIvaReceptor>(CASES.lines().nth(18).unwrap());
    }
    #[test]
    fn fe_param_get_tipos_doc() {
        super::verify::<wsfev1::FeParamGetTiposDoc>(CASES.lines().nth(19).unwrap());
    }
    #[test]
    fn fe_param_get_tipos_paises() {
        super::verify::<wsfev1::FeParamGetTiposPaises>(CASES.lines().nth(20).unwrap());
    }
    #[test]
    fn fe_param_get_actividades() {
        super::verify::<wsfev1::FeParamGetActividades>(CASES.lines().nth(21).unwrap());
    }
}
#[cfg(feature = "invoicing")]
mod wsfexv1 {
    use crate::services::wsfexv1;
    const CASES: &str = include_str!("../tests/fixtures/wsfexv1.tsv");
    #[test]
    fn fex_authorize() {
        super::verify::<wsfexv1::FexAuthorize>(CASES.lines().next().unwrap());
    }
    #[test]
    fn fex_get_cmp() {
        super::verify::<wsfexv1::FexGetCmp>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn fex_get_param_cbte_tipo() {
        super::verify::<wsfexv1::FexGetParamCbteTipo>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn fex_get_param_tipo_expo() {
        super::verify::<wsfexv1::FexGetParamTipoExpo>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn fex_get_param_incoterms() {
        super::verify::<wsfexv1::FexGetParamIncoterms>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn fex_get_param_idiomas() {
        super::verify::<wsfexv1::FexGetParamIdiomas>(CASES.lines().nth(5).unwrap());
    }
    #[test]
    fn fex_get_param_u_med() {
        super::verify::<wsfexv1::FexGetParamUMed>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn fex_get_param_dst_pais() {
        super::verify::<wsfexv1::FexGetParamDstPais>(CASES.lines().nth(7).unwrap());
    }
    #[test]
    fn fex_get_param_dst_cuit() {
        super::verify::<wsfexv1::FexGetParamDstCuit>(CASES.lines().nth(8).unwrap());
    }
    #[test]
    fn fex_get_param_mon() {
        super::verify::<wsfexv1::FexGetParamMon>(CASES.lines().nth(9).unwrap());
    }
    #[test]
    fn fex_get_param_mon_con_cotizacion() {
        super::verify::<wsfexv1::FexGetParamMonConCotizacion>(CASES.lines().nth(10).unwrap());
    }
    #[test]
    fn fex_get_last_cmp() {
        super::verify::<wsfexv1::FexGetLastCmp>(CASES.lines().nth(11).unwrap());
    }
    #[test]
    fn fex_dummy() {
        super::verify::<wsfexv1::FexDummy>(CASES.lines().nth(12).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wsfexv1::FexDummy {}).await;
    }
    #[test]
    fn fex_get_param_ctz() {
        super::verify::<wsfexv1::FexGetParamCtz>(CASES.lines().nth(13).unwrap());
    }
    #[test]
    fn fex_get_last_id() {
        super::verify::<wsfexv1::FexGetLastId>(CASES.lines().nth(14).unwrap());
    }
    #[test]
    fn fex_get_param_pto_venta() {
        super::verify::<wsfexv1::FexGetParamPtoVenta>(CASES.lines().nth(15).unwrap());
    }
    #[test]
    fn fex_check_permiso() {
        super::verify::<wsfexv1::FexCheckPermiso>(CASES.lines().nth(16).unwrap());
    }
    #[test]
    fn fex_get_param_opcionales() {
        super::verify::<wsfexv1::FexGetParamOpcionales>(CASES.lines().nth(17).unwrap());
    }
    #[test]
    fn fex_get_param_actividades() {
        super::verify::<wsfexv1::FexGetParamActividades>(CASES.lines().nth(18).unwrap());
    }
}
#[cfg(feature = "invoicing")]
mod wsmtxca {
    use crate::services::wsmtxca;
    const CASES: &str = include_str!("../tests/fixtures/wsmtxca.tsv");
    #[test]
    fn dummy() {
        super::verify::<wsmtxca::Dummy>(CASES.lines().next().unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wsmtxca::Dummy {}).await;
    }
    #[test]
    fn autorizar_comprobante() {
        super::verify::<wsmtxca::AutorizarComprobante>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn solicitar_caea() {
        super::verify::<wsmtxca::SolicitarCaea>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn informar_comprobante_caea() {
        super::verify::<wsmtxca::InformarComprobanteCaea>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn consultar_ultimo_comprobante_autorizado() {
        super::verify::<wsmtxca::ConsultarUltimoComprobanteAutorizado>(
            CASES.lines().nth(4).unwrap(),
        );
    }
    #[test]
    fn consultar_comprobante() {
        super::verify::<wsmtxca::ConsultarComprobante>(CASES.lines().nth(5).unwrap());
    }
    #[test]
    fn consultar_tipos_comprobante() {
        super::verify::<wsmtxca::ConsultarTiposComprobante>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn consultar_tipos_documento() {
        super::verify::<wsmtxca::ConsultarTiposDocumento>(CASES.lines().nth(7).unwrap());
    }
    #[test]
    fn consultar_alicuotas_iva() {
        super::verify::<wsmtxca::ConsultarAlicuotasIva>(CASES.lines().nth(8).unwrap());
    }
    #[test]
    fn consultar_condiciones_iva() {
        super::verify::<wsmtxca::ConsultarCondicionesIva>(CASES.lines().nth(9).unwrap());
    }
    #[test]
    fn consultar_monedas() {
        super::verify::<wsmtxca::ConsultarMonedas>(CASES.lines().nth(10).unwrap());
    }
    #[test]
    fn consultar_cotizacion_moneda() {
        super::verify::<wsmtxca::ConsultarCotizacionMoneda>(CASES.lines().nth(11).unwrap());
    }
    #[test]
    fn consultar_unidades_medida() {
        super::verify::<wsmtxca::ConsultarUnidadesMedida>(CASES.lines().nth(12).unwrap());
    }
    #[test]
    fn consultar_tipos_tributo() {
        super::verify::<wsmtxca::ConsultarTiposTributo>(CASES.lines().nth(13).unwrap());
    }
    #[test]
    fn consultar_puntos_venta() {
        super::verify::<wsmtxca::ConsultarPuntosVenta>(CASES.lines().nth(14).unwrap());
    }
    #[test]
    fn consultar_puntos_venta_cae() {
        super::verify::<wsmtxca::ConsultarPuntosVentaCae>(CASES.lines().nth(15).unwrap());
    }
    #[test]
    fn consultar_puntos_venta_caea() {
        super::verify::<wsmtxca::ConsultarPuntosVentaCaea>(CASES.lines().nth(16).unwrap());
    }
    #[test]
    fn informar_caea_no_utilizado() {
        super::verify::<wsmtxca::InformarCaeaNoUtilizado>(CASES.lines().nth(17).unwrap());
    }
    #[test]
    fn informar_caea_no_utilizado_pto_vta() {
        super::verify::<wsmtxca::InformarCaeaNoUtilizadoPtoVta>(CASES.lines().nth(18).unwrap());
    }
    #[test]
    fn consultar_ptos_vta_caea_no_informados() {
        super::verify::<wsmtxca::ConsultarPtosVtaCaeaNoInformados>(CASES.lines().nth(19).unwrap());
    }
    #[test]
    fn consultar_caea() {
        super::verify::<wsmtxca::ConsultarCaea>(CASES.lines().nth(20).unwrap());
    }
    #[test]
    fn consultar_caea_entre_fechas() {
        super::verify::<wsmtxca::ConsultarCaeaEntreFechas>(CASES.lines().nth(21).unwrap());
    }
    #[test]
    fn autorizar_ajuste_iva() {
        super::verify::<wsmtxca::AutorizarAjusteIva>(CASES.lines().nth(22).unwrap());
    }
    #[test]
    fn informar_ajuste_ivacaea() {
        super::verify::<wsmtxca::InformarAjusteIvacaea>(CASES.lines().nth(23).unwrap());
    }
    #[test]
    fn consultar_tipos_datos_adicionales() {
        super::verify::<wsmtxca::ConsultarTiposDatosAdicionales>(CASES.lines().nth(24).unwrap());
    }
    #[test]
    fn consultar_actividades_vigentes() {
        super::verify::<wsmtxca::ConsultarActividadesVigentes>(CASES.lines().nth(25).unwrap());
    }
    #[test]
    fn consultar_condiciones_iva_receptor() {
        super::verify::<wsmtxca::ConsultarCondicionesIvaReceptor>(CASES.lines().nth(26).unwrap());
    }
}
#[cfg(feature = "invoicing")]
mod wsseg {
    use crate::services::wsseg;
    const CASES: &str = include_str!("../tests/fixtures/wsseg.tsv");
    #[test]
    fn seg_authorize() {
        super::verify::<wsseg::SegAuthorize>(CASES.lines().next().unwrap());
    }
    #[test]
    fn seg_get_cmp() {
        super::verify::<wsseg::SegGetCmp>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn seg_get_param_tipo_doc() {
        super::verify::<wsseg::SegGetParamTipoDoc>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn seg_get_param_tipo_iva() {
        super::verify::<wsseg::SegGetParamTipoIva>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn seg_get_param_tipo_cbte() {
        super::verify::<wsseg::SegGetParamTipoCbte>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn seg_get_param_mon() {
        super::verify::<wsseg::SegGetParamMon>(CASES.lines().nth(5).unwrap());
    }
    #[test]
    fn seg_get_param_ctz() {
        super::verify::<wsseg::SegGetParamCtz>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn seg_get_last_cmp() {
        super::verify::<wsseg::SegGetLastCmp>(CASES.lines().nth(7).unwrap());
    }
    #[test]
    fn seg_dummy() {
        super::verify::<wsseg::SegDummy>(CASES.lines().nth(8).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wsseg::SegDummy {}).await;
    }
    #[test]
    fn seg_get_last_id() {
        super::verify::<wsseg::SegGetLastId>(CASES.lines().nth(9).unwrap());
    }
    #[test]
    fn seg_get_condicion_iva_receptor() {
        super::verify::<wsseg::SegGetCondicionIvaReceptor>(CASES.lines().nth(10).unwrap());
    }
}
