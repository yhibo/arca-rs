//! Explicit, read-only live probes. These tests cannot select production.
use arca_rs::{Client, Decimal, Environment, services::wsfev1::FeDummy};

#[tokio::test]
#[ignore = "contacts ARCA homologación, no credentials"]
async fn wsfe_status() {
    let client = Client::builder().build().unwrap();
    assert_eq!(client.environment(), Environment::Homologation);
    let reply = client.execute(&FeDummy {}).await.unwrap();
    let servers = reply.fe_dummy_result.expect("missing server status");
    for value in [servers.app_server, servers.db_server, servers.auth_server] {
        assert!(value.as_deref() == Some("OK"), "WSFE component unavailable");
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

// Keep account configuration reads separate from the general catalog test.
// Inspect the fields in memory and print only the names of completed checks.
#[tokio::test]
#[ignore = "reads the authorized issuer's own WSFE setup in homologación"]
async fn issuer_configuration() -> Result<(), Box<dyn std::error::Error>> {
    use arca_rs::{
        Nillable,
        services::wsfev1::{FeParamGetActividades, FeParamGetPtosVenta},
    };

    let client = support::sandbox()?;
    assert_eq!(client.environment(), Environment::Homologation);

    // The first successful result does not imply the other list is usable.
    // Check the two independent replies before reporting a partial result.
    let activities =
        client
            .execute(&FeParamGetActividades {})
            .await?
            .fe_param_get_actividades_result
            .is_some_and(|reply| {
                reply.errors.is_none_or(|errors| errors.err.is_empty())
                    && reply.result_get.is_some_and(|rows| {
                        !rows.actividades_tipo.is_empty()
                        && rows.actividades_tipo.iter().all(|row| matches!(row,
                            Nillable::Value(entry) if entry.id > 0 && entry.orden > 0
                                && entry.desc.as_deref().is_some_and(|s| !s.trim().is_empty())
                        ))
                    })
            });
    if activities {
        eprintln!("checked FEParamGetActividades");
    }
    let points = client.execute(&FeParamGetPtosVenta {}).await?
        .fe_param_get_ptos_venta_result.is_some_and(|reply| {
            reply.errors.is_none_or(|errors| errors.err.is_empty())
                && reply.result_get.is_some_and(|rows| {
                    !rows.pto_venta.is_empty()
                        && rows.pto_venta.iter().all(|row| matches!(row,
                            Nillable::Value(entry) if entry.nro > 0
                                && matches!(entry.bloqueado.as_deref(), Some("S" | "N"))
                                && entry.emision_tipo.as_deref().is_some_and(|s| !s.trim().is_empty())
                        ))
                })
        });
    if points {
        eprintln!("checked FEParamGetPtosVenta");
    }
    if !activities || !points {
        return Err("missing, incomplete or rejected WSFE setup list".into());
    }
    Ok(())
}

#[path = "../examples/support/mod.rs"]
mod support;

// Decimal has already validated the exponent. Only the significand can
// distinguish zero from a positive amount, regardless of its scale.
fn positive_rate(rate: &Decimal) -> bool {
    let amount = rate.as_str();
    let significand = amount
        .split_once(['e', 'E'])
        .map_or(amount, |(digits, _)| digits);
    !significand.starts_with('-') && significand.bytes().any(|b| matches!(b, b'1'..=b'9'))
}

#[test]
fn rate_validation_ignores_digits_in_the_exponent() {
    for s in ["0e3", "+0.00E-9", "-1e2", "-0.00"] {
        assert!(!positive_rate(&s.parse().unwrap()));
    }
    for s in ["1e-300", "+0.0001", "1.20E+3"] {
        assert!(positive_rate(&s.parse().unwrap()));
    }
}

#[tokio::test]
#[ignore = "requires authorized homologación credentials for wsfe"]
async fn authenticated_catalogs() -> Result<(), Box<dyn std::error::Error>> {
    use arca_rs::{
        Nillable,
        services::wsfev1::{
            FeCompTotXRequest, FeParamGetCondicionIvaReceptor, FeParamGetCotizacion,
            FeParamGetTiposCbte, FeParamGetTiposConcepto, FeParamGetTiposDoc, FeParamGetTiposIva,
            FeParamGetTiposMonedas, FeParamGetTiposOpcional, FeParamGetTiposPaises,
            FeParamGetTiposTributos,
        },
    };

    let client = support::sandbox()?;
    assert_eq!(client.environment(), Environment::Homologation);

    // Reuse one ticket across read-only requests. Log only operation names.
    // A list containing only xsi:nil entries is not a usable catalog.
    macro_rules! catalog {
        ($request:expr, $result:ident, $items:ident) => {{
            let reply = client
                .execute(&$request)
                .await?
                .$result
                .ok_or(concat!("missing ", stringify!($result)))?;
            assert!(
                reply.errors.is_none_or(|e| e.err.is_empty()),
                "catalog rejected: {}",
                stringify!($result)
            );
            let rows = reply
                .result_get
                .ok_or(concat!("no data in ", stringify!($result)))?
                .$items;
            assert!(
                rows.iter().any(|item| matches!(item, Nillable::Value(_))),
                "empty catalog: {}",
                stringify!($result)
            );
            eprintln!("checked {}", stringify!($result));
            rows
        }};
    }

    let currencies = catalog!(
        FeParamGetTiposMonedas {},
        fe_param_get_tipos_monedas_result,
        moneda
    );
    assert!(currencies.iter().any(
        |row| matches!(row, Nillable::Value(currency) if currency.id.as_deref() == Some("DOL"))
    ));
    catalog!(
        FeParamGetTiposIva {},
        fe_param_get_tipos_iva_result,
        iva_tipo
    );
    let invalid = client
        .execute(&FeParamGetCotizacion {
            mon_id: Some("???".into()),
            fch_cotiz: None,
        })
        .await?
        .fe_param_get_cotizacion_result
        .ok_or("missing exchange-rate rejection")?;
    assert!(invalid.errors.is_some_and(|e| {
        e.err
            .iter()
            .any(|row| matches!(row, Nillable::Value(err) if err.code != 0))
    }));
    assert!(invalid.result_get.is_none());
    eprintln!("checked invalid currency rejection");

    catalog!(
        FeParamGetTiposTributos {},
        fe_param_get_tipos_tributos_result,
        tributo_tipo
    );
    catalog!(
        FeParamGetTiposConcepto {},
        fe_param_get_tipos_concepto_result,
        concepto_tipo
    );
    catalog!(
        FeParamGetTiposCbte {},
        fe_param_get_tipos_cbte_result,
        cbte_tipo
    );
    catalog!(
        FeParamGetTiposDoc {},
        fe_param_get_tipos_doc_result,
        doc_tipo
    );
    catalog!(
        FeParamGetTiposOpcional {},
        fe_param_get_tipos_opcional_result,
        opcional_tipo
    );
    catalog!(
        FeParamGetTiposPaises {},
        fe_param_get_tipos_paises_result,
        pais_tipo
    );
    catalog!(
        FeParamGetCondicionIvaReceptor {
            clase_cmp: Some("C".into())
        },
        fe_param_get_condicion_iva_receptor_result,
        condicion_iva_receptor
    );

    let limit = client
        .execute(&FeCompTotXRequest {})
        .await?
        .fe_comp_tot_x_request_result
        .ok_or("missing batch limit")?;
    assert!(limit.errors.is_none_or(|e| e.err.is_empty()) && limit.reg_x_req > 0);
    eprintln!("checked FECompTotXRequest");

    let valid = client
        .execute(&FeParamGetCotizacion {
            mon_id: Some("DOL".into()),
            fch_cotiz: None,
        })
        .await?
        .fe_param_get_cotizacion_result
        .ok_or("missing exchange rate")?;
    assert!(valid.errors.is_none_or(|e| e.err.is_empty()));
    let rate = valid.result_get.ok_or("missing currency result")?;
    assert!(rate.mon_id.as_deref() == Some("DOL"));
    assert!(positive_rate(&rate.mon_cotiz));
    eprintln!("checked FEParamGetCotizacion");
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
