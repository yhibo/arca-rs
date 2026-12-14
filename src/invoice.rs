//! A single domestic **Factura C** for goods, payable in pesos, to a final
//! consumer. Use [`InvoiceC::products`] for a DNI or [`InvoiceC::products_for`]
//! with a [`Buyer`] for explicit identification. [`Buyer::unidentified`] is
//! for homologación. With `production`, `Buyer::unidentified_for` supports
//! a separately checked exception for one date and amount.
//! For other regimes use [`crate::services::wsfev1`].
//!
//! Allocate the number under an application lock per environment, issuer,
//! point of sale and invoice type. Save the intended invoice before sending.
//! ARCA's last-authorized-number query does not reserve the next number.
//! On timeout, cancellation or a process crash, use [`InvoiceC::reconcile`]
//! with the same data and issuer. Never treat an unsuccessful lookup as
//! permission to submit another invoice.
//!
//! ```no_run
//! use arca_rs::{Client, Error, invoice::{Authorization, InvoiceC, Pesos, Reconciliation}};
//!
//! async fn submit(client: &Client, issue_date: &str, reserved_number: u32)
//!     -> Result<Authorization, Error>
//! {
//!     let total = Pesos::from_centavos(12_345)?;
//!     let mut invoice = InvoiceC::products(
//!         client, 1, reserved_number, 12_345_678, issue_date, total,
//!     )?;
//!     match invoice.authorize().await {
//!         Err(e @ Error::Uncertain { .. }) => match invoice.reconcile().await {
//!             Ok(Reconciliation::Confirmed(receipt)) => Ok(Authorization::Approved(receipt)),
//!             _ => Err(e), // Keep pending. A failed read does not settle the write.
//!         },
//!         outcome => outcome, // Preserve rejections, warnings and other errors.
//!     }
//! }
//! ```

#[cfg(feature = "documents")]
mod documents;

use std::fmt;

use time::{
    Date, OffsetDateTime, PrimitiveDateTime, UtcOffset,
    macros::{format_description, offset},
};
use zeroize::Zeroize;

use crate::{
    Client, Cuit, Decimal, Environment, Error, InvalidValue, Nillable,
    domain::{CENTAVOS_PER_PESO, valid_tax_number},
    services::wsfev1 as fe,
};

// WSFE codes used both to request a Factura C and to verify the reply.
const FACTURA_C: i32 = 11;
const GOODS: i32 = 1;
const CUIT: i32 = 80;
const CUIL: i32 = 86;
const CDI: i32 = 87;
const DNI: i32 = 96;
const UNIDENTIFIED: i32 = 99;
const CONSUMER: i32 = 5;
const PESO_CODE: &str = "PES";
const APPROVED: &str = "A";
const REJECTED: &str = "R";

const MAX_TOTAL_CENTAVOS: u64 = 999_999_999_999_999;
const MAX_POINT_OF_SALE: u32 = 99_998;
const MAX_INVOICE_NUMBER: u32 = 99_999_999;
const MAX_BUYER_DNI: u32 = 99_999_999;
const CAE_DIGITS: usize = 14;
const DATE_DIGITS: usize = 8;
const TIMESTAMP_DIGITS: usize = 14;
const ARGENTINA_OFFSET: UtcOffset = offset!(-3);
const MAX_ISSUE_DATE_DIFFERENCE_DAYS: i64 = 5; // WSFE rule 10016 for goods.

/// Identification of a final consumer for [`InvoiceC::products_for`].
///
/// The application decides when identification is required. Persist the
/// selected document type and number with the invoice for reconciliation.
#[derive(Clone, PartialEq, Eq)]
pub struct Buyer {
    document_type: i32,
    document_number: i64,
    // An unrestricted 99/0 remains confined to homologation. Only the
    // explicitly dated constructor can attach a production exception.
    unidentified_sale: Option<(Date, Pesos)>,
}

impl Buyer {
    /// Identify a final consumer by DNI (WSFE type 96).
    ///
    /// # Errors
    /// Rejects numbers outside 1–99,999,999.
    pub fn dni(number: u32) -> Result<Self, InvalidValue> {
        if !(1..=MAX_BUYER_DNI).contains(&number) {
            return Err(InvalidValue::Field("DocNro"));
        }
        Ok(Self {
            document_type: DNI,
            document_number: number.into(),
            unidentified_sale: None,
        })
    }

