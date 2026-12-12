use crate::{InvalidValue, auth::AuthError};

/// Failure of one client call. Business outcomes remain in typed service responses.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The local configuration would cross an environment or security boundary.
    #[error("invalid client configuration: {0}")]
    Configuration(&'static str),
    /// The request is invalid. No business request was sent.
    #[error(transparent)]
    Invalid(#[from] InvalidValue),
    /// Local credentials or authentication protocol failed.
    #[error(transparent)]
    Auth(#[from] AuthError),
    /// No connection could be established.
    #[error("could not connect to ARCA")]
    Connect,
    /// A connection or body transfer exceeded its deadline.
    #[error("ARCA request timed out")]
    Timeout,
    /// The connection failed during the exchange.
    #[error("ARCA transfer failed")]
    Transport,
    /// Unexpected HTTP status without a usable SOAP fault.
    #[error("ARCA returned HTTP {0}")]
    Http(u16),
    /// Response exceeded the configured memory limit.
    #[error("response exceeds the configured byte limit")]
    ResponseLimit,
    /// Invalid SOAP, wrong operation, or data outside the response contract.
    #[error("invalid ARCA response at {0}")]
    Malformed(&'static str),
    /// Service-side SOAP fault. Never log fault text.
    #[error("ARCA returned a SOAP fault")]
    SoapFault(Fault),
    /// The server may have applied a write. Reconcile before deciding to resubmit.
    #[error("uncertain outcome for {operation}, reconcile before resubmitting")]
    Uncertain {
        /// Contract operation whose outcome is unknown.
        operation: &'static str,
        /// Failure after the request entered the transport.
        #[source]
        source: Box<Error>,
    },
}

/// SOAP 1.1 failure. Only a bounded machine code is retained.
pub struct Fault(pub(crate) String);

impl Fault {
    /// Local part of the fault code. Untrusted service data, keep out of logs.
    pub fn code(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for Fault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Fault([redacted])")
    }
}
