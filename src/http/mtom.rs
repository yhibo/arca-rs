//! Decode the binary multipart/related profile returned by CXF services.
//! Reject external URIs and repeated references. Never fetch attachments.

use std::collections::BTreeMap;

use base64::{Engine, engine::general_purpose::STANDARD};
use memchr::memmem;
use zeroize::Zeroizing;

use crate::Error;

const BAD: Error = Error::Malformed("MTOM");
const XOP: &str = "http://www.w3.org/2004/08/xop/include";
const MAX_BOUNDARY_BYTES: usize = 70; // MIME boundary length, RFC 2046 §5.1.1.
const MAX_PARTS: usize = 128;
const MAX_PART_HEADER_BYTES: usize = 8 * 1024;

fn parameter<'a>(header: &'a str, key: &str) -> Option<&'a str> {
    header.split(';').skip(1).find_map(|part| {
        let (name, value) = part.trim().split_once('=')?;
        name.eq_ignore_ascii_case(key)
            .then(|| value.trim().trim_matches('"'))
    })
}

fn split<'a>(bytes: &'a [u8], marker: &[u8]) -> Result<(&'a [u8], &'a [u8]), Error> {
    let pos = memmem::find(bytes, marker).ok_or(BAD)?;
    Ok((&bytes[..pos], &bytes[pos + marker.len()..]))
}

