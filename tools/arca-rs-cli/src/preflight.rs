//! Read only the build-time service and dispatch catalogs. A historical
//! result or a public status endpoint can never establish a current grant.
use super::{Failure, Result};

// Reviewed alternatives, never dispatch instructions. An empty list explicitly
// calls for manual reconciliation. A missing entry is a catalog error.
const RECOVERY: &str = include_str!("../recovery.json");
const MATRIX: &str = include_str!("../../../docs/coverage.md");
const SOURCES: &str = include_str!("../../../docs/sources.md");
const DISPATCH: &str = include_str!("../../../tests/fixtures/dispatch.tsv");

fn source_row(service: &str) -> Option<Vec<&'static str>> {
    SOURCES
        .lines()
        .filter(|line| line.starts_with("| ") && !line.starts_with("| Service |"))
        .filter(|line| line.split('|').nth(1).map(str::trim) == Some(service))
        .map(|line| line.split('|').map(str::trim).collect::<Vec<_>>())
        .find(|fields| fields.len() == 11 && fields[1] == service)
}

/// Use the source inventory, including names that have no operation bindings.
/// Do not treat a catalog replacement as a compatible endpoint or grant.
pub(super) fn service_info(service: &str) -> Result<serde_json::Value> {
    let row = source_row(service).ok_or(Failure::Input)?;
    let mut typed = 0;
    let mut unavailable = 0;
    for line in MATRIX.lines() {
        let mut fields = line.split('|').skip(1).map(str::trim);
        if fields.next() != Some(service) {
            continue;
        }
        match fields.nth(1) {
            Some("Typed") => typed += 1,
            Some("No") => unavailable += 1,
            _ => return Err(Failure::Input),
        }
    }
    let named = if row[4] == "Unknown" {
        None
    } else {
        Some(row[4].parse::<usize>().map_err(|_| Failure::Input)?)
    };
    if named.unwrap_or_default() != typed + unavailable {
        return Err(Failure::Input);
    }
    let replacement = row[9].strip_prefix("Replaced by ");
    let condition = match (row[3], service) {
        ("deprecated", _) if replacement.is_some() => "review_replacement",
        ("deprecated", _) => return Err(Failure::Input),
        (_, "ape") => "institutional_specification_required",
        (_, "sud_contrataciones") => "service_specific_contract_required",
        (_, "wsauth") => "external_token_issuance",
        _ if unavailable > 0 => "review_operation_gaps",
        _ if typed > 0 => "check_operation",
        _ => return Err(Failure::Input),
    };
    Ok(serde_json::json!({
        "service":service, "catalog_access":row[3], "named_operations":named,
        "typed_operations":typed, "unbound_operations":unavailable,
        "feature":(typed > 0).then_some(row[5]),
        "next_step":condition, "review_service":replacement,
        "automatic_redirect":false, "grant":"unchecked", "submitted":false
    }))
}

pub(super) fn inspect(env: &str, service: &str, op: &str) -> Result<String> {
    Ok(format!("{}\n", plan(env, service, op)?))
}

