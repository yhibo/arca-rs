//! Typed, read-only waybill and grain recovery requests.
//! Resolve the actor from server-side grants for the correct environment.
//! No helper in this module issues, confirms or cancels an operation.

use crate::{Error, numeric_cuit as id};
use arca_rs::{
    Cuit,
    services::{wscpe as cpe, wslpg as grain},
};
use std::fmt;

pub mod distribution;
pub mod grains;
pub mod settlements;
pub mod waybill;

fn positive(number: i64, field: &'static str) -> Result<i64, Error> {
    if number > 0 {
        Ok(number)
    } else {
        Err(Error::Invalid(field))
    }
}

/// One correlation key at a time. The two representations cannot be mixed.
#[derive(Clone)]
pub struct Waybill {
    applicant: i64,
    order: Option<cpe::CartaPorte>,
    ctg: Option<i64>,
}

impl fmt::Debug for Waybill {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Waybill([redacted])")
    }
}

macro_rules! standard {
    ($method:ident,$request:ident,$body:ident) => {
        #[doc = concat!("Prepare a typed `",stringify!($request),"` read.")]
        pub fn $method(&self) -> cpe::$request {
            cpe::$request {
                solicitud: cpe::$body {
                    cuit_solicitante: Some(self.applicant),
                    carta_porte: self.order.clone(),
                    nro_ctg: self.ctg,
                },
            }
        }
    };
}

macro_rules! derived {
    ($method:ident,$request:ident,$body:ident) => {
        #[doc = concat!("Prepare `",stringify!($request),"` for a verified plant holder.")]
        ///
        /// # Errors
        /// Returns an error if the participant cannot be encoded.
        pub fn $method(&self, holder: &Cuit) -> Result<cpe::$request, Error> {
            Ok(cpe::$request {
                solicitud: cpe::$body {
                    cuit_solicitante: Some(self.applicant),
                    carta_porte: self.order.clone(),
                    nro_ctg: self.ctg,
                    cuit_titular_planta: Some(id(holder)?),
                },
            })
        }
    };
}

impl Waybill {
    /// Look up a waybill by transport code.
    ///
    /// # Errors
    /// Rejects a nonpositive CTG or an unencodable participant.
    pub fn by_ctg(applicant: &Cuit, ctg: i64) -> Result<Self, Error> {
        Ok(Self {
            applicant: id(applicant)?,
            order: None,
            ctg: Some(positive(ctg, "nroCTG")?),
        })
    }

    /// Look up a waybill by branch, order and a type from the applicable catalog.
    ///
    /// # Errors
    /// Rejects nonpositive fields or an unknown type. Supply an allowed type
    /// list restricted to the intended transport mode and actor.
    pub fn by_order(
        applicant: &Cuit,
        order: cpe::CartaPorte,
        allowed: &[i16],
    ) -> Result<Self, Error> {
        if order.tipo_cpe <= 0 || !allowed.contains(&order.tipo_cpe) {
            return Err(Error::Catalog("tipoCPE"));
        }
        positive(order.sucursal.into(), "sucursal")?;
        positive(order.nro_orden.into(), "nroOrden")?;
        Ok(Self {
            applicant: id(applicant)?,
            order: Some(order),
            ctg: None,
        })
    }

    standard!(road, ConsultarCpeAutomotor, ConsultarAutomotorSolicitud);
    standard!(rail, ConsultarCpeFerroviaria, ConsultarFerroviariaSolicitud);
    standard!(pipeline, ConsultarCpeDuctos, ConsultarDuctosSolicitud);
    derived!(
        road_derivatives,
        ConsultarCpeAutomotorDg,
        ConsultarAutomotorDgSolicitud
    );
    derived!(
        rail_derivatives,
        ConsultarCpeFerroviariaDg,
        ConsultarFerroviariaDgSolicitud
    );
    derived!(
        destination,
        ConsultarCpeEmisionDestinoDg,
        ConsultarEmisionDestinoDgSolicitud
    );
}

/// Grain settlement, adjustment or certification reference.
#[derive(Clone, Copy)]
pub struct GrainOrder {
    branch: i64,
    number: i64,
}

