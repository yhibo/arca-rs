use super::*;
use proptest::prelude::*;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    task::JoinHandle,
};

const OWNER: &str = "20123456786";
const SAMPLE: &str = "example.payload.signature";

fn client() -> Client {
    Client::new(Environment::Homologation)
        .unwrap()
        .with_token(OWNER.parse().unwrap(), SAMPLE.to_owned())
        .unwrap()
}

fn order() -> Vep {
    Vep {
        transaction_id: 42,
        form: 1931,
        payment_type: 13,
        taxpayer: OWNER.parse().unwrap(),
        period: 202600,
        obligations: vec![
            Obligation {
                tax: 351,
                amount: Amount::from_cents(1200).unwrap(),
            },
            Obligation {
                tax: 301,
                amount: Amount::from_cents(1).unwrap(),
            },
        ],
        options: Options {
            expires: Some("2028-02-29".to_owned()),
            ..Options::default()
        },
    }
}

// Capture what reqwest actually sent on a loopback socket. No live credentials or DNS.
async fn serve(raw: String) -> (Client, JoinHandle<String>) {
    let server = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut c = client();
    c.fixture = Some(format!("http://{}", server.local_addr().unwrap()));
    let task = tokio::spawn(async move {
        let (mut socket, _) = server.accept().await.unwrap();
        let mut request = Vec::new();
        let mut buf = [0u8; 1024];
        loop {
            let n = socket.read(&mut buf).await.unwrap();
            assert_ne!(n, 0, "incomplete request");
            request.extend_from_slice(&buf[..n]);
            if let Some(start) = request.windows(4).position(|w| w == b"\r\n\r\n") {
                let headers = std::str::from_utf8(&request[..start])
                    .unwrap()
                    .to_lowercase();
                let len = headers
                    .lines()
                    .find_map(|s| s.strip_prefix("content-length: "))
                    .map_or(0, |s| s.parse::<usize>().unwrap());
                if request.len() >= start + 4 + len {
                    break;
                }
            }
        }
        socket.write_all(raw.as_bytes()).await.unwrap();
        String::from_utf8(request).unwrap()
    });
    (c, task)
}

