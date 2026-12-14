//! Synthetic offline fixtures for catalog, CAE and CAEA coordination.
use arca_rs::{Cuit, Environment, Nillable, invoice::Buyer, services::wsfev1 as fe};
use arca_rs_invoicing::{
    Associated, BuyerShare, Concept, Currency, Decision, Draft, Landlord, Line, OptionalField,
    Recipient, Reference, RentalBilling, ServicePeriod, SuretyPoint, SuretyPolicy, Tax, Treatment,
    VatRate, VatStatus, Voucher,
    batch::{Batch, Limit, Outcome},
    caea::{Period, Reporting, Status},
    catalog::{Coverage, Lookup, Scope, Snapshot},
};
use std::time::{Duration, Instant};

#[path = "workflows/caea_extras.rs"]
mod caea_extras;
#[path = "workflows/replay.rs"]
mod replay;

const DATE: &str = "20261210";
const GRANT: &str = "12345678901234";
const TTL: Duration = Duration::from_secs(60);
struct Fixture {
    scope: Scope,
    customer: Cuit,
    lines: [Line; 1],
}
impl Fixture {
    fn new() -> Self {
        Self {
            scope: Scope {
                environment: Environment::Homologation,
                issuer: "30000000007".parse().unwrap(),
                principal: 1,
                revision: 2,
            },
            customer: "20000000001".parse().unwrap(),
            lines: [Line::new(
                "100".parse().unwrap(),
                Treatment::Taxed(VatRate::Percent21),
            )],
        }
    }
    fn draft(&self) -> Draft<'_> {
        Draft {
            issuer: &self.scope.issuer,
            recipient: Recipient::Taxpayer(&self.customer, VatStatus::Registered),
            voucher: Voucher::InvoiceA,
            point_of_sale: 8,
            issue_date: DATE,
            concept: Concept::Goods,
            currency: Currency::Pesos,
            lines: &self.lines,
            taxes: &[],
            associated: None,
        }
    }
}

fn value<T>(entry: Nillable<T>) -> T {
    let Nillable::Value(row) = entry else {
        panic!("unexpected nil")
    };
    row
}

fn currencies() -> fe::FeParamGetTiposMonedasResponse {
    fe::FeParamGetTiposMonedasResponse {
        fe_param_get_tipos_monedas_result: Some(fe::MonedaResponse {
            result_get: Some(fe::ArrayOfMoneda {
                moneda: vec![
                    fe::Moneda {
                        id: Some("DOL".into()),
                        desc: None,
                        fch_desde: Some("20000101".into()),
                        fch_hasta: None,
                    }
                    .into(),
                ],
            }),
            errors: None,
            events: None,
        }),
    }
}

fn quote(day: &str, rate: &str) -> fe::FeParamGetCotizacionResponse {
    fe::FeParamGetCotizacionResponse {
        fe_param_get_cotizacion_result: Some(fe::FeCotizacionResponse {
            result_get: Some(fe::Cotizacion {
                mon_id: Some("DOL".into()),
                mon_cotiz: rate.parse().unwrap(),
                fch_cotiz: Some(day.into()),
            }),
            errors: None,
            events: None,
        }),
    }
}

fn rejection() -> fe::ArrayOfErr {
    fe::ArrayOfErr {
        err: vec![
            fe::Err {
                code: 12000,
                msg: Some("synthetic".into()),
            }
            .into(),
        ],
    }
}

#[test]
fn optional_catalog_requires_permitted_and_current_ordinary_codes() {
    let f = Fixture::new();
    let draft = || f.draft().validate().unwrap();
    for id in [22, 27, 2101, 2102] {
        let field = OptionalField { id, value: "N" };
        assert!(draft().with_optional_fields(&[id], &[field]).is_err());
    }
    let row = fe::OpcionalTipo {
        id: Some("02".into()),
        desc: None,
        fch_desde: Some(DATE.into()),
        fch_hasta: None,
    };
    let catalog = |rows| fe::FeParamGetTiposOpcionalResponse {
        fe_param_get_tipos_opcional_result: Some(fe::OpcionalTipoResponse {
            result_get: Some(fe::ArrayOfOpcionalTipo {
                opcional_tipo: rows,
            }),
            errors: None,
            events: None,
        }),
    };
    let fields = [OptionalField {
        id: 2,
        value: "01234567",
    }];
    let current = catalog(vec![row.clone().into()]);
    assert!(
        draft()
            .with_catalog_options(&[2], &current, &fields)
            .is_ok()
    );
    assert!(
        draft()
            .with_catalog_options(&[], &current, &fields)
            .is_err()
    );
    for bad in [
        catalog(vec![Nillable::Nil]),
        catalog(vec![
            row.clone().into(),
            fe::OpcionalTipo {
                id: Some("2".into()),
                ..row.clone()
            }
            .into(),
        ]),
        catalog(vec![
            fe::OpcionalTipo {
                fch_hasta: Some("20261209".into()),
                ..row
            }
            .into(),
        ]),
    ] {
        assert!(draft().with_catalog_options(&[2], &bad, &fields).is_err());
    }
}

#[test]
fn exchange_uses_earlier_date_prior_business_day_and_explicit_closures() {
    let f = Fixture::new();
    let mut draft = f.draft();
    draft.currency = Currency::SameForeignCurrency("DOL");
    // Synthetic weekday closure on Friday. The following Monday is the cutoff.
    let plan = draft
        .validate()
        .unwrap()
        .quote_plan(&f.scope, "20261207", &["20261204"], &currencies())
        .unwrap();
    let request = plan.request(&f.scope).unwrap();
    assert_eq!(request.fch_cotiz.as_deref(), Some("20261203"));
    assert_eq!(request.mon_id.as_deref(), Some("DOL"));
    let revised = Scope {
        revision: 3,
        ..f.scope.clone()
    };
    assert!(plan.request(&revised).is_err());
    let invoice = plan
        .confirm(&f.scope, "0890.12", &quote("20261203", "890.120000"))
        .unwrap();
    assert!(invoice.request(4, DATE).is_err());
    let row = value(
        invoice
            .request(4, "20261207")
            .unwrap()
            .fe_cae_req
            .unwrap()
            .fe_det_req
            .unwrap()
            .fe_cae_det_request
            .remove(0),
    );
    assert_eq!(row.can_mis_mon_ext.as_deref(), Some("S"));
    assert_eq!(row.mon_cotiz.unwrap().as_str(), "890.120000");
    draft.currency = Currency::Foreign {
        code: "DOL",
        rate: "0.000001",
    };
    let plan = draft
        .validate()
        .unwrap()
        .quote_plan(&f.scope, "20261211", &[], &currencies())
        .unwrap();
    assert_eq!(
        plan.request(&f.scope).unwrap().fch_cotiz.as_deref(),
        Some("20261209")
    );
    let checked = plan
        .confirm(&f.scope, "0.000001", &quote("20261209", "0.000001"))
        .unwrap();
    let row = value(
        checked
            .request(4, "20261211")
            .unwrap()
            .fe_cae_req
            .unwrap()
            .fe_det_req
            .unwrap()
            .fe_cae_det_request
            .remove(0),
    );
    assert_eq!(row.can_mis_mon_ext.as_deref(), Some("N"));
}

