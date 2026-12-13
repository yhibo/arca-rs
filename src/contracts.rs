//! Offline structural evidence and separate, explicit live health checks.
//! Fixture roots were built independently and checked with libxml2's XMLSchema.

mod business;
mod inventory;

use roxmltree::{Document, Node};

use crate::{
    Error, Operation, client, http,
    wire::{self, Session, Wire, Writer},
};

fn compare(expected: Node<'_, '_>, actual: Node<'_, '_>) {
    assert_eq!(
        expected.tag_name().namespace(),
        actual.tag_name().namespace()
    );
    assert_eq!(expected.tag_name().name(), actual.tag_name().name());
    assert_eq!(expected.attributes().len(), actual.attributes().len());
    for a in expected.attributes() {
        assert!(
            actual.attributes().any(|b| a.name() == b.name()
                && a.namespace() == b.namespace()
                && a.value() == b.value()),
            "attribute {}",
            a.name()
        );
    }
    let mut children = actual.children().filter(Node::is_element);
    for child in expected.children().filter(Node::is_element) {
        compare(child, children.next().expect("missing element"));
    }
    assert!(children.next().is_none(), "extra element");
    assert_eq!(expected.text().unwrap_or(""), actual.text().unwrap_or(""));
}

fn verify<R: Operation>(fixture: &str) {
    let (request, response) = fixture.split_once('\t').unwrap();
    let route = R::ROUTE;
    inventory::check(route, R::NAME, std::any::type_name::<R>());
    let service = route.service;
    let ns = service.namespace;
    let soap = if service.soap12 {
        http::SOAP12
    } else {
        http::SOAP
    };
    let sample = Document::parse(if request.is_empty() {
        "<empty/>"
    } else {
        request
    })
    .unwrap();
    let typed = R::read(sample.root_element(), ns).expect("request fields");
    let reply = format!("<s:Envelope xmlns:s='{soap}'><s:Body>{response}</s:Body></s:Envelope>");
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let mut server = runtime.block_on(client::tests::contract_server(route, reply));
    let result = runtime
        .block_on(server.client.execute(&typed))
        .expect("typed HTTP response");
    if route.authenticated {
        let login = server.next_soap(Some(""));
        assert!(login.contains("loginCms"), "missing WSAA exchange");
    }
    let action = (!service.soap12).then_some(route.action);
    let xml = server.next_soap(action);
    let doc = Document::parse(&xml).unwrap();
    assert!(doc.root_element().has_tag_name((soap, "Envelope")));
    if request.is_empty() {
        let body = doc.root_element().first_element_child().unwrap();
        assert!(body.has_tag_name((soap, "Body")) && body.first_element_child().is_none());
    } else {
        compare(sample.root_element(), http::payload(&doc).unwrap());
    }

    check_response(&result, route, response);
    for &(input, output) in inventory::alternatives(service.id, R::NAME) {
        if input != "-" {
            let sample = Document::parse(input).unwrap();
            let typed = R::read(sample.root_element(), ns).expect("alternate request fields");
            let session = route.authenticated.then_some(Session {
                cuit: "20123456786",
                token: "sample-token",
                sign: "sample-sign",
            });
            let xml = client::encode(&typed, session).expect("alternate request encoding");
            let doc = Document::parse(&xml).unwrap();
            compare(sample.root_element(), http::payload(&doc).unwrap());
        }
        if output != "-" {
            let reply =
                format!("<s:Envelope xmlns:s='{soap}'><s:Body>{output}</s:Body></s:Envelope>");
            let result: R::Response =
                wire::decode(&reply, ns, route.output).expect("alternate response");
            check_response(&result, route, output);
        }
    }

    // Two separate, deliberate attempts on a loopback-only client. A fault
    // and a different operation's response must never look like success.
    for is_fault in [true, false] {
        let error = runtime
            .block_on(server.client.execute(&typed))
            .err()
            .expect("bad response accepted");
        check_failure(error, route, R::NAME, is_fault);
        assert!(server.next_soap(action) == xml, "request changed");
    }
    server.assert_finished();
}

