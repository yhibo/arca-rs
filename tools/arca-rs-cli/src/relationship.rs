//! Manual steps only. Stages are declared by an operator, never inferred grants.
use super::{Failure, Result, preflight};
use serde_json::json;

pub(super) fn guide(args: &[&str]) -> Result<String> {
    let (kind, stage, actor, next, diagnostic) = match args {
        [kind @ ("portal" | "certificates"), stage] => {
            let (actor, next) = match (*kind, *stage) {
                ("certificates", "missing") => {
                    ("administrator", "review_certificate_management_relation")
                }
                (_, "pending") => ("recipient", "review_interactive_designation"),
                (_, "accepted") => (
                    "recipient",
                    "sign_in_again_check_represented_party_and_service",
                ),
                (_, "visible") => ("recipient", "confirm_interactive_scope_only"),
                _ => return Err(Failure::Usage),
            };
            (*kind, *stage, actor, next, None)
        }
        ["delegate", stage, service, op] => {
            let read = preflight::plan("production", service, op)?;
            // A generic public response cannot exercise the association. Only
            // suggest an authenticated read with a known production audience.
            if read["routing"] != "production_catalog"
                || read["authentication"] != "wsaa"
                || read["effect"] != "read"
                || !matches!(read["audience"].as_str(), Some(id) if !id.is_empty() && id != "explicit_id_required")
            {
                return Err(Failure::Input);
            }
            let (actor, next) = match *stage {
                "new" => ("issuer_administrator", "review_issuer_service_and_delegate"),
                "pending" => ("delegate_administrator", "review_webservice_designation"),
                "accepted" => (
                    "delegate_administrator",
                    "review_original_issuer_and_delegate_certificate",
                ),
                "linked" => ("operator", "obtain_explicit_permission_before_diagnostic"),
                _ => return Err(Failure::Usage),
            };
            ("delegate", *stage, actor, next, Some(read))
        }
        _ => return Err(Failure::Usage),
    };
    let result = json!({
        "environment": "production", "kind": kind, "reported_stage": stage,
        "actor": actor, "next_manual_step": next, "diagnostic": diagnostic,
        "grant": "unchecked", "submitted": false
    });
    Ok(format!("{result}\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interactive_designation_never_suggests_a_webservice_call() {
        for kind in ["portal", "certificates"] {
            for stage in ["pending", "accepted", "visible"] {
                let data: serde_json::Value =
                    serde_json::from_str(&guide(&[kind, stage]).unwrap()).unwrap();
                assert!(data["diagnostic"].is_null());
                assert_eq!(data["grant"], "unchecked");
                assert_eq!(data["submitted"], false);
            }
            assert_eq!(guide(&[kind, "linked"]), Err(Failure::Usage));
        }
        assert!(guide(&["certificates", "missing"]).is_ok());
        assert_eq!(guide(&["portal", "missing"]), Err(Failure::Usage));
    }

    #[test]
    fn certificate_binding_is_separate_from_acceptance() {
        for (stage, next) in [
            ("new", "review_issuer_service_and_delegate"),
            ("pending", "review_webservice_designation"),
            (
                "accepted",
                "review_original_issuer_and_delegate_certificate",
            ),
            ("linked", "obtain_explicit_permission_before_diagnostic"),
        ] {
            let plan = guide(&["delegate", stage, "wsfev1", "FEParamGetTiposMonedas"]).unwrap();
            let data: serde_json::Value = serde_json::from_str(&plan).unwrap();
            assert_eq!(data["next_manual_step"], next);
            assert_eq!(data["diagnostic"]["audience"], "wsfe");
            assert_eq!(data["grant"], "unchecked");
            assert_eq!(data["submitted"], false);
        }
    }

    #[test]
    fn public_operations_writes_and_unknowns_are_not_diagnostics() {
        for (service, op) in [
            ("wsfev1", "FEDummy"),
            ("wsfev1", "FECAESolicitar"),
            ("wsaa", "loginCms"),
            ("setiws-pago-api", "GET /dummy"),
            ("wsfev1", "unknown"),
            ("unknown", "secret"),
        ] {
            assert_eq!(
                guide(&["delegate", "new", service, op]),
                Err(Failure::Input)
            );
        }
    }
}
