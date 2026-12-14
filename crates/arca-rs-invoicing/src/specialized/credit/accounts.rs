//! Registry details, histories and explicit role-bound lifecycle actions.

use super::{
    Amount, Channel, Error, Evidence, Outcome, Plan, Role, UNRESOLVED, WRONG_ROLE, code_id, fixed,
    id, invoice_id, iso, issuer, known_state, outcome, party_cuit, series, text, ws,
};
use arca_rs::Cuit;
use std::{collections::BTreeSet, fmt};

const INVALID_STATE: Error = Error::new(
    "estadoCtaCte",
    "unsupported account state, balance or transfer option",
);
const BAD_CATALOG: Error = Error::new("catalog", "expected one verified current catalog row");
const TEXT_LIMIT: usize = 250;

/// Account details matched to a specific invoice and authorized party.
/// The fresh, original reply remains available to the caller for audit.
pub struct Account<'e, 'r> {
    pub(super) evidence: &'e Evidence,
    pub(super) data: &'r ws::CuentaCorrienteType,
}

impl fmt::Debug for Account<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Account([redacted])")
    }
}

impl Evidence {
    /// Prepare a lookup by full invoice identity. The account and voucher keys
    /// are alternative schema branches and are never sent together.
    ///
    /// # Errors
    /// Rejects stale evidence, intermediary roles and invalid invoice identities.
    pub fn account(
        &self,
        invoice: &ws::IdComprobanteType,
    ) -> Result<Plan<'_, ws::ConsultarCtaCte>, Error> {
        self.party()?;
        invoice_id(
            invoice.cuit_emisor,
            invoice.cod_tipo_cmp,
            invoice.pto_vta,
            invoice.nro_cmp,
        )?;
        if (self.role == Role::Issuer) != (invoice.cuit_emisor == issuer(&self.scope)?) {
            return Err(WRONG_ROLE);
        }
        Ok(self.plan(ws::ConsultarCtaCte {
            id_cta_cte: ws::IdCtaCteType {
                id_factura: Some(invoice.clone()),
                cod_cta_cte: None,
            },
        }))
    }
}

impl<'e> Plan<'e, ws::ConsultarCtaCte> {
    /// Recover a full account, checking the submitted identity, both parties,
    /// authorization data, opening amount and all associated note identities.
    ///
    /// # Errors
    /// Rejects stale, inconsistent, missing or unauthorized results.
    pub fn recover<'r>(
        &self,
        reply: &'r ws::ConsultarCtaCteResponse,
    ) -> Result<Account<'e, 'r>, Error> {
        self.evidence.current()?;
        let r = &reply.consultar_cta_cte_return;
        let account = r.cta_cte.as_ref().ok_or(UNRESOLVED)?;
        let bill = &account.factura;
        let invoice = id(bill);
        let owner = issuer(&self.evidence.scope)?;
        party_cuit(bill.cuit_receptor)?;
        super::check_registry_row(bill)?;
        super::super::currency(
            Some(&account.cod_moneda),
            Some(&account.cotizacion_moneda_ult),
            None,
        )?;
        if r.array_errores.is_some()
            || r.array_errores_formato.is_some()
            || r.array_observaciones.is_some()
            || self.request.id_cta_cte.id_factura.as_ref() != Some(&invoice)
            || account.cod_cta_cte <= 0
            || bill.cod_cta_cte != account.cod_cta_cte
            || bill.cuit_receptor == bill.cuit_emisor
            || (self.evidence.role == Role::Buyer && bill.cuit_receptor != owner)
            || !known_state(&account.estado_cta_cte.estado)
            || account.cod_moneda != bill.cod_moneda
            || iso(bill.fecha_ven_pago.as_deref())? < iso(Some(&bill.fecha_emision))?
            || fixed(&account.importe_inicial, "importeInicial")?
                != fixed(&bill.importe_total, "importeTotal")?
        {
            return Err(UNRESOLVED);
        }
        Channel::parse(bill.opcion_transferencia.as_deref())?;
        if let Some(notes) = &account.array_notas_dc_asociadas {
            let mut seen = BTreeSet::new();
            let class = super::INVOICES
                .iter()
                .position(|&v| v == bill.cod_tipo_cmp)
                .ok_or(UNRESOLVED)?;
            if notes.comprobante.is_empty() {
                return Err(UNRESOLVED);
            }
            for n in &notes.comprobante {
                super::check_registry_row(n)?;
                if ![super::CREDITS[class], super::DEBITS[class]].contains(&n.cod_tipo_cmp)
                    || n.cod_cta_cte != bill.cod_cta_cte
                    || n.cuit_emisor != bill.cuit_emisor
                    || n.cuit_receptor != bill.cuit_receptor
                    || n.cod_moneda != bill.cod_moneda
                    || n.id_comprobante_asociado.as_ref() != Some(&invoice)
                    || iso(Some(&n.fecha_emision))? < iso(Some(&bill.fecha_emision))?
                    || !seen.insert((n.cod_tipo_cmp, n.ptovta, n.nro_cmp))
                {
                    return Err(UNRESOLVED);
                }
            }
        }
        Ok(Account {
            evidence: self.evidence,
            data: account,
        })
    }
}

