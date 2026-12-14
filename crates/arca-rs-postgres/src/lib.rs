//! Durable PostgreSQL storage for encrypted ARCA WSAA records.
//!
//! The default `deadpool` feature provides the driver. Disable it to reuse only
//! the migration and identity mapping in other PostgreSQL adapters.
//!
//! Install [`MIGRATION`] as an administrative user, provision the scope and grant,
//! then pass a dedicated pool connected to the primary. Use an authenticated
//! application identity and immutable private mappings for each represented CUIT.
//! All operations require a Tokio runtime with time enabled.
//!
//! ```
//! # #[cfg(feature = "deadpool")]
//! # mod example {
//! use std::{num::NonZeroU32, sync::Arc};
//! use arca_rs::{auth::TicketStore, Cuit};
//! use arca_rs_postgres::{Pool, PostgresTicketStore, Representation, Uuid};
//!
//! fn store(pool: Pool, principal_id: Uuid, represented_id: Uuid,
//!          cuit: Cuit, generation: NonZeroU32) -> Arc<dyn TicketStore> {
//!     let grant = Representation { principal_id, represented_id, cuit };
//!     Arc::new(PostgresTicketStore::new(pool, grant, generation))
//! }
//! # }
//! ```
//!
//! The SDK encrypts records before calling this adapter. See the
//! [replica guide](https://github.com/yhibo/arca-rs/blob/main/docs/replicas.md)
//! for recovery and rotation. Keep grants, encryption keys and ticket rows
//! separate from business operations such as invoice numbering.

use std::fmt;

use arca_rs::Cuit;
pub use uuid::Uuid;

/// Install once inside a transaction owned by a dedicated administrative role.
/// This creates the `arca_wsaa` schema without granting runtime access.
pub const MIGRATION: &str = include_str!("../migrations/0001_wsaa.sql");

/// Server-side identity mapping. Obtain all fields from trusted configuration.
/// A CUIT is compared locally and is never bound to a database parameter.
#[derive(Clone)]
pub struct Representation {
    /// Opaque application principal authenticated by the deployment.
    pub principal_id: Uuid,
    /// Immutable private ID for this represented identity.
    pub represented_id: Uuid,
    /// The exact CUIT associated with `represented_id`.
    pub cuit: Cuit,
}

impl fmt::Debug for Representation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Representation([redacted])")
    }
}

#[cfg(feature = "deadpool")]
mod driver;

#[cfg(feature = "deadpool")]
pub use driver::{Pool, PostgresTicketStore};
