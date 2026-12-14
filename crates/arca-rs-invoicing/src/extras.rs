use std::{collections::BTreeSet, time::Instant};

use crate::{
    Amount, Concept, Error, Validated,
    catalog::{Lookup, Scope, Snapshot},
};
use arca_rs::{Nillable, invoice::Buyer, services::wsfev1 as fe};

const TAX_ID_TYPES: [i32; 3] = [80, 86, 87]; // CUIT, CUIL, CDI, rules 10136–10137.
const TOTAL_SHARES: u32 = 10_000;
const MAX_OPTIONAL_ID: u16 = 9999;
const MAX_OPTIONAL_LENGTH: usize = 250;
const PROMOTION_PROJECT: u16 = 2;
// These regimes use linked fields with additional, issuer-specific constraints.
const SPECIAL_OPTIONALS: [u16; 5] = [17, 1801, 1802, 2901, 2902];
// Rule 10169 reserves the annulment flag, channel, CBU and alias for FCE.
const CREDIT_OPTIONALS: [u16; 4] = [22, 27, 2101, 2102];

/// Ownership in a jointly purchased good. A share of 5,250 means 52.50%.
#[derive(Clone, Copy)]
pub struct BuyerShare<'a> {
    /// An SDK-validated CUIT, CUIL or CDI.
    pub buyer: &'a Buyer,
    /// Hundredths of one percent.
    pub basis_points: u16,
}

/// An ordinary, non-repeating optional field authorized for this transaction.
#[derive(Clone, Copy)]
pub struct OptionalField<'a> {
    /// Numeric identifier from `FEParamGetTiposOpcional`.
    pub id: u16,
    /// Value in the representation required by the applicable regime.
    pub value: &'a str,
}

