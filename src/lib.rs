//! Typed clients for Argentina's ARCA web services.
//!
//! The default environment is homologación. Production requires explicit opt-in.

mod domain;

pub use domain::{Cuit, Decimal, Environment, InvalidValue};
