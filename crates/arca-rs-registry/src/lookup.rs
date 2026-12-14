use std::{fmt, sync::Arc};

use arca_rs::{
    Client, Cuit, Nillable,
    services::{
        ws_sr_constancia_inscripcion as ci, ws_sr_padron_a4 as a4, ws_sr_padron_a10 as a10,
        ws_sr_padron_a13 as a13,
    },
};

use crate::Error;

/// Operation providing a person record. Each source has its own data model.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[non_exhaustive]
pub enum Source {
    /// Constancia de inscripción, getPersona_v2.
    Registration,
    /// Constancia de inscripción, getPersonaList_v2.
    RegistrationBatch,
    /// Padrón A4, getPersona.
    A4,
    /// Padrón A10, getPersona.
    A10,
    /// Padrón A13, getPersonaV2.
    A13,
}

/// Status of the requested identifier in this particular reply.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[non_exhaustive]
pub enum KeyStatus {
    /// The key was explicitly reported as ACTIVO.
    Active,
    /// The key was explicitly reported as INACTIVO.
    Inactive,
    /// Constancia returned its documented no-such-person error for this ID.
    NotFound,
    /// An explicit service rejection was present.
    Rejected,
    /// Missing or unrecognized status. No inference is safe.
    Unknown,
}

impl KeyStatus {
    fn reported(value: Option<&str>) -> Self {
        match value {
            Some("ACTIVO") => Self::Active,
            Some("INACTIVO") => Self::Inactive,
            _ => Self::Unknown,
        }
    }
}

/// Correlated person data with original fields and source metadata.
#[derive(Clone, Eq, PartialEq)]
pub struct Record<T> {
    source: Source,
    status: KeyStatus,
    timestamp: Option<Arc<str>>,
    data: T,
}

impl<T> Record<T> {
    /// Service and method used by the query.
    pub fn source(&self) -> Source {
        self.source
    }

    /// Returned identifier status, independent of VAT registration.
    pub fn status(&self) -> KeyStatus {
        self.status
    }

    /// Original metadata timestamp, if provided. Keep private.
    pub fn timestamp(&self) -> Option<&str> {
        self.timestamp.as_deref()
    }

    /// Borrow the original fields, including any section errors. Treat as sensitive.
    pub fn data(&self) -> &T {
        &self.data
    }

    /// Recover the typed person data without copying it.
    pub fn into_data(self) -> T {
        self.data
    }
}

impl<T> fmt::Debug for Record<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Record")
            .field("source", &self.source)
            .finish_non_exhaustive()
    }
}

impl Record<ci::Persona> {
    pub(crate) fn registration(
        source: Source,
        timestamp: Option<Arc<str>>,
        data: ci::Persona,
    ) -> Self {
        let status = if let Some(error) = &data.error_constancia {
            // Constancia manual 4.1, §3.3.3. Leave unfamiliar text as a rejection.
            match error.error.as_slice() {
                [Nillable::Value(text)]
                    if text == "No existe persona con ese Id"
                        && data.datos_generales.is_none()
                        && data.datos_regimen_general.is_none()
                        && data.datos_monotributo.is_none() =>
                {
                    KeyStatus::NotFound
                }
                _ => KeyStatus::Rejected,
            }
        } else {
            KeyStatus::reported(
                data.datos_generales
                    .as_ref()
                    .and_then(|d| d.estado_clave.as_deref()),
            )
        };
        Self {
            source,
            status,
            timestamp,
            data,
        }
    }
}

pub(crate) fn identifiers(row: &ci::Persona) -> (Option<i64>, Option<i64>) {
    (
        row.datos_generales.as_ref().and_then(|v| v.id_persona),
        row.error_constancia.as_ref().and_then(|v| v.id_persona),
    )
}

pub(crate) fn number(id: &Cuit) -> Result<i64, Error> {
    if id.as_str().starts_with('0') {
        return Err(Error::Identifier);
    }
    id.as_str().parse().map_err(|_| Error::Identifier)
}

/// Single-person query scoped to a checksum-validated identifier.
#[derive(Clone, Eq, PartialEq)]
pub struct Lookup(i64);

