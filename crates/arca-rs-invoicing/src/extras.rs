use std::{collections::BTreeSet, time::Instant};

use crate::{
    Amount, Class, Concept, Error, Validated, VatStatus,
    catalog::{Lookup, Scope, Snapshot},
};
use arca_rs::{Cuit, Nillable, invoice::Buyer, services::wsfev1 as fe};

const TAX_ID_TYPES: [i32; 3] = [80, 86, 87]; // CUIT, CUIL, CDI, rules 10136–10137.
const TOTAL_SHARES: u32 = 10_000;
const MAX_OPTIONAL_ID: u16 = 9999;
const MAX_OPTIONAL_LENGTH: usize = 250;
const PROMOTION_PROJECT: u16 = 2;
// These regimes use linked fields with additional, issuer-specific constraints.
const RENTAL: u16 = 17;
const OWNER_ID: u16 = 1801;
const OWNER_NAME: u16 = 1802;
const POLICY: u16 = 2901;
const ENDORSEMENT: u16 = 2902;
const MAX_POLICIES: usize = 3000; // 10280 allows up to 6000 fields.
const SPECIAL_OPTIONALS: [u16; 5] = [RENTAL, OWNER_ID, OWNER_NAME, POLICY, ENDORSEMENT];
// Rule 10169 reserves the annulment flag, channel, CBU and alias for FCE.
const CREDIT_OPTIONALS: [u16; 4] = [22, 27, 2101, 2102];

// Preserve the group validated by the builder. The SOAP array alone does not
// distinguish a complete linked group from ordinary optional codes.
pub(super) enum OptionalGroup {
    Ordinary(fe::ArrayOfOpcional),
    ResidentialRental(fe::ArrayOfOpcional),
    Surety(fe::ArrayOfOpcional),
}