    /// Identify a final consumer by a checksum-validated CUIT (WSFE type 80).
    ///
    /// # Errors
    /// Rejects a leading zero because the numeric WSFE field would lose it.
    pub fn cuit(cuit: &Cuit) -> Result<Self, InvalidValue> {
        Self::tax_document(CUIT, cuit.as_str())
    }

    /// Identify a final consumer by CUIL (WSFE type 86).
    ///
    /// # Errors
    /// Requires eleven digits with a valid checksum and no leading zero.
    pub fn cuil(digits: &str) -> Result<Self, InvalidValue> {
        Self::parse_tax_document(CUIL, digits)
    }

    /// Identify a final consumer by CDI (WSFE type 87).
    ///
    /// # Errors
    /// Requires eleven digits with a valid checksum and no leading zero.
    pub fn cdi(digits: &str) -> Result<Self, InvalidValue> {
        Self::parse_tax_document(CDI, digits)
    }

    fn parse_tax_document(kind: i32, digits: &str) -> Result<Self, InvalidValue> {
        if !valid_tax_number(digits) {
            return Err(InvalidValue::Field("DocNro"));
        }
        Self::tax_document(kind, digits)
    }

    fn tax_document(kind: i32, digits: &str) -> Result<Self, InvalidValue> {
        if digits.starts_with('0') {
            return Err(InvalidValue::Field("DocNro"));
        }
        Ok(Self {
            document_type: kind,
            document_number: digits.parse().map_err(|_| InvalidValue::Field("DocNro"))?,
            unidentified_sale: None,
        })
    }

    /// Select an unidentified consumer (WSFE type 99, number 0).
    /// [`InvoiceC::products_for`] accepts this only in homologación.
    #[must_use]
    pub fn unidentified() -> Self {
        Self {
            document_type: UNIDENTIFIED,
            document_number: 0,
            unidentified_sale: None,
        }
    }

    /// Select 99/0 for a specific goods sale after verifying that identification
    /// is unnecessary. Available with `production`.
    ///
    /// Calling this asserts that the customer did not request CUIT for an
    /// income-tax deduction and no other identification rule applies. Use the
    /// **whole transaction** amount. The caller must check current requirements
    /// and include the consumer legend on the printed invoice.
    ///
    /// [RG 5866/2026, arts. 1(f) and 4](https://www.boletinoficial.gob.ar/detalleAviso/primera/343656/20260629)
    /// sets the general threshold at ARS 10,000,000 from July 1, 2026.
    /// [`InvoiceC::products_for`] checks that the date and amount still match.
    ///
    /// # Errors
    /// Rejects an invalid `YYYYMMDD` date, a date before this rule took effect,
    /// or a total at or above the threshold.
    #[cfg(feature = "production")]
    pub fn unidentified_for(issue_date: &str, total: Pesos) -> Result<Self, InvalidValue> {
        const EFFECTIVE: Date = time::macros::date!(2026 - 07 - 01);
        const IDENTIFICATION_THRESHOLD: u64 = 10_000_000 * CENTAVOS_PER_PESO;
        let issued = date(issue_date)
            .filter(|day| *day >= EFFECTIVE)
            .ok_or(InvalidValue::Field("CbteFch"))?;
        if total.centavos() >= IDENTIFICATION_THRESHOLD {
            return Err(InvalidValue::Field("DocNro"));
        }
        let mut buyer = Self::unidentified();
        buyer.unidentified_sale = Some((issued, total));
        Ok(buyer)
    }

    /// The WSFE `DocTipo` code.
    pub fn document_type(&self) -> i32 {
        self.document_type
    }

    /// The unmasked WSFE `DocNro`. Treat this value as sensitive.
    pub fn document_number(&self) -> i64 {
        self.document_number
    }

    /// The WSFE `CondicionIVAReceptorId` for a final consumer.
    pub fn vat_condition(&self) -> i32 {
        CONSUMER
    }
}

