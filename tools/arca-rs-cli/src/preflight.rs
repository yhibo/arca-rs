//! Read only the build-time service and dispatch catalogs. A historical
//! result or a public status endpoint can never establish a current grant.
use super::{Failure, Result};

// Reviewed alternatives, never dispatch instructions. An empty list explicitly
// calls for manual reconciliation. A missing entry is a catalog error.
const RECOVERY: &str = include_str!("../recovery.json");
const MATRIX: &str = include_str!("../../../docs/coverage.md");
const SOURCES: &str = include_str!("../../../docs/sources.md");
const DISPATCH: &str = include_str!("../../../tests/fixtures/dispatch.tsv");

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
    let source = SOURCES
        .lines()
        .filter(|line| line.split('|').nth(1).map(str::trim) == Some(service))
        .map(|line| line.split('|').map(str::trim).collect::<Vec<_>>())
        .find(|f| f.len() >= 10 && f[1] == service);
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
