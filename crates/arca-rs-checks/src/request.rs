use std::{collections::HashSet, fmt};

use arca_rs::{Client, Cuit, Nillable, services::wscdc};
use arca_rs_documents::{Authorization, Document, Recipient};
use time::{Date, macros::format_description};

use crate::{Error, Report, amount};

// WSCDC manual §2.2.4, request rules 1–10, 101 and 113–118.
const MAX_POINT: u32 = 99_998;
const MAX_VOUCHER_TYPE: u16 = 999;
const MAX_NUMBER: u32 = 99_999_999;
const EARLIEST_DATE: &str = "20130101";
const AUTH_DIGITS: usize = 14;
const CUIT: u16 = 80;
const CUIL: u16 = 86;
const CDI: u16 = 87;
const UNIDENTIFIED: u16 = 99;
const MAX_RECIPIENT_NUMBER: u128 = 99_999_999_999;
const RECIPIENT_THRESHOLD_CENTS: u64 = 1_000_000_000; // PES 10,000,000, strict greater-than.
const OPTIONAL_ID_LIMIT: usize = 4;
const OPTIONAL_VALUE_LIMIT: usize = 250;

/// Fields for a manual CAI check. Supply the printed values without rounding.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Voucher<'a> {
    /// Eleven-digit issuer CUIT.
    pub issuer_cuit: &'a str,
    /// Printed date in YYYYMMDD or YYYY-MM-DD form.
    pub issue_date: &'a str,
    /// Point of sale, from 1 through 99,998.
    pub point_of_sale: u32,
    /// Code from ComprobantesTipoConsultar.
    pub voucher_type: u16,
    /// Voucher number, from 1 through 99,999,999.
    pub voucher_number: u32,
    /// Original currency. The helper supports PES only.
    pub currency: &'a str,
    /// Unsigned monetary total with up to 13 whole and 2 fractional digits.
    pub amount: &'a str,
    /// Original fourteen authorization digits with leading zeros preserved.
    pub authorization_code: &'a str,
    /// Recipient type and number together when applicable.
    pub recipient: Option<Recipient>,
}

impl fmt::Debug for Voucher<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Voucher([redacted])")
    }
}

/// An immutable, validated WSCDC query. Keep it with its own response.
#[derive(Clone, Eq, PartialEq)]
pub struct Check {
    request: wscdc::ComprobanteConstatar,
    pub(crate) cents: u64,
}

impl fmt::Debug for Check {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Check([redacted])")
    }
}

impl Check {
    /// Prepare a CAE or CAEA check from a validated document.
    ///
    /// # Errors
    /// Rejects non-PES amounts and fields outside the narrower WSCDC rules.
    /// The original currency and rate are never silently converted.
    pub fn from_document(document: &Document) -> Result<Self, Error> {
        if document.data().currency != "PES" {
            return Err(Error::Invalid("currency"));
        }
        Self::from_original_currency(document)
    }

    /// Prepare a CAE or CAEA check using the original printed total.
    ///
    /// ARCA's public CAE and CAEA forms request the original currency amount.
    /// WSCDC has no currency or exchange-rate field. No conversion is applied.
    /// The non-PES interpretation has only been checked locally. Verify service
    /// acceptance independently before relying on this path.
    ///
    /// # Errors
    /// Applies the same limits as [`Self::from_document`]. For classes with
    /// a peso threshold a non-PES document requires an identified recipient.
    pub fn from_original_currency(document: &Document) -> Result<Self, Error> {
        let data = document.data();
        let mode = match data.authorization {
            Authorization::Cae(_) => "CAE",
            Authorization::Caea(_) => "CAEA",
        };
        Self::prepare(
            mode,
            Voucher {
                issuer_cuit: data.issuer_cuit,
                issue_date: data.issue_date,
                point_of_sale: data.point_of_sale,
                voucher_type: data.voucher_type,
                voucher_number: data.voucher_number,
                currency: data.currency,
                amount: data.amount,
                authorization_code: data.authorization.code(),
                recipient: data.recipient,
            },
        )
    }

