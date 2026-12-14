use std::fmt;

use arca_rs::{
    Client, Cuit, Nillable,
    services::{ws_sr_padron_a13 as a13, ws_sr_padron_a100 as a100},
};

use crate::Error;

/// A13 search by numeric document. The request preserves leading zeros.
#[derive(Debug, Clone)]
pub struct Document(a13::GetIdPersonaListByDocumento);

impl Document {
    /// Prepare a numeric document lookup offline. Use the underlying service
    /// directly if you need a non-numeric document format.
    ///
    /// # Errors
    /// Rejects empty input, whitespace, punctuation and non-ASCII digits.
    pub fn new(document: &str) -> Result<Self, Error> {
        if document.is_empty() || !document.bytes().all(|b| b.is_ascii_digit()) {
            return Err(Error::Document);
        }
        Ok(Self(a13::GetIdPersonaListByDocumento {
            documento: document.to_owned(),
        }))
    }

    /// Borrow the exact A13 request.
    pub fn request(&self) -> &a13::GetIdPersonaListByDocumento {
        &self.0
    }

    /// Query A13 once. Multiple candidates require caller review.
    ///
    /// # Errors
    /// Reports SDK errors or a missing result container.
    pub async fn execute(&self, client: &Client) -> Result<Candidates, Error> {
        Candidates::from_response(client.execute(self.request()).await?)
    }
}

/// A13 result at one original position. A valid checksum does not establish identity.
#[derive(Debug, Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum Candidate {
    /// An eleven-digit identifier with a valid checksum.
    Identifier(Cuit),
    /// Explicit XML nil.
    Nil,
    /// Returned value was malformed or failed the checksum.
    Invalid,
}

/// A13 document search results, preserving order, repeated values and explicit nils.
#[derive(Clone, Eq, PartialEq)]
pub struct Candidates {
    entries: Vec<Candidate>,
    timestamp: Option<String>,
}

impl fmt::Debug for Candidates {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Candidates([redacted])")
    }
}

impl Candidates {
    /// Interpret an existing A13 search result offline. The response does not
    /// echo the document. Keep it associated with its originating request.
    ///
    /// # Errors
    /// A missing result container is distinct from an empty candidate list.
    pub fn from_response(
        response: a13::GetIdPersonaListByDocumentoResponse,
    ) -> Result<Self, Error> {
        let result = response.id_persona_list_return.ok_or(Error::Missing)?;
        let entries = result
            .id_persona
            .into_iter()
            .map(|id| match id {
                Nillable::Nil => Candidate::Nil,
                Nillable::Value(id) => id
                    .to_string()
                    .parse()
                    .map_or(Candidate::Invalid, Candidate::Identifier),
            })
            .collect();
        Ok(Self {
            entries,
            timestamp: result.metadata.and_then(|m| m.fecha_hora),
        })
    }

    /// All candidate positions. No identifier is selected automatically.
    pub fn entries(&self) -> &[Candidate] {
        &self.entries
    }

    /// Original A13 timestamp, if present.
    pub fn timestamp(&self) -> Option<&str> {
        self.timestamp.as_deref()
    }
}

/// Named A100 parameter collection query. Available names depend on the service.
#[derive(Debug, Clone)]
pub struct Collection(a100::GetParameterCollectionByName);

impl Collection {
    /// Build a case-sensitive A100 query.
    ///
    /// # Errors
    /// Rejects blank names, leading or trailing whitespace and control characters.
    pub fn new(name: &str) -> Result<Self, Error> {
        if name.is_empty() || name.trim() != name || name.chars().any(char::is_control) {
            return Err(Error::Collection);
        }
        Ok(Self(a100::GetParameterCollectionByName {
            collection_name: name.to_owned(),
        }))
    }

    /// Borrow the typed A100 request.
    pub fn request(&self) -> &a100::GetParameterCollectionByName {
        &self.0
    }

    /// Read a parameter collection and verify the echoed name.
    ///
    /// # Errors
    /// Reports SDK errors, missing data and name mismatches.
    pub async fn execute(&self, client: &Client) -> Result<a100::ParameterCollectionReturn, Error> {
        self.resolve(client.execute(self.request()).await?)
    }

    /// Check the echoed collection and preserve metadata, empty lists and nils.
    ///
    /// # Errors
    /// Rejects a missing collection or a name different from the one requested.
    pub fn resolve(
        &self,
        response: a100::GetParameterCollectionByNameResponse,
    ) -> Result<a100::ParameterCollectionReturn, Error> {
        let result = response.parameter_collection_return.ok_or(Error::Missing)?;
        let name = result
            .parameter_collection
            .as_ref()
            .and_then(|c| c.name.as_deref())
            .ok_or(Error::Missing)?;
        if name != self.0.collection_name {
            return Err(Error::Mismatch);
        }
        Ok(result)
    }
}
