//! Offline structural evidence and separate, explicit live health checks.
//! Fixture roots were built independently and checked with libxml2's XMLSchema.

use roxmltree::{Document, Node};

use crate::{
    Operation, client, http,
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
    let session = route.authenticated.then_some(Session {
        cuit: "20123456786",
        token: "sample-token",
        sign: "sample-sign",
    });
    let xml = client::encode(&typed, session).expect("request encoding");
    let doc = Document::parse(&xml).unwrap();
    assert!(doc.root_element().has_tag_name((soap, "Envelope")));
    if request.is_empty() {
        let body = doc.root_element().first_element_child().unwrap();
        assert!(body.has_tag_name((soap, "Body")) && body.first_element_child().is_none());
    } else {
        compare(sample.root_element(), http::payload(&doc).unwrap());
    }

    let reply = format!("<s:Envelope xmlns:s='{soap}'><s:Body>{response}</s:Body></s:Envelope>");
    let result: R::Response = wire::decode(&reply, ns, route.output).expect("response decoding");
    // Catch silently dropped fields, precision loss, namespace drift and order changes.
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
    compare(
        Document::parse(response).unwrap().root_element(),
        Document::parse(&writer.xml).unwrap().root_element(),
    );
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
    client
        .execute(&request)
        .await
        .expect("typed status exchange");
}

include!("contract_cases.rs");