#[test]
fn quote_requires_an_active_currency_and_exact_dated_non_rejected_price() {
    let f = Fixture::new();
    let mut draft = f.draft();
    assert!(
        draft
            .validate()
            .unwrap()
            .quote_plan(&f.scope, DATE, &[], &currencies())
            .is_err()
    );
    draft.currency = Currency::Foreign {
        code: "DOL",
        rate: "100.1",
    };
    let plan = |catalog: &fe::FeParamGetTiposMonedasResponse| {
        draft
            .validate()
            .unwrap()
            .quote_plan(&f.scope, DATE, &[], catalog)
    };
    let mut catalog = currencies();
    let rows = &mut catalog
        .fe_param_get_tipos_monedas_result
        .as_mut()
        .unwrap()
        .result_get
        .as_mut()
        .unwrap()
        .moneda;
    rows.push(rows[0].clone());
    assert!(plan(&catalog).is_err());
    let mut expired = currencies();
    if let Nillable::Value(entry) = &mut expired
        .fe_param_get_tipos_monedas_result
        .as_mut()
        .unwrap()
        .result_get
        .as_mut()
        .unwrap()
        .moneda[0]
    {
        entry.fch_hasta = Some("20261209".into());
    }
    assert!(plan(&expired).is_err());
    let mut wrong = quote("20261209", "100.10");
    wrong
        .fe_param_get_cotizacion_result
        .as_mut()
        .unwrap()
        .result_get
        .as_mut()
        .unwrap()
        .mon_id = Some("EUR".into());
    for invalid in [
        wrong,
        quote(DATE, "100.10"),
        quote("20261209", "100.100001"),
        quote("20261209", "0"),
        quote("20261209", "100.1000000"),
        quote("20261209", "1.001E2"),
        quote("20261209", "10000"),
    ] {
        assert!(
            plan(&currencies())
                .unwrap()
                .confirm(&f.scope, "100.1", &invalid)
                .is_err()
        );
    }
    let mut missing = quote("20261209", "100.1");
    missing
        .fe_param_get_cotizacion_result
        .as_mut()
        .unwrap()
        .result_get = None;
    assert_eq!(
        plan(&currencies())
            .unwrap()
            .confirm(&f.scope, "100.1", &missing)
            .unwrap_err()
            .field,
        "ResultGet"
    );
    missing
        .fe_param_get_cotizacion_result
        .as_mut()
        .unwrap()
        .errors = Some(rejection());
    assert_eq!(
        plan(&currencies())
            .unwrap()
            .confirm(&f.scope, "100.1", &missing)
            .unwrap_err()
            .field,
        "FEParamGetCotizacion"
    );
    assert!(
        plan(&currencies())
            .unwrap()
            .confirm(&f.scope, "101", &quote("20261209", "101"))
            .is_err()
    );
}

#[test]
fn snapshots_never_reuse_expired_or_cross_scope_values() {
    let f = Fixture::new();
    let now = Instant::now();
    let mut snapshot =
        Snapshot::new(&f.scope, now, TTL, Coverage::Complete, [(1, "synthetic")]).unwrap();
    assert_eq!(
        snapshot.lookup(&f.scope, now, 1),
        Lookup::Found(&"synthetic")
    );
    assert_eq!(snapshot.lookup(&f.scope, now, 2), Lookup::Absent);
    assert_eq!(snapshot.lookup(&f.scope, now + TTL, 1), Lookup::Unknown);
    for wrong in [
        Scope {
            environment: Environment::Production,
            ..f.scope.clone()
        },
        Scope {
            issuer: f.customer.clone(),
            ..f.scope.clone()
        },
        Scope {
            principal: 2,
            ..f.scope.clone()
        },
        Scope {
            revision: 3,
            ..f.scope.clone()
        },
    ] {
        assert_eq!(snapshot.lookup(&wrong, now, 1), Lookup::Unknown);
    }
    snapshot.invalidate();
    assert_eq!(snapshot.lookup(&f.scope, now, 1), Lookup::Unknown);
    assert!(Snapshot::new(&f.scope, now, TTL, Coverage::Complete, [(1, 1), (1, 2)]).is_err());
}

#[test]
fn partial_points_preserve_flags_and_never_prove_absence() {
    let f = Fixture::new();
    let now = Instant::now();
    let point = fe::PtoVenta {
        nro: 8,
        emision_tipo: Some("CAE".into()),
        bloqueado: Some("S".into()),
        fch_baja: None,
    };
    let response = fe::FeParamGetPtosVentaResponse {
        fe_param_get_ptos_venta_result: Some(fe::FePtoVentaResponse {
            errors: None,
            events: None,
            result_get: Some(fe::ArrayOfPtoVenta {
                pto_venta: vec![point.clone().into(), Nillable::Nil],
            }),
        }),
    };
    let snapshot = Snapshot::points(&f.scope, now, TTL, Coverage::Complete, response).unwrap();
    assert_eq!(snapshot.lookup(&f.scope, now, 8), Lookup::Found(&point));
    assert_eq!(snapshot.lookup(&f.scope, now, 9), Lookup::Unknown);
    let failure = fe::FeParamGetPtosVentaResponse {
        fe_param_get_ptos_venta_result: None,
    };
    assert!(Snapshot::points(&f.scope, now, TTL, Coverage::Complete, failure).is_err());
}

#[test]
fn validates_typed_activity_catalog_and_ordinary_optional_fields() {
    let f = Fixture::new();
    let now = Instant::now();
    let row = fe::ActividadesTipo {
        id: 123456,
        orden: 1,
        desc: None,
    };
    let response = fe::FeParamGetActividadesResponse {
        fe_param_get_actividades_result: Some(fe::FeActividadesResponse {
            result_get: Some(fe::ArrayOfActividadesTipo {
                actividades_tipo: vec![row.into()],
            }),
            errors: None,
            events: None,
        }),
    };
    let snapshot = Snapshot::activities(&f.scope, now, TTL, Coverage::Complete, response).unwrap();
    let prepare = || f.draft().validate().unwrap();
    let field = OptionalField {
        id: 2,
        value: "00000001",
    };
    let request = prepare()
        .with_activities(&f.scope, &snapshot, now, &[123456])
        .unwrap()
        .with_optional_fields(&[2], &[field])
        .unwrap()
        .request(8, DATE)
        .unwrap();
    let item = value(
        request
            .fe_cae_req
            .unwrap()
            .fe_det_req
            .unwrap()
            .fe_cae_det_request
            .remove(0),
    );
    assert_eq!(
        value(item.actividades.unwrap().actividad.remove(0)).id,
        123456
    );
    assert_eq!(
        value(item.opcionales.unwrap().opcional.remove(0))
            .valor
            .as_deref(),
        Some("00000001")
    );
    for ids in [vec![], vec![12], vec![123456, 123456]] {
        assert!(
            prepare()
                .with_activities(&f.scope, &snapshot, now, &ids)
                .is_err()
        );
    }
    assert!(
        prepare()
            .with_activities(&f.scope, &snapshot, now + TTL, &[123456])
            .is_err()
    );
    for bad in [
        vec![],
        vec![field, field],
        vec![OptionalField { id: 2, value: "1" }],
        vec![OptionalField {
            id: 1801,
            value: "x",
        }],
        vec![OptionalField {
            id: 3,
            value: "x\0",
        }],
    ] {
        assert!(prepare().with_optional_fields(&[2, 3, 1801], &bad).is_err());
    }
    assert!(prepare().with_optional_fields(&[], &[field]).is_err());
}