fn catalog(
    reply: &ws::ConsultarCodigoDescripcionReturnType,
    code: i16,
) -> Result<ws::CodigoDescripcionType, Error> {
    if reply.array_errores_formato.is_some() {
        return Err(BAD_CATALOG);
    }
    let mut rows = reply
        .array_codigo_descripcion
        .as_ref()
        .ok_or(BAD_CATALOG)?
        .codigo_descripcion
        .iter()
        .filter(|x| x.codigo == code);
    let row = rows.next().ok_or(BAD_CATALOG)?;
    if rows.next().is_some() {
        return Err(BAD_CATALOG);
    }
    text(Some(&row.descripcion), TEXT_LIMIT, "descripcion")?;
    Ok(row.clone())
}

fn reason(
    source: &ws::ConsultarTiposMotivosRechazoResponse,
    code: i16,
    why: &str,
) -> Result<ws::ArrayMotivosRechazoType, Error> {
    let entry = catalog(&source.codigo_descripcion_return, code)?;
    text(Some(why), TEXT_LIMIT, "justificacion")?;
    Ok(ws::ArrayMotivosRechazoType {
        motivo_rechazo: vec![ws::MotivoRechazoType {
            cod_motivo: entry.codigo,
            desc_motivo: entry.descripcion,
            justificacion: why.to_owned(),
        }],
    })
}

