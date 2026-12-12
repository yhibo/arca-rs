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