#[test]
fn buyers_require_exact_shares_and_the_main_recipient() {
    let f = Fixture::new();
    let a = Buyer::cuit(&f.customer).unwrap();
    let b = Buyer::cuil("20123456786").unwrap();
    let issuer = Buyer::cuit(&f.scope.issuer).unwrap();
    let share = |basis_points, buyer| BuyerShare {
        buyer,
        basis_points,
    };
    let prepare = || f.draft().validate().unwrap();
    let owners = [share(6001, &a), share(3999, &b)];
    prepare()
        .with_registered_buyers(&owners, |_| Some(VatStatus::Registered))
        .unwrap();
    assert!(
        prepare()
            .with_registered_buyers(&owners, |person| (person.document_type() == 80)
                .then_some(VatStatus::Registered))
            .is_err()
    );
    assert!(
        prepare()
            .with_registered_buyers(&owners, |_| Some(VatStatus::Exempt))
            .is_err()
    );
    let request = prepare()
        .with_buyers(&owners)
        .unwrap()
        .request(1, DATE)
        .unwrap();
    let item = value(
        request
            .fe_cae_req
            .unwrap()
            .fe_det_req
            .unwrap()
            .fe_cae_det_request
            .remove(0),
    );
    let rows = item
        .compradores
        .unwrap()
        .comprador
        .into_iter()
        .map(value)
        .collect::<Vec<_>>();
    assert_eq!(rows[0].porcentaje.as_str(), "60.01");
    assert_eq!(rows[1].porcentaje.as_str(), "39.99");
    assert_eq!(rows[1].doc_tipo, 86);
    for bad in [
        [share(5001, &a), share(5000, &b)],
        [share(5000, &a), share(4999, &b)],
        [share(4999, &a), share(5001, &b)],
        [share(5000, &a), share(5000, &a)],
        [share(5000, &a), share(5000, &issuer)],
        [share(10000, &a), share(0, &b)],
    ] {
        assert!(prepare().with_buyers(&bad).is_err());
    }
    let services = Concept::Services(ServicePeriod {
        start: DATE,
        end: DATE,
        payment_due: DATE,
    });
    assert!(
        Draft {
            concept: services,
            ..f.draft()
        }
        .validate()
        .unwrap()
        .with_buyers(&owners)
        .is_err()
    );
}

#[test]
fn special_uncategorized_id_requires_its_perception() {
    let f = Fixture::new();
    let id = "23000000000".parse().unwrap();
    let d = Draft {
        voucher: Voucher::InvoiceB,
        recipient: Recipient::Taxpayer(&id, VatStatus::Uncategorized),
        ..f.draft()
    };
    assert!(d.validate().is_err());
    let mut taxes = [Tax {
        id: 1,
        description: None,
        base: "100".parse().unwrap(),
        basis_points: 150,
    }];
    assert!(Draft { taxes: &taxes, ..d }.validate().is_err());
    taxes[0].id = 13;
    assert!(Draft { taxes: &taxes, ..d }.validate().is_ok());
}

fn limit(n: i32) -> Result<Limit, arca_rs_invoicing::Error> {
    Limit::from_response(&fe::FeCompTotXRequestResponse {
        fe_comp_tot_x_request_result: Some(fe::FeRegXReqResponse {
            reg_x_req: n,
            events: None,
            errors: None,
        }),
    })
}
#[test]
fn splits_at_limits_and_series_changes_and_rejects_gaps() {
    let f = Fixture::new();
    let a = f.draft().validate().unwrap();
    let b = Draft {
        point_of_sale: 9,
        ..f.draft()
    }
    .validate()
    .unwrap();
    assert!(limit(0).is_err());
    let limit = limit(2).unwrap();
    let batches = Batch::plan(
        &f.scope,
        limit,
        DATE,
        [(1, &a), (2, &a), (3, &a), (8, &b), (4, &a)],
    )
    .unwrap();
    let headers = batches
        .iter()
        .map(|b| {
            let h = b
                .request(&f.scope)
                .unwrap()
                .fe_cae_req
                .as_ref()
                .unwrap()
                .fe_cab_req
                .as_ref()
                .unwrap();
            (h.pto_vta, h.cant_reg)
        })
        .collect::<Vec<_>>();
    assert_eq!(headers, [(8, 2), (8, 1), (9, 1), (8, 1)]);
    let wrong = Scope {
        revision: 22,
        ..f.scope.clone()
    };
    assert!(batches[0].request(&wrong).is_err());
    assert!(Batch::plan(&f.scope, limit, DATE, [(1, &a), (8, &b), (3, &a)]).is_err());
    assert!(Batch::plan(&f.scope, limit, DATE, [(1, &a), (1, &a)]).is_err());
    let older = Draft {
        issue_date: "20261209",
        ..f.draft()
    }
    .validate()
    .unwrap();
    assert!(Batch::plan(&f.scope, limit, DATE, [(1, &a), (2, &older)]).is_err());
}

fn response_row(n: i64, ok: bool) -> fe::FeCaeDetResponse {
    fe::FeCaeDetResponse {
        concepto: 1,
        doc_tipo: 80,
        doc_nro: 20_000_000_001,
        cbte_desde: n,
        cbte_hasta: n,
        cbte_fch: Some(DATE.into()),
        resultado: Some(if ok { "A" } else { "R" }.into()),
        observaciones: None,
        cae: ok.then(|| "01234567890123".into()),
        cae_fch_vto: ok.then(|| "20261220".into()),
    }
}

fn reply(rows: Vec<fe::FeCaeDetResponse>) -> fe::FeCaeSolicitarResponse {
    fe::FeCaeSolicitarResponse {
        fe_cae_solicitar_result: Some(fe::FeCaeResponse {
            fe_cab_resp: Some(fe::FeCaeCabResponse {
                cuit: 30_000_000_007,
                pto_vta: 8,
                cbte_tipo: 1,
                cant_reg: 3,
                resultado: Some("P".into()),
                reproceso: None,
                fch_proceso: None,
            }),
            fe_det_resp: Some(fe::ArrayOfFecaeDetResponse {
                fe_cae_det_response: rows.into_iter().map(Nillable::Value).collect(),
            }),
            errors: None,
            events: None,
        }),
    }
}

#[test]
fn holds_contradictory_partial_results_and_global_errors_for_reconciliation() {
    let f = Fixture::new();
    let a = f.draft().validate().unwrap();
    let batch = Batch::plan(
        &f.scope,
        limit(3).unwrap(),
        DATE,
        [(4, &a), (5, &a), (6, &a)],
    )
    .unwrap()
    .remove(0);
    let mut partial = reply(vec![
        response_row(6, true),
        response_row(4, true),
        response_row(5, false),
    ]);
    assert!(matches!(
        batch.review(&f.scope, &partial).as_slice(),
        [
            Outcome::Approved(_),
            Outcome::Rejected(_),
            Outcome::Unresolved
        ]
    ));
    let contradictory = reply((4..=6).map(|n| response_row(n, true)).collect());
    assert!(
        batch
            .review(&f.scope, &contradictory)
            .iter()
            .all(|item| matches!(item, Outcome::Unresolved))
    );
    partial.fe_cae_solicitar_result.as_mut().unwrap().errors = Some(fe::ArrayOfErr {
        err: vec![Nillable::Value(fe::Err { code: 1, msg: None })],
    });
    assert!(
        batch
            .review(&f.scope, &partial)
            .iter()
            .all(|item| matches!(item, Outcome::Unresolved))
    );
}