impl Drop for Buyer {
    fn drop(&mut self) {
        self.document_number.zeroize();
    }
}

/// Positive ARS total with a maximum of 13 integer digits and two decimal places.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Pesos(u64);

impl Pesos {
    /// Constructs an exact amount. For example, 12345 represents ARS 123.45.
    ///
    /// # Errors
    /// Rejects zero or an amount outside this workflow's 13+2 digit range.
    pub fn from_centavos(value: u64) -> Result<Self, InvalidValue> {
        if !(1..=MAX_TOTAL_CENTAVOS).contains(&value) {
            return Err(InvalidValue::Field("ImpTotal"));
        }
        Ok(Self(value))
    }

    /// The full amount as an integer number of centavos.
    pub fn centavos(self) -> u64 {
        self.0
    }
}

// The WSDL uses double. Compare decimal values exactly, including exponent
// notation and non-significant zeros, without ever rounding fractional cents.
fn centavos(amount: &Decimal) -> Option<u64> {
    let s = amount.as_str();
    let (mantissa, exponent) = match s.split_once(['e', 'E']) {
        Some((m, e)) => (m, e.parse::<i32>().ok()?),
        None => (s, 0),
    };
    let unsigned = mantissa.trim_start_matches(['-', '+']);
    let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
    let fraction = fraction.trim_end_matches('0');
    // Strip any remaining integral zeros before accumulating the coefficient.
    // A valid reply can use a long coefficient with a compensating exponent.
    let significant = if fraction.is_empty() {
        whole.trim_end_matches('0')
    } else {
        whole
    };
    let value = significant
        .bytes()
        .chain(fraction.bytes())
        .try_fold(0_u64, |v, digit| {
            v.checked_mul(10)?.checked_add(u64::from(digit - b'0'))
        })?;
    if value == 0 {
        return Some(0);
    }
    if mantissa.starts_with('-') {
        return None;
    }
    let decimal_places = i64::from(CENTAVOS_PER_PESO.ilog10());
    let shift = i64::from(exponent)
        + decimal_places
        + i64::try_from(whole.len() - significant.len()).ok()?
        - i64::try_from(fraction.len()).ok()?;
    // A negative shift after trimming means there is a nonzero sub-cent digit.
    value.checked_mul(10_u64.checked_pow(u32::try_from(shift).ok()?)?)
}

fn date(text: &str) -> Option<Date> {
    if text.len() != DATE_DIGITS || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Date::parse(text, format_description!("[year][month][day]"))
        .ok()
        .filter(|d| d.year() > 0)
}

fn valid_processing_time(value: Option<&str>) -> bool {
    // The v4.8 examples use both YYYYMMDD and YYYYMMDDhhmmss.
    value.is_some_and(|text| {
        date(text).is_some()
            || (text.len() == TIMESTAMP_DIGITS
                && text.bytes().all(|b| b.is_ascii_digit())
                && PrimitiveDateTime::parse(
                    text,
                    format_description!("[year][month][day][hour][minute][second]"),
                )
                .is_ok_and(|v| v.year() > 0))
    })
}

/// A business error, observation or service event. Treat text as untrusted
/// and potentially sensitive. Prefer the numeric code for application logic.
#[derive(Clone, PartialEq, Eq)]
pub struct Notice {
    /// Code assigned by ARCA.
    pub code: i32,
    /// Original text, when supplied by ARCA.
    pub message: Option<String>,
}

/// Service messages grouped by origin. Approved invoices may have observations.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Notices {
    /// Request-level business errors.
    pub errors: Vec<Notice>,
    /// Invoice-specific messages such as non-blocking warnings.
    pub observations: Vec<Notice>,
    /// Service maintenance or informational events.
    pub events: Vec<Notice>,
}

fn messages<T>(
    items: Vec<Nillable<T>>,
    convert: impl Fn(T) -> Notice,
) -> Result<Vec<Notice>, Error> {
    items
        .into_iter()
        .map(|item| match item {
            Nillable::Value(v) => Ok(convert(v)),
            Nillable::Nil => Err(Error::Malformed("WSFE notice")),
        })
        .collect()
}

