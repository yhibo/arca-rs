//! SIRE C2005 numbered withholding validation and recovery queries.
//! Uses the published version 100 layout. The application supplies current
//! catalogs and persists the request and its scope before any submission.
use crate::{Comparison, Error, compare_unique};
use arca_rs::{Cuit, Decimal, services::sire};
use std::fmt;
use time::{Date, OffsetDateTime, format_description::well_known::Rfc3339, macros::date};

// ARCA, Manual para el desarrollador SOAP SIRE IVA, pp. 9–12.
const VERSION: i32 = 100;
const IVA: i32 = 216;
const FIRST: Date = date!(2019 - 12 - 01);
// The period in the lookup contract has the form 20YYMM.
const LAST: Date = date!(2099 - 12 - 31);
const CREDIT_NOTE: i32 = 3;
const ORIGINAL_REQUIRED: [i32; 3] = [CREDIT_NOTE, 19, 20];
// Number layouts in table 5.3, page 15.
const STANDARD: &[i32] = &[1, 2, CREDIT_NOTE, 4, 17, 18, 19, 20];
const FREE_FORM: &[i32] = &[5, 9, 11];
const PAYMENT_ORDER: i32 = 6;
const POINT_WIDTH: usize = 5;
const SEQUENCE_WIDTH: usize = 8;
const ORDER_LIMIT: usize = 12;
const NUMBER_LIMIT: usize = 16;
const CERTIFICATE_DIGITS: usize = 25;
const MAX_TRACE: usize = 36;
const MAX_REASON: usize = 30;
const MAX_WHOLE: usize = 11;
const MAX_FRACTION: usize = 2;

/// A caller-approved rule for one regime and voucher type. Retrieve the
/// combination from the relevant tables for the withholding date.
#[derive(Clone, Copy, Debug)]
pub struct Rule<'a> {
    /// Active IVA regime.
    pub regime: i32,
    /// Active voucher type with a required voucher number.
    pub voucher_type: i32,
    /// Allowed conditions for this regime. Use an empty slice for no condition.
    pub conditions: &'a [i32],
}

/// Locally reviewed withholding data. The application must independently
/// verify related certificates and applicable service catalogs.
#[derive(Clone)]
pub struct Withholding {
    certificate: sire::Certificado,
    date: Date,
    number: String,
}

impl fmt::Debug for Withholding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Withholding([redacted])")
    }
}

fn date_at_origin(value: &str, field: &'static str) -> Result<Date, Error> {
    // The manual prescribes a three-digit fractional part and a zone.
    let bytes = value.as_bytes();
    if bytes.get(19) != Some(&b'.') || !matches!(bytes.get(23), Some(b'+' | b'-' | b'Z')) {
        return Err(Error::Invalid(field));
    }
    OffsetDateTime::parse(value, &Rfc3339)
        .map(|d| d.date())
        .map_err(|_| Error::Invalid(field))
}

fn text(value: &str, max: usize) -> bool {
    !value.is_empty()
        && value.trim() == value
        && value.chars().count() <= max
        && !value.chars().any(char::is_control)
}

fn check_number(kind: i32, value: &str) -> Result<(), Error> {
    let valid = if STANDARD.contains(&kind) {
        value.split_once('-').is_some_and(|(point, sequence)| {
            point.len() == POINT_WIDTH
                && sequence.len() == SEQUENCE_WIDTH
                && point
                    .bytes()
                    .chain(sequence.bytes())
                    .all(|b| b.is_ascii_digit())
        })
    } else {
        let limit = if kind == PAYMENT_ORDER {
            ORDER_LIMIT
        } else if FREE_FORM.contains(&kind) {
            NUMBER_LIMIT
        } else {
            return Err(Error::Catalog("tipoComprobante"));
        };
        !value.is_empty()
            && value.len() <= limit
            && value.bytes().all(|b| b.is_ascii_alphanumeric())
    };
    if valid {
        Ok(())
    } else {
        Err(Error::Invalid("numeroComprobante"))
    }
}

fn amount(value: &Decimal) -> bool {
    let value = value.as_str();
    let (whole, fraction) = value.split_once('.').unwrap_or((value, ""));
    !whole.is_empty()
        && whole.len() <= MAX_WHOLE
        && fraction.len() <= MAX_FRACTION
        && whole
            .bytes()
            .chain(fraction.bytes())
            .all(|b| b.is_ascii_digit())
}

