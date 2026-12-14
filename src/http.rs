#[cfg(test)]
mod local_tls;
mod mtom;

use std::time::Duration;

use crate::{Error, Fault};
use roxmltree::{Document, Node, ParsingOptions};
use zeroize::{Zeroize, Zeroizing};

pub(crate) const SOAP12: &str = "http://www.w3.org/2003/05/soap-envelope";
pub(crate) const SOAP: &str = "http://schemas.xmlsoap.org/soap/envelope/";
pub(crate) const DEFAULT_CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
pub(crate) const DEFAULT_EXCHANGE_TIMEOUT: Duration = Duration::from_secs(30);
pub(crate) const DEFAULT_RESPONSE_LIMIT_BYTES: usize = 8 * 1024 * 1024;
const MAX_SOAP_NODES: u32 = 200_000;
const MAX_FAULT_CODE_BYTES: usize = 96;

// Reuse the original allocation on success. Invalid UTF-8 still owns the
// response bytes and must be cleared before returning a payload-free error.
pub(crate) fn response_text(mut body: Zeroizing<Vec<u8>>) -> Result<Zeroizing<String>, ()> {
    String::from_utf8(std::mem::take(&mut *body))
        .map(Zeroizing::new)
        .map_err(|err| err.into_bytes().zeroize())
}

#[derive(Clone)]
pub(crate) struct Http {
    client: reqwest::Client,
    limit: usize,
    #[cfg(test)]
    pub(crate) fixture: Option<String>,
}

fn transport(error: reqwest::Error) -> Error {
    if error.is_timeout() {
        Error::Timeout
    } else if error.is_connect() {
        Error::Connect
    } else {
        Error::Transport
    }
}

// Cargo can unify reqwest features with those of the consuming application.
// Select the transport explicitly and keep wire-size accounting predictable.
pub(crate) fn transport_builder() -> Result<reqwest::ClientBuilder, Error> {
    transport_with_roots(rustls::RootCertStore::from_iter(
        webpki_roots::TLS_SERVER_ROOTS.iter().cloned(),
    ))
}

// Kept private so only the loopback fixture can substitute a synthetic trust anchor.
fn transport_with_roots(roots: rustls::RootCertStore) -> Result<reqwest::ClientBuilder, Error> {
    let builder = reqwest::Client::builder();
    let builder = {
        // Specify both trust roots and algorithms per client. No process-wide
        // provider, environment switches or application TLS choices are changed.
        #[cfg(feature = "openssl")]
        let provider = rustls_openssl::default_provider();
        #[cfg(all(not(feature = "openssl"), feature = "aws-lc-rs"))]
        let provider = rustls::crypto::aws_lc_rs::default_provider();
        #[cfg(not(any(feature = "openssl", feature = "aws-lc-rs")))]
        let provider = rustls_pq_rustcrypto::provider_with(rustls_pq_rustcrypto::Standby::OFF);
        let config = rustls::ClientConfig::builder_with_provider(provider.into())
            .with_safe_default_protocol_versions()
            .map_err(|_| Error::Configuration("TLS protocol configuration failed"))?
            .with_root_certificates(roots)
            .with_no_client_auth();
        builder.tls_backend_preconfigured(config)
    };
    Ok(builder
        .http1_only()
        .no_gzip()
        .no_brotli()
        .no_deflate()
        .no_zstd()
        .https_only(!cfg!(test))
        .redirect(reqwest::redirect::Policy::none())
        .retry(reqwest::retry::never())
        .no_proxy())
}

impl Http {
    pub(crate) fn new(connect: Duration, timeout: Duration, limit: usize) -> Result<Self, Error> {
        let client = transport_builder()?
            .connect_timeout(connect)
            .timeout(timeout)
            .build()
            .map_err(|_| Error::Configuration("TLS initialization failed"))?;
        Ok(Self {
            client,
            limit,
            #[cfg(test)]
            fixture: None,
        })
    }

    pub(crate) async fn post(
        &self,
        endpoint: &str,
        action: &str,
        envelope: Zeroizing<String>,
    ) -> Result<Zeroizing<String>, Error> {
        self.exchange(endpoint, Some(action), envelope).await
    }

    pub(crate) async fn exchange(
        &self,
        endpoint: &str,
        action: Option<&str>,
        envelope: Zeroizing<String>,
    ) -> Result<Zeroizing<String>, Error> {
        #[cfg(test)]
        let endpoint = self.fixture.as_deref().unwrap_or(endpoint);
        let request = self.client.post(endpoint);
        let mut response = match action {
            Some(action) => request
                .header("Content-Type", "text/xml; charset=utf-8")
                .header("SOAPAction", format!("\"{action}\"")),
            None => request.header("Content-Type", "application/soap+xml; charset=utf-8"),
        }
        .body(bytes::Bytes::from_owner(envelope))
        .send()
        .await
        .map_err(transport)?;
        let status = response.status();
        if response
            .content_length()
            .is_some_and(|n| n > self.limit as u64)
        {
            return Err(Error::ResponseLimit);
        }
        let mut bytes = Zeroizing::new(Vec::new());
        // Once an error status has arrived, a truncated body must not turn a
        // throttle or denial into a retryable transfer error. Complete fault
        // bodies are still decoded below.
        while let Some(chunk) = response.chunk().await.map_err(|error| {
            if status.is_success() {
                transport(error)
            } else {
                Error::Http(status.as_u16())
            }
        })? {
            if chunk.len() > self.limit - bytes.len() {
                return Err(Error::ResponseLimit);
            }
            bytes.extend_from_slice(&chunk);
        }
        let content_type = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|h| h.to_str().ok())
            .unwrap_or("");
        let text = if content_type
            .split(';')
            .next()
            .is_some_and(|kind| kind.trim().eq_ignore_ascii_case("multipart/related"))
        {
            mtom::decode(content_type, &bytes, self.limit)?
        } else {
            response_text(bytes).map_err(|()| Error::Malformed("encoding"))?
        };
        // Preserve SOAP faults sent with HTTP 500, without retaining HTML error pages.
        if !status.is_success() {
            if let Ok(doc) = document(&text)
                && let Err(fault @ Error::SoapFault(_)) = payload(&doc)
            {
                return Err(fault);
            }
            return Err(Error::Http(status.as_u16()));
        }
        // WSAA parses a nested escaped XML document. Surface 200 faults here too.
        if text.contains("Fault") {
            payload(&document(&text)?)?;
        }
        Ok(text)
    }
}

