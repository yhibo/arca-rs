//! Unauthenticated, read-only probes for each of the CLI's five services.
use super::{Result, Value, json, network};
use arca_rs::{
    Client,
    services::{ws_sr_constancia_inscripcion, wscdc, wsfecred, wsfev1, wsfexv1},
};

const SERVICES: [&str; 5] = [
    "wsfev1",
    "wsfexv1",
    "wsfecred",
    "wscdc",
    "ws_sr_constancia_inscripcion",
];
type Components = [Option<String>; 3];

async fn probe(c: &Client, name: &str) -> std::result::Result<Option<Components>, arca_rs::Error> {
    Ok(match name {
        "wsfev1" => c
            .execute(&wsfev1::FeDummy {})
            .await?
            .fe_dummy_result
            .map(|x| [x.app_server, x.db_server, x.auth_server]),
        "wsfexv1" => c
            .execute(&wsfexv1::FexDummy {})
            .await?
            .fex_dummy_result
            .map(|x| [x.app_server, x.db_server, x.auth_server]),
        "wsfecred" => {
            let x = c.execute(&wsfecred::Dummy {}).await?.dummy_return;
            Some([Some(x.appserver), Some(x.dbserver), Some(x.authserver)])
        }
        "wscdc" => c
            .execute(&wscdc::ComprobanteDummy {})
            .await?
            .comprobante_dummy_result
            .map(|x| [x.app_server, x.db_server, x.auth_server]),
        "ws_sr_constancia_inscripcion" => c
            .execute(&ws_sr_constancia_inscripcion::Dummy {})
            .await?
            .return_value
            .map(|x| [x.appserver, x.dbserver, x.authserver]),
        _ => None,
    })
}

fn report(name: &str, reply: std::result::Result<Option<Components>, arca_rs::Error>) -> Value {
    let reached = reply.is_ok();
    let [app, db, auth] =
        reply
            .ok()
            .flatten()
            .unwrap_or_default()
            .map(|s| match s.as_deref().map(str::trim) {
                None | Some("") => "unknown",
                Some(s) if s.eq_ignore_ascii_case("OK") => "OK",
                _ => "degraded",
            });
    let status = if !reached {
        "unavailable"
    } else if [app, db, auth].contains(&"unknown") {
        "incomplete"
    } else if [app, db, auth].contains(&"degraded") {
        "degraded"
    } else {
        "ok"
    };
    json!({"service":name,"status":status,"healthy":status=="ok","app":app,"database":db,"auth":auth})
}

pub(super) fn check(env: arca_rs::Environment, args: &[&str]) -> Result<Value> {
    let target = match args {
        [] => Some(SERVICES[0]),
        ["--all"] => None,
        [name] if SERVICES.contains(name) => Some(*name),
        _ => return Err(
            "Usá arca health [--all | SERVICIO]. Consultá arca help health para ver los nombres."
                .into(),
        ),
    };
    let client = network::builder(env)
        .build()
        .map_err(|_| "No se pudo configurar TLS.")?;
    network::runtime()?.block_on(async {
        let mut data = if let Some(service) = target {
            report(service, probe(&client, service).await)
        } else {
            let mut tasks = tokio::task::JoinSet::new();
            for service in SERVICES {
                let c = client.clone();
                tasks.spawn(async move { report(service, probe(&c, service).await) });
            }
            let mut rows = Vec::with_capacity(SERVICES.len());
            while let Some(row) = tasks.join_next().await {
                rows.push(row.map_err(|_| "No se completaron las consultas de estado.")?);
            }
            rows.sort_by(|a, b| a["service"].as_str().cmp(&b["service"].as_str()));
            json!({"healthy":rows.iter().all(|row|row["healthy"]==true),"rows":rows})
        };
        data["authenticated"] = false.into();
        data["environment"] = if env == arca_rs::Environment::Production {
            "production"
        } else {
            "homologation"
        }
        .into();
        data["title"] = "Estado de ARCA".into();
        Ok(data)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_three_explicit_successes_are_healthy() {
        let value = |app: Option<&str>| {
            report(
                "wsfev1",
                Ok(Some([
                    app.map(str::to_owned),
                    Some("ok".to_owned()),
                    Some(" OK ".to_owned()),
                ])),
            )
        };
        assert_eq!(value(Some("OK"))["healthy"], true);
        assert_eq!(value(Some("private"))["status"], "degraded");
        assert!(!value(Some("private")).to_string().contains("private"));
        assert_eq!(value(None)["status"], "incomplete");
        assert_eq!(
            report("wsfev1", Err(arca_rs::Error::Timeout))["status"],
            "unavailable"
        );
    }
}
