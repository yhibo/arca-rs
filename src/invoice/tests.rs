//! Synthetic WSFE v4.8 samples, in the order required by the SOAP 1.1 schema.
use super::*;
use crate::{
    auth::test_credentials,
    client::encode,
    wire::{Session, decode},
};
use proptest::prelude::*;
use time::macros::date;

const NS: &str = "http://ar.gov.afip.dif.FEV1/";
const ISSUER: &str = "20123456786";

fn client() -> Client {
    Client::builder()
        .identity(ISSUER.parse().unwrap(), test_credentials())
        .build()
        .unwrap()
}

fn invoice() -> InvoiceC {
    InvoiceC::products(
        &client(),
        7,
        42,
        12_345_678,
        "20240229",
        Pesos::from_centavos(12_305).unwrap(),
    )
    .unwrap()
}

fn buyers() -> [(Buyer, i32, i64); 5] {
    // Use the same synthetic digits across types so they cannot substitute for one another.
    let digits = "30000000007";
    [
        (Buyer::dni(12_345_678).unwrap(), 96, 12_345_678),
        (
            Buyer::cuit(&digits.parse().unwrap()).unwrap(),
            80,
            30_000_000_007,
        ),
        (Buyer::cuil(digits).unwrap(), 86, 30_000_000_007),
        (Buyer::cdi(digits).unwrap(), 87, 30_000_000_007),
        (Buyer::unidentified(), 99, 0),
    ]
}

fn invoice_for(client: &Client, buyer: Buyer) -> Result<InvoiceC, Error> {
    InvoiceC::products_for(
        client,
        7,
        42,
        buyer,
        "20240229",
        Pesos::from_centavos(12_305).unwrap(),
    )
}

fn envelope(name: &str, inner: &str) -> String {
    format!(
        r#"<s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/"><s:Body>
        <{name}Response xmlns="{NS}"><{name}Result>{inner}</{name}Result></{name}Response>
        </s:Body></s:Envelope>"#
    )
}

const HEADER: &str = "<FeCabResp><Cuit>20123456786</Cuit><PtoVta>7</PtoVta>
    <CbteTipo>11</CbteTipo><FchProceso>20240228121314</FchProceso>
    <CantReg>1</CantReg><Resultado>A</Resultado></FeCabResp>";
const DETAILS: &str = "<Concepto>1</Concepto><DocTipo>96</DocTipo><DocNro>12345678</DocNro>
    <CbteDesde>42</CbteDesde><CbteHasta>42</CbteHasta><CbteFch>20240229</CbteFch>";
const OBS: &str =
    "<Observaciones><Obs><Code>123</Code><Msg>private &amp; sensitive</Msg></Obs></Observaciones>";
const CAE: &str = "<CAE>01234567891234</CAE><CAEFchVto>20240310</CAEFchVto>";
const EVENTS: &str = "<Events><Evt><Code>39</Code><Msg>event</Msg></Evt></Events>";
const ERRORS: &str = "<Errors><Err><Code>10005</Code><Msg>point invalid</Msg></Err></Errors>";
const TOTALS: &str =
    "<ImpTotal>1.2305E2</ImpTotal><ImpTotConc>0</ImpTotConc><ImpNeto>123.0500</ImpNeto>
    <ImpOpEx>0</ImpOpEx><ImpTrib>0.000</ImpTrib><ImpIVA>0</ImpIVA><FchServDesde/>
    <MonId>PES</MonId><MonCotiz>1</MonCotiz><CondicionIVAReceptorId>5</CondicionIVAReceptorId>";
const LOOKUP: &str = "<Resultado>A</Resultado><CodAutorizacion>01234567891234</CodAutorizacion>
    <EmisionTipo>CAE</EmisionTipo><FchVto>20240310</FchVto><FchProceso>20240228</FchProceso>
    <PtoVta>7</PtoVta><CbteTipo>11</CbteTipo>";

fn approved() -> String {
    format!(
        "{HEADER}<FeDetResp><FECAEDetResponse>{DETAILS}<Resultado>A</Resultado>{OBS}{CAE}</FECAEDetResponse></FeDetResp>{EVENTS}"
    )
}

