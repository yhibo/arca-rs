//! Single-item confirmations for dedicated intermediary roles only.
//! Both services can move available invoices to pending on retrieval.
//! Never poll the available queue as a read-only health check.

use super::{
    Error, Evidence, Outcome, Plan, Role, UNRESOLVED, fixed, invoice_id, iso, outcome, party_cuit,
};
use arca_rs::services::{wsfecredagente as adc, wsfecredsca as sca};

const PENDING: &str = "P";
const INELIGIBLE: Error = Error::new(
    "factura",
    "expected a verified pending invoice already fetched by this intermediary",
);

/// Explicit decision by the collective depository on one pending item.
pub enum AgentDecision<'a> {
    /// Accept this item.
    Accept,
    /// Reject using one reason from this agent's current authorized catalog.
    Reject {
        /// Reason code.
        code: i16,
        /// Current response, in the numeric or numeric-with-description format.
        catalog: &'a adc::ObtenerMotivosRechazoResponse,
    },
}

fn reason(code: i16, source: &adc::ObtenerMotivosRechazoResponse) -> Result<i16, Error> {
    let bad = Error::new("codRechazo", "invalid or unverified agent reason");
    let r = &source.resultado;
    let list = r.parametros.as_ref().ok_or(bad)?;
    if r.errores.is_some()
        || r.errores_formato.is_some()
        || code <= 0
        || list.parametros_tipo_codigos_descripciones_string.is_some()
        || list.parametros_tipo_codigos_string.is_some()
    {
        return Err(bad);
    }
    let expected = i64::from(code);
    let count = match (
        &list.parametros_tipo_codigos,
        &list.parametros_tipo_codigos_descripciones,
    ) {
        (Some(rows), None) => rows.codigo.iter().filter(|&&v| v == expected).count(),
        (None, Some(rows)) => rows
            .codigo_descripcion
            .iter()
            .filter(|v| v.codigo == expected)
            .count(),
        _ => return Err(bad),
    };
    if count != 1 {
        return Err(bad);
    }
    Ok(code)
}

fn parties(seller: i64, buyer: i64, kind: i16, point: i32, number: i64) -> Result<(), Error> {
    invoice_id(seller, kind, point, number)?;
    party_cuit(buyer)?;
    if buyer == seller {
        return Err(INELIGIBLE);
    }
    Ok(())
}

impl Evidence {
    /// Confirm receipt of one previously retrieved, pending SCA invoice.
    /// Verify source, operator and receipt of the entire document externally.
    ///
    /// # Errors
    /// Rejects non-SCA roles, missing receipt evidence and invalid keys.
    pub fn receive_sca(
        &self,
        row: &sca::FacturaType,
    ) -> Result<Plan<'_, sca::ConfirmarRecepcionFacturas>, Error> {
        self.role(Role::OpenCirculation)?;
        let id = &row.id_factura;
        parties(
            id.cuit_emisor,
            row.cuit_comprador,
            id.tipo_cmp,
            id.pto_vta,
            id.nro_cmp,
        )?;
        if row.estado_factura != PENDING
            || row
                .fecha_hora_lectura_sca
                .as_deref()
                .is_none_or(str::is_empty)
            || row.fecha_hora_confirmacion_sca.is_some()
            || fixed(&row.saldo_aceptado, "saldoAceptado")?.cents() == 0
            || iso(Some(&row.fecha_emision))? > iso(Some(&row.fecha_vencimiento_pago))?
        {
            return Err(INELIGIBLE);
        }
        Ok(self.plan(sca::ConfirmarRecepcionFacturas {
            facturas: sca::ArrayFacturasRecibidasType {
                factura: vec![sca::FacturaRecibidaType {
                    id_factura: id.clone(),
                }],
            },
        }))
    }

    /// Prepare an ADC confirmation only for an item already retrieved by
    /// this agent. Verify operator identity and the open account separately.
    ///
    /// # Errors
    /// Rejects wrong roles, absent evidence and unlisted rejection reasons.
    pub fn confirm_agent(
        &self,
        row: &adc::FacturaInformadaType,
        decision: AgentDecision<'_>,
    ) -> Result<Plan<'_, adc::ConfirmarFacturasInformadas>, Error> {
        self.role(Role::Depository)?;
        let id = &row.id_factura;
        parties(
            id.cuit_emisor,
            row.cuit_comprador,
            id.tipo_cmp,
            id.pto_vta,
            id.nro_cmp,
        )?;
        if row.estado_informe != PENDING
            || row
                .fecha_hora_lectura_agente
                .as_deref()
                .is_none_or(str::is_empty)
            || row.fecha_hora_confirmacion_agente.is_some()
            || row.cuenta_agente.cuit_titular != id.cuit_emisor
            || row.cuenta_agente.cuenta_id.trim().is_empty()
            || fixed(&row.saldo_negociable, "saldoNegociable")?.cents() == 0
            || iso(Some(&row.fecha_emision))? > iso(Some(&row.fecha_vencimiento_pago))?
        {
            return Err(INELIGIBLE);
        }
        let (accepted, code) = match decision {
            AgentDecision::Accept => ("S", None),
            AgentDecision::Reject { code, catalog } => ("N", Some(reason(code, catalog)?)),
        };
        Ok(self.plan(adc::ConfirmarFacturasInformadas {
            facturas: adc::ArrayFacturasAConfirmarType {
                factura: vec![adc::FacturaAConfirmarType {
                    id_factura: id.clone(),
                    aceptada: accepted.into(),
                    cod_rechazo: code,
                }],
            },
        }))
    }
}

macro_rules! confirm {
    ($request:ty,$reply:ty) => {
        impl Plan<'_, $request> {
            /// Check the envelope and the exact single result. An approved
            /// confirmation means the selected decision was recorded.
            ///
            /// # Errors
            /// Rejects stale evidence, partial results and identity conflicts.
            pub fn review(&self, reply: &$reply) -> Result<Outcome, Error> {
                self.evidence.current()?;
                let result = &reply.resultado;
                let [sent] = self.request.facturas.factura.as_slice() else {
                    return Err(UNRESOLVED);
                };
                let [row] = result.resultados.resultado.as_slice() else {
                    return Err(UNRESOLVED);
                };
                if result.errores.is_some()
                    || result.errores_formato.is_some()
                    || row.id_factura != sent.id_factura
                {
                    return Err(UNRESOLVED);
                }
                outcome(&row.resultado, row.errores.is_some(), false)
            }
        }
    };
}
confirm!(
    sca::ConfirmarRecepcionFacturas,
    sca::ConfirmarRecepcionFacturasResponse
);
confirm!(
    adc::ConfirmarFacturasInformadas,
    adc::ConfirmarFacturasInformadasResponse
);
