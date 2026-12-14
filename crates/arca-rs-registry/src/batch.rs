use std::{collections::HashMap, fmt, sync::Arc};

use arca_rs::{Client, Cuit, Nillable, services::ws_sr_constancia_inscripcion as ci};

use crate::{Error, Record, Source, lookup};

/// Maximum identifiers per getPersonaList_v2 call, Constancia manual 4.1 §3.3.
pub const MAX_BATCH_SIZE: usize = 250;

/// One bounded Constancia v2 request, retaining the input order and duplicates.
///
/// Split longer inputs with `ids.chunks(MAX_BATCH_SIZE)` and handle each result
/// independently. The SDK makes no implicit follow-up requests for missing rows.
#[derive(Clone)]
pub struct Batch {
    request: ci::GetPersonaListV2,
    positions: Vec<usize>,
    slots: HashMap<i64, usize>,
}

impl fmt::Debug for Batch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Batch([redacted])")
    }
}

impl Batch {
    /// Build a query, sending each identifier only on its first occurrence.
    ///
    /// # Errors
    /// Rejects an empty input, more than [`MAX_BATCH_SIZE`] positions or any
    /// identifier that would lose digits in SOAP.
    pub fn new(ids: &[Cuit]) -> Result<Self, Error> {
        if !(1..=MAX_BATCH_SIZE).contains(&ids.len()) {
            return Err(Error::BatchSize);
        }
        let mut slots = HashMap::with_capacity(ids.len());
        let mut positions = Vec::with_capacity(ids.len());
        let mut id_persona = Vec::with_capacity(ids.len());
        for id in ids {
            let number = lookup::number(id)?;
            let position = slots.entry(number).or_insert_with(|| {
                id_persona.push(number);
                id_persona.len() - 1
            });
            positions.push(*position);
        }
        Ok(Self {
            request: ci::GetPersonaListV2 { id_persona },
            positions,
            slots,
        })
    }

    /// The exact typed request to send, with duplicate identifiers omitted.
    pub fn request(&self) -> &ci::GetPersonaListV2 {
        &self.request
    }

    /// Execute one authenticated read and match its response by identifier.
    ///
    /// # Errors
    /// Reports SDK errors and missing response containers.
    pub async fn execute(&self, client: &Client) -> Result<BatchResult, Error> {
        self.resolve(client.execute(self.request()).await?)
    }

    /// Correlate an existing typed response. Nulls and unidentified rows cannot
    /// be assigned by position. Conflicting identities invalidate both slots.
    ///
    /// # Errors
    /// A missing result container is a response failure, even for an empty reply.
    pub fn resolve(&self, response: ci::GetPersonaListV2Response) -> Result<BatchResult, Error> {
        let result = response.persona_list_return.ok_or(Error::Missing)?;
        let timestamp: Option<Arc<str>> =
            result.metadata.and_then(|m| m.fecha_hora).map(Into::into);
        let mut unmatched = Unmatched::default();
        let mut slots = vec![Slot::Missing; self.slots.len()];
        let mut records = Vec::with_capacity(result.persona.len().min(self.slots.len()));
        for row in result.persona {
            let Nillable::Value(row) = row else {
                unmatched.nil += 1;
                continue;
            };
            let (id, error_id) = lookup::identifiers(&row);
            let Some(actual) = id.or(error_id) else {
                unmatched.unidentified += 1;
                continue;
            };
            if let Some(other) = error_id
                && other != actual
            {
                unmatched.conflicting += 1;
                for key in [actual, other] {
                    if let Some(&index) = self.slots.get(&key) {
                        slots[index] = Slot::Ambiguous;
                    }
                }
                continue;
            }
            let Some(&index) = self.slots.get(&actual) else {
                unmatched.unexpected += 1;
                continue;
            };
            if matches!(slots[index], Slot::Missing) {
                slots[index] = Slot::Matched(records.len());
                records.push(Record::registration(
                    Source::RegistrationBatch,
                    timestamp.clone(),
                    row,
                ));
            } else {
                slots[index] = Slot::Ambiguous;
            }
        }
        let ordered = self.positions.iter().map(|&i| slots[i]).collect();
        Ok(BatchResult {
            ordered,
            records,
            unmatched,
            timestamp,
        })
    }
}

/// Unassignable rows are summarized without exposing another person's data.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub struct Unmatched {
    /// Explicit XML nils.
    pub nil: usize,
    /// No person identifier in either the data or the error.
    pub unidentified: usize,
    /// A returned identifier was absent from the request.
    pub unexpected: usize,
    /// The data and error named different identifiers in the same row.
    pub conflicting: usize,
}

#[derive(Clone, Copy)]
enum Slot {
    Missing,
    Ambiguous,
    Matched(usize),
}

/// Result for one original input position.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum Outcome<'a> {
    /// Exactly one correlated response, possibly containing an individual rejection.
    Matched(&'a Record<ci::Persona>),
    /// No row could be safely correlated.
    Missing,
    /// Conflicting identities or multiple replies for the same identifier.
    Ambiguous,
}

/// Ordered view of a batch, storing the matched payload once per unique ID.
pub struct BatchResult {
    ordered: Vec<Slot>,
    records: Vec<Record<ci::Persona>>,
    unmatched: Unmatched,
    timestamp: Option<Arc<str>>,
}

impl fmt::Debug for BatchResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BatchResult([redacted])")
    }
}

impl BatchResult {
    /// Iterate in the original input order, including repeated requests.
    pub fn outcomes(&self) -> impl ExactSizeIterator<Item = Outcome<'_>> {
        self.ordered.iter().map(|slot| match *slot {
            Slot::Missing => Outcome::Missing,
            Slot::Ambiguous => Outcome::Ambiguous,
            Slot::Matched(i) => Outcome::Matched(&self.records[i]),
        })
    }

    /// Counts of rows that could not safely be assigned to one position.
    pub fn unmatched(&self) -> Unmatched {
        self.unmatched
    }

    /// Timestamp from the response metadata, even if no row could be matched.
    pub fn timestamp(&self) -> Option<&str> {
        self.timestamp.as_deref()
    }
}
