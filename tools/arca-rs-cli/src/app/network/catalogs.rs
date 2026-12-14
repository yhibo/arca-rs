//! Read-only, issuer-scoped WSFE lookups. A table is usable only after
//! checking both the SOAP envelope and the service's business result.
use super::{Client, Cuit, Nillable, Result, Value, business_errors, fe, home, json};
use arca_rs_invoicing::specialized::credit::{Evidence, Role};
use std::time::Instant;
use time::{Date, macros::format_description};

const BAD_TABLE: &str =
    "No se pudo verificar la tabla de WSFE. Revisá el servicio y los permisos del emisor.";
const BAD_THRESHOLD: &str =
    "WSFEcred no confirmó la obligación. Revisá la habilitación, el receptor y la fecha.";

fn table(name: &str, rows: Vec<Value>) -> Result<Value> {
    if rows.is_empty()
        || rows.iter().any(|r| {
            r["id"].is_null()
                || r["id"].as_str().is_some_and(|s| s.trim().is_empty())
                || r["description"]
                    .as_str()
                    .is_none_or(|s| s.trim().is_empty())
        })
    {
        return Err(BAD_TABLE.into());
    }
    Ok(json!({"title":format!("WSFE · {name}"),"count":rows.len(),"rows":rows}))
}
pub(super) async fn get(c: &Client, name: &str, class: &str) -> Result<Value> {
    macro_rules! fetch {
        ($req:expr, $result:ident, $items:ident, $($key:literal:$field:ident),*) => {{
            let reply=c.execute(&$req).await.map_err(|_|BAD_TABLE)?.$result.ok_or(BAD_TABLE)?;
            business_errors(reply.errors.as_ref())?;
            let mut rows=Vec::new();
            for row in reply.result_get.ok_or(BAD_TABLE)?.$items {
                let Nillable::Value(x)=row else { return Err(BAD_TABLE.into()) };
                rows.push(json!({"id":x.id,"description":x.desc, $($key:x.$field),*}));
            }
            table(name,rows)
        }};
    }
    macro_rules! dated {
        ($req:ident, $result:ident, $items:ident) => {
            fetch!(fe::$req{},$result,$items,"from":fch_desde,"until":fch_hasta)
        };
    }
    match name {
        "vouchers" => dated!(
            FeParamGetTiposCbte,
            fe_param_get_tipos_cbte_result,
            cbte_tipo
        ),
        "documents" => dated!(FeParamGetTiposDoc, fe_param_get_tipos_doc_result, doc_tipo),
        "vat" => dated!(FeParamGetTiposIva, fe_param_get_tipos_iva_result, iva_tipo),
        "currencies" => dated!(
            FeParamGetTiposMonedas,
            fe_param_get_tipos_monedas_result,
            moneda
        ),
        "taxes" => dated!(
            FeParamGetTiposTributos,
            fe_param_get_tipos_tributos_result,
            tributo_tipo
        ),
        "concepts" => dated!(
            FeParamGetTiposConcepto,
            fe_param_get_tipos_concepto_result,
            concepto_tipo
        ),
        "options" => dated!(
            FeParamGetTiposOpcional,
            fe_param_get_tipos_opcional_result,
            opcional_tipo
        ),
        "countries" => fetch!(
            fe::FeParamGetTiposPaises {},
            fe_param_get_tipos_paises_result,
            pais_tipo,
        ),
        "recipient-vat" => {
            fetch!(fe::FeParamGetCondicionIvaReceptor{clase_cmp:Some(class.to_owned())},fe_param_get_condicion_iva_receptor_result,condicion_iva_receptor,"class":cmp_clase)
        }
        _ => Err("Tabla desconocida. Consultá arca help tables.".into()),
    }
}

fn iso(date: &str) -> Result<String> {
    Date::parse(date, format_description!("[year][month][day]"))
        .map(|d| d.to_string())
        .map_err(|_| "Usá una fecha válida en formato AAAAMMDD.".into())
}

pub(super) async fn threshold(c: &Client, buyer: &str, date: &str) -> Result<Value> {
    let buyer = buyer
        .parse::<Cuit>()
        .map_err(|_| "Revisá el CUIT del receptor.")?;
    let date = iso(date)?;
    let today = iso(&home::today())?;
    let issuer = c
        .represented_cuit()
        .ok_or(BAD_THRESHOLD)?
        .as_str()
        .parse()
        .map_err(|_| BAD_THRESHOLD)?;
    let scope = crate::billing::client_scope(c, issuer)?;
    let evidence = Evidence::new(
        &scope,
        Role::Issuer,
        &today,
        Instant::now(),
        crate::billing::PREFLIGHT_LIFETIME,
    )
    .map_err(|_| BAD_THRESHOLD)?;
    let plan = evidence
        .threshold(&buyer, &date)
        .map_err(|_| BAD_THRESHOLD)?;
    let response = c
        .execute(plan.request(&scope, &today).map_err(|_| BAD_THRESHOLD)?)
        .await
        .map_err(|_| BAD_THRESHOLD)?;
    // A zero comparison amount only validates the registry's answer. The
    // caller has not provided an invoice amount to test against the limit.
    let zero = "0.00".parse().map_err(|_| BAD_THRESHOLD)?;
    plan.obligation(&response, zero)
        .map_err(|_| BAD_THRESHOLD)?;
    let r = response.consultar_monto_obligado_recepcion_return;
    Ok(
        json!({"title":"Factura de crédito electrónica","date":date,"registered":r.obligado.as_deref()==Some("S"),"threshold_ars":r.monto_desde.as_ref().map(|v|v.as_str()),"submitted":false}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dates_and_codes_are_checked() {
        assert!(iso("20260229").is_err());
        assert_eq!(iso("20240229").unwrap(), "2024-02-29");
        assert!(table("vat", vec![]).is_err());
        assert!(table("vat", vec![json!({"id":null,"description":"IVA"})]).is_err());
        assert_eq!(
            table("vat", vec![json!({"id":"1","description":"IVA"})]).unwrap()["count"],
            1
        );
    }
}
