//! Synthetic BFE and SEG replies. All comparisons use generated wire records.
#![cfg(feature = "invoicing")]

use arca_rs::{
    Decimal, Nillable,
    services::{wsbfe, wsbfev1, wsseg},
};
use arca_rs_workflows::invoicing::{Decision, Reference};

const ISSUER: i64 = 30_000_000_007;
const DAY: &str = "20261210";
const CAE: &str = "00000000000001";

fn n(amount: &str) -> Decimal {
    amount.parse().unwrap()
}

macro_rules! exercise {
    ($ws:ident, $bind:ident, $request:ident, $catalog:ident, $catalog_field:ident, $catalog_kind:ident,
     $list:ident, $rows:ident, $kind:ident, $issue:ident, $issued:ident, $auth:ident, $result:ident,
     $out:ident, $lookup:ident, $looked_up:ident, $data:ident, $get:ident, $entry:ident,
     $error:ident, $err:ident, $events:ident, $item:expr, {$($only:ident:$input:expr),*}, {$($extra:ident:$value:expr),*}) => {{
        let issuer = ISSUER.to_string().parse().unwrap();
        let other = "20000000001".parse().unwrap();
        let key = Reference::new(&issuer, 1, 2, 3, "PES", n("121"), &[1]).unwrap();
        let order = $ws::$request {
            id: 8, tipo_doc: 80, nro_doc: 20_000_000_001, tipo_cbte: 1, punto_vta: 2, cbte_nro: 3,
            imp_total: n("121"), imp_tot_conc: n("0"), imp_neto: n("100"), impto_liq: n("21"),
            impto_liq_rni: n("0"), imp_op_ex: n("0"), imp_perc: n("0"), imp_iibb: n("0"),
            imp_perc_mun: n("0"), imp_internos: n("0"), imp_moneda_id: Some("PES".into()),
            imp_moneda_ctz: Some(n("1")), fecha_cbte: Some(DAY.into()), condicion_iva_receptor_id: Some(1),
            can_mis_mon_ext: None, items: Some($ws::ArrayOfItem { item: vec![Nillable::Value($item)] }),
            $($only: $input,)* $($extra:$value,)*
        };
        let ok = || Some($ws::$err {err_code: 0, err_msg: Some("OK".into())});
        let catalog = $ws::$catalog {
            $catalog_field: Some($ws::$catalog_kind {
                $get: Some($ws::$list {
                    $rows: vec![Nillable::Value($ws::$kind {
                        cbte_id: 1, cbte_ds: Some("Sample".into()), cbte_vig_desde: Some("20260101".into()), cbte_vig_hasta: None
                    })]
                }), $error: ok(), $events: None,
            }),
        };
        assert!(key.$bind(&other, &order, &catalog).is_err());
        let mut old = catalog.clone();
        let list = &mut old.$catalog_field.as_mut().unwrap().$get.as_mut().unwrap().$rows;
        if let Nillable::Value(row) = &mut list[0] { row.cbte_vig_hasta = Some("20261209".into()); }
        assert!(key.$bind(&issuer, &order, &old).is_err());
        let plan = key.$bind(&issuer, &order, &catalog).unwrap();
        let mut direct = $ws::$issue {
            $issued: Some($ws::$auth {
                $result: Some($ws::$out {
                    id: 8, cuit: ISSUER, cae: Some(CAE.into()), fch_venc_cae: Some("20261220".into()),
                    fch_cbte: Some(DAY.into()), resultado: Some("A".into()), reproceso: Some("N".into()), obs: None
                }), $error: ok(), $events: None,
            }),
        };
        assert_eq!(plan.review(&direct), Decision::Approved);
        direct.$issued.as_mut().unwrap().$result.as_mut().unwrap().id += 1;
        assert_eq!(plan.review(&direct), Decision::Conflict);
        direct.$issued = None;
        assert_eq!(plan.review(&direct), Decision::Pending);
        let found = $ws::$entry {
            id: 8, cuit: ISSUER, tipo_doc: 80, nro_doc: 20_000_000_001, tipo_cbte: 1, punto_vta: 2, cbte_nro: 3,
            imp_total: n("121"), imp_tot_conc: n("0"), imp_neto: n("100"), impto_liq: n("21"),
            impto_liq_rni: n("0"), imp_op_ex: n("0"), imp_perc: n("0"), imp_iibb: n("0"),
            imp_perc_mun: n("0"), imp_internos: n("0"), imp_moneda_id: Some("PES".into()),
            imp_moneda_ctz: n("1"), fecha_cbte_orig: Some(DAY.into()), fecha_cbte_cae: None,
            condicion_iva_receptor_id: Some(1), can_mis_mon_ext: None, items: order.items.clone(),
            cae: Some(CAE.into()), fch_venc_cae: Some("20261220".into()), resultado: Some("A".into()), obs: None,
            $($extra: $value,)*
        };
        let recover = |row| plan.recover(&$ws::$lookup { $looked_up: Some($ws::$data {
            $get: row, $error: ok(), $events: None,
        })});
        assert_eq!(recover(None), Decision::Pending);
        assert_eq!(recover(Some(found.clone())), Decision::Approved);
        let mut row = found.clone();
        row.obs = Some("review".into());
        assert_eq!(recover(Some(row.clone())), Decision::ApprovedWithObservations);
        row.resultado = Some("R".into());
        assert_eq!(recover(Some(row.clone())), Decision::Conflict);
        row.cae = None;
        row.fch_venc_cae = None;
        assert_eq!(recover(Some(row.clone())), Decision::Rejected);
        row.obs = None;
        assert_eq!(recover(Some(row)), Decision::Pending);
        for changed in [
            $ws::$entry { nro_doc: 1, ..found.clone() },
            $ws::$entry { items: None, ..found.clone() },
            $ws::$entry { imp_moneda_ctz: n("2"), ..found.clone() },
            $ws::$entry { fch_venc_cae: Some("20261209".into()), ..found.clone() },
            $ws::$entry { imp_neto: n("101"), ..found.clone() },
        ] { assert_eq!(recover(Some(changed)), Decision::Conflict); }
        assert_eq!(plan.recover(&$ws::$lookup { $looked_up: Some($ws::$data {
            $get: Some(found), $error: Some($ws::$err{err_code: 1001, err_msg: None}), $events: None
        })}), Decision::Pending);
    }};
}