fn submit_reply(body: &str) -> fe::FeCaeSolicitarResponse {
    decode(
        &envelope("FECAESolicitar", body),
        NS,
        "FECAESolicitarResponse",
    )
    .unwrap()
}

fn lookup_reply(body: &str) -> fe::FeCompConsultarResponse {
    decode(
        &envelope("FECompConsultar", body),
        NS,
        "FECompConsultarResponse",
    )
    .unwrap()
}

#[test]
fn issue_window_and_invoice_bounds() {
    let client = client();
    let max = Pesos::from_centavos(999_999_999_999_999).unwrap();
    assert!(Pesos::from_centavos(1_000_000_000_000_000).is_err());
    assert!(Pesos::from_centavos(0).is_err());
    let build = |point, number, dni, day| InvoiceC::products(&client, point, number, dni, day, max);
    let invoice = build(99_998, 99_999_999, 99_999_999, "20240229").unwrap();
    assert!(invoice.request(date!(2024 - 02 - 24)).is_ok());
    assert!(invoice.request(date!(2024 - 02 - 23)).is_err());
    assert!(invoice.request(date!(2024 - 03 - 01)).is_err());
    for (p, n, d) in [
        (0, 1, 1),
        (99_999, 1, 1),
        (1, 0, 1),
        (1, 100_000_000, 1),
        (1, 1, 0),
        (1, 1, 100_000_000),
    ] {
        assert!(build(p, n, d, "20240229").is_err());
    }
    for day in ["20230229", "20241232", "2024-02-29", "00000101", "٢٠٢٤"] {
        assert!(build(1, 1, 1, day).is_err());
    }
    assert!(matches!(
        InvoiceC::products(
            &Client::builder().build().unwrap(),
            1,
            1,
            1,
            "20240229",
            max
        ),
        Err(Error::Configuration(_))
    ));
}

#[test]
fn buyer_validation_preserves_numeric_document_identity() {
    assert!(Buyer::dni(0).is_err());
    assert!(Buyer::dni(100_000_000).is_err());
    let leading_zero = "01000000007";
    assert!(Buyer::cuit(&leading_zero.parse().unwrap()).is_err());
    for digits in [
        leading_zero,
        "00000000000",
        "30000000008",
        "3000000007",
        "300000000007",
        "30-00000000-7",
        "3000000000X",
        "300000000٧",
    ] {
        assert_eq!(Buyer::cuil(digits), Err(InvalidValue::Field("DocNro")));
        assert_eq!(Buyer::cdi(digits), Err(InvalidValue::Field("DocNro")));
    }
}

#[cfg(feature = "production")]
#[test]
fn unidentified_buyer_is_blocked_before_production_credentials_are_needed() {
    let production = Client::builder().production().build().unwrap();
    assert!(matches!(
        invoice_for(&production, Buyer::unidentified()),
        Err(Error::Configuration(
            "unidentified buyers require homologation"
        ))
    ));
    assert!(matches!(
        invoice_for(&production, Buyer::dni(1).unwrap()),
        Err(Error::Configuration("set a client identity"))
    ));
}

#[cfg(feature = "production")]
#[test]
fn unidentified_sale_checks_the_rule_boundary_and_binds_date_and_total() {
    let day = "20260701";
    let below = Pesos::from_centavos(999_999_999).unwrap();
    let at = Pesos::from_centavos(1_000_000_000).unwrap();
    let above = Pesos::from_centavos(1_000_000_001).unwrap();
    assert!(Buyer::unidentified_for("20260630", below).is_err());
    assert!(Buyer::unidentified_for("20260732", below).is_err());
    assert!(Buyer::unidentified_for(day, at).is_err());
    assert!(Buyer::unidentified_for(day, above).is_err());
    let buyer = Buyer::unidentified_for(day, below).unwrap();
    assert_eq!((buyer.document_type(), buyer.document_number()), (99, 0));
    assert_eq!(format!("{buyer:?}"), "Buyer([redacted])");

    // No credentials and no requests. Only an exact match reaches the
    // identity check. The unbound constructor remains homologation-only.
    let production = Client::builder().production().build().unwrap();
    let build = |client, issue_date, total| {
        InvoiceC::products_for(client, 7, 42, buyer.clone(), issue_date, total)
    };
    assert!(matches!(
        build(&production, day, below),
        Err(Error::Configuration("set a client identity"))
    ));
    for (date, total) in [
        ("20260702", below),
        (day, at),
        (day, Pesos::from_centavos(1).unwrap()),
    ] {
        assert!(matches!(
            build(&production, date, total),
            Err(Error::Configuration(
                "unidentified sale date or total changed"
            ))
        ));
    }

    let invoice = build(&client(), day, below).unwrap();
    let payload = invoice
        .request(date!(2026 - 07 - 01))
        .unwrap()
        .fe_cae_req
        .unwrap();
    let rows = payload.fe_det_req.unwrap().fe_cae_det_request;
    let [Nillable::Value(row)] = rows.as_slice() else {
        panic!("expected a single item")
    };
    assert_eq!((row.doc_tipo, row.doc_nro), (99, 0));
    assert_eq!(row.condicion_iva_receptor_id, Some(5));
    assert_eq!(centavos(&row.imp_total), Some(below.centavos()));
}

