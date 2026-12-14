//! Rebuild one CAEA journal from authenticated application records.
//!
//! Keep an independent manifest (scope, point, period and expected entry
//! count) under the same exclusive lock as issuance. Save each intent and
//! its original request before sending. Append the evidence for a confirmed
//! state atomically. Keep inconclusive replies separately for investigation.
//! The application handles encryption, integrity, freshness and storage.
//! Never substitute a fresh journal on a restore error.

use super::{Decision, Error, Grant, Journal, Scope, Validated, fe};
use std::{fmt, num::NonZeroUsize};

/// Proof that a recorded transition to confirmed was justified.
/// Leave absent for unresolved entries, including transport failures.
#[derive(Clone, Copy)]
#[non_exhaustive]
pub enum Confirmation<D, L> {
    /// Original response to the submission, for the exact record.
    Direct(D),
    /// Independent, scoped lookup of the original record.
    Lookup(L),
}

impl<D, L> fmt::Debug for Confirmation<D, L> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Confirmation([redacted])")
    }
}

/// A persisted intent with its original typed request. Entries are borrowed
/// only during reconstruction. Revalidate invoices from their saved inputs.
#[derive(Clone, Copy)]
#[non_exhaustive]
pub enum Record<'a> {
    /// One numbered usage report.
    Usage {
        /// Original validated business inputs, including optional fields.
        invoice: &'a Validated<'a>,
        /// Number reserved before transmission.
        number: u32,
        /// Original generation time in YYYYMMDDhhmmss.
        generated: &'a str,
        /// Original report date in YYYYMMDD.
        submission: &'a str,
        /// Exact request from before the original transmission.
        request: &'a fe::FeCaeaRegInformativo,
        /// Only a usage response or a matching voucher read may confirm this row.
        confirmation: Option<
            Confirmation<&'a fe::FeCaeaRegInformativoResponse, &'a fe::FeCompConsultarResponse>,
        >,
    },
    /// No-activity declaration for the entire point and period.
    Unused {
        /// Original report date in YYYYMMDD.
        submission: &'a str,
        /// Saved no-activity request.
        request: &'a fe::FeCaeaSinMovimientoInformar,
        /// Only a no-activity response or lookup may confirm this entry.
        confirmation: Option<
            Confirmation<
                &'a fe::FeCaeaSinMovimientoInformarResponse,
                &'a fe::FeCaeaSinMovimientoConsultarResponse,
            >,
        >,
    },
    /// A prior handoff prevents creating another successor on restart.
    /// Reconstruct the successor's own journal separately.
    Handoff {
        /// The validated grant for the following period.
        successor: &'a Grant,
        /// Original handoff day in YYYYMMDD.
        day: &'a str,
    },
}

impl fmt::Debug for Record<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Record([redacted])")
    }
}

impl Grant {
    /// Replay a nonempty archived journal in memory, without dispatching
    /// requests. Obtain this grant for the current authorization scope and
    /// pass the original scope from the archive. The count includes handoffs.
    ///
    /// Reuse the live validation paths and compare every reconstructed
    /// request with its stored counterpart. A missing confirmation stays
    /// pending. A reported confirmation requires corroborating evidence.
    /// An exact count cannot detect replacement of a whole archive.
    ///
    /// # Errors
    /// Rejects a stale grant, inconsistent count or point, duplicate intent,
    /// invalid handoff, different request, or contradictory confirmation.
    /// Failure never returns a partially rebuilt journal.
    pub fn restore(
        &self,
        archived_scope: &Scope,
        point: u32,
        expected_records: NonZeroUsize,
        records: &[Record<'_>],
    ) -> Result<Journal<'_>, Error> {
        let invalid = Error::new("CAEA", "inconsistent archived journal");
        if archived_scope != &self.scope || expected_records.get() != records.len() {
            return Err(invalid);
        }
        let mut journal = self.journal(point)?;
        for &record in records {
            match record {
                Record::Usage {
                    invoice,
                    number,
                    generated,
                    submission,
                    request,
                    confirmation,
                } => {
                    let rebuilt = journal.prepare_usage(
                        archived_scope,
                        invoice,
                        number,
                        generated,
                        submission,
                    )?;
                    if &rebuilt != request {
                        return Err(invalid);
                    }
                    match confirmation {
                        None => {}
                        Some(Confirmation::Direct(reply)) => {
                            journal.confirm_usage(archived_scope, reply)?;
                            // The newly inserted row started pending. A response
                            // for another row must not be accepted for this one.
                            if journal.status(invoice.draft.voucher, number)
                                != Some(super::Status::Confirmed)
                            {
                                return Err(invalid);
                            }
                        }
                        Some(Confirmation::Lookup(reply)) => {
                            let outcome = journal.recover_usage(
                                archived_scope,
                                invoice.draft.voucher,
                                number,
                                reply,
                            );
                            if !matches!(outcome, Decision::Approved | Decision::Observed) {
                                return Err(invalid);
                            }
                        }
                    }
                }
                Record::Unused {
                    submission,
                    request,
                    confirmation,
                } => {
                    if &journal.prepare_unused(archived_scope, submission)? != request {
                        return Err(invalid);
                    }
                    match confirmation {
                        None => {}
                        Some(Confirmation::Direct(reply)) => {
                            journal.confirm_unused(archived_scope, reply)?
                        }
                        Some(Confirmation::Lookup(reply)) => {
                            journal.recover_unused(archived_scope, reply)?
                        }
                    }
                }
                Record::Handoff { successor, day } => {
                    journal.advance(archived_scope, successor, day)?;
                }
            }
        }
        Ok(journal)
    }
}
