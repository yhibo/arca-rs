use std::fmt;

use arca_rs::{Nillable, services::ws_sr_constancia_inscripcion as ci};

use crate::{KeyStatus, Record, Source};

// WSFE manual, validation 15010. These are registry tax identifiers,
// distinct from electronic invoicing recipient condition codes.
const MONOTRIBUTO: i32 = 20;
const IVA: i32 = 30;
const IVA_EXENTO: i32 = 32;

/// Registration tax reported by Constancia, never a WSFE recipient code.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[non_exhaustive]
pub enum Tax {
    /// Impuesto 20 in datosMonotributo.
    Monotributo,
    /// Impuesto 30 in datosRegimenGeneral.
    Vat,
    /// Impuesto 32 in datosRegimenGeneral.
    VatExempt,
}

impl Tax {
    /// Exact registry tax code used as evidence.
    pub fn code(self) -> i32 {
        match self {
            Self::Monotributo => MONOTRIBUTO,
            Self::Vat => IVA,
            Self::VatExempt => IVA_EXENTO,
        }
    }
}

/// Why a registration could not support an inference.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[non_exhaustive]
pub enum UnknownReason {
    /// The requested key was inactive, rejected, unknown or absent.
    Key(KeyStatus),
    /// A tax section included an explicit error.
    SectionError,
    /// A relevant field was missing or its state could not be interpreted.
    Incomplete,
    /// There was no qualifying tax registration in the supplied record.
    NoEvidence,
    /// More than one condition was possible or a code appeared in the wrong section.
    Conflicting,
}

/// Evidence for a tentative VAT classification. The tax period and
/// response timestamp are independent. Treat both as private.
#[derive(Clone, Copy, Eq, PartialEq)]
#[non_exhaustive]
pub struct Evidence<'a> {
    /// Tax entry with the exact status AC from Constancia.
    pub tax: Tax,
    /// Tax period, if supplied by ARCA.
    pub period: Option<i32>,
    /// Single or batch Constancia operation.
    pub source: Source,
    /// Nonempty response timestamp as reported. The caller checks freshness.
    pub timestamp: &'a str,
}

impl fmt::Debug for Evidence<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Evidence([redacted])")
    }
}

/// Local inference only. Never use this to silently choose a WSFE recipient
/// condition, invoice class or default consumer status.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[non_exhaustive]
pub enum Inference<'a> {
    /// An active key and one unambiguous qualifying tax.
    Inferred(Evidence<'a>),
    /// Unable to infer safely from this response.
    Unknown(UnknownReason),
}

impl Record<ci::Persona> {
    /// Inspect tax registrations in a correlated Constancia v2 reply.
    ///
    /// The rule requires a dated reply, an active key, no section errors and a single
    /// qualifying tax with the exact state AC. It never infers a condition
    /// from a description, a category or the absence of a registration.
    pub fn vat(&self) -> Inference<'_> {
        match self.evidence() {
            Ok(evidence) => Inference::Inferred(evidence),
            Err(reason) => Inference::Unknown(reason),
        }
    }

    fn evidence(&self) -> Result<Evidence<'_>, UnknownReason> {
        if self.status() != KeyStatus::Active {
            return Err(UnknownReason::Key(self.status()));
        }
        let data = self.data();
        if data.error_monotributo.is_some() || data.error_regimen_general.is_some() {
            return Err(UnknownReason::SectionError);
        }
        let timestamp = self
            .timestamp()
            .filter(|value| !value.trim().is_empty())
            .ok_or(UnknownReason::Incomplete)?;
        let simplified = data
            .datos_monotributo
            .iter()
            .flat_map(|d| &d.impuesto)
            .map(|row| (row, Section::Simplified));
        let general = data
            .datos_regimen_general
            .iter()
            .flat_map(|d| &d.impuesto)
            .map(|row| (row, Section::General));
        let mut chosen = None;
        for (row, section) in simplified.chain(general) {
            let Nillable::Value(row) = row else {
                return Err(UnknownReason::Incomplete);
            };
            let tax = match (row.id_impuesto, section) {
                (Some(MONOTRIBUTO), Section::Simplified) => Tax::Monotributo,
                (Some(IVA), Section::General) => Tax::Vat,
                (Some(IVA_EXENTO), Section::General) => Tax::VatExempt,
                (Some(MONOTRIBUTO | IVA | IVA_EXENTO), _) => {
                    return Err(UnknownReason::Conflicting);
                }
                (None, _) => return Err(UnknownReason::Incomplete),
                _ => continue,
            };
            if row.estado_impuesto.as_deref() != Some("AC") {
                return Err(UnknownReason::Incomplete);
            }
            let evidence = Evidence {
                tax,
                period: row.periodo,
                source: self.source(),
                timestamp,
            };
            if chosen.is_some_and(|value| value != evidence) {
                return Err(UnknownReason::Conflicting);
            }
            chosen = Some(evidence);
        }
        chosen.ok_or(UnknownReason::NoEvidence)
    }
}

enum Section {
    Simplified,
    General,
}
