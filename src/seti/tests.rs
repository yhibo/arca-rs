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