impl Notices {
    fn collect(
        errors: Option<fe::ArrayOfErr>,
        observations: Option<fe::ArrayOfObs>,
        events: Option<fe::ArrayOfEvt>,
    ) -> Result<Self, Error> {
        Ok(Self {
            errors: messages(errors.map(|a| a.err).unwrap_or_default(), |v| Notice {
                code: v.code,
                message: v.msg,
            })?,
            observations: messages(observations.map(|a| a.obs).unwrap_or_default(), |v| {
                Notice {
                    code: v.code,
                    message: v.msg,
                }
            })?,
            events: messages(events.map(|a| a.evt).unwrap_or_default(), |v| Notice {
                code: v.code,
                message: v.msg,
            })?,
        })
    }
}

/// A validated 14-digit CAE with its expiration date and any non-blocking messages.
#[derive(Clone, PartialEq, Eq)]
pub struct Receipt {
    #[cfg(feature = "documents")]
    document: Result<Box<arca_rs_documents::Document>, arca_rs_documents::Error>,
    cae: String,
    expires: String,
    /// Observations and events received with this approval.
    pub notices: Notices,
}

impl Receipt {
    /// The original 14 digits, preserving any leading zeros.
    pub fn cae(&self) -> &str {
        &self.cae
    }

    /// The validated expiration date in YYYYMMDD format.
    pub fn expires_on(&self) -> &str {
        &self.expires
    }
}

/// Terminal answer to one CAE submission. Check the variant before recording success.
#[derive(Debug, PartialEq, Eq)]
#[must_use]
pub enum Authorization {
    /// ARCA approved the exact invoice and supplied a usable CAE.
    Approved(Receipt),
    /// ARCA explicitly rejected the submission.
    Rejected(Notices),
}

/// Result of a read-only lookup. Only `Confirmed` establishes an approval.
#[derive(Debug, PartialEq, Eq)]
#[must_use]
pub enum Reconciliation {
    /// The retrieved record matches the intended invoice.
    Confirmed(Receipt),
    /// A record exists but differs from the intended invoice. Investigate manually.
    Conflict(Notices),
    /// No matching approval was established. Keep the write pending.
    Unresolved(Notices),
}

/// One non-cloneable invoice attempt bound to a client's identity and environment.
///
/// This guard is local to the value. It does not replace durable application
/// coordination of invoice numbers across callers or restarts.
pub struct InvoiceC {
    client: Client,
    point: i32,
    number: i64,
    buyer: Buyer,
    issued: Date,
    total: Pesos,
    read_only: bool,
}

macro_rules! redacted {
    ($($ty:ty),+) => {$(
        impl fmt::Debug for $ty {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(concat!(stringify!($ty), "([redacted])"))
            }
        }
    )+};
}
redacted!(Pesos, Buyer, Notice, Receipt, InvoiceC);

impl InvoiceC {
    /// Prepare an invoice for goods without additional taxes or special regimes.
    /// The issue date uses YYYYMMDD. Historical dates allow recovery after restarts.
    /// The buyer's VAT category is final consumer (code 5).
    ///
    /// # Errors
    /// Requires a configured issuer, point of sale 1–99,998, invoice number
    /// and DNI 1–99,999,999, and a valid calendar date. Registration, eligibility,
    /// sequencing and the official identifier registry are checked by ARCA.
    pub fn products(
        client: &Client,
        point_of_sale: u32,
        number: u32,
        buyer_dni: u32,
        issue_date: &str,
        total: Pesos,
    ) -> Result<Self, Error> {
        Self::prepare(
            client,
            point_of_sale,
            number,
            Buyer::dni(buyer_dni),
            issue_date,
            total,
        )
    }