impl fmt::Debug for GrainOrder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GrainOrder([redacted])")
    }
}

impl GrainOrder {
    /// Bind a persisted branch and order number.
    ///
    /// # Errors
    /// Rejects nonpositive identifiers.
    pub fn new(branch: i64, number: i64) -> Result<Self, Error> {
        Ok(Self {
            branch: positive(branch, "ptoEmision")?,
            number: positive(number, "nroOrden")?,
        })
    }
    /// Primary settlement.
    pub fn primary(self) -> grain::LiquidacionXNroOrdenConsultar {
        grain::LiquidacionXNroOrdenConsultar {
            pto_emision: self.branch,
            nro_orden: self.number,
        }
    }
    /// Secondary settlement.
    pub fn secondary(self) -> grain::LsgConsultarXNroOrden {
        grain::LsgConsultarXNroOrden {
            pto_emision: self.branch,
            nro_orden: self.number,
        }
    }
    /// Grain certification.
    pub fn certificate(self) -> grain::CgConsultarXNroOrden {
        grain::CgConsultarXNroOrden {
            pto_emision: self.branch,
            nro_orden: self.number,
        }
    }
}

/// Electronic operation code used by WSLPG.
#[derive(Clone, Copy)]
pub struct Coe(i64);

impl fmt::Debug for Coe {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Coe([redacted])")
    }
}

impl TryFrom<i64> for Coe {
    type Error = Error;
    fn try_from(value: i64) -> Result<Self, Error> {
        positive(value, "coe").map(Self)
    }
}

impl Coe {
    /// Primary settlement without a PDF.
    pub fn primary(self) -> grain::LiquidacionXCoeConsultar {
        grain::LiquidacionXCoeConsultar {
            coe: self.0,
            pdf: None,
        }
    }
    /// Secondary settlement without a PDF.
    pub fn secondary(self) -> grain::LsgConsultarXCoe {
        grain::LsgConsultarXCoe {
            coe: self.0,
            pdf: None,
        }
    }
    /// Grain certification without a PDF.
    pub fn certificate(self) -> grain::CgConsultarXCoe {
        grain::CgConsultarXCoe {
            coe: self.0,
            pdf: None,
        }
    }
}

use arca_rs::services::{
    wslca, wslsp, wsltv, wslum, wsremazucar, wsremcarne, wsremharina, wstabaco,
};

/// Select exactly one delivery-note lookup key. Keep client request IDs
/// isolated by environment, application, service and issuer.
#[derive(Clone, Copy)]
pub struct DeliveryNote {
    code: Option<i64>,
    request: Option<i64>,
}

impl fmt::Debug for DeliveryNote {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeliveryNote([redacted])")
    }
}

macro_rules! delivery {
    ($method:ident,$service:ident,$field:ident) => {
        #[doc=concat!("Prepare `",stringify!($service),"::ConsultarRemito` with one lookup key.")]
        pub fn $method(self) -> $service::ConsultarRemito {
            $service::ConsultarRemito {
                cod_remito: self.code,
                $field: self.request,
                tipo_comprobante: None,
                punto_emision: None,
                nro_comprobante: None,
                cuit_emisor: None,
            }
        }
    };
}

impl DeliveryNote {
    /// Look up an issued delivery note.
    ///
    /// # Errors
    /// Rejects nonpositive codes.
    pub fn by_code(code: i64) -> Result<Self, Error> {
        Ok(Self {
            code: Some(positive(code, "codRemito")?),
            request: None,
        })
    }
    /// Recover by original client request after an uncertain result.
    ///
    /// # Errors
    /// Rejects nonpositive request identifiers.
    pub fn by_request(request: i64) -> Result<Self, Error> {
        Ok(Self {
            code: None,
            request: Some(positive(request, "idReq")?),
        })
    }
    delivery!(flour, wsremharina, id_req_cliente);
    delivery!(sugar, wsremazucar, id_req_cliente);
    delivery!(meat, wsremcarne, id_req);
}

/// Numbered settlement with a validated, family-specific voucher code.
#[derive(Clone, Copy)]
pub struct Settlement {
    point: i32,
    kind: i16,
    number: i32,
}

