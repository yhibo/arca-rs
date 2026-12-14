//! Opt-in deadlines and bounded retries for read-only SOAP operations.
//!
//! Automatic retries require an explicitly reviewed WSFEv1 read. A single
//! attempt can bound any read-only SOAP operation. The deadline
//! includes time spent authenticating, waiting and transferring data. Each
//! attempt goes through the normal permission and credential checks.
//!
//! ```no_run
//! use arca_rs::{Client, Error, resilience::ReadPolicy, services::wsfev1::FeDummy};
//! use std::time::Duration;
//!
//! # async fn example(client: &Client) -> Result<(), Error> {
//! let policy = ReadPolicy::new(3, Duration::from_secs(8), Duration::from_millis(200))?;
//! let reply = policy.execute(client, &FeDummy {}).await?;
//! // Check the service's own status fields before treating it as available.
//! # Ok(()) }
//! ```
//!
//! Dropping the future stops polling the current read and prevents another
//! attempt. A WSAA login already in progress can still finish in its shared
//! cache. No background read task is spawned. Tokio deadlines are cooperative.

use crate::{Client, Error, Operation, auth::TicketSource};
use std::time::Duration;
use tokio::time::{Instant, sleep_until, timeout_at};

/// Upper bound on sends, including the first one.
pub const MAX_ATTEMPTS: u8 = 5;

/// Immutable read policy. Construct one explicitly for each latency budget.
#[derive(Clone, Copy, Debug)]
pub struct ReadPolicy {
    attempts: u8,
    budget: Duration,
    delay: Duration,
}

/// Local outcome of an attempt. A decoded response can include a business denial.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Outcome {
    /// Received a typed response.
    Decoded,
    /// The credential, configuration or local encoding step failed.
    Preparation,
    /// The transport failed without an HTTP status.
    Transport,
    /// Unexpected HTTP status.
    Http(u16),
    /// The response violated the wire contract, size limit or SOAP protocol.
    Response,
    /// The overall time budget expired.
    Deadline,
}

/// Sanitized attempt metadata. Attach your own opaque trace context in the callback.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct Attempt {
    /// Public service identifier.
    pub service: &'static str,
    /// Public contract operation name.
    pub operation: &'static str,
    /// Attempt number, starting at one.
    pub number: u8,
    /// Time spent acquiring a ticket, including authorization and waiting.
    /// Absent when the attempt never entered WSAA ticket handling.
    pub ticket_elapsed: Option<Duration>,
    /// Available only after successful ticket acquisition. A duration without
    /// a source indicates that acquisition failed or ran out of time.
    pub ticket_source: Option<TicketSource>,
    /// Time until preparation completed, or the attempt ended during preparation.
    pub preparation: Duration,
    /// Total elapsed time in this attempt, including preparation.
    pub elapsed: Duration,
    /// Transport or protocol result.
    pub outcome: Outcome,
    /// Proposed delay if another attempt fits in the budget. Cancellation can interrupt it.
    pub retry_after: Option<Duration>,
}

impl ReadPolicy {
    /// Whether this binding was reviewed for automatic retries. Newly added
    /// operations and other service families require separate review.
    pub fn supports_retry<R: Operation>() -> bool {
        !R::ROUTE.write && reviewed(R::ROUTE.service.id, R::NAME)
    }

    /// Use a single budget and an exponentially increasing delay between attempts.
    ///
    /// # Errors
    /// Rejects zero budgets, invalid attempt counts and retry delays that are
    /// zero or already consume the entire budget.
    pub fn new(attempts: u8, budget: Duration, delay: Duration) -> Result<Self, Error> {
        if !(1..=MAX_ATTEMPTS).contains(&attempts)
            || budget.is_zero()
            || (attempts > 1 && (delay.is_zero() || delay >= budget))
        {
            return Err(Error::Configuration("invalid read policy"));
        }
        Ok(Self {
            attempts,
            budget,
            delay,
        })
    }

    /// Execute a read under this policy. See [`Self::observe`] for error and retry rules.
    ///
    /// # Errors
    /// Rejects writes locally. Returns the last SDK error or [`Error::Timeout`] on deadline expiry.
    pub async fn execute<R: Operation>(
        &self,
        client: &Client,
        request: &R,
    ) -> Result<R::Response, Error> {
        self.observe(client, request, |_| {}).await
    }