    /// Prepare a goods invoice for a final consumer with the supplied identification.
    ///
    /// The application must check whether the chosen identification is allowed
    /// for the entire transaction. With `production`, an unidentified buyer
    /// must be constructed with `Buyer::unidentified_for` for this sale.
    ///
    /// ```no_run
    /// # use arca_rs::{Client, Cuit, Error, invoice::{Buyer, InvoiceC, Pesos}};
    /// # fn prepare(client: &Client, number: u32, date: &str, total: Pesos, cuit: &Cuit)
    /// #     -> Result<InvoiceC, Error> {
    /// let buyer = Buyer::cuit(cuit)?;
    /// InvoiceC::products_for(client, 1, number, buyer, date, total)
    /// # }
    /// ```
    ///
    /// # Errors
    /// Uses the same issuer, point of sale, invoice number and YYYYMMDD date
    /// checks as [`Self::products`]. Rejects [`Buyer::unidentified`] outside
    /// homologación before any network activity.
    pub fn products_for(
        client: &Client,
        point_of_sale: u32,
        number: u32,
        buyer: Buyer,
        issue_date: &str,
        total: Pesos,
    ) -> Result<Self, Error> {
        Self::prepare(client, point_of_sale, number, Ok(buyer), issue_date, total)
    }

    // Keep the original validation order for callers of products.
    fn prepare(
        client: &Client,
        point_of_sale: u32,
        number: u32,
        buyer: Result<Buyer, InvalidValue>,
        issue_date: &str,
        total: Pesos,
    ) -> Result<Self, Error> {
        if !(1..=MAX_POINT_OF_SALE).contains(&point_of_sale) {
            return Err(InvalidValue::Field("PtoVta").into());
        }
        if !(1..=MAX_INVOICE_NUMBER).contains(&number) {
            return Err(InvalidValue::Field("CbteDesde").into());
        }
        let buyer = buyer?;
        let issued = date(issue_date).ok_or(InvalidValue::Field("CbteFch"))?;
        if let Some(sale) = buyer.unidentified_sale {
            if sale != (issued, total) {
                return Err(Error::Configuration(
                    "unidentified sale date or total changed",
                ));
            }
        } else if buyer.document_type == UNIDENTIFIED
            && client.environment() != Environment::Homologation
        {
            return Err(Error::Configuration(
                "unidentified buyers require homologation",
            ));
        }
        if client.represented_cuit().is_none() {
            return Err(Error::Configuration("set a client identity"));
        }
        Ok(Self {
            client: client.clone(),
            point: i32::try_from(point_of_sale).map_err(|_| InvalidValue::Field("PtoVta"))?,
            number: number.into(),
            buyer,
            issued,
            total,
            read_only: false,
        })
    }

    /// Submit once. A started request consumes this instance's write opportunity,
    /// including when the future is cancelled. No automatic retries occur.
    ///
    /// # Errors
    /// Rejects an issue date outside the current Argentine month or more than
    /// five days from today (WSFE rule 10016). Authentication and transport
    /// errors follow [`Client::execute`]. If the outcome is [`Error::Uncertain`],
    /// [reconcile](Self::reconcile) before taking any other action.
    pub async fn authorize(&mut self) -> Result<Authorization, Error> {
        if self.read_only {
            return Err(Error::Configuration(
                "invoice is read-only, reconcile the existing attempt",
            ));
        }
        let today = OffsetDateTime::now_utc().to_offset(ARGENTINA_OFFSET).date();
        let request = self.request(today)?;
        self.read_only = true;
        let response = self.client.execute(&request).await?;
        self.authorization(response)
    }

    /// Query by issuer, type, point of sale and invoice number, without a write.
    /// The first lookup also disables authorization on this instance. On a
    /// fresh process reconstruct the original invoice with the original client
    /// identity and environment, then call this directly.
    ///
    /// # Errors
    /// Returns transport, authentication or malformed-response errors.
    /// A failed lookup never proves that resubmission is safe.
    pub async fn reconcile(&mut self) -> Result<Reconciliation, Error> {
        self.read_only = true;
        let request = fe::FeCompConsultar {
            fe_comp_cons_req: Some(fe::FeCompConsultaReq {
                cbte_tipo: FACTURA_C,
                cbte_nro: self.number,
                pto_vta: self.point,
            }),
        };
        self.reconciliation(self.client.execute(&request).await?)
    }