impl OptionalGroup {
    pub(super) fn fields(&self) -> &fe::ArrayOfOpcional {
        match self {
            Self::Ordinary(fields) | Self::ResidentialRental(fields) | Self::Surety(fields) => {
                fields
            }
        }
    }
}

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
    /// Attach all co-owners for CAE in one step. Confirm registry status separately.
    /// CAEA usage reports reject the entire buyer array under rule 1432.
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
    /// rules remain with the caller. Replaces previous ordinary fields, never a linked group.
    ///
    /// # Errors
    /// Rejects empty input, duplicate or unauthorized IDs, malformed text,
    /// invalid industrial project numbers, FCE fields and linked rental or insurance groups.
    pub fn with_optional_fields(
        mut self,
        allowed: &[u16],
        fields: &[OptionalField<'_>],
    ) -> Result<Self, Error> {
        if !matches!(self.options, None | Some(OptionalGroup::Ordinary(_)))
            || fields.is_empty()
            || fields.len() > usize::from(MAX_OPTIONAL_ID)
        {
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
        self.options = Some(OptionalGroup::Ordinary(fe::ArrayOfOpcional {
            opcional: entries,
        }));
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
        invoice.check_catalog(catalog, fields.iter().map(|f| f.id).collect())?;
        Ok(invoice)
    }

    fn check_catalog(
        &self,
        catalog: &fe::FeParamGetTiposOpcionalResponse,
        required: BTreeSet<u16>,
    ) -> Result<(), Error> {
        let invalid = Error::new("Opcional.Id", "expected a unique active optional code");
        let rows = catalog
            .fe_param_get_tipos_opcional_result
            .as_ref()
            .filter(|v| v.errors.as_ref().is_none_or(|e| e.err.is_empty()))
            .and_then(|v| v.result_get.as_ref())
            .ok_or(invalid)?;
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
                    self.date,
                )?;
            }
        }
        if required != matched {
            return Err(invalid);
        }
        Ok(())
    }

    /// Verify every owner against the caller's current registry evidence for CAE.
    /// Even registered co-owners cannot be reported by CAEA (1432).
    /// Return the active VAT status or None when inactive or unknown. Supply
    /// a local lookup over trusted evidence for the issue date and issuer.
    ///
    /// # Errors
    /// Also enforces [share checks](Self::with_buyers), active registration of
    /// every buyer and a registered VAT or Monotributo buyer in class A
    /// (10148–10149). Evidence for the named recipient must match the draft.
    pub fn with_registered_buyers(
        self,
        shares: &[BuyerShare<'_>],
        mut active: impl FnMut(&Buyer) -> Option<VatStatus>,
    ) -> Result<Self, Error> {
        let invoice = self.with_buyers(shares)?;
        let mut eligible = false;
        for share in shares {
            let Some(status) = active(share.buyer) else {
                return Err(Error::new(
                    "Comprador.DocNro",
                    "10148 requires active buyers",
                ));
            };
            if share.buyer.document_number() == invoice.buyer.document_number()
                && status != invoice.status
            {
                return Err(Error::new(
                    "CondicionIVAReceptorId",
                    "recipient status does not match registry evidence",
                ));
            }
            eligible |= matches!(status, VatStatus::Registered | VatStatus::Monotributo);
        }
        if invoice.draft.voucher.class() == Class::A && !eligible {
            return Err(Error::new(
                "Comprador.DocNro",
                "10149 requires at least one VAT or Monotributo registration",
            ));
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

fn option(id: u16, value: &str) -> Nillable<fe::Opcional> {
    Nillable::Value(fe::Opcional {
        id: Some(id.to_string()),
        valor: Some(value.into()),
    })
}

/// Residential rental billing mode under RG 4004-E.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RentalBilling {
    /// The issuer bills on behalf of one or more owners.
    Intermediary,
    /// The issuer is an owner and may name additional owners.
    Direct,
}

/// One independently verified landlord for a residential rental.
#[derive(Clone, Copy)]
pub struct Landlord<'a> {
    /// Current registered owner CUIT.
    pub cuit: &'a Cuit,
    /// Corresponding registered name.
    pub name: &'a str,
}

/// A point verified by the caller for a registered surety insurance issuer.
#[derive(Clone, Copy)]
pub struct SuretyPoint<'a> {
    /// Registered issuer.
    pub issuer: &'a Cuit,
    /// Its current SEGWS point.
    pub number: u32,
}

/// A complete policy and endorsement pair under RG 4291.
#[derive(Clone, Copy)]
pub struct SuretyPolicy<'a> {
    /// Policy number, preserving leading zeros.
    pub policy: &'a str,
    /// Endorsement corresponding to this policy.
    pub endorsement: &'a str,
}