pub(super) fn decode(header: &str, bytes: &[u8], limit: usize) -> Result<Zeroizing<String>, Error> {
    let boundary = parameter(header, "boundary").ok_or(BAD)?;
    if boundary.is_empty()
        || boundary.len() > MAX_BOUNDARY_BYTES
        || !boundary.bytes().all(|c| c.is_ascii_graphic())
    {
        return Err(BAD);
    }
    let marker = format!("\r\n--{boundary}");
    let mut rest = bytes
        .strip_prefix(b"\r\n")
        .unwrap_or(bytes)
        .strip_prefix(b"--")
        .and_then(|v| v.strip_prefix(boundary.as_bytes()))
        .ok_or(BAD)?;
    let mut parts = BTreeMap::new();
    let mut root_id = parameter(header, "start");
    while !rest.starts_with(b"--") {
        if parts.len() >= MAX_PARTS {
            return Err(Error::ResponseLimit);
        }
        let (headers, data) = split(rest.strip_prefix(b"\r\n").ok_or(BAD)?, b"\r\n\r\n")?;
        if headers.len() > MAX_PART_HEADER_BYTES {
            return Err(Error::ResponseLimit);
        }
        let mut cid = None;
        for line in std::str::from_utf8(headers).map_err(|_| BAD)?.lines() {
            let (k, v) = line.split_once(':').ok_or(BAD)?;
            if k.eq_ignore_ascii_case("Content-ID") && cid.replace(v.trim()).is_some() {
                return Err(BAD);
            }
            if k.eq_ignore_ascii_case("Content-Transfer-Encoding")
                && !["binary", "8bit", "7bit"]
                    .iter()
                    .any(|e| v.trim().eq_ignore_ascii_case(e))
            {
                return Err(BAD);
            }
        }
        let id = cid.ok_or(BAD)?;
        root_id.get_or_insert(id);
        let (body, following) = split(data, marker.as_bytes())?;
        if parts.insert(id, body).is_some() {
            return Err(BAD);
        }
        rest = following;
    }
    if !rest
        .strip_prefix(b"--")
        .ok_or(BAD)?
        .iter()
        .all(u8::is_ascii_whitespace)
    {
        return Err(BAD);
    }
    let xml =
        std::str::from_utf8(parts.remove(root_id.ok_or(BAD)?).ok_or(BAD)?).map_err(|_| BAD)?;
    if parts.is_empty() && !xml.contains(XOP) {
        return Ok(Zeroizing::new(xml.to_owned()));
    }
    let doc = super::document(xml)?;
    let mut output = Zeroizing::new(String::with_capacity(xml.len()));
    let mut start = 0;
    for include in doc
        .descendants()
        .filter(|n| n.has_tag_name((XOP, "Include")))
    {
        let uri = include
            .attribute("href")
            .and_then(|v| v.strip_prefix("cid:"))
            .ok_or(BAD)?;
        if include.has_children()
            || include
                .parent_element()
                .is_none_or(|p| p.children().count() != 1)
        {
            return Err(BAD);
        }
        let bytes = parts.remove(format!("<{uri}>").as_str()).ok_or(BAD)?;
        output.push_str(&xml[start..include.range().start]);
        start = include.range().end;
        let n = base64::encoded_len(bytes.len(), true).ok_or(Error::ResponseLimit)?;
        if n > limit.saturating_sub(output.len() + xml.len() - start) {
            return Err(Error::ResponseLimit);
        }
        STANDARD.encode_string(bytes, &mut output);
    }
    if !parts.is_empty() {
        return Err(BAD);
    }
    output.push_str(&xml[start..]);
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    const TYPE: &str = r#"multipart/related; boundary="uuid:abc"; start="<xml>""#;
    #[test]
    fn binary_attachment_is_resolved_locally_inside_its_parent() {
        let mut data = b"\r\n--uuid:abc\r\nContent-ID: <binary>\r\n\r\n\xff\x00\x01\r\n".to_vec();
        data.extend(format!("--uuid:abc\r\nContent-ID: <xml>\r\nContent-Transfer-Encoding: binary\r\n\r\n<file><x:Include xmlns:x='{XOP}' href='cid:binary'/></file>\r\n--uuid:abc--\r\n").as_bytes());
        assert_eq!(
            decode(TYPE, &data, 1024).unwrap().as_str(),
            "<file>/wAB</file>"
        );
        assert!(decode(TYPE, &data, 12).is_err());
        assert!(decode(TYPE, &data[..data.len() - 3], 1024).is_err());
    }

    #[test]
    fn rejects_external_references_duplicate_ids_and_invalid_boundaries() {
        let part = format!(
            "--uuid:abc\r\nContent-ID: <xml>\r\n\r\n<x:Include xmlns:x='{XOP}' href='https://example.invalid'/>\r\n"
        );
        for value in [
            format!("{part}--uuid:abc--"),
            format!("{part}{part}--uuid:abc--"),
        ] {
            assert!(decode(TYPE, value.as_bytes(), 2048).is_err());
        }
        assert!(decode("boundary=", b"", 1).is_err());
    }
}

#[test]
#[cfg(feature = "tax")]
fn ve_status_with_observed_order_and_multipart_wrapper() {
    use crate::services::wsccomu::DummyResponse;
    let ns = "http://ve.tecno.afip.gov.ar/domain/service/ws";
    let part = format!(
        "\r\n--abc\r\nContent-Type: application/xop+xml\r\nContent-ID: <root>\r\n\r\n<s:Envelope xmlns:s='{}' xmlns:m='{ns}'><s:Body><m:dummyResponse><m:DummyResult><appserver>OK</appserver><dbserver>ERROR</dbserver><authserver>OK</authserver></m:DummyResult></m:dummyResponse></s:Body></s:Envelope>\r\n--abc--\r\n",
        super::SOAP12
    );
    let xml = decode("multipart/related; boundary=abc", part.as_bytes(), 2048).unwrap();
    let parsed: DummyResponse = crate::wire::decode(&xml, ns, "dummyResponse").unwrap();
    let status = parsed.dummy_result.unwrap();
    assert_eq!(status.appserver, "OK");
    assert_eq!(status.dbserver, "ERROR");
    let dup = xml.replace("</appserver>", "</appserver><appserver>OK</appserver>");
    assert!(crate::wire::decode::<DummyResponse>(&dup, ns, "dummyResponse").is_err());
}