impl fmt::Debug for Settlement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Settlement([redacted])")
    }
}

impl Settlement {
    /// Use the accepted codes for the service and grant being queried.
    ///
    /// # Errors
    /// Rejects nonpositive identifiers and types absent from the supplied list.
    pub fn new(point: i32, kind: i16, number: i32, allowed: &[i16]) -> Result<Self, Error> {
        positive(point.into(), "puntoVenta")?;
        positive(number.into(), "nroComprobante")?;
        if kind <= 0 || !allowed.contains(&kind) {
            return Err(Error::Catalog("tipoComprobante"));
        }
        Ok(Self {
            point,
            kind,
            number,
        })
    }

    /// Dairy settlement for the specified buyer, without a PDF.
    ///
    /// # Errors
    /// Rejects an unencodable buyer identifier.
    pub fn dairy(
        self,
        buyer: &Cuit,
    ) -> Result<wslum::ConsultarLiquidacionPorNroComprobante, Error> {
        Ok(wslum::ConsultarLiquidacionPorNroComprobante {
            solicitud: wslum::ConsultarLiquidacionPorNroComprobanteSolicitud {
                cuit_comprador: id(buyer)?,
                punto_venta: self.point,
                tipo_comprobante: self.kind,
                nro_comprobante: self.number,
                pdf: false,
            },
        })
    }

    /// Sugar cane settlement, preserving its nested voucher key.
    pub fn cane(self) -> wslca::ConsultarLiquidacionPorNroComprobante {
        wslca::ConsultarLiquidacionPorNroComprobante {
            solicitud: wslca::ConsultarLiquidacionPorNroComprobanteSolicitud {
                comprobante: wslca::Comprobante {
                    punto_venta: self.point,
                    tipo_comprobante: self.kind.into(),
                    nro_comprobante: self.number,
                },
            },
        }
    }

    fn livestock_key(self) -> wslsp::ConsultarLiquidacionPorNroComprobanteSolicitud {
        wslsp::ConsultarLiquidacionPorNroComprobanteSolicitud {
            punto_venta: self.point,
            tipo_comprobante: self.kind,
            nro_comprobante: self.number,
        }
    }

    /// Livestock settlement.
    pub fn livestock(self) -> wslsp::ConsultarLiquidacionPorNroComprobante {
        wslsp::ConsultarLiquidacionPorNroComprobante {
            solicitud: self.livestock_key(),
        }
    }

    /// Poultry settlement, using its distinct query operation.
    pub fn poultry(self) -> wslsp::ConsultarLiquidacionAvicolaPorNroComp {
        wslsp::ConsultarLiquidacionAvicolaPorNroComp {
            solicitud: self.livestock_key(),
        }
    }
}

/// Tobacco settlement. Keep the original text type, including leading zeros.
///
/// # Errors
/// Rejects unknown or empty types and nonpositive identifiers.
pub fn tobacco(
    point: i32,
    kind: &str,
    number: i32,
    allowed: &[&str],
) -> Result<wsltv::ConsultarLiquidacionXNroComprobante, Error> {
    if kind.trim().is_empty()
        || kind.trim() != kind
        || kind.chars().any(char::is_control)
        || !allowed.contains(&kind)
    {
        return Err(Error::Catalog("tipoComprobante"));
    }
    positive(point.into(), "puntoVenta")?;
    positive(number.into(), "nroComprobante")?;
    Ok(wsltv::ConsultarLiquidacionXNroComprobante {
        solicitud: wsltv::ConsultarLiquidacionXNroComprobanteSolicitud {
            punto_venta: point,
            tipo_comprobante: kind.to_owned(),
            nro_comprobante: number,
            pdf: false,
        },
    })
}

/// Read a tobacco ownership change request without accepting it.
///
/// # Errors
/// Rejects nonpositive references.
pub fn ownership_change(request: i64) -> Result<wstabaco::ConsultarSolicitudCambioTitular, Error> {
    Ok(wstabaco::ConsultarSolicitudCambioTitular {
        id_solicitud: positive(request, "idSolicitud")?,
    })
}