impl Validated<'_> {
    /// Attach the complete RG 4004-E group for an eligible residential rental.
    /// Check the owners in the registry first. Only include additional owners
    /// for direct billing. The issuer must never appear in the owner list.
    /// CAE supports B/C. CAEA usage reports support only B (1426, 1517–1526).
    /// Check acceptance of repeated pairs separately. The general CAEA table
    /// (1100–1101) conflicts with the specific rental rules.
    ///
    /// # Errors
    /// Enforces B/C classes, a single optional group, active catalog IDs and
    /// matching, distinct owner pairs (WSFE rules 10123–10132).
    pub fn with_residential_rental(
        mut self,
        catalog: &fe::FeParamGetTiposOpcionalResponse,
        billing: RentalBilling,
        owners: &[Landlord<'_>],
    ) -> Result<Self, Error> {
        if self.options.is_some()
            || self.draft.voucher.class() == Class::A
            || (billing == RentalBilling::Intermediary && owners.is_empty())
        {
            return Err(Error::new(
                "Opcionales",
                "10123–10129 require an isolated B/C rental group and owners for intermediary billing",
            ));
        }
        let mut ids = BTreeSet::from([RENTAL]);
        if !owners.is_empty() {
            ids.extend([OWNER_ID, OWNER_NAME]);
        }
        self.check_catalog(catalog, ids)?;
        let mut seen = BTreeSet::new();
        let mut fields = vec![option(
            RENTAL,
            match billing {
                RentalBilling::Intermediary => "1",
                RentalBilling::Direct => "2",
            },
        )];
        for owner in owners {
            if owner.cuit == self.draft.issuer
                || !seen.insert(owner.cuit.as_str())
                || owner.name.trim().is_empty()
                || owner.name.chars().count() > 100
                || owner
                    .name
                    .chars()
                    .any(|c| c.is_control() || matches!(c, '\u{fffe}' | '\u{ffff}'))
            {
                return Err(Error::new(
                    "Opcionales",
                    "10125–10131 require distinct additional landlords and names of up to 100 characters",
                ));
            }
            fields.push(option(OWNER_ID, owner.cuit.as_str()));
            fields.push(option(OWNER_NAME, owner.name));
        }
        self.options = Some(OptionalGroup::ResidentialRental(fe::ArrayOfOpcional {
            opcional: fields,
        }));
        Ok(self)
    }

    /// Attach the complete surety policy list to an A/B CAE request. Confirm
    /// current issuer registration and SEGWS point type independently. The
    /// ordinary WSFE point list cannot establish these two facts.
    ///
    /// # Errors
    /// Rejects a different point or issuer, class C, other optional groups,
    /// inactive codes, missing pairs, more than 3,000 pairs or codes outside
    /// this workflow's alphanumeric subset (10273–10282).
    pub fn with_surety(
        mut self,
        catalog: &fe::FeParamGetTiposOpcionalResponse,
        point: SuretyPoint<'_>,
        policies: &[SuretyPolicy<'_>],
    ) -> Result<Self, Error> {
        if self.options.is_some()
            || self.draft.voucher.class() == Class::C
            || point.issuer != self.draft.issuer
            || point.number != self.draft.point_of_sale
            || !(1..=MAX_POLICIES).contains(&policies.len())
        {
            return Err(Error::new(
                "Opcionales",
                "10273–10282 require the issuer's SEGWS point, class A/B and 1–3000 pairs",
            ));
        }
        self.check_catalog(catalog, BTreeSet::from([POLICY, ENDORSEMENT]))?;
        let mut fields = Vec::with_capacity(2 * policies.len());
        for pair in policies {
            for (id, value) in [(POLICY, pair.policy), (ENDORSEMENT, pair.endorsement)] {
                if !(1..=30).contains(&value.len())
                    || !value.bytes().all(|b| b.is_ascii_alphanumeric())
                {
                    return Err(Error::new(
                        "Opcional.Valor",
                        "10274 and 10276 require alphanumeric values up to 30 characters",
                    ));
                }
                fields.push(option(id, value));
            }
        }
        self.options = Some(OptionalGroup::Surety(fe::ArrayOfOpcional {
            opcional: fields,
        }));
        Ok(self)
    }

    pub(super) fn check_caea_extras(&self) -> Result<(), Error> {
        if self.buyers.is_some() {
            return Err(Error::new(
                "Compradores",
                "1432 prohibits buyer arrays in CAEA usage reports",
            ));
        }
        let Some(group) = &self.options else {
            return Ok(());
        };
        // Rule 1426 excludes ordinary C vouchers (11–13) from optional fields.
        // FCE codes have different rules and cannot be constructed by Draft.
        match (self.draft.voucher.class(), group) {
            (Class::C, _) => Err(Error::new(
                "Opcionales",
                "1426 excludes optional fields on ordinary class C CAEA vouchers",
            )),
            (_, OptionalGroup::Surety(_)) => Err(Error::new(
                "Opcionales",
                "1444 and 10279 require different points for CAEA and SEGWS surety",
            )),
            (Class::A, OptionalGroup::ResidentialRental(_)) => Err(Error::new(
                "Opcionales",
                "1517 covers class B residential rentals in CAEA reports",
            )),
            (Class::B, OptionalGroup::ResidentialRental(_)) | (_, OptionalGroup::Ordinary(_)) => {
                Ok(())
            }
        }
    }
}