fn exclusion(value: &Decimal) -> bool {
    let raw = value.as_str();
    let (whole, fraction) = raw.split_once('.').unwrap_or((raw, ""));
    matches!(whole, "50" | "100")
        && fraction.len() <= MAX_FRACTION
        && fraction.bytes().all(|b| b == b'0')
}

impl Withholding {
    /// Validate a numbered voucher against an applicable rule.
    /// Dates use RFC 3339 with explicit offsets. The local calendar date
    /// encoded in each field is retained without conversion to UTC.
    ///
    /// # Errors
    /// Rejects unresolved catalog choices, inconsistent original-document
    /// references, invalid conditional fields and noncanonical amounts.
    pub fn new(c: sire::Certificado, rule: Rule<'_>) -> Result<Self, Error> {
        if c.version != VERSION || c.impuesto != IVA {
            return Err(Error::Invalid("version/impuesto"));
        }
        if !(1..=999).contains(&c.regimen) || c.regimen != rule.regime {
            return Err(Error::Catalog("regimen"));
        }
        if c.tipo_comprobante != rule.voucher_type {
            return Err(Error::Catalog("tipoComprobante"));
        }
        match c.condicion {
            None if rule.conditions.is_empty() => {}
            Some(n) if (1..=99).contains(&n) && rule.conditions.contains(&n) => {}
            _ => return Err(Error::Catalog("condicion")),
        }
        if c.codigo_trazabilidad
            .as_deref()
            .is_some_and(|v| !text(v, MAX_TRACE))
        {
            return Err(Error::Invalid("codigoTrazabilidad"));
        }
        if c.motivo_anulacion.is_some()
            || [&c.coe, &c.coe_original, &c.cae]
                .into_iter()
                .flatten()
                .any(|v| !v.trim().is_empty())
        {
            return Err(Error::Invalid("original"));
        }
        match (c.tipo_comprobante, c.motivo_emision_nota_credito.as_deref()) {
            (CREDIT_NOTE, Some(v)) if text(v, MAX_REASON) => {}
            (kind, None) if kind != CREDIT_NOTE => {}
            _ => return Err(Error::Invalid("motivoEmisionNotaCredito")),
        }
        c.cuit_retenido
            .to_string()
            .parse::<Cuit>()
            .map_err(|_| Error::Invalid("cuitRetenido"))?;
        let date = date_at_origin(&c.fecha_retencion, "fechaRetencion")?;
        let issued = date_at_origin(&c.fecha_comprobante, "fechaComprobante")?;
        if !(FIRST..=LAST).contains(&date)
            || issued > date
            || (ORIGINAL_REQUIRED.contains(&c.tipo_comprobante) && issued != date)
        {
            return Err(Error::Invalid("fechaRetencion"));
        }
        match (
            ORIGINAL_REQUIRED.contains(&c.tipo_comprobante),
            c.numero_certificado_original.as_deref(),
            c.fecha_retencion_certificado_original.as_deref(),
            c.importe_certificado_original.as_ref(),
        ) {
            (false, None, None, None) => {}
            (true, Some(n), Some(d), Some(a))
                if by_certificate(n).is_ok()
                    && date_at_origin(d, "fechaRetencionCertificadoOriginal")? <= date
                    && amount(a) => {}
            _ => return Err(Error::Invalid("original")),
        }
        if ![
            &c.importe_retencion,
            &c.importe_base_calculo,
            &c.importe_comprobante,
        ]
        .into_iter()
        .all(amount)
        {
            return Err(Error::Invalid("importe"));
        }
        match (c.imposibilidad_retencion, c.motivo_no_retencion.as_deref()) {
            (false, None) => {}
            (true, Some(v)) if text(v, MAX_REASON) => {}
            _ => return Err(Error::Invalid("motivoNoRetencion")),
        }
        match (
            c.regimen_exclusion,
            c.porcentaje_exclusion.as_ref(),
            c.fecha_publicacion.as_deref(),
        ) {
            (false, None, None) => {}
            (true, Some(p), Some(d))
                if exclusion(p) && date_at_origin(d, "fechaPublicacion")? <= date => {}
            _ => return Err(Error::Invalid("regimenExclusion")),
        }
        let number = c
            .numero_comprobante
            .as_deref()
            .ok_or(Error::Invalid("numeroComprobante"))?;
        check_number(c.tipo_comprobante, number)?;
        let number = number.to_owned();
        Ok(Self {
            certificate: c,
            date,
            number,
        })
    }