pub(super) fn plan(env: &str, service: &str, op: &str) -> Result<serde_json::Value> {
    let live = match env {
        "homologation" => false,
        "production" => true,
        _ => return Err(Failure::Usage),
    };
    let row = MATRIX
        .lines()
        .filter(|line| {
            let mut row = line.split('|').skip(1).map(str::trim);
            row.next() == Some(service) && row.next() == Some(op)
        })
        .map(|line| line.split('|').map(str::trim).collect::<Vec<_>>())
        .find(|f| f.len() == 9 && f[1] == service && f[2] == op && matches!(f[3], "Typed" | "No"))
        .ok_or(Failure::Input)?;
    let source = source_row(service);
    let (protocol, authentication, effect) = match (row[3], service, op) {
        ("No", _, _) => ("unavailable", "unknown", "unknown"),
        (_, "wsaa", "loginCms") => ("CMS", "certificate", "login"),
        (_, "setiws-pago-api", "GET /dummy") => ("HTTP", "public", "read"),
        (_, "setiws-pago-api", _) => (
            "HTTP",
            "wsauth",
            if op.starts_with("POST ") {
                "write"
            } else {
                "read"
            },
        ),
        _ => {
            let line = DISPATCH
                .lines()
                .find(|line| {
                    let mut columns = line.split('\t');
                    columns.next() == Some(service) && columns.next() == Some(op)
                })
                .ok_or(Failure::Input)?;
            let mut columns = line.split('\t').skip(3);
            let soap = match columns.next() {
                Some("1.1") => "SOAP 1.1",
                Some("1.2") => "SOAP 1.2",
                _ => return Err(Failure::Input),
            };
            (
                soap,
                columns.next().ok_or(Failure::Input)?,
                columns.next().ok_or(Failure::Input)?,
            )
        }
    };
    if effect != "unknown" && !row[4].ends_with(effect) {
        return Err(Failure::Input);
    }
    let routing = match (row[3], live, source.as_deref()) {
        ("No", _, _) => "unimplemented",
        (_, _, None) => return Err(Failure::Input),
        (_, false, _) => "sandbox_catalog",
        (_, true, Some(s)) => match s[7] {
            "Listed" => "production_catalog",
            "Disabled" => "disabled",
            "See SETI" => "check_seti_route",
            _ => "unconfirmed",
        },
    };
    let audience = if authentication == "wsaa" {
        let raw = source.as_ref().ok_or(Failure::Input)?[6];
        if raw.contains("supply ID") && (live || !raw.contains("(test)")) {
            Some("explicit_id_required")
        } else {
            raw.split_whitespace().next()
        }
    } else {
        None
    };
    let mut result = serde_json::json!({
        "environment":env,"service":service,"operation":op,"protocol":protocol,
        "authentication":authentication,"audience":audience,"effect":effect,"routing":routing,
        "production_feature_required":live,"historical_sandbox_result":row[5],
        "current_service_status":"unchecked","grant":"unchecked","business_status":"unchecked",
        "submitted":false
    });
    if routing == "unimplemented" {
        result["gap"] = gap(service, op)?;
    }
    if effect == "write" {
        let routes =
            serde_json::from_str::<serde_json::Value>(RECOVERY).map_err(|_| Failure::Input)?;
        let candidates = routes[service][op].as_array().ok_or(Failure::Input)?;
        result["recovery"] = serde_json::json!({
            "strategy": if candidates.is_empty() { "manual_review" } else { "compare_original" },
            "read_candidates": candidates,
            "automatic_retry": false
        });
    }
    Ok(result)
}

