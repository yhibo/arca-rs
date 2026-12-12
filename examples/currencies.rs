//! Read the WSFE currency catalog, printing only aggregate information.
mod support;
use arca_rs::{Environment, services::wsfev1::FeParamGetTiposMonedas};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = support::sandbox()?;
    assert_eq!(client.environment(), Environment::Homologation);
    let reply = client.execute(&FeParamGetTiposMonedas {}).await?;
    let result = reply
        .fe_param_get_tipos_monedas_result
        .ok_or("missing catalog")?;
    if result.errors.is_some_and(|errors| !errors.err.is_empty()) {
        return Err("WSFE rejected the currency query".into());
    }
    let rows = result.result_get.ok_or("currency catalog missing")?;
    println!("Currency entries = {}", rows.moneda.len());
    Ok(())
}
