//! SOAP document/literal codec. Names are generated constants, never user input.

use std::fmt::Write;

use roxmltree::Node;

use crate::{Decimal, Error, InvalidValue, http};

/// An explicitly nillable XML element. `Option<Nillable<T>>` distinguishes
/// absent, present-but-nil and present-with-value fields. Debug output
/// preserves the distinction without exposing the payload.
#[derive(Clone, PartialEq, Eq)]
pub enum Nillable<T> {
    /// An explicit XML Schema nil value.
    Nil,
    /// A present value, possibly an empty string.
    Value(T),
}

impl<T> std::fmt::Debug for Nillable<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Nil => "Nil",
            Self::Value(_) => "Value([redacted])",
        })
    }
}

impl<T> From<T> for Nillable<T> {
    fn from(value: T) -> Self {
        Self::Value(value)
    }
}

pub(crate) const XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";
const ASCII_FAST_PATH_MIN_BYTES: usize = 64;
const MAX_UNORDERED_FIELDS: usize = 32;

pub(crate) struct Session<'a> {
    pub token: &'a str,
    pub sign: &'a str,
    pub cuit: &'a str,
}

pub(crate) struct Writer<'a> {
    pub xml: zeroize::Zeroizing<String>,
    pub session: Option<Session<'a>>,
}

impl Writer<'_> {
    fn escaped(output: &mut String, text: &str) -> Result<(), Error> {
        // Long base64 tickets dominate small authenticated requests. Copy
        // printable ASCII in one pass when it cannot change XML structure.
        let bytes = text.as_bytes();
        if bytes.len() >= ASCII_FAST_PATH_MIN_BYTES
            && bytes.is_ascii()
            && memchr::memchr3(b'<', b'>', b'&', bytes).is_none()
            && bytes.iter().all(|&b| b >= b' ')
        {
            output.push_str(text);
            return Ok(());
        }
        let mut start = 0;
        for (i, ch) in text.char_indices() {
            let replacement = match ch {
                '<' => "&lt;",
                '>' => "&gt;",
                '&' => "&amp;",
                '\r' => "&#13;",
                '\t' | '\n' => continue,
                '\0'..='\x1f' | '\u{fffe}' | '\u{ffff}' => {
                    return Err(InvalidValue::Field("XML text").into());
                }
                _ => continue,
            };
            output.push_str(&text[start..i]);
            output.push_str(replacement);
            start = i + ch.len_utf8();
        }
        output.push_str(&text[start..]);
        Ok(())
    }

    pub(crate) fn open(&mut self, tag: &str) {
        self.xml.push('<');
        self.xml.push_str(tag);
        self.xml.push('>');
    }

    pub(crate) fn close(&mut self, tag: &str) {
        self.xml.push_str("</");
        self.xml.push_str(tag);
        self.xml.push('>');
    }

    pub(crate) fn inject(&mut self, key: &str, field: &str) -> Result<(), Error> {
        if field == "open" {
            self.open(key);
            return Ok(());
        }
        if field == "close" {
            self.close(key);
            return Ok(());
        }
        self.open(key);
        let s = self
            .session
            .as_ref()
            .ok_or(Error::Configuration("credentials required"))?;
        let text = match field.strip_prefix("nested").unwrap_or(field) {
            "token" => s.token,
            "sign" => s.sign,
            "cuit" => s.cuit,
            _ => "",
        };
        Self::escaped(&mut self.xml, text)?;
        self.close(key);
        Ok(())
    }
}

fn nil(node: Node<'_, '_>) -> Result<bool, Error> {
    match node.attribute((XSI, "nil")) {
        None | Some("false" | "0") => Ok(false),
        Some("true" | "1") if !node.children().any(|n| n.is_element() || n.is_text()) => Ok(true),
        _ => Err(Error::Malformed("xsi:nil")),
    }
}

/// Element order is significant in the WSDL's sequences.
pub(crate) struct Fields<'a> {
    next: Option<Node<'a, 'a>>,
    unordered: Vec<Node<'a, 'a>>,
    ns: &'a str,
}

