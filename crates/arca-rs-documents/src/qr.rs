use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Deserializer};
use serde_json::value::RawValue;

use crate::{
    Authorization, Document, DocumentData, Error, Recipient, validate::AUTHORIZATION_DIGITS,
};

const VERSION: u8 = 1;
const PREFIX: &str = "https://www.arca.gob.ar/fe/qr/?p=";
// Page 2 of the current specification still shows this historical example.
const LEGACY_PREFIX: &str = "https://www.afip.gob.ar/fe/qr/?p=";
// A compact v1 invoice uses under 300 bytes. Leave room for whitespace and
// cap both inputs before allocating or deserializing scanner-controlled data.
const MAX_JSON_BYTES: usize = 2048;
const MAX_BASE64_BYTES: usize = MAX_JSON_BYTES.div_ceil(3) * 4;

impl Document {
    /// Compact ARCA v1 JSON, with exact decimal numbers and no exponent.
    /// Contains personal data. For a printable QR use [`Self::qr_url`].
    #[must_use]
    pub fn qr_json(&self) -> String {
        // The only string fields are an ISO date, an uppercase alphanumeric
        // currency and a fixed authorization kind. All numbers are validated
        // digit sequences. Preserve their precision and the official key order.
        let data = self.data();
        let amount = data.amount.trim_end_matches('0').trim_end_matches('.');
        let recipient = data.recipient.map_or_else(String::new, |r| {
            format!(
                r#","tipoDocRec":{},"nroDocRec":{}"#,
                r.document_type, r.document_number
            )
        });
        format!(
            concat!(
                r#"{{"ver":{},"fecha":"{}","cuit":{},"ptoVta":{},"tipoCmp":{},"nroCmp":{},"#,
                r#""importe":{},"moneda":"{}","ctz":{}{},"tipoCodAut":"{}","codAut":{}}}"#,
            ),
            VERSION,
            data.issue_date,
            data.issuer_cuit,
            data.point_of_sale,
            data.voucher_type,
            data.voucher_number,
            amount,
            data.currency,
            data.exchange_rate,
            recipient,
            data.authorization.kind(),
            data.authorization.code().trim_start_matches('0'),
        )
    }

    /// Text to pass directly to a QR encoder, including the ARCA HTTPS
    /// prefix and standard padded Base64. This makes no network request.
    #[must_use]
    pub fn qr_url(&self) -> String {
        let json = self.qr_json();
        let mut url = String::with_capacity(PREFIX.len() + json.len().div_ceil(3) * 4);
        url.push_str(PREFIX);
        STANDARD.encode_string(json, &mut url);
        url
    }

    /// Decode an ARCA verification URL offline. Also reads the historical
    /// AFIP prefix used in ARCA's example. Re-encoding uses ARCA's current URL.
    ///
    /// # Errors
    ///
    /// Rejects other origins, malformed Base64, oversized inputs and any
    /// validation failure described by [`Self::from_qr_json`].
    pub fn from_qr_url(url: &str) -> Result<Self, Error> {
        let encoded = url
            .strip_prefix(PREFIX)
            .or_else(|| url.strip_prefix(LEGACY_PREFIX))
            .ok_or(Error::Url)?;
        if encoded.len() > MAX_BASE64_BYTES {
            return Err(Error::TooLarge);
        }
        let bytes = STANDARD.decode(encoded).map_err(|_| Error::Base64)?;
        let json = std::str::from_utf8(&bytes).map_err(|_| Error::Json)?;
        Self::from_qr_json(json)
    }

    /// Read the JSON from a decoded ARCA v1 QR. The numeric authorization
    /// is left-padded to its fourteen-digit display width.
    ///
    /// # Errors
    ///
    /// Rejects inputs over 2048 bytes, unknown or repeated fields, nulls,
    /// missing required fields, unsupported versions and invalid values.
    /// Unlike the constructor, the QR requires a `YYYY-MM-DD` issue date.
    pub fn from_qr_json(json: &str) -> Result<Self, Error> {
        if json.len() > MAX_JSON_BYTES {
            return Err(Error::TooLarge);
        }
        // Serde's derived struct decoder also accepts positional arrays.
        if !json.trim_ascii_start().starts_with('{') {
            return Err(Error::Json);
        }
        let payload: Payload<'_> = serde_json::from_str(json).map_err(|_| Error::Json)?;
        if payload.ver != VERSION {
            return Err(Error::Version);
        }
        if payload.fecha.len() != "YYYY-MM-DD".len() {
            return Err(Error::Invalid("fecha"));
        }
        let recipient = match (payload.tipo_doc_rec, payload.nro_doc_rec) {
            (Some(document_type), Some(document_number)) => Some(Recipient {
                document_type,
                document_number,
            }),
            (None, None) => None,
            (None, Some(_)) => return Err(Error::Invalid("tipoDocRec")),
            (Some(_), None) => return Err(Error::Invalid("nroDocRec")),
        };
        let code = format!("{:0AUTHORIZATION_DIGITS$}", payload.cod_aut);
        let authorization = match payload.tipo_cod_aut {
            "E" => Authorization::Cae(&code),
            "A" => Authorization::Caea(&code),
            _ => return Err(Error::Invalid("tipoCodAut")),
        };
        Self::new(DocumentData {
            issue_date: payload.fecha,
            issuer_cuit: payload.cuit.get(),
            point_of_sale: payload.pto_vta,
            voucher_type: payload.tipo_cmp,
            voucher_number: payload.nro_cmp,
            amount: payload.importe.get(),
            currency: payload.moneda,
            exchange_rate: payload.ctz.get(),
            recipient,
            authorization,
        })
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Payload<'a> {
    ver: u8,
    fecha: &'a str,
    #[serde(borrow)]
    cuit: &'a RawValue,
    pto_vta: u32,
    tipo_cmp: u16,
    nro_cmp: u32,
    #[serde(borrow)]
    importe: &'a RawValue,
    moneda: &'a str,
    #[serde(borrow)]
    ctz: &'a RawValue,
    #[serde(default, deserialize_with = "present")]
    tipo_doc_rec: Option<u16>,
    #[serde(default, deserialize_with = "present")]
    nro_doc_rec: Option<u128>,
    tipo_cod_aut: &'a str,
    cod_aut: u64,
}

// An omitted optional field is valid. An explicit JSON null is not a number.
fn present<'de, T: Deserialize<'de>, D: Deserializer<'de>>(d: D) -> Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}
