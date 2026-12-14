//! Re-query a fiscal bond or surety insurance invoice by its original key.
//! Verify service errors and any observations separately before using a reply.
use crate::{Comparison, Error};
use arca_rs::{
    Cuit, Decimal,
    services::{wsbfe, wsbfev1, wsseg},
};
use std::fmt;

mod evidence;
pub use evidence::{Decision, Submission};

/// Original issuer, number, currency and exact decimal representation.
/// Scope this reference to the same environment and contract as the submission.
#[derive(Clone)]
pub struct Reference {
    issuer: i64,
    kind: i16,
    point: i32,
    number: i64,
    currency: String,
    total: Decimal,
}

impl fmt::Debug for Reference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Reference([redacted])")
    }
}

macro_rules! lookup {
    ($service:ident,$request:ident,$key:ident,$result:ident,$build:ident,$compare:ident) => {
        #[doc=concat!("Build a `", stringify!($service), "` query without sending it.")]
        pub fn $build(&self) -> $service::$request {
            $service::$request {
                cmp: Some($service::$key {
                    tipo_cbte: self.kind,
                    punto_vta: self.point,
                    cbte_nro: self.number,
                }),
            }
        }

        #[doc=concat!("Compare the `",stringify!($service),"` key, currency and lexical total.")]
        /// An exact match does not verify authorization, CAE, recipient,
        /// line items or eligibility. A formatting difference needs review.
        pub fn $compare(&self, candidate: Option<&$service::$result>) -> Comparison {
            let Some(row) = candidate else {
                return Comparison::Missing;
            };
            if (row.cuit, row.tipo_cbte, row.punto_vta, row.cbte_nro)
                == (self.issuer, self.kind, self.point, self.number)
                && row.imp_moneda_id.as_deref() == Some(&self.currency)
                && row.imp_total == self.total
            {
                Comparison::Exact
            } else {
                Comparison::Conflict
            }
        }
    };
}

impl Reference {
    /// Bind a reference to a voucher type from a verified service catalog.
    ///
    /// # Errors
    /// Rejects an absent type, nonpositive identifiers, a negative amount
    /// or a currency outside the three-character ARCA code format.
    pub fn new(
        issuer: &Cuit,
        kind: i16,
        point: i32,
        number: i64,
        currency: &str,
        total: Decimal,
        allowed: &[i16],
    ) -> Result<Self, Error> {
        if kind <= 0 || !allowed.contains(&kind) {
            return Err(Error::Catalog("tipoCbte"));
        }
        if point <= 0 || number <= 0 {
            return Err(Error::Invalid("puntoVta/cbteNro"));
        }
        if currency.len() != 3
            || !currency
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        {
            return Err(Error::Invalid("moneda"));
        }
        if total.as_str().starts_with('-') {
            return Err(Error::Invalid("impTotal"));
        }
        let issuer = crate::numeric_cuit(issuer)?;
        Ok(Self {
            issuer,
            kind,
            point,
            number,
            currency: currency.to_owned(),
            total,
        })
    }

    lookup!(
        wsbfev1,
        BfeGetCmp,
        ClsBfeGetCmp,
        ClsBfeGetCmpr,
        bond,
        compare_bond
    );
    lookup!(
        wsbfe,
        BfeGetCmp,
        ClsBfeGetCmp,
        ClsBfeGetCmpr,
        legacy_bond,
        compare_legacy_bond
    );
    lookup!(
        wsseg,
        SegGetCmp,
        ClsSegGetCmp,
        ClsSegGetCmpr,
        surety,
        compare_surety
    );
}
