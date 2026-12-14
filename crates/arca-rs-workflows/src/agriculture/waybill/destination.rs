//! Destination-initiated derivative waybills. The destination plant holder
//! requests issuance. The origin decides while the application remains in PO.
//! See WSCPE §§2.10.50–52, 2.10.56 and the CPEDG presentation, page 7.
use super::{Cuit, DG_DESTINATION, Error, Expected, MAX_BRANCH, MAX_ORDER, Waybill, cpe, id};

/// Decision by the origin plant for a destination-initiated waybill.
#[derive(Clone, Copy)]
#[non_exhaustive]
pub enum OriginDecision<'a> {
    /// The origin agrees to issuance.
    Accept(&'a cpe::AceptarEmisionDestinoDg),
    /// The origin declines issuance. This differs from rejection after arrival.
    Decline(&'a cpe::RechazarEmisionDestinoDg),
}

impl Waybill {
    /// Bind the destination holder, order and request for a type 286 waybill.
    /// Supply a by-order key under the verified destination holder. This
    /// narrow profile requires the holder to be the destination CUIT.
    /// Independently check plant registrations, SISA eligibility and grants.
    ///
    /// # Errors
    /// Rejects a different issuer, document, branch or order and incomplete
    /// plant, party or cargo identity.
    pub fn check_destination_issue(
        &self,
        holder: &Cuit,
        request: &cpe::AutorizarCpeEmisionDestinoDg,
    ) -> Result<(), Error> {
        let order = self.order.as_ref().ok_or(Error::Invalid("cartaPorte"))?;
        let q = &request.solicitud;
        let h = &q.cabecera;
        if self.applicant != id(holder)? || q.destino.cuit != self.applicant {
            return Err(Error::Transition);
        }
        if order.tipo_cpe != DG_DESTINATION
            || h.tipo_cp != order.tipo_cpe
            || h.sucursal != order.sucursal
            || h.nro_orden != order.nro_orden
            || h.sucursal > MAX_BRANCH
            || h.nro_orden > MAX_ORDER
        {
            return Err(Error::Invalid("cabecera"));
        }
        // Manual §3.1, pp. 212 and 216.
        const MAX_PLANT: i32 = 999_999;
        const MAX_KG: i32 = 88_000;
        if !(1..=MAX_PLANT).contains(&q.origen.planta)
            || !(1..=MAX_PLANT).contains(&q.destino.planta)
            || [q.origen.cuit_origen, q.destinatario.cuit]
                .iter()
                .any(|n| n.to_string().parse::<Cuit>().is_err())
        {
            return Err(Error::Invalid("origen/destino"));
        }
        let load = &q.datos_carga;
        if load.peso_tara < 0
            || load.peso_bruto <= load.peso_tara
            || load.peso_bruto > MAX_KG
            || !(0..=999).contains(&load.cod_derivado_granario)
            || !(0..=99).contains(&load.cod_grano)
            || !(1..=99).contains(&load.tipo_embalaje)
            || !(1..=9).contains(&load.unidad_medida)
        {
            return Err(Error::Invalid("datosCarga"));
        }
        Ok(())
    }

    /// Check the origin's decision against the saved type 286 request, a
    /// fresh detailed PO response and a unique entry in the origin's pending
    /// list. The projected status must be confirmed on an independent read.
    /// A pending entry need not have a CTG. Confirm the CTG after activation.
    ///
    /// # Errors
    /// Rejects mismatches in the order, origin, destination, consignee, cargo
    /// or transport, unresolved errors and unrelated or stale decisions.
    pub fn check_origin_decision(
        &self,
        origin: &Cuit,
        request: &cpe::AutorizarCpeEmisionDestinoDg,
        detail: &cpe::DetalleEmisionDestinoDgRespuesta,
        query: &cpe::ConsultarCpeEmitidasDestinoDgPendientesActivacion,
        pending: &cpe::ConsultarCpeEmitidasDestinoDgPendientesActivacionResponse,
        command: OriginDecision<'_>,
    ) -> Result<Expected, Error> {
        let (order, applicant, destination, expected) = match command {
            OriginDecision::Accept(r) => (
                &r.solicitud.carta_porte,
                r.solicitud.cuit_solicitante,
                r.solicitud.cuit_destino,
                Expected::Status("AC"),
            ),
            OriginDecision::Decline(r) => (
                &r.solicitud.carta_porte,
                r.solicitud.cuit_solicitante,
                r.solicitud.cuit_destino,
                Expected::Status("IN"),
            ),
        };
        let q = &request.solicitud;
        let holder = detail
            .destino
            .as_ref()
            .and_then(|d| d.cuit_titular_planta)
            .ok_or(Error::Invalid("cuitTitularPlanta"))?
            .to_string()
            .parse()
            .map_err(|_| Error::Invalid("cuitTitularPlanta"))?;
        self.check_destination_issue(&holder, request)?;
        if self.order.as_ref() != Some(order)
            || self.applicant != applicant
            || destination != q.destino.cuit
            || id(origin)? != q.origen.cuit_origen
            || query.solicitud.planta != q.origen.planta
        {
            return Err(Error::Transition);
        }
        let rows = &pending.respuesta;
        if detail.errores.is_some() || rows.errores.is_some() {
            return Err(Error::Invalid("errores"));
        }
        let count = rows
            .carta_porte
            .iter()
            .filter(|p| {
                p.tipo_carta_porte == Some(DG_DESTINATION.into())
                    && p.sucursal == Some(order.sucursal)
                    && p.nro_orden == Some(order.nro_orden.into())
                    && p.cuit_solicitante == Some(applicant)
            })
            .count();
        if count != 1 {
            return Err(Error::Invalid("pendientesActivacion"));
        }
        let h = detail.cabecera.as_ref().ok_or(Error::Invalid("cabecera"))?;
        if h.tipo_carta_porte != Some(DG_DESTINATION.into())
            || h.sucursal != Some(order.sucursal)
            || h.nro_orden != Some(order.nro_orden.into())
            || h.estado.as_deref() != Some("PO")
        {
            return Err(Error::Transition);
        }
        if detail.origen.as_ref().is_none_or(|p| {
            p.cuit_origen != Some(q.origen.cuit_origen) || p.planta != Some(q.origen.planta)
        }) || detail
            .destino
            .as_ref()
            .is_none_or(|p| p.cuit != Some(q.destino.cuit) || p.planta != Some(q.destino.planta))
            || detail.destinatario.as_ref().and_then(|p| p.cuit) != Some(q.destinatario.cuit)
        {
            return Err(Error::Invalid("participantes"));
        }
        let participants = detail.intervinientes.as_ref().map(|p| {
            (
                p.cuit_remitente_comercial,
                p.cuit_mercado_a_termino,
                p.cuit_comisionista,
                p.cuit_corredor,
            )
        });
        if participants
            != q.intervinientes.as_ref().map(|p| {
                (
                    p.cuit_remitente_comercial,
                    p.cuit_mercado_a_termino,
                    p.cuit_comisionista,
                    p.cuit_corredor,
                )
            })
        {
            return Err(Error::Invalid("intervinientes"));
        }
        let original = &q.datos_carga;
        let load = detail
            .datos_carga
            .as_ref()
            .ok_or(Error::Invalid("datosCarga"))?;
        if load.cod_grano != Some(original.cod_grano)
            || load.cod_derivado_granario != Some(original.cod_derivado_granario)
            || load.peso_bruto != Some(original.peso_bruto)
            || load.peso_tara != Some(original.peso_tara)
            || load.tipo_embalaje != Some(original.tipo_embalaje)
            || load.otro_embalaje != original.otro_embalaje
            || load.unidad_medida != Some(original.unidad_medida)
            || load.cantidad_unidades.map(i64::from) != original.cantidad_unidades
            || load.kg_litro_m3.map(i64::from) != original.kg_litro_m3
            || load.lote != original.lote
            || load.fecha_lote != original.fecha_lote
        {
            return Err(Error::Invalid("datosCarga"));
        }
        let t = detail
            .transporte
            .as_ref()
            .ok_or(Error::Invalid("transporte"))?;
        let saved = &q.transporte;
        if t.cuit_transportista != saved.cuit_transportista
            || t.dominio != saved.dominio
            || t.fecha_hora_partida != saved.fecha_hora_partida
            || t.km_recorrer != saved.km_recorrer
            || t.cuit_chofer != saved.cuit_chofer
            || t.tarifa != saved.tarifa
            || t.cuit_pagador_flete != Some(saved.cuit_pagador_flete)
            || t.cuit_intermediario_flete != saved.cuit_intermediario_flete
        {
            return Err(Error::Invalid("transporte"));
        }
        Ok(expected)
    }
}
