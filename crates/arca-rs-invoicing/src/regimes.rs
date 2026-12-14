//! Classification and original-link checks for WSFEv1 CAE and archived electronic M records.
//! Under RG 5762 articles 27–28, existing paper stock follows its own CAI
//! and series continue by point and code across the electronic transition.
//! Never infer issuer eligibility or the next number from a type code.

use crate::{
    Error,
    request::MAX_NUMBER,
    validation::{MAX_POINT, REFERENCE_LIMIT, active, date},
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

const ORIGINAL_ERROR: Error = Error::new(
    "CbtesAsoc",
    "expected an exact authorized CAE original for the same recipient and currency",
);

fn authorized(reply: &fe::FeCompConsultarResponse) -> Result<&fe::FeCompConsResponse, Error> {
    let source = reply
        .fe_comp_consultar_result
        .as_ref()
        .filter(|r| r.errors.is_none())
        .and_then(|r| r.result_get.as_ref())
        .ok_or(ORIGINAL_ERROR)?;
    if source.resultado.as_deref() != Some("A")
        || source.emision_tipo.as_deref() != Some("CAE")
        || !crate::recovery::valid_cae(
            source.cod_autorizacion.as_deref(),
            source.cbte_fch.as_deref(),
            source.fch_vto.as_deref(),
        )
        || source.cbte_desde != source.cbte_hasta
    {
        return Err(ORIGINAL_ERROR);
    }
    Ok(source)
}

impl crate::Validated<'_> {
    /// Match all explicit invoice or note references with the corresponding
    /// FECompConsultar replies, in reference order. Bind replies to this
    /// authorized issuer in the host because the lookup does not echo a CUIT.
    /// This does not determine the available balance or tax eligibility.
    ///
    /// # Errors
    /// Rejects period references, stale parties, incomplete evidence, and
    /// mismatched CAE authorization, key, date, recipient or currency.
    pub fn check_originals(
        &self,
        scope: &crate::catalog::Scope,
        originals: &[fe::FeCompConsultarResponse],
    ) -> Result<(), Error> {
        let Some(crate::Associated::Vouchers(references)) = self.draft.associated else {
            return Err(ORIGINAL_ERROR);
        };
        if &scope.issuer != self.draft.issuer || originals.len() != references.len() {
            return Err(ORIGINAL_ERROR);
        }
        for (reference, reply) in references.iter().zip(originals) {
            let v = authorized(reply)?;
            if v.cbte_tipo != reference.voucher as i32
                || u32::try_from(v.pto_vta).ok() != Some(reference.point_of_sale)
                || v.cbte_desde != i64::from(reference.number)
                || v.cbte_fch.as_deref() != Some(reference.issue_date)
                || v.doc_tipo != self.buyer.document_type()
                || v.doc_nro != self.buyer.document_number()
                || v.mon_id.as_deref() != Some(reference.currency)
            {
                return Err(ORIGINAL_ERROR);
            }
        }
        Ok(())
    }
}

impl Regime {
    /// Check every explicit link from a current A/B CAE note to invoices,
    /// notes, receipts, sales accounts or settlements in this regime.
    /// Supply a current type catalog and the original lookups in reference
    /// order under this issuer. The host verifies eligibility and balances.
    /// Checks the association only, without validating the rest of the request.
    ///
    /// # Errors
    /// Rejects missing or ambiguous references, periods, self-reference,
    /// unavailable types, different parties or currencies, and pre-transition
    /// records. This subset of WSFE rule 10040 excludes sectoral references.
    pub fn check_note(
        self,
        scope: &crate::catalog::Scope,
        catalog: &fe::FeParamGetTiposCbteResponse,
        request: &fe::FeCaeSolicitar,
        originals: &[fe::FeCompConsultarResponse],
    ) -> Result<(), Error> {
        let req = request.fe_cae_req.as_ref().ok_or(ORIGINAL_ERROR)?;
        let h = req.fe_cab_req.as_ref().ok_or(ORIGINAL_ERROR)?;
        let [Nillable::Value(note)] = req
            .fe_det_req
            .as_ref()
            .ok_or(ORIGINAL_ERROR)?
            .fe_cae_det_request
            .as_slice()
        else {
            return Err(ORIGINAL_ERROR);
        };
        let links = &note.cbtes_asoc.as_ref().ok_or(ORIGINAL_ERROR)?.cbte_asoc;
        let issued = note.cbte_fch.as_deref().ok_or(ORIGINAL_ERROR)?;
        let kind = match h.cbte_tipo {
            2 | 7 | 52 => Kind::Debit,
            3 | 8 | 53 => Kind::Credit,
            _ => return Err(ORIGINAL_ERROR),
        };
        if links.is_empty()
            || links.len() != originals.len()
            || h.cant_reg != 1
            || note.cbte_desde != note.cbte_hasta
            || note.periodo_asoc.is_some()
            || !(1..=i64::from(MAX_POINT)).contains(&i64::from(h.pto_vta))
            || !(1..=i64::from(MAX_NUMBER)).contains(&note.cbte_desde)
            || note.doc_tipo <= 0
            || note.doc_nro <= 0
            || note.mon_id.as_deref().is_none_or(|v| v.trim().is_empty())
            || self.wsfe_code(kind, issued, catalog)? != h.cbte_tipo
        {
            return Err(ORIGINAL_ERROR);
        }
        let mut seen = std::collections::BTreeSet::new();
        for (link, original) in links.iter().zip(originals) {
            let Nillable::Value(link) = link else {
                return Err(ORIGINAL_ERROR);
            };
            let source = authorized(original)?;
            let source_date = source.cbte_fch.as_deref().ok_or(ORIGINAL_ERROR)?;
            let source_kind = match source.cbte_tipo {
                1 | 6 | 51 => Kind::Invoice,
                2 | 7 | 52 => Kind::Debit,
                3 | 8 | 53 => Kind::Credit,
                4 | 9 | 54 => Kind::Receipt,
                60 | 61 => Kind::SalesAccount,
                63 | 64 => Kind::Settlement,
                _ => return Err(ORIGINAL_ERROR),
            };
            if !seen.insert((link.tipo, link.pto_vta, link.nro))
                || !(1..=i64::from(MAX_POINT)).contains(&i64::from(link.pto_vta))
                || !(1..i64::from(REFERENCE_LIMIT)).contains(&link.nro)
                || self.wsfe_code(source_kind, source_date, catalog)? != source.cbte_tipo
                || source_date > issued
                || link.cbte_fch != source.cbte_fch
                || link.cuit.as_deref() != Some(scope.issuer.as_str())
                || (link.tipo, link.pto_vta, link.nro)
                    != (source.cbte_tipo, source.pto_vta, source.cbte_desde)
                || (link.tipo, link.pto_vta, link.nro) == (h.cbte_tipo, h.pto_vta, note.cbte_desde)
                || note.doc_tipo != source.doc_tipo
                || note.doc_nro != source.doc_nro
                || note.mon_id != source.mon_id
            {
                return Err(ORIGINAL_ERROR);
            }
        }
        Ok(())
    }
}
