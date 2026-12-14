//! Typed recovery keys for sector services.
#[cfg(feature = "agriculture")]
mod agriculture {
    use arca_rs::{Cuit, services::wscpe::CartaPorte};
    use arca_rs_workflows::agriculture::{Coe, GrainOrder, Waybill};

    #[test]
    fn waybill_keys_are_mutually_exclusive_in_every_mode() {
        let applicant: Cuit = "30000000007".parse().unwrap();
        let short: Cuit = "00000000019".parse().unwrap();
        assert!(Waybill::by_ctg(&short, 4).is_err());
        let holder: Cuit = "20000000001".parse().unwrap();
        let key = CartaPorte {
            tipo_cpe: 1,
            sucursal: 2,
            nro_orden: 3,
        };
        assert!(Waybill::by_ctg(&applicant, 0).is_err());
        assert!(Waybill::by_order(&applicant, key.clone(), &[2]).is_err());
        let by_code = Waybill::by_ctg(&applicant, 4).unwrap();
        let by_order = Waybill::by_order(&applicant, key.clone(), &[1]).unwrap();
        for (look, code, order) in [(by_code, Some(4), None), (by_order, None, Some(key))] {
            macro_rules! check {
                ($request:expr) => {{
                    let body = $request.solicitud;
                    assert_eq!(body.cuit_solicitante, Some(30_000_000_007));
                    assert_eq!(body.nro_ctg, code);
                    assert_eq!(body.carta_porte, order);
                }};
            }
            check!(look.road());
            check!(look.rail());
            check!(look.pipeline());
            check!(look.road_derivatives(&holder).unwrap());
            check!(look.rail_derivatives(&holder).unwrap());
            check!(look.destination(&holder).unwrap());
            assert_eq!(
                look.destination(&holder)
                    .unwrap()
                    .solicitud
                    .cuit_titular_planta,
                Some(20_000_000_001)
            );
            assert_eq!(format!("{look:?}"), "Waybill([redacted])");
        }
    }

    #[test]
    fn grain_recovery_uses_the_specific_family_and_does_not_download_pdfs() {
        assert!(Coe::try_from(-1).is_err());
        assert!(GrainOrder::new(1, 0).is_err());
        let code = Coe::try_from(7).unwrap();
        let order = GrainOrder::new(5, 6).unwrap();
        macro_rules! family {
            ($method:ident) => {{
                let by_code = code.$method();
                let by_order = order.$method();
                assert_eq!(by_code.coe, 7);
                assert!(by_code.pdf.is_none());
                assert_eq!((by_order.pto_emision, by_order.nro_orden), (5, 6));
            }};
        }
        family!(primary);
        family!(secondary);
        family!(certificate);
    }
}

#[cfg(feature = "invoicing")]
mod invoicing {
    use arca_rs::services::wsbfev1::ClsBfeGetCmpr;
    use arca_rs_workflows::{Comparison, invoicing::Reference};

    #[test]
    fn bond_versions_and_surety_have_distinct_queries_and_exact_matching() {
        let issuer = "30000000007".parse().unwrap();
        let build = |kind, currency: &str| {
            Reference::new(
                &issuer,
                kind,
                2,
                3,
                currency,
                "125.00".parse().unwrap(),
                &[1],
            )
        };
        assert!(build(2, "PES").is_err());
        assert!(build(1, "pes").is_err());
        let key = build(1, "PES").unwrap();
        assert_eq!(key.bond().cmp.unwrap().cbte_nro, 3);
        assert_eq!(key.legacy_bond().cmp.unwrap().tipo_cbte, 1);
        assert_eq!(key.surety().cmp.unwrap().punto_vta, 2);
        assert_eq!(key.compare_surety(None), Comparison::Missing);
        assert_eq!(key.compare_legacy_bond(None), Comparison::Missing);
        let zero = || "0".parse().unwrap();
        let mut row = ClsBfeGetCmpr {
            id: 1,
            cuit: 30_000_000_007,
            tipo_doc: 99,
            nro_doc: 0,
            tipo_cbte: 1,
            punto_vta: 2,
            cbte_nro: 3,
            imp_total: "125.00".parse().unwrap(),
            imp_tot_conc: zero(),
            imp_neto: "125".parse().unwrap(),
            impto_liq: zero(),
            impto_liq_rni: zero(),
            imp_op_ex: zero(),
            imp_perc: zero(),
            imp_iibb: zero(),
            imp_perc_mun: zero(),
            imp_internos: zero(),
            imp_moneda_id: Some("PES".into()),
            imp_moneda_ctz: "1".parse().unwrap(),
            fecha_cbte_orig: None,
            fecha_cbte_cae: None,
            fecha_vto_pago: None,
            fch_venc_cae: None,
            cae: None,
            resultado: Some("R".into()),
            obs: None,
            condicion_iva_receptor_id: None,
            can_mis_mon_ext: None,
            opcionales: None,
            items: None,
            cbtes_asoc: None,
        };
        assert_eq!(key.compare_bond(Some(&row)), Comparison::Exact);
        assert_eq!(row.resultado.as_deref(), Some("R"));
        row.imp_total = "125.01".parse().unwrap();
        assert_eq!(key.compare_bond(Some(&row)), Comparison::Conflict);
        row.imp_total = "125.00".parse().unwrap();
        row.imp_moneda_id = None;
        assert_eq!(key.compare_bond(Some(&row)), Comparison::Conflict);
        row.imp_moneda_id = Some("PES".into());
        row.cuit = 20_000_000_001;
        assert_eq!(key.compare_bond(Some(&row)), Comparison::Conflict);
    }
}

#[cfg(feature = "agriculture")]
#[test]
fn delivery_ids_and_settlement_types_do_not_change_across_service_layouts() {
    use arca_rs_workflows::agriculture::{DeliveryNote, Settlement, ownership_change, tobacco};
    let applicant = "30000000007".parse().unwrap();
    let by_request = DeliveryNote::by_request(6).unwrap();
    assert_eq!(by_request.flour().id_req_cliente, Some(6));
    assert_eq!(by_request.sugar().id_req_cliente, Some(6));
    assert_eq!(by_request.meat().id_req, Some(6));
    assert!(by_request.meat().cod_remito.is_none());
    let by_code = DeliveryNote::by_code(8).unwrap();
    assert_eq!(by_code.meat().cod_remito, Some(8));
    assert!(by_code.meat().id_req.is_none());
    assert!(by_code.sugar().id_req_cliente.is_none());
    assert!(by_code.flour().id_req_cliente.is_none());
    assert!(DeliveryNote::by_code(0).is_err());
    assert!(DeliveryNote::by_request(-1).is_err());
    assert!(Settlement::new(1, 2, 3, &[]).is_err());
    let doc = Settlement::new(1, 2, 3, &[2]).unwrap();
    let milk = doc.dairy(&applicant).unwrap().solicitud;
    assert_eq!(milk.cuit_comprador, 30_000_000_007);
    assert!(!milk.pdf);
    assert_eq!(doc.cane().solicitud.comprobante.nro_comprobante, 3);
    assert_eq!(doc.livestock().solicitud.punto_venta, 1);
    assert_eq!(doc.poultry().solicitud.tipo_comprobante, 2);
    assert!(tobacco(1, "02", 3, &["2"]).is_err());
    let leaf = tobacco(1, "02", 3, &["02"]).unwrap().solicitud;
    assert_eq!(leaf.tipo_comprobante, "02");
    assert!(!leaf.pdf);
    assert!(ownership_change(0).is_err());
    assert_eq!(ownership_change(7).unwrap().id_solicitud, 7);
}
