use crate::{
    Error, InvalidValue,
    wire::{Wire, Writer},
};

fn encode(value: &impl Wire) -> Result<String, Error> {
    let mut writer = Writer {
        xml: String::new().into(),
        session: None,
    };
    value.write(&mut writer)?;
    Ok(std::mem::take(&mut *writer.xml))
}

fn decode<T: Wire>(children: &str) -> Result<T, Error> {
    let text = format!("<record>{children}</record>");
    T::read(crate::http::document(&text)?.root_element(), "")
}

#[cfg(feature = "invoicing")]
#[test]
fn account_reference_requires_exactly_one_identifier() {
    use crate::services::wsfecred::{IdComprobanteType, IdCtaCteType};

    let mut reference = IdCtaCteType {
        cod_cta_cte: None,
        id_factura: None,
    };
    assert!(matches!(
        encode(&reference),
        Err(Error::Invalid(InvalidValue::Field(_)))
    ));
    assert!(matches!(
        decode::<IdCtaCteType>(""),
        Err(Error::Malformed(_))
    ));

    reference.cod_cta_cte = Some(123);
    let code = encode(&reference).unwrap();
    assert_eq!(code, "<codCtaCte>123</codCtaCte>");
    assert_eq!(decode::<IdCtaCteType>(&code).unwrap(), reference);
    reference.cod_cta_cte = None;
    reference.id_factura = Some(IdComprobanteType {
        cuit_emisor: 20_123_456_786,
        cod_tipo_cmp: 201,
        pto_vta: 1,
        nro_cmp: 2,
    });
    let invoice = encode(&reference).unwrap();
    assert_eq!(decode::<IdCtaCteType>(&invoice).unwrap(), reference);

    reference.cod_cta_cte = Some(123);
    assert!(matches!(
        encode(&reference),
        Err(Error::Invalid(InvalidValue::Field(_)))
    ));
    assert!(matches!(
        decode::<IdCtaCteType>(&format!("{code}{invoice}")),
        Err(Error::Malformed(_))
    ));
}

#[cfg(feature = "invoicing")]
#[test]
fn required_unbounded_sequence_rejects_empty_input() {
    use crate::services::wsfecred::ArrayTexto250SimpleType;

    let mut texts = ArrayTexto250SimpleType { texto: Vec::new() };
    assert!(matches!(
        encode(&texts),
        Err(Error::Invalid(InvalidValue::Field(_)))
    ));
    assert!(matches!(
        decode::<ArrayTexto250SimpleType>(""),
        Err(Error::Malformed(_))
    ));
    texts.texto = vec!["sample".to_owned(); 101];
    assert_eq!(
        decode::<ArrayTexto250SimpleType>(&encode(&texts).unwrap()).unwrap(),
        texts
    );
}

#[cfg(feature = "tax")]
#[test]
fn iva_batches_enforce_both_inclusive_limits() {
    use crate::services::wsrgiva::{DatosTransaccionArrayType, DatosTransaccionType};

    let sample = DatosTransaccionType {
        cuit_contribuyente: 20_123_456_786,
        tipo_bienes_involucrados: 1,
    };
    let element = format!(
        "<datosTransaccion>{}</datosTransaccion>",
        encode(&sample).unwrap()
    );
    for size in [0, 1, 100, 101] {
        let batch = DatosTransaccionArrayType {
            datos_transaccion: vec![sample.clone(); size],
        };
        let xml = element.repeat(size);
        let decoded = decode::<DatosTransaccionArrayType>(&xml);
        if (1..=100).contains(&size) {
            assert_eq!(encode(&batch).unwrap(), xml);
            assert_eq!(decoded.unwrap(), batch);
        } else {
            assert!(matches!(
                encode(&batch),
                Err(Error::Invalid(InvalidValue::Field(_)))
            ));
            assert!(matches!(decoded, Err(Error::Malformed(_))));
        }
    }
}
