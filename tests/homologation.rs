//! Explicit, read-only live probes. These tests cannot select production.
use arca_rs::{Client, Environment, services::wsfev1::FeDummy};

#[tokio::test]
#[ignore = "contacts ARCA homologación, no credentials"]
async fn wsfe_status() {
    let client = Client::builder().build().unwrap();
    assert_eq!(client.environment(), Environment::Homologation);
    let reply = client.execute(&FeDummy {}).await.unwrap();
    let servers = reply.fe_dummy_result.expect("missing server status");
    for value in [servers.app_server, servers.db_server, servers.auth_server] {
        assert_eq!(value.as_deref(), Some("OK"));
    }
}

#[cfg(feature = "tax")]
#[tokio::test]
#[ignore = "contacts ARCA homologación, no credentials"]
async fn sud_status() {
    use arca_rs::services::sud_restricciones::Dummy;
    let client = Client::builder().build().unwrap();
    assert_eq!(client.environment(), Environment::Homologation);
    client.execute(&Dummy {}).await.unwrap();
}

#[cfg(feature = "seti")]
#[tokio::test]
#[ignore = "contacts ARCA homologación, no credentials"]
async fn seti_status() {
    use arca_rs::seti::{Client as Seti, Health};
    let client = Seti::new(Environment::Homologation).unwrap();
    assert_eq!(client.environment(), Environment::Homologation);
    let result = client.status().await.unwrap();
    assert_eq!(result.appserver, Health::Ok);
    assert_eq!(result.dbserver, Health::Ok);
}

#[path = "../examples/support/mod.rs"]
mod support;

#[tokio::test]
#[ignore = "requires authorized homologación credentials for wsfe"]
async fn authenticated_catalogs() -> Result<(), Box<dyn std::error::Error>> {
    use arca_rs::services::wsfev1::{
        FeParamGetCotizacion, FeParamGetTiposIva, FeParamGetTiposMonedas,
    };
    let client = support::sandbox()?;
    assert_eq!(client.environment(), Environment::Homologation);
    let currencies = client
        .execute(&FeParamGetTiposMonedas {})
        .await?
        .fe_param_get_tipos_monedas_result
        .ok_or("missing currency result")?;
    assert!(currencies.errors.is_none_or(|e| e.err.is_empty()));
    assert!(
        currencies
            .result_get
            .is_some_and(|items| !items.moneda.is_empty())
    );
    let tax = client
        .execute(&FeParamGetTiposIva {})
        .await?
        .fe_param_get_tipos_iva_result
        .ok_or("missing VAT rates")?;
    assert!(tax.errors.is_none_or(|e| e.err.is_empty()));
    assert!(
        tax.result_get
            .is_some_and(|items| !items.iva_tipo.is_empty())
    );
    let invalid = client
        .execute(&FeParamGetCotizacion {
            mon_id: Some("???".into()),
            fch_cotiz: None,
        })
        .await?
        .fe_param_get_cotizacion_result
        .ok_or("missing exchange-rate rejection")?;
    assert!(invalid.errors.is_some_and(|e| !e.err.is_empty()));
    Ok(())
}

#[cfg(feature = "customs")]
#[tokio::test]
#[ignore = "contacts ARCA homologación, no credentials"]
async fn enysa_version() {
    use arca_rs::services::wenysa::GetVersion;
    let client = Client::builder().build().unwrap();
    assert_eq!(client.environment(), Environment::Homologation);
    let result = client.execute(&GetVersion {}).await.unwrap();
    assert!(
        result
            .get_version_result
            .is_some_and(|version| !version.trim().is_empty())
    );
}