    fn request(&self, today: Date) -> Result<fe::FeCaeSolicitar, Error> {
        if (today - self.issued).whole_days().abs() > MAX_ISSUE_DATE_DIFFERENCE_DAYS
            || today.month() != self.issued.month()
        {
            return Err(InvalidValue::Field("CbteFch").into());
        }
        let cents = self.total.centavos();
        let total: Decimal = format!(
            "{}.{:02}",
            cents / CENTAVOS_PER_PESO,
            cents % CENTAVOS_PER_PESO
        )
        .parse()?;
        let issued = self
            .issued
            .format(format_description!("[year][month][day]"))
            .map_err(|_| InvalidValue::Field("CbteFch"))?;
        let item = fe::FeCaeDetRequest {
            concepto: GOODS,
            doc_tipo: self.buyer.document_type(),
            doc_nro: self.buyer.document_number(),
            cbte_desde: self.number,
            cbte_hasta: self.number,
            cbte_fch: Some(issued),
            imp_total: total.clone(),
            imp_neto: total,
            imp_tot_conc: 0.into(),
            imp_op_ex: 0.into(),
            imp_trib: 0.into(),
            imp_iva: 0.into(),
            mon_id: Some(PESO_CODE.into()),
            mon_cotiz: Some(1.into()),
            condicion_iva_receptor_id: Some(self.buyer.vat_condition()),
            fch_serv_desde: None,
            fch_serv_hasta: None,
            fch_vto_pago: None,
            can_mis_mon_ext: None,
            cbtes_asoc: None,
            tributos: None,
            iva: None,
            opcionales: None,
            compradores: None,
            periodo_asoc: None,
            actividades: None,
        };
        Ok(fe::FeCaeSolicitar {
            fe_cae_req: Some(fe::FeCaeRequest {
                fe_cab_req: Some(fe::FeCaeCabRequest {
                    cant_reg: 1,
                    pto_vta: self.point,
                    cbte_tipo: FACTURA_C,
                }),
                fe_det_req: Some(fe::ArrayOfFecaeDetRequest {
                    fe_cae_det_request: vec![item.into()],
                }),
            }),
        })
    }

    fn matches(
        &self,
        concept: i32,
        doc: i32,
        buyer: i64,
        from: i64,
        through: i64,
        issued: Option<&str>,
    ) -> bool {
        concept == GOODS
            && doc == self.buyer.document_type()
            && buyer == self.buyer.document_number()
            && from == self.number
            && through == self.number
            && issued.and_then(date) == Some(self.issued)
    }

    fn receipt(
        &self,
        code: Option<String>,
        expiration: Option<String>,
        processed: Option<&str>,
        notices: Notices,
    ) -> Result<Receipt, Error> {
        let cae = code
            .filter(|s| {
                s.len() == CAE_DIGITS
                    && s.bytes().all(|b| b.is_ascii_digit())
                    && s.bytes().any(|b| b != b'0')
            })
            .ok_or(Error::Malformed("CAE"))?;
        let expires = expiration
            .filter(|s| date(s).is_some_and(|d| d >= self.issued))
            .ok_or(Error::Malformed("CAEFchVto"))?;
        if !valid_processing_time(processed) {
            return Err(Error::Malformed("FchProceso"));
        }
        Ok(Receipt {
            #[cfg(feature = "documents")]
            document: self.document(&cae),
            cae,
            expires,
            notices,
        })
    }

    fn authorization(&self, response: fe::FeCaeSolicitarResponse) -> Result<Authorization, Error> {
        self.classify(response).map_err(|source| Error::Uncertain {
            operation: "FECAESolicitar",
            source: Box::new(source),
        })
    }