impl Validated<'_> {
    /// Attach all co-owners in one step. Confirm registry status separately.
    ///
    /// # Errors
    /// Rules 10133–10150 require goods, at least two distinct tax identifiers,
    /// positive shares totaling 100% and a largest share for the named recipient.
    pub fn with_buyers(mut self, shares: &[BuyerShare<'_>]) -> Result<Self, Error> {
        if !matches!(self.draft.concept, Concept::Goods)
            || !TAX_ID_TYPES.contains(&self.buyer.document_type())
            || shares.len() < 2
            || shares.len() > TOTAL_SHARES as usize
        {
            return Err(Error::new(
                "Compradores",
                "10136, 10145 and 10150 require goods, a tax ID and at least two buyers",
            ));
        }
        let mut seen = BTreeSet::new();
        let mut total = 0u32;
        let mut largest = 0;
        let mut recipient_share = 0;
        let mut entries = Vec::with_capacity(shares.len());
        let issuer = self.draft.issuer.as_str().parse::<i64>().ok();
        for share in shares {
            let kind = share.buyer.document_type();
            let number = share.buyer.document_number();
            if !TAX_ID_TYPES.contains(&kind) || Some(number) == issuer || !seen.insert(number) {
                return Err(Error::new(
                    "Comprador.DocNro",
                    "10137–10141 require unique CUIT, CUIL or CDI values distinct from issuer",
                ));
            }
            let part = u32::from(share.basis_points);
            if !(1..TOTAL_SHARES).contains(&part) {
                return Err(Error::new(
                    "Comprador.Porcentaje",
                    "10143–10144 require a positive 2+2 percentage",
                ));
            }
            if kind == self.buyer.document_type() && number == self.buyer.document_number() {
                recipient_share = part;
            }
            largest = largest.max(part);
            total += part;
            entries.push(Nillable::Value(fe::Comprador {
                doc_tipo: kind,
                doc_nro: number,
                porcentaje: Amount::from_cents(u64::from(part))?.decimal()?,
            }));
        }
        if total != TOTAL_SHARES || recipient_share != largest {
            return Err(Error::new(
                "Comprador.Porcentaje",
                "10145–10147 require 100% in total and a largest share for the recipient",
            ));
        }
        self.buyers = Some(fe::ArrayOfComprador { comprador: entries });
        Ok(self)
    }

    /// Attach ordinary optional fields. Supply the currently permitted IDs
    /// after checking the issuer, regime and catalog. Value-specific business
    /// rules remain with the caller. Replaces the previous optional fields.
    ///
    /// # Errors
    /// Rejects empty input, duplicate or unauthorized IDs, malformed text,
    /// invalid industrial project numbers, FCE fields and linked rental or insurance groups.
    pub fn with_optional_fields(
        mut self,
        allowed: &[u16],
        fields: &[OptionalField<'_>],
    ) -> Result<Self, Error> {
        if fields.is_empty() || fields.len() > usize::from(MAX_OPTIONAL_ID) {
            return Err(Error::new(
                "Opcionales",
                "10052 requires a nonempty set of ordinary fields",
            ));
        }
        let allowed: BTreeSet<u16> = allowed.iter().copied().collect();
        let mut seen = BTreeSet::new();
        let mut entries = Vec::with_capacity(fields.len());
        for field in fields {
            if CREDIT_OPTIONALS.contains(&field.id) {
                return Err(Error::new(
                    "Opcional.Id",
                    "10169 reserves this identifier for FCE",
                ));
            }
            if !(1..=MAX_OPTIONAL_ID).contains(&field.id)
                || SPECIAL_OPTIONALS.contains(&field.id)
                || !allowed.contains(&field.id)
                || !seen.insert(field.id)
            {
                return Err(Error::new(
                    "Opcional.Id",
                    "10053–10054 require a supported, permitted and distinct identifier",
                ));
            }
            let v = field.value;
            if v.trim().is_empty()
                || v.chars().count() > MAX_OPTIONAL_LENGTH
                || v.chars()
                    .any(|c| c.is_control() || matches!(c, '\u{fffe}' | '\u{ffff}'))
            {
                return Err(Error::new(
                    "Opcional.Valor",
                    "10055 requires up to 250 printable characters",
                ));
            }
            if field.id == PROMOTION_PROJECT
                && (v.len() != 8 || !v.bytes().all(|b| b.is_ascii_digit()))
            {
                return Err(Error::new("Opcional.Valor", "10064 requires eight digits"));
            }
            entries.push(Nillable::Value(fe::Opcional {
                id: Some(field.id.to_string()),
                valor: Some(v.to_owned()),
            }));
        }
        self.options = Some(fe::ArrayOfOpcional { opcional: entries });
        Ok(self)
    }

    /// Intersect an issuer's permitted ordinary optional fields with a current
    /// WSFE catalog. The caller verifies issuer permissions and value semantics.
    ///
    /// # Errors
    /// Rejects failed, missing, ambiguous or expired evidence for a requested
    /// identifier and any [ordinary field](Self::with_optional_fields) violation.
    pub fn with_catalog_options(
        self,
        allowed: &[u16],
        catalog: &fe::FeParamGetTiposOpcionalResponse,
        fields: &[OptionalField<'_>],
    ) -> Result<Self, Error> {
        let invoice = self.with_optional_fields(allowed, fields)?;
        let invalid = Error::new("Opcional.Id", "expected a unique active optional code");
        let rows = catalog
            .fe_param_get_tipos_opcional_result
            .as_ref()
            .filter(|v| v.errors.as_ref().is_none_or(|e| e.err.is_empty()))
            .and_then(|v| v.result_get.as_ref())
            .ok_or(invalid)?;
        let required: BTreeSet<_> = fields.iter().map(|f| f.id).collect();
        let mut matched = BTreeSet::new();
        for row in &rows.opcional_tipo {
            let Nillable::Value(row) = row else { continue };
            let Some(code) = row.id.as_deref() else {
                continue;
            };
            if !code.bytes().all(|b| b.is_ascii_digit()) {
                continue;
            }
            let Ok(id) = code.parse::<u16>() else {
                continue;
            };
            if required.contains(&id) {
                if !matched.insert(id) {
                    return Err(invalid);
                }
                crate::validation::active(
                    row.fch_desde.as_deref(),
                    row.fch_hasta.as_deref(),
                    invoice.date,
                )?;
            }
        }
        if required != matched {
            return Err(invalid);
        }
        Ok(invoice)
    }

    /// Attach activities from one ordinary regime after checking its authorized
    /// catalog. The caller must supply IDs from one group that does not require
    /// sector-specific waybills. WSFE's activity response lacks this metadata.
    ///
    /// # Errors
    /// Rejects empty or duplicate activities, unknown, expired or mismatched
    /// catalog data and IDs not assigned to the issuer (10219–10223).
    pub fn with_activities(
        mut self,
        scope: &Scope,
        catalog: &Snapshot<fe::ActividadesTipo>,
        now: Instant,
        ids: &[i64],
    ) -> Result<Self, Error> {
        if &scope.issuer != self.draft.issuer || ids.is_empty() {
            return Err(Error::new(
                "Actividades",
                "a nonempty list for the same issuer is required",
            ));
        }
        let mut seen = BTreeSet::new();
        let mut entries = Vec::with_capacity(ids.len());
        for &id in ids {
            if id <= 0
                || !seen.insert(id)
                || !matches!(catalog.lookup(scope,now,id), Lookup::Found(row) if row.id == id && row.orden > 0)
            {
                return Err(Error::new(
                    "Actividad.Id",
                    "10219–10223 require distinct, active issuer activities",
                ));
            }
            entries.push(Nillable::Value(fe::Actividad { id }));
        }
        self.activities = Some(fe::ArrayOfActividad { actividad: entries });
        Ok(self)
    }
}