#[test]
fn preserves_approved_rows_in_partial_reordered_and_ambiguous_replies() {
    let f = Fixture::new();
    let a = f.draft().validate().unwrap();
    let batch = Batch::plan(
        &f.scope,
        limit(3).unwrap(),
        DATE,
        [(4, &a), (5, &a), (6, &a)],
    )
    .unwrap()
    .remove(0);
    let response = reply(vec![
        response_row(5, false),
        response_row(4, true),
        response_row(6, false),
    ]);
    let review = batch.review(&f.scope, &response);
    assert!(matches!(
        review.as_slice(),
        [
            Outcome::Approved(_),
            Outcome::Rejected(_),
            Outcome::Unresolved
        ]
    ));
    let wrong = Scope {
        revision: 55,
        ..f.scope.clone()
    };
    assert!(
        batch
            .review(&wrong, &response)
            .iter()
            .all(|s| matches!(s, Outcome::Unresolved))
    );
    for rows in [
        vec![response_row(4, true)],
        vec![
            response_row(4, true),
            response_row(5, true),
            response_row(5, true),
        ],
        vec![
            response_row(4, true),
            fe::FeCaeDetResponse {
                doc_nro: 0,
                ..response_row(5, true)
            },
        ],
        vec![
            response_row(4, true),
            fe::FeCaeDetResponse {
                cae: None,
                ..response_row(5, true)
            },
        ],
        vec![
            response_row(4, true),
            fe::FeCaeDetResponse {
                cae_fch_vto: Some("20261101".into()),
                ..response_row(5, true)
            },
        ],
        vec![response_row(4, true), response_row(i64::MIN, true)],
    ] {
        let response = reply(rows);
        assert!(matches!(
            batch.review(&f.scope, &response).as_slice(),
            [
                Outcome::Approved(_),
                Outcome::Unresolved,
                Outcome::Unresolved
            ]
        ));
    }
}

fn grant_reply() -> fe::FeCaeaGetResponse {
    fe::FeCaeaGetResponse {
        result_get: Some(fe::FeCaeaGet {
            caea: Some(GRANT.into()),
            periodo: 202612,
            orden: 1,
            fch_vig_desde: Some("20261201".into()),
            fch_vig_hasta: Some("20261215".into()),
            fch_tope_inf: Some("20261231".into()),
            fch_proceso: None,
            observaciones: None,
        }),
        errors: None,
        events: None,
    }
}

#[test]
fn caea_next_period_preserves_pending_work_and_handles_calendar_boundaries() {
    assert_eq!(
        Period::containing("20240229").unwrap().following().unwrap(),
        Period::new(202403, 1).unwrap()
    );
    assert_eq!(
        Period::containing("20261231").unwrap().following().unwrap(),
        Period::new(202701, 1).unwrap()
    );
    assert!(Period::containing("99991231").unwrap().following().is_err());
    let f = Fixture::new();
    let period = Period::containing(DATE).unwrap();
    let first = period.grant(&f.scope, &grant_reply()).unwrap();
    let mut next = grant_reply();
    let row = next.result_get.as_mut().unwrap();
    row.orden = 2;
    row.fch_vig_desde = Some("20261216".into());
    row.fch_vig_hasta = Some("20261231".into());
    row.fch_tope_inf = Some("20270108".into());
    let repeated = period.following().unwrap().grant(&f.scope, &next).unwrap();
    next.result_get.as_mut().unwrap().caea = Some("98765432109876".into());
    let second = period.following().unwrap().grant(&f.scope, &next).unwrap();
    let mut original = first.journal(8).unwrap();
    assert_eq!(original.reporting(&f.scope, DATE).unwrap(), Reporting::Open);
    original
        .prepare_usage(
            &f.scope,
            &f.draft().validate().unwrap(),
            1,
            "20261210120000",
            DATE,
        )
        .unwrap();
    assert!(original.advance(&f.scope, &second, "20261215").is_err());
    assert!(original.advance(&f.scope, &repeated, "20261216").is_err());
    let current = original.advance(&f.scope, &second, "20261216").unwrap();
    assert!(original.advance(&f.scope, &second, "20261216").is_err());
    assert_eq!(
        original.reporting(&f.scope, "20261223").unwrap(),
        Reporting::Pending
    );
    assert_eq!(
        original.reporting(&f.scope, "20261224").unwrap(),
        Reporting::Overdue
    );
    original.confirm_usage(&f.scope, &usage_reply()).unwrap();
    assert_eq!(
        original.reporting(&f.scope, "20261224").unwrap(),
        Reporting::Confirmed
    );
    assert_eq!(
        current.reporting(&f.scope, "20261224").unwrap(),
        Reporting::Open
    );
    assert_eq!(
        current.reporting(&f.scope, "20270108").unwrap(),
        Reporting::CheckUnused
    );
    assert_eq!(
        current.reporting(&f.scope, "20270109").unwrap(),
        Reporting::Overdue
    );
}

#[test]
fn only_a_unique_point_and_grant_can_recover_an_uncertain_unused_report() {
    let f = Fixture::new();
    let grant = Period::containing(DATE)
        .unwrap()
        .grant(&f.scope, &grant_reply())
        .unwrap();
    let mut journal = grant.journal(8).unwrap();
    let row = fe::FeCaeaSinMov {
        caea: Some(GRANT.into()),
        pto_vta: 8,
        fch_proceso: None,
    };
    let reply = |rows, errors| fe::FeCaeaSinMovimientoConsultarResponse {
        fe_caea_sin_movimiento_consultar_result: Some(fe::FeCaeaSinMovConsResponse {
            result_get: Some(fe::ArrayOfFecaeaSinMov {
                fe_caea_sin_mov: rows,
            }),
            errors,
            events: None,
        }),
    };
    let good = reply(vec![row.clone().into()], None);
    assert!(journal.recover_unused(&f.scope, &good).is_err());
    journal.prepare_unused(&f.scope, "20261217").unwrap();
    for failed in [
        reply(vec![], None),
        reply(vec![Nillable::Nil], None),
        reply(vec![row.clone().into(), row.clone().into()], None),
        reply(vec![row.clone().into()], Some(rejection())),
        reply(
            vec![
                fe::FeCaeaSinMov {
                    pto_vta: 9,
                    ..row.clone()
                }
                .into(),
            ],
            None,
        ),
        reply(vec![fe::FeCaeaSinMov { caea: None, ..row }.into()], None),
    ] {
        assert!(journal.recover_unused(&f.scope, &failed).is_err());
        assert_eq!(journal.unused_status(), Some(Status::Pending));
    }
    journal.recover_unused(&f.scope, &good).unwrap();
    assert_eq!(journal.unused_status(), Some(Status::Confirmed));
}