pub(crate) fn document(input: &str) -> Result<Document<'_>, Error> {
    let options = ParsingOptions {
        nodes_limit: MAX_SOAP_NODES,
        allow_dtd: false,
        ..Default::default()
    };
    Document::parse_with_options(input, options).map_err(|_| Error::Malformed("XML"))
}

pub(crate) fn payload<'a>(doc: &'a Document<'_>) -> Result<Node<'a, 'a>, Error> {
    let root = doc.root_element();
    let soap = if root.has_tag_name((SOAP12, "Envelope")) {
        SOAP12
    } else {
        SOAP
    };
    if !root.has_tag_name((soap, "Envelope")) {
        return Err(Error::Malformed("Envelope"));
    }
    let mut bodies = root.children().filter(|n| n.has_tag_name((soap, "Body")));
    let body = bodies.next().ok_or(Error::Malformed("Body"))?;
    let mut items = body.children().filter(Node::is_element);
    let item = items.next().ok_or(Error::Malformed("Body"))?;
    if bodies.next().is_some() || items.next().is_some() {
        return Err(Error::Malformed("ambiguous Body"));
    }
    if item.has_tag_name((soap, "Fault")) {
        let code = item
            .children()
            .find(|n| n.has_tag_name("faultcode"))
            .or_else(|| {
                item.descendants()
                    .find(|n| n.has_tag_name((SOAP12, "Value")))
            })
            .and_then(|n| n.text())
            .and_then(|s| s.trim().rsplit(':').next())
            .filter(|s| {
                !s.is_empty()
                    && s.len() <= MAX_FAULT_CODE_BYTES
                    && s.bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
            })
            .unwrap_or("unknown");
        return Err(Error::SoapFault(Fault(code.to_owned())));
    }
    Ok(item)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrapping_ambiguity_and_entities_are_rejected() {
        for inner in [
            "<s:Body/>",
            "<s:Body><a/><b/></s:Body>",
            "<Body><a/></Body>",
            "<s:Body><a/></s:Body><s:Body><b/></s:Body>",
        ] {
            let xml = format!("<s:Envelope xmlns:s='{SOAP}'>{inner}</s:Envelope>");
            assert!(payload(&document(&xml).unwrap()).is_err());
        }
        assert!(
            document("<!DOCTYPE payload [<!ENTITY x 'unsafe'>]><payload>&x;</payload>").is_err()
        );
    }

    #[test]
    fn soap12_fault_keeps_only_the_primary_machine_code() {
        let xml = format!(
            "<s:Envelope xmlns:s='{SOAP12}'><s:Body><s:Fault>
             <s:Code><s:Value>s:Sender</s:Value><s:Subcode><s:Value>s:Invalid</s:Value></s:Subcode></s:Code>
             <s:Reason><s:Text xml:lang='es'>private</s:Text></s:Reason>
             </s:Fault></s:Body></s:Envelope>"
        );
        let err = payload(&document(&xml).unwrap()).unwrap_err();
        assert!(!format!("{err:?}/{err}").contains("private"));
        assert!(matches!(err, Error::SoapFault(f) if f.code() == "Sender"));
        for size in [MAX_FAULT_CODE_BYTES, MAX_FAULT_CODE_BYTES + 1] {
            let code = "x".repeat(size);
            let reply = xml.replace("s:Sender", &code);
            let fault = payload(&document(&reply).unwrap()).unwrap_err();
            let expected = if size == MAX_FAULT_CODE_BYTES {
                code.as_str()
            } else {
                "unknown"
            };
            assert!(!format!("{fault:?} {fault}").contains(&code));
            assert!(matches!(fault, Error::SoapFault(f) if f.code() == expected));
        }
    }

    #[test]
    fn faults_retain_codes_without_leaking_remote_text() {
        let xml = format!(
            "<s:Envelope xmlns:s='{SOAP}'><s:Body><s:Fault><faultcode>ns:coe.alreadyAuthenticated</faultcode><faultstring>private</faultstring></s:Fault></s:Body></s:Envelope>"
        );
        let err = payload(&document(&xml).unwrap()).unwrap_err();
        assert!(!format!("{err:?}/{err}").contains("private"));
        assert!(matches!(err,Error::SoapFault(f) if f.code() == "coe.alreadyAuthenticated"));
    }
}