    fn classify(&self, response: fe::FeCaeSolicitarResponse) -> Result<Authorization, Error> {
        let r = response
            .fe_cae_solicitar_result
            .ok_or(Error::Malformed("FECAESolicitarResult"))?;
        let header = r.fe_cab_resp.ok_or(Error::Malformed("FeCabResp"))?;
        let issuer = self
            .client
            .represented_cuit()
            .and_then(|id| id.as_str().parse::<i64>().ok());
        if Some(header.cuit) != issuer
            || header.pto_vta != self.point
            || header.cbte_tipo != FACTURA_C
            || header.cant_reg != 1
        {
            return Err(Error::Malformed("FeCabResp"));
        }
        let status = header.resultado.as_deref();
        let mut details = r
            .fe_det_resp
            .map(|items| items.fe_cae_det_response)
            .unwrap_or_default();
        if details.is_empty() && status == Some(REJECTED) {
            let notices = Notices::collect(r.errors, None, r.events)?;
            if !notices.errors.is_empty() {
                return Ok(Authorization::Rejected(notices));
            }
        } else if details.len() == 1
            && let Some(Nillable::Value(item)) = details.pop()
        {
            if !self.matches(
                item.concepto,
                item.doc_tipo,
                item.doc_nro,
                item.cbte_desde,
                item.cbte_hasta,
                item.cbte_fch.as_deref(),
            ) || status != item.resultado.as_deref()
            {
                return Err(Error::Malformed("FECAEDetResponse"));
            }
            let notices = Notices::collect(r.errors, item.observaciones, r.events)?;
            match status {
                Some(APPROVED) if notices.errors.is_empty() => {
                    return Ok(Authorization::Approved(self.receipt(
                        item.cae,
                        item.cae_fch_vto,
                        header.fch_proceso.as_deref(),
                        notices,
                    )?));
                }
                Some(REJECTED)
                    if item.cae.as_deref().is_none_or(str::is_empty)
                        && item.cae_fch_vto.as_deref().is_none_or(str::is_empty) =>
                {
                    return Ok(Authorization::Rejected(notices));
                }
                _ => {}
            }
        }
        Err(Error::Malformed("FECAESolicitar outcome"))
    }

    fn reconciliation(
        &self,
        response: fe::FeCompConsultarResponse,
    ) -> Result<Reconciliation, Error> {
        let r = response
            .fe_comp_consultar_result
            .ok_or(Error::Malformed("FECompConsultarResult"))?;
        let Some(item) = r.result_get else {
            return Ok(Reconciliation::Unresolved(Notices::collect(
                r.errors, None, r.events,
            )?));
        };
        let notices = Notices::collect(r.errors, item.observaciones, r.events)?;
        if !notices.errors.is_empty() || item.resultado.as_deref() != Some(APPROVED) {
            return Ok(Reconciliation::Unresolved(notices));
        }
        if !self.matches(
            item.concepto,
            item.doc_tipo,
            item.doc_nro,
            item.cbte_desde,
            item.cbte_hasta,
            item.cbte_fch.as_deref(),
        ) || item.cbte_tipo != FACTURA_C
            || item.pto_vta != self.point
            || item.emision_tipo.as_deref() != Some("CAE")
            || item.condicion_iva_receptor_id != Some(self.buyer.vat_condition())
            || item.mon_id.as_deref() != Some(PESO_CODE)
            || item.mon_cotiz.as_ref().and_then(centavos) != Some(CENTAVOS_PER_PESO)
            || centavos(&item.imp_total) != Some(self.total.0)
            || centavos(&item.imp_neto) != Some(self.total.0)
            || [
                &item.imp_iva,
                &item.imp_trib,
                &item.imp_tot_conc,
                &item.imp_op_ex,
            ]
            .into_iter()
            .any(|v| centavos(v) != Some(0))
            || item.compradores.is_some_and(|v| !v.comprador.is_empty())
            || item.tributos.is_some_and(|v| !v.tributo.is_empty())
            || item.iva.is_some_and(|v| !v.alic_iva.is_empty())
            || item.cbtes_asoc.is_some_and(|v| !v.cbte_asoc.is_empty())
            || item.opcionales.is_some_and(|v| !v.opcional.is_empty())
            || item.actividades.is_some_and(|v| !v.actividad.is_empty())
            || item.periodo_asoc.is_some()
            || [item.fch_serv_desde, item.fch_serv_hasta, item.fch_vto_pago]
                .into_iter()
                .flatten()
                .any(|v| !v.is_empty())
            || !matches!(item.can_mis_mon_ext.as_deref(), None | Some("" | "N"))
        {
            return Ok(Reconciliation::Conflict(notices));
        }
        Ok(Reconciliation::Confirmed(self.receipt(
            item.cod_autorizacion,
            item.fch_vto,
            item.fch_proceso.as_deref(),
            notices,
        )?))
    }
}

#[cfg(test)]
mod tests;