fn serialized(result: &impl Wire, route: client::Route) -> zeroize::Zeroizing<String> {
    let service = route.service;
    let ns = service.namespace;
    let mut writer = Writer {
        xml: format!(
            "<m:{} xmlns:m='{ns}' xmlns:xsi='{}'{}>",
            route.output,
            wire::XSI,
            service.extra_namespaces
        )
        .into(),
        session: None,
    };
    result.write(&mut writer).unwrap();
    writer.close(&format!("m:{}", route.output));
    writer.xml
}

fn check_response(result: &impl Wire, route: client::Route, response: &str) {
    // Catch silently dropped fields, precision loss, namespace drift and order changes.
    compare(
        Document::parse(response).unwrap().root_element(),
        Document::parse(&serialized(result, route))
            .unwrap()
            .root_element(),
    );
}

fn check_failure(error: Error, route: client::Route, operation: &str, is_fault: bool) {
    let cause = match error {
        Error::Uncertain {
            operation: affected,
            source,
        } if route.write => {
            assert_eq!(affected, operation);
            *source
        }
        cause if !route.write => cause,
        other => panic!("wrong write outcome for {operation}: {other:?}"),
    };
    if is_fault {
        assert!(matches!(cause, Error::SoapFault(f) if f.code() == "Receiver"));
    } else {
        assert!(matches!(cause, Error::Malformed(field) if field == route.output));
    }
}

async fn probe<R: Operation>(request: R) {
    let service = R::ROUTE.service;
    let host = service
        .sandbox
        .strip_prefix("https://")
        .unwrap()
        .split('/')
        .next()
        .unwrap();
    assert!(
        [
            ".afip.gov.ar",
            ".arca.gov.ar",
            ".afip.gob.ar",
            ".arca.gob.ar"
        ]
        .iter()
        .any(|suffix| host.ends_with(suffix))
    );
    assert!(
        ["homo", "testdia", "qaext", "stable-middleware-tecno-ext"]
            .iter()
            .any(|part| host.contains(part))
    );
    assert!(
        !R::ROUTE.write && !R::ROUTE.authenticated && R::NAME.to_lowercase().ends_with("dummy")
    );
    let client = crate::Client::builder().build().unwrap();
    assert_eq!(client.environment(), crate::Environment::Homologation);
    let result = client
        .execute(&request)
        .await
        .expect("typed status exchange");
    let xml = serialized(&result, R::ROUTE);
    let doc = Document::parse(&xml).unwrap();
    // Empty optional containers are valid XML but supply no service evidence.
    // Publish only a classification. A valid reply can report a degraded server.
    let status = component_status(&doc).expect("incomplete status reply");
    eprintln!("{} components_ok={status}", service.id);
}

fn component_status(doc: &Document<'_>) -> Option<bool> {
    let mut ok = true;
    for name in ["appserver", "authserver", "dbserver"] {
        let mut fields = doc.descendants().filter(|element| {
            element.is_element() && element.tag_name().name().eq_ignore_ascii_case(name)
        });
        let value = fields.next()?.text()?.trim();
        if value.is_empty() || fields.next().is_some() {
            return None;
        }
        ok &= value.eq_ignore_ascii_case("OK");
    }
    Some(ok)
}

#[test]
fn public_status_distinguishes_complete_degraded_and_missing_components() {
    for (db, expected) in [
        ("<DBServer>ok</DBServer>", Some(true)),
        ("<DBServer>down</DBServer>", Some(false)),
        ("", None),
        ("<DBServer/>", None),
        ("<dbserver>OK</dbserver><DBServer>ERROR</DBServer>", None),
    ] {
        let xml =
            format!("<status><AppServer>OK</AppServer>{db}<authserver>OK</authserver></status>");
        assert_eq!(component_status(&Document::parse(&xml).unwrap()), expected);
    }
}

include!("contract_cases.rs");