async fn reply(code: u16, body: &str) -> (Client, JoinHandle<String>) {
    serve(format!("HTTP/1.1 {code} Test\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len())).await
}

#[test]
fn destination_and_header_isolation() {
    let c = client();
    let request = c.request(Route::Create, Qr::Omit).unwrap();
    assert_eq!(
        request.url().as_str(),
        "https://seti-setipago-api-qaext.arca.gob.ar/api/v1/veps"
    );
    assert!(request.headers()[AUTHORIZATION].is_sensitive());
    assert!(request.headers()[REPRESENTED].is_sensitive());
    let debug = format!("{c:?} {request:?} {:?}", order());
    assert!(!debug.contains(OWNER) && !debug.contains(SAMPLE));
    let unauth = Client::new(Environment::Homologation).unwrap();
    let max_token = format!("a.b.{}", "x".repeat(MAX_JWT_BYTES - "a.b.".len()));
    assert!(
        unauth
            .clone()
            .with_token(OWNER.parse().unwrap(), max_token.clone())
            .is_ok()
    );
    assert!(matches!(
        unauth
            .clone()
            .with_token(OWNER.parse().unwrap(), max_token + "x"),
        Err(Error::Credentials)
    ));
    assert!(matches!(
        unauth.request(Route::Query, Qr::Omit),
        Err(Error::Credentials)
    ));
    for value in [
        "",
        "a..b",
        "a.b.c.d",
        "header.payload.sign\r\nX-Spoof: true",
    ] {
        assert!(matches!(
            unauth
                .clone()
                .with_token(OWNER.parse().unwrap(), value.to_owned()),
            Err(Error::Credentials)
        ));
    }
    let prod = Client::new(Environment::Production);
    #[cfg(not(feature = "production"))]
    assert!(matches!(prod, Err(Error::Configuration(_))));
    #[cfg(feature = "production")]
    assert_eq!(
        prod.unwrap().base().unwrap(),
        "https://setiws-pago-api.arca.gob.ar"
    );
}

#[tokio::test]
async fn dummy_never_sends_credentials_even_on_authenticated_client() {
    let (c, request) = reply(200, r#"{"appserver":"OK","dbserver":"ERROR"}"#).await;
    assert_eq!(c.status().await.unwrap().dbserver, Health::Error);
    let sent = request.await.unwrap();
    assert!(sent.starts_with("GET /dummy HTTP/1.1"));
    assert!(!sent.contains(SAMPLE) && !sent.contains(OWNER));
}

#[tokio::test]
async fn v1_submission_binds_owner_and_preserves_cent_precision() {
    for (status, key) in [(201, "nroVEP"), (200, "vepId")] {
        let (c, request) = reply(
            status,
            &format!(r#"{{"{key}":123,"fechaExpiracion":"2028-02-29"}}"#),
        )
        .await;
        let issued = c.create(&order(), 1002, Qr::Request).await.unwrap();
        assert_eq!(issued.data.number, 123);
        let sent = request.await.unwrap();
        assert!(sent.starts_with("POST /api/v1/veps?with-qr=true HTTP/1.1"));
        let (headers, body) = sent.split_once("\r\n\r\n").unwrap();
        assert!(headers.contains(&format!("authorization: Bearer {SAMPLE}")));
        assert!(headers.contains(&format!("{REPRESENTED}: {OWNER}")));
        let data: serde_json::Value = serde_json::from_str(body).unwrap();
        assert_eq!(data["entidadDePago"], 1002);
        let vep = &data["vep"];
        assert_eq!(vep["ownerCuit"], 20_123_456_786_u64);
        assert_eq!(vep["ownerTransactionId"], 42);
        assert_eq!(vep["contribuyenteCUIT"], 20_123_456_786_u64);
        assert_eq!(vep["periodoFiscal"], 202600);
        assert_eq!(vep["importe"].to_string(), "12.01");
        assert_eq!(vep["obligaciones"][0]["importe"].to_string(), "12.00");
        assert!(vep.get("pagadorCuit").is_none());
    }
}

#[tokio::test]
async fn v1_lookup_uses_one_key_and_matches_receipt() {
    let record = r#"{"VEP":{"ownerCuit":20123456786,"nroVEP":123,"ownerTransactionId":42,"importe":"12.00","obligaciones":[{"impuesto":351,"importe":12.0}]},"CP":{"nroVEP":123,"importe":12,"moneda":4,"fechaAnulacion":"2026-10-03","fechaHoraPago":"2026-10-02 10:10:00","nroTransaccion":7,"bancoPagador":3}}"#;
    let (c, request) = reply(200, record).await;
    let result = c.lookup(Lookup::Transaction(42), Qr::Omit).await.unwrap();
    assert!(!format!("{result:?}").contains("bancoPagador"));
    assert_eq!(result.document.as_json(), record);
    assert_eq!(result.data.order.amount.cents(), 1200);
    let receipt = result.data.receipt.unwrap();
    assert_eq!(receipt.amount.cents(), 1200);
    assert_eq!(receipt.currency, 4);
    assert_eq!(receipt.cancelled_on.as_deref(), Some("2026-10-03"));
    let sent = request.await.unwrap();
    assert!(sent.starts_with(&format!(
        "GET /api/v1/veps?owner-transaction-id=42&owner-cuit={OWNER} HTTP/1.1"
    )));
    let (c, _) = reply(200, &record.replace("\"ownerCuit\":20123456786,", "")).await;
    assert!(matches!(
        c.lookup(Lookup::Transaction(42), Qr::Omit).await,
        Err(Error::Malformed)
    ));
    let (c, _) = reply(200, record).await;
    assert!(matches!(
        c.lookup(Lookup::Number(99), Qr::Omit).await,
        Err(Error::Malformed)
    ));
    // SETI 1.1.1 p. 10 requires moneda even though its example omits it.
    // A missing currency must not turn a payment into an ARS assumption.
    for incomplete in [
        record.replace("\"moneda\":4,", ""),
        record.replace("\"CP\":{\"nroVEP\":123", "\"CP\":{\"nroVEP\":456"),
    ] {
        let (c, _) = reply(200, &incomplete).await;
        assert!(matches!(
            c.lookup(Lookup::Number(123), Qr::Omit).await,
            Err(Error::Malformed)
        ));
    }
}

#[tokio::test]
async fn v2_create_and_lookup_use_the_distinct_transaction_spelling() {
    let result = r#"{"ownerTransaccionId":81,"VEPConsolidado":{"nroVEP":95},"subVEPs":[{"nroVEP":73,"ownerTransactionId":42}]}"#;
    let (c, request) = reply(200, result).await;
    let created = c
        .create_batch(81, &[order()], 1001, Qr::Omit)
        .await
        .unwrap();
    assert_eq!(created.data.consolidated.unwrap().number, 95);
    let sent = request.await.unwrap();
    assert!(
        sent.starts_with("POST /api/v2/veps?owner-transaccion-id=81&entidad-de-pago=1001 HTTP/1.1")
    );
    let body: serde_json::Value =
        serde_json::from_str(sent.split_once("\r\n\r\n").unwrap().1).unwrap();
    assert_eq!(body["veps"][0]["ownerTransactionId"], 42);
    let (c, request) = reply(200, result).await;
    let data = c
        .lookup_batch(Lookup::Transaction(81), Qr::Request)
        .await
        .unwrap()
        .data;
    assert_eq!(data.orders.unwrap()[0].number, 73);
    assert!(
        request
            .await
            .unwrap()
            .starts_with("GET /api/v2/veps?with-qr=true&owner-transaccion-id=81 HTTP/1.1")
    );
}

#[tokio::test]
async fn additional_documents_preserve_json_and_escape_query_parameters() {
    let (c, req) = reply(200, r#"[{"name":"test"}]"#).await;
    let result = c.pre_veps(&OWNER.parse().unwrap(), "a&b=#/").await.unwrap();
    assert_eq!(result.as_json(), r#"[{"name":"test"}]"#);
    assert!(req.await.unwrap().starts_with(&format!(
        "GET /api/v1/preveps/{OWNER}?groups=a%26b%3D%23%2F HTTP/1.1"
    )));
    let (c, req) = reply(200, r#"{"keys":[]}"#).await;
    assert_eq!(c.jwks().await.unwrap().as_json(), r#"{"keys":[]}"#);
    assert!(
        req.await
            .unwrap()
            .starts_with("GET /.well-known/jwks.json HTTP/1.1")
    );
}

#[tokio::test]
async fn service_errors_are_redacted_and_writes_require_reconciliation() {
    // Pin the contract independently of the named HTTP constants. Other
    // statuses must not silently turn an uncertain write into a rejection.
    for status in 400..=599 {
        let error = Error::Http {
            status,
            reason: Rejection::Other,
        };
        let rejected = matches!(Route::BatchCreate.outcome(error), Error::Http { .. });
        assert_eq!(
            rejected,
            matches!(status, 400 | 401 | 403 | 404 | 405 | 415 | 422)
        );
    }
    let (c, _) = reply(
        400,
        r#"{"type":"ValidationException","message":"confidential data"}"#,
    )
    .await;
    let error = c.create(&order(), 0, Qr::Omit).await.unwrap_err();
    assert!(!format!("{error} {error:?}").contains("confidential"));
    assert!(matches!(
        error,
        Error::Http {
            status: 400,
            reason: Rejection::Validation
        }
    ));
    for (code, body) in [
        (555, r#"{"type":"InternalSeverError"}"#),
        (201, "{}"),
        (201, "not JSON"),
        (201, r#"{"nroVEP":0}"#),
    ] {
        let (c, _) = reply(code, body).await;
        assert!(matches!(
            c.create(&order(), 0, Qr::Omit).await,
            Err(Error::Uncertain(_))
        ));
    }
    let (c,_)=serve("HTTP/1.1 307 Temporary Redirect\r\nLocation: http://127.0.0.1:1/redirected\r\nContent-Length: 0\r\n\r\n".to_owned()).await;
    assert!(matches!(
        c.status().await,
        Err(Error::Http { status: 307, .. })
    ));
    let (c, _) = serve("HTTP/1.1 200 OK\r\nContent-Length: 1000000000\r\n\r\n".to_owned()).await;
    assert!(matches!(c.status().await, Err(Error::ResponseLimit)));
}

#[tokio::test]
async fn local_validation_precedes_network() {
    let mut vep = order();
    vep.period = 202613;
    assert!(matches!(
        vep.validate(),
        Err(Error::Invalid("periodoFiscal"))
    ));
    vep.period = 202600;
    vep.options.expires = Some("2025-02-29".to_owned());
    assert!(matches!(
        vep.validate(),
        Err(Error::Invalid("fechaExpiracion"))
    ));
    vep.options.expires = None;
    vep.obligations[0].amount = Amount::from_cents(999_999_999_999).unwrap();
    assert!(matches!(vep.validate(), Err(Error::Invalid("importe"))));
    let mut c = client();
    c.fixture = Some("http://127.0.0.1:1".into());
    assert!(matches!(
        c.create_batch(21, &[order(), order()], 0, Qr::Omit).await,
        Err(Error::Invalid(_))
    ));
}

#[test]
fn invalid_decimals_are_never_rounded() {
    for s in ["-1.00", "0", "0.001", "1e2", "10000000000.00", r#""1.""#] {
        assert!(
            serde_json::from_str::<Amount>(s).is_err(),
            "unexpected amount {s}"
        );
    }
}

proptest! {
    #[test]
    fn json_amounts_preserve_exact_cents(cents in 1..=999_999_999_999_u64){
        let original=Amount::from_cents(cents).unwrap();
        let wire=serde_json::to_string(&original).unwrap();
        prop_assert_eq!(serde_json::from_str::<Amount>(&wire).unwrap(),original);
        prop_assert_eq!(wire.split_once('.').unwrap().1.len(),2);
    }
}

#[tokio::test]
async fn mismatched_owners_and_batch_ids_fail_closed() {
    let (c,_)=reply(200,r#"{"VEP":{"ownerCuit":30123456781,"nroVEP":7,"importe":1,"obligaciones":[{"impuesto":1,"importe":1}]}}"#).await;
    assert!(matches!(
        c.lookup(Lookup::Number(7), Qr::Omit).await,
        Err(Error::Malformed)
    ));
    let (c, _) = reply(200, r#"{"VEPConsolidado":{"nroVEP":8}}"#).await;
    assert!(matches!(
        c.lookup_batch(Lookup::Number(7), Qr::Omit).await,
        Err(Error::Malformed)
    ));
    let (c, _) = reply(200, r#"{"subVEPs":[{"nroVEP":0}]}"#).await;
    assert!(matches!(
        c.create_batch(7, &[order()], 1001, Qr::Omit).await,
        Err(Error::Uncertain(_))
    ));
}

#[tokio::test]
async fn batch_reconciliation_requires_positive_id_evidence() {
    let (c, _) = reply(200, r#"{"VEPConsolidado":{"nroVEP":95}}"#).await;
    assert!(matches!(
        c.lookup_batch(Lookup::Transaction(81), Qr::Omit).await,
        Err(Error::Malformed)
    ));
    for body in [
        r#"{"ownerTransaccionId":81,"subVEPs":[{"nroVEP":95,"ownerTransactionId":91}]}"#,
        r#"{"ownerTransaccionId":81,"subVEPs":[{"nroVEP":95,"ownerTransactionId":42},{"nroVEP":96,"ownerTransactionId":42}]}"#,
        r#"{"ownerTransaccionId":81,"subVEPs":[{"nroVEP":95}]}"#,
    ] {
        let (c, _) = reply(200, body).await;
        assert!(matches!(
            c.create_batch(81, &[order()], 1001, Qr::Omit).await,
            Err(Error::Uncertain(_))
        ));
    }
}

#[tokio::test]
async fn status_requires_both_components_and_known_health_values() {
    for body in [
        r#"{"appserver":"OK"}"#,
        r#"{"appserver":"OK","dbserver":"UNKNOWN"}"#,
    ] {
        let (c, _) = reply(200, body).await;
        assert!(matches!(c.status().await, Err(Error::Malformed)));
    }
    let (c, _) = reply(503, r#"{"appserver":"OK","dbserver":"OK"}"#).await;
    assert!(matches!(
        c.status().await,
        Err(Error::Http { status: 503, .. })
    ));
}

#[tokio::test]
async fn v1_submission_preserves_optional_form_fields_and_returned_payment_data() {
    let mut vep = order();
    vep.options = Options {
        agency: Some("á".repeat(60)),
        origin: Some("test".to_owned()),
        establishment: Some(99),
        concept: Some(19),
        sub_concept: Some(20),
        installment: Some(2),
        user: Some(OWNER.parse().unwrap()),
        payer: Some("30000000007".parse().unwrap()),
        details: vec![Detail {
            field: 2,
            kind: FieldType::Text,
            value: "A & B".to_owned(),
        }],
        ..Options::default()
    };
    let (c, req) = reply(
        201,
        r#"{"vepId":123,"qrBase64":"cXI=","entidadDePagoUrl":"https://example.invalid/qr"}"#,
    )
    .await;
    let result = c.create(&vep, 1002, Qr::Request).await.unwrap();
    assert_eq!(result.data.qr.as_deref(), Some("cXI="));
    assert_eq!(
        result.data.payment_url.as_deref(),
        Some("https://example.invalid/qr")
    );
    assert!(!format!("{result:?}").contains("example.invalid"));
    let sent = req.await.unwrap();
    let body: serde_json::Value =
        serde_json::from_str(sent.split_once("\r\n\r\n").unwrap().1).unwrap();
    let submitted = &body["vep"];
    assert_eq!(submitted["orgRecaudDesc"], "á".repeat(60));
    assert_eq!(submitted["origenPago"], "test");
    assert_eq!(submitted["establecimiento"], 99);
    assert_eq!(submitted["concepto"], 19);
    assert_eq!(submitted["subConcepto"], 20);
    assert_eq!(submitted["anticipoCuota"], 2);
    assert_eq!(submitted["usuarioCUIT"], 20_123_456_786_u64);
    assert_eq!(submitted["pagadorCuit"], 30_000_000_007_u64);
    assert_eq!(
        submitted["detalles"],
        serde_json::json!([{"campo":2,"campoTipo":"C","contenido":"A & B"}])
    );
    vep.options.agency.as_mut().unwrap().push('á');
    assert!(matches!(
        vep.validate(),
        Err(Error::Invalid("optional VEP field"))
    ));
}

#[test]
fn numeric_json_cuits_never_lose_leading_digits() {
    let leading: Cuit = "01000000007".parse().unwrap();
    let owner = OWNER.parse().unwrap();
    let mut vep = order();
    assert!(matches!(
        vep.wire(&leading),
        Err(Error::Invalid("ownerCuit"))
    ));
    vep.options.payer = Some(leading.clone());
    assert!(serde_json::to_string(&vep.wire(&owner).unwrap()).is_err());
    vep.options.payer = None;
    vep.taxpayer = leading;
    assert!(matches!(
        vep.wire(&owner),
        Err(Error::Invalid("contribuyenteCUIT"))
    ));
}

#[tokio::test]
async fn v1_pending_orders_expose_cent_differences_without_inferring_payment() {
    let body = r#"{"VEP":{"nroVEP":123,"ownerCuit":20123456786,"ownerTransactionId":42,"importe":"12.01","obligaciones":[{"impuesto":1,"importe":"12"},{"impuesto":9999,"importe":0.01}],"detalles":[{"campo":1,"contenido":"007"}]},"qrBase64":"cXI="}"#;
    let (c, request) = reply(200, body).await;
    let record = c
        .lookup(Lookup::Number(123), Qr::Request)
        .await
        .unwrap()
        .data;
    assert!(record.order.matches_obligations());
    assert_eq!(record.order.details[0].kind, FieldType::Numeric);
    assert_eq!(record.order.details[0].value, "007");
    assert!(record.receipt.is_none());
    assert_eq!(record.qr.as_deref(), Some("cXI="));
    assert!(request.await.unwrap().starts_with(&format!(
        "GET /api/v1/veps?with-qr=true&nro-vep=123&owner-cuit={OWNER} HTTP/1.1"
    )));
    let (c, _) = reply(200, &body.replace("12.01", "12.00")).await;
    let pending = c.lookup(Lookup::Number(123), Qr::Omit).await.unwrap();
    assert!(!pending.data.order.matches_obligations());
    for invalid in ["0", "10000"] {
        let (c, _) = reply(200, &body.replace("9999", invalid)).await;
        assert!(matches!(
            c.lookup(Lookup::Number(123), Qr::Omit).await,
            Err(Error::Malformed)
        ));
    }
}

#[tokio::test]
async fn posted_batch_matches_reordered_member_ids_and_detects_a_partial_result() {
    let mut second = order();
    second.transaction_id = 43;
    let orders = [order(), second];
    let complete = r#"{"ownerTransaccionId":81,"ownerCuit":20123456786,"VEPConsolidado":{"nroVEP":95},"subVEPs":[{"nroVEP":74,"ownerTransactionId":43},{"nroVEP":73,"ownerTransactionId":42}]}"#;
    let (c, req) = reply(200, complete).await;
    let result = c
        .create_batch(81, &orders, 1001, Qr::Request)
        .await
        .unwrap()
        .data;
    assert!(result.references(95) && result.references(73) && result.references(74));
    let sent = req.await.unwrap();
    assert!(sent.starts_with(
        "POST /api/v2/veps?with-qr=true&owner-transaccion-id=81&entidad-de-pago=1001 HTTP/1.1"
    ));
    let body: serde_json::Value =
        serde_json::from_str(sent.split_once("\r\n\r\n").unwrap().1).unwrap();
    assert_eq!(body["veps"][0]["ownerTransactionId"], 42);
    assert_eq!(body["veps"][1]["ownerTransactionId"], 43);

    let partial = r#"{"ownerTransaccionId":81,"subVEPs":[{"nroVEP":73,"ownerTransactionId":42}]}"#;
    let (c, _) = reply(200, partial).await;
    assert!(matches!(
        c.create_batch(81, &orders, 1001, Qr::Omit).await,
        Err(Error::Uncertain(_))
    ));
}

#[tokio::test]
async fn batch_receipts_do_not_count_as_order_identity_evidence() {
    let body = r#"{"ownerTransaccionId":81,"VEPConsolidado":{"nroVEP":95},"subVEPs":[{"nroVEP":73,"ownerTransactionId":42}],"CPs":[{"nroVEP":74,"importe":12.01,"moneda":1,"fechaHoraPago":"2026-10-02 10:10:00","nroTransaccion":7}]}"#;
    let (c, req) = reply(200, body).await;
    let data = c
        .lookup_batch(Lookup::Number(73), Qr::Omit)
        .await
        .unwrap()
        .data;
    assert!(
        req.await
            .unwrap()
            .starts_with("GET /api/v2/veps?nro-vep=73 HTTP/1.1")
    );
    assert!(!data.references(data.receipts.as_ref().unwrap()[0].number));
    let (c, _) = reply(200, body).await;
    assert!(matches!(
        c.lookup_batch(Lookup::Number(74), Qr::Omit).await,
        Err(Error::Malformed)
    ));
    let invalid = body.replace("74,", "0,");
    let (c, _) = reply(200, &invalid).await;
    assert!(matches!(
        c.lookup_batch(Lookup::Transaction(81), Qr::Omit).await,
        Err(Error::Malformed)
    ));
    let (c, _) = reply(200, &invalid).await;
    assert!(
        matches!(c.create_batch(81, &[order()], 1001, Qr::Omit).await, Err(Error::Uncertain(source)) if matches!(*source,Error::Malformed))
    );
}

#[tokio::test]
async fn untyped_routes_check_identity_and_json_document_shape() {
    let mut c = Client::new(Environment::Homologation).unwrap();
    c.fixture = Some("http://127.0.0.1:1".into());
    let taxpayer = OWNER.parse().unwrap();
    assert!(matches!(
        c.pre_veps(&taxpayer, "group").await,
        Err(Error::Credentials)
    ));
    assert!(matches!(c.jwks().await, Err(Error::Credentials)));
    assert!(matches!(
        c.pre_veps(&taxpayer, "  ").await,
        Err(Error::Invalid("groups"))
    ));
    for malformed in ["null", "true", "1", "{}{}", "["] {
        let (c, _) = reply(200, malformed).await;
        assert!(matches!(c.jwks().await, Err(Error::Malformed)));
        let (c, _) = reply(200, malformed).await;
        assert!(matches!(
            c.pre_veps(&taxpayer, "group").await,
            Err(Error::Malformed)
        ));
    }
    let (c, _) = reply(200, r#""opaque response""#).await;
    let doc = c.jwks().await.unwrap();
    assert_eq!(doc.as_json(), r#""opaque response""#);
    assert!(!format!("{doc:?}").contains("opaque"));
}

#[tokio::test]
async fn seti_distinguishes_an_absent_order_from_an_owner_rejection_and_a_lost_reply() {
    for (kind, expected) in [
        ("VepNotFoundException", Rejection::NotFound),
        ("OwnerCuitException", Rejection::Forbidden),
    ] {
        let (c, _) = reply(404, &format!(r#"{{"type":"{kind}"}}"#)).await;
        assert!(
            matches!(c.lookup(Lookup::Transaction(42), Qr::Omit).await, Err(Error::Http {status:404, reason}) if reason == expected)
        );
    }
    let (c, sent) = serve(String::new()).await;
    assert!(
        matches!(c.create(&order(), 1002, Qr::Omit).await, Err(Error::Uncertain(source)) if matches!(*source, Error::Transport))
    );
    assert!(
        sent.await
            .unwrap()
            .starts_with("POST /api/v1/veps HTTP/1.1")
    );
}
