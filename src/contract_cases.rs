// Each vector contains synthetic request and response roots, separated by a tab.
#[cfg(feature = "tax")]
mod jaza {
    use crate::services::jaza;
    const CASES: &str = include_str!("../tests/fixtures/jaza.tsv");
    #[test]
    fn dummy() {
        super::verify::<jaza::Dummy>(CASES.lines().next().unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(jaza::Dummy {}).await;
    }
    #[test]
    fn informar_resumen_dia_me() {
        super::verify::<jaza::InformarResumenDiaMe>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn informar_resumen_dia_otros() {
        super::verify::<jaza::InformarResumenDiaOtros>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn consultar_me_informada() {
        super::verify::<jaza::ConsultarMeInformada>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn consultar_ids_me_informadas() {
        super::verify::<jaza::ConsultarIdsMeInformadas>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn consultar_ids_me_pendientes() {
        super::verify::<jaza::ConsultarIdsMePendientes>(CASES.lines().nth(5).unwrap());
    }
    #[test]
    fn remover_resumen_dia_me() {
        super::verify::<jaza::RemoverResumenDiaMe>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn responder_solicitud_me() {
        super::verify::<jaza::ResponderSolicitudMe>(CASES.lines().nth(7).unwrap());
    }
    #[test]
    fn consultar_resumen_dia_otros() {
        super::verify::<jaza::ConsultarResumenDiaOtros>(CASES.lines().nth(8).unwrap());
    }
    #[test]
    fn informar_lote_me() {
        super::verify::<jaza::InformarLoteMe>(CASES.lines().nth(9).unwrap());
    }
    #[test]
    fn consultar_lote_me() {
        super::verify::<jaza::ConsultarLoteMe>(CASES.lines().nth(10).unwrap());
    }
}
#[cfg(feature = "tax")]
mod miargentina {
    use crate::services::miargentina;
    const CASES: &str = include_str!("../tests/fixtures/miargentina.tsv");
    #[test]
    fn dummy() {
        super::verify::<miargentina::Dummy>(CASES.lines().next().unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(miargentina::Dummy {}).await;
    }
    #[test]
    fn obtener_informacion_laboral() {
        super::verify::<miargentina::ObtenerInformacionLaboral>(CASES.lines().nth(1).unwrap());
    }
}
#[cfg(feature = "tax")]
mod sire {
    use crate::services::sire;
    const CASES: &str = include_str!("../tests/fixtures/sire.tsv");
    #[test]
    fn dummy() {
        super::verify::<sire::Dummy>(CASES.lines().next().unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(sire::Dummy {}).await;
    }
    #[test]
    fn emitir() {
        super::verify::<sire::Emitir>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn anular() {
        super::verify::<sire::Anular>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn consultar_certificado_por_numero() {
        super::verify::<sire::ConsultarCertificadoPorNumero>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn consultar_certificado_por_comprobante() {
        super::verify::<sire::ConsultarCertificadoPorComprobante>(CASES.lines().nth(4).unwrap());
    }
}
#[cfg(feature = "tax")]
mod trabajo_f931 {
    use crate::services::trabajo_f931;
    const CASES: &str = include_str!("../tests/fixtures/trabajo_f931.tsv");
    #[test]
    fn dummy() {
        super::verify::<trabajo_f931::Dummy>(CASES.lines().next().unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(trabajo_f931::Dummy {}).await;
    }
    #[test]
    fn get_rem_empleado() {
        super::verify::<trabajo_f931::GetRemEmpleado>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn get_determinativa() {
        super::verify::<trabajo_f931::GetDeterminativa>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn get_rem_empleado_v2() {
        super::verify::<trabajo_f931::GetRemEmpleadoV2>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn get_determinativa_v2() {
        super::verify::<trabajo_f931::GetDeterminativaV2>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn get_datos_empleador_repro() {
        super::verify::<trabajo_f931::GetDatosEmpleadorRepro>(CASES.lines().nth(5).unwrap());
    }
}
#[cfg(feature = "customs")]
mod wconscomunicacionembarque {
    use crate::services::wconscomunicacionembarque;
    const CASES: &str = include_str!("../tests/fixtures/wconscomunicacionembarque.tsv");
    #[test]
    fn obtener_consulta_estados_coem() {
        super::verify::<wconscomunicacionembarque::ObtenerConsultaEstadosCoem>(
            CASES.lines().next().unwrap(),
        );
    }
    #[test]
    fn obtener_consulta_no_abordo() {
        super::verify::<wconscomunicacionembarque::ObtenerConsultaNoAbordo>(
            CASES.lines().nth(1).unwrap(),
        );
    }
    #[test]
    fn obtener_consulta_solicitudes() {
        super::verify::<wconscomunicacionembarque::ObtenerConsultaSolicitudes>(
            CASES.lines().nth(2).unwrap(),
        );
    }
    #[test]
    fn dummy_test_connection() {
        super::verify::<wconscomunicacionembarque::DummyTestConnection>(
            CASES.lines().nth(3).unwrap(),
        );
    }
    #[test]
    fn dummy_test_connection_org() {
        super::verify::<wconscomunicacionembarque::DummyTestConnectionOrg>(
            CASES.lines().nth(4).unwrap(),
        );
    }
    #[test]
    fn dummy() {
        super::verify::<wconscomunicacionembarque::Dummy>(CASES.lines().nth(5).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wconscomunicacionembarque::Dummy {}).await;
    }
}
#[cfg(feature = "customs")]
mod wconscuit {
    use crate::services::wconscuit;
    const CASES: &str = include_str!("../tests/fixtures/wconscuit.tsv");
    #[test]
    fn consultar_deuda_adua_no_venc_enc() {
        super::verify::<wconscuit::ConsultarDeudaAduaNoVencEnc>(CASES.lines().next().unwrap());
    }
    #[test]
    fn consultar_deuda_adua_venc_enc() {
        super::verify::<wconscuit::ConsultarDeudaAduaVencEnc>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn consultar_deuda_adua_venc_imp_pmf() {
        super::verify::<wconscuit::ConsultarDeudaAduaVencImpPmf>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn consultar_deuda_adua_venc_exc_pag() {
        super::verify::<wconscuit::ConsultarDeudaAduaVencExcPag>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn consultar_deudores() {
        super::verify::<wconscuit::ConsultarDeudores>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn consultar_sanciones() {
        super::verify::<wconscuit::ConsultarSanciones>(CASES.lines().nth(5).unwrap());
    }
    #[test]
    fn consultar_habilit_reg_cvdi() {
        super::verify::<wconscuit::ConsultarHabilitRegCvdi>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn consultar_transf_cbu_expo_det() {
        super::verify::<wconscuit::ConsultarTransfCbuExpoDet>(CASES.lines().nth(7).unwrap());
    }
    #[test]
    fn consultar_transf_cbu_expo_list() {
        super::verify::<wconscuit::ConsultarTransfCbuExpoList>(CASES.lines().nth(8).unwrap());
    }
    #[test]
    fn consultar_benef_expo_det() {
        super::verify::<wconscuit::ConsultarBenefExpoDet>(CASES.lines().nth(9).unwrap());
    }
    #[test]
    fn consultar_benef_expo_tot() {
        super::verify::<wconscuit::ConsultarBenefExpoTot>(CASES.lines().nth(10).unwrap());
    }
    #[test]
    fn dummy_test_connection() {
        super::verify::<wconscuit::DummyTestConnection>(CASES.lines().nth(11).unwrap());
    }
    #[test]
    fn dummy() {
        super::verify::<wconscuit::Dummy>(CASES.lines().nth(12).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wconscuit::Dummy {}).await;
    }
}
#[cfg(feature = "customs")]
mod wconsdeclaracion {
    use crate::services::wconsdeclaracion;
    const CASES: &str = include_str!("../tests/fixtures/wconsdeclaracion.tsv");
    #[test]
    fn bloqueos_lista() {
        super::verify::<wconsdeclaracion::BloqueosLista>(CASES.lines().next().unwrap());
    }
    #[test]
    fn bloqueos_intervenciones() {
        super::verify::<wconsdeclaracion::BloqueosIntervenciones>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn detallada_lista_declaraciones() {
        super::verify::<wconsdeclaracion::DetalladaListaDeclaraciones>(
            CASES.lines().nth(2).unwrap(),
        );
    }
    #[test]
    fn consultar_cancelacion_detallada() {
        super::verify::<wconsdeclaracion::ConsultarCancelacionDetallada>(
            CASES.lines().nth(3).unwrap(),
        );
    }
    #[test]
    fn consultar_denuncias_detallada() {
        super::verify::<wconsdeclaracion::ConsultarDenunciasDetallada>(
            CASES.lines().nth(4).unwrap(),
        );
    }
    #[test]
    fn detallada_caratula() {
        super::verify::<wconsdeclaracion::DetalladaCaratula>(CASES.lines().nth(5).unwrap());
    }
    #[test]
    fn detallada_estado() {
        super::verify::<wconsdeclaracion::DetalladaEstado>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn detallada_items() {
        super::verify::<wconsdeclaracion::DetalladaItems>(CASES.lines().nth(7).unwrap());
    }
    #[test]
    fn detallada_liquidacion_items() {
        super::verify::<wconsdeclaracion::DetalladaLiquidacionItems>(CASES.lines().nth(8).unwrap());
    }
    #[test]
    fn detallada_subitem() {
        super::verify::<wconsdeclaracion::DetalladaSubitem>(CASES.lines().nth(9).unwrap());
    }
    #[test]
    fn detallada_documentos() {
        super::verify::<wconsdeclaracion::DetalladaDocumentos>(CASES.lines().nth(10).unwrap());
    }
    #[test]
    fn detallada_otros_datos() {
        super::verify::<wconsdeclaracion::DetalladaOtrosDatos>(CASES.lines().nth(11).unwrap());
    }
    #[test]
    fn detallada_bultos() {
        super::verify::<wconsdeclaracion::DetalladaBultos>(CASES.lines().nth(12).unwrap());
    }
    #[test]
    fn detallada_titulo_transporte() {
        super::verify::<wconsdeclaracion::DetalladaTituloTransporte>(
            CASES.lines().nth(13).unwrap(),
        );
    }
    #[test]
    fn detallada_liquidaciones() {
        super::verify::<wconsdeclaracion::DetalladaLiquidaciones>(CASES.lines().nth(14).unwrap());
    }
    #[test]
    fn detallada_liquidaciones_detalle() {
        super::verify::<wconsdeclaracion::DetalladaLiquidacionesDetalle>(
            CASES.lines().nth(15).unwrap(),
        );
    }
    #[test]
    fn detallada_liquidaciones_boletas() {
        super::verify::<wconsdeclaracion::DetalladaLiquidacionesBoletas>(
            CASES.lines().nth(16).unwrap(),
        );
    }
    #[test]
    fn detallada_liquidaciones_boletas_detalle() {
        super::verify::<wconsdeclaracion::DetalladaLiquidacionesBoletasDetalle>(
            CASES.lines().nth(17).unwrap(),
        );
    }
    #[test]
    fn detallada_liquidaciones_garantias() {
        super::verify::<wconsdeclaracion::DetalladaLiquidacionesGarantias>(
            CASES.lines().nth(18).unwrap(),
        );
    }
    #[test]
    fn detallada_liquidaciones_garantias_detalle() {
        super::verify::<wconsdeclaracion::DetalladaLiquidacionesGarantiasDetalle>(
            CASES.lines().nth(19).unwrap(),
        );
    }
    #[test]
    fn simi_djai_lista_declaraciones() {
        super::verify::<wconsdeclaracion::SimiDjaiListaDeclaraciones>(
            CASES.lines().nth(20).unwrap(),
        );
    }
    #[test]
    fn simi_djai_items() {
        super::verify::<wconsdeclaracion::SimiDjaiItems>(CASES.lines().nth(21).unwrap());
    }
    #[test]
    fn simi_djai_subitems() {
        super::verify::<wconsdeclaracion::SimiDjaiSubitems>(CASES.lines().nth(22).unwrap());
    }
    #[test]
    fn simi_djai_cancelaciones() {
        super::verify::<wconsdeclaracion::SimiDjaiCancelaciones>(CASES.lines().nth(23).unwrap());
    }
    #[test]
    fn destinaciones_expo_cumplidas_lista() {
        super::verify::<wconsdeclaracion::DestinacionesExpoCumplidasLista>(
            CASES.lines().nth(24).unwrap(),
        );
    }
    #[test]
    fn zona_franca_lista_declaraciones() {
        super::verify::<wconsdeclaracion::ZonaFrancaListaDeclaraciones>(
            CASES.lines().nth(25).unwrap(),
        );
    }
    #[test]
    fn zona_franca_items() {
        super::verify::<wconsdeclaracion::ZonaFrancaItems>(CASES.lines().nth(26).unwrap());
    }
    #[test]
    fn zona_franca_subitems() {
        super::verify::<wconsdeclaracion::ZonaFrancaSubitems>(CASES.lines().nth(27).unwrap());
    }
    #[test]
    fn zona_franca_canceladas_por_decla() {
        super::verify::<wconsdeclaracion::ZonaFrancaCanceladasPorDecla>(
            CASES.lines().nth(28).unwrap(),
        );
    }
    #[test]
    fn zona_franca_que_cancelan_decla() {
        super::verify::<wconsdeclaracion::ZonaFrancaQueCancelanDecla>(
            CASES.lines().nth(29).unwrap(),
        );
    }
    #[test]
    fn pen_lista_novedades() {
        super::verify::<wconsdeclaracion::PenListaNovedades>(CASES.lines().nth(30).unwrap());
    }
    #[test]
    fn intervenciones3_org_lista() {
        super::verify::<wconsdeclaracion::Intervenciones3OrgLista>(CASES.lines().nth(31).unwrap());
    }
    #[test]
    fn intervencion3_org_detalle() {
        super::verify::<wconsdeclaracion::Intervencion3OrgDetalle>(CASES.lines().nth(32).unwrap());
    }
    #[test]
    fn suspensivas_lista_declaraciones() {
        super::verify::<wconsdeclaracion::SuspensivasListaDeclaraciones>(
            CASES.lines().nth(33).unwrap(),
        );
    }
    #[test]
    fn suspensivas_items() {
        super::verify::<wconsdeclaracion::SuspensivasItems>(CASES.lines().nth(34).unwrap());
    }
    #[test]
    fn suspensivas_subitems() {
        super::verify::<wconsdeclaracion::SuspensivasSubitems>(CASES.lines().nth(35).unwrap());
    }
    #[test]
    fn suspensivas_cancelaciones() {
        super::verify::<wconsdeclaracion::SuspensivasCancelaciones>(CASES.lines().nth(36).unwrap());
    }
    #[test]
    fn detallada_caratula_ofic() {
        super::verify::<wconsdeclaracion::DetalladaCaratulaOfic>(CASES.lines().nth(37).unwrap());
    }
    #[test]
    fn detallada_subitem_ofic() {
        super::verify::<wconsdeclaracion::DetalladaSubitemOfic>(CASES.lines().nth(38).unwrap());
    }
    #[test]
    fn consultar_bloqueos_sedi() {
        super::verify::<wconsdeclaracion::ConsultarBloqueosSedi>(CASES.lines().nth(39).unwrap());
    }
    #[test]
    fn dummy() {
        super::verify::<wconsdeclaracion::Dummy>(CASES.lines().nth(40).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wconsdeclaracion::Dummy {}).await;
    }
}
#[cfg(feature = "customs")]
mod wconsdepfiel {
    use crate::services::wconsdepfiel;
    const CASES: &str = include_str!("../tests/fixtures/wconsdepfiel.tsv");
    #[test]
    fn pnd_lista_endo() {
        super::verify::<wconsdepfiel::PndListaEndo>(CASES.lines().next().unwrap());
    }
    #[test]
    fn lista_estado() {
        super::verify::<wconsdepfiel::ListaEstado>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn dummy() {
        super::verify::<wconsdepfiel::Dummy>(CASES.lines().nth(2).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wconsdepfiel::Dummy {}).await;
    }
}
#[cfg(feature = "customs")]
mod wconsdepositariofiel {
    use crate::services::wconsdepositariofiel;
    const CASES: &str = include_str!("../tests/fixtures/wconsdepositariofiel.tsv");
    #[test]
    fn consultar_historial_del_legajo() {
        super::verify::<wconsdepositariofiel::ConsultarHistorialDelLegajo>(
            CASES.lines().next().unwrap(),
        );
    }
    #[test]
    fn consultar_doc_no_digitalizada() {
        super::verify::<wconsdepositariofiel::ConsultarDocNoDigitalizada>(
            CASES.lines().nth(1).unwrap(),
        );
    }
    #[test]
    fn consultar_legajos_por_inhabilitar() {
        super::verify::<wconsdepositariofiel::ConsultarLegajosPorInhabilitar>(
            CASES.lines().nth(2).unwrap(),
        );
    }
    #[test]
    fn consultar_estado_del_legajo() {
        super::verify::<wconsdepositariofiel::ConsultarEstadoDelLegajo>(
            CASES.lines().nth(3).unwrap(),
        );
    }
    #[test]
    fn consultar_legajo_ratificacion() {
        super::verify::<wconsdepositariofiel::ConsultarLegajoRatificacion>(
            CASES.lines().nth(4).unwrap(),
        );
    }
    #[test]
    fn consultar_doc_pendiente_rpta() {
        super::verify::<wconsdepositariofiel::ConsultarDocPendienteRpta>(
            CASES.lines().nth(5).unwrap(),
        );
    }
    #[test]
    fn consultar_dev_pend_rpta() {
        super::verify::<wconsdepositariofiel::ConsultarDevPendRpta>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn dummy_test_connection() {
        super::verify::<wconsdepositariofiel::DummyTestConnection>(CASES.lines().nth(7).unwrap());
    }
    #[test]
    fn dummy() {
        super::verify::<wconsdepositariofiel::Dummy>(CASES.lines().nth(8).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wconsdepositariofiel::Dummy {}).await;
    }
}
#[cfg(feature = "customs")]
mod wconsrecaudacion {
    use crate::services::wconsrecaudacion;
    const CASES: &str = include_str!("../tests/fixtures/wconsrecaudacion.tsv");
    #[test]
    fn consultar_resultado_valoracion() {
        super::verify::<wconsrecaudacion::ConsultarResultadoValoracion>(
            CASES.lines().next().unwrap(),
        );
    }
    #[test]
    fn beneficios_expo_destinaciones() {
        super::verify::<wconsrecaudacion::BeneficiosExpoDestinaciones>(
            CASES.lines().nth(1).unwrap(),
        );
    }
    #[test]
    fn beneficios_expo_detalle() {
        super::verify::<wconsrecaudacion::BeneficiosExpoDetalle>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn beneficios_expo_devoluciones() {
        super::verify::<wconsrecaudacion::BeneficiosExpoDevoluciones>(
            CASES.lines().nth(3).unwrap(),
        );
    }
    #[test]
    fn beneficios_expo_requisitos() {
        super::verify::<wconsrecaudacion::BeneficiosExpoRequisitos>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn liquidaciones_lista() {
        super::verify::<wconsrecaudacion::LiquidacionesLista>(CASES.lines().nth(5).unwrap());
    }
    #[test]
    fn liquidaciones_oper_asociadas() {
        super::verify::<wconsrecaudacion::LiquidacionesOperAsociadas>(
            CASES.lines().nth(6).unwrap(),
        );
    }
    #[test]
    fn garantias_lista() {
        super::verify::<wconsrecaudacion::GarantiasLista>(CASES.lines().nth(7).unwrap());
    }
    #[test]
    fn garantias_afectaciones() {
        super::verify::<wconsrecaudacion::GarantiasAfectaciones>(CASES.lines().nth(8).unwrap());
    }
    #[test]
    fn dep_afec_por_saldo() {
        super::verify::<wconsrecaudacion::DepAfecPorSaldo>(CASES.lines().nth(9).unwrap());
    }
    #[test]
    fn dep_afec_por_saldo_detalle() {
        super::verify::<wconsrecaudacion::DepAfecPorSaldoDetalle>(CASES.lines().nth(10).unwrap());
    }
    #[test]
    fn dep_afec_por_fecha() {
        super::verify::<wconsrecaudacion::DepAfecPorFecha>(CASES.lines().nth(11).unwrap());
    }
    #[test]
    fn dep_afec_por_fecha_detalle() {
        super::verify::<wconsrecaudacion::DepAfecPorFechaDetalle>(CASES.lines().nth(12).unwrap());
    }
    #[test]
    fn dep_afec_por_boleta() {
        super::verify::<wconsrecaudacion::DepAfecPorBoleta>(CASES.lines().nth(13).unwrap());
    }
    #[test]
    fn dep_afec_por_boleta_detalle() {
        super::verify::<wconsrecaudacion::DepAfecPorBoletaDetalle>(CASES.lines().nth(14).unwrap());
    }
    #[test]
    fn liq_manuales_lista() {
        super::verify::<wconsrecaudacion::LiqManualesLista>(CASES.lines().nth(15).unwrap());
    }
    #[test]
    fn liq_manuales_detalle_pago() {
        super::verify::<wconsrecaudacion::LiqManualesDetallePago>(CASES.lines().nth(16).unwrap());
    }
    #[test]
    fn ctrl_div_dest_informada_lista() {
        super::verify::<wconsrecaudacion::CtrlDivDestInformadaLista>(
            CASES.lines().nth(17).unwrap(),
        );
    }
    #[test]
    fn consultar_cump_ctrl_divisa_x_est() {
        super::verify::<wconsrecaudacion::ConsultarCumpCtrlDivisaXEst>(
            CASES.lines().nth(18).unwrap(),
        );
    }
    #[test]
    fn consultar_vep_x_destinacion() {
        super::verify::<wconsrecaudacion::ConsultarVepXDestinacion>(CASES.lines().nth(19).unwrap());
    }
    #[test]
    fn consultar_vep_x_liq_manual() {
        super::verify::<wconsrecaudacion::ConsultarVepXLiqManual>(CASES.lines().nth(20).unwrap());
    }
    #[test]
    fn consultar_vep_x_fecha_pago() {
        super::verify::<wconsrecaudacion::ConsultarVepXFechaPago>(CASES.lines().nth(21).unwrap());
    }
    #[test]
    fn consultar_vep_x_fecha_cumplido() {
        super::verify::<wconsrecaudacion::ConsultarVepXFechaCumplido>(
            CASES.lines().nth(22).unwrap(),
        );
    }
    #[test]
    fn dummy() {
        super::verify::<wconsrecaudacion::Dummy>(CASES.lines().nth(23).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wconsrecaudacion::Dummy {}).await;
    }
}
#[cfg(feature = "customs")]
mod wdepmovimientos {
    use crate::services::wdepmovimientos;
    const CASES: &str = include_str!("../tests/fixtures/wdepmovimientos.tsv");
    #[test]
    fn wdep_ingresos() {
        super::verify::<wdepmovimientos::WdepIngresos>(CASES.lines().next().unwrap());
    }
    #[test]
    fn wdep_salidas() {
        super::verify::<wdepmovimientos::WdepSalidas>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn wdep_salidas_por_mt() {
        super::verify::<wdepmovimientos::WdepSalidasPorMt>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn wdep_listar_rutas() {
        super::verify::<wdepmovimientos::WdepListarRutas>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn wdep_lista_titulos_por_contenedor() {
        super::verify::<wdepmovimientos::WdepListaTitulosPorContenedor>(
            CASES.lines().nth(4).unwrap(),
        );
    }
    #[test]
    fn dummy() {
        super::verify::<wdepmovimientos::Dummy>(CASES.lines().nth(5).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wdepmovimientos::Dummy {}).await;
    }
}
#[cfg(feature = "customs")]
mod wdiautides {
    use crate::services::wdiautides;
    const CASES: &str = include_str!("../tests/fixtures/wdiautides.tsv");
    #[test]
    fn consulta_dispositivo() {
        super::verify::<wdiautides::ConsultaDispositivo>(CASES.lines().next().unwrap());
    }
    #[test]
    fn consulta_contenedor() {
        super::verify::<wdiautides::ConsultaContenedor>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn actualiza_dispositivo() {
        super::verify::<wdiautides::ActualizaDispositivo>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn inicio_carga_suelta() {
        super::verify::<wdiautides::InicioCargaSuelta>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn consulta_datos_ata() {
        super::verify::<wdiautides::ConsultaDatosAta>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn novedad_dispositivo() {
        super::verify::<wdiautides::NovedadDispositivo>(CASES.lines().nth(5).unwrap());
    }
    #[test]
    fn consulta_pema_padron() {
        super::verify::<wdiautides::ConsultaPemaPadron>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn dummy() {
        super::verify::<wdiautides::Dummy>(CASES.lines().nth(7).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wdiautides::Dummy {}).await;
    }
}
#[cfg(feature = "customs")]
mod wdigdepfiel {
    use crate::services::wdigdepfiel;
    const CASES: &str = include_str!("../tests/fixtures/wdigdepfiel.tsv");
    #[test]
    fn aviso_recep_acept() {
        super::verify::<wdigdepfiel::AvisoRecepAcept>(CASES.lines().next().unwrap());
    }
    #[test]
    fn aviso_digit() {
        super::verify::<wdigdepfiel::AvisoDigit>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn dummy() {
        super::verify::<wdigdepfiel::Dummy>(CASES.lines().nth(2).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wdigdepfiel::Dummy {}).await;
    }
}
#[cfg(feature = "customs")]
mod wenysa {
    use crate::services::wenysa;
    const CASES: &str = include_str!("../tests/fixtures/wenysa.tsv");
    #[test]
    fn carga_datos_vehiculo() {
        super::verify::<wenysa::CargaDatosVehiculo>(CASES.lines().next().unwrap());
    }
    #[test]
    fn carga_evento_entrada_salida() {
        super::verify::<wenysa::CargaEventoEntradaSalida>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn notifica_salida_observada() {
        super::verify::<wenysa::NotificaSalidaObservada>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn consulta_datos_vehiculo() {
        super::verify::<wenysa::ConsultaDatosVehiculo>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn get_version() {
        super::verify::<wenysa::GetVersion>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn dummy() {
        super::verify::<wenysa::Dummy>(CASES.lines().nth(5).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wenysa::Dummy {}).await;
    }
}
#[cfg(feature = "customs")]
mod wgescomunicacionembarque {
    use crate::services::wgescomunicacionembarque;
    const CASES: &str = include_str!("../tests/fixtures/wgescomunicacionembarque.tsv");
    #[test]
    fn registrar_caratula() {
        super::verify::<wgescomunicacionembarque::RegistrarCaratula>(CASES.lines().next().unwrap());
    }
    #[test]
    fn rectificar_caratula() {
        super::verify::<wgescomunicacionembarque::RectificarCaratula>(
            CASES.lines().nth(1).unwrap(),
        );
    }
    #[test]
    fn anular_caratula() {
        super::verify::<wgescomunicacionembarque::AnularCaratula>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn registrar_coem() {
        super::verify::<wgescomunicacionembarque::RegistrarCoem>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn rectificar_coem() {
        super::verify::<wgescomunicacionembarque::RectificarCoem>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn anular_coem() {
        super::verify::<wgescomunicacionembarque::AnularCoem>(CASES.lines().nth(5).unwrap());
    }
    #[test]
    fn anular_solicitud() {
        super::verify::<wgescomunicacionembarque::AnularSolicitud>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn cerrar_coem() {
        super::verify::<wgescomunicacionembarque::CerrarCoem>(CASES.lines().nth(7).unwrap());
    }
    #[test]
    fn solicitar_cambio_buque() {
        super::verify::<wgescomunicacionembarque::SolicitarCambioBuque>(
            CASES.lines().nth(8).unwrap(),
        );
    }
    #[test]
    fn solicitar_cambio_fechas() {
        super::verify::<wgescomunicacionembarque::SolicitarCambioFechas>(
            CASES.lines().nth(9).unwrap(),
        );
    }
    #[test]
    fn solicitar_cambio_lot() {
        super::verify::<wgescomunicacionembarque::SolicitarCambioLot>(
            CASES.lines().nth(10).unwrap(),
        );
    }
    #[test]
    fn solicitar_no_a_bordo() {
        super::verify::<wgescomunicacionembarque::SolicitarNoABordo>(
            CASES.lines().nth(11).unwrap(),
        );
    }
    #[test]
    fn solicitar_cierre_carga_conto_bulto() {
        super::verify::<wgescomunicacionembarque::SolicitarCierreCargaContoBulto>(
            CASES.lines().nth(12).unwrap(),
        );
    }
    #[test]
    fn solicitar_cierre_carga_granel() {
        super::verify::<wgescomunicacionembarque::SolicitarCierreCargaGranel>(
            CASES.lines().nth(13).unwrap(),
        );
    }
    #[test]
    fn solicitar_anulacion_coem() {
        super::verify::<wgescomunicacionembarque::SolicitarAnulacionCoem>(
            CASES.lines().nth(14).unwrap(),
        );
    }
    #[test]
    fn dummy() {
        super::verify::<wgescomunicacionembarque::Dummy>(CASES.lines().nth(15).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wgescomunicacionembarque::Dummy {}).await;
    }
}
#[cfg(feature = "customs")]
mod wgescouparticulares {
    use crate::services::wgescouparticulares;
    const CASES: &str = include_str!("../tests/fixtures/wgescouparticulares.tsv");
    #[test]
    fn confirmar_envio() {
        super::verify::<wgescouparticulares::ConfirmarEnvio>(CASES.lines().next().unwrap());
    }
    #[test]
    fn consultar_envio_no_confirmado() {
        super::verify::<wgescouparticulares::ConsultarEnvioNoConfirmado>(
            CASES.lines().nth(1).unwrap(),
        );
    }
    #[test]
    fn consultar_domicilio_fiscaly_cupo() {
        super::verify::<wgescouparticulares::ConsultarDomicilioFiscalyCupo>(
            CASES.lines().nth(2).unwrap(),
        );
    }
    #[test]
    fn dummy() {
        super::verify::<wgescouparticulares::Dummy>(CASES.lines().nth(3).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wgescouparticulares::Dummy {}).await;
    }
}
#[cfg(feature = "customs")]
mod wgesinfantiataxffm {
    use crate::services::wgesinfantiataxffm;
    const CASES: &str = include_str!("../tests/fixtures/wgesinfantiataxffm.tsv");
    #[test]
    fn inf_ant_iata_xffm() {
        super::verify::<wgesinfantiataxffm::InfAntIataXffm>(CASES.lines().next().unwrap());
    }
    #[test]
    fn dummy() {
        super::verify::<wgesinfantiataxffm::Dummy>(CASES.lines().nth(1).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wgesinfantiataxffm::Dummy {}).await;
    }
}
#[cfg(feature = "customs")]
mod wgesinfantiataxfhl {
    use crate::services::wgesinfantiataxfhl;
    const CASES: &str = include_str!("../tests/fixtures/wgesinfantiataxfhl.tsv");
    #[test]
    fn inf_ant_iata_xfhl() {
        super::verify::<wgesinfantiataxfhl::InfAntIataXfhl>(CASES.lines().next().unwrap());
    }
    #[test]
    fn dummy() {
        super::verify::<wgesinfantiataxfhl::Dummy>(CASES.lines().nth(1).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wgesinfantiataxfhl::Dummy {}).await;
    }
}
#[cfg(feature = "customs")]
mod wgesinfantiataxfwb {
    use crate::services::wgesinfantiataxfwb;
    const CASES: &str = include_str!("../tests/fixtures/wgesinfantiataxfwb.tsv");
    #[test]
    fn inf_ant_iata_xfwb() {
        super::verify::<wgesinfantiataxfwb::InfAntIataXfwb>(CASES.lines().next().unwrap());
    }
    #[test]
    fn dummy() {
        super::verify::<wgesinfantiataxfwb::Dummy>(CASES.lines().nth(1).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wgesinfantiataxfwb::Dummy {}).await;
    }
}
#[cfg(feature = "customs")]
mod wgesinfantiataxfzb {
    use crate::services::wgesinfantiataxfzb;
    const CASES: &str = include_str!("../tests/fixtures/wgesinfantiataxfzb.tsv");
    #[test]
    fn inf_ant_iata_xfzb() {
        super::verify::<wgesinfantiataxfzb::InfAntIataXfzb>(CASES.lines().next().unwrap());
    }
    #[test]
    fn dummy() {
        super::verify::<wgesinfantiataxfzb::Dummy>(CASES.lines().nth(1).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wgesinfantiataxfzb::Dummy {}).await;
    }
}
#[cfg(feature = "customs")]
mod wgesinformacionanticipada {
    use crate::services::wgesinformacionanticipada;
    const CASES: &str = include_str!("../tests/fixtures/wgesinformacionanticipada.tsv");
    #[test]
    fn registrar_viaje() {
        super::verify::<wgesinformacionanticipada::RegistrarViaje>(CASES.lines().next().unwrap());
    }
    #[test]
    fn rectificar_viaje() {
        super::verify::<wgesinformacionanticipada::RectificarViaje>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn registrar_titulos_cbc() {
        super::verify::<wgesinformacionanticipada::RegistrarTitulosCbc>(
            CASES.lines().nth(2).unwrap(),
        );
    }
    #[test]
    fn rectificar_titulos_cbc() {
        super::verify::<wgesinformacionanticipada::RectificarTitulosCbc>(
            CASES.lines().nth(3).unwrap(),
        );
    }
    #[test]
    fn eliminar_titulos_cbc() {
        super::verify::<wgesinformacionanticipada::EliminarTitulosCbc>(
            CASES.lines().nth(4).unwrap(),
        );
    }
    #[test]
    fn registrar_titulos_desconsolidador() {
        super::verify::<wgesinformacionanticipada::RegistrarTitulosDesconsolidador>(
            CASES.lines().nth(5).unwrap(),
        );
    }
    #[test]
    fn rectificar_titulos_desconsolidador() {
        super::verify::<wgesinformacionanticipada::RectificarTitulosDesconsolidador>(
            CASES.lines().nth(6).unwrap(),
        );
    }
    #[test]
    fn eliminar_titulos_desconsolidador() {
        super::verify::<wgesinformacionanticipada::EliminarTitulosDesconsolidador>(
            CASES.lines().nth(7).unwrap(),
        );
    }
    #[test]
    fn cerrar_viaje() {
        super::verify::<wgesinformacionanticipada::CerrarViaje>(CASES.lines().nth(8).unwrap());
    }
    #[test]
    fn registrar_pebo_mgc() {
        super::verify::<wgesinformacionanticipada::RegistrarPeboMgc>(CASES.lines().nth(9).unwrap());
    }
    #[test]
    fn eliminar_pebo_mgc() {
        super::verify::<wgesinformacionanticipada::EliminarPeboMgc>(CASES.lines().nth(10).unwrap());
    }
    #[test]
    fn dummy() {
        super::verify::<wgesinformacionanticipada::Dummy>(CASES.lines().nth(11).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wgesinformacionanticipada::Dummy {}).await;
    }
}
#[cfg(feature = "customs")]
mod wgesinv {
    use crate::services::wgesinv;
    const CASES: &str = include_str!("../tests/fixtures/wgesinv.tsv");
    #[test]
    fn aprobar_despacho() {
        super::verify::<wgesinv::AprobarDespacho>(CASES.lines().next().unwrap());
    }
    #[test]
    fn denegar_despacho() {
        super::verify::<wgesinv::DenegarDespacho>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn asignar_estado_vucea() {
        super::verify::<wgesinv::AsignarEstadoVucea>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn consulta_vucea_pendientes() {
        super::verify::<wgesinv::ConsultaVuceaPendientes>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn consulta_id_transaccion_despacho() {
        super::verify::<wgesinv::ConsultaIdTransaccionDespacho>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn consulta_despachos_pendientes() {
        super::verify::<wgesinv::ConsultaDespachosPendientes>(CASES.lines().nth(5).unwrap());
    }
    #[test]
    fn dummy() {
        super::verify::<wgesinv::Dummy>(CASES.lines().nth(6).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wgesinv::Dummy {}).await;
    }
}
#[cfg(feature = "customs")]
mod wgesprecintosdepfis {
    use crate::services::wgesprecintosdepfis;
    const CASES: &str = include_str!("../tests/fixtures/wgesprecintosdepfis.tsv");
    #[test]
    fn consultar_precintos_pendientes() {
        super::verify::<wgesprecintosdepfis::ConsultarPrecintosPendientes>(
            CASES.lines().next().unwrap(),
        );
    }
    #[test]
    fn iniciar_monitoreo() {
        super::verify::<wgesprecintosdepfis::IniciarMonitoreo>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn terminar_monitoreo() {
        super::verify::<wgesprecintosdepfis::TerminarMonitoreo>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn informar_estado_precintos() {
        super::verify::<wgesprecintosdepfis::InformarEstadoPrecintos>(
            CASES.lines().nth(3).unwrap(),
        );
    }
    #[test]
    fn consultar_precintos() {
        super::verify::<wgesprecintosdepfis::ConsultarPrecintos>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn novedad_precinto() {
        super::verify::<wgesprecintosdepfis::NovedadPrecinto>(CASES.lines().nth(5).unwrap());
    }
    #[test]
    fn consulta_cema_padron() {
        super::verify::<wgesprecintosdepfis::ConsultaCemaPadron>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn dummy() {
        super::verify::<wgesprecintosdepfis::Dummy>(CASES.lines().nth(7).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wgesprecintosdepfis::Dummy {}).await;
    }
}
#[cfg(feature = "customs")]
mod wgestabref {
    use crate::services::wgestabref;
    const CASES: &str = include_str!("../tests/fixtures/wgestabref.tsv");
    #[test]
    fn lista_descripcion() {
        super::verify::<wgestabref::ListaDescripcion>(CASES.lines().next().unwrap());
    }
    #[test]
    fn lista_vigencias() {
        super::verify::<wgestabref::ListaVigencias>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn documentos_vigentes() {
        super::verify::<wgestabref::DocumentosVigentes>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn lista_paises_aduanas() {
        super::verify::<wgestabref::ListaPaisesAduanas>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn lista_empresas() {
        super::verify::<wgestabref::ListaEmpresas>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn lista_arancel() {
        super::verify::<wgestabref::ListaArancel>(CASES.lines().nth(5).unwrap());
    }
    #[test]
    fn lista_lugares_operativos() {
        super::verify::<wgestabref::ListaLugaresOperativos>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn lista_tablas_referencia() {
        super::verify::<wgestabref::ListaTablasReferencia>(CASES.lines().nth(7).unwrap());
    }
    #[test]
    fn lista_tablas_referencia_servicio() {
        super::verify::<wgestabref::ListaTablasReferenciaServicio>(CASES.lines().nth(8).unwrap());
    }
    #[test]
    fn lista_descripcion_decodificacion() {
        super::verify::<wgestabref::ListaDescripcionDecodificacion>(CASES.lines().nth(9).unwrap());
    }
    #[test]
    fn lista_dato_complementario() {
        super::verify::<wgestabref::ListaDatoComplementario>(CASES.lines().nth(10).unwrap());
    }
    #[test]
    fn consultar_fecha_ult_act() {
        super::verify::<wgestabref::ConsultarFechaUltAct>(CASES.lines().nth(11).unwrap());
    }
    #[test]
    fn dummy() {
        super::verify::<wgestabref::Dummy>(CASES.lines().nth(12).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wgestabref::Dummy {}).await;
    }
}
#[cfg(feature = "customs")]
mod wgestiendaslibres {
    use crate::services::wgestiendaslibres;
    const CASES: &str = include_str!("../tests/fixtures/wgestiendaslibres.tsv");
    #[test]
    fn ingresar_mercaderia() {
        super::verify::<wgestiendaslibres::IngresarMercaderia>(CASES.lines().next().unwrap());
    }
    #[test]
    fn venta_mercaderia() {
        super::verify::<wgestiendaslibres::VentaMercaderia>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn trasladar_mercaderia() {
        super::verify::<wgestiendaslibres::TrasladarMercaderia>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn destruir_mercaderia() {
        super::verify::<wgestiendaslibres::DestruirMercaderia>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn devolver_mercaderia() {
        super::verify::<wgestiendaslibres::DevolverMercaderia>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn registrar_nota_debito_credito() {
        super::verify::<wgestiendaslibres::RegistrarNotaDebitoCredito>(
            CASES.lines().nth(5).unwrap(),
        );
    }
    #[test]
    fn armar_pack() {
        super::verify::<wgestiendaslibres::ArmarPack>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn desarmar_pack() {
        super::verify::<wgestiendaslibres::DesarmarPack>(CASES.lines().nth(7).unwrap());
    }
    #[test]
    fn cambiar_codigo_producto() {
        super::verify::<wgestiendaslibres::CambiarCodigoProducto>(CASES.lines().nth(8).unwrap());
    }
    #[test]
    fn registrar_justificacion_dife() {
        super::verify::<wgestiendaslibres::RegistrarJustificacionDife>(
            CASES.lines().nth(9).unwrap(),
        );
    }
    #[test]
    fn consultar_stock() {
        super::verify::<wgestiendaslibres::ConsultarStock>(CASES.lines().nth(10).unwrap());
    }
    #[test]
    fn consultar_movimientos() {
        super::verify::<wgestiendaslibres::ConsultarMovimientos>(CASES.lines().nth(11).unwrap());
    }
    #[test]
    fn get_movimiento() {
        super::verify::<wgestiendaslibres::GetMovimiento>(CASES.lines().nth(12).unwrap());
    }
    #[test]
    fn consultar_pack() {
        super::verify::<wgestiendaslibres::ConsultarPack>(CASES.lines().nth(13).unwrap());
    }
    #[test]
    fn consultar_dife() {
        super::verify::<wgestiendaslibres::ConsultarDife>(CASES.lines().nth(14).unwrap());
    }
    #[test]
    fn salida_particular() {
        super::verify::<wgestiendaslibres::SalidaParticular>(CASES.lines().nth(15).unwrap());
    }
    #[test]
    fn dummy() {
        super::verify::<wgestiendaslibres::Dummy>(CASES.lines().nth(16).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wgestiendaslibres::Dummy {}).await;
    }
}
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
#[cfg(feature = "tax")]
mod wsagr {
    use crate::services::wsagr;
    const CASES: &str = include_str!("../tests/fixtures/wsagr.tsv");
    #[test]
    fn consulta() {
        super::verify::<wsagr::Consulta>(CASES.lines().next().unwrap());
    }
    #[test]
    fn consulta_historica() {
        super::verify::<wsagr::ConsultaHistorica>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn consulta_rectificada() {
        super::verify::<wsagr::ConsultaRectificada>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn consulta_cond_ret() {
        super::verify::<wsagr::ConsultaCondRet>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn consulta_cod_resp() {
        super::verify::<wsagr::ConsultaCodResp>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn consulta_cant_cuit() {
        super::verify::<wsagr::ConsultaCantCuit>(CASES.lines().nth(5).unwrap());
    }
    #[test]
    fn consulta_obs() {
        super::verify::<wsagr::ConsultaObs>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn dummy() {
        super::verify::<wsagr::Dummy>(CASES.lines().nth(7).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wsagr::Dummy {}).await;
    }
}
#[cfg(feature = "tax")]
mod wsapoc {
    use crate::services::wsapoc;
    const CASES: &str = include_str!("../tests/fixtures/wsapoc.tsv");
    #[test]
    fn dummy() {
        super::verify::<wsapoc::Dummy>(CASES.lines().next().unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wsapoc::Dummy {}).await;
    }
    #[test]
    fn get_all() {
        super::verify::<wsapoc::GetAll>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn get_publicacion_apoc() {
        super::verify::<wsapoc::GetPublicacionApoc>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn get_all_by_publicacion() {
        super::verify::<wsapoc::GetAllByPublicacion>(CASES.lines().nth(3).unwrap());
    }
}
#[cfg(feature = "invoicing")]
mod wsbfe {
    use crate::services::wsbfe;
    const CASES: &str = include_str!("../tests/fixtures/wsbfe.tsv");
    #[test]
    fn bfe_get_param_condicion_iva_receptor() {
        super::verify::<wsbfe::BfeGetParamCondicionIvaReceptor>(CASES.lines().next().unwrap());
    }
    #[test]
    fn bfe_authorize() {
        super::verify::<wsbfe::BfeAuthorize>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn bfe_get_cmp() {
        super::verify::<wsbfe::BfeGetCmp>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn bfe_get_param_tipo_doc() {
        super::verify::<wsbfe::BfeGetParamTipoDoc>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn bfe_get_param_tipo_iva() {
        super::verify::<wsbfe::BfeGetParamTipoIva>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn bfe_get_param_zonas() {
        super::verify::<wsbfe::BfeGetParamZonas>(CASES.lines().nth(5).unwrap());
    }
    #[test]
    fn bfe_get_param_tipo_cbte() {
        super::verify::<wsbfe::BfeGetParamTipoCbte>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn bfe_get_param_u_med() {
        super::verify::<wsbfe::BfeGetParamUMed>(CASES.lines().nth(7).unwrap());
    }
    #[test]
    fn bfe_get_param_ncm() {
        super::verify::<wsbfe::BfeGetParamNcm>(CASES.lines().nth(8).unwrap());
    }
    #[test]
    fn bfe_get_param_mon() {
        super::verify::<wsbfe::BfeGetParamMon>(CASES.lines().nth(9).unwrap());
    }
    #[test]
    fn bfe_get_last_cmp() {
        super::verify::<wsbfe::BfeGetLastCmp>(CASES.lines().nth(10).unwrap());
    }
    #[test]
    fn bfe_dummy() {
        super::verify::<wsbfe::BfeDummy>(CASES.lines().nth(11).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wsbfe::BfeDummy {}).await;
    }
    #[test]
    fn bfe_get_last_id() {
        super::verify::<wsbfe::BfeGetLastId>(CASES.lines().nth(12).unwrap());
    }
    #[test]
    fn bfe_get_cotizacion() {
        super::verify::<wsbfe::BfeGetCotizacion>(CASES.lines().nth(13).unwrap());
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
#[cfg(feature = "tax")]
mod wsccomu {
    use crate::services::wsccomu;
    const CASES: &str = include_str!("../tests/fixtures/wsccomu.tsv");
    #[test]
    fn consultar_comunicaciones() {
        super::verify::<wsccomu::ConsultarComunicaciones>(CASES.lines().next().unwrap());
    }
    #[test]
    fn consultar_sistemas_publicadores() {
        super::verify::<wsccomu::ConsultarSistemasPublicadores>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn dummy() {
        super::verify::<wsccomu::Dummy>(CASES.lines().nth(2).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wsccomu::Dummy {}).await;
    }
    #[test]
    fn consumir_comunicacion() {
        super::verify::<wsccomu::ConsumirComunicacion>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn consultar_estados() {
        super::verify::<wsccomu::ConsultarEstados>(CASES.lines().nth(4).unwrap());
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
#[cfg(feature = "tax")]
mod wscec {
    use crate::services::wscec;
    const CASES: &str = include_str!("../tests/fixtures/wscec.tsv");
    #[test]
    fn dummy() {
        super::verify::<wscec::Dummy>(CASES.lines().next().unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wscec::Dummy {}).await;
    }
    #[test]
    fn obtener_consultas() {
        super::verify::<wscec::ObtenerConsultas>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn consultar_comprobantes_expo_inscripcion() {
        super::verify::<wscec::ConsultarComprobantesExpoInscripcion>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn consultar_comprobantes_expo_periodo() {
        super::verify::<wscec::ConsultarComprobantesExpoPeriodo>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn consultar_comprobantes_expo_codigo_consulta() {
        super::verify::<wscec::ConsultarComprobantesExpoCodigoConsulta>(
            CASES.lines().nth(4).unwrap(),
        );
    }
}
#[cfg(feature = "agriculture")]
mod wscpe {
    use crate::services::wscpe;
    const CASES: &str = include_str!("../tests/fixtures/wscpe.tsv");
    #[test]
    fn dummy() {
        super::verify::<wscpe::Dummy>(CASES.lines().next().unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wscpe::Dummy {}).await;
    }
    #[test]
    fn consultar_provincias() {
        super::verify::<wscpe::ConsultarProvincias>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn consultar_categorias_semillas() {
        super::verify::<wscpe::ConsultarCategoriasSemillas>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn consultar_variedades_semillas() {
        super::verify::<wscpe::ConsultarVariedadesSemillas>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn consultar_cpedg_pendiente_activacion() {
        super::verify::<wscpe::ConsultarCpedgPendienteActivacion>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn consultar_cpe_emitidas_destino_dg_pendientes_activacion() {
        super::verify::<wscpe::ConsultarCpeEmitidasDestinoDgPendientesActivacion>(
            CASES.lines().nth(5).unwrap(),
        );
    }
    #[test]
    fn consultar_tipos_embalaje() {
        super::verify::<wscpe::ConsultarTiposEmbalaje>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn consultar_unidades_medida() {
        super::verify::<wscpe::ConsultarUnidadesMedida>(CASES.lines().nth(7).unwrap());
    }
    #[test]
    fn consultar_derivados_granarios() {
        super::verify::<wscpe::ConsultarDerivadosGranarios>(CASES.lines().nth(8).unwrap());
    }
    #[test]
    fn consultar_localidades_por_provincia() {
        super::verify::<wscpe::ConsultarLocalidadesPorProvincia>(CASES.lines().nth(9).unwrap());
    }
    #[test]
    fn consultar_domicilios_por_cuit() {
        super::verify::<wscpe::ConsultarDomiciliosPorCuit>(CASES.lines().nth(10).unwrap());
    }
    #[test]
    fn consultar_localidades_productor() {
        super::verify::<wscpe::ConsultarLocalidadesProductor>(CASES.lines().nth(11).unwrap());
    }
    #[test]
    fn consultar_tipos_grano() {
        super::verify::<wscpe::ConsultarTiposGrano>(CASES.lines().nth(12).unwrap());
    }
    #[test]
    fn consultar_ult_nro_orden() {
        super::verify::<wscpe::ConsultarUltNroOrden>(CASES.lines().nth(13).unwrap());
    }
    #[test]
    fn informar_contingencia() {
        super::verify::<wscpe::InformarContingencia>(CASES.lines().nth(14).unwrap());
    }
    #[test]
    fn informar_contingencia_emision_destino_dg() {
        super::verify::<wscpe::InformarContingenciaEmisionDestinoDg>(
            CASES.lines().nth(15).unwrap(),
        );
    }
    #[test]
    fn anular_cpe() {
        super::verify::<wscpe::AnularCpe>(CASES.lines().nth(16).unwrap());
    }
    #[test]
    fn anular_cpe_emision_destino_dg() {
        super::verify::<wscpe::AnularCpeEmisionDestinoDg>(CASES.lines().nth(17).unwrap());
    }
    #[test]
    fn confirmar_arribo_cpe() {
        super::verify::<wscpe::ConfirmarArriboCpe>(CASES.lines().nth(18).unwrap());
    }
    #[test]
    fn rechazo_cpe() {
        super::verify::<wscpe::RechazoCpe>(CASES.lines().nth(19).unwrap());
    }
    #[test]
    fn descargado_destino_cpe() {
        super::verify::<wscpe::DescargadoDestinoCpe>(CASES.lines().nth(20).unwrap());
    }
    #[test]
    fn descargado_destino_cpe_emision_destino_dg() {
        super::verify::<wscpe::DescargadoDestinoCpeEmisionDestinoDg>(
            CASES.lines().nth(21).unwrap(),
        );
    }
    #[test]
    fn aceptar_emision_dg() {
        super::verify::<wscpe::AceptarEmisionDg>(CASES.lines().nth(22).unwrap());
    }
    #[test]
    fn rechazar_emision_dg() {
        super::verify::<wscpe::RechazarEmisionDg>(CASES.lines().nth(23).unwrap());
    }
    #[test]
    fn aceptar_emision_destino_dg() {
        super::verify::<wscpe::AceptarEmisionDestinoDg>(CASES.lines().nth(24).unwrap());
    }
    #[test]
    fn rechazar_emision_destino_dg() {
        super::verify::<wscpe::RechazarEmisionDestinoDg>(CASES.lines().nth(25).unwrap());
    }
    #[test]
    fn consultar_cpe_por_destino() {
        super::verify::<wscpe::ConsultarCpePorDestino>(CASES.lines().nth(26).unwrap());
    }
    #[test]
    fn consultar_cpep_pendientes_de_resolucion() {
        super::verify::<wscpe::ConsultarCpepPendientesDeResolucion>(CASES.lines().nth(27).unwrap());
    }
    #[test]
    fn cerrar_contingencia_cpe() {
        super::verify::<wscpe::CerrarContingenciaCpe>(CASES.lines().nth(28).unwrap());
    }
    #[test]
    fn cerrar_contingencia_cpe_emision_destino_dg() {
        super::verify::<wscpe::CerrarContingenciaCpeEmisionDestinoDg>(
            CASES.lines().nth(29).unwrap(),
        );
    }
    #[test]
    fn consultar_plantas() {
        super::verify::<wscpe::ConsultarPlantas>(CASES.lines().nth(30).unwrap());
    }
    #[test]
    fn consultar_plantas_dg() {
        super::verify::<wscpe::ConsultarPlantasDg>(CASES.lines().nth(31).unwrap());
    }
    #[test]
    fn autorizar_cpe_ferroviaria() {
        super::verify::<wscpe::AutorizarCpeFerroviaria>(CASES.lines().nth(32).unwrap());
    }
    #[test]
    fn autorizar_cpe_ferroviaria_dg() {
        super::verify::<wscpe::AutorizarCpeFerroviariaDg>(CASES.lines().nth(33).unwrap());
    }
    #[test]
    fn consultar_cpe_ferroviaria() {
        super::verify::<wscpe::ConsultarCpeFerroviaria>(CASES.lines().nth(34).unwrap());
    }
    #[test]
    fn consultar_cpe_ferroviaria_dg() {
        super::verify::<wscpe::ConsultarCpeFerroviariaDg>(CASES.lines().nth(35).unwrap());
    }
    #[test]
    fn consultar_cpe_automotor_dg() {
        super::verify::<wscpe::ConsultarCpeAutomotorDg>(CASES.lines().nth(36).unwrap());
    }
    #[test]
    fn consultar_cpe_emision_destino_dg() {
        super::verify::<wscpe::ConsultarCpeEmisionDestinoDg>(CASES.lines().nth(37).unwrap());
    }
    #[test]
    fn consultar_cpe_ductos() {
        super::verify::<wscpe::ConsultarCpeDuctos>(CASES.lines().nth(38).unwrap());
    }
    #[test]
    fn nuevo_destino_destinatario_cpe_ferroviaria() {
        super::verify::<wscpe::NuevoDestinoDestinatarioCpeFerroviaria>(
            CASES.lines().nth(39).unwrap(),
        );
    }
    #[test]
    fn nuevo_destino_destinatario_cpe_ferroviaria_dg() {
        super::verify::<wscpe::NuevoDestinoDestinatarioCpeFerroviariaDg>(
            CASES.lines().nth(40).unwrap(),
        );
    }
    #[test]
    fn nuevo_destino_destinatario_cpe_automotor_dg() {
        super::verify::<wscpe::NuevoDestinoDestinatarioCpeAutomotorDg>(
            CASES.lines().nth(41).unwrap(),
        );
    }
    #[test]
    fn nuevo_destino_destinatario_cpe_emision_destino_dg() {
        super::verify::<wscpe::NuevoDestinoDestinatarioCpeEmisionDestinoDg>(
            CASES.lines().nth(42).unwrap(),
        );
    }
    #[test]
    fn regreso_origen_cpe_ferroviaria() {
        super::verify::<wscpe::RegresoOrigenCpeFerroviaria>(CASES.lines().nth(43).unwrap());
    }
    #[test]
    fn desvio_cpe_ferroviaria() {
        super::verify::<wscpe::DesvioCpeFerroviaria>(CASES.lines().nth(44).unwrap());
    }
    #[test]
    fn desvio_cpe_ferroviaria_dg() {
        super::verify::<wscpe::DesvioCpeFerroviariaDg>(CASES.lines().nth(45).unwrap());
    }
    #[test]
    fn desvio_cpe_automotor_dg() {
        super::verify::<wscpe::DesvioCpeAutomotorDg>(CASES.lines().nth(46).unwrap());
    }
    #[test]
    fn confirmacion_definitiva_cpe_ferroviaria() {
        super::verify::<wscpe::ConfirmacionDefinitivaCpeFerroviaria>(
            CASES.lines().nth(47).unwrap(),
        );
    }
    #[test]
    fn confirmacion_definitiva_cpe_ferroviaria_dg() {
        super::verify::<wscpe::ConfirmacionDefinitivaCpeFerroviariaDg>(
            CASES.lines().nth(48).unwrap(),
        );
    }
    #[test]
    fn confirmacion_definitiva_cpe_automotor_dg() {
        super::verify::<wscpe::ConfirmacionDefinitivaCpeAutomotorDg>(
            CASES.lines().nth(49).unwrap(),
        );
    }
    #[test]
    fn confirmacion_definitiva_cpe_ductos_dg() {
        super::verify::<wscpe::ConfirmacionDefinitivaCpeDuctosDg>(CASES.lines().nth(50).unwrap());
    }
    #[test]
    fn consulta_cpe_ferroviaria_por_nro_operativo() {
        super::verify::<wscpe::ConsultaCpeFerroviariaPorNroOperativo>(
            CASES.lines().nth(51).unwrap(),
        );
    }
    #[test]
    fn editar_cpe_ferroviaria() {
        super::verify::<wscpe::EditarCpeFerroviaria>(CASES.lines().nth(52).unwrap());
    }
    #[test]
    fn editar_cpedg_ferroviaria() {
        super::verify::<wscpe::EditarCpedgFerroviaria>(CASES.lines().nth(53).unwrap());
    }
    #[test]
    fn editar_cpedg_automotor() {
        super::verify::<wscpe::EditarCpedgAutomotor>(CASES.lines().nth(54).unwrap());
    }
    #[test]
    fn editar_cpedg_ductos() {
        super::verify::<wscpe::EditarCpedgDuctos>(CASES.lines().nth(55).unwrap());
    }
    #[test]
    fn editar_cpe_confirmada_ferroviaria() {
        super::verify::<wscpe::EditarCpeConfirmadaFerroviaria>(CASES.lines().nth(56).unwrap());
    }
    #[test]
    fn autorizar_cpe_automotor() {
        super::verify::<wscpe::AutorizarCpeAutomotor>(CASES.lines().nth(57).unwrap());
    }
    #[test]
    fn autorizar_cpe_automotor_dg() {
        super::verify::<wscpe::AutorizarCpeAutomotorDg>(CASES.lines().nth(58).unwrap());
    }
    #[test]
    fn autorizar_cpe_ductos_dg() {
        super::verify::<wscpe::AutorizarCpeDuctosDg>(CASES.lines().nth(59).unwrap());
    }
    #[test]
    fn autorizar_cpe_emision_destino_dg() {
        super::verify::<wscpe::AutorizarCpeEmisionDestinoDg>(CASES.lines().nth(60).unwrap());
    }
    #[test]
    fn consultar_cpe_automotor() {
        super::verify::<wscpe::ConsultarCpeAutomotor>(CASES.lines().nth(61).unwrap());
    }
    #[test]
    fn nuevo_destino_destinatario_cpe_automotor() {
        super::verify::<wscpe::NuevoDestinoDestinatarioCpeAutomotor>(
            CASES.lines().nth(62).unwrap(),
        );
    }
    #[test]
    fn regreso_origen_cpe_automotor() {
        super::verify::<wscpe::RegresoOrigenCpeAutomotor>(CASES.lines().nth(63).unwrap());
    }
    #[test]
    fn regreso_origen_cpe_automotor_dg() {
        super::verify::<wscpe::RegresoOrigenCpeAutomotorDg>(CASES.lines().nth(64).unwrap());
    }
    #[test]
    fn regreso_origen_cpe_ferroviaria_dg() {
        super::verify::<wscpe::RegresoOrigenCpeFerroviariaDg>(CASES.lines().nth(65).unwrap());
    }
    #[test]
    fn regreso_origen_cpe_emision_destino_dg() {
        super::verify::<wscpe::RegresoOrigenCpeEmisionDestinoDg>(CASES.lines().nth(66).unwrap());
    }
    #[test]
    fn desvio_cpe_automotor() {
        super::verify::<wscpe::DesvioCpeAutomotor>(CASES.lines().nth(67).unwrap());
    }
    #[test]
    fn confirmacion_definitiva_cpe_automotor() {
        super::verify::<wscpe::ConfirmacionDefinitivaCpeAutomotor>(CASES.lines().nth(68).unwrap());
    }
    #[test]
    fn editar_cpe_automotor() {
        super::verify::<wscpe::EditarCpeAutomotor>(CASES.lines().nth(69).unwrap());
    }
    #[test]
    fn editar_cpe_confirmada_automotor() {
        super::verify::<wscpe::EditarCpeConfirmadaAutomotor>(CASES.lines().nth(70).unwrap());
    }
    #[test]
    fn editar_cpedg_confirmada_automotor() {
        super::verify::<wscpe::EditarCpedgConfirmadaAutomotor>(CASES.lines().nth(71).unwrap());
    }
    #[test]
    fn editar_cpedg_confirmada_ferroviaria() {
        super::verify::<wscpe::EditarCpedgConfirmadaFerroviaria>(CASES.lines().nth(72).unwrap());
    }
    #[test]
    fn editar_cpe_confirmada_ductos() {
        super::verify::<wscpe::EditarCpeConfirmadaDuctos>(CASES.lines().nth(73).unwrap());
    }
    #[test]
    fn consultar_renspa() {
        super::verify::<wscpe::ConsultarRenspa>(CASES.lines().nth(74).unwrap());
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
#[cfg(feature = "tax")]
mod wscta {
    use crate::services::wscta;
    const CASES: &str = include_str!("../tests/fixtures/wscta.tsv");
    #[test]
    fn dummy() {
        super::verify::<wscta::Dummy>(CASES.lines().next().unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wscta::Dummy {}).await;
    }
    #[test]
    fn get_certificado_pdf() {
        super::verify::<wscta::GetCertificadoPdf>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn rechazar_certificado() {
        super::verify::<wscta::RechazarCertificado>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn aprobar_certificado() {
        super::verify::<wscta::AprobarCertificado>(CASES.lines().nth(3).unwrap());
    }
}
#[cfg(feature = "tax")]
mod wsddjj {
    use crate::services::wsddjj;
    const CASES: &str = include_str!("../tests/fixtures/wsddjj.tsv");
    #[test]
    fn upload() {
        super::verify::<wsddjj::Upload>(CASES.lines().next().unwrap());
    }
    #[test]
    fn dummy() {
        super::verify::<wsddjj::Dummy>(CASES.lines().nth(1).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wsddjj::Dummy {}).await;
    }
    #[test]
    fn consulta() {
        super::verify::<wsddjj::Consulta>(CASES.lines().nth(2).unwrap());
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
#[cfg(feature = "tax")]
mod wsicdb {
    use crate::services::wsicdb;
    const CASES: &str = include_str!("../tests/fixtures/wsicdb.tsv");
    #[test]
    fn dummy() {
        super::verify::<wsicdb::Dummy>(CASES.lines().next().unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wsicdb::Dummy {}).await;
    }
    #[test]
    fn consultar_novedades_por_fecha() {
        super::verify::<wsicdb::ConsultarNovedadesPorFecha>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn consultar_estado_cuenta_por_fecha() {
        super::verify::<wsicdb::ConsultarEstadoCuentaPorFecha>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn consultar_beneficios() {
        super::verify::<wsicdb::ConsultarBeneficios>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn consultar_estados() {
        super::verify::<wsicdb::ConsultarEstados>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn consultar_ente_exento_ley25413() {
        super::verify::<wsicdb::ConsultarEnteExentoLey25413>(CASES.lines().nth(5).unwrap());
    }
    #[test]
    fn consultar_inscriptos_registro() {
        super::verify::<wsicdb::ConsultarInscriptosRegistro>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn consultar_entes_exentos_ley25413() {
        super::verify::<wsicdb::ConsultarEntesExentosLey25413>(CASES.lines().nth(7).unwrap());
    }
}
#[cfg(feature = "agriculture")]
mod wslca {
    use crate::services::wslca;
    const CASES: &str = include_str!("../tests/fixtures/wslca.tsv");
    #[test]
    fn dummy() {
        super::verify::<wslca::Dummy>(CASES.lines().next().unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wslca::Dummy {}).await;
    }
    #[test]
    fn consultar_provincias() {
        super::verify::<wslca::ConsultarProvincias>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn consultar_localidades_por_provincia() {
        super::verify::<wslca::ConsultarLocalidadesPorProvincia>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn consultar_puntos_venta() {
        super::verify::<wslca::ConsultarPuntosVenta>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn consultar_ultimo_nro_comprobante_por_pto_vta() {
        super::verify::<wslca::ConsultarUltimoNroComprobantePorPtoVta>(
            CASES.lines().nth(4).unwrap(),
        );
    }
    #[test]
    fn consultar_tipos_comprobante() {
        super::verify::<wslca::ConsultarTiposComprobante>(CASES.lines().nth(5).unwrap());
    }
    #[test]
    fn consultar_condiciones_venta() {
        super::verify::<wslca::ConsultarCondicionesVenta>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn consultar_medios_pago() {
        super::verify::<wslca::ConsultarMediosPago>(CASES.lines().nth(7).unwrap());
    }
    #[test]
    fn consultar_otros_conceptos() {
        super::verify::<wslca::ConsultarOtrosConceptos>(CASES.lines().nth(8).unwrap());
    }
    #[test]
    fn consultar_tributos() {
        super::verify::<wslca::ConsultarTributos>(CASES.lines().nth(9).unwrap());
    }
    #[test]
    fn generar_liquidacion() {
        super::verify::<wslca::GenerarLiquidacion>(CASES.lines().nth(10).unwrap());
    }
    #[test]
    fn consultar_liquidacion_por_nro_comprobante() {
        super::verify::<wslca::ConsultarLiquidacionPorNroComprobante>(
            CASES.lines().nth(11).unwrap(),
        );
    }
    #[test]
    fn generar_ajuste_precio() {
        super::verify::<wslca::GenerarAjustePrecio>(CASES.lines().nth(12).unwrap());
    }
    #[test]
    fn generar_ajuste_fisico() {
        super::verify::<wslca::GenerarAjusteFisico>(CASES.lines().nth(13).unwrap());
    }
}
#[cfg(feature = "agriculture")]
mod wslpg {
    use crate::services::wslpg;
    const CASES: &str = include_str!("../tests/fixtures/wslpg.tsv");
    #[test]
    fn dummy() {
        super::verify::<wslpg::Dummy>(CASES.lines().next().unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wslpg::Dummy {}).await;
    }
    #[test]
    fn liquidacion_autorizar() {
        super::verify::<wslpg::LiquidacionAutorizar>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn provincias_consultar() {
        super::verify::<wslpg::ProvinciasConsultar>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn localidad_x_provincia_consultar() {
        super::verify::<wslpg::LocalidadXProvinciaConsultar>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn tipo_operacion_x_actividad_consultar() {
        super::verify::<wslpg::TipoOperacionXActividadConsultar>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn puerto_consultar() {
        super::verify::<wslpg::PuertoConsultar>(CASES.lines().nth(5).unwrap());
    }
    #[test]
    fn tipo_actividad_consultar() {
        super::verify::<wslpg::TipoActividadConsultar>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn tipo_actividad_representado_consultar() {
        super::verify::<wslpg::TipoActividadRepresentadoConsultar>(CASES.lines().nth(7).unwrap());
    }
    #[test]
    fn tipo_certificado_deposito_consultar() {
        super::verify::<wslpg::TipoCertificadoDepositoConsultar>(CASES.lines().nth(8).unwrap());
    }
    #[test]
    fn tipo_retencion_consultar() {
        super::verify::<wslpg::TipoRetencionConsultar>(CASES.lines().nth(9).unwrap());
    }
    #[test]
    fn tipo_deduccion_consultar() {
        super::verify::<wslpg::TipoDeduccionConsultar>(CASES.lines().nth(10).unwrap());
    }
    #[test]
    fn tipo_grano_consultar() {
        super::verify::<wslpg::TipoGranoConsultar>(CASES.lines().nth(11).unwrap());
    }
    #[test]
    fn codigo_grado_referencia_consultar() {
        super::verify::<wslpg::CodigoGradoReferenciaConsultar>(CASES.lines().nth(12).unwrap());
    }
    #[test]
    fn codigo_grado_entregado_x_tipo_grano_consultar() {
        super::verify::<wslpg::CodigoGradoEntregadoXTipoGranoConsultar>(
            CASES.lines().nth(13).unwrap(),
        );
    }
    #[test]
    fn campanias_consultar() {
        super::verify::<wslpg::CampaniasConsultar>(CASES.lines().nth(14).unwrap());
    }
    #[test]
    fn liquidacion_x_coe_consultar() {
        super::verify::<wslpg::LiquidacionXCoeConsultar>(CASES.lines().nth(15).unwrap());
    }
    #[test]
    fn liquidacion_x_nro_orden_consultar() {
        super::verify::<wslpg::LiquidacionXNroOrdenConsultar>(CASES.lines().nth(16).unwrap());
    }
    #[test]
    fn liquidacion_ultimo_nro_orden_consultar() {
        super::verify::<wslpg::LiquidacionUltimoNroOrdenConsultar>(CASES.lines().nth(17).unwrap());
    }
    #[test]
    fn liquidacion_anular() {
        super::verify::<wslpg::LiquidacionAnular>(CASES.lines().nth(18).unwrap());
    }
    #[test]
    fn liquidacion_ajustar_unificado() {
        super::verify::<wslpg::LiquidacionAjustarUnificado>(CASES.lines().nth(19).unwrap());
    }
    #[test]
    fn liquidacion_ajustar_contrato() {
        super::verify::<wslpg::LiquidacionAjustarContrato>(CASES.lines().nth(20).unwrap());
    }
    #[test]
    fn ajuste_x_coe_consultar() {
        super::verify::<wslpg::AjusteXCoeConsultar>(CASES.lines().nth(21).unwrap());
    }
    #[test]
    fn asociar_liquidacion_a_contrato() {
        super::verify::<wslpg::AsociarLiquidacionAContrato>(CASES.lines().nth(22).unwrap());
    }
    #[test]
    fn liquidacion_por_contrato_consultar() {
        super::verify::<wslpg::LiquidacionPorContratoConsultar>(CASES.lines().nth(23).unwrap());
    }
    #[test]
    fn ajuste_por_contrato_consultar() {
        super::verify::<wslpg::AjustePorContratoConsultar>(CASES.lines().nth(24).unwrap());
    }
    #[test]
    fn ajuste_x_nro_orden_consultar() {
        super::verify::<wslpg::AjusteXNroOrdenConsultar>(CASES.lines().nth(25).unwrap());
    }
    #[test]
    fn lsg_autorizar() {
        super::verify::<wslpg::LsgAutorizar>(CASES.lines().nth(26).unwrap());
    }
    #[test]
    fn lsg_consultar_x_coe() {
        super::verify::<wslpg::LsgConsultarXCoe>(CASES.lines().nth(27).unwrap());
    }
    #[test]
    fn lsg_consultar_x_nro_orden() {
        super::verify::<wslpg::LsgConsultarXNroOrden>(CASES.lines().nth(28).unwrap());
    }
    #[test]
    fn lsg_consultar_ultimo_nro_orden() {
        super::verify::<wslpg::LsgConsultarUltimoNroOrden>(CASES.lines().nth(29).unwrap());
    }
    #[test]
    fn lsg_anular() {
        super::verify::<wslpg::LsgAnular>(CASES.lines().nth(30).unwrap());
    }
    #[test]
    fn lsg_ajustar_x_coe() {
        super::verify::<wslpg::LsgAjustarXCoe>(CASES.lines().nth(31).unwrap());
    }
    #[test]
    fn lsg_ajustar_x_contrato() {
        super::verify::<wslpg::LsgAjustarXContrato>(CASES.lines().nth(32).unwrap());
    }
    #[test]
    fn lsg_asociar_a_contrato() {
        super::verify::<wslpg::LsgAsociarAContrato>(CASES.lines().nth(33).unwrap());
    }
    #[test]
    fn lsg_consultar_x_contrato() {
        super::verify::<wslpg::LsgConsultarXContrato>(CASES.lines().nth(34).unwrap());
    }
    #[test]
    fn cg_autorizar() {
        super::verify::<wslpg::CgAutorizar>(CASES.lines().nth(35).unwrap());
    }
    #[test]
    fn cg_buscar_ctg() {
        super::verify::<wslpg::CgBuscarCtg>(CASES.lines().nth(36).unwrap());
    }
    #[test]
    fn cg_buscar_cert_con_saldo_disponible() {
        super::verify::<wslpg::CgBuscarCertConSaldoDisponible>(CASES.lines().nth(37).unwrap());
    }
    #[test]
    fn cg_consultar_ultimo_nro_orden() {
        super::verify::<wslpg::CgConsultarUltimoNroOrden>(CASES.lines().nth(38).unwrap());
    }
    #[test]
    fn cg_solicitar_anulacion() {
        super::verify::<wslpg::CgSolicitarAnulacion>(CASES.lines().nth(39).unwrap());
    }
    #[test]
    fn cg_confirmar_anulacion() {
        super::verify::<wslpg::CgConfirmarAnulacion>(CASES.lines().nth(40).unwrap());
    }
    #[test]
    fn cg_consultar_x_coe() {
        super::verify::<wslpg::CgConsultarXCoe>(CASES.lines().nth(41).unwrap());
    }
    #[test]
    fn cg_consultar_x_nro_orden() {
        super::verify::<wslpg::CgConsultarXNroOrden>(CASES.lines().nth(42).unwrap());
    }
    #[test]
    fn cg_informar_calidad() {
        super::verify::<wslpg::CgInformarCalidad>(CASES.lines().nth(43).unwrap());
    }
    #[test]
    fn lpg_autorizar_anticipo() {
        super::verify::<wslpg::LpgAutorizarAnticipo>(CASES.lines().nth(44).unwrap());
    }
    #[test]
    fn lpg_cancelar_anticipo() {
        super::verify::<wslpg::LpgCancelarAnticipo>(CASES.lines().nth(45).unwrap());
    }
    #[test]
    fn lpg_anular_contra_documento() {
        super::verify::<wslpg::LpgAnularContraDocumento>(CASES.lines().nth(46).unwrap());
    }
    #[test]
    fn lsg_anular_contra_documento() {
        super::verify::<wslpg::LsgAnularContraDocumento>(CASES.lines().nth(47).unwrap());
    }
}
#[cfg(feature = "agriculture")]
mod wslsp {
    use crate::services::wslsp;
    const CASES: &str = include_str!("../tests/fixtures/wslsp.tsv");
    #[test]
    fn dummy() {
        super::verify::<wslsp::Dummy>(CASES.lines().next().unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wslsp::Dummy {}).await;
    }
    #[test]
    fn consultar_provincias() {
        super::verify::<wslsp::ConsultarProvincias>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn consultar_localidades_por_provincia() {
        super::verify::<wslsp::ConsultarLocalidadesPorProvincia>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn consultar_puntos_venta() {
        super::verify::<wslsp::ConsultarPuntosVenta>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn consultar_ultimo_nro_comprobante_por_pto_vta() {
        super::verify::<wslsp::ConsultarUltimoNroComprobantePorPtoVta>(
            CASES.lines().nth(4).unwrap(),
        );
    }
    #[test]
    fn consultar_operaciones() {
        super::verify::<wslsp::ConsultarOperaciones>(CASES.lines().nth(5).unwrap());
    }
    #[test]
    fn consultar_tipos_comprobante() {
        super::verify::<wslsp::ConsultarTiposComprobante>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn consultar_tipos_liquidacion() {
        super::verify::<wslsp::ConsultarTiposLiquidacion>(CASES.lines().nth(7).unwrap());
    }
    #[test]
    fn consultar_caracteres_participante() {
        super::verify::<wslsp::ConsultarCaracteresParticipante>(CASES.lines().nth(8).unwrap());
    }
    #[test]
    fn consultar_categorias() {
        super::verify::<wslsp::ConsultarCategorias>(CASES.lines().nth(9).unwrap());
    }
    #[test]
    fn consultar_categorias_por_motivo() {
        super::verify::<wslsp::ConsultarCategoriasPorMotivo>(CASES.lines().nth(10).unwrap());
    }
    #[test]
    fn consultar_motivos() {
        super::verify::<wslsp::ConsultarMotivos>(CASES.lines().nth(11).unwrap());
    }
    #[test]
    fn consultar_razas() {
        super::verify::<wslsp::ConsultarRazas>(CASES.lines().nth(12).unwrap());
    }
    #[test]
    fn consultar_cortes() {
        super::verify::<wslsp::ConsultarCortes>(CASES.lines().nth(13).unwrap());
    }
    #[test]
    fn consultar_gastos() {
        super::verify::<wslsp::ConsultarGastos>(CASES.lines().nth(14).unwrap());
    }
    #[test]
    fn consultar_tributos() {
        super::verify::<wslsp::ConsultarTributos>(CASES.lines().nth(15).unwrap());
    }
    #[test]
    fn generar_liquidacion() {
        super::verify::<wslsp::GenerarLiquidacion>(CASES.lines().nth(16).unwrap());
    }
    #[test]
    fn consultar_liquidacion_por_nro_comprobante() {
        super::verify::<wslsp::ConsultarLiquidacionPorNroComprobante>(
            CASES.lines().nth(17).unwrap(),
        );
    }
    #[test]
    fn generar_ajuste() {
        super::verify::<wslsp::GenerarAjuste>(CASES.lines().nth(18).unwrap());
    }
    #[test]
    fn consultar_conceptos_avicola() {
        super::verify::<wslsp::ConsultarConceptosAvicola>(CASES.lines().nth(19).unwrap());
    }
    #[test]
    fn generar_liquidacion_avicola() {
        super::verify::<wslsp::GenerarLiquidacionAvicola>(CASES.lines().nth(20).unwrap());
    }
    #[test]
    fn consultar_liquidacion_avicola_por_nro_comp() {
        super::verify::<wslsp::ConsultarLiquidacionAvicolaPorNroComp>(
            CASES.lines().nth(21).unwrap(),
        );
    }
    #[test]
    fn generar_ajuste_avicola() {
        super::verify::<wslsp::GenerarAjusteAvicola>(CASES.lines().nth(22).unwrap());
    }
}
#[cfg(feature = "agriculture")]
mod wsltv {
    use crate::services::wsltv;
    const CASES: &str = include_str!("../tests/fixtures/wsltv.tsv");
    #[test]
    fn dummy() {
        super::verify::<wsltv::Dummy>(CASES.lines().next().unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wsltv::Dummy {}).await;
    }
    #[test]
    fn consultar_provincias() {
        super::verify::<wsltv::ConsultarProvincias>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn consultar_puntos_ventas() {
        super::verify::<wsltv::ConsultarPuntosVentas>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn consultar_condiciones_venta() {
        super::verify::<wsltv::ConsultarCondicionesVenta>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn consultar_depositos_acopio() {
        super::verify::<wsltv::ConsultarDepositosAcopio>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn consultar_ultimo_comprobante_x_punto_venta() {
        super::verify::<wsltv::ConsultarUltimoComprobanteXPuntoVenta>(
            CASES.lines().nth(5).unwrap(),
        );
    }
    #[test]
    fn consultar_variedades_clases_tabaco() {
        super::verify::<wsltv::ConsultarVariedadesClasesTabaco>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn consultar_retenciones_tabacaleras() {
        super::verify::<wsltv::ConsultarRetencionesTabacaleras>(CASES.lines().nth(7).unwrap());
    }
    #[test]
    fn consultar_tributos() {
        super::verify::<wsltv::ConsultarTributos>(CASES.lines().nth(8).unwrap());
    }
    #[test]
    fn consultar_liquidacion_xcae() {
        super::verify::<wsltv::ConsultarLiquidacionXcae>(CASES.lines().nth(9).unwrap());
    }
    #[test]
    fn consultar_liquidacion_x_nro_comprobante() {
        super::verify::<wsltv::ConsultarLiquidacionXNroComprobante>(CASES.lines().nth(10).unwrap());
    }
    #[test]
    fn generar_liquidacion() {
        super::verify::<wsltv::GenerarLiquidacion>(CASES.lines().nth(11).unwrap());
    }
    #[test]
    fn ajustar_liquidacion() {
        super::verify::<wsltv::AjustarLiquidacion>(CASES.lines().nth(12).unwrap());
    }
    #[test]
    fn consultar_totales_de_clases_por_comprobantes_para_ajustar() {
        super::verify::<wsltv::ConsultarTotalesDeClasesPorComprobantesParaAjustar>(
            CASES.lines().nth(13).unwrap(),
        );
    }
    #[test]
    fn generar_ajuste_fisico() {
        super::verify::<wsltv::GenerarAjusteFisico>(CASES.lines().nth(14).unwrap());
    }
}
#[cfg(feature = "agriculture")]
mod wslum {
    use crate::services::wslum;
    const CASES: &str = include_str!("../tests/fixtures/wslum.tsv");
    #[test]
    fn dummy() {
        super::verify::<wslum::Dummy>(CASES.lines().next().unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wslum::Dummy {}).await;
    }
    #[test]
    fn consultar_provincias() {
        super::verify::<wslum::ConsultarProvincias>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn consultar_localidades_por_provincia() {
        super::verify::<wslum::ConsultarLocalidadesPorProvincia>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn generar_liquidacion() {
        super::verify::<wslum::GenerarLiquidacion>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn consultar_puntos_venta() {
        super::verify::<wslum::ConsultarPuntosVenta>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn consultar_bonificaciones_penalizaciones() {
        super::verify::<wslum::ConsultarBonificacionesPenalizaciones>(
            CASES.lines().nth(5).unwrap(),
        );
    }
    #[test]
    fn consultar_otros_impuestos() {
        super::verify::<wslum::ConsultarOtrosImpuestos>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn consultar_liquidacion_por_cae() {
        super::verify::<wslum::ConsultarLiquidacionPorCae>(CASES.lines().nth(7).unwrap());
    }
    #[test]
    fn consultar_liquidacion_por_nro_comprobante() {
        super::verify::<wslum::ConsultarLiquidacionPorNroComprobante>(
            CASES.lines().nth(8).unwrap(),
        );
    }
    #[test]
    fn consultar_ultimo_nro_comprobante_por_pto_vta() {
        super::verify::<wslum::ConsultarUltimoNroComprobantePorPtoVta>(
            CASES.lines().nth(9).unwrap(),
        );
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
#[cfg(feature = "agriculture")]
mod wsremazucar {
    use crate::services::wsremazucar;
    const CASES: &str = include_str!("../tests/fixtures/wsremazucar.tsv");
    #[test]
    fn dummy() {
        super::verify::<wsremazucar::Dummy>(CASES.lines().next().unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wsremazucar::Dummy {}).await;
    }
    #[test]
    fn generar_remito() {
        super::verify::<wsremazucar::GenerarRemito>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn emitir_remito() {
        super::verify::<wsremazucar::EmitirRemito>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn autorizar_remito_titular() {
        super::verify::<wsremazucar::AutorizarRemitoTitular>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn confirmar_recepcion_mercaderia() {
        super::verify::<wsremazucar::ConfirmarRecepcionMercaderia>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn modificar_conductor() {
        super::verify::<wsremazucar::ModificarConductor>(CASES.lines().nth(5).unwrap());
    }
    #[test]
    fn informar_contingencia() {
        super::verify::<wsremazucar::InformarContingencia>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn consultar_remito() {
        super::verify::<wsremazucar::ConsultarRemito>(CASES.lines().nth(7).unwrap());
    }
    #[test]
    fn consultar_tipos_comprobante() {
        super::verify::<wsremazucar::ConsultarTiposComprobante>(CASES.lines().nth(8).unwrap());
    }
    #[test]
    fn consultar_tipos_embalaje() {
        super::verify::<wsremazucar::ConsultarTiposEmbalaje>(CASES.lines().nth(9).unwrap());
    }
    #[test]
    fn consultar_codigos_domicilio() {
        super::verify::<wsremazucar::ConsultarCodigosDomicilio>(CASES.lines().nth(10).unwrap());
    }
    #[test]
    fn consultar_paises() {
        super::verify::<wsremazucar::ConsultarPaises>(CASES.lines().nth(11).unwrap());
    }
    #[test]
    fn consultar_puntos_emision() {
        super::verify::<wsremazucar::ConsultarPuntosEmision>(CASES.lines().nth(12).unwrap());
    }
    #[test]
    fn consultar_tipos_estado() {
        super::verify::<wsremazucar::ConsultarTiposEstado>(CASES.lines().nth(13).unwrap());
    }
    #[test]
    fn convalidar_emisor() {
        super::verify::<wsremazucar::ConvalidarEmisor>(CASES.lines().nth(14).unwrap());
    }
    #[test]
    fn consultar_unidades_medida() {
        super::verify::<wsremazucar::ConsultarUnidadesMedida>(CASES.lines().nth(15).unwrap());
    }
    #[test]
    fn consultar_tipos_mercaderia() {
        super::verify::<wsremazucar::ConsultarTiposMercaderia>(CASES.lines().nth(16).unwrap());
    }
    #[test]
    fn consultar_remitos_emisor() {
        super::verify::<wsremazucar::ConsultarRemitosEmisor>(CASES.lines().nth(17).unwrap());
    }
    #[test]
    fn consultar_remitos_titular() {
        super::verify::<wsremazucar::ConsultarRemitosTitular>(CASES.lines().nth(18).unwrap());
    }
    #[test]
    fn consultar_remitos_receptor() {
        super::verify::<wsremazucar::ConsultarRemitosReceptor>(CASES.lines().nth(19).unwrap());
    }
    #[test]
    fn consultar_tipos_contingencia() {
        super::verify::<wsremazucar::ConsultarTiposContingencia>(CASES.lines().nth(20).unwrap());
    }
    #[test]
    fn consultar_tipos_titular() {
        super::verify::<wsremazucar::ConsultarTiposTitular>(CASES.lines().nth(21).unwrap());
    }
    #[test]
    fn consultar_estados_remito() {
        super::verify::<wsremazucar::ConsultarEstadosRemito>(CASES.lines().nth(22).unwrap());
    }
    #[test]
    fn corregir_convalidacion_emisor() {
        super::verify::<wsremazucar::CorregirConvalidacionEmisor>(CASES.lines().nth(23).unwrap());
    }
    #[test]
    fn confirmar_exportacion_mercaderia() {
        super::verify::<wsremazucar::ConfirmarExportacionMercaderia>(
            CASES.lines().nth(24).unwrap(),
        );
    }
    #[test]
    fn consultar_aduanas() {
        super::verify::<wsremazucar::ConsultarAduanas>(CASES.lines().nth(25).unwrap());
    }
    #[test]
    fn consultar_redes_operativas_trenes() {
        super::verify::<wsremazucar::ConsultarRedesOperativasTrenes>(
            CASES.lines().nth(26).unwrap(),
        );
    }
}
#[cfg(feature = "agriculture")]
mod wsremcarne {
    use crate::services::wsremcarne;
    const CASES: &str = include_str!("../tests/fixtures/wsremcarne.tsv");
    #[test]
    fn dummy() {
        super::verify::<wsremcarne::Dummy>(CASES.lines().next().unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wsremcarne::Dummy {}).await;
    }
    #[test]
    fn generar_remito() {
        super::verify::<wsremcarne::GenerarRemito>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn autorizar_remito() {
        super::verify::<wsremcarne::AutorizarRemito>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn anular_remito() {
        super::verify::<wsremcarne::AnularRemito>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn emitir_remito() {
        super::verify::<wsremcarne::EmitirRemito>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn registrar_recepcion() {
        super::verify::<wsremcarne::RegistrarRecepcion>(CASES.lines().nth(5).unwrap());
    }
    #[test]
    fn modificar_viaje() {
        super::verify::<wsremcarne::ModificarViaje>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn informar_contingencia() {
        super::verify::<wsremcarne::InformarContingencia>(CASES.lines().nth(7).unwrap());
    }
    #[test]
    fn consultar_ultimo_remito_emitido() {
        super::verify::<wsremcarne::ConsultarUltimoRemitoEmitido>(CASES.lines().nth(8).unwrap());
    }
    #[test]
    fn consultar_remito() {
        super::verify::<wsremcarne::ConsultarRemito>(CASES.lines().nth(9).unwrap());
    }
    #[test]
    fn consultar_tipos_comprobante() {
        super::verify::<wsremcarne::ConsultarTiposComprobante>(CASES.lines().nth(10).unwrap());
    }
    #[test]
    fn consultar_tipos_estado() {
        super::verify::<wsremcarne::ConsultarTiposEstado>(CASES.lines().nth(11).unwrap());
    }
    #[test]
    fn consultar_tipos_categoria_receptor() {
        super::verify::<wsremcarne::ConsultarTiposCategoriaReceptor>(
            CASES.lines().nth(12).unwrap(),
        );
    }
    #[test]
    fn consultar_tipos_categoria_emisor() {
        super::verify::<wsremcarne::ConsultarTiposCategoriaEmisor>(CASES.lines().nth(13).unwrap());
    }
    #[test]
    fn consultar_tipos_contingencia() {
        super::verify::<wsremcarne::ConsultarTiposContingencia>(CASES.lines().nth(14).unwrap());
    }
    #[test]
    fn consultar_codigos_domicilio() {
        super::verify::<wsremcarne::ConsultarCodigosDomicilio>(CASES.lines().nth(15).unwrap());
    }
    #[test]
    fn consultar_puntos_emision() {
        super::verify::<wsremcarne::ConsultarPuntosEmision>(CASES.lines().nth(16).unwrap());
    }
    #[test]
    fn consultar_tipos_carne() {
        super::verify::<wsremcarne::ConsultarTiposCarne>(CASES.lines().nth(17).unwrap());
    }
    #[test]
    fn consultar_grupos_carne() {
        super::verify::<wsremcarne::ConsultarGruposCarne>(CASES.lines().nth(18).unwrap());
    }
    #[test]
    fn consultar_remitos_emisor() {
        super::verify::<wsremcarne::ConsultarRemitosEmisor>(CASES.lines().nth(19).unwrap());
    }
    #[test]
    fn consultar_remitos_autorizador() {
        super::verify::<wsremcarne::ConsultarRemitosAutorizador>(CASES.lines().nth(20).unwrap());
    }
    #[test]
    fn consultar_remitos_receptor() {
        super::verify::<wsremcarne::ConsultarRemitosReceptor>(CASES.lines().nth(21).unwrap());
    }
    #[test]
    fn consultar_estados_remito() {
        super::verify::<wsremcarne::ConsultarEstadosRemito>(CASES.lines().nth(22).unwrap());
    }
    #[test]
    fn generar_remito_rec_no_categ() {
        super::verify::<wsremcarne::GenerarRemitoRecNoCateg>(CASES.lines().nth(23).unwrap());
    }
    #[test]
    fn consultar_provincias() {
        super::verify::<wsremcarne::ConsultarProvincias>(CASES.lines().nth(24).unwrap());
    }
    #[test]
    fn generar_remito_rec_no_categ_importe() {
        super::verify::<wsremcarne::GenerarRemitoRecNoCategImporte>(CASES.lines().nth(25).unwrap());
    }
    #[test]
    fn generar_remito_importe() {
        super::verify::<wsremcarne::GenerarRemitoImporte>(CASES.lines().nth(26).unwrap());
    }
    #[test]
    fn consultar_remito_importe() {
        super::verify::<wsremcarne::ConsultarRemitoImporte>(CASES.lines().nth(27).unwrap());
    }
    #[test]
    fn consultar_receptores_validos() {
        super::verify::<wsremcarne::ConsultarReceptoresValidos>(CASES.lines().nth(28).unwrap());
    }
}
#[cfg(feature = "agriculture")]
mod wsremharina {
    use crate::services::wsremharina;
    const CASES: &str = include_str!("../tests/fixtures/wsremharina.tsv");
    #[test]
    fn dummy() {
        super::verify::<wsremharina::Dummy>(CASES.lines().next().unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wsremharina::Dummy {}).await;
    }
    #[test]
    fn generar_remito() {
        super::verify::<wsremharina::GenerarRemito>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn autorizar_remito() {
        super::verify::<wsremharina::AutorizarRemito>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn anular_remito() {
        super::verify::<wsremharina::AnularRemito>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn emitir_remito() {
        super::verify::<wsremharina::EmitirRemito>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn registrar_recepcion() {
        super::verify::<wsremharina::RegistrarRecepcion>(CASES.lines().nth(5).unwrap());
    }
    #[test]
    fn modificar_viaje() {
        super::verify::<wsremharina::ModificarViaje>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn informar_contingencia() {
        super::verify::<wsremharina::InformarContingencia>(CASES.lines().nth(7).unwrap());
    }
    #[test]
    fn consultar_ultimo_remito_emitido() {
        super::verify::<wsremharina::ConsultarUltimoRemitoEmitido>(CASES.lines().nth(8).unwrap());
    }
    #[test]
    fn consultar_remito() {
        super::verify::<wsremharina::ConsultarRemito>(CASES.lines().nth(9).unwrap());
    }
    #[test]
    fn consultar_tipos_comprobante() {
        super::verify::<wsremharina::ConsultarTiposComprobante>(CASES.lines().nth(10).unwrap());
    }
    #[test]
    fn consultar_tipos_estado() {
        super::verify::<wsremharina::ConsultarTiposEstado>(CASES.lines().nth(11).unwrap());
    }
    #[test]
    fn consultar_tipos_contingencia() {
        super::verify::<wsremharina::ConsultarTiposContingencia>(CASES.lines().nth(12).unwrap());
    }
    #[test]
    fn consultar_codigos_domicilio() {
        super::verify::<wsremharina::ConsultarCodigosDomicilio>(CASES.lines().nth(13).unwrap());
    }
    #[test]
    fn consultar_puntos_emision() {
        super::verify::<wsremharina::ConsultarPuntosEmision>(CASES.lines().nth(14).unwrap());
    }
    #[test]
    fn consultar_tipos_mercaderia() {
        super::verify::<wsremharina::ConsultarTiposMercaderia>(CASES.lines().nth(15).unwrap());
    }
    #[test]
    fn consultar_unidades_venta() {
        super::verify::<wsremharina::ConsultarUnidadesVenta>(CASES.lines().nth(16).unwrap());
    }
    #[test]
    fn consultar_tipos_embalaje() {
        super::verify::<wsremharina::ConsultarTiposEmbalaje>(CASES.lines().nth(17).unwrap());
    }
    #[test]
    fn consultar_remitos_emisor() {
        super::verify::<wsremharina::ConsultarRemitosEmisor>(CASES.lines().nth(18).unwrap());
    }
    #[test]
    fn consultar_remitos_autorizador() {
        super::verify::<wsremharina::ConsultarRemitosAutorizador>(CASES.lines().nth(19).unwrap());
    }
    #[test]
    fn consultar_remitos_receptor() {
        super::verify::<wsremharina::ConsultarRemitosReceptor>(CASES.lines().nth(20).unwrap());
    }
    #[test]
    fn consultar_estados_remito() {
        super::verify::<wsremharina::ConsultarEstadosRemito>(CASES.lines().nth(21).unwrap());
    }
    #[test]
    fn registrar_reingreso() {
        super::verify::<wsremharina::RegistrarReingreso>(CASES.lines().nth(22).unwrap());
    }
    #[test]
    fn registrar_redestino() {
        super::verify::<wsremharina::RegistrarRedestino>(CASES.lines().nth(23).unwrap());
    }
    #[test]
    fn consultar_paises() {
        super::verify::<wsremharina::ConsultarPaises>(CASES.lines().nth(24).unwrap());
    }
    #[test]
    fn consultar_aduanas() {
        super::verify::<wsremharina::ConsultarAduanas>(CASES.lines().nth(25).unwrap());
    }
    #[test]
    fn consultar_provincias() {
        super::verify::<wsremharina::ConsultarProvincias>(CASES.lines().nth(26).unwrap());
    }
    #[test]
    fn registrar_exportacion() {
        super::verify::<wsremharina::RegistrarExportacion>(CASES.lines().nth(27).unwrap());
    }
    #[test]
    fn consultar_receptores_validos() {
        super::verify::<wsremharina::ConsultarReceptoresValidos>(CASES.lines().nth(28).unwrap());
    }
}
#[cfg(feature = "tax")]
mod wsrgiva {
    use crate::services::wsrgiva;
    const CASES: &str = include_str!("../tests/fixtures/wsrgiva.tsv");
    #[test]
    fn dummy() {
        super::verify::<wsrgiva::Dummy>(CASES.lines().next().unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wsrgiva::Dummy {}).await;
    }
    #[test]
    fn consultar_constancia_por_lote_v2() {
        super::verify::<wsrgiva::ConsultarConstanciaPorLoteV2>(CASES.lines().nth(1).unwrap());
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
#[cfg(feature = "customs")]
mod wssv {
    use crate::services::wssv;
    const CASES: &str = include_str!("../tests/fixtures/wssv.tsv");
    #[test]
    fn reporte() {
        super::verify::<wssv::Reporte>(CASES.lines().next().unwrap());
    }
    #[test]
    fn listar_alarmas() {
        super::verify::<wssv::ListarAlarmas>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn traslado_begin() {
        super::verify::<wssv::TrasladoBegin>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn traslado_end() {
        super::verify::<wssv::TrasladoEnd>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn listar_traslados_activos() {
        super::verify::<wssv::ListarTrasladosActivos>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn listar_traslado() {
        super::verify::<wssv::ListarTraslado>(CASES.lines().nth(5).unwrap());
    }
    #[test]
    fn dummy() {
        super::verify::<wssv::Dummy>(CASES.lines().nth(6).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wssv::Dummy {}).await;
    }
}
#[cfg(feature = "agriculture")]
mod wstabaco {
    use crate::services::wstabaco;
    const CASES: &str = include_str!("../tests/fixtures/wstabaco.tsv");
    #[test]
    fn dummy() {
        super::verify::<wstabaco::Dummy>(CASES.lines().next().unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wstabaco::Dummy {}).await;
    }
    #[test]
    fn consultar_tipos_comprobante() {
        super::verify::<wstabaco::ConsultarTiposComprobante>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn consultar_tipos_mercaderia() {
        super::verify::<wstabaco::ConsultarTiposMercaderia>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn consultar_tipos_producto_elaborado() {
        super::verify::<wstabaco::ConsultarTiposProductoElaborado>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn informar_parametros_productivos() {
        super::verify::<wstabaco::InformarParametrosProductivos>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn informar_existencia_inicial_cata() {
        super::verify::<wstabaco::InformarExistenciaInicialCata>(CASES.lines().nth(5).unwrap());
    }
    #[test]
    fn solicitar_cathes_tabaco_elaborado() {
        super::verify::<wstabaco::SolicitarCathesTabacoElaborado>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn solicitar_cathes_tabaco_importado() {
        super::verify::<wstabaco::SolicitarCathesTabacoImportado>(CASES.lines().nth(7).unwrap());
    }
    #[test]
    fn vincular_cathes_tabaco_elaborado() {
        super::verify::<wstabaco::VincularCathesTabacoElaborado>(CASES.lines().nth(8).unwrap());
    }
    #[test]
    fn vincular_cathes_tabaco_importado() {
        super::verify::<wstabaco::VincularCathesTabacoImportado>(CASES.lines().nth(9).unwrap());
    }
    #[test]
    fn informar_elaboracion_productos() {
        super::verify::<wstabaco::InformarElaboracionProductos>(CASES.lines().nth(10).unwrap());
    }
    #[test]
    fn solicitar_desnaturalizacion() {
        super::verify::<wstabaco::SolicitarDesnaturalizacion>(CASES.lines().nth(11).unwrap());
    }
    #[test]
    fn consultar_solicitud_desnaturalizacion() {
        super::verify::<wstabaco::ConsultarSolicitudDesnaturalizacion>(
            CASES.lines().nth(12).unwrap(),
        );
    }
    #[test]
    fn solicitar_cambio_titular_sin_mov_fisico() {
        super::verify::<wstabaco::SolicitarCambioTitularSinMovFisico>(
            CASES.lines().nth(13).unwrap(),
        );
    }
    #[test]
    fn confirmar_cambio_titular_sin_mov_fisico() {
        super::verify::<wstabaco::ConfirmarCambioTitularSinMovFisico>(
            CASES.lines().nth(14).unwrap(),
        );
    }
    #[test]
    fn consultar_solicitud_cambio_titular() {
        super::verify::<wstabaco::ConsultarSolicitudCambioTitular>(CASES.lines().nth(15).unwrap());
    }
    #[test]
    fn consultar_solic_cambio_titular_pendientes() {
        super::verify::<wstabaco::ConsultarSolicCambioTitularPendientes>(
            CASES.lines().nth(16).unwrap(),
        );
    }
    #[test]
    fn consultar_solic_cambio_titular_aprobadas() {
        super::verify::<wstabaco::ConsultarSolicCambioTitularAprobadas>(
            CASES.lines().nth(17).unwrap(),
        );
    }
    #[test]
    fn consultar_solic_cambio_titular_rechazadas() {
        super::verify::<wstabaco::ConsultarSolicCambioTitularRechazadas>(
            CASES.lines().nth(18).unwrap(),
        );
    }
    #[test]
    fn consultar_parametros_productivos() {
        super::verify::<wstabaco::ConsultarParametrosProductivos>(CASES.lines().nth(19).unwrap());
    }
    #[test]
    fn consultar_existencia_inicial_cata() {
        super::verify::<wstabaco::ConsultarExistenciaInicialCata>(CASES.lines().nth(20).unwrap());
    }
    #[test]
    fn consultar_tipos_estado_solicitud_cambio_titular() {
        super::verify::<wstabaco::ConsultarTiposEstadoSolicitudCambioTitular>(
            CASES.lines().nth(21).unwrap(),
        );
    }
    #[test]
    fn consultar_tipos_estado_cathe() {
        super::verify::<wstabaco::ConsultarTiposEstadoCathe>(CASES.lines().nth(22).unwrap());
    }
    #[test]
    fn consultar_tipos_resultado_desnaturalizacion() {
        super::verify::<wstabaco::ConsultarTiposResultadoDesnaturalizacion>(
            CASES.lines().nth(23).unwrap(),
        );
    }
    #[test]
    fn consultar_solic_desnat_pendientes() {
        super::verify::<wstabaco::ConsultarSolicDesnatPendientes>(CASES.lines().nth(24).unwrap());
    }
    #[test]
    fn consultar_solic_desnat_procesadas() {
        super::verify::<wstabaco::ConsultarSolicDesnatProcesadas>(CASES.lines().nth(25).unwrap());
    }
    #[test]
    fn consultar_elaboracion_productos() {
        super::verify::<wstabaco::ConsultarElaboracionProductos>(CASES.lines().nth(26).unwrap());
    }
    #[test]
    fn consultar_cathes_solicitados() {
        super::verify::<wstabaco::ConsultarCathesSolicitados>(CASES.lines().nth(27).unwrap());
    }
    #[test]
    fn consultar_cathes_vinculados() {
        super::verify::<wstabaco::ConsultarCathesVinculados>(CASES.lines().nth(28).unwrap());
    }
}
#[cfg(feature = "customs")]
mod wutidestinaciones {
    use crate::services::wutidestinaciones;
    const CASES: &str = include_str!("../tests/fixtures/wutidestinaciones.tsv");
    #[test]
    fn lista_sumaria_nro_vuelo() {
        super::verify::<wutidestinaciones::ListaSumariaNroVuelo>(CASES.lines().next().unwrap());
    }
    #[test]
    fn lista_sumaria_no_rel() {
        super::verify::<wutidestinaciones::ListaSumariaNoRel>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn lista_sumaria_solo_caratula() {
        super::verify::<wutidestinaciones::ListaSumariaSoloCaratula>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn lista_sumaria_titulos() {
        super::verify::<wutidestinaciones::ListaSumariaTitulos>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn lista_sumaria_contenedores() {
        super::verify::<wutidestinaciones::ListaSumariaContenedores>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn lista_sumaria_linea_mercaderia() {
        super::verify::<wutidestinaciones::ListaSumariaLineaMercaderia>(
            CASES.lines().nth(5).unwrap(),
        );
    }
    #[test]
    fn lista_sumaria() {
        super::verify::<wutidestinaciones::ListaSumaria>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn lista_contenedores_expo() {
        super::verify::<wutidestinaciones::ListaContenedoresExpo>(CASES.lines().nth(7).unwrap());
    }
    #[test]
    fn lista_detallada() {
        super::verify::<wutidestinaciones::ListaDetallada>(CASES.lines().nth(8).unwrap());
    }
    #[test]
    fn pnd_lista_sumaria_con_fecha() {
        super::verify::<wutidestinaciones::PndListaSumariaConFecha>(CASES.lines().nth(9).unwrap());
    }
    #[test]
    fn pnd_lista_sumaria() {
        super::verify::<wutidestinaciones::PndListaSumaria>(CASES.lines().nth(10).unwrap());
    }
    #[test]
    fn pnd_lista_detallada_con_fecha() {
        super::verify::<wutidestinaciones::PndListaDetalladaConFecha>(
            CASES.lines().nth(11).unwrap(),
        );
    }
    #[test]
    fn pnd_lista_detallada() {
        super::verify::<wutidestinaciones::PndListaDetallada>(CASES.lines().nth(12).unwrap());
    }
    #[test]
    fn pnd_lista_titulos_con_fecha() {
        super::verify::<wutidestinaciones::PndListaTitulosConFecha>(CASES.lines().nth(13).unwrap());
    }
    #[test]
    fn pnd_lista_titulos() {
        super::verify::<wutidestinaciones::PndListaTitulos>(CASES.lines().nth(14).unwrap());
    }
    #[test]
    fn pnd_lista_contenedores_con_fecha() {
        super::verify::<wutidestinaciones::PndListaContenedoresConFecha>(
            CASES.lines().nth(15).unwrap(),
        );
    }
    #[test]
    fn pnd_lista_contenedores() {
        super::verify::<wutidestinaciones::PndListaContenedores>(CASES.lines().nth(16).unwrap());
    }
    #[test]
    fn pnd_lista_deposito_con_fecha() {
        super::verify::<wutidestinaciones::PndListaDepositoConFecha>(
            CASES.lines().nth(17).unwrap(),
        );
    }
    #[test]
    fn pnd_lista_deposito() {
        super::verify::<wutidestinaciones::PndListaDeposito>(CASES.lines().nth(18).unwrap());
    }
    #[test]
    fn lista_titulo() {
        super::verify::<wutidestinaciones::ListaTitulo>(CASES.lines().nth(19).unwrap());
    }
    #[test]
    fn lista_depositos() {
        super::verify::<wutidestinaciones::ListaDepositos>(CASES.lines().nth(20).unwrap());
    }
    #[test]
    fn consulta_desconsolidacion() {
        super::verify::<wutidestinaciones::ConsultaDesconsolidacion>(
            CASES.lines().nth(21).unwrap(),
        );
    }
    #[test]
    fn consulta_por_contenedor() {
        super::verify::<wutidestinaciones::ConsultaPorContenedor>(CASES.lines().nth(22).unwrap());
    }
    #[test]
    fn consulta_por_nro_salida() {
        super::verify::<wutidestinaciones::ConsultaPorNroSalida>(CASES.lines().nth(23).unwrap());
    }
    #[test]
    fn lista_destinaciones_por_arribar() {
        super::verify::<wutidestinaciones::ListaDestinacionesPorArribar>(
            CASES.lines().nth(24).unwrap(),
        );
    }
    #[test]
    fn lista_pema_por_medio_transporte() {
        super::verify::<wutidestinaciones::ListaPemaPorMedioTransporte>(
            CASES.lines().nth(25).unwrap(),
        );
    }
    #[test]
    fn dummy() {
        super::verify::<wutidestinaciones::Dummy>(CASES.lines().nth(26).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wutidestinaciones::Dummy {}).await;
    }
}
#[cfg(feature = "customs")]
mod wutigopdeclaraciones {
    use crate::services::wutigopdeclaraciones;
    const CASES: &str = include_str!("../tests/fixtures/wutigopdeclaraciones.tsv");
    #[test]
    fn pnd_lista_gop_detallada() {
        super::verify::<wutigopdeclaraciones::PndListaGopDetallada>(CASES.lines().next().unwrap());
    }
    #[test]
    fn lista_gop_carat_deta() {
        super::verify::<wutigopdeclaraciones::ListaGopCaratDeta>(CASES.lines().nth(1).unwrap());
    }
    #[test]
    fn lista_gop_items_deta() {
        super::verify::<wutigopdeclaraciones::ListaGopItemsDeta>(CASES.lines().nth(2).unwrap());
    }
    #[test]
    fn lista_gop_liqui_deta() {
        super::verify::<wutigopdeclaraciones::ListaGopLiquiDeta>(CASES.lines().nth(3).unwrap());
    }
    #[test]
    fn lista_gop_cancela_a() {
        super::verify::<wutigopdeclaraciones::ListaGopCancelaA>(CASES.lines().nth(4).unwrap());
    }
    #[test]
    fn lista_gop_items_cancelados() {
        super::verify::<wutigopdeclaraciones::ListaGopItemsCancelados>(
            CASES.lines().nth(5).unwrap(),
        );
    }
    #[test]
    fn pnd_lista_gop_estados() {
        super::verify::<wutigopdeclaraciones::PndListaGopEstados>(CASES.lines().nth(6).unwrap());
    }
    #[test]
    fn lista_gop_estados() {
        super::verify::<wutigopdeclaraciones::ListaGopEstados>(CASES.lines().nth(7).unwrap());
    }
    #[test]
    fn lista_gop_bloqueos() {
        super::verify::<wutigopdeclaraciones::ListaGopBloqueos>(CASES.lines().nth(8).unwrap());
    }
    #[test]
    fn dummy() {
        super::verify::<wutigopdeclaraciones::Dummy>(CASES.lines().nth(9).unwrap());
    }
    #[tokio::test]
    #[ignore = "ARCA homologación status only"]
    async fn live_status() {
        super::probe(wutigopdeclaraciones::Dummy {}).await;
    }
}