#[test]
fn caea_half_month_boundaries_and_grant_matching() {
    let f = Fixture::new();
    let first = Period::new(202612, 1).unwrap();
    assert_eq!(first.query().periodo, 202612);
    assert_eq!(first.query().orden, 1);
    assert!(first.request("20261125").is_err());
    assert!(first.request("20261126").is_ok());
    assert!(first.request("20261215").is_ok());
    assert!(first.request("20261216").is_err());
    assert!(Period::new(202613, 1).is_err());
    assert!(Period::new(202612, 3).is_err());
    let leap = Period::new(202802, 2).unwrap();
    assert!(leap.request("20280229").is_ok());
    assert!(leap.request("20280301").is_err());
    assert!(leap.grant(&f.scope, &grant_reply()).is_err());
    let mut incomplete = grant_reply();
    incomplete.result_get.as_mut().unwrap().caea = None;
    assert!(first.grant(&f.scope, &incomplete).is_err());
    let mut wrong_end = grant_reply();
    wrong_end.result_get.as_mut().unwrap().fch_vig_hasta = Some("20261231".into());
    assert!(first.grant(&f.scope, &wrong_end).is_err());
    let grant = first.grant(&f.scope, &grant_reply()).unwrap();
    assert!(grant.covers("20261201").unwrap());
    assert!(grant.covers("20261215").unwrap());
    assert!(!grant.covers("20261216").unwrap());
    assert!(grant.journal(0).is_err());
    assert!(!format!("{grant:?}").contains(GRANT));
}

fn usage_reply() -> fe::FeCaeaRegInformativoResponse {
    fe::FeCaeaRegInformativoResponse {
        fe_caea_reg_informativo_result: Some(fe::FeCaeaResponse {
            fe_cab_resp: Some(fe::FeCaeaCabResponse {
                cuit: 30_000_000_007,
                pto_vta: 8,
                cbte_tipo: 1,
                cant_reg: 1,
                fch_proceso: None,
                resultado: Some("A".into()),
                reproceso: None,
            }),
            fe_det_resp: Some(fe::ArrayOfFecaeaDetResponse {
                fe_caea_det_response: vec![
                    fe::FeCaeaDetResponse {
                        concepto: 1,
                        doc_tipo: 80,
                        doc_nro: 20_000_000_001,
                        cbte_desde: 1,
                        cbte_hasta: 1,
                        cbte_fch: Some(DATE.into()),
                        resultado: Some("A".into()),
                        observaciones: None,
                        caea: Some(GRANT.into()),
                    }
                    .into(),
                ],
            }),
            errors: None,
            events: None,
        }),
    }
}

#[test]
fn contingency_tracks_pending_reports_and_requires_an_exact_reply() {
    let f = Fixture::new();
    let invoice = f.draft().validate().unwrap();
    let grant = Period::new(202612, 1)
        .unwrap()
        .grant(&f.scope, &grant_reply())
        .unwrap();
    let mut journal = grant.journal(8).unwrap();
    let stamp = "20261210123456";
    for (generated, submitted) in [
        (stamp, "20261201"),
        (stamp, "20261209"),
        (stamp, "20261224"),
        ("20261210250000", DATE),
        ("20261211123456", DATE),
        ("202612101234", DATE),
    ] {
        assert!(
            journal
                .prepare_usage(&f.scope, &invoice, 1, generated, submitted)
                .is_err()
        );
    }
    assert_eq!(journal.pending(), 0);
    let request = journal
        .prepare_usage(&f.scope, &invoice, 1, stamp, "20261223")
        .unwrap();
    let detail = value(
        request
            .fe_caea_reg_inf_req
            .unwrap()
            .fe_det_req
            .unwrap()
            .fe_caea_det_request
            .remove(0),
    );
    assert_eq!(detail.caea.as_deref(), Some(GRANT));
    assert_eq!(detail.cbte_fch_hs_gen.as_deref(), Some(stamp));
    assert_eq!(detail.imp_total.as_str(), "121.00");
    assert!(
        journal
            .prepare_usage(&f.scope, &invoice, 1, stamp, "20261223")
            .is_err()
    );
    assert!(journal.prepare_unused(&f.scope, "20261223").is_err());
    assert_eq!(journal.pending(), 1);
    let mut wrong = usage_reply();
    wrong
        .fe_caea_reg_informativo_result
        .as_mut()
        .unwrap()
        .fe_cab_resp
        .as_mut()
        .unwrap()
        .pto_vta = 9;
    assert!(journal.confirm_usage(&f.scope, &wrong).is_err());
    assert_eq!(journal.status(Voucher::InvoiceA, 1), Some(Status::Pending));
    journal.confirm_usage(&f.scope, &usage_reply()).unwrap();
    assert_eq!(journal.pending(), 0);
    assert_eq!(
        journal.status(Voucher::InvoiceA, 1),
        Some(Status::Confirmed)
    );
    assert!(journal.prepare_unused(&f.scope, "20261223").is_err());
}

#[test]
fn no_activity_requires_closed_period_deadline_and_exact_confirmation() {
    let f = Fixture::new();
    let mut response = grant_reply();
    response.result_get.as_mut().unwrap().fch_tope_inf = Some("20261218".into());
    let grant = Period::new(202612, 1)
        .unwrap()
        .grant(&f.scope, &response)
        .unwrap();
    let mut journal = grant.journal(8).unwrap();
    assert!(journal.prepare_unused(&f.scope, "20261215").is_err());
    assert!(journal.prepare_unused(&f.scope, "20261219").is_err());
    let report = journal.prepare_unused(&f.scope, "20261218").unwrap();
    assert_eq!(report.caea.as_deref(), Some(GRANT));
    assert_eq!(journal.query_unused().pto_vta, 8);
    assert_eq!(journal.unused_status(), Some(Status::Pending));
    assert!(journal.prepare_unused(&f.scope, "20261218").is_err());
    let invoice = f.draft().validate().unwrap();
    assert!(
        journal
            .prepare_usage(&f.scope, &invoice, 1, "20261210123456", "20261218")
            .is_err()
    );
    let mut result = fe::FeCaeaSinMovimientoInformarResponse {
        fe_caea_sin_movimiento_informar_result: Some(fe::FeCaeaSinMovResponse {
            caea: Some(GRANT.into()),
            pto_vta: 9,
            resultado: Some("A".into()),
            errors: None,
            events: None,
            fch_proceso: None,
        }),
    };
    assert!(journal.confirm_unused(&f.scope, &result).is_err());
    result
        .fe_caea_sin_movimiento_informar_result
        .as_mut()
        .unwrap()
        .pto_vta = 8;
    journal.confirm_unused(&f.scope, &result).unwrap();
    assert_eq!(journal.unused_status(), Some(Status::Confirmed));
}

fn point(nro: i32) -> fe::PtoVenta {
    fe::PtoVenta {
        nro,
        emision_tipo: Some("CAE".into()),
        bloqueado: Some("N".into()),
        fch_baja: None,
    }
}

#[test]
fn compares_full_wsfe_lists_by_number_preserving_review_reasons() {
    use arca_rs_invoicing::catalog::PointFinding as F;
    let f = Fixture::new();
    let now = Instant::now();
    let mut wsfe: Vec<_> = (1..=6).map(point).collect();
    wsfe[1].bloqueado = Some("S".into());
    wsfe[2].fch_baja = Some("20261201".into());
    wsfe[3].emision_tipo = None;
    let mut export = wsfe.clone();
    export.pop();
    export[4].emision_tipo = Some("CAEA".into());
    export.push(point(7));
    export.reverse();
    let snapshot = Snapshot::point_export(&f.scope, now, TTL, wsfe).unwrap();
    let portal = Snapshot::point_export(&f.scope, now, TTL, export).unwrap();
    let result = snapshot.compare_points(&f.scope, now, &portal).unwrap();
    assert_eq!(result.len(), 7);
    let findings: Vec<_> = result
        .iter()
        .map(|entry| (entry.number, entry.finding))
        .collect();
    assert_eq!(
        findings,
        [
            (1, F::Consistent),
            (2, F::Blocked),
            (3, F::Deactivated),
            (4, F::Unknown),
            (5, F::Different),
            (6, F::OnlyInWsfe),
            (7, F::OnlyInExport)
        ]
    );
    assert!(!format!("{result:?}").contains("number"));
}

