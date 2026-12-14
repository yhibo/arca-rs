//! WSLPG key reconciliation and certificate cancellation roles.
//! Compare the remaining economic data separately in the same issuer scope.
use super::{Coe, Cuit, Error, GrainOrder, grain as ws, id};
use std::collections::BTreeSet;

/// Status from a matched WSLPG read. Preserve the raw response and events.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
#[must_use]
pub enum Status {
    /// The document is active (AC).
    Active,
    /// The document is awaiting cancellation (PA).
    AwaitingCancellation,
    /// Cancellation is visible in a read (AN).
    Cancelled,
    /// No status was obtained. No automatic replay.
    Pending,
}

fn status(raw: Option<&str>) -> Result<Status, Error> {
    match raw {
        Some("AC") => Ok(Status::Active),
        Some("PA") => Ok(Status::AwaitingCancellation),
        Some("AN") => Ok(Status::Cancelled),
        None => Ok(Status::Pending),
        _ => Err(Error::Invalid("estado")),
    }
}

fn errors(
    business: &Option<ws::LpgArrErrorType>,
    format: &Option<ws::LpgArrErrorType>,
) -> Result<(), Error> {
    if [business, format]
        .into_iter()
        .flatten()
        .any(|e| !e.error.is_empty())
    {
        return Err(Error::Invalid("errores"));
    }
    Ok(())
}

impl GrainOrder {
    fn verify(self, point: i64, number: i64) -> Result<(), Error> {
        if (self.branch, self.number) != (point, number) {
            return Err(Error::Invalid("ptoEmision/nroOrden"));
        }
        Ok(())
    }

    /// Prepare an adjustment-only read, separate from the settlement lookup.
    pub fn adjustment(self) -> ws::AjusteXNroOrdenConsultar {
        ws::AjusteXNroOrdenConsultar {
            pto_emision: self.branch,
            nro_orden: self.number,
        }
    }

    /// Correlate the order, known COE and optional contract on both the
    /// primary settlement and its authorization.
    ///
    /// # Errors
    /// Rejects service errors, contradictory keys and unfamiliar states.
    pub fn primary_status(
        self,
        coe: Coe,
        response: &ws::LpgLiqConsReturnType,
    ) -> Result<Status, Error> {
        errors(&response.errores, &response.errores_formato)?;
        let Some(a) = &response.autorizacion else {
            return Ok(Status::Pending);
        };
        self.verify(a.pto_emision, a.nro_orden)?;
        if a.coe != Some(coe.0) {
            return Err(Error::Invalid("coe"));
        }
        let Some(b) = &response.liquidacion else {
            return Ok(Status::Pending);
        };
        self.verify(b.pto_emision, b.nro_orden)?;
        if b.numero_contrato != a.numero_contrato || b.cod_tipo_operacion != a.cod_tipo_operacion {
            return Err(Error::Invalid("numeroContrato/codTipoOperacion"));
        }
        status(a.estado.as_deref())
    }

    /// Recover an advance COE from an authenticated response to this request.
    /// A missing COE stays unresolved. This checks identifiers and operation,
    /// leaving total, withholding and deduction checks to the application.
    ///
    /// # Errors
    /// Rejects service errors and contradictory orders, operations or contracts.
    pub fn advance(
        self,
        request: &ws::LpgAutorizarAnticipo,
        response: &ws::LpgAutorizarAnticipoResponse,
    ) -> Result<Option<Coe>, Error> {
        let b = &request.anticipo.liquidacion;
        self.verify(b.pto_emision, b.nro_orden)?;
        let r = &response.liq_return;
        errors(&r.errores, &r.errores_formato)?;
        let Some(a) = &r.autorizacion else {
            return Ok(None);
        };
        self.verify(a.pto_emision, a.nro_orden)?;
        if b.nro_contrato != a.numero_contrato
            || b.cod_tipo_operacion != a.cod_tipo_operacion
            || a.cod_tipo_operacion.trim().is_empty()
            || a.estado.as_deref().is_some_and(|s| s != "AC")
        {
            return Err(Error::Invalid("anticipo"));
        }
        a.coe.map(Coe::try_from).transpose()
    }

    /// Compare one secondary liquidation, preserving split adjustments for
    /// independent review. Never select the first of several entries.
    ///
    /// # Errors
    /// Rejects adjustments, multiple rows, service errors or conflicting keys.
    pub fn secondary_status(
        self,
        coe: Coe,
        response: &ws::LsgConsultaReturnType,
    ) -> Result<Status, Error> {
        errors(&response.errores, &response.errores_formato)?;
        let row = match response.liquidaciones.as_slice() {
            [] => return Ok(Status::Pending),
            [one] if one.ajuste.is_none() => one,
            _ => return Err(Error::Invalid("liquidaciones")),
        };
        let (Some(a), Some(b)) = (&row.autorizacion, &row.liquidacion) else {
            return Ok(Status::Pending);
        };
        self.verify(a.pto_emision, a.nro_orden)?;
        self.verify(b.pto_emision, b.nro_orden)?;
        if a.coe != Some(coe.0) || a.coe_ajustado.is_some_and(|n| n != 0) {
            return Err(Error::Invalid("coe"));
        }
        status(b.estado.as_deref())
    }