impl<'e, 'r> Account<'e, 'r> {
    /// The correlated registry account, including current and accepted balances.
    #[must_use]
    pub fn detail(&self) -> &'r ws::CuentaCorrienteType {
        self.data
    }

    fn key(&self) -> ws::IdCtaCteType {
        code_id(self.data.cod_cta_cte)
    }

    pub(super) fn open_window(&self) -> Result<(), Error> {
        self.evidence.current()?;
        let invoice = &self.data.factura;
        if self.data.estado_cta_cte.estado != "Modificable"
            || !matches!(
                invoice.estado.estado.as_str(),
                "PendienteRecepcion" | "Recepcionado"
            )
            || self.evidence.today < iso(Some(&invoice.fecha_emision))?
            || self.evidence.today > iso(invoice.fecha_ven_acep.as_deref())?
        {
            return Err(INVALID_STATE);
        }
        Ok(())
    }

    fn buyer(&self) -> Result<(), Error> {
        self.evidence.role(Role::Buyer)?;
        self.open_window()?;
        if self.data.factura.estado.estado != "Recepcionado" {
            return Err(INVALID_STATE);
        }
        Ok(())
    }

    fn channel(&self) -> Result<Channel, Error> {
        Channel::parse(self.data.factura.opcion_transferencia.as_deref())
    }

    fn transferable(&self) -> Result<Amount, Error> {
        let a = self.data;
        if self.channel()? != Channel::Adc
            || a.estado_cta_cte.estado != "Aceptada"
            || a.factura.estado.estado != "Aceptado"
            || a.factura.info_transferencia.is_some()
            || self.evidence.today >= iso(a.factura.fecha_ven_pago.as_deref())?
        {
            return Err(INVALID_STATE);
        }
        let balance = fixed(
            a.saldo_aceptado.as_ref().ok_or(INVALID_STATE)?,
            "saldoAceptado",
        )?;
        if balance.cents() == 0 || balance != fixed(&a.saldo, "saldo")? {
            return Err(INVALID_STATE);
        }
        Ok(balance)
    }

    /// Prepare a separate read for the sequence of account states.
    ///
    /// # Errors
    /// Rejects stale evidence.
    pub fn history(&self) -> Result<Plan<'e, ws::ConsultarHistorialEstadosCtaCte>, Error> {
        self.evidence.current()?;
        Ok(self.evidence.plan(ws::ConsultarHistorialEstadosCtaCte {
            id_cta_cte: self.key(),
        }))
    }

    /// Request the associated delivery notes for this account's invoice.
    ///
    /// # Errors
    /// Rejects stale evidence.
    pub fn delivery_notes(&self) -> Result<Plan<'e, ws::ObtenerRemitos>, Error> {
        self.evidence.current()?;
        Ok(self.evidence.plan(ws::ObtenerRemitos {
            id_comprobante: id(&self.data.factura),
        }))
    }

    /// Confirm a simple, positive PES balance. Call only after independently
    /// establishing that no withholdings, adjustments or payments apply.
    /// SCA uses the explicit decision to omit the buyer CBU.
    ///
    /// # Errors
    /// Rejects outstanding notes, non-unit quotes, changed balances, previous
    /// settlement information or an invoice outside its acceptance window.
    pub fn accept(&self, verified_net: Amount) -> Result<Plan<'e, ws::AceptarFeCred>, Error> {
        self.buyer()?;
        let a = self.data;
        if a.cod_moneda != super::PESOS
            || a.array_notas_dc_asociadas.is_some()
            || a.array_retenciones.is_some()
            || a.array_formas_cancelacion.is_some()
            || a.array_ajustes_operacion.is_some()
            || a.saldo_aceptado.is_some()
            || [
                a.importe_cancelado.as_ref(),
                a.importe_embargo_pesos.as_ref(),
                a.importe_total_ret_pesos.as_ref(),
                a.importe_total_notas_dc.as_ref(),
            ]
            .into_iter()
            .flatten()
            .any(|v| fixed(v, "importe").map_or(true, |n| n.cents() != 0))
            || super::super::micros(&a.cotizacion_moneda_ult, 4)? != super::super::MICROS
            || verified_net.cents() == 0
            || fixed(&a.saldo, "saldo")? != verified_net
            || fixed(&a.importe_inicial, "importeInicial")? != verified_net
        {
            return Err(INVALID_STATE);
        }
        Ok(self.evidence.plan(ws::AceptarFeCred {
            id_cta_cte: self.key(),
            array_confirmar_notas_dc: None,
            array_formas_cancelacion: None,
            array_retenciones: None,
            array_ajustes_operacion: None,
            tipo_cancelacion: None,
            importe_cancelado: None,
            importe_total_ret_pesos: None,
            importe_embargo_pesos: None,
            saldo_aceptado: a.saldo.clone(),
            cod_moneda: a.cod_moneda.clone(),
            cotizacion_moneda_ult: a.cotizacion_moneda_ult.clone(),
            informa_cbu: (self.channel()? == Channel::Sca).then(|| "N".to_owned()),
            cbu_comprador: None,
        }))
    }

    /// Prepare a buyer rejection with one currently listed reason.
    ///
    /// # Errors
    /// Rejects missing justification, invalid reasons, wrong role or state.
    pub fn reject(
        &self,
        source: &ws::ConsultarTiposMotivosRechazoResponse,
        code: i16,
        why: &str,
    ) -> Result<Plan<'e, ws::RechazarFeCred>, Error> {
        self.buyer()?;
        Ok(self.evidence.plan(ws::RechazarFeCred {
            id_cta_cte: self.key(),
            array_motivos_rechazo: reason(source, code, why)?,
        }))
    }

    /// Reject one received note from this account before accepting or rejecting
    /// the invoice. Refresh the account after the operation.
    ///
    /// # Errors
    /// Rejects an unrelated or ineligible note, wrong actor or invalid reason.
    pub fn reject_note(
        &self,
        note: &ws::IdComprobanteType,
        source: &ws::ConsultarTiposMotivosRechazoResponse,
        code: i16,
        why: &str,
    ) -> Result<Plan<'e, ws::RechazarNotaDc>, Error> {
        self.buyer()?;
        let eligible = self
            .data
            .array_notas_dc_asociadas
            .as_ref()
            .is_some_and(|rows| {
                rows.comprobante.iter().any(|r| {
                    id(r) == *note
                        && r.estado.estado == "Recepcionado"
                        && r.es_anulacion.as_deref() == Some("N")
                        && r.es_post_aceptacion.as_deref() != Some("S")
                })
            });
        if !eligible {
            return Err(INVALID_STATE);
        }
        Ok(self.evidence.plan(ws::RechazarNotaDc {
            id_comprobante: note.clone(),
            array_motivos_rechazo: reason(source, code, why)?,
        }))
    }

    /// Prepare a buyer's full settlement of an accepted ADC balance. Match the
    /// amount actually paid and a current form of payment from this scope.
    ///
    /// # Errors
    /// Rejects SCA, partial payment, invalid catalog entries and stale state.
    pub fn settle(
        &self,
        paid: Amount,
        forms: &ws::ConsultarTiposFormasCancelacionResponse,
        method: i16,
    ) -> Result<Plan<'e, ws::InformarCancelacionTotalFeCred>, Error> {
        self.evidence.role(Role::Buyer)?;
        if self.transferable()? != paid {
            return Err(INVALID_STATE);
        }
        let row = catalog(&forms.codigo_descripcion_return, method)?;
        Ok(self.evidence.plan(ws::InformarCancelacionTotalFeCred {
            id_cta_cte: self.key(),
            array_formas_cancelacion: ws::ArrayCodigosDescripcionesType {
                codigo_descripcion: vec![row],
            },
            importe_cancelacion: self.data.saldo.clone(),
        }))
    }

    /// Change the seller's channel before acceptance or rejection.
    ///
    /// # Errors
    /// Rejects the current channel, stale evidence or an immutable account.
    pub fn change_channel(
        &self,
        next: Channel,
    ) -> Result<Plan<'e, ws::ModificarOpcionTransferencia>, Error> {
        self.evidence.role(Role::Issuer)?;
        self.open_window()?;
        if next == self.channel()? {
            return Err(INVALID_STATE);
        }
        Ok(self.evidence.plan(ws::ModificarOpcionTransferencia {
            id_cta_cte: self.key(),
            opcion_transferencia: next.code().into(),
        }))
    }

    /// Prepare a report to a verified open ADC account of this seller.
    /// Supply the fresh response from `consultarCuentasEnAgtDptoCltv`.
    ///
    /// # Errors
    /// Rejects wrong channel or state and missing or ambiguous account matches.
    pub fn report_to_agent(
        &self,
        source: &ws::ConsultarCuentasEnAgtDptoCltvResponse,
        agent: &Cuit,
        account: &str,
    ) -> Result<Plan<'e, ws::InformarFacturaAgtDptoCltv>, Error> {
        self.evidence.role(Role::Issuer)?;
        self.transferable()?;
        let r = &source.consultar_cuentas_en_agt_dpto_cltv_return;
        if r.array_errores.is_some()
            || r.array_errores_formato.is_some()
            || r.array_observacion.is_some()
            || account.trim().is_empty()
        {
            return Err(BAD_CATALOG);
        }
        let mut matches = r
            .array_cuentas_en_agente
            .as_ref()
            .ok_or(BAD_CATALOG)?
            .cuenta_en_agente
            .iter()
            .filter(|row| {
                row.cuit_agente.to_string() == agent.as_str() && row.id_cuenta == account
            });
        let row = matches.next().ok_or(BAD_CATALOG)?;
        if matches.next().is_some() {
            return Err(BAD_CATALOG);
        }
        Ok(self.evidence.plan(ws::InformarFacturaAgtDptoCltv {
            id_cta_cte: self.key(),
            cta_agente: row.clone(),
        }))
    }
}