impl<'a> Fields<'a> {
    pub(crate) fn new(n: Node<'a, 'a>, ns: &'a str, schema_type: &str) -> Result<Self, Error> {
        if nil(n)?
            || n.children()
                .any(|c| c.is_text() && c.text().is_some_and(|s| !s.trim().is_empty()))
        {
            return Err(Error::Malformed("complex content"));
        }
        // Many WSLPG responses use the same oReturn element. Only the
        // cancellation type is xs:all. Preserve order and cardinality for lists.
        // WSCCOMU homologación also reverses appserver and dbserver on Dummy.
        let unordered = matches!(
            (ns, schema_type),
            (
                "http://serviciosjava.afip.gob.ar/wslpg/",
                "CgSolicitarAnulacionReturnType"
            ) | (
                "http://ve.tecno.afip.gov.ar/domain/service/ws",
                "DummyResult"
            )
        );
        if unordered {
            let nodes: Vec<_> = n
                .children()
                .filter(Node::is_element)
                .take(MAX_UNORDERED_FIELDS + 1)
                .collect();
            if nodes.len() > MAX_UNORDERED_FIELDS {
                return Err(Error::Malformed("unordered group"));
            }
            Ok(Self {
                next: None,
                unordered: nodes,
                ns,
            })
        } else {
            Ok(Self {
                next: n.first_element_child(),
                unordered: Vec::new(),
                ns,
            })
        }
    }

    pub(crate) fn take(&mut self, name: &'static str) -> Option<Node<'a, 'a>> {
        let (ns, tag) = match name.split_once(':') {
            Some(("t", tag)) => (
                Some("http://ve.tecno.afip.gov.ar/domain/service/ws/types"),
                tag,
            ),
            Some(("c", tag)) => (Some("http://core.tecno.afip.gov.ar/model/ws/types"), tag),
            Some(("i", tag)) => (Some("iata:datamodel:3"), tag),
            Some(("fm", tag)) => (Some("iata:flightmanifest:1"), tag),
            Some(("hm", tag)) => (Some("iata:housemanifest:1"), tag),
            Some(("wb", tag)) => (Some("iata:waybill:1"), tag),
            Some(("hw", tag)) => (Some("iata:housewaybill:1"), tag),
            Some((_, tag)) => (Some(self.ns), tag),
            None => (None, name),
        };
        if !self.unordered.is_empty() {
            let i = self
                .unordered
                .iter()
                .position(|n| n.tag_name().namespace() == ns && n.tag_name().name() == tag)?;
            return Some(self.unordered.swap_remove(i));
        }
        let node = self.next?;
        if node.tag_name().name() == tag && node.tag_name().namespace() == ns {
            self.next = node.next_sibling_element();
            Some(node)
        } else {
            None
        }
    }

    pub(crate) fn require(&mut self, name: &'static str) -> Result<Node<'a, 'a>, Error> {
        self.take(name).ok_or(Error::Malformed(name))
    }

    pub(crate) fn skip_credential(&mut self, key: &'static str, field: &str) -> Result<(), Error> {
        // Only synthetic inbound requests use this path. Credential values
        // are intentionally absent from the public data model.
        if !field.starts_with("nested") && field != "close" {
            self.require(key)?;
        }
        Ok(())
    }

    pub(crate) fn finish(self) -> Result<(), Error> {
        if self.next.is_some() || !self.unordered.is_empty() {
            return Err(Error::Malformed(
                "unexpected, duplicate or misordered field",
            ));
        }
        Ok(())
    }
}

pub(crate) trait Wire: Sized {
    fn read(n: Node<'_, '_>, ns: &str) -> Result<Self, Error>;
    fn write(&self, w: &mut Writer<'_>) -> Result<(), Error>;

    fn field(f: &mut Fields<'_>, tag: &'static str) -> Result<Self, Error> {
        Self::read(f.require(tag)?, f.ns)
    }
    fn emit(&self, w: &mut Writer<'_>, tag: &'static str) -> Result<(), Error> {
        w.open(tag);
        self.write(w)?;
        w.close(tag);
        Ok(())
    }
}

impl<T: Wire> Wire for Nillable<T> {
    fn read(n: Node<'_, '_>, ns: &str) -> Result<Self, Error> {
        if nil(n)? {
            Ok(Self::Nil)
        } else {
            T::read(n, ns).map(Self::Value)
        }
    }

