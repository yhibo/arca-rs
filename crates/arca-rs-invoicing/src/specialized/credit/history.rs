//! Compare the two WSFECRED histories with a fresh, correlated account.
//! See WSFECRED 2.0.3, sections 2.4.19, 2.4.20 and 3.1.

use super::{Account, Error, Plan, UNRESOLVED, id, ws};
use std::cmp::Ordering;
use time::{
    OffsetDateTime, PrimitiveDateTime, format_description::well_known::Rfc3339,
    macros::format_description,
};

impl<'e> Account<'e, '_> {
    /// Request the history of the main credit invoice in this account.
    ///
    /// # Errors
    /// Rejects stale evidence.
    pub fn invoice_history(
        &self,
    ) -> Result<Plan<'e, ws::ConsultarHistorialEstadosComprobante>, Error> {
        self.evidence.current()?;
        Ok(self
            .evidence
            .plan(ws::ConsultarHistorialEstadosComprobante {
                id_comprobante: id(&self.data.factura),
            }))
    }

    /// Check both histories against the latest account detail, independently
    /// of response order. Use fresh replies for this exact scope. A match
    /// cannot establish the cause of a transition or prove funds moved.
    ///
    /// # Errors
    /// Rejects unmatched keys, missing or unknown states, a newer event, an
    /// ambiguous latest event or incompatible timestamps within a history.
    pub fn reconcile_histories(
        &self,
        account: &ws::ConsultarHistorialEstadosCtaCteResponse,
        invoice: &ws::ConsultarHistorialEstadosComprobanteResponse,
    ) -> Result<(), Error> {
        let states = self.history()?.review(account)?;
        let current = &self.data.estado_cta_cte;
        check_latest(
            &current.estado,
            &current.fecha_hora_estado,
            states
                .iter()
                .map(|s| (s.estado.as_str(), s.fecha_hora_estado.as_str())),
        )?;
        let states = self.invoice_history()?.review(invoice)?;
        let current = &self.data.factura.estado;
        check_latest(
            &current.estado,
            &current.fecha_hora_estado,
            states
                .iter()
                .map(|s| (s.estado.as_str(), s.fecha_hora_estado.as_str())),
        )
    }
}

impl Plan<'_, ws::ConsultarHistorialEstadosComprobante> {
    /// Return the invoice states in server order after checking the invoice
    /// identity and response envelope. Use [`Account::reconcile_histories`]
    /// to check the current state and the movement timestamps as well.
    ///
    /// # Errors
    /// Rejects stale evidence, service errors, mismatched invoice keys,
    /// unrecognized states, empty history or missing timestamps.
    pub fn review<'r>(
        &self,
        reply: &'r ws::ConsultarHistorialEstadosComprobanteResponse,
    ) -> Result<&'r [ws::EstadoCmpType], Error> {
        self.evidence.current()?;
        let r = &reply.consultar_historial_estados_comprobante_return;
        let rows = &r.array_historial_estados.estado_historico;
        if r.id_comprobante != self.request.id_comprobante
            || r.array_errores.is_some()
            || r.array_errores_formato.is_some()
            || rows.is_empty()
            || rows.iter().any(|row| {
                row.fecha_hora_estado.trim().is_empty()
                    || !matches!(
                        row.estado.as_str(),
                        "PendienteRecepcion"
                            | "Recepcionado"
                            | "Aceptado"
                            | "Rechazado"
                            | "InformadaAgDpto"
                    )
            })
        {
            return Err(UNRESOLVED);
        }
        Ok(rows)
    }
}

// xs:dateTime can carry an offset or omit it. Never silently assign a time
// zone to a local value when the other timestamp has an explicit offset.
enum Stamp {
    Local(PrimitiveDateTime),
    Zoned(OffsetDateTime),
}

fn stamp(raw: &str) -> Result<Stamp, Error> {
    const NANOSECOND_DIGITS: usize = 9;
    if let Some((_, fraction)) = raw.split_once('.')
        && fraction.bytes().take_while(u8::is_ascii_digit).count() > NANOSECOND_DIGITS
    {
        return Err(UNRESOLVED);
    }
    if let Ok(timestamp) = OffsetDateTime::parse(raw, &Rfc3339) {
        return Ok(Stamp::Zoned(timestamp));
    }
    let format = if raw.contains('.') {
        format_description!("[year]-[month]-[day]T[hour]:[minute]:[second].[subsecond]")
    } else {
        format_description!("[year]-[month]-[day]T[hour]:[minute]:[second]")
    };
    PrimitiveDateTime::parse(raw, format)
        .map(Stamp::Local)
        .map_err(|_| UNRESOLVED)
}

fn check_latest<'a>(
    expected: &str,
    time: &str,
    rows: impl Iterator<Item = (&'a str, &'a str)>,
) -> Result<(), Error> {
    let current = stamp(time)?;
    let mut found = false;
    for (state, time) in rows {
        let order = match (stamp(time)?, &current) {
            (Stamp::Local(a), Stamp::Local(b)) => a.cmp(b),
            (Stamp::Zoned(a), Stamp::Zoned(b)) => a.cmp(b),
            _ => return Err(UNRESOLVED),
        };
        match order {
            Ordering::Less => {}
            Ordering::Equal if state == expected && !found => found = true,
            _ => return Err(UNRESOLVED),
        }
    }
    if found { Ok(()) } else { Err(UNRESOLVED) }
}
