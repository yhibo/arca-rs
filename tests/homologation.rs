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