    /// Verify both order references and the COE for a grain certificate.
    ///
    /// # Errors
    /// Rejects inconsistent identifiers, service errors or unknown status.
    pub fn certificate_status(
        self,
        coe: Coe,
        r: &ws::CgConsultarReturnType,
    ) -> Result<Status, Error> {
        errors(&r.errores, &r.errores_formato)?;
        self.verify(r.autorizacion.pto_emision, r.autorizacion.nro_orden)?;
        self.verify(r.cabecera.pto_emision, r.cabecera.nro_orden)?;
        if r.autorizacion.coe != coe.0 {
            return Err(Error::Invalid("coe"));
        }
        status(Some(&r.autorizacion.estado))
    }

    /// Check the depositary requesting cancellation (AC) or the depositor
    /// confirming a pending cancellation (PA). The server chooses PA or AN.
    ///
    /// # Errors
    /// Rejects a different order, actor, role, COE or certificate state.
    pub fn check_cancellation(
        self,
        actor: &Cuit,
        r: &ws::CgConsultarReturnType,
        command: CertificateAction<'_>,
    ) -> Result<(), Error> {
        let (coe, required, expected) = match command {
            CertificateAction::Request(c) => (c.coe, r.cuit_depositario, Status::Active),
            CertificateAction::Confirm(c) => (
                c.coe,
                r.cabecera.cuit_depositante,
                Status::AwaitingCancellation,
            ),
        };
        if Some(id(actor)?) != required
            || self.certificate_status(Coe::try_from(coe)?, r)? != expected
        {
            return Err(Error::Transition);
        }
        Ok(())
    }

    /// Check a unified adjustment's own key and original COE or contract.
    /// Both credit and debit data remain available for a full comparison.
    ///
    /// # Errors
    /// Rejects invalid links, service errors or contradictory identities.
    pub fn adjustment_status(
        self,
        coe: Coe,
        original: AdjustmentFor,
        r: &ws::LpgAjusteConsReturnType,
    ) -> Result<Status, Error> {
        errors(&r.errores, &r.errores_formato)?;
        let Some(a) = &r.ajuste_unificado else {
            return Ok(Status::Pending);
        };
        self.verify(a.pto_emision, a.nro_orden)?;
        let matches = match original {
            AdjustmentFor::Settlement(n) => coe.0 != n.0 && a.coe_ajustado == Some(n.0),
            AdjustmentFor::Contract(n) => n > 0 && a.nro_contrato == Some(n),
        };
        if !matches || a.coe != Some(coe.0) {
            return Err(Error::Invalid("ajuste"));
        }
        status(a.estado.as_deref())
    }
}

/// The operation requested against the latest certificate snapshot.
#[derive(Clone, Copy)]
#[non_exhaustive]
pub enum CertificateAction<'a> {
    /// Depositary requests cancellation.
    Request(&'a ws::CgSolicitarAnulacion),
    /// Depositor confirms a pending cancellation.
    Confirm(&'a ws::CgConfirmarAnulacion),
}

/// Original reference of a unified adjustment.
#[derive(Clone, Copy)]
#[non_exhaustive]
pub enum AdjustmentFor {
    /// The COE of an earlier settlement.
    Settlement(Coe),
    /// A positive contract number.
    Contract(i64),
}

/// An acknowledgement does not replace the independent AN status read.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
#[must_use]
pub enum Cancellation {
    /// Missing acknowledgement or code.
    Pending,
    /// A request was accepted. The cancellation may still be pending.
    Accepted,
    /// An R response included business errors. Recheck the current state.
    Rejected,
}

impl Coe {
    /// Read an adjustment using its own COE.
    pub fn adjustment(self) -> ws::AjusteXCoeConsultar {
        ws::AjusteXCoeConsultar {
            coe: self.0,
            pdf: None,
        }
    }

    /// Check a primary or secondary cancellation response (manual §§2.4.6, 2.4.31).
    ///
    /// # Errors
    /// Rejects contradictory acknowledgements, differing COEs or format errors.
    pub fn cancellation(self, r: &ws::LpgAnulacionReturnType) -> Result<Cancellation, Error> {
        errors(&None, &r.errores_formato)?;
        let Some(code) = r.coe else {
            return Ok(Cancellation::Pending);
        };
        if code != self.0 {
            return Err(Error::Invalid("coe"));
        }
        let reported = r.errores.as_ref().is_some_and(|e| !e.error.is_empty());
        match (r.resultado.as_deref(), reported) {
            (Some("A"), false) => Ok(Cancellation::Accepted),
            (Some("R"), true) => Ok(Cancellation::Rejected),
            (None, _) => Ok(Cancellation::Pending),
            _ => Err(Error::Invalid("resultado")),
        }
    }
}

/// Recover every distinct COE attached to one independently scoped contract.
/// The reply does not repeat the contract, buyer, seller or grain identifiers.
///
/// # Errors
/// Rejects service errors, repeated COEs and invalid identifiers.
pub fn contract_codes(r: &ws::LpgLiqPorContratoConsReturnType) -> Result<Vec<Coe>, Error> {
    errors(&r.errores, &r.errores_formato)?;
    let mut seen = BTreeSet::new();
    let Some(codes) = &r.coe_relacionados else {
        return Ok(Vec::new());
    };
    codes
        .coe
        .iter()
        .map(|&n| {
            if !seen.insert(n) {
                return Err(Error::Invalid("coeRelacionados"));
            }
            Coe::try_from(n)
        })
        .collect()
}
