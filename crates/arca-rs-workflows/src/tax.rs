//! Local evidence from fiscal-controller declarations, IVA perception batches and WSCEC.
//! Supply a fresh, independently verified grant for the exact environment,
//! profile, schema and policy revision. A WSRGIVA call can notify taxpayers.

use crate::{Error, numeric_cuit, transition::Grant};
use arca_rs::{
    Cuit, Environment,
    services::{wsddjj, wsrgiva},
};
use std::collections::BTreeMap;
use time::{Date, PrimitiveDateTime, macros::format_description};

mod exports;
pub use exports::{ExportSearch, Progress};

/// A schema pinned by the application for one authorized actor.
/// Increment the grant revision if the schema or policy changes.
#[derive(Clone, Eq, PartialEq)]
pub struct Profile {
    /// The environment in which the original request was made.
    pub environment: Environment,
    /// Represented taxpayer, designated portal operator or authorized agency.
    pub represented: Cuit,
    /// Contract and caller-controlled schema identifier.
    pub contract: Contract,
}

/// Use a nonempty identifier for the reviewed contract version or fingerprint.
#[derive(Clone, Eq, PartialEq)]
#[non_exhaustive]
pub enum Contract {
    /// WS DDJJ fiscal-controller declarations.
    Declaration(String),
    /// WSRGIVA consultarConstanciaPorLote_v2 for designated portals only.
    PerceptionV2(String),
    /// WSCEC reporting for an authorized agency.
    Exports(String),
}

/// Evidence from the DDJJ file lookup. Keep the original file and receipt.
#[derive(Clone, Copy, Eq, PartialEq)]
#[non_exhaustive]
#[must_use]
pub enum Filing {
    /// The lookup did not establish a transaction.
    Pending,
    /// The lookup contradicts the file or previously known transaction.
    Conflict,
    /// A matching file has a positive transaction number.
    Recorded {
        /// Transaction identifier returned by ARCA.
        transaction: i64,
        /// Submission time at the source if present. The example omits it.
        submitted: Option<PrimitiveDateTime>,
    },
}

impl std::fmt::Debug for Filing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Pending => "Pending",
            Self::Conflict => "Conflict",
            Self::Recorded { .. } => "Recorded([redacted])",
        })
    }
}

/// Match all four DDJJ lookup fields and any previously obtained transaction.
/// The MD5 is an opaque protocol field. Independently protect the original file.
///
/// # Errors
/// Rejects changed, revoked or unrelated grants, invalid saved keys, and
/// malformed response fields. A SOAP fault is never a successful lookup.
pub fn filing(
    original: &Grant<Profile>,
    current: Option<&Grant<Profile>>,
    query: &wsddjj::Consulta,
    receipt: Option<&wsddjj::UploadResponse>,
    response: &wsddjj::ConsultaResponse,
) -> Result<Filing, Error> {
    const MD5_HEX: usize = 32;
    let known_transaction = receipt.map(|r| r.return_value);
    if current != Some(original)
        || !matches!(&original.key.contract, Contract::Declaration(v) if !v.trim().is_empty())
        || query.contribuyente_cuit != numeric_cuit(&original.key.represented)?
    {
        return Err(Error::Transition);
    }
    if query.file_name.trim().is_empty()
        || query.formulario <= 0
        || query.md5.len() != MD5_HEX
        || !query.md5.bytes().all(|c| c.is_ascii_hexdigit())
        || known_transaction.is_some_and(|t| t <= 0)
    {
        return Err(Error::Invalid("consulta"));
    }
    let Some(row) = &response.return_value else {
        return Ok(Filing::Pending);
    };
    if row.file_name != query.file_name
        || row.formulario != query.formulario
        || row.contribuyente_cuit != query.contribuyente_cuit
        || row.md5 != query.md5
    {
        return Ok(Filing::Conflict);
    }
    let Some(transaction) = row.numero_transaccion else {
        return Ok(Filing::Pending);
    };
    if transaction <= 0 || known_transaction.is_some_and(|id| id != transaction) {
        return Ok(Filing::Conflict);
    }
    let submitted = row
        .fecha_hora_presentacion
        .as_deref()
        .map(|s| {
            PrimitiveDateTime::parse(
                s,
                format_description!("[year]-[month]-[day] [hour]:[minute]:[second]"),
            )
            .map_err(|_| Error::Invalid("fechaHoraPresentacion"))
        })
        .transpose()?;
    Ok(Filing::Recorded {
        transaction,
        submitted,
    })
}

