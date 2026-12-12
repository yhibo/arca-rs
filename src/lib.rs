//! Typed clients for Argentina's ARCA web services.
//!
//! The default environment is homologación. Production requires explicit opt-in.
//! Start with a public health check, then use [`Credentials`] and
//! [`ClientBuilder::identity`] for authenticated operations.
//!
//! ```no_run
//! use arca_rs::{Client, Environment, services::wsfev1::FeDummy};
//!
//! # async fn status() -> Result<(), Box<dyn std::error::Error>> {
//! let client = Client::builder().build()?;
//! assert_eq!(client.environment(), Environment::Homologation);
//! let response = client.execute(&FeDummy {}).await?;
//! let status = response.fe_dummy_result.ok_or("missing WSFE status")?;
//! assert!(status.app_server.as_deref() == Some("OK"), "WSFE unavailable");
//! # Ok(()) }
//! ```
//!
//! [`services`] contains typed requests and responses. [`invoice`] provides
//! a narrower validated workflow for a domestic Factura C. Always inspect
//! business results and reconcile writes on [`Error::Uncertain`] or cancellation.
//! Clones share connections and cached tickets. Use separate clients per
//! environment, credential and represented CUIT.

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

#[cfg(test)]
#[path = "../benches/codec.rs"]
mod workloads;