macro_rules! bond {
    ($ws:ident,$bind:ident $(,$field:ident)*)=>{
        exercise!($ws,$bind,ClsBfeRequest,BfeGetParamTipoCbteResponse,bfe_get_param_tipo_cbte_result,
        BfeResponseTipoCbte,ArrayOfClsBfeResponseTipoCbte,cls_bfe_response_tipo_cbte,ClsBfeResponseTipoCbte,
        BfeAuthorizeResponse,bfe_authorize_result,BfeResponseAuthorize,bfe_result_auth,ClsBfeOutAuthorize,
        BfeGetCmpResponse,bfe_get_cmp_result,BfeGetCmpResponseData,bfe_result_get,ClsBfeGetCmpr,bfe_err,ClsBfeErr,bfe_events,
        $ws::Item { pro_codigo_ncm: Some("Example".into()), pro_codigo_sec: None, pro_ds: Some("Example".into()),
            pro_qty: n("1"), pro_umed: 1, pro_precio_uni: n("100"), imp_bonif: n("0"), imp_total: n("121"), iva_id: 5 },
        {zona:1}, {cbtes_asoc:None $(,$field:None)*})
    }
}

#[test]
fn current_bond() {
    bond!(wsbfev1, bind_bond, fecha_vto_pago, opcionales);
}

#[test]
fn legacy_bond() {
    bond!(wsbfe, bind_legacy_bond);
}

#[test]
fn surety() {
    exercise!(wsseg,bind_surety,ClsSegRequest,SegGetParamTipoCbteResponse,seg_get_param_tipo_cbte_result,
        SegResponseTipoCbte,ArrayOfClsSegResponseTipoCbte,cls_seg_response_tipo_cbte,ClsSegResponseTipoCbte,
        SegAuthorizeResponse,seg_authorize_result,SegResponseAuthorize,seg_result_auth,ClsSegOutAuthorize,
        SegGetCmpResponse,seg_get_cmp_result,SegGetCmpResponseData,seg_result_get,ClsSegGetCmpr,seg_err,ClsSegErr,seg_events,
        wsseg::Item { poliza: Some("Example".into()), endoso: None, ds: Some("Sample".into()), qty: n("1"),
            precio_uni: n("100"), imp_bonif: n("0"), imp_total: n("121"), imp_valor_aseg: n("1000"),
            imp_moneda_vaseg: Some("PES".into()), iva_id: 5 }, {}, {imp_otrib_prov:n("0")});
}