#[test]
fn never_reconciles_an_empty_partial_stale_or_misidentified_catalog() {
    let f = Fixture::new();
    let now = Instant::now();
    let current = Snapshot::point_export(&f.scope, now, TTL, [point(1)]).unwrap();
    assert!(Snapshot::point_export(&f.scope, now, TTL, []).is_err());
    assert!(Snapshot::point_export(&f.scope, now, TTL, [point(1), point(1)]).is_err());
    assert!(Snapshot::point_export(&f.scope, now, TTL, [point(-1)]).is_err());
    assert!(
        current
            .compare_points(&f.scope, now + TTL, &current)
            .is_err()
    );
    let other = Scope {
        revision: f.scope.revision + 1,
        ..f.scope.clone()
    };
    let replacement = Snapshot::point_export(&other, now, TTL, [point(1)]).unwrap();
    assert!(current.compare_points(&f.scope, now, &replacement).is_err());
    for invalid in [
        Snapshot::new(&f.scope, now, TTL, Coverage::Partial, [(1, point(1))]).unwrap(),
        Snapshot::new(&f.scope, now, TTL, Coverage::Complete, [(2, point(1))]).unwrap(),
        Snapshot::new(&f.scope, now, TTL, Coverage::Complete, []).unwrap(),
    ] {
        assert!(invalid.compare_points(&f.scope, now, &current).is_err());
        assert!(current.compare_points(&f.scope, now, &invalid).is_err());
    }
}

#[test]
fn an_empty_wsfe_reply_cannot_establish_an_absent_point() {
    let f = Fixture::new();
    let now = Instant::now();
    let response = fe::FeParamGetPtosVentaResponse {
        fe_param_get_ptos_venta_result: Some(fe::FePtoVentaResponse {
            errors: None,
            events: None,
            result_get: Some(fe::ArrayOfPtoVenta { pto_venta: vec![] }),
        }),
    };
    let snapshot = Snapshot::points(&f.scope, now, TTL, Coverage::Complete, response).unwrap();
    assert_eq!(snapshot.lookup(&f.scope, now, 1), Lookup::Unknown);
}

#[test]
fn export_only_points_before_between_and_after_wsfe_rows_keep_numeric_order() {
    use arca_rs_invoicing::catalog::PointFinding as F;
    let f = Fixture::new();
    let now = Instant::now();
    let wsfe = Snapshot::point_export(&f.scope, now, TTL, [point(3), point(5)]).unwrap();
    let export = Snapshot::point_export(&f.scope, now, TTL, [6, 1, 2, 3, 4].map(point)).unwrap();
    let report = wsfe.compare_points(&f.scope, now, &export).unwrap();
    assert_eq!(
        report.iter().map(|e| e.number).collect::<Vec<_>>(),
        [1, 2, 3, 4, 5, 6]
    );
    assert_eq!(
        report.iter().map(|e| e.finding).collect::<Vec<_>>(),
        [
            F::OnlyInExport,
            F::OnlyInExport,
            F::Consistent,
            F::OnlyInExport,
            F::OnlyInWsfe,
            F::OnlyInExport
        ]
    );
}

fn consultation(row: fe::FeCaeDetRequest) -> fe::FeCompConsultarResponse {
    fe::FeCompConsultarResponse {
        fe_comp_consultar_result: Some(fe::FeCompConsultaResponse {
            events: None,
            errors: None,
            result_get: Some(fe::FeCompConsResponse {
                concepto: row.concepto,
                doc_tipo: row.doc_tipo,
                doc_nro: row.doc_nro,
                cbte_desde: row.cbte_desde,
                cbte_hasta: row.cbte_hasta,
                cbte_fch: row.cbte_fch,
                imp_total: row.imp_total,
                imp_tot_conc: row.imp_tot_conc,
                imp_neto: row.imp_neto,
                imp_op_ex: row.imp_op_ex,
                imp_trib: row.imp_trib,
                imp_iva: row.imp_iva,
                fch_serv_desde: row.fch_serv_desde,
                fch_serv_hasta: row.fch_serv_hasta,
                fch_vto_pago: row.fch_vto_pago,
                mon_id: row.mon_id,
                mon_cotiz: row.mon_cotiz,
                can_mis_mon_ext: row.can_mis_mon_ext,
                condicion_iva_receptor_id: row.condicion_iva_receptor_id,
                cbtes_asoc: row.cbtes_asoc,
                tributos: row.tributos,
                iva: row.iva,
                opcionales: row.opcionales,
                compradores: row.compradores,
                periodo_asoc: row.periodo_asoc,
                actividades: row.actividades,
                resultado: Some("A".into()),
                cod_autorizacion: Some(GRANT.into()),
                emision_tipo: Some("CAE".into()),
                fch_vto: Some("20261220".into()),
                fch_proceso: None,
                observaciones: None,
                pto_vta: 8,
                cbte_tipo: 1,
            }),
        }),
    }
}

fn options(ids: &[u16]) -> fe::FeParamGetTiposOpcionalResponse {
    fe::FeParamGetTiposOpcionalResponse {
        fe_param_get_tipos_opcional_result: Some(fe::OpcionalTipoResponse {
            errors: None,
            events: None,
            result_get: Some(fe::ArrayOfOpcionalTipo {
                opcional_tipo: ids
                    .iter()
                    .map(|id| {
                        fe::OpcionalTipo {
                            id: Some(id.to_string()),
                            desc: None,
                            fch_desde: Some(DATE.into()),
                            fch_hasta: None,
                        }
                        .into()
                    })
                    .collect(),
            }),
        }),
    }
}
fn options_of(d: arca_rs_invoicing::Validated<'_>) -> Vec<(String, String)> {
    let row = value(
        d.request(1, DATE)
            .unwrap()
            .fe_cae_req
            .unwrap()
            .fe_det_req
            .unwrap()
            .fe_cae_det_request
            .remove(0),
    );
    row.opcionales
        .unwrap()
        .opcional
        .into_iter()
        .map(value)
        .map(|v| (v.id.unwrap(), v.valor.unwrap()))
        .collect()
}