/// One result per requested subject in input order. Preserve the original
/// response to display the legend and retain the security code privately.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
#[must_use]
pub enum Perception {
    /// No matching row. Never automatically issue a second call.
    Pending,
    /// A documented per-subject business rejection (manual §1.4.2).
    Rejected(i32),
    /// Authentication failure, unfamiliar code or incomplete evidence.
    Review,
    /// A complete legend valid for the specified day. Do not infer a rate.
    Valid {
        /// Code returned by the service, to be used with its full description.
        legend: i32,
        /// Last date reported by ARCA.
        through: Date,
    },
    /// The evidence falls outside the requested validity window.
    Stale,
}

fn day(raw: &str) -> Option<Date> {
    // The table specifies day-month-year. Error examples use ISO dates.
    if raw.len() != "DD-MM-YYYY".len() {
        return None;
    }
    Date::parse(raw, format_description!("[day]-[month]-[year]"))
        .or_else(|_| Date::parse(raw, format_description!("[year]-[month]-[day]")))
        .ok()
}

fn assess(row: &wsrgiva::ConstanciaType, as_of: Date) -> Perception {
    fn present(field: &Option<String>) -> bool {
        field.as_deref().is_some_and(|s| !s.trim().is_empty())
    }
    let Some(start) = day(&row.fecha_consulta) else {
        return Perception::Review;
    };
    if let Some(code) = row.codigo_error {
        return if matches!(code, 4001..=4003)
            && present(&row.descripcion_error)
            && row.codigo_leyenda.is_none()
            && row.descripcion_leyenda.is_none()
            && row.vigencia.is_none()
            && row.codigo_seguridad.is_none()
            && start <= as_of
        {
            Perception::Rejected(code)
        } else {
            Perception::Review
        };
    }
    let (Some(legend), Some(through)) = (row.codigo_leyenda, row.vigencia.as_deref().and_then(day))
    else {
        return Perception::Review;
    };
    if row.descripcion_error.is_some()
        || !present(&row.descripcion_leyenda)
        || !present(&row.codigo_seguridad)
        || !present(&row.descripcion_contribuyente)
        || through < start
        || legend <= 0
    {
        return Perception::Review;
    }
    if !(start..=through).contains(&as_of) {
        return Perception::Stale;
    }
    Perception::Valid { legend, through }
}

/// Correlate an existing WSRGIVA batch by CUIT, regardless of response order.
/// A successful lookup can trigger notifications. This function performs no I/O.
///
/// # Errors
/// Rejects stale grants, unreviewed schemas, repeated or unsolicited subjects,
/// unsupported goods and oversized or empty batches.
pub fn perceptions(
    original: &Grant<Profile>,
    current: Option<&Grant<Profile>>,
    request: &wsrgiva::ConsultarConstanciaPorLoteV2,
    response: &wsrgiva::ConsultarConstanciaPorLoteV2Response,
    as_of: Date,
) -> Result<Vec<Perception>, Error> {
    // WSRGIVA §§2.2 and 2.2.1.
    const LIMIT: usize = 100;
    const SUPPORTED_GOODS: u8 = 1;
    if current != Some(original)
        || !matches!(&original.key.contract, Contract::PerceptionV2(v) if !v.trim().is_empty())
    {
        return Err(Error::Transition);
    }
    let rows = &request.datos_transaccion_array.datos_transaccion;
    if !(1..=LIMIT).contains(&rows.len()) {
        return Err(Error::Invalid("datosTransaccion"));
    }
    let mut indices = BTreeMap::new();
    for (index, row) in rows.iter().enumerate() {
        if row.tipo_bienes_involucrados != SUPPORTED_GOODS {
            return Err(Error::Catalog("tipoBienesInvolucrados"));
        }
        if row.cuit_contribuyente.to_string().parse::<Cuit>().is_err()
            || indices.insert(row.cuit_contribuyente, index).is_some()
        {
            return Err(Error::Invalid("cuitContribuyente"));
        }
    }
    let mut result = vec![Perception::Pending; rows.len()];
    for row in &response.return_value.constancia {
        let index = indices
            .remove(&row.id_contribuyente)
            .ok_or(Error::Invalid("idContribuyente"))?;
        result[index] = assess(row, as_of);
    }
    Ok(result)
}