// SETI requires a separate client and, except for its status endpoint,
// a separate agreement. Never transform or replay a SOAP submission here.
fn gap(service: &str, op: &str) -> Result<serde_json::Value> {
    use serde_json::json;
    let (method, keys): (_, &[&str]) = match (service, op) {
        ("wscreatevep", "dummy") => ("GET /dummy", &[]),
        ("wscreatevep", "createVEP") => ("POST /api/v1/veps", &[]),
        ("wscreatevep", "findMyVEPByNroVEP") => ("GET /api/v1/veps", &["owner-cuit", "nro-vep"]),
        ("wscreatevep", "findMyVEPByTransactionId") => {
            ("GET /api/v1/veps", &["owner-cuit", "owner-transaction-id"])
        }
        ("miargentina", "ObtenerResumenLiquidacion") => {
            return Ok(json!({"reason": "absent_from_wsdl"}));
        }
        ("wsfecredagente", "obtenerCuitsEmisores") => {
            return Ok(json!({"reason": "missing_soap_binding"}));
        }
        _ => return Err(Failure::Input),
    };
    Ok(json!({
        "reason": "retired",
        "review": {
            "service": "setiws-pago-api",
            "operation": method,
            "lookup_keys": keys,
            "authentication": if method == "GET /dummy" { "public" } else { "wsauth" },
            "automatic_redirect": false
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovery_contains_only_authenticated_reads_of_the_same_service() {
        let routes: serde_json::Value = serde_json::from_str(RECOVERY).unwrap();
        let mut counts = (0, 0);
        for (service, operations) in routes.as_object().unwrap() {
            for (op, reads) in operations.as_object().unwrap() {
                let data = plan("homologation", service, op).unwrap();
                assert_eq!(data["effect"], "write");
                assert_eq!(&data["recovery"]["read_candidates"], reads);
                assert_eq!(data["recovery"]["automatic_retry"], false);
                let mut unique = std::collections::BTreeSet::new();
                for candidate in reads.as_array().unwrap() {
                    let method = candidate.as_str().unwrap();
                    assert!(unique.insert(method));
                    let read = plan("homologation", service, method).unwrap();
                    assert_eq!(read["effect"], "read", "{service} {method}");
                    assert!(matches!(
                        read["authentication"].as_str(),
                        Some("wsaa" | "wsauth")
                    ));
                    assert_eq!(read["authentication"], data["authentication"]);
                }
                if unique.is_empty() {
                    counts.1 += 1;
                    assert_eq!(data["recovery"]["strategy"], "manual_review");
                } else {
                    counts.0 += 1;
                    assert_eq!(data["recovery"]["strategy"], "compare_original");
                }
            }
        }
        assert_eq!(counts, (168, 66));
    }

    #[test]
    fn every_catalog_service_distinguishes_unknown_inventory_from_missing_bindings() {
        let mut counts = (0, 0, 0, 0, 0);
        for line in SOURCES
            .lines()
            .filter(|line| line.starts_with("| ") && !line.starts_with("| Service |"))
        {
            let name = line.split('|').nth(1).unwrap().trim();
            let info = service_info(name).unwrap_or_else(|e| panic!("{name} {e:?}"));
            counts.0 += 1;
            counts.1 += info["typed_operations"].as_u64().unwrap();
            counts.2 += info["unbound_operations"].as_u64().unwrap();
            counts.3 += usize::from(info["named_operations"].is_null());
            if let Some(replacement) = info["review_service"].as_str() {
                counts.4 += 1;
                assert!(
                    service_info(replacement).unwrap()["typed_operations"]
                        .as_u64()
                        .unwrap()
                        > 0
                );
                assert_eq!(info["automatic_redirect"], false);
            }
        }
        assert_eq!(counts, (73, 805, 6, 7, 5));
        assert_eq!(
            service_info("wsauth").unwrap()["next_step"],
            "external_token_issuance"
        );
        assert_eq!(service_info("Service"), Err(Failure::Input));
        assert_eq!(service_info("unlisted"), Err(Failure::Input));
    }

    #[test]
    fn retired_soap_names_never_dispatch_to_seti() {
        for (legacy, effect, key) in [
            ("dummy", "read", None),
            ("createVEP", "write", None),
            ("findMyVEPByNroVEP", "read", Some("nro-vep")),
            (
                "findMyVEPByTransactionId",
                "read",
                Some("owner-transaction-id"),
            ),
        ] {
            let original = plan("production", "wscreatevep", legacy).unwrap();
            assert_eq!(original["routing"], "unimplemented");
            assert_eq!(original["submitted"], false);
            let review = &original["gap"]["review"];
            assert_eq!(review["automatic_redirect"], false);
            let target = plan(
                "production",
                review["service"].as_str().unwrap(),
                review["operation"].as_str().unwrap(),
            )
            .unwrap();
            assert_eq!(target["authentication"], review["authentication"]);
            assert_eq!(target["effect"], effect);
            if let Some(key) = key {
                assert_eq!(
                    review["lookup_keys"],
                    serde_json::json!(["owner-cuit", key])
                );
            }
        }
        for (service, operation) in [
            ("miargentina", "ObtenerResumenLiquidacion"),
            ("wsfecredagente", "obtenerCuitsEmisores"),
        ] {
            let data = plan("homologation", service, operation).unwrap();
            assert!(data["gap"].get("review").is_none());
        }
        assert_eq!(gap("wscreatevep", "unknown"), Err(Failure::Input));
    }

    #[test]
    fn every_catalog_entry_has_an_offline_plan_in_both_environments() {
        let mut count = 0;
        for line in MATRIX.lines() {
            let f = line.split('|').map(str::trim).collect::<Vec<_>>();
            if f.len() != 9 || !matches!(f[3], "Typed" | "No") {
                continue;
            }
            for env in ["homologation", "production"] {
                let result =
                    inspect(env, f[1], f[2]).unwrap_or_else(|e| panic!("{} {} {e:?}", f[1], f[2]));
                let data: serde_json::Value = serde_json::from_str(&result).unwrap();
                assert_eq!(data.get("recovery").is_some(), data["effect"] == "write");
                assert_eq!(data["grant"], "unchecked");
                assert_eq!(data["submitted"], false);
                assert_eq!(data["routing"] == "unimplemented", f[3] == "No");
            }
            count += 1;
        }
        assert_eq!(count, 811);
    }
}
