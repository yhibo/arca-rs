//! Opt-in public service status, always in homologación.
use arca_rs::{Client, Environment, services::wsfev1::FeDummy};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::builder().build()?;
    assert_eq!(client.environment(), Environment::Homologation);
    let reply = client.execute(&FeDummy {}).await?;
    let status = reply.fe_dummy_result.ok_or("missing WSFE status")?;
    let ready = [status.app_server, status.db_server, status.auth_server]
        .iter()
        .all(|v| v.as_deref() == Some("OK"));
    println!("WSFE homologación ready = {ready}");
    Ok(())
}