#[test]
fn residential_options_are_complete_and_cannot_be_replaced_accidentally() {
    let f = Fixture::new();
    let buyer = Buyer::dni(12_345_678).unwrap();
    let prepare = || {
        Draft {
            voucher: Voucher::InvoiceB,
            recipient: Recipient::Consumer(&buyer),
            concept: Concept::Services(ServicePeriod {
                start: DATE,
                end: DATE,
                payment_due: DATE,
            }),
            ..f.draft()
        }
        .validate()
        .unwrap()
    };
    let catalog = options(&[17, 1801, 1802]);
    let owner = Landlord {
        cuit: &f.customer,
        name: "Persona de prueba",
    };
    let second_id = "20123456786".parse().unwrap();
    let second = Landlord {
        cuit: &second_id,
        name: "Otra persona",
    };
    let apply = |rows: &[Landlord<'_>]| {
        prepare().with_residential_rental(&catalog, RentalBilling::Intermediary, rows)
    };
    let emitted = options_of(apply(&[owner, second]).unwrap());
    assert_eq!(
        emitted.iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>(),
        ["17", "1801", "1802", "1801", "1802"]
    );
    assert_eq!(emitted[0].1, "1");
    assert_eq!(emitted[4].1, second.name);
    let direct = prepare()
        .with_residential_rental(&options(&[17]), RentalBilling::Direct, &[])
        .unwrap();
    assert_eq!(options_of(direct), [("17".into(), "2".into())]);
    assert!(apply(&[]).is_err());
    assert!(apply(&[owner, owner]).is_err());
    assert!(
        apply(&[Landlord {
            cuit: &f.scope.issuer,
            ..owner
        }])
        .is_err()
    );
    assert!(
        apply(&[Landlord {
            name: &"a".repeat(101),
            ..owner
        }])
        .is_err()
    );
    assert!(
        apply(&[Landlord {
            name: "X\nY",
            ..owner
        }])
        .is_err()
    );
    assert!(
        prepare()
            .with_residential_rental(&options(&[17, 1801]), RentalBilling::Direct, &[owner])
            .is_err()
    );
    assert!(
        f.draft()
            .validate()
            .unwrap()
            .with_residential_rental(&catalog, RentalBilling::Direct, &[])
            .is_err()
    );
    assert!(
        apply(&[owner])
            .unwrap()
            .with_optional_fields(
                &[2],
                &[OptionalField {
                    id: 2,
                    value: "00000001"
                }]
            )
            .is_err()
    );
    assert!(!format!("{owner:?}").contains(owner.name));
}

#[test]
fn surety_options_bind_the_issuer_and_preserve_paired_leading_zeros() {
    let f = Fixture::new();
    let point = SuretyPoint {
        issuer: &f.scope.issuer,
        number: 8,
    };
    let entry = SuretyPolicy {
        policy: "0001",
        endorsement: "0002",
    };
    let catalog = options(&[2901, 2902]);
    let apply = |point, rows: &[SuretyPolicy<'_>]| {
        f.draft()
            .validate()
            .unwrap()
            .with_surety(&catalog, point, rows)
    };
    let emitted = options_of(apply(point, &[entry, entry]).unwrap());
    assert_eq!(emitted[0], ("2901".into(), "0001".into()));
    assert_eq!(emitted[3], ("2902".into(), "0002".into()));
    assert!(apply(point, &[]).is_err());
    assert!(
        apply(
            SuretyPoint {
                issuer: &f.customer,
                ..point
            },
            &[entry]
        )
        .is_err()
    );
    assert!(apply(SuretyPoint { number: 9, ..point }, &[entry]).is_err());
    for value in ["", &"0".repeat(31), "E/4"] {
        assert!(
            apply(
                point,
                &[SuretyPolicy {
                    endorsement: value,
                    ..entry
                }]
            )
            .is_err()
        );
    }
    assert!(apply(point, &[entry; 3000]).is_ok());
    assert!(apply(point, &[entry; 3001]).is_err());
    assert!(
        f.draft()
            .validate()
            .unwrap()
            .with_surety(&options(&[2901]), point, &[entry])
            .is_err()
    );
}

fn type_catalog(ids: &[i32]) -> fe::FeParamGetTiposCbteResponse {
    fe::FeParamGetTiposCbteResponse {
        fe_param_get_tipos_cbte_result: Some(fe::CbteTipoResponse {
            errors: None,
            events: None,
            result_get: Some(fe::ArrayOfCbteTipo {
                cbte_tipo: ids
                    .iter()
                    .map(|id| {
                        fe::CbteTipo {
                            id: *id,
                            desc: Some("Test".into()),
                            fch_desde: Some("20251201".into()),
                            fch_hasta: None,
                        }
                        .into()
                    })
                    .collect(),
            }),
        }),
    }
}

#[test]
fn wsfe_note_links_require_the_whole_original_and_an_active_regime() {
    use arca_rs_invoicing::regimes::Regime;
    let f = Fixture::new();
    let invoice = f.draft().validate().unwrap();
    let original = consultation(value(
        invoice
            .request(7, DATE)
            .unwrap()
            .fe_cae_req
            .unwrap()
            .fe_det_req
            .unwrap()
            .fe_cae_det_request
            .remove(0),
    ));
    let references = [Reference {
        issuer: &f.scope.issuer,
        voucher: Voucher::InvoiceA,
        point_of_sale: 8,
        number: 7,
        issue_date: DATE,
        currency: "PES",
    }];
    let note = Draft {
        voucher: Voucher::CreditA,
        associated: Some(Associated::Vouchers(&references)),
        ..f.draft()
    }
    .validate()
    .unwrap();
    note.check_originals(&f.scope, std::slice::from_ref(&original))
        .unwrap();
    assert!(note.check_originals(&f.scope, &[]).is_err());
    let mut bad = original.clone();
    bad.fe_comp_consultar_result
        .as_mut()
        .unwrap()
        .result_get
        .as_mut()
        .unwrap()
        .doc_nro += 1;
    assert!(
        note.check_originals(&f.scope, std::slice::from_ref(&bad))
            .is_err()
    );
    let request = note.request(4, DATE).unwrap();
    let catalog = type_catalog(&[1, 3, 51, 53, 60, 63]);
    Regime::DeclaredAccountA
        .check_note(
            &f.scope,
            &catalog,
            &request,
            std::slice::from_ref(&original),
        )
        .unwrap();
    assert!(
        Regime::OrdinaryA
            .check_note(&f.scope, &catalog, &request, std::slice::from_ref(&bad))
            .is_err()
    );
    assert!(
        Regime::WithholdingA
            .check_note(
                &f.scope,
                &catalog,
                &request,
                std::slice::from_ref(&original)
            )
            .is_err()
    );
    let second = consultation(value(
        invoice
            .request(8, DATE)
            .unwrap()
            .fe_cae_req
            .unwrap()
            .fe_det_req
            .unwrap()
            .fe_cae_det_request
            .remove(0),
    ));
    let links = [
        references[0],
        Reference {
            number: 8,
            ..references[0]
        },
    ];
    let multi = Draft {
        voucher: Voucher::CreditA,
        associated: Some(Associated::Vouchers(&links)),
        ..f.draft()
    }
    .validate()
    .unwrap();
    let mut multi_request = multi.request(4, DATE).unwrap();
    let mut reads = [original.clone(), second];
    multi.check_originals(&f.scope, &reads).unwrap();
    Regime::OrdinaryA
        .check_note(&f.scope, &catalog, &multi_request, &reads)
        .unwrap();
    reads.reverse();
    assert!(
        Regime::OrdinaryA
            .check_note(&f.scope, &catalog, &multi_request, &reads)
            .is_err()
    );
    let Nillable::Value(row) = &mut multi_request
        .fe_cae_req
        .as_mut()
        .unwrap()
        .fe_det_req
        .as_mut()
        .unwrap()
        .fe_cae_det_request[0]
    else {
        unreachable!()
    };
    let links = &mut row.cbtes_asoc.as_mut().unwrap().cbte_asoc;
    links[1] = links[0].clone();
    reads[0] = original.clone();
    assert!(
        Regime::OrdinaryA
            .check_note(&f.scope, &catalog, &multi_request, &reads)
            .is_err()
    );
    for (regime, source, code) in [
        (Regime::WithholdingA, 51, 53),
        (Regime::OrdinaryA, 60, 3),
        (Regime::OrdinaryA, 63, 3),
    ] {
        let mut request = request.clone();
        let req = request.fe_cae_req.as_mut().unwrap();
        req.fe_cab_req.as_mut().unwrap().cbte_tipo = code;
        let Nillable::Value(row) = &mut req.fe_det_req.as_mut().unwrap().fe_cae_det_request[0]
        else {
            unreachable!()
        };
        let Nillable::Value(link) = &mut row.cbtes_asoc.as_mut().unwrap().cbte_asoc[0] else {
            unreachable!()
        };
        link.tipo = source;
        let mut read = original.clone();
        read.fe_comp_consultar_result
            .as_mut()
            .unwrap()
            .result_get
            .as_mut()
            .unwrap()
            .cbte_tipo = source;
        regime
            .check_note(&f.scope, &catalog, &request, std::slice::from_ref(&read))
            .unwrap();
        assert!(
            regime
                .check_note(
                    &f.scope,
                    &type_catalog(&[code]),
                    &request,
                    std::slice::from_ref(&read)
                )
                .is_err()
        );
    }
}