impl Plan<'_, ws::ConsultarHistorialEstadosCtaCte> {
    /// Return the correlated history in server order. Do not infer an
    /// operation's success solely from membership in this list.
    ///
    /// # Errors
    /// Rejects unknown states, missing history and a mismatched account key.
    pub fn review<'a>(
        &self,
        reply: &'a ws::ConsultarHistorialEstadosCtaCteResponse,
    ) -> Result<&'a [ws::EstadoCtaCteType], Error> {
        self.evidence.current()?;
        let r = &reply.consultar_historial_estados_cta_cte_return;
        let history = &r.array_historial_estados.estado_historico;
        if r.id_cta_cte != self.request.id_cta_cte
            || r.array_errores.is_some()
            || r.array_errores_formato.is_some()
            || history.is_empty()
            || history
                .iter()
                .any(|h| !known_state(&h.estado) || h.fecha_hora_estado.trim().is_empty())
        {
            return Err(UNRESOLVED);
        }
        Ok(history)
    }
}

impl Plan<'_, ws::ObtenerRemitos> {
    /// Compare the returned set of identities with verified original remitos.
    /// The service does not echo the requested invoice key.
    ///
    /// # Errors
    /// Rejects missing or duplicated records and any difference in identity.
    pub fn review(
        &self,
        reply: &ws::ObtenerRemitosResponse,
        expected: &[ws::IdComprobanteType],
    ) -> Result<(), Error> {
        self.evidence.current()?;
        let r = &reply.obtener_remitos_return;
        let actual = &r
            .array_ids_remitos
            .as_ref()
            .ok_or(UNRESOLVED)?
            .ids_comprobantes;
        if r.array_errores.is_some()
            || r.array_errores_formato.is_some()
            || expected.is_empty()
            || actual.len() != expected.len()
        {
            return Err(UNRESOLVED);
        }
        for v in expected {
            series(v.pto_vta, v.nro_cmp)?;
            if v.cod_tipo_cmp != super::issue::DELIVERY_NOTE
                || v.cuit_emisor != self.request.id_comprobante.cuit_emisor
            {
                return Err(UNRESOLVED);
            }
        }
        let key = |v: &ws::IdComprobanteType| (v.cuit_emisor, v.cod_tipo_cmp, v.pto_vta, v.nro_cmp);
        let mut ids: BTreeSet<_> = expected.iter().map(key).collect();
        if ids.len() != expected.len() || actual.iter().any(|v| !ids.remove(&key(v))) {
            return Err(UNRESOLVED);
        }
        Ok(())
    }
}

