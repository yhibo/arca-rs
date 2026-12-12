use super::*;
use crate::{
    Operation, client, http,
    wire::{self, Session},
};

fn decode<R: Operation>(payload: &str) -> Result<R::Response, Error> {
    let xml = format!(
        "<s:Envelope xmlns:s='http://schemas.xmlsoap.org/soap/envelope/'><s:Body>{payload}</s:Body></s:Envelope>"
    );
    let route = R::ROUTE;
    wire::decode(&xml, route.service.namespace, route.output)
}

#[test]
fn health_uses_its_own_namespace_without_credentials() {
    let xml = client::encode(&Dummy {}, None).unwrap();
    let doc = http::document(&xml).unwrap();
    let request = http::payload(&doc).unwrap();
    assert!(request.has_tag_name(("http://afip.gob.ar/ws/sud_restricciones", "dummyRequest")));
    assert!(request.first_element_child().is_none());
    let reply = decode::<Dummy>(
        "<dummyResponse xmlns='http://afip.gob.ar/ws/sud_restricciones'>
            <return><appserver>OK</appserver><authserver>ERROR</authserver><dbserver>OK</dbserver></return>
        </dummyResponse>",
    ).unwrap();
    assert_eq!(reply.return_value.authserver, "ERROR");
}

fn check_query<R: Operation>(request: R, name: &str) {
    assert!(R::ROUTE.authenticated);
    assert!(!R::ROUTE.write);
    assert_eq!(R::ROUTE.service.ticket, "sud_restricciones");
    let xml = client::encode(
        &request,
        Some(Session {
            cuit: "20123456786",
            token: "sample&token",
            sign: "sample-sign",
        }),
    )
    .unwrap();
    let doc = http::document(&xml).unwrap();
    let root = http::payload(&doc).unwrap();
    let ns = "http://afip.gob.ar/ws/sud";
    assert!(root.has_tag_name((ns, name)));
    let fields = root
        .children()
        .filter(roxmltree::Node::is_element)
        .map(|node| {
            assert_eq!(node.tag_name().namespace(), Some(ns));
            (node.tag_name().name(), node.text().unwrap())
        })
        .collect::<Vec<_>>();
    assert_eq!(
        fields,
        [
            ("cuit", "30000000007"),
            ("cuitRepresentado", "20123456786"),
            ("token", "sample&token"),
            ("sign", "sample-sign"),
        ]
    );
}

#[test]
fn debt_query_distinguishes_the_subject_from_the_authorized_institution() {
    let cuit: Cuit = "30000000007".parse().unwrap();
    check_query(TieneDeuda { cuit: cuit.clone() }, "tieneDeudaRequest");
    check_query(TieneDeudaV2 { cuit }, "tieneDeudaV2Request");
    let result = decode::<TieneDeuda>(
        "<tieneDeudaResponse xmlns='http://afip.gob.ar/ws/sud'>
          <tieneDeuda>false</tieneDeuda><consultaId>9007199254740993</consultaId>
        </tieneDeudaResponse>",
    )
    .unwrap();
    assert!(!result.tiene_deuda);
    assert_eq!(result.consulta_id, Some(9_007_199_254_740_993));
    for field in [
        "",
        "<tieneDeuda>unknown</tieneDeuda>",
        "<tieneDeuda>false</tieneDeuda><tieneDeuda>true</tieneDeuda>",
    ] {
        assert!(
            decode::<TieneDeuda>(&format!(
                "<tieneDeudaResponse xmlns='http://afip.gob.ar/ws/sud'>{field}</tieneDeudaResponse>"
            ))
            .is_err()
        );
    }
}

#[test]
fn v2_preserves_periods_and_server_metadata_without_conflating_namespaces() {
    let xml = "<tieneDeudaV2Response xmlns='http://afip.gob.ar/ws/sud'>
        <tieneDeuda>true</tieneDeuda>
        <deudas>
          <deuda><impuesto>301</impuesto><periodoFiscal>202501</periodoFiscal></deuda>
          <deuda><impuesto>351</impuesto><periodoFiscal>202502</periodoFiscal></deuda>
        </deudas>
        <consultaId>123</consultaId><metadata>
          <fechaHora>2025-04-11T15:45:13-0300</fechaHora><servidor>synthetic</servidor>
        </metadata>
    </tieneDeudaV2Response>";
    let result = decode::<TieneDeudaV2>(xml).unwrap();
    assert!(result.tiene_deuda);
    let rows = result.deudas.unwrap().deuda;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].impuesto, 301);
    assert_eq!(rows[1].periodo_fiscal, "202502");
    assert_eq!(
        result.metadata.unwrap().fecha_hora.as_deref(),
        Some("2025-04-11T15:45:13-0300")
    );
    assert!(decode::<TieneDeudaV2>(&xml.replace("/ws/sud'", "/ws/sud_restricciones'")).is_err());
    let empty = decode::<TieneDeudaV2>(
        "<tieneDeudaV2Response xmlns='http://afip.gob.ar/ws/sud'><tieneDeuda>0</tieneDeuda></tieneDeudaV2Response>",
    ).unwrap();
    assert!(!empty.tiene_deuda);
    assert_eq!(empty.deudas, None);
}