impl fmt::Debug for Lookup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Lookup([redacted])")
    }
}

impl Lookup {
    /// Prepare a lookup offline.
    ///
    /// # Errors
    /// Rejects an identifier that cannot be sent as a number without loss.
    pub fn new(id: &Cuit) -> Result<Self, Error> {
        number(id).map(Self)
    }

    fn check(&self, actual: Option<i64>) -> Result<(), Error> {
        match actual {
            Some(id) if id == self.0 => Ok(()),
            Some(_) => Err(Error::Mismatch),
            None => Err(Error::Unidentified),
        }
    }

    /// Build the typed Constancia v2 request without sending it.
    pub fn registration_request(&self) -> ci::GetPersonaV2 {
        ci::GetPersonaV2 { id_persona: self.0 }
    }

    /// Read Constancia v2 using the caller's configured environment.
    ///
    /// # Errors
    /// Reports SDK errors or a missing, unidentified or mismatched response.
    pub async fn registration(&self, client: &Client) -> Result<Record<ci::Persona>, Error> {
        self.match_registration(client.execute(&self.registration_request()).await?)
    }

    /// Correlate an existing single-person Constancia v2 response offline.
    ///
    /// # Errors
    /// Returns an error for missing results or an absent or inconsistent ID.
    pub fn match_registration(
        &self,
        response: ci::GetPersonaV2Response,
    ) -> Result<Record<ci::Persona>, Error> {
        let ci::PersonaReturn {
            datos_generales,
            datos_monotributo,
            datos_regimen_general,
            error_constancia,
            error_monotributo,
            error_regimen_general,
            metadata,
        } = response.persona_return.ok_or(Error::Missing)?;
        let data = ci::Persona {
            datos_generales,
            datos_monotributo,
            datos_regimen_general,
            error_constancia,
            error_monotributo,
            error_regimen_general,
        };
        let (normal, rejected) = identifiers(&data);
        self.check(normal.or(rejected))?;
        if rejected.is_some() {
            self.check(rejected)?;
        }
        Ok(Record::registration(
            Source::Registration,
            metadata.and_then(|m| m.fecha_hora).map(Into::into),
            data,
        ))
    }
}

// The schemas share only their wrapper and identity fields. Keep the returned
// payloads distinct, so a caller cannot accidentally use one service as another.
macro_rules! person_lookup {
    ($fetch:ident, $request:ident, $resolve:ident, $module:ident, $method:ident, $reply:ident, $source:ident) => {
        impl Lookup {
            #[doc = concat!("Build the typed ", stringify!($source), " request without sending it.")]
            pub fn $request(&self) -> $module::$method {
                $module::$method { id_persona: self.0 }
            }

            #[doc = concat!("Fetch the ", stringify!($source), " record and verify its identifier.")]
            ///
            /// # Errors
            /// Reports SDK errors or a missing, unidentified or mismatched response.
            pub async fn $fetch(&self, client: &Client) -> Result<Record<$module::Persona>, Error> {
                self.$resolve(client.execute(&self.$request()).await?)
            }

            #[doc = concat!("Match an existing ", stringify!($source), " response offline.")]
            ///
            /// # Errors
            /// Requires the requested identifier on a present person record.
            pub fn $resolve(&self, response: $module::$reply) -> Result<Record<$module::Persona>, Error> {
                let result = response.persona_return.ok_or(Error::Missing)?;
                let data = result.persona.ok_or(Error::Missing)?;
                self.check(data.id_persona)?;
                Ok(Record {
                    source: Source::$source,
                    status: KeyStatus::reported(data.estado_clave.as_deref()),
                    timestamp: result.metadata.and_then(|m| m.fecha_hora).map(Into::into),
                    data,
                })
            }
        }
    };
}

person_lookup!(
    a4,
    a4_request,
    match_a4,
    a4,
    GetPersona,
    GetPersonaResponse,
    A4
);
person_lookup!(
    a10,
    a10_request,
    match_a10,
    a10,
    GetPersona,
    GetPersonaResponse,
    A10
);
person_lookup!(
    a13,
    a13_request,
    match_a13,
    a13,
    GetPersonaV2,
    GetPersonaV2Response,
    A13
);
