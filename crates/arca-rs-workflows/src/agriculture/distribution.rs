//! Role and status checks for selected delivery note and tobacco operations.
//! Always pin the issuer and authorization scope outside these helpers.
use super::{
    Cuit, DeliveryNote, Error, id, wsremazucar as sugar, wsremcarne as meat, wsremharina as flour,
    wstabaco as tobacco,
};
use std::collections::BTreeSet;

/// The pending authorization codes reviewed by the application for WSREMCARNE.
/// Retrieve them from consultarTiposEstado and check their meaning before use.
pub struct PendingCodes<'a> {
    /// Pending authorization by the merchandise owner.
    pub owner: &'a str,
    /// Pending authorization by the depositary.
    pub depositary: &'a str,
}

impl DeliveryNote {
    fn verify(self, code: i64, request: Option<i64>, target: i64) -> Result<(), Error> {
        if code <= 0
            || target != code
            || self.code.is_some_and(|n| code != n)
            || (self.request.is_some() && self.request != request)
        {
            return Err(Error::Invalid("codRemito/idReq"));
        }
        Ok(())
    }

    /// Verify a flour cancellation by the issuer before issuance. Only the PEM
    /// case documented in the example in §2.5.5 is supported.
    ///
    /// # Errors
    /// Rejects unrelated references, errors, other actors or an existing authorization.
    pub fn flour_cancellation(
        self,
        actor: &Cuit,
        reply: &flour::ConsultarRemitoResponse,
        command: &flour::AnularRemito,
    ) -> Result<(), Error> {
        let r = &reply.consultar_remito_return;
        let output = r
            .remito_output
            .as_ref()
            .ok_or(Error::Invalid("remitoOutput"))?;
        self.verify(output.cod_remito, output.id_req_cliente, command.cod_remito)?;
        if r.array_errores.is_some()
            || r.array_errores_formato.is_some()
            || output.cuit_emisor != id(actor)?
            || output.estado_remito != "PEM"
            || output.datos_aut_afip.is_some()
        {
            return Err(Error::Transition);
        }
        Ok(())
    }

    /// Verify an issuer correction of a nonvalidated sugar note (§23).
    /// The approval of the read itself does not validate the delivery note.
    ///
    /// # Errors
    /// Rejects unsuccessful lookups, mismatches and states other than NCO.
    pub fn sugar_correction(
        self,
        actor: &Cuit,
        reply: &sugar::ConsultarRemitoResponse,
        command: &sugar::CorregirConvalidacionEmisor,
    ) -> Result<(), Error> {
        let r = &reply.consultar_remito_return;
        let output = r.remito.as_ref().ok_or(Error::Invalid("remito"))?;
        self.verify(output.cod_remito, output.id_request, command.cod_remito)?;
        if r.resultado != "A"
            || r.array_errores.is_some()
            || r.array_errores_formato.is_some()
            || output.cuit_emisor != id(actor)?
            || output.estado != "NCO"
        {
            return Err(Error::Transition);
        }
        Ok(())
    }

    /// Check who may approve or deny an unissued meat note (§2.5.4).
    /// An authenticated issuer and point of issue scope are required because
    /// this lookup does not echo the issuer CUIT.
    ///
    /// # Errors
    /// Rejects unknown or ambiguous roles, errors, issued notes and mismatches.
    pub fn meat_authorization(
        self,
        actor: &Cuit,
        point: i32,
        codes: PendingCodes<'_>,
        reply: &meat::ConsultarRemitoResponse,
        command: &meat::AutorizarRemito,
    ) -> Result<(), Error> {
        let r = &reply.consultar_remito_return;
        let row = r.remito.as_ref().ok_or(Error::Invalid("remito"))?;
        self.verify(
            row.cod_remito.ok_or(Error::Invalid("codRemito"))?,
            r.id_req,
            command.cod_remito,
        )?;
        if codes.owner.trim().is_empty()
            || codes.depositary.trim().is_empty()
            || codes.owner == codes.depositary
        {
            return Err(Error::Catalog("estado"));
        }
        let role = match row.estado.as_deref() {
            Some(v) if v == codes.owner => row.cuit_titular_mercaderia,
            Some(v) if v == codes.depositary => row.cuit_depositario,
            _ => return Err(Error::Transition),
        };
        if r.array_errores.is_some()
            || r.array_errores_formato.is_some()
            || row.datos_emision.is_some()
            || point <= 0
            || row.punto_emision != Some(point)
            || role != Some(id(actor)?)
            || !matches!(command.estado.as_str(), "A" | "D")
        {
            return Err(Error::Transition);
        }
        Ok(())
    }
}

/// Check a decision on a pending tobacco ownership change without physical
/// movement (WSTABACO §2.4.11). A third-party request can require the seller's
/// decision first and the buyer's later. Re-read before either decision.
///
/// # Errors
/// Rejects stale or terminal requests, wrong actors, duplicate CATHEs,
/// inconsistent parties, and mismatched voucher or economic data.
pub fn ownership_decision(
    actor: &Cuit,
    original: &tobacco::SolicitarCambioTitularSinMovFisico,
    lookup: &tobacco::ConsultarSolicitudCambioTitular,
    reply: &tobacco::ConsultarSolicitudCambioTitularResponse,
    decision: &tobacco::ConfirmarCambioTitularSinMovFisico,
) -> Result<(), Error> {
    if lookup.id_solicitud <= 0
        || reply.id_solicitud != lookup.id_solicitud
        || decision.id_solicitud != lookup.id_solicitud
        || reply.errores.is_some()
        || !matches!(decision.confirma.as_str(), "S" | "N")
    {
        return Err(Error::Transition);
    }
    let required = match reply.estado.as_deref() {
        Some("PC") => original.cuit_comprador,
        Some("PV") => original.cuit_vendedor,
        _ => return Err(Error::Transition),
    };
    if required != id(actor)?
        || reply.cuit_comprador != Some(original.cuit_comprador)
        || reply.cuit_vendedor != Some(original.cuit_vendedor)
    {
        return Err(Error::Transition);
    }
    let codes = &original.array_cathes.cathe;
    let mut unique = BTreeSet::new();
    if codes.is_empty()
        || codes.iter().any(|&n| n <= 0 || !unique.insert(n))
        || reply.array_cathes.as_ref() != Some(&original.array_cathes)
        || reply.fecha_cambio.as_ref() != Some(&original.fecha_cambio)
        || reply.modo_factura.as_ref() != Some(&original.modo_factura)
        || reply.tipo_comprobante.as_ref() != Some(&original.tipo_comprobante)
        || reply.punto_venta != Some(original.punto_venta)
        || reply.numero_comprobante != Some(original.numero_comprobante)
        || reply.importe_neto_gravado.as_ref() != Some(&original.importe_neto_gravado)
        || reply.importe_total.as_ref() != Some(&original.importe_total)
    {
        return Err(Error::Invalid("solicitud"));
    }
    Ok(())
}
