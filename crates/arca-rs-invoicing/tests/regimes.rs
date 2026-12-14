//! Electronic transition checks use synthetic records and no service client.
use arca_rs::{Nillable, services::wsfev1 as fe};
use arca_rs_invoicing::regimes::{ArchivedClass, Kind, Regime, Reprint};

const OLD: &str = "20251130";
const CURRENT: &str = "20251201";

fn types(ids: &[i32]) -> fe::FeParamGetTiposCbteResponse {
    fe::FeParamGetTiposCbteResponse {
        fe_param_get_tipos_cbte_result: Some(fe::CbteTipoResponse {
            result_get: Some(fe::ArrayOfCbteTipo {
                cbte_tipo: ids
                    .iter()
                    .map(|&id| {
                        Nillable::Value(fe::CbteTipo {
                            id,
                            desc: Some("Synthetic type".into()),
                            fch_desde: Some(CURRENT.into()),
                            fch_hasta: None,
                        })
                    })
                    .collect(),
            }),
            errors: None,
            events: None,
        }),
    }
}

#[test]
fn select_the_authorized_variant_even_when_two_share_codes() {
    let kinds = [
        Kind::Invoice,
        Kind::Debit,
        Kind::Credit,
        Kind::Receipt,
        Kind::SalesAccount,
        Kind::Settlement,
    ];
    for (regime, codes) in [
        (Regime::OrdinaryA, [1, 2, 3, 4, 60, 63]),
        (Regime::DeclaredAccountA, [1, 2, 3, 4, 60, 63]),
        (Regime::OrdinaryB, [6, 7, 8, 9, 61, 64]),
        (Regime::WithholdingA, [51, 52, 53, 54, 58, 59]),
    ] {
        let catalog = types(&codes);
        for (kind, code) in kinds.into_iter().zip(codes) {
            let actual = regime.wsfe_code(kind, CURRENT, &catalog);
            if matches!(code, 58 | 59) {
                assert!(actual.is_err());
            } else {
                assert_eq!(actual.unwrap(), code);
            }
        }
    }
    assert_eq!(Regime::OrdinaryA.legend(), None);
    assert_eq!(
        Regime::DeclaredAccountA.legend(),
        Some("PAGO EN CBU INFORMADA")
    );
    assert_eq!(
        Regime::WithholdingA.legend(),
        Some("OPERACIÓN SUJETA A RETENCIÓN")
    );
}

#[test]
fn missing_duplicate_rejected_and_early_types_are_inconclusive() {
    let check = |catalog: &fe::FeParamGetTiposCbteResponse| {
        Regime::WithholdingA.wsfe_code(Kind::Invoice, CURRENT, catalog)
    };
    assert!(check(&types(&[1])).is_err());
    assert!(check(&types(&[51, 51])).is_err());
    let mut rejected = types(&[51]);
    rejected
        .fe_param_get_tipos_cbte_result
        .as_mut()
        .unwrap()
        .errors = Some(fe::ArrayOfErr {
        err: vec![Nillable::Nil],
    });
    assert!(check(&rejected).is_err());
    assert!(
        Regime::WithholdingA
            .wsfe_code(Kind::Invoice, OLD, &types(&[51]))
            .is_err()
    );
}

#[test]
fn reprints_only_borrow_the_original_rendering_across_the_cutoff() {
    let original = b"synthetic M";
    for code in 51..=54 {
        let old = Reprint::from_archive(ArchivedClass::HistoricalM, OLD, code, original).unwrap();
        assert!(std::ptr::eq(old.as_bytes(), original.as_slice()));
        assert!(!format!("{old:?}").contains("synthetic"));
        assert!(Reprint::from_archive(ArchivedClass::WithholdingA, OLD, code, original).is_err());
        assert!(
            Reprint::from_archive(ArchivedClass::HistoricalM, CURRENT, code, original).is_err()
        );
        let new = Reprint::from_archive(ArchivedClass::WithholdingA, CURRENT, code, b"synthetic A")
            .unwrap();
        assert_eq!(new.as_bytes(), b"synthetic A");
    }
    assert!(Reprint::from_archive(ArchivedClass::HistoricalM, OLD, 1, original).is_err());
    assert!(Reprint::from_archive(ArchivedClass::HistoricalM, OLD, 51, b"").is_err());
}