    /// Prepare a manual check of an existing CAI without requesting a new code.
    ///
    /// # Errors
    /// Rejects invalid identifiers, dates, amounts, authorization or recipient
    /// fields. Live catalog eligibility remains a service decision.
    pub fn cai(voucher: Voucher<'_>) -> Result<Self, Error> {
        if voucher.currency != "PES" {
            return Err(Error::Invalid("currency"));
        }
        let issuer = voucher.issuer_cuit;
        if issuer.starts_with('0') || issuer.parse::<Cuit>().is_err() {
            return Err(Error::Invalid("CuitEmisor"));
        }
        if !(1..=MAX_VOUCHER_TYPE).contains(&voucher.voucher_type) {
            return Err(Error::Invalid("CbteTipo"));
        }
        if !(1..=MAX_NUMBER).contains(&voucher.voucher_number) {
            return Err(Error::Invalid("CbteNro"));
        }
        let code = voucher.authorization_code;
        if code.len() != AUTH_DIGITS
            || !code.bytes().all(|b| b.is_ascii_digit())
            || code.bytes().all(|b| b == b'0')
        {
            return Err(Error::Invalid("CodAutorizacion"));
        }
        if let Some(recipient) = voucher.recipient {
            if recipient.document_type > UNIDENTIFIED {
                return Err(Error::Invalid("DocTipoReceptor"));
            }
            if (recipient.document_type == UNIDENTIFIED) != (recipient.document_number == 0)
                || (matches!(recipient.document_type, CUIT | CUIL | CDI)
                    && recipient
                        .document_number
                        .to_string()
                        .parse::<Cuit>()
                        .is_err())
            {
                return Err(Error::Invalid("DocNroReceptor"));
            }
        }
        Self::prepare("CAI", voucher)
    }

    fn prepare(mode: &str, data: Voucher<'_>) -> Result<Self, Error> {
        if !(1..=MAX_POINT).contains(&data.point_of_sale) {
            return Err(Error::Invalid("PtoVta"));
        }
        let date = compact_date(data.issue_date)?;
        let cents = amount::parse(data.amount)?;
        validate_recipient(
            data.voucher_type,
            (data.currency == "PES").then_some(cents),
            data.recipient,
        )?;
        let cmp_req = wscdc::CmpDatos {
            cbte_modo: Some(mode.into()),
            cuit_emisor: data
                .issuer_cuit
                .parse()
                .map_err(|_| Error::Invalid("CuitEmisor"))?,
            pto_vta: i32::try_from(data.point_of_sale).map_err(|_| Error::Invalid("PtoVta"))?,
            cbte_tipo: data.voucher_type.into(),
            cbte_nro: data.voucher_number.into(),
            cbte_fch: Some(date),
            imp_total: amount::canonical(cents)
                .parse()
                .map_err(|_| Error::Invalid("ImpTotal"))?,
            cod_autorizacion: Some(data.authorization_code.into()),
            doc_tipo_receptor: data.recipient.map(|r| format!("{:02}", r.document_type)),
            doc_nro_receptor: data.recipient.map(|r| r.document_number.to_string()),
            opcionales: None,
        };
        Ok(Self {
            request: wscdc::ComprobanteConstatar {
                cmp_req: Some(cmp_req),
            },
            cents,
        })
    }

    /// Attach catalog-approved optional fields. Input order is preserved.
    ///
    /// # Errors
    /// Rejects empty arrays, missing or repeated IDs, empty values and fields
    /// longer than WSCDC allows. Verify availability with OpcionalesTipoConsultar.
    pub fn with_optionals(mut self, fields: Vec<wscdc::Opcional>) -> Result<Self, Error> {
        if fields.is_empty() {
            return Err(Error::Invalid("Opcionales"));
        }
        let mut seen = HashSet::new();
        for item in &fields {
            let id = item.id.as_deref().ok_or(Error::Invalid("Id"))?;
            if id.trim() != id
                || id.is_empty()
                || id.chars().any(char::is_control)
                || id.chars().count() > OPTIONAL_ID_LIMIT
                || !seen.insert(id)
            {
                return Err(Error::Invalid("Id"));
            }
            let value = item.valor.as_deref().ok_or(Error::Invalid("Valor"))?;
            if value.trim().is_empty()
                || value.chars().any(char::is_control)
                || value.chars().count() > OPTIONAL_VALUE_LIMIT
            {
                return Err(Error::Invalid("Valor"));
            }
        }
        self.request
            .cmp_req
            .as_mut()
            .ok_or(Error::Invalid("CmpReq"))?
            .opcionales = Some(wscdc::ArrayOfOpcional {
            opcional: fields.into_iter().map(Nillable::Value).collect(),
        });
        Ok(self)
    }

