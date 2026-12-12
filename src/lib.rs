//! Typed clients for Argentina's ARCA web services.
//!
//! The default environment is homologación. Production requires explicit opt-in.

mod domain;

pub use domain::{Cuit, Decimal, Environment, InvalidValue};

pub mod auth;
mod error;
mod http;

pub use auth::Credentials;
pub use error::{Error, Fault};
use http::Http;