macro_rules! operation {
    ($request:ty,$reply:ty,$field:ident,$id:ident) => {
        impl Plan<'_, $request> {
            /// Correlate the operation result with the submitted key. Consult
            /// the account again before taking another lifecycle action.
            ///
            /// # Errors
            /// Rejects stale, incomplete, conflicting or mismatched responses.
            pub fn review(&self, reply: &$reply) -> Result<Outcome, Error> {
                self.evidence.current()?;
                let result = &reply.$field;
                if result.$id != self.request.$id {
                    return Err(UNRESOLVED);
                }
                outcome(
                    &result.resultado,
                    result.array_errores.is_some(),
                    result.array_errores_formato.is_some(),
                )
            }
        }
    };
}
operation!(
    ws::AceptarFeCred,
    ws::AceptarFeCredResponse,
    operacion_fe_cred_return,
    id_cta_cte
);
operation!(
    ws::RechazarFeCred,
    ws::RechazarFeCredResponse,
    operacion_fe_cred_return,
    id_cta_cte
);
operation!(
    ws::InformarCancelacionTotalFeCred,
    ws::InformarCancelacionTotalFeCredResponse,
    operacion_fe_cred_return,
    id_cta_cte
);
operation!(
    ws::ModificarOpcionTransferencia,
    ws::ModificarOpcionTransferenciaResponse,
    operacion_fe_cred_return,
    id_cta_cte
);
operation!(
    ws::InformarFacturaAgtDptoCltv,
    ws::InformarFacturaAgtDptoCltvResponse,
    operacion_fe_cred_return,
    id_cta_cte
);
operation!(
    ws::RechazarNotaDc,
    ws::RechazarNotaDcResponse,
    rechazar_nota_dc_return,
    id_comprobante
);
