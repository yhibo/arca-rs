//! Simple IATA Cargo XML values carrying optional attributes.
//!
//! These wrappers preserve units, currencies, languages and code lists in
//! air manifest and waybill requests. Use `From` for the value, then fill
//! optional fields as needed. The supplied code lists come from ARCA's
//! embedded IATA schemas and can differ from current ISO or UNECE revisions.
//!
//! ```
//! # fn main() -> Result<(), arca_rs::InvalidValue> {
//! use arca_rs::{FixedDecimal, attributes::Amount};
//! let mut charge = Amount::from("12.30".parse::<FixedDecimal>()?);
//! charge.currency_id = Some("ARS".into());
//! assert_eq!(charge.value.as_str(), "12.30");
//! # Ok(()) }
//! ```

use crate::{
    Error, FixedDecimal, InvalidValue,
    wire::{Wire, Writer, XSI},
};
use roxmltree::Node;
use std::fmt;

mod codes;

const MAX_LANGUAGE_SUBTAG_BYTES: usize = 8;

fn valid(name: &str, value: &str) -> bool {
    match name {
        "currencyID" => codes::CURRENCY.binary_search(&value).is_ok(),
        "unitCode" => codes::UNIT.binary_search(&value).is_ok(),
        "schemeAgencyID" | "listAgencyID" => codes::AGENCY.binary_search(&value).is_ok(),
        "languageID" => value.split('-').enumerate().all(|(index, p)| {
            (1..=MAX_LANGUAGE_SUBTAG_BYTES).contains(&p.len())
                && p.bytes()
                    .all(|b| b.is_ascii_alphabetic() || (index != 0 && b.is_ascii_digit()))
        }),
        _ => true,
    }
}

// Attribute normalization would silently turn literal tabs and newlines into spaces.
fn append_attribute(xml: &mut String, name: &'static str, value: &str) -> Result<(), Error> {
    if !valid(name, value) {
        return Err(InvalidValue::Field(name).into());
    }
    xml.push(' ');
    xml.push_str(name);
    xml.push_str("=\"");
    for ch in value.chars() {
        match ch {
            '&' => xml.push_str("&amp;"),
            '<' => xml.push_str("&lt;"),
            '"' => xml.push_str("&quot;"),
            '\n' => xml.push_str("&#10;"),
            '\t' => xml.push_str("&#9;"),
            '\r' => xml.push_str("&#13;"),
            '\0'..='\x1f' | '\u{fffe}' | '\u{ffff}' => return Err(InvalidValue::Field(name).into()),
            _ => xml.push(ch),
        }
    }
    xml.push('"');
    Ok(())
}

macro_rules! attributed {
    ($ty:ident($value:ty) { $($field:ident => $key:literal),+ $(,)? }) => {
        #[doc=concat!("IATA ",stringify!($ty)," value with optional XML attributes.")]
        #[derive(Clone, PartialEq, Eq)]
        #[non_exhaustive]
        pub struct $ty {
            /// Element text, separate from its attributes.
            pub value:$value,
            $(
                #[doc=concat!("Optional `",$key,"` attribute.")]
                pub $field:Option<String>,
            )+
        }

        impl From<$value> for $ty {
            fn from(value:$value)->Self {
                Self { value,$($field:None,)+ }
            }
        }

        impl fmt::Debug for $ty {
            fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result {
                f.write_str(concat!(stringify!($ty),"([redacted])"))
            }
        }

        impl Wire for $ty {
            fn read(node:Node<'_, '_>,ns:&str)->Result<Self,Error>{
                // A namespaced attribute with the same local name is a different field.
                for attr in node.attributes(){
                    match (attr.namespace(),attr.name()){
                        (None, $($key)|+) if valid(attr.name(),attr.value())=>{},
                        (Some(XSI),"nil"|"type")=>{},
                        _=>return Err(Error::Malformed("IATA attribute")),
                    }
                }
                let value=<$value as Wire>::read(node,ns)?;
                Ok(Self {
                    value,
                    $($field:node.attribute($key).map(str::to_owned),)+
                })
            }

            fn emit(&self,w:&mut Writer<'_>,tag:&'static str)->Result<(),Error>{
                w.xml.push('<');
                w.xml.push_str(tag);
                $(if let Some(value)=&self.$field {
                    append_attribute(&mut w.xml,$key,value)?;
                })+
                w.xml.push('>');
                self.write(w)?;
                w.close(tag);
                Ok(())
            }

            fn write(&self,w:&mut Writer<'_>)->Result<(),Error>{
                self.value.write(w)
            }
        }
    };
}

attributed!(Identifier(String){
    scheme_id=>"schemeID",
    scheme_name=>"schemeName",
    scheme_agency_id=>"schemeAgencyID",
    scheme_agency_name=>"schemeAgencyName",
    scheme_version_id=>"schemeVersionID",
    scheme_data_uri=>"schemeDataURI",
    scheme_uri=>"schemeURI",
});
attributed!(Text(String){language_id=>"languageID"});
attributed!(Code(String){
    list_id=>"listID",
    list_agency_id=>"listAgencyID",
    list_agency_name=>"listAgencyName",
    list_name=>"listName",
    list_version_id=>"listVersionID",
    name=>"name",
    language_id=>"languageID",
    list_uri=>"listURI",
    list_scheme_uri=>"listSchemeURI",
});
attributed!(Measure(FixedDecimal){unit_code=>"unitCode"});
attributed!(Quantity(FixedDecimal){unit_code=>"unitCode"});
attributed!(Amount(FixedDecimal){currency_id=>"currencyID"});
attributed!(DocumentCode(String){
    list_id=>"listID",
    list_agency_id=>"listAgencyID",
    list_version_id=>"listVersionID",
    name=>"name",
    list_uri=>"listURI",
});
attributed!(CountryId(String){
    scheme_id=>"schemeID",
    scheme_agency_id=>"schemeAgencyID",
    scheme_version_id=>"schemeVersionID",
});
attributed!(PartyRoleCode(String){
    list_id=>"listID",
    list_agency_id=>"listAgencyID",
    list_version_id=>"listVersionID",
    name=>"name",
});
attributed!(TransportModeCode(String){
    list_id=>"listID",
    list_agency_id=>"listAgencyID",
    list_version_id=>"listVersionID",
    name=>"name",
});
attributed!(CurrencyCode(String){
    list_id=>"listID",
    list_agency_id=>"listAgencyID",
    list_version_id=>"listVersionID",
    list_uri=>"listURI",
});

#[cfg(test)]
mod tests;
