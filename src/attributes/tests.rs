use super::*;

fn emit<T: Wire>(v: &T) -> Result<String, Error> {
    let mut writer = Writer {
        xml: String::new().into(),
        session: None,
    };
    v.emit(&mut writer, "Value")?;
    Ok(std::mem::take(&mut *writer.xml))
}

#[test]
fn iata_codes_and_scale_are_preserved() {
    let doc = roxmltree::Document::parse(r#"<Charge currencyID="ARS">-12.3000</Charge>"#).unwrap();
    let amount = Amount::read(doc.root_element(), "").unwrap();
    assert_eq!(amount.currency_id.as_deref(), Some("ARS"));
    assert_eq!(amount.value.as_str(), "-12.3000");
    assert_eq!(
        emit(&amount).unwrap(),
        r#"<Value currencyID="ARS">-12.3000</Value>"#
    );
    let mut weight = Measure::from("0.00001".parse::<FixedDecimal>().unwrap());
    weight.unit_code = Some("KGM".into());
    assert_eq!(
        emit(&weight).unwrap(),
        r#"<Value unitCode="KGM">0.00001</Value>"#
    );
}

#[test]
fn injection_and_whitespace_cannot_change_attribute_boundaries() {
    let mut id = Identifier::from("AB<C".to_owned());
    id.scheme_name = Some("\" extra=\"spoofed\n\r\t& <".to_owned());
    let encoded = emit(&id).unwrap();
    let doc = roxmltree::Document::parse(&encoded).unwrap();
    let element = doc.root_element();
    assert_eq!(element.attributes().len(), 1);
    assert_eq!(element.attribute("schemeName"), id.scheme_name.as_deref());
    assert_eq!(element.text(), Some("AB<C"));
    assert!(!format!("{id:?}").contains("spoofed"));
    id.scheme_name = Some("invalid\u{1}".to_owned());
    assert!(matches!(emit(&id), Err(Error::Invalid(_))));
}

#[test]
fn reject_unknown_codes_qualified_impostors_and_exponents() {
    for xml in [
        "<Amount currencyID='xyz'>1</Amount>",
        "<Amount unitCode='KGM'>1</Amount>",
        "<Amount xmlns:x='urn:foreign' x:currencyID='ARS'>1</Amount>",
        "<Amount>1e3</Amount>",
    ] {
        let doc = roxmltree::Document::parse(xml).unwrap();
        assert!(matches!(
            Amount::read(doc.root_element(), ""),
            Err(Error::Malformed(_))
        ));
    }
    let mut text = Text::from("prueba".to_owned());
    text.language_id = Some("es-AR".to_owned());
    assert!(emit(&text).is_ok());
    text.language_id = Some("es/AR".to_owned());
    assert!(matches!(emit(&text), Err(Error::Invalid(_))));
    let mut qty = Quantity::from("3.00".parse::<FixedDecimal>().unwrap());
    qty.unit_code = Some("kilogram".to_owned());
    assert!(matches!(emit(&qty), Err(Error::Invalid(_))));
}