#[test]
fn serialized_goods_invoice_has_one_number_and_no_service_or_tax_lines() {
    assert_goods_invoice(&invoice(), 96, 12_345_678);
    let client = client();
    for (buyer, kind, number) in buyers() {
        assert_eq!(buyer.document_type(), kind);
        assert_eq!(buyer.document_number(), number);
        assert_eq!(buyer.vat_condition(), 5);
        assert_eq!(format!("{buyer:?}"), "Buyer([redacted])");
        let invoice = invoice_for(&client, buyer).unwrap();
        assert_eq!(format!("{invoice:?}"), "InvoiceC([redacted])");
        assert_goods_invoice(&invoice, kind, number);
    }
}

fn assert_goods_invoice(invoice: &InvoiceC, kind: i32, number: i64) {
    let request = invoice.request(date!(2024 - 02 - 28)).unwrap();
    let xml = encode(
        &request,
        Some(Session {
            token: "sample",
            sign: "synthetic",
            cuit: ISSUER,
        }),
    )
    .unwrap();
    let doc = roxmltree::Document::parse(&xml).unwrap();
    let kind = kind.to_string();
    let number = number.to_string();
    for (name, expected) in [
        ("Cuit", ISSUER),
        ("CantReg", "1"),
        ("PtoVta", "7"),
        ("CbteTipo", "11"),
        ("Concepto", "1"),
        ("DocTipo", kind.as_str()),
        ("DocNro", number.as_str()),
        ("CbteDesde", "42"),
        ("CbteHasta", "42"),
        ("CbteFch", "20240229"),
        ("ImpTotal", "123.05"),
        ("ImpNeto", "123.05"),
        ("ImpIVA", "0"),
        ("ImpTrib", "0"),
        ("ImpTotConc", "0"),
        ("ImpOpEx", "0"),
        ("MonId", "PES"),
        ("MonCotiz", "1"),
        ("CondicionIVAReceptorId", "5"),
    ] {
        let mut values = doc
            .descendants()
            .filter(|node| node.has_tag_name((NS, name)));
        assert_eq!(
            values.next().and_then(|node| node.text()),
            Some(expected),
            "{name}"
        );
        assert!(values.next().is_none(), "duplicate {name}");
    }
    for tag in [
        "FchServDesde",
        "Iva",
        "Tributos",
        "FchVtoPago",
        "Opcionales",
    ] {
        assert!(
            !doc.descendants().any(|n| n.has_tag_name((NS, tag))),
            "{tag}"
        );
    }
}

#[test]
fn approval_and_reconciliation_require_both_buyer_fields() {
    let client = client();
    let approval = approved();
    let lookup = format!("<ResultGet>{DETAILS}{TOTALS}{LOOKUP}</ResultGet>");
    let original = "<DocTipo>96</DocTipo><DocNro>12345678</DocNro>";
    for (buyer, kind, number) in buyers() {
        let invoice = invoice_for(&client, buyer).unwrap();
        let replies = |kind, number| {
            let document = format!("<DocTipo>{kind}</DocTipo><DocNro>{number}</DocNro>");
            (
                invoice.authorization(submit_reply(&approval.replace(original, &document))),
                invoice.reconciliation(lookup_reply(&lookup.replace(original, &document))),
            )
        };
        assert!(matches!(
            replies(kind, number),
            (
                Ok(Authorization::Approved(_)),
                Ok(Reconciliation::Confirmed(_))
            )
        ));
        let other_kind = if kind == 80 { 86 } else { 80 };
        for (wrong_kind, wrong_number) in [(other_kind, number), (kind, number + 1)] {
            assert!(matches!(
                replies(wrong_kind, wrong_number),
                (
                    Err(Error::Uncertain { .. }),
                    Ok(Reconciliation::Conflict(_))
                )
            ));
        }
    }
}

