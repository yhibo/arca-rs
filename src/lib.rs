//! Typed clients for Argentina's ARCA web services.
//!
//! The default environment is homologación. Production requires explicit opt-in.

mod domain;
mod fixed_decimal;
pub use fixed_decimal::FixedDecimal;

pub use domain::{Cuit, Decimal, Environment, InvalidValue};

pub mod auth;
mod error;
mod http;

pub use auth::Credentials;
pub use error::{Error, Fault};
use http::Http;

#[macro_use]
mod bindings;
mod client;
mod wire;

pub use client::{Client, ClientBuilder, Operation};
pub use wire::Nillable;

pub mod invoice;
pub mod services;

#[cfg(test)]
mod contracts;

#[cfg(feature = "seti")]
pub mod seti;

#[cfg(feature = "customs")]
pub mod attributes;