    /// Observe completed attempts in the caller's task. Use a fast, non-blocking callback.
    ///
    /// Retries only transport failures and HTTP 502 or 504 from the
    /// business endpoint. An authentication failure, SOAP fault, HTTP 429 or 503,
    /// invalid response or typed business error ends this call immediately.
    /// A scheduled retry revalidates access. No payload is sent to the callback.
    ///
    /// # Errors
    /// Rejects writes and unreviewed retries before authentication. Returns the last SDK error when
    /// the next delay will not fit, or [`Error::Timeout`] on deadline expiry.
    pub async fn observe<R: Operation>(
        &self,
        client: &Client,
        request: &R,
        mut observer: impl FnMut(Attempt),
    ) -> Result<R::Response, Error> {
        if R::ROUTE.write {
            return Err(Error::Configuration("read policy rejects writes"));
        }
        if self.attempts > 1 && !Self::supports_retry::<R>() {
            return Err(Error::Configuration("read not reviewed for retry"));
        }
        let deadline = Instant::now()
            .checked_add(self.budget)
            .ok_or(Error::Configuration("read deadline out of range"))?;
        let mut delay = self.delay;
        let mut number = 1;
        loop {
            let started = Instant::now();
            if started >= deadline {
                return Err(Error::Timeout);
            }
            let mut ready = None;
            let mut acquiring = None;
            let mut acquired = None;
            let result = timeout_at(
                deadline,
                client.execute_once(
                    request,
                    |source| match source {
                        None => acquiring = Some(Instant::now()),
                        Some(source) => acquired = Some((Instant::now(), source)),
                    },
                    || ready = Some(Instant::now()),
                ),
            )
            .await;
            let done = Instant::now();
            let (result, outcome, transient) = match result {
                Err(_) => (Err(Error::Timeout), Outcome::Deadline, false),
                Ok(Ok(value)) => (Ok(value), Outcome::Decoded, false),
                Ok(Err(err)) => {
                    let (outcome, transient) = classify(&err, ready.is_some());
                    (Err(err), outcome, transient)
                }
            };
            let retry = transient
                && number < self.attempts
                && delay < deadline.saturating_duration_since(done);
            observer(Attempt {
                operation: R::NAME,
                service: R::ROUTE.service.id,
                number,
                ticket_source: acquired.map(|(_, source)| source),
                ticket_elapsed: acquiring.map(|start| {
                    acquired
                        .map_or(done, |(end, _)| end)
                        .saturating_duration_since(start)
                }),
                preparation: ready.unwrap_or(done).saturating_duration_since(started),
                elapsed: done.saturating_duration_since(started),
                outcome,
                retry_after: retry.then_some(delay),
            });
            if !retry {
                return result;
            }
            sleep_until(done + delay).await;
            number += 1;
            delay = delay.saturating_mul(2);
        }
    }
}

fn reviewed(service: &str, operation: &str) -> bool {
    service == "wsfev1"
        && matches!(
            operation,
            "FECAEAConsultar"
                | "FECAEASinMovimientoConsultar"
                | "FECompConsultar"
                | "FECompTotXRequest"
                | "FECompUltimoAutorizado"
                | "FEDummy"
                | "FEParamGetActividades"
                | "FEParamGetCondicionIvaReceptor"
                | "FEParamGetCotizacion"
                | "FEParamGetPtosVenta"
                | "FEParamGetTiposCbte"
                | "FEParamGetTiposConcepto"
                | "FEParamGetTiposDoc"
                | "FEParamGetTiposIva"
                | "FEParamGetTiposMonedas"
                | "FEParamGetTiposOpcional"
                | "FEParamGetTiposPaises"
                | "FEParamGetTiposTributos"
        )
}

#[cfg(test)]
#[test]
fn retries_require_a_reviewed_service_and_operation_pair() {
    assert!(reviewed("wsfev1", "FEDummy"));
    assert!(!reviewed("wsfev1", "FECAESolicitar"));
    assert!(!reviewed("wsfev1", "FEParamGetUnknown"));
    assert!(!reviewed("unreviewed", "FEDummy"));
    assert!(!reviewed("wsrgiva", "consultarConstanciaPorLote_v2"));
}

fn classify(error: &Error, sent: bool) -> (Outcome, bool) {
    if !sent {
        return (Outcome::Preparation, false);
    }
    match error {
        Error::Connect | Error::Timeout | Error::Transport => (Outcome::Transport, true),
        Error::Http(status) => (Outcome::Http(*status), matches!(*status, 502 | 504)),
        _ => (Outcome::Response, false),
    }
}
