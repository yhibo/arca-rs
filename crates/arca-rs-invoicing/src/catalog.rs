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
        if !self.current(scope, now) {
            return Lookup::Unknown;
        }
        match self.rows.get(&key) {
            Some(value) => Lookup::Found(value),
            None if self.coverage == Coverage::Complete => Lookup::Absent,
            None => Lookup::Unknown,
        }
    }

    fn current(&self, scope: &Scope, now: Instant) -> bool {
        scope == &self.scope
            && now
                .checked_duration_since(self.fetched)
                .is_some_and(|age| age < self.ttl)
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
    /// Rejects faults, missing result containers and duplicates. Empty lists or nil entries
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
        let coverage = if rows.pto_venta.is_empty() {
            Coverage::Partial
        } else {
            coverage
        };
        Self::from_response(scope, fetched, ttl, coverage, rows.pto_venta, |p| {
            i64::from(p.nro)
        })
    }
}

impl Snapshot<fe::ActividadesTipo> {
    /// Index a successful `FEParamGetActividades` response.
    ///
    /// # Errors
    /// Rejects faults, missing result containers and duplicates. Empty lists or nil entries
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

/// Reason to review a point of sale. This never authorizes issuance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PointFinding {
    /// Both sources agree on a known mode, no block and no deactivation date.
    Consistent,
    /// Missing from the supplied complete export.
    OnlyInWsfe,
    /// Missing from the supplied complete WSFE list.
    OnlyInExport,
    /// One or both sources lack a recognized issuance mode or blocked flag.
    Unknown,
    /// Mode, blocked flag or deactivation information differs.
    Different,
    /// Matching records both report a block.
    Blocked,
    /// Matching records both include a deactivation field. Review it even if empty.
    Deactivated,
}

/// Result for a single point. Keep point numbers private.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct PointReview {
    /// Numeric identifier without display padding.
    pub number: i32,
    /// Only the scoped comparison outcome.
    pub finding: PointFinding,
}

impl fmt::Debug for PointReview {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PointReview")
            .field("finding", &self.finding)
            .finish_non_exhaustive()
    }
}

// WSFE 4.8, FEParamGetPtosVenta, pp. 117–119. This is a five-digit
// identifier in a listing, distinct from the rules for issuing a voucher.
const MAX_LISTED_POINT: i32 = 99_999;

fn compare_point(wsfe: &fe::PtoVenta, export: &fe::PtoVenta) -> PointFinding {
    for row in [wsfe, export] {
        if !matches!(row.emision_tipo.as_deref(), Some("CAE" | "CAEA"))
            || !matches!(row.bloqueado.as_deref(), Some("S" | "N"))
        {
            return PointFinding::Unknown;
        }
    }
    if wsfe != export {
        PointFinding::Different
    } else if wsfe.fch_baja.is_some() {
        PointFinding::Deactivated
    } else if wsfe.bloqueado.as_deref() == Some("S") {
        PointFinding::Blocked
    } else {
        PointFinding::Consistent
    }
}

impl Snapshot<fe::PtoVenta> {
    /// Index an independently verified complete export filtered to WSFE.
    /// Map each source row to the four WSFE fields without filling in unknowns.
    /// Supply the time the export was obtained, never the time it was reopened.
    ///
    /// # Errors
    /// Rejects empty input, duplicates and out-of-range identifiers.
    pub fn point_export(
        scope: &Scope,
        fetched: Instant,
        ttl: Duration,
        rows: impl IntoIterator<Item = fe::PtoVenta>,
    ) -> Result<Self, Error> {
        let mut indexed = BTreeMap::new();
        for row in rows {
            if !(1..=MAX_LISTED_POINT).contains(&row.nro)
                || indexed.insert(i64::from(row.nro), row).is_some()
            {
                return Err(Error::new(
                    "PtoVenta",
                    "invalid or duplicate export identifier",
                ));
            }
        }
        if indexed.is_empty() {
            return Err(Error::new("PtoVenta", "empty export"));
        }
        Ok(Self {
            scope: scope.clone(),
            fetched,
            ttl,
            coverage: Coverage::Complete,
            rows: indexed,
        })
    }

    /// Compare a WSFE snapshot with an independent export in point-number order.
    /// Check service events, issuer, permissions and source completeness first.
    /// A matching pair alone cannot prove either source is authoritative.
    ///
    /// # Errors
    /// Rejects expired, misindexed, incomplete, empty and cross-scope lists.
    pub fn compare_points(
        &self,
        scope: &Scope,
        now: Instant,
        export: &Self,
    ) -> Result<Vec<PointReview>, Error> {
        for snapshot in [self, export] {
            if !snapshot.current(scope, now)
                || snapshot.coverage != Coverage::Complete
                || snapshot.rows.is_empty()
                || snapshot.rows.iter().any(|(&n, p)| {
                    n != i64::from(p.nro) || !(1..=MAX_LISTED_POINT).contains(&p.nro)
                })
            {
                return Err(Error::new(
                    "PtoVenta",
                    "two complete current lists in the same scope are required",
                ));
            }
        }
        let mut reviews = Vec::with_capacity(self.rows.len().max(export.rows.len()));
        // Both indexes are already sorted. Walk each once, preserving gaps.
        let mut portal = export.rows.values().peekable();
        let unmatched = |row: &fe::PtoVenta| PointReview {
            number: row.nro,
            finding: PointFinding::OnlyInExport,
        };
        for row in self.rows.values() {
            while let Some(previous) = portal.next_if(|p| p.nro < row.nro) {
                reviews.push(unmatched(previous));
            }
            let finding = portal
                .next_if(|p| p.nro == row.nro)
                .map_or(PointFinding::OnlyInWsfe, |other| compare_point(row, other));
            reviews.push(PointReview {
                number: row.nro,
                finding,
            });
        }
        reviews.extend(portal.map(unmatched));
        Ok(reviews)
    }
}