#[test]
fn batch_distinguishes_approval_observation_rejection_pending_and_lookup_conflict() {
    let f = Fixture::new();
    let invoice = f.draft().validate().unwrap();
    let batch = Batch::plan(
        &f.scope,
        limit(3).unwrap(),
        DATE,
        [(7, &invoice), (8, &invoice), (9, &invoice)],
    )
    .unwrap()
    .remove(0);
    let notes = fe::ArrayOfObs {
        obs: vec![
            fe::Obs {
                code: 1,
                msg: Some("Test".into()),
            }
            .into(),
        ],
    };
    let mut row = response_row(7, true);
    row.observaciones = Some(notes.clone());
    let response = reply(vec![row, response_row(8, false), response_row(9, false)]);
    let decisions = batch
        .review(&f.scope, &response)
        .into_iter()
        .map(Outcome::decision)
        .collect::<Vec<_>>();
    assert_eq!(
        decisions,
        [Decision::Observed, Decision::Rejected, Decision::Pending]
    );
    assert_eq!(
        batch
            .lookup(&f.scope, 9)
            .unwrap()
            .fe_comp_cons_req
            .unwrap()
            .cbte_nro,
        9
    );
    assert!(batch.lookup(&f.scope, 6).is_err());
    assert!(batch.lookup(&f.scope, 10).is_err());
    let mut read = consultation(value(
        invoice
            .request(9, DATE)
            .unwrap()
            .fe_cae_req
            .unwrap()
            .fe_det_req
            .unwrap()
            .fe_cae_det_request
            .remove(0),
    ));
    assert_eq!(
        batch.recovery_status(&f.scope, 9, &read),
        Decision::Approved
    );
    assert_eq!(batch.recovery_status(&f.scope, 8, &read), Decision::Pending);
    assert_eq!(
        batch.recovery_status(
            &Scope {
                revision: 8,
                ..f.scope.clone()
            },
            9,
            &read
        ),
        Decision::Pending
    );
    read.fe_comp_consultar_result
        .as_mut()
        .unwrap()
        .result_get
        .as_mut()
        .unwrap()
        .observaciones = Some(notes);
    assert_eq!(
        batch.recovery_status(&f.scope, 9, &read),
        Decision::Observed
    );
    assert_eq!(
        batch
            .recover(&f.scope, 9, &read)
            .unwrap()
            .cod_autorizacion
            .as_deref(),
        Some(GRANT)
    );
    read.fe_comp_consultar_result
        .as_mut()
        .unwrap()
        .result_get
        .as_mut()
        .unwrap()
        .imp_total = 999.into();
    assert_eq!(
        batch.recovery_status(&f.scope, 9, &read),
        Decision::Conflict
    );
    assert!(batch.recover(&f.scope, 9, &read).is_err());
    read.fe_comp_consultar_result.as_mut().unwrap().errors = Some(rejection());
    assert_eq!(batch.recovery_status(&f.scope, 9, &read), Decision::Pending);
}

#[test]
fn contingency_reconciles_exactly_one_grant_and_payload_without_reissuing() {
    let f = Fixture::new();
    let invoice = f.draft().validate().unwrap();
    let grant = Period::new(202612, 1)
        .unwrap()
        .grant(&f.scope, &grant_reply())
        .unwrap();
    let mut journal = grant.journal(8).unwrap();
    journal
        .prepare_usage(&f.scope, &invoice, 1, "20261210123456", "20261223")
        .unwrap();
    assert!(journal.usage_lookup(&f.scope, Voucher::InvoiceA, 1).is_ok());
    assert!(
        journal
            .usage_lookup(&f.scope, Voucher::InvoiceA, 2)
            .is_err()
    );
    assert_eq!(
        journal.usage_decision(&f.scope, &usage_reply()),
        Decision::Approved
    );
    let mut ack = usage_reply();
    let data = ack.fe_caea_reg_informativo_result.as_mut().unwrap();
    data.fe_cab_resp.as_mut().unwrap().resultado = Some("R".into());
    let Nillable::Value(row) = &mut data.fe_det_resp.as_mut().unwrap().fe_caea_det_response[0]
    else {
        unreachable!()
    };
    row.resultado = Some("R".into());
    assert_eq!(journal.usage_decision(&f.scope, &ack), Decision::Rejected);
    assert!(journal.confirm_usage(&f.scope, &ack).is_err());
    let mut read = consultation(value(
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
    assert_eq!(
        journal.recover_usage(&f.scope, Voucher::InvoiceA, 1, &read),
        Decision::Pending
    );
    read.fe_comp_consultar_result
        .as_mut()
        .unwrap()
        .result_get
        .as_mut()
        .unwrap()
        .emision_tipo = Some("CAEA".into());
    assert_eq!(
        journal.recover_usage(&f.scope, Voucher::InvoiceA, 1, &read),
        Decision::Conflict
    );
    let row = read
        .fe_comp_consultar_result
        .as_mut()
        .unwrap()
        .result_get
        .as_mut()
        .unwrap();
    row.fch_vto = Some("20261215".into());
    row.imp_total = 999.into();
    assert_eq!(
        journal.recover_usage(&f.scope, Voucher::InvoiceA, 1, &read),
        Decision::Conflict
    );
    assert_eq!(journal.pending(), 1);
    let row = read
        .fe_comp_consultar_result
        .as_mut()
        .unwrap()
        .result_get
        .as_mut()
        .unwrap();
    row.imp_total = "121.00".parse().unwrap();
    row.observaciones = Some(fe::ArrayOfObs {
        obs: vec![fe::Obs { code: 1, msg: None }.into()],
    });
    assert_eq!(
        journal.recover_usage(&f.scope, Voucher::InvoiceA, 1, &read),
        Decision::Observed
    );
    assert_eq!(journal.pending(), 0);
    assert_eq!(journal.usage_decision(&f.scope, &ack), Decision::Pending);
}
