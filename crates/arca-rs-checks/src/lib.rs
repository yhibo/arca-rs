//! Prepare and reconcile WSCDC voucher checks without issuing a voucher.
//!
//! [`Check::from_document`] handles CAE and CAEA. Use [`Check::cai`] for
//! manually entered CAI data. Both validate locally before any network call.
//! Only [`Check::execute`] sends a request. Treat all fields as sensitive.
//!
//! ```
//! use arca_rs_checks::{Check, Voucher};
//!
//! # fn main() -> Result<(), arca_rs_checks::Error> {
//! let query = Check::cai(Voucher {
//!     issuer_cuit: "30000000007", issue_date: "20250115",
//!     point_of_sale: 1, voucher_type: 11, voucher_number: 42,
//!     currency: "PES", amount: "125.60", authorization_code: "00000000000001",
//!     recipient: None,
//! })?;
//! assert!(query.request().cmp_req.is_some());
//! # Ok(())
//! # }
//! ```

mod amount;
mod request;
mod response;

pub use request::{Check, Voucher};
pub use response::{Issue, Outcome, Report};

/// WSCDC check failures. Business decisions and server diagnostics remain
/// available in a [`Report`] whenever the reply contains a result.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// A local field did not meet this helper's input requirements.
    #[error("invalid WSCDC input field {0}")]
    Invalid(&'static str),
    /// A WSCDC result container was absent.
    #[error("missing WSCDC result")]
    MissingResult,
    /// The SDK could not complete the read or decode the reply.
    #[error(transparent)]
    Service(#[from] arca_rs::Error),
}