#[test]
fn warnings_survive_approval_without_exposing_invoice_data_in_debug() {
    let invoice = invoice();
    let result = invoice.authorization(submit_reply(&approved())).unwrap();
    let debug = format!("{invoice:?} {result:?} {:?}", invoice.total);
    for private in [
        ISSUER,
        "12345678",
        "01234567891234",
        "12305",
        "private",
        "20240229",
    ] {
        assert!(!debug.contains(private));
    }
    let Authorization::Approved(receipt) = result else {
        panic!("expected approval")
    };
    assert_eq!(receipt.cae(), "01234567891234");
    assert_eq!(receipt.expires_on(), "20240310");
    assert_eq!(receipt.notices.events[0].code, 39);
    assert_eq!(
        receipt.notices.observations[0].message.as_deref(),
        Some("private & sensitive")
    );
}

#[test]
fn rejects_at_either_level_retain_diagnostics() {
    let invoice = invoice();
    let body = approved()
        .replace(">A<", ">R<")
        .replace(CAE, "<CAE/><CAEFchVto/>");
    let Authorization::Rejected(notes) = invoice.authorization(submit_reply(&body)).unwrap() else {
        panic!("expected rejection")
    };
    assert_eq!(notes.observations[0].code, 123);
    let body = format!("{HEADER}{ERRORS}").replace(">A<", ">R<");
    let Authorization::Rejected(notes) = invoice.authorization(submit_reply(&body)).unwrap() else {
        panic!("expected header rejection")
    };
    assert_eq!(notes.errors[0].code, 10005);
}

#[test]
fn incomplete_contradictory_or_wrong_invoice_responses_are_uncertain() {
    let invoice = invoice();
    let ok = approved();
    for bad in [
        String::new(),
        HEADER.into(),
        HEADER.replace(">A<", ">R<"),
        ok.replace(ISSUER, "0"),
        ok.replace(">7<", ">8<"),
        ok.replace("<CantReg>1", "<CantReg>2"),
        ok.replace("12345678</DocNro>", "12345679</DocNro>"),
        ok.replace("<CbteHasta>42", "<CbteHasta>43"),
        ok.replace("20240229", "20240228"),
        ok.replace(">A<", ">P<"),
        ok.replacen(">A<", ">R<", 1),
        ok.replace(">A<", ">R<"),
        ok.replace(CAE, ""),
        ok.replace("01234567891234", "0123456789123x"),
        ok.replace("01234567891234", "00000000000000"),
        ok.replace("20240310", "20240230"),
        ok.replace("20240310", "20240131"),
        ok.replace("121314", "246000"),
        format!("{ok}{ERRORS}"),
        format!(
            "{HEADER}<FeDetResp><FECAEDetResponse xmlns:xsi='http://www.w3.org/2001/XMLSchema-instance' xsi:nil='true'/></FeDetResp>"
        ),
    ] {
        assert!(matches!(
            invoice.authorization(submit_reply(&bad)),
            Err(Error::Uncertain {
                operation: "FECAESolicitar",
                ..
            })
        ));
    }
}