    /// Borrow the complete input to persist or inspect before submission.
    pub fn certificate(&self) -> &sire::Certificado {
        &self.certificate
    }

    /// Prepare a read using the withholding period and original voucher number.
    pub fn by_voucher(&self) -> sire::ConsultarCertificadoPorComprobante {
        sire::ConsultarCertificadoPorComprobante {
            periodo: format!("{:04}{:02}", self.date.year(), u8::from(self.date.month())),
            tipo_comprobante: self.certificate.tipo_comprobante,
            numero_comprobante: self.number.clone(),
        }
    }

    /// Compare all original fields and require exactly one candidate.
    pub fn compare(&self, candidates: &[sire::Certificado]) -> Comparison {
        compare_unique(&self.certificate, candidates)
    }

    /// Check the issue receipt against the actual by-number query and its
    /// complete result. The response rows themselves do not echo that number.
    ///
    /// # Errors
    /// Rejects malformed or mismatched receipts and missing security codes.
    pub fn reconcile_issue(
        &self,
        receipt: &sire::EmitirResponse,
        query: &sire::ConsultarCertificadoPorNumero,
        response: &sire::ConsultarCertificadoPorNumeroResponse,
    ) -> Result<Comparison, Error> {
        if issue_lookup(receipt)?.numero_certificado != query.numero_certificado {
            return Err(Error::Invalid("numeroCertificado"));
        }
        Ok(self.compare(&response.certificados))
    }

    /// Consume the reviewed data to prepare the typed request without I/O.
    pub fn into_request(self) -> sire::Emitir {
        sire::Emitir {
            certificado: self.certificate,
        }
    }
}

/// Prepare the follow-up read for an issue receipt. Keep the security code private.
///
/// # Errors
/// Rejects incomplete acknowledgements or invalid certificate identifiers.
pub fn issue_lookup(
    receipt: &sire::EmitirResponse,
) -> Result<sire::ConsultarCertificadoPorNumero, Error> {
    if receipt.codigo_seguridad.trim().is_empty() {
        return Err(Error::Invalid("codigoSeguridad"));
    }
    by_certificate(&receipt.certificado_nro)
}

/// Prepare a read of the *cancelling* certificate (SIRE §3, p. 13).
/// Its number must come from the cancellation receipt. Verify the original
/// and the relationship independently before closing the operation.
///
/// # Errors
/// Rejects incomplete acknowledgements or invalid certificate identifiers.
pub fn cancellation_lookup(
    receipt: &sire::AnularResponse,
) -> Result<sire::ConsultarCertificadoPorNumero, Error> {
    if receipt.codigo_seguridad.trim().is_empty() {
        return Err(Error::Invalid("codigoSeguridad"));
    }
    by_certificate(&receipt.certificado_nro)
}

/// Prepare a read by the issued certificate number, retaining leading zeros.
///
/// # Errors
/// Requires exactly 25 digits and rejects an all-zero placeholder.
pub fn by_certificate(number: &str) -> Result<sire::ConsultarCertificadoPorNumero, Error> {
    if number.len() != CERTIFICATE_DIGITS
        || !number.bytes().all(|b| b.is_ascii_digit())
        || number.bytes().all(|b| b == b'0')
    {
        return Err(Error::Invalid("numeroCertificado"));
    }
    Ok(sire::ConsultarCertificadoPorNumero {
        numero_certificado: number.to_owned(),
    })
}

/// Prepare a cancellation only after reconciling the original certificate.
/// The application must separately verify the actor, current state and grant.
///
/// # Errors
/// Rejects an unknown reason or invalid certificate number.
pub fn cancellation(number: &str, reason: i32, allowed: &[i32]) -> Result<sire::Anular, Error> {
    if !(1..=9).contains(&reason) || !allowed.contains(&reason) {
        return Err(Error::Catalog("motivoAnulacion"));
    }
    Ok(sire::Anular {
        certificado_anulacion: sire::CertificadoAnulacion {
            version: VERSION,
            impuesto: IVA,
            numero_certificado: by_certificate(number)?.numero_certificado,
            codigo_trazabilidad: None,
            motivo_anulacion: reason,
        },
    })
}
