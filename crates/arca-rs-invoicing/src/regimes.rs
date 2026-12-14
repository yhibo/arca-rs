//! Classification only for WSFEv1 CAE and archived electronic M records.
//! Under RG 5762 articles 27–28, existing paper stock follows its own CAI
//! and series continue by point and code across the electronic transition.
//! Never infer issuer eligibility or the next number from a type code.

use crate::{
    Error,
    validation::{active, date},
};
use arca_rs::{Nillable, services::wsfev1 as fe};
use std::fmt;
use time::{Date, macros::date};

const TRANSITION: Date = date!(2025 - 12 - 01);

/// Current A or B variant verified by the application for the actual issuer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Regime {
    /// Class A without either special RG 5762 legend.
    OrdinaryA,
    /// Class A with payment to a declared account.
    DeclaredAccountA,
    /// Class A subject to withholding.
    WithholdingA,
    /// Class B.
    OrdinaryB,
}

/// Document family. Sector-specific settlements require separate checks.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    /// Factura.
    Invoice,
    /// Nota de débito.
    Debit,
    /// Nota de crédito.
    Credit,
    /// Recibo.
    Receipt,
    /// Cuenta de venta y líquido producto.
    SalesAccount,
    /// Liquidación.
    Settlement,
}

impl Regime {
    /// Required RG 5762 legend beside the A in the heading. Other disclosures
    /// (including recipient-specific wording) remain with the application.
    #[must_use]
    pub fn legend(self) -> Option<&'static str> {
        match self {
            Self::DeclaredAccountA => Some("PAGO EN CBU INFORMADA"),
            Self::WithholdingA => Some("OPERACIÓN SUJETA A RETENCIÓN"),
            Self::OrdinaryA | Self::OrdinaryB => None,
        }
    }

    /// Match an explicitly selected regime against a current WSFE catalog.
    /// This makes a classification decision only. It cannot authorize,
    /// reserve numbers, convert an ordinary request or validate a tax regime.
    ///
    /// # Errors
    /// Rejects dates before the new regime, codes outside CAE rule 10007,
    /// business errors and missing, stale or duplicate type evidence.
    pub fn wsfe_code(
        self,
        kind: Kind,
        issued: &str,
        catalog: &fe::FeParamGetTiposCbteResponse,
    ) -> Result<i32, Error> {
        let day = date(issued, "CbteFch")?;
        if day < TRANSITION {
            return Err(Error::new(
                "CbteFch",
                "this classification starts on 20251201",
            ));
        }
        // RG 5764 arts. 1 and 7. Withholding codes 58 and 59 are listed
        // for print authorization but omitted by WSFEv1 v4.8 rule 10007.
        let code = match (self, kind) {
            (Self::WithholdingA, Kind::SalesAccount | Kind::Settlement) => {
                return Err(Error::new(
                    "CbteTipo",
                    "withholding type outside WSFE rule 10007",
                ));
            }
            (Self::WithholdingA, Kind::Invoice) => 51,
            (Self::WithholdingA, Kind::Debit) => 52,
            (Self::WithholdingA, Kind::Credit) => 53,
            (Self::WithholdingA, Kind::Receipt) => 54,
            (Self::OrdinaryB, Kind::Invoice) => 6,
            (Self::OrdinaryB, Kind::Debit) => 7,
            (Self::OrdinaryB, Kind::Credit) => 8,
            (Self::OrdinaryB, Kind::Receipt) => 9,
            (Self::OrdinaryB, Kind::SalesAccount) => 61,
            (Self::OrdinaryB, Kind::Settlement) => 64,
            (Self::OrdinaryA | Self::DeclaredAccountA, Kind::Invoice) => 1,
            (Self::OrdinaryA | Self::DeclaredAccountA, Kind::Debit) => 2,
            (Self::OrdinaryA | Self::DeclaredAccountA, Kind::Credit) => 3,
            (Self::OrdinaryA | Self::DeclaredAccountA, Kind::Receipt) => 4,
            (Self::OrdinaryA | Self::DeclaredAccountA, Kind::SalesAccount) => 60,
            (Self::OrdinaryA | Self::DeclaredAccountA, Kind::Settlement) => 63,
        };
        let invalid = Error::new("CbteTipo", "expected a unique current catalog entry");
        let result = catalog
            .fe_param_get_tipos_cbte_result
            .as_ref()
            .ok_or(invalid)?;
        if result.errors.as_ref().is_some_and(|e| !e.err.is_empty()) {
            return Err(Error::new("FEParamGetTiposCbte", "catalog rejected"));
        }
        let mut rows = result
            .result_get
            .as_ref()
            .ok_or(invalid)?
            .cbte_tipo
            .iter()
            .filter_map(|row| match row {
                Nillable::Value(v) if v.id == code => Some(v),
                _ => None,
            });
        let row = rows.next().ok_or(invalid)?;
        if rows.next().is_some()
            || row
                .desc
                .as_deref()
                .is_none_or(|text| text.trim().is_empty())
        {
            return Err(invalid);
        }
        active(row.fch_desde.as_deref(), row.fch_hasta.as_deref(), day)?;
        Ok(code)
    }
}

/// Metadata captured at original authorization, independent of today's catalog.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArchivedClass {
    /// Electronic M before 2025-12-01.
    HistoricalM,
    /// Electronic A with withholding from 2025-12-01.
    WithholdingA,
}

/// A borrowed rendering of an already approved, independently verified record.
/// Has no access to WSAA, numbering or any submission queue.
pub struct Reprint<'a>(&'a [u8]);

impl fmt::Debug for Reprint<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Reprint([redacted])")
    }
}

impl<'a> Reprint<'a> {
    /// Check the archived class and original electronic issue date for codes
    /// 051–054. Supply the exact approved rendering from a trusted archive.
    /// The bytes are opaque. Verify provenance, integrity and approval first.
    ///
    /// # Errors
    /// Rejects mismatched class or date, unsupported codes and absent content.
    pub fn from_archive(
        class: ArchivedClass,
        issued: &str,
        code: i32,
        rendering: &'a [u8],
    ) -> Result<Self, Error> {
        let historical = date(issued, "CbteFch")? < TRANSITION;
        if historical != (class == ArchivedClass::HistoricalM)
            || !(51..=54).contains(&code)
            || rendering.is_empty()
        {
            return Err(Error::new(
                "archive",
                "inconsistent electronic 051–054 archive",
            ));
        }
        Ok(Self(rendering))
    }

    /// Borrow the original representation unmodified, including historical wording.
    #[must_use]
    pub fn as_bytes(&self) -> &'a [u8] {
        self.0
    }
}