#[test]
fn reconciliation_checks_amount_identity_and_issuance_method() {
    let invoice = invoice();
    let ok = format!("<ResultGet>{DETAILS}{TOTALS}{LOOKUP}</ResultGet>{EVENTS}");
    let Reconciliation::Confirmed(receipt) = invoice.reconciliation(lookup_reply(&ok)).unwrap()
    else {
        panic!("expected lookup confirmation")
    };
    assert_eq!(receipt.cae(), "01234567891234");
    assert_eq!(receipt.notices.events[0].code, 39);
    for (old, new) in [
        ("1.2305E2", "123.051"),
        ("123.0500", "123.06"),
        ("PES", "DOL"),
        ("CAE", "CAEA"),
        ("<FchServDesde/>", "<FchServDesde>20240228</FchServDesde>"),
        (
            "<MonCotiz>1</MonCotiz>",
            "<MonCotiz>1</MonCotiz><CanMisMonExt>S</CanMisMonExt>",
        ),
        ("<MonCotiz>1", "<MonCotiz>100"),
        ("20240229", "20240228"),
        ("12345678", "12345679"),
        ("<PtoVta>7", "<PtoVta>8"),
        ("<CbteDesde>42", "<CbteDesde>41"),
        ("<CbteTipo>11", "<CbteTipo>12"),
        ("<ImpIVA>0", "<ImpIVA>0.01"),
        ("<CondicionIVAReceptorId>5", "<CondicionIVAReceptorId>6"),
    ] {
        let bad = ok.replace(old, new);
        assert!(
            matches!(
                invoice.reconciliation(lookup_reply(&bad)),
                Ok(Reconciliation::Conflict(_))
            ),
            "{old}"
        );
    }
    for unresolved in [
        ERRORS.to_owned(),
        ok.replace(EVENTS, ERRORS),
        ok.replace(">A<", ">R<"),
    ] {
        assert!(matches!(
            invoice.reconciliation(lookup_reply(&unresolved)),
            Ok(Reconciliation::Unresolved(_))
        ));
    }
    assert!(matches!(
        invoice.reconciliation(lookup_reply(&ok.replace("20240310", "20240230"))),
        Err(Error::Malformed(_))
    ));
}

proptest! {
    #[test]
    fn exact_centavo_comparisons_are_independent_of_decimal_scale(n in 1_u64..=999_999_999_999_999) {
        for s in [format!("{n}e-2"),format!("{}.{:02}0",n/100,n%100),format!("{n}0e-3"),format!("{n}0000000000000000000000000e-27")] {
            prop_assert_eq!(centavos(&s.parse().unwrap()),Some(n));
        }
        prop_assert_eq!(centavos(&format!("{n}1e-3").parse().unwrap()),None);
    }
}

#[test]
fn extreme_exponents_or_overflows_cannot_match_normal_totals() {
    for literal in [
        "1e2147483647",
        "1e-2147483648",
        "18446744073709551616",
        "-42",
        ".009",
    ] {
        assert_eq!(centavos(&literal.parse().unwrap()), None);
    }
}

#[cfg(feature = "documents")]
#[test]
fn approval_and_recovery_bind_the_same_document() {
    let invoice = invoice();
    let Authorization::Approved(receipt) =
        invoice.authorization(submit_reply(&approved())).unwrap()
    else {
        panic!("expected approval");
    };
    let ok = format!("<ResultGet>{DETAILS}{TOTALS}{LOOKUP}</ResultGet>{EVENTS}");
    let Reconciliation::Confirmed(recovered) = invoice.reconciliation(lookup_reply(&ok)).unwrap()
    else {
        panic!("expected recovery");
    };
    let doc = receipt.document().unwrap();
    assert_eq!(doc, recovered.document().unwrap());
    assert_eq!(
        doc,
        &arca_rs_documents::Document::from_qr_url(&doc.qr_url()).unwrap()
    );
    let data = doc.data();
    assert_eq!(data.issuer_cuit, ISSUER);
    assert_eq!(data.amount, "123.05");
    assert_eq!(data.currency, "PES");
    assert_eq!(data.exchange_rate, "1");
    assert_eq!(data.issue_date, "2024-02-29");
    assert_eq!(
        (data.point_of_sale, data.voucher_type, data.voucher_number),
        (7, 11, 42)
    );
    let buyer = data.recipient.unwrap();
    assert_eq!(
        (buyer.document_type, buyer.document_number),
        (96, 12_345_678)
    );
    assert_eq!(data.authorization.code(), receipt.cae());
    let no_id = invoice_for(&client(), Buyer::unidentified()).unwrap();
    assert_eq!(
        no_id.document(receipt.cae()).unwrap().data().recipient,
        None
    );
}