    fn write(&self, w: &mut Writer<'_>) -> Result<(), Error> {
        match self {
            Self::Value(v) => v.write(w),
            Self::Nil => Err(Error::Malformed("nil root")),
        }
    }

    fn emit(&self, w: &mut Writer<'_>, tag: &'static str) -> Result<(), Error> {
        match self {
            Self::Value(v) => v.emit(w, tag),
            Self::Nil => {
                w.xml.push('<');
                w.xml.push_str(tag);
                w.xml.push_str(" xsi:nil=\"true\"/>");
                Ok(())
            }
        }
    }
}

impl<T: Wire> Wire for Option<T> {
    fn read(n: Node<'_, '_>, ns: &str) -> Result<Self, Error> {
        T::read(n, ns).map(Some)
    }
    fn write(&self, w: &mut Writer<'_>) -> Result<(), Error> {
        if let Some(v) = self {
            v.write(w)?;
        }
        Ok(())
    }
    fn field(f: &mut Fields<'_>, tag: &'static str) -> Result<Self, Error> {
        f.take(tag).map(|n| T::read(n, f.ns)).transpose()
    }
    fn emit(&self, w: &mut Writer<'_>, tag: &'static str) -> Result<(), Error> {
        if let Some(v) = self {
            v.emit(w, tag)?;
        }
        Ok(())
    }
}

impl<T: Wire> Wire for Vec<T> {
    fn read(n: Node<'_, '_>, ns: &str) -> Result<Self, Error> {
        Ok(vec![T::read(n, ns)?])
    }
    fn write(&self, w: &mut Writer<'_>) -> Result<(), Error> {
        for v in self {
            v.write(w)?;
        }
        Ok(())
    }
    fn field(f: &mut Fields<'_>, tag: &'static str) -> Result<Self, Error> {
        let mut values = Vec::new();
        while let Some(n) = f.take(tag) {
            values.push(T::read(n, f.ns)?);
        }
        Ok(values)
    }
    fn emit(&self, w: &mut Writer<'_>, tag: &'static str) -> Result<(), Error> {
        for v in self {
            v.emit(w, tag)?;
        }
        Ok(())
    }
}

fn scalar<'a>(n: Node<'a, '_>) -> Result<&'a str, Error> {
    if nil(n)? || n.first_element_child().is_some() || n.children().count() > 1 {
        return Err(Error::Malformed("scalar"));
    }
    Ok(n.text().unwrap_or(""))
}

impl Wire for String {
    fn read(n: Node<'_, '_>, _: &str) -> Result<Self, Error> {
        Ok(scalar(n)?.to_owned())
    }
    fn write(&self, w: &mut Writer<'_>) -> Result<(), Error> {
        Writer::escaped(&mut w.xml, self)
    }
}

macro_rules! numeric {
    ($($ty:ty),+) => {$(
        impl Wire for $ty {
            fn read(n: Node<'_, '_>, _: &str) -> Result<Self, Error> {
                scalar(n)?.trim().parse().map_err(|_| Error::Malformed("number"))
            }
            fn write(&self, w: &mut Writer<'_>) -> Result<(), Error> {
                write!(w.xml,"{self}").map_err(|_| Error::Malformed("number"))
            }
        }
    )+};
}
numeric!(i16, i32, i64, u8, u32, Decimal);

impl Wire for bool {
    fn read(n: Node<'_, '_>, _: &str) -> Result<Self, Error> {
        match scalar(n)?.trim() {
            "1" | "true" => Ok(true),
            "0" | "false" => Ok(false),
            _ => Err(Error::Malformed("boolean")),
        }
    }
    fn write(&self, w: &mut Writer<'_>) -> Result<(), Error> {
        w.xml.push_str(if *self { "true" } else { "false" });
        Ok(())
    }
}

pub(crate) fn decode<T: Wire>(text: &str, namespace: &str, name: &'static str) -> Result<T, Error> {
    let doc = http::document(text)?;
    let root = http::payload(&doc)?;
    if !root.has_tag_name((namespace, name)) {
        return Err(Error::Malformed(name));
    }
    T::read(root, namespace)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::wsfev1::{FeCaeSolicitarResponse, FeDummyResponse};
    use proptest::prelude::*;

    const NS: &str = "http://ar.gov.afip.dif.FEV1/";
    fn wrap(root: &str) -> String {
        format!(
            "<s:Envelope xmlns:s='{}'><s:Body>{root}</s:Body></s:Envelope>",
            http::SOAP
        )
    }

    #[test]
    fn transport_success_cannot_mask_wrong_namespace_duplicate_or_nil_data() {
        for inner in [
            "<AppServer>OK</AppServer><AppServer>OK</AppServer>",
            "<AppServer xmlns='urn:unrelated'>OK</AppServer>",
            "<DbServer>A</DbServer><AppServer>B</AppServer>",
            "<DbServer><DbServer>OK</DbServer></DbServer>",
            "<DbServer xmlns:xsi='http://www.w3.org/2001/XMLSchema-instance' xsi:nil='true'/>",
        ] {
            let body = wrap(&format!(
                "<FEDummyResponse xmlns='{NS}'><FEDummyResult>{inner}</FEDummyResult></FEDummyResponse>"
            ));
            assert!(decode::<FeDummyResponse>(&body, NS, "FEDummyResponse").is_err());
        }
        assert!(
            decode::<FeDummyResponse>(
                &wrap("<FEDummyResponse xmlns='urn:other'/>"),
                NS,
                "FEDummyResponse"
            )
            .is_err()
        );
    }

    #[test]
    fn explicit_nil_empty_and_absent_values_remain_distinct() {
        let doc=http::document("<root xmlns:xsi='http://www.w3.org/2001/XMLSchema-instance'><x xsi:nil='1'/><x/></root>").unwrap();
        let mut fields = Fields::new(doc.root_element(), NS, "root").unwrap();
        type Values = Option<Nillable<String>>;
        assert_eq!(
            Values::field(&mut fields, "x").unwrap(),
            Some(Nillable::Nil)
        );
        assert_eq!(
            Values::field(&mut fields, "x").unwrap(),
            Some(Nillable::Value(String::new()))
        );
        assert_eq!(Values::field(&mut fields, "x").unwrap(), None);
    }

    #[test]
    fn long_ticket_text_cannot_bypass_xml_escaping_or_character_checks() {
        let ticket = "a".repeat(4096);
        for suffix in ["", "<&>", "\r", "ñ"] {
            let input = format!("{ticket}{suffix}");
            let mut output = String::from("<token>");
            Writer::escaped(&mut output, &input).unwrap();
            output.push_str("</token>");
            let doc = http::document(&output).unwrap();
            assert_eq!(doc.root_element().text(), Some(input.as_str()));
        }
        let invalid = format!("{ticket}\x01");
        assert!(Writer::escaped(&mut String::new(), &invalid).is_err());
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(1024))]
        #[test]
        fn xml_injection_cannot_create_sibling_fields(
            value in "[^\\x00-\\x08\\x0B\\x0C\\x0E-\\x1F\\u{fffe}\\u{ffff}]{0,128}"
        ){
            let input=format!("</tag><Token>other</Token>&\r{value}");
            let mut w=Writer{xml:String::new().into(),session:None};
            input.emit(&mut w,"tag").unwrap();
            let doc=http::document(&w.xml).unwrap();
            let output=String::read(doc.root_element(),NS).unwrap();
            prop_assert_eq!(input,output);
        }

        #[test]
        fn mutate_invoice_response(offset in any::<usize>(),count in 0..48usize,garbage in prop::collection::vec(any::<u8>(),0..48)){
            let row=include_str!("../tests/fixtures/wsfev1.tsv").lines().find(|s|s.starts_with("<FECAESolicitar ")).unwrap();
            let mut body=wrap(row.split_once('\t').unwrap().1).into_bytes();
            let pos=offset%body.len();
            body.splice(pos..body.len().min(pos+count),garbage);
            let input=String::from_utf8_lossy(&body);
            match decode::<FeCaeSolicitarResponse>(&input,NS,"FECAESolicitarResponse"){
                Ok(value)=>prop_assert!(!format!("{value:?}").contains("<"), "unexpected payload disclosure"),
                Err(e)=>prop_assert!(!format!("{e}").contains("<"), "unexpected payload disclosure"),
            }
        }
    }
}

#[cfg(all(test, feature = "agriculture"))]
mod wslpg_tests;
