//! Async Rust SDK for Argentina's ARCA (formerly AFIP), including WSAA
//! authentication, WSFEv1 electronic invoicing and taxpayer registries.
//!
//! Install with `cargo add arca-rs` and import the library as `arca_rs`.
//! The [service guide](https://github.com/yhibo/arca-rs/blob/main/docs/services.md)
//! maps each service to its Cargo feature and verification results.
//!
//! # Check WSFEv1 without credentials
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
//! # Choose an interface
//!
//! - [`auth`] handles WSAA signing and authentication tickets.
//! - [`services::wsfev1`] covers electronic invoicing, including CAE requests.
//!   [`invoice::InvoiceC`] supports a domestic sale of goods in pesos to a final consumer.
//! - [`services`] lists the SOAP modules enabled in this build. The default
//!   `registry` feature includes Padrón A4 and proof of registration by CUIT.
//! - Enable `agriculture`, `customs`, `tax` or `seti` for additional services.
//!   SETI uses a separate REST client for VEP operations.
//!
//! Inspect business results and reconcile writes on [`Error::Uncertain`] or cancellation.
//! Clones share connections and cached tickets. Use separate clients per
//! environment, credential and represented CUIT.

/// Name of the provider compiled for TLS and WSAA signing.
///
/// The default, including minimal builds, is `rustcrypto`. Cargo unifies additive
/// features across a dependency graph. If both alternatives are enabled,
/// `openssl` takes precedence over `aws-lc-rs`. Inspect this value at startup
/// when a deployment requires a particular provider. There is no runtime fallback.
#[must_use]
pub const fn crypto_backend() -> &'static str {
    if cfg!(feature = "openssl") {
        "openssl"
    } else if cfg!(feature = "aws-lc-rs") {
        "aws-lc-rs"
    } else {
        "rustcrypto"
    }
}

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

#[cfg(feature = "resilience")]
pub mod resilience;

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
