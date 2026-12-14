//! WSCEC continuation by a previously obtained query code.
use super::{Contract, Error, Grant, Profile};
use arca_rs::{Cuit, services::wscec as ws};
use std::collections::BTreeSet;
use time::{Date, macros::format_description};

/// Progress for an existing export query. A finished query can have more pages.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
#[must_use]
pub enum Progress {
    /// The agency is still processing the query. Do not start another query.
    Pending,
    /// A TE page was accepted and another page is available.
    More,
    /// All pages were seen.
    Complete,
    /// The query ended with a CA and explicit error evidence.
    Cancelled,
}

/// A local, sequential WSCEC cursor. Persist accepted pages separately.
/// Data is intentionally excluded from debug logs.
pub struct ExportSearch {
    grant: Grant<Profile>,
    original: ws::DatosConsultaType,
    next: Option<i16>,
    seen: BTreeSet<(i16, i32, i64)>,
}

impl std::fmt::Debug for ExportSearch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ExportSearch([redacted])")
    }
}

impl ExportSearch {
    /// Resume an independently verified query from its first page. Use the
    /// returned Cuit field as part of the saved key. Verify its scope separately.
    ///
    /// # Errors
    /// Rejects other profiles, invalid periods, cancelled queries and incomplete keys.
    pub fn new(grant: Grant<Profile>, original: ws::DatosConsultaType) -> Result<Self, Error> {
        // WSCEC §3.1. The period is expressed as YYYYMM.
        fn period(n: i32) -> bool {
            n > 202001 && n <= 999912 && (1..=12).contains(&(n % 100))
        }
        if !matches!(&grant.key.contract,Contract::Exports(v) if !v.trim().is_empty()) {
            return Err(Error::Transition);
        }
        if !matches!(original.estado.as_str(), "PE" | "TE")
            || original.codigo_consulta <= 0
            || original.cuit.to_string().parse::<Cuit>().is_err()
            || !period(original.periodo_desde)
            || !period(original.periodo_hasta)
            || original.periodo_desde > original.periodo_hasta
            || Date::parse(
                &original.fecha_consulta,
                format_description!("[year]-[month]-[day]"),
            )
            .is_err()
        {
            return Err(Error::Invalid("datosConsulta"));
        }
        Ok(Self {
            grant,
            original,
            next: Some(1),
            seen: BTreeSet::new(),
        })
    }

    /// Prepare the page request under the same profile and schema.
    ///
    /// # Errors
    /// Rejects expired grants and terminal cursors.
    pub fn request(
        &self,
        current: Option<&Grant<Profile>>,
    ) -> Result<ws::ConsultarComprobantesExpoCodigoConsulta, Error> {
        if current != Some(&self.grant) {
            return Err(Error::Transition);
        }
        Ok(ws::ConsultarComprobantesExpoCodigoConsulta {
            codigo_consulta: self.original.codigo_consulta,
            pagina: self.next.ok_or(Error::Transition)?,
        })
    }

    /// Advance only after checking the entire page. The caller retains
    /// all invoices and validates their contents and any error descriptions.
    ///
    /// # Errors
    /// Rejects stale access, unexpected states or pages, mixed query
    /// references and repeated voucher keys, including across pages.
    pub fn accept(
        &mut self,
        current: Option<&Grant<Profile>>,
        reply: &ws::ConsultarComprobantesExpoCodigoConsultaResponse,
    ) -> Result<Progress, Error> {
        let page = self.request(current)?.pagina;
        let r = &reply.consultar_comprobantes_expo_return;
        let meta = r
            .datos_consulta
            .as_ref()
            .ok_or(Error::Invalid("datosConsulta"))?;
        let orig = &self.original;
        if meta.codigo_consulta != orig.codigo_consulta
            || meta.cuit != orig.cuit
            || meta.fecha_consulta != orig.fecha_consulta
            || meta.periodo_desde != orig.periodo_desde
            || meta.periodo_hasta != orig.periodo_hasta
            || r.pagina.is_some_and(|p| p != page)
        {
            return Err(Error::Invalid("datosConsulta/pagina"));
        }
        let rows = r
            .comprobantes_exportacion
            .as_ref()
            .map_or(&[][..], |a| a.comprobante_exportacion.as_slice());
        let errors = r.errores.as_ref().is_some_and(|e| !e.error.is_empty())
            || r.errores_formato
                .as_ref()
                .is_some_and(|e| !e.error_formato.is_empty());
        match meta.estado.as_str() {
            "PE" if orig.estado == "PE" && page == 1 && rows.is_empty() && !errors => {
                return Ok(Progress::Pending);
            }
            "CA" if orig.estado == "PE" && page == 1 && rows.is_empty() && errors => {
                self.next = None;
                return Ok(Progress::Cancelled);
            }
            "TE" if r.pagina == Some(page) && !errors => {}
            _ => return Err(Error::Invalid("estado")),
        }
        let next = match r.hay_mas.as_str() {
            "N" => None,
            "S" if !rows.is_empty() => Some(page.checked_add(1).ok_or(Error::Invalid("pagina"))?),
            _ => return Err(Error::Invalid("hayMas")),
        };
        let mut page_keys = BTreeSet::new();
        for row in rows {
            let key = (row.tipo_comprobante, row.punto_venta, row.numero);
            if key.0 <= 0
                || key.1 <= 0
                || key.2 <= 0
                || self.seen.contains(&key)
                || !page_keys.insert(key)
            {
                return Err(Error::Invalid("comprobanteExportacion"));
            }
        }
        self.seen.extend(page_keys);
        self.next = next;
        Ok(if next.is_some() {
            Progress::More
        } else {
            Progress::Complete
        })
    }
}
