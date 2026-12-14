//! Authorized, time-bounded WSFE catalog snapshots. The application fetches
//! responses and chooses an appropriate lifetime for each kind of data.

use crate::Error;
use arca_rs::{Cuit, Environment, Nillable, services::wsfev1 as fe};
use std::{
    collections::BTreeMap,
    fmt,
    time::{Duration, Instant},
};

/// Identity of a single authorization scope. Change the revision whenever a
/// permission changes. Never use a credential or ticket as the principal ID.
#[derive(Clone, Eq, PartialEq)]
pub struct Scope {
    /// Homologation and production must have different snapshots.
    pub environment: Environment,
    /// Taxpayer represented by the client.
    pub issuer: Cuit,
    /// Stable, non-secret identifier for the authorized principal.
    pub principal: u128,
    /// Generation of the principal's authorization grant.
    pub revision: u64,
}

impl fmt::Debug for Scope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Scope([redacted])")
    }
}

/// Whether an authoritative response covers the entire collection.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Coverage {
    /// All rows for this scope are present, including a confirmed empty list.
    Complete,
    /// Missing rows cannot establish absence.
    Partial,
}

/// Distinguish an authoritative absence from insufficient evidence.
#[derive(Debug, Eq, PartialEq)]
pub enum Lookup<'a, T> {
    /// A row from a matching, unexpired snapshot.
    Found(&'a T),
    /// A complete snapshot omits this identifier.
    Absent,
    /// No matching evidence, for example after authorization changes.
    Unknown,
}

/// One immutable snapshot. Replace it on refresh or call [`Self::invalidate`]
/// when the authorization changes. Use a separate instance per catalog.
pub struct Snapshot<T> {
    scope: Scope,
    fetched: Instant,
    ttl: Duration,
    coverage: Coverage,
    rows: BTreeMap<i64, T>,
}

impl<T> fmt::Debug for Snapshot<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Snapshot([redacted])")
    }
}

impl<T> Snapshot<T> {
    /// Index already authorized catalog entries by their numeric identifiers.
    ///
    /// # Errors
    /// Rejects duplicate keys. A zero lifetime always produces unknown results.
    pub fn new(
        scope: &Scope,
        fetched: Instant,
        ttl: Duration,
        coverage: Coverage,
        rows: impl IntoIterator<Item = (i64, T)>,
    ) -> Result<Self, Error> {
        let mut indexed = BTreeMap::new();
        for (key, row) in rows {
            if indexed.insert(key, row).is_some() {
                return Err(Error::new("ResultGet", "duplicate catalog identifier"));
            }
        }
        Ok(Self {
            scope: scope.clone(),
            fetched,
            ttl,
            coverage,
            rows: indexed,
        })
    }

    /// Look up one record using an independently verified current scope.
    #[must_use]
    pub fn lookup(&self, scope: &Scope, now: Instant, key: i64) -> Lookup<'_, T> {
        if scope != &self.scope
            || now
                .checked_duration_since(self.fetched)
                .is_none_or(|age| age >= self.ttl)
        {
            return Lookup::Unknown;
        }
        match self.rows.get(&key) {
            Some(value) => Lookup::Found(value),
            None if self.coverage == Coverage::Complete => Lookup::Absent,
            None => Lookup::Unknown,
        }
    }

    /// Discard the contents. Future lookups return [`Lookup::Unknown`].
    pub fn invalidate(&mut self) {
        self.ttl = Duration::ZERO;
        self.rows.clear();
    }

    fn from_response(
        scope: &Scope,
        fetched: Instant,
        ttl: Duration,
        mut coverage: Coverage,
        rows: Vec<Nillable<T>>,
        key: impl Fn(&T) -> i64,
    ) -> Result<Self, Error> {
        let mut values = Vec::with_capacity(rows.len());
        for row in rows {
            match row {
                Nillable::Value(v) if key(&v) > 0 => values.push((key(&v), v)),
                _ => coverage = Coverage::Partial,
            }
        }
        Self::new(scope, fetched, ttl, coverage, values)
    }
}

impl Snapshot<fe::PtoVenta> {
    /// Index a successful `FEParamGetPtosVenta` response. Inspect the returned
    /// row's issuance mode, blocked flag and deactivation date before use.
    ///
    /// # Errors
    /// Rejects faults, missing result containers and duplicates. Nil entries
    /// downgrade the snapshot to partial coverage.
    pub fn points(
        scope: &Scope,
        fetched: Instant,
        ttl: Duration,
        coverage: Coverage,
        response: fe::FeParamGetPtosVentaResponse,
    ) -> Result<Self, Error> {
        let rows = response
            .fe_param_get_ptos_venta_result
            .filter(|r| r.errors.as_ref().is_none_or(|e| e.err.is_empty()))
            .and_then(|r| r.result_get)
            .ok_or(Error::new(
                "PtoVenta",
                "missing or failed point of sale lookup",
            ))?;
        Self::from_response(scope, fetched, ttl, coverage, rows.pto_venta, |p| {
            i64::from(p.nro)
        })
    }
}

impl Snapshot<fe::ActividadesTipo> {
    /// Index a successful `FEParamGetActividades` response.
    ///
    /// # Errors
    /// Rejects faults, missing result containers and duplicates. Nil entries
    /// downgrade the snapshot to partial coverage.
    pub fn activities(
        scope: &Scope,
        fetched: Instant,
        ttl: Duration,
        coverage: Coverage,
        response: fe::FeParamGetActividadesResponse,
    ) -> Result<Self, Error> {
        let rows = response
            .fe_param_get_actividades_result
            .filter(|r| r.errors.as_ref().is_none_or(|e| e.err.is_empty()))
            .and_then(|r| r.result_get)
            .ok_or(Error::new(
                "Actividad",
                "missing or failed activities lookup",
            ))?;
        Self::from_response(scope, fetched, ttl, coverage, rows.actividades_tipo, |p| {
            p.id
        })
    }
}