    /// Borrow the exact typed request without sending it.
    pub fn request(&self) -> &wscdc::ComprobanteConstatar {
        &self.request
    }

    /// Send one authenticated read in the caller's environment and reconcile it.
    ///
    /// # Errors
    /// Reports SDK failures or a missing response container. Always inspect
    /// [`Report::outcome`] on success, including observations and events.
    pub async fn execute(&self, client: &Client) -> Result<Report, Error> {
        self.resolve(client.execute(self.request()).await?)
    }
}

fn compact_date(raw: &str) -> Result<String, Error> {
    let compact = match raw.as_bytes() {
        [_, _, _, _, b'-', _, _, b'-', _, _] if raw.is_ascii() => raw.replace('-', ""),
        [_, _, _, _, _, _, _, _] => raw.to_owned(),
        _ => return Err(Error::Invalid("CbteFch")),
    };
    if compact.as_str() < EARLIEST_DATE
        || !compact.bytes().all(|b| b.is_ascii_digit())
        || Date::parse(&compact, format_description!("[year][month][day]")).is_err()
    {
        return Err(Error::Invalid("CbteFch"));
    }
    Ok(compact)
}

fn validate_recipient(
    kind: u16,
    pesos: Option<u64>,
    recipient: Option<Recipient>,
) -> Result<(), Error> {
    if recipient.is_some_and(|r| r.document_number > MAX_RECIPIENT_NUMBER) {
        return Err(Error::Invalid("DocNroReceptor"));
    }
    let document = recipient.map(|r| r.document_type);
    let valid = if CUIT_REQUIRED.contains(&kind) {
        document == Some(CUIT)
    } else if THRESHOLD_APPLIES.contains(&kind) {
        pesos.is_some_and(|cents| cents <= RECIPIENT_THRESHOLD_CENTS)
            || !matches!(document, None | Some(UNIDENTIFIED))
    } else if TOURISM.contains(&kind) {
        document.is_none_or(|code| TOURISM_IDS.contains(&code))
    } else {
        // Other families remain subject to the WSCDC catalog and server checks.
        true
    };
    if !valid {
        return Err(Error::Invalid("DocTipoReceptor"));
    }
    Ok(())
}

// WSCDC manual §2.2.4, rules 113–118. Family membership follows the
// Libro IVA Digital system tables, pp. 1–5, and the 2025 change to class A.
// These lists describe recipient rules, not eligibility for each voucher type.
const CUIT_REQUIRED: &[u16] = &[
    1, 2, 3, 4, 5, 17, 23, 24, 27, 34, 39, 45, 48, 50, 51, 52, 53, 54, 55, 56, 57, 58, 60, 63, 81,
    112, 115, 118, 119, 120, 157, 159, 161, 164, 166, 169, 171, 180, 183, 186, 190, 201, 202, 203,
    206, 207, 208, 211, 212, 213,
];
const THRESHOLD_APPLIES: &[u16] = &[
    6, 7, 8, 9, 10, 11, 12, 13, 15, 16, 18, 25, 26, 28, 29, 30, 31, 35, 36, 37, 38, 40, 41, 43, 44,
    46, 47, 49, 61, 64, 68, 82, 91, 109, 111, 113, 114, 116, 117, 158, 160, 162, 163, 165, 167,
    168, 170, 172, 182, 185, 188, 189, 191,
];
const TOURISM: &[u16] = &[195, 196, 197];
const TOURISM_IDS: &[u16] = &[CUIT, 91, 94, 96];
