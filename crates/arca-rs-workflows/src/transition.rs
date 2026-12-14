//! Local guard for an operation on a versioned business record.
//!
//! Supply the current grant and the exact record revision on each attempt.
//! Persist the pending state and the submitted payload atomically in the
//! application's own store before network I/O. This in-memory guard cannot
//! coordinate separate processes or establish a fiscal permission.

use crate::Error;
use std::{fmt, num::NonZeroU64};

/// A single authorized transition in a caller-supplied policy.
/// Key includes environment, issuer, operation, role and business reference.
/// Use a monotonic revision to distinguish repeated states.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Grant<K> {
    /// Trusted key obtained from an authorization check.
    pub key: K,
    /// Current business revision when authorization was checked.
    pub revision: NonZeroU64,
}

impl<K> fmt::Debug for Grant<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Grant([redacted])")
    }
}

/// Status of one original submission. All states prevent automatic replay.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum State {
    /// Awaiting a response or a complete reconciliation read.
    Pending,
    /// The complete read matched the expected state.
    Matched,
    /// A business rejection was verified for this submission.
    Rejected,
    /// Candidate data conflicts or a read returned multiple rows.
    Review,
}

/// A local submission guard for a specific grant and expected business data.
/// Discarding this value loses the local guard. Persist the state separately.
#[derive(PartialEq, Eq)]
#[must_use]
pub struct Change<K, T> {
    grant: Grant<K>,
    expected: T,
    state: State,
}

impl<K, T> fmt::Debug for Change<K, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Change")
            .field("state", &self.state)
            .finish_non_exhaustive()
    }
}

impl<K: Eq, T: Eq> Change<K, T> {
    /// Prepare one operation against a current, independently verified grant.
    /// Bind the revision to both the record and the authorization policy.
    ///
    /// # Errors
    /// Rejects missing grants, other scopes and stale revisions.
    pub fn begin(
        request: Grant<K>,
        authorized: Option<&Grant<K>>,
        expected: T,
    ) -> Result<Self, Error> {
        if authorized != Some(&request) {
            return Err(Error::Transition);
        }
        Ok(Self {
            grant: request,
            expected,
            state: State::Pending,
        })
    }

    /// Return the current state without revealing business data.
    pub fn state(&self) -> State {
        self.state
    }

    fn check(&self, current: Option<&Grant<K>>) -> Result<(), Error> {
        if self.state != State::Pending || current != Some(&self.grant) {
            return Err(Error::Transition);
        }
        Ok(())
    }

    /// Record a verified business rejection for the original operation.
    /// A timeout or lost reply is not a rejection. Leave those pending.
    ///
    /// # Errors
    /// Requires the same valid grant and a pending submission.
    pub fn reject(&mut self, current: Option<&Grant<K>>) -> Result<(), Error> {
        self.check(current)?;
        self.state = State::Rejected;
        Ok(())
    }

    /// Resolve a complete correlated read. Supply rows only after checking
    /// business status, schema, reference, identity, version and pagination.
    /// Missing results leave the operation pending.
    ///
    /// # Errors
    /// Blocks revoked or stale grants and repeated resolution.
    pub fn reconcile(&mut self, current: Option<&Grant<K>>, rows: &[T]) -> Result<State, Error> {
        use crate::Comparison;
        self.check(current)?;
        self.state = match crate::compare_unique(&self.expected, rows) {
            Comparison::Missing => State::Pending,
            Comparison::Ambiguous | Comparison::Conflict => State::Review,
            Comparison::Exact => State::Matched,
        };
        Ok(self.state)
    }
}
