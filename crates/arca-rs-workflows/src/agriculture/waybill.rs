//! WSCPE status evidence and a conservative subset of the transitions in
//! §§2.6–2.9 of the developer manual. This module never issues a command.
use super::{Cuit, Error, Waybill, cpe, fmt, id};
use crate::transition::Grant;
use arca_rs::Environment;

mod destination;
pub use destination::OriginDecision;

// Manual §3.1, pp. 212–214. Use the reviewed catalog as an additional
// restriction. The manual gives inconsistent widths for derivative CTGs.
const ROAD: i16 = 74;
const SHORT_HAUL: i16 = 274;
const RAIL: i16 = 75;
const DG_ROAD: i16 = 284;
const DG_RAIL: i16 = 285;
const DG_DESTINATION: i16 = 286;
const DG_PIPELINE: i16 = 287;
const MAX_BRANCH: i32 = 99_999;
const MAX_ORDER: i32 = 99_999_999;
const PDF_WARNING: &str = "550";

/// The original participants and permitted document types for the lookup.
pub struct Parties<'a> {
    /// Environment of the persisted record.
    pub environment: Environment,
    /// Operator of the destination.
    pub destination: &'a Cuit,
    /// Consignee, which can differ from the destination operator.
    pub consignee: &'a Cuit,
    /// Types verified for this applicant and mode.
    pub types: &'a [i16],
}

/// A snapshot is limited to the document key, parties, status and PDF warning.
/// It does not establish authorization or reconcile quantities and prices.
#[derive(Clone, Eq, PartialEq)]
pub struct Snapshot {
    environment: Environment,
    applicant: i64,
    destination: i64,
    consignee: i64,
    order: cpe::CartaPorte,
    ctg: i64,
    status: String,
    status_since: Option<String>,
    pdf_warning: bool,
}

impl fmt::Debug for Snapshot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Snapshot([redacted])")
    }
}

macro_rules! details {
    ($($name:ident($tipo:pat) => $ty:ident),+ $(,)?) => {
        /// Typed detail from an issue response or a subsequent lookup.
        #[derive(Clone, Copy)]
        #[non_exhaustive]
        pub enum Detail<'a> {
            $(#[doc=concat!("WSCPE ", stringify!($ty), ".")]
            $name(&'a cpe::$ty),)+
        }
        impl Waybill {
            /// Recover the order and CTG together. The applicant is taken
            /// from the saved key because the service does not echo it.
            ///
            /// # Errors
            /// Rejects missing fields, discrepancies, unrelated modes and
            /// errors other than the documented PDF-only warning.
            pub fn correlate(&self, parties: &Parties<'_>, detail: Detail<'_>) -> Result<Snapshot, Error> {
                let (head, dest, consignee, errors) = match detail {
                    $(Detail::$name(r) => {
                        let h = r.cabecera.as_ref().ok_or(Error::Invalid("cabecera"))?;
                        let value = h.tipo_carta_porte.and_then(|v| i16::try_from(v).ok());
                        if !matches!(value, Some($tipo)) { return Err(Error::Catalog("tipoCartaPorte")); }
                        (h, r.destino.as_ref().and_then(|d| d.cuit),
                          r.destinatario.as_ref().and_then(|d| d.cuit), r.errores.as_ref())
                    },)+
                };
                let pdf_warning = errors.is_some_and(|e| !e.error.is_empty());
                if errors.is_some_and(|e| e.error.iter().any(|row| row.codigo != PDF_WARNING)) {
                    return Err(Error::Invalid("errores"));
                }
                let order = cpe::CartaPorte {
                    tipo_cpe: head.tipo_carta_porte.and_then(|v| i16::try_from(v).ok()).ok_or(Error::Invalid("tipoCartaPorte"))?,
                    sucursal: head.sucursal.filter(|v| (1..=MAX_BRANCH).contains(v)).ok_or(Error::Invalid("sucursal"))?,
                    nro_orden: head.nro_orden.and_then(|v| i32::try_from(v).ok()).filter(|v| (1..=MAX_ORDER).contains(v)).ok_or(Error::Invalid("nroOrden"))?,
                };
                let ctg = head.nro_ctg.filter(|v| *v>0).ok_or(Error::Invalid("nroCTG"))?;
                if !parties.types.contains(&order.tipo_cpe) { return Err(Error::Catalog("tipoCartaPorte")); }
                if self.ctg.is_some_and(|n| n!=ctg) || self.order.as_ref().is_some_and(|o| o!=&order) {
                    return Err(Error::Invalid("cartaPorte"));
                }
                let destination = id(parties.destination)?;
                let recipient = id(parties.consignee)?;
                if dest != Some(destination) || consignee != Some(recipient) { return Err(Error::Invalid("destino/destinatario")); }
                let status = head.estado.as_deref().filter(|s| !s.trim().is_empty()).ok_or(Error::Invalid("estado"))?;
                Ok(Snapshot { environment: parties.environment, applicant: self.applicant,
                    destination, consignee: recipient, order, ctg, status: status.to_owned(),
                    status_since: head.fecha_inicio_estado.clone(), pdf_warning })
            }
        }
    }
}

details! {
    Road(ROAD | SHORT_HAUL) => DetalleAutomotorRespuesta,
    Rail(RAIL) => DetalleFerroviariaRespuesta,
    RoadDerivatives(DG_ROAD) => DetalleAutomotorDgRespuesta,
    RailDerivatives(DG_RAIL) => DetalleFerroviariaDgRespuesta,
    Destination(DG_DESTINATION) => DetalleEmisionDestinoDgRespuesta,
    Pipeline(DG_PIPELINE) => DetalleDuctosDgRespuesta,
}

/// Local evidence for a narrowly authorized operation. The application must
/// independently verify the actor, role, exact request and monotonic revision.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Permission<'a> {
    /// The scoped snapshot checked when granting access.
    pub before: &'a Snapshot,
    /// The acting CUIT. A request's cuitSolicitante identifies its applicant.
    pub actor: &'a Cuit,
    /// The exact approved payload.
    pub command: Command<'a>,
}

