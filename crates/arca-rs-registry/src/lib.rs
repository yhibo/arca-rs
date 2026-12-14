//! Typed registry queries, offline response matching and conservative VAT evidence.
//!
//! Requests use the caller's ARCA client, with independent permissions per
//! registry. Constructing queries and interpreting typed replies requires no
//! network access. A missing response is never proof that a person is absent.
//!
//! ```
//! use arca_rs::Cuit;
//! use arca_rs_registry::Batch;
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let a: Cuit = "20123456786".parse()?;
//! let batch = Batch::new(&[a.clone(), a])?;
//! assert_eq!(batch.request().id_persona.len(), 1);
//! # Ok(())
//! # }
//! ```

mod batch;
mod lookup;
mod search;
mod vat;

pub use batch::{Batch, BatchResult, MAX_BATCH_SIZE, Outcome, Unmatched};
pub use lookup::{KeyStatus, Lookup, Record, Source};
pub use search::{Candidate, Candidates, Collection, Document};
pub use vat::{Evidence, Inference, Tax, UnknownReason};

/// Failures validating a request, dispatching it or correlating a response.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// Representing a key as a SOAP integer would change its digits.
    #[error("registry identifier cannot be represented without loss")]
    Identifier,
    /// The input must fit a single Constancia v2 batch.
    #[error("expected between 1 and {MAX_BATCH_SIZE} registry identifiers")]
    BatchSize,
    /// A13 requires a document number. The helper accepts ASCII digits.
    #[error("expected a nonempty numeric document")]
    Document,
    /// The requested parameter collection name was empty or malformed.
    #[error("invalid registry collection name")]
    Collection,
    /// The response lacked the expected result container.
    #[error("registry result is missing")]
    Missing,
    /// A person record lacked a usable identifier.
    #[error("registry response lacks an identifier")]
    Unidentified,
    /// The returned identity or collection does not match the query.
    #[error("registry response does not match the request")]
    Mismatch,
    /// The SDK rejected the operation or could not retrieve a valid response.
    #[error(transparent)]
    Service(#[from] arca_rs::Error),
}
