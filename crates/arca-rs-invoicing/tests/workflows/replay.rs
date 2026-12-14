use super::*;
use arca_rs_invoicing::caea::replay::{Confirmation, Record};
use std::num::NonZeroUsize;

const ONE: NonZeroUsize = NonZeroUsize::MIN;
const STAMP: &str = "20261210123456";

#[test]
fn restored_usage_is_pending_until_the_exact_saved_response_is_verified() {
    let f = Fixture::new();
    let invoice = f.draft().validate().unwrap();
    let grant = Period::containing(DATE)
        .unwrap()
        .grant(&f.scope, &grant_reply())
        .unwrap();
    let mut j = grant.journal(8).unwrap();
    let req = j.prepare_usage(&f.scope, &invoice, 1, STAMP, DATE).unwrap();
    let second = j.prepare_usage(&f.scope, &invoice, 2, STAMP, DATE).unwrap();
    drop(j);
    let reply = usage_reply();
    let row = |number, request, confirmation| Record::Usage {
        invoice: &invoice,
        number,
        generated: STAMP,
        submission: DATE,
        request,
        confirmation,
    };
    let pending = row(1, &req, None);
    let confirmed = row(1, &req, Some(Confirmation::Direct(&reply)));
    let restored = grant.restore(&f.scope, 8, ONE, &[pending]).unwrap();
    assert_eq!(restored.pending(), 1);
    assert_eq!(restored.status(Voucher::InvoiceA, 1), Some(Status::Pending));
    let restored = grant.restore(&f.scope, 8, ONE, &[confirmed]).unwrap();
    assert_eq!(
        restored.status(Voucher::InvoiceA, 1),
        Some(Status::Confirmed)
    );
    assert!(!format!("{confirmed:?}").contains(STAMP));
    let two = NonZeroUsize::new(2).unwrap();
    assert!(grant.restore(&f.scope, 8, two, &[pending]).is_err());
    assert!(
        grant
            .restore(&f.scope, 8, two, &[pending, pending])
            .is_err()
    );
    assert!(
        grant
            .restore(&f.scope, 8, ONE, &[row(2, &req, None)])
            .is_err()
    );
    assert!(
        grant
            .restore(
                &f.scope,
                8,
                two,
                &[pending, row(2, &second, Some(Confirmation::Direct(&reply)))]
            )
            .is_err()
    );
    let mut stale = f.scope.clone();
    stale.revision += 1;
    assert!(grant.restore(&stale, 8, ONE, &[pending]).is_err());
}

#[test]
fn no_activity_requires_the_original_point_and_confirmation() {
    let f = Fixture::new();
    let g = Period::containing(DATE)
        .unwrap()
        .grant(&f.scope, &grant_reply())
        .unwrap();
    let req = g
        .journal(8)
        .unwrap()
        .prepare_unused(&f.scope, "20261217")
        .unwrap();
    let record = |confirmation| Record::Unused {
        submission: "20261217",
        request: &req,
        confirmation,
    };
    assert_eq!(
        g.restore(&f.scope, 8, ONE, &[record(None)])
            .unwrap()
            .unused_status(),
        Some(Status::Pending)
    );
    assert!(g.restore(&f.scope, 9, ONE, &[record(None)]).is_err());
    let reply = fe::FeCaeaSinMovimientoConsultarResponse {
        fe_caea_sin_movimiento_consultar_result: Some(fe::FeCaeaSinMovConsResponse {
            result_get: Some(fe::ArrayOfFecaeaSinMov {
                fe_caea_sin_mov: vec![
                    fe::FeCaeaSinMov {
                        caea: Some(GRANT.into()),
                        pto_vta: 8,
                        fch_proceso: None,
                    }
                    .into(),
                ],
            }),
            errors: None,
            events: None,
        }),
    };
    let archived = record(Some(Confirmation::Lookup(&reply)));
    assert_eq!(
        g.restore(&f.scope, 8, ONE, &[archived])
            .unwrap()
            .unused_status(),
        Some(Status::Confirmed)
    );
}

#[test]
fn restored_lookup_must_match_every_business_field() {
    let f = Fixture::new();
    let invoice = f.draft().validate().unwrap();
    let grant = Period::containing(DATE)
        .unwrap()
        .grant(&f.scope, &grant_reply())
        .unwrap();
    let req = grant
        .journal(8)
        .unwrap()
        .prepare_usage(&f.scope, &invoice, 1, STAMP, DATE)
        .unwrap();
    let mut lookup = consultation(value(
        invoice
            .request(1, DATE)
            .unwrap()
            .fe_cae_req
            .unwrap()
            .fe_det_req
            .unwrap()
            .fe_cae_det_request
            .remove(0),
    ));
    let row = lookup
        .fe_comp_consultar_result
        .as_mut()
        .unwrap()
        .result_get
        .as_mut()
        .unwrap();
    row.emision_tipo = Some("CAEA".into());
    row.fch_vto = Some("20261215".into());
    let restore = |reply: &fe::FeCompConsultarResponse| {
        grant.restore(
            &f.scope,
            8,
            ONE,
            &[Record::Usage {
                invoice: &invoice,
                number: 1,
                generated: STAMP,
                submission: DATE,
                request: &req,
                confirmation: Some(Confirmation::Lookup(reply)),
            }],
        )
    };
    assert_eq!(restore(&lookup).unwrap().pending(), 0);
    lookup
        .fe_comp_consultar_result
        .as_mut()
        .unwrap()
        .result_get
        .as_mut()
        .unwrap()
        .imp_total = 999.into();
    assert!(restore(&lookup).is_err());
}

#[test]
fn a_restored_handoff_cannot_be_advanced_twice() {
    let f = Fixture::new();
    let first = Period::containing(DATE).unwrap();
    let g = first.grant(&f.scope, &grant_reply()).unwrap();
    let mut next = grant_reply();
    let row = next.result_get.as_mut().unwrap();
    row.orden = 2;
    row.fch_vig_desde = Some("20261216".into());
    row.fch_vig_hasta = Some("20261231".into());
    row.fch_tope_inf = Some("20270108".into());
    row.caea = Some("98765432109876".into());
    let second = first.following().unwrap().grant(&f.scope, &next).unwrap();
    let archived = Record::Handoff {
        successor: &second,
        day: "20261216",
    };
    let mut restored = g.restore(&f.scope, 8, ONE, &[archived]).unwrap();
    assert!(restored.advance(&f.scope, &second, "20261217").is_err());
}