/// Supported operations. The restrictions intentionally cover a subset of
/// WSCPE. Other roles, document modes and states require separate review.
#[derive(Clone, Copy, Eq, PartialEq)]
#[non_exhaustive]
pub enum Command<'a> {
    /// Destination records arrival.
    Arrive(&'a cpe::ConfirmarArriboCpe),
    /// Destination confirms road unloading.
    FinishRoad(&'a cpe::ConfirmacionDefinitivaCpeAutomotor),
    /// Destination confirms rail unloading.
    FinishRail(&'a cpe::ConfirmacionDefinitivaCpeFerroviaria),
    /// Destination confirms road derivative unloading.
    FinishRoadDerivatives(&'a cpe::ConfirmacionDefinitivaCpeAutomotorDg),
    /// Destination confirms rail derivative unloading.
    FinishRailDerivatives(&'a cpe::ConfirmacionDefinitivaCpeFerroviariaDg),
    /// Destination confirms delivery by pipeline.
    FinishPipeline(&'a cpe::ConfirmacionDefinitivaCpeDuctosDg),
    /// Destination rejects the consignment after arrival.
    Reject(&'a cpe::RechazoCpe),
    /// Destination diverts a road consignment.
    DivertRoad(&'a cpe::DesvioCpeAutomotor),
    /// Applicant records an incident.
    Incident(&'a cpe::InformarContingencia),
    /// Applicant closes or extends a contingency.
    Close(&'a cpe::CerrarContingenciaCpe),
    /// Applicant cancels an active waybill.
    Cancel(&'a cpe::AnularCpe),
    /// Applicant modifies an active pipeline waybill.
    EditPipeline(&'a cpe::EditarCpedgDuctos),
    /// Applicant modifies an active road waybill.
    EditRoad(&'a cpe::EditarCpeAutomotor),
}

/// What to check on the next independent read. A matching status by itself
/// cannot prove a specific edit, extension or diversion.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use]
#[non_exhaustive]
pub enum Expected {
    /// A change of status is expected.
    Status(&'static str),
    /// Compare changed fields as well as the status.
    Details(&'static str),
}

fn reason(code: Option<i64>, note: Option<&str>) -> bool {
    // Manual §§4.3–4.4, “Otro” requires an explanation in this profile.
    match code {
        Some(1 | 2) => true,
        Some(3) => note.is_some_and(|s| !s.trim().is_empty()),
        _ => false,
    }
}

fn incident(kind: i16, r: &cpe::DetalleContingenciaSolicitud) -> bool {
    // Manual §4.2. Pipeline transport does not accept reason B.
    let (allowed, other) = match kind {
        RAIL | DG_RAIL => ("ABCDEFG", "G"),
        DG_PIPELINE => ("ACDEF", "F"),
        _ => ("ABCDEF", "F"),
    };
    r.concepto.len() == 1
        && allowed.contains(&r.concepto)
        && (r.concepto != other
            || r.descripcion
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty()))
}

impl Snapshot {
    /// The service's status code. Unknown values never authorize a transition.
    pub fn status(&self) -> &str {
        &self.status
    }

    /// Whether the service reported the PDF-only warning in §2.6.
    pub fn pdf_warning(&self) -> bool {
        self.pdf_warning
    }

    /// Prepare a follow-up lookup with the CTG obtained from this read.
    pub fn by_ctg(&self) -> Waybill {
        Waybill {
            applicant: self.applicant,
            order: None,
            ctg: Some(self.ctg),
        }
    }

    /// Check a caller-approved operation against the most recent snapshot.
    /// The result is a local prediction for reconciliation. Nothing is sent.
    ///
    /// # Errors
    /// Rejects absent or stale grants, unsupported roles and states, mismatched
    /// orders, reasons and modes, or inconsistent unloading weights.
    pub fn check(
        &self,
        saved: &Grant<Permission<'_>>,
        current: Option<&Grant<Permission<'_>>>,
    ) -> Result<Expected, Error> {
        if saved.key.before != self || current != Some(saved) {
            return Err(Error::Transition);
        }
        let actor = id(saved.key.actor)?;
        let kind = self.order.tipo_cpe;
        let recipient = |applicant, order: &cpe::CartaPorte| {
            self.destination == actor && self.applicant == applicant && &self.order == order
        };
        let applicant = |order: &cpe::CartaPorte| {
            self.applicant == actor && &self.order == order && kind != DG_DESTINATION
        };
        let unloading = |gross: i32, tare: i32| gross > tare && tare >= 0;
        let result = match (self.status(), saved.key.command) {
            ("AC", Command::Arrive(r))
                if recipient(r.solicitud.cuit_solicitante, &r.solicitud.carta_porte) =>
            {
                Expected::Status("CF")
            }
            ("CF", Command::FinishRoad(r))
                if matches!(kind, ROAD | SHORT_HAUL)
                    && recipient(r.solicitud.cuit_solicitante, &r.solicitud.carta_porte)
                    && unloading(
                        r.solicitud.peso_bruto_descarga,
                        r.solicitud.peso_tara_descarga,
                    ) =>
            {
                Expected::Status("CN")
            }
            ("CF", Command::FinishRail(r))
                if kind == RAIL
                    && recipient(r.solicitud.cuit_solicitante, &r.solicitud.carta_porte)
                    && unloading(
                        r.solicitud.peso_bruto_descarga,
                        r.solicitud.peso_tara_descarga,
                    ) =>
            {
                Expected::Status("CN")
            }
            ("CF", Command::FinishRoadDerivatives(r))
                if matches!(kind, DG_ROAD | DG_DESTINATION)
                    && recipient(r.solicitud.cuit_solicitante, &r.solicitud.carta_porte)
                    && unloading(
                        r.solicitud.peso_bruto_descarga,
                        r.solicitud.peso_tara_descarga,
                    ) =>
            {
                Expected::Status("CN")
            }
            ("CF", Command::FinishRailDerivatives(r))
                if kind == DG_RAIL
                    && recipient(r.solicitud.cuit_solicitante, &r.solicitud.carta_porte)
                    && unloading(
                        r.solicitud.peso_bruto_descarga,
                        r.solicitud.peso_tara_descarga,
                    ) =>
            {
                Expected::Status("CN")
            }
            ("CF", Command::FinishPipeline(r))
                if kind == DG_PIPELINE
                    && recipient(r.solicitud.cuit_solicitante, &r.solicitud.carta_porte)
                    && r.solicitud.peso_bruto_descarga > 0 =>
            {
                Expected::Status("CN")
            }
            ("CF", Command::Reject(r))
                if !matches!(kind, DG_DESTINATION | DG_PIPELINE)
                    && recipient(r.solicitud.cuit_solicitante, &r.solicitud.carta_porte)
                    && reason(
                        r.solicitud.rechazo_motivo,
                        r.solicitud.rechazo_observaciones.as_deref(),
                    ) =>
            {
                Expected::Status("RE")
            }
            ("CF", Command::DivertRoad(r))
                if matches!(kind, ROAD | SHORT_HAUL)
                    && recipient(r.solicitud.cuit_solicitante, &r.solicitud.carta_porte)
                    && r.solicitud.destino.cuit.to_string().parse::<Cuit>().is_ok()
                    && r.solicitud.transporte.km_recorrer > 0 =>
            {
                Expected::Details("AC")
            }
            ("AC", Command::Incident(r))
                if applicant(&r.solicitud.carta_porte)
                    && incident(kind, &r.solicitud.contingencia) =>
            {
                Expected::Status("CO")
            }
            ("CO", Command::Close(r)) if applicant(&r.solicitud.carta_porte) => {
                let req = &r.solicitud;
                match (
                    req.concepto.as_str(),
                    &req.reactivacion_destino,
                    &req.motivo_desactivacion_cp,
                ) {
                    ("A", Some(_), None) => Expected::Status("AC"),
                    ("B", None, None) => Expected::Details("CO"),
                    ("C", None, Some(reason))
                        if matches!(reason.concepto.as_str(), "A" | "B")
                            || (reason.concepto == "C"
                                && reason
                                    .descripcion
                                    .as_deref()
                                    .is_some_and(|s| !s.trim().is_empty())) =>
                    {
                        Expected::Status("DE")
                    }
                    _ => return Err(Error::Transition),
                }
            }
            ("AC", Command::Cancel(r))
                if applicant(&r.solicitud.carta_porte)
                    && reason(
                        r.solicitud.anulacion_motivo,
                        r.solicitud.anulacion_observaciones.as_deref(),
                    ) =>
            {
                Expected::Status("AN")
            }
            ("AC", Command::EditPipeline(r))
                if kind == DG_PIPELINE
                    && actor == self.applicant
                    && r.solicitud.nro_ctg == self.ctg =>
            {
                Expected::Details("AC")
            }
            ("AC", Command::EditRoad(r))
                if matches!(kind, ROAD | SHORT_HAUL)
                    && actor == self.applicant
                    && r.solicitud.nro_ctg == self.ctg =>
            {
                Expected::Details("AC")
            }
            _ => return Err(Error::Transition),
        };
        Ok(result)
    }
}
