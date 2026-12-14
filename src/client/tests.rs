//! Loopback exchanges exercise the actual HTTP client, WSAA and generated bindings.
//! This module can never load a real certificate or use a service endpoint.
use std::{sync::Arc, time::Duration};

use roxmltree::Document;
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::{TcpListener, TcpStream},
    sync::mpsc,
    task::JoinHandle,
};

use crate::{
    Client, ClientBuilder, Environment, Error, Nillable,
    auth::{AuthError, test_credentials, test_response},
    services::wsfev1::{FeCaeSolicitar, FeCompUltimoAutorizado, FeDummy},
};

const SOAP: &str = "http://schemas.xmlsoap.org/soap/envelope/";
const WSFE: &str = "http://ar.gov.afip.dif.FEV1/";
const LOGIN: &str = "http://wsaa.view.sua.dvadac.desein.afip.gov";
const CUIT: &str = "20123456786";

enum Reply {
    Raw(Vec<u8>),
    Disconnect,
    Stall,
}

fn reply(status: u16, body: String) -> Reply {
    xml_reply(status, body, "text/xml")
}

fn xml_reply(status: u16, body: String, media: &str) -> Reply {
    Reply::Raw(format!(
        "HTTP/1.1 {status} Response\r\nConnection: close\r\nContent-Type: {media}; charset=utf-8\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    ).into_bytes())
}

fn business(body: &str) -> Reply {
    reply(
        200,
        format!(
            r#"<soap:Envelope xmlns:soap="{SOAP}"><soap:Body xmlns="{WSFE}">{body}</soap:Body></soap:Envelope>"#
        ),
    )
}

fn last_number() -> Reply {
    business(
        "<FECompUltimoAutorizadoResponse><FECompUltimoAutorizadoResult>
          <PtoVta>7</PtoVta><CbteTipo>11</CbteTipo><CbteNro>42</CbteNro>
          <Events><Evt><Code>39</Code><Msg>scheduled &amp; announced</Msg></Evt></Events>
        </FECompUltimoAutorizadoResult></FECompUltimoAutorizadoResponse>",
    )
}

fn identity() -> ClientBuilder {
    Client::builder().identity(CUIT.parse().unwrap(), test_credentials())
}

fn lookup() -> FeCompUltimoAutorizado {
    FeCompUltimoAutorizado {
        pto_vta: 7,
        cbte_tipo: 11,
    }
}

struct Request {
    action: Option<String>,
    media: String,
    body: String,
}

async fn read_request(stream: &mut TcpStream) -> Request {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).await.unwrap();
    assert!(line.starts_with("POST "));
    let mut length = None;
    let mut action = None;
    let mut media = None;
    loop {
        line.clear();
        assert_ne!(reader.read_line(&mut line).await.unwrap(), 0);
        if line == "\r\n" {
            break;
        }
        let (name, value) = line.split_once(':').unwrap();
        match name.to_ascii_lowercase().as_str() {
            "content-length" => length = Some(value.trim().parse::<usize>().unwrap()),
            "soapaction" => action = Some(value.trim().to_owned()),
            "content-type" => media = Some(value.trim().to_owned()),
            _ => {}
        }
    }
    let mut bytes = vec![0; length.unwrap()];
    reader.read_exact(&mut bytes).await.unwrap();
    Request {
        action,
        media: media.expect("missing Content-Type"),
        body: String::from_utf8(bytes).unwrap(),
    }
}

pub(crate) struct Fixture {
    pub(crate) client: Client,
    requests: mpsc::UnboundedReceiver<Request>,
    task: JoinHandle<()>,
}

impl Fixture {
    async fn new(builder: ClientBuilder, replies: Vec<Reply>) -> Self {
        let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let mut client = builder.build().unwrap();
        let url = format!("http://{}/fixture", listener.local_addr().unwrap());
        Arc::get_mut(&mut client.0).unwrap().http.fixture = Some(url);
        let (tx, requests) = mpsc::unbounded_channel();
        let task = tokio::spawn(async move {
            let mut stalled = Vec::new();
            let mut replies = replies.into_iter();
            loop {
                let (mut socket, _) = listener.accept().await.unwrap();
                let request = read_request(&mut socket).await;
                if tx.send(request).is_err() {
                    return;
                }
                match replies.next() {
                    Some(Reply::Raw(bytes)) => socket.write_all(&bytes).await.unwrap(),
                    Some(Reply::Stall) => stalled.push(socket),
                    Some(Reply::Disconnect) => {}
                    None => panic!("unexpected additional HTTP request"),
                }
            }
        });
        Self {
            client,
            requests,
            task,
        }
    }

    // Each request enters this channel before the script can send its reply.
    fn next(&mut self, action: &str) -> String {
        self.next_soap(Some(action))
    }

    pub(crate) fn next_soap(&mut self, action: Option<&str>) -> String {
        let request = self.requests.try_recv().expect("missing HTTP request");
        let media = if action.is_some() {
            "text/xml"
        } else {
            "application/soap+xml"
        };
        assert_eq!(request.media, format!("{media}; charset=utf-8"));
        assert_eq!(request.action, action.map(|value| format!("\"{value}\"")));
        request.body
    }

    pub(crate) fn assert_finished(&mut self) {
        assert!(matches!(
            self.requests.try_recv(),
            Err(mpsc::error::TryRecvError::Empty)
        ));
        assert!(!self.task.is_finished(), "the loopback server failed");
    }
}

// Drive the real pool against a local socket for every schema and manual
// binding. Profile overrides below are synthetic, like the entire WSAA reply.
pub(crate) async fn contract_server(route: super::Route, success: String) -> Fixture {
    let mut replies = Vec::new();
    let builder = if route.authenticated {
        replies.push(reply(200, test_response()));
        identity()
            .ticket_service("wsddjj", "synthetic-profile")
            .ticket_service("wdiautides", "synthetic-profile")
    } else {
        Client::builder()
    };
    let (media, soap, code) = if route.service.soap12 {
        (
            "application/soap+xml",
            crate::http::SOAP12,
            "<s:Code><s:Value>s:Receiver</s:Value></s:Code>",
        )
    } else {
        ("text/xml", SOAP, "<faultcode>s:Receiver</faultcode>")
    };
    let fault = format!(
        "<s:Envelope xmlns:s='{soap}'><s:Body><s:Fault>{code}</s:Fault></s:Body></s:Envelope>"
    );
    let wrong = format!(
        "<s:Envelope xmlns:s='{soap}'><s:Body><unrelated xmlns='urn:test'/></s:Body></s:Envelope>"
    );
    replies.extend([
        xml_reply(200, success, media),
        xml_reply(500, fault, media),
        xml_reply(200, wrong, media),
    ]);
    Fixture::new(builder, replies).await
}

impl Drop for Fixture {
    fn drop(&mut self) {
        self.task.abort();
    }
}

#[tokio::test]
async fn explicit_login_warms_wsaa_without_a_business_request() {
    let mut server = Fixture::new(identity(), vec![reply(200, test_response())]).await;
    assert!(matches!(
        server.client.authenticate::<FeDummy>().await,
        Err(Error::Configuration(_))
    ));
    for _ in 0..2 {
        server
            .client
            .authenticate::<FeCompUltimoAutorizado>()
            .await
            .unwrap();
    }
    assert!(server.next("").contains("loginCms"));
    server.assert_finished();
}

#[tokio::test]
async fn authenticated_lookup_uses_one_ticket_across_clones_and_preserves_warnings() {
    let mut server = Fixture::new(
        identity().ticket_service("wsfev1", "unwanted-override"),
        vec![reply(200, test_response()), last_number(), last_number()],
    )
    .await;
    assert_eq!(server.client.environment(), Environment::Homologation);
    assert!(!format!("{:?}", server.client).contains(CUIT));
    let second = server.client.clone();
    let request = lookup();
    let (left, right) = tokio::join!(server.client.execute(&request), second.execute(&request));
    for result in [left, right] {
        let last = result.unwrap().fe_comp_ultimo_autorizado_result.unwrap();
        assert_eq!((last.pto_vta, last.cbte_tipo, last.cbte_nro), (7, 11, 42));
        let events = last.events.unwrap();
        let [Nillable::Value(event)] = events.evt.as_slice() else {
            panic!("expected one WSFE event");
        };
        assert_eq!(event.code, 39);
        assert_eq!(event.msg.as_deref(), Some("scheduled & announced"));
    }
    let auth = server.next("");
    let login = Document::parse(&auth).unwrap();
    assert!(
        login
            .descendants()
            .any(|n| n.has_tag_name((LOGIN, "loginCms")))
    );
    use base64::{Engine, engine::general_purpose::STANDARD};
    let value = login
        .descendants()
        .find(|n| n.has_tag_name((LOGIN, "in0")))
        .unwrap()
        .text()
        .unwrap();
    let cms = STANDARD.decode(value).unwrap();
    let service = b"<service>wsfe</service>";
    assert!(cms.windows(service.len()).any(|s| s == service));
    for _ in 0..2 {
        let body = server.next("http://ar.gov.afip.dif.FEV1/FECompUltimoAutorizado");
        let doc = Document::parse(&body).unwrap();
        let operation = doc
            .descendants()
            .find(|n| n.has_tag_name((WSFE, "FECompUltimoAutorizado")))
            .unwrap();
        let children = operation
            .descendants()
            .skip(1)
            .filter(|n| n.is_element())
            .map(|n| {
                assert_eq!(n.tag_name().namespace(), Some(WSFE));
                (n.tag_name().name(), n.text())
            })
            .collect::<Vec<_>>();
        assert_eq!(
            children,
            [
                ("Auth", None),
                ("Token", Some("sample-token")),
                ("Sign", Some("sample-sign")),
                ("Cuit", Some(CUIT)),
                ("PtoVta", Some("7")),
                ("CbteTipo", Some("11")),
            ]
        );
    }
    server.assert_finished();
}

#[tokio::test]
async fn dummy_needs_no_identity_and_never_sends_one() {
    let mut server = Fixture::new(identity(), vec![business(
        "<FEDummyResponse><FEDummyResult><AppServer>OK</AppServer><DbServer>DOWN</DbServer><AuthServer>OK</AuthServer></FEDummyResult></FEDummyResponse>"
    )]).await;
    let result = server
        .client
        .execute(&FeDummy {})
        .await
        .unwrap()
        .fe_dummy_result
        .unwrap();
    assert_eq!(result.db_server.as_deref(), Some("DOWN"));
    let body = server.next("http://ar.gov.afip.dif.FEV1/FEDummy");
    let doc = Document::parse(&body).unwrap();
    let dummy = doc
        .descendants()
        .find(|n| n.has_tag_name((WSFE, "FEDummy")))
        .unwrap();
    assert!(dummy.first_element_child().is_none());
    assert!(!body.contains(CUIT));
    server.assert_finished();
}

#[tokio::test]
async fn configuration_failures_are_local() {
    let mut server = Fixture::new(Client::builder(), vec![]).await;
    assert!(matches!(
        server.client.authenticate::<FeCompUltimoAutorizado>().await,
        Err(Error::Configuration(_))
    ));
    assert!(matches!(
        server.client.execute(&lookup()).await,
        Err(Error::Configuration(_))
    ));
    server.assert_finished();
    assert!(matches!(
        Client::builder().response_limit(0).build(),
        Err(Error::Configuration(_))
    ));
    assert!(matches!(
        Client::builder()
            .timeouts(Duration::from_secs(2), Duration::from_secs(1))
            .build(),
        Err(Error::Configuration(_))
    ));
    #[cfg(feature = "production")]
    assert!(matches!(
        identity().production().build(),
        Err(Error::Configuration(_))
    ));
}

#[tokio::test]
async fn authentication_fault_precedes_the_write_and_is_not_an_uncertain_invoice() {
    for status in [200, 500] {
        let fault = format!(
            r#"<s:Envelope xmlns:s="{SOAP}"><s:Body><s:Fault><faultcode>x:coe.notAuthorized</faultcode>
            <faultstring>private response</faultstring></s:Fault></s:Body></s:Envelope>"#
        );
        let mut server = Fixture::new(identity(), vec![reply(status, fault)]).await;
        let error = server
            .client
            .execute(&FeCaeSolicitar { fe_cae_req: None })
            .await
            .unwrap_err();
        assert!(!format!("{error:?} {error}").contains("private response"));
        assert!(matches!(error, Error::SoapFault(code) if code.code() == "coe.notAuthorized"));
        assert!(matches!(
            server.client.execute(&lookup()).await,
            Err(Error::Auth(AuthError::Blocked))
        ));
        server.next("");
        server.assert_finished();
    }
}

#[tokio::test]
async fn a_lost_write_response_requires_an_explicit_reconciliation_read() {
    for failure in [
        Reply::Disconnect,
        Reply::Stall,
        reply(200, "<truncated".into()),
        reply(503, "unavailable".into()),
    ] {
        let timeout = Duration::from_millis(750);
        let mut server = Fixture::new(
            identity().timeouts(timeout, timeout),
            vec![reply(200, test_response()), failure, last_number()],
        )
        .await;
        // Omit the optional payload to exercise transport behavior without invoice data.
        let error = server
            .client
            .execute(&FeCaeSolicitar { fe_cae_req: None })
            .await
            .unwrap_err();
        let Error::Uncertain {
            operation: "FECAESolicitar",
            source,
        } = error
        else {
            panic!("expected an uncertain write, got {error:?}");
        };
        assert!(matches!(
            *source,
            Error::Transport | Error::Timeout | Error::Malformed(_) | Error::Http(503)
        ));
        server.next("");
        server.next("http://ar.gov.afip.dif.FEV1/FECAESolicitar");
        server.assert_finished();
        let response = server.client.execute(&lookup()).await.unwrap();
        assert_eq!(
            response.fe_comp_ultimo_autorizado_result.unwrap().cbte_nro,
            42
        );
        server.next("http://ar.gov.afip.dif.FEV1/FECompUltimoAutorizado");
        server.assert_finished();
    }
}

#[tokio::test]
async fn read_errors_distinguish_redirects_truncation_and_encoding() {
    let mut server = Fixture::new(Client::builder(), vec![
        Reply::Raw(b"HTTP/1.1 307 Temporary Redirect\r\nLocation: /forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec()),
        Reply::Raw(b"HTTP/1.1 200 OK\r\nContent-Length: 20\r\nConnection: close\r\n\r\nshort".to_vec()),
        Reply::Raw(b"HTTP/1.1 200 OK\r\nContent-Length: 1\r\nConnection: close\r\n\r\n\xff".to_vec()),
        last_number(),
    ]).await;
    let dummy = FeDummy {};
    assert!(matches!(
        server.client.execute(&dummy).await,
        Err(Error::Http(307))
    ));
    assert!(matches!(
        server.client.execute(&dummy).await,
        Err(Error::Transport)
    ));
    assert!(matches!(
        server.client.execute(&dummy).await,
        Err(Error::Malformed("encoding"))
    ));
    assert!(matches!(
        server.client.execute(&dummy).await,
        Err(Error::Malformed("FEDummyResponse"))
    ));
    for _ in 0..4 {
        server.next("http://ar.gov.afip.dif.FEV1/FEDummy");
    }
    server.assert_finished();
}

#[tokio::test]
async fn response_limit_applies_to_declared_and_streamed_lengths() {
    let mut server = Fixture::new(Client::builder().response_limit(8), vec![
        Reply::Raw(b"HTTP/1.1 200 OK\r\nContent-Length: 4096\r\nConnection: close\r\n\r\n".to_vec()),
        Reply::Raw(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n5\r\n12345\r\n4\r\n6789\r\n0\r\n\r\n".to_vec()),
    ]).await;
    for _ in 0..2 {
        assert!(matches!(
            server.client.execute(&FeDummy {}).await,
            Err(Error::ResponseLimit)
        ));
        server.next("http://ar.gov.afip.dif.FEV1/FEDummy");
    }
    server.assert_finished();
}

#[tokio::test]
async fn invoice_lost_reply_is_recovered_by_exact_number_without_resubmission() {
    use crate::invoice::{InvoiceC, Pesos, Reconciliation};
    use time::{
        OffsetDateTime,
        macros::{format_description, offset},
    };

    let date = OffsetDateTime::now_utc().to_offset(offset!(-3)).date();
    let fmt = format_description!("[year][month][day]");
    let issued = date.format(fmt).unwrap();
    let expiry = (date + time::Duration::days(10)).format(fmt).unwrap();
    let lookup = business(&format!(
        "<FECompConsultarResponse><FECompConsultarResult><ResultGet>
            <Concepto>1</Concepto><DocTipo>96</DocTipo><DocNro>12345678</DocNro>
            <CbteDesde>42</CbteDesde><CbteHasta>42</CbteHasta><CbteFch>{issued}</CbteFch>
            <ImpTotal>123.05</ImpTotal><ImpTotConc>0</ImpTotConc><ImpNeto>123.05</ImpNeto>
            <ImpOpEx>0</ImpOpEx><ImpTrib>0</ImpTrib><ImpIVA>0</ImpIVA>
            <MonId>PES</MonId><MonCotiz>1</MonCotiz><CondicionIVAReceptorId>5</CondicionIVAReceptorId>
            <Resultado>A</Resultado><CodAutorizacion>01234567891234</CodAutorizacion>
            <EmisionTipo>CAE</EmisionTipo><FchVto>{expiry}</FchVto><FchProceso>{issued}120000</FchProceso>
            <PtoVta>7</PtoVta><CbteTipo>11</CbteTipo>
        </ResultGet></FECompConsultarResult></FECompConsultarResponse>"
    ));
    let mut server = Fixture::new(
        identity(),
        vec![reply(200, test_response()), Reply::Disconnect, lookup],
    )
    .await;
    let mut invoice = InvoiceC::products(
        &server.client,
        7,
        42,
        12_345_678,
        &issued,
        Pesos::from_centavos(12_305).unwrap(),
    )
    .unwrap();
    assert!(matches!(
        invoice.authorize().await,
        Err(Error::Uncertain { .. })
    ));
    assert!(matches!(
        invoice.authorize().await,
        Err(Error::Configuration(_))
    ));
    let Reconciliation::Confirmed(receipt) = invoice.reconcile().await.unwrap() else {
        panic!("expected confirmation from lookup")
    };
    assert_eq!(receipt.cae(), "01234567891234");
    assert_eq!(receipt.expires_on(), expiry);
    assert!(matches!(
        invoice.authorize().await,
        Err(Error::Configuration(_))
    ));
    server.next("");
    let write = server.next("http://ar.gov.afip.dif.FEV1/FECAESolicitar");
    let read = server.next("http://ar.gov.afip.dif.FEV1/FECompConsultar");
    for body in [&write, &read] {
        let doc = Document::parse(body).unwrap();
        for (tag, expected) in [("Cuit", CUIT), ("PtoVta", "7"), ("CbteTipo", "11")] {
            assert_eq!(
                doc.descendants()
                    .find(|n| n.has_tag_name((WSFE, tag)))
                    .unwrap()
                    .text(),
                Some(expected)
            );
        }
    }
    assert!(write.contains("<m:CbteDesde>42</m:CbteDesde>"));
    assert!(read.contains("<m:CbteNro>42</m:CbteNro>"));
    server.assert_finished();
}

#[cfg(feature = "tax")]
#[tokio::test]
async fn profile_specific_service_uses_only_its_explicit_ticket_name() {
    use crate::services::wsddjj::Consulta;
    use base64::{Engine, engine::general_purpose::STANDARD};

    let request = Consulta {
        file_name: "synthetic.txt".into(),
        formulario: 1,
        contribuyente_cuit: CUIT.parse().unwrap(),
        md5: "0".repeat(32),
    };
    let mut missing = Fixture::new(identity().ticket_service("other", "unrelated"), vec![]).await;
    assert!(matches!(
        missing.client.execute(&request).await,
        Err(Error::Configuration(_))
    ));
    missing.assert_finished();

    let response = format!(
        "<s:Envelope xmlns:s='{SOAP}'><s:Body><m:consultaResponse xmlns:m='http://domain.presentacion.seti.osiris.afip.gov/'/></s:Body></s:Envelope>"
    );
    let mut server = Fixture::new(
        identity().ticket_service("wsddjj", "synthetic-profile"),
        vec![reply(200, test_response()), reply(200, response)],
    )
    .await;
    assert!(
        server
            .client
            .execute(&request)
            .await
            .unwrap()
            .return_value
            .is_none()
    );
    let signed = server.next("");
    let login = Document::parse(&signed).unwrap();
    let input = login
        .descendants()
        .find(|n| n.has_tag_name((LOGIN, "in0")))
        .unwrap();
    let cms = STANDARD.decode(input.text().unwrap()).unwrap();
    let expected = b"<service>synthetic-profile</service>";
    assert!(cms.windows(expected.len()).any(|s| s == expected));
    let body = server.next("");
    assert!(body.contains("<fileName>synthetic.txt</fileName>"));
    server.assert_finished();
}

#[cfg(all(feature = "invoicing", feature = "production"))]
#[tokio::test]
async fn absent_production_route_never_falls_back_to_sandbox() {
    use crate::services::wsbfe::BfeDummy;
    let mut server = Fixture::new(Client::builder().production(), vec![]).await;
    assert!(matches!(
        server.client.execute(&BfeDummy {}).await,
        Err(Error::Configuration(_))
    ));
    server.assert_finished();
}

#[tokio::test]
async fn shared_tickets_restore_wsaa_without_replaying_login_after_restart() {
    use crate::auth::{StoreError, TICKET_KEY_BYTES, TestStore};
    let store = Arc::new(TestStore::default());
    let key = [1; TICKET_KEY_BYTES];
    let builder = Client::builder().shared_tickets(store.clone(), &key);
    assert!(matches!(builder.build(), Err(Error::Configuration(_))));
    let action = "http://ar.gov.afip.dif.FEV1/FECompUltimoAutorizado";
    let mut first = Fixture::new(
        identity().shared_tickets(store.clone(), &key),
        vec![reply(200, test_response()), last_number()],
    )
    .await;
    first.client.execute(&lookup()).await.unwrap();
    first.next("");
    first.next(action);
    first.assert_finished();
    drop(first);

    let mut next = Fixture::new(
        identity().shared_tickets(store.clone(), &key),
        vec![last_number()],
    )
    .await;
    next.client.execute(&lookup()).await.unwrap();
    let body = next.next(action);
    assert!(body.contains("sample-token") && body.contains("sample-sign") && body.contains(CUIT));
    store
        .denied
        .store(true, std::sync::atomic::Ordering::SeqCst);
    assert!(matches!(
        next.client.execute(&lookup()).await,
        Err(Error::Auth(AuthError::Store(StoreError::Denied)))
    ));
    next.assert_finished();
}

#[cfg(feature = "resilience")]
mod resilience;
