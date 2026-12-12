//! Restricted social security debt enquiries for authorized institutions.
//!
//! [`Dummy`] needs no identity. For [`TieneDeuda`] and [`TieneDeudaV2`], set
//! the institution's represented CUIT on the client and supply the subject's
//! [`Cuit`] in the request. The result covers missing returns and payments for
//! tax 301 and missing payments for tax 351. It cannot establish general tax clearance.
//!
//! These bindings follow the [developer manual v1.3](https://www.arca.gob.ar/ws/SudRestricciones/manual_sud_restricciones_1.3.pdf),
//! §§2–4. The WSDL was unavailable. Both debt methods use the qualified
//! `http://afip.gob.ar/ws/sud` namespace from their request and response schemas.
//! The V2 response example in §3.2.3 instead uses the dummy namespace. A reply
//! using that alternate namespace fails closed with [`Error::Malformed`].
//! The empty SOAP action and namespace choice await homologación verification.
//!
//! ```
//! use arca_rs::services::sud_restricciones::TieneDeudaV2;
//! # fn main() -> Result<(), arca_rs::InvalidValue> {
//! let request = TieneDeudaV2 { cuit: "20123456786".parse()? };
//! # let _ = request;
//! # Ok(()) }
//! ```
use crate::{
    Cuit, Error,
    client::Service,
    wire::{Wire, Writer},
};

const SERVICE: Service = Service {
    id: "sud_restricciones",
    namespace: "http://afip.gob.ar/ws/sud",
    sandbox: "https://sud-ws.cloudhomo.afip.gob.ar/sud_restricciones",
    production: "https://sud-ws.cloud.afip.gob.ar/sud_restricciones",
    ticket: "sud_restricciones",
    extra_namespaces: "",
    soap12: false,
};

impl Wire for Cuit {
    fn read(node: roxmltree::Node<'_, '_>, ns: &str) -> Result<Self, Error> {
        String::read(node, ns)?
            .parse()
            .map_err(|_| Error::Malformed("cuit"))
    }

    fn write(&self, writer: &mut Writer<'_>) -> Result<(), Error> {
        writer.xml.push_str(self.as_str());
        Ok(())
    }
}

record!(Dummy "dummyRequest" [] {} []);
record!(DummyResponse "dummyResponse" [] {
    return_value: DummyReturn => "m:return",
} []);
record!(DummyReturn "dummyReturn" [] {
    appserver: String => "m:appserver",
    authserver: String => "m:authserver",
    dbserver: String => "m:dbserver",
} []);

// Only the health check uses the full service name in its namespace (§3.1).
mod health {
    use super::{Dummy, DummyResponse, Service};
    const SERVICE: Service = Service {
        namespace: "http://afip.gob.ar/ws/sud_restricciones",
        ..super::SERVICE
    };

    operation!(Dummy => DummyResponse, "dummy", "m:dummyRequest", "dummyResponse", "", false, false);
}

record!(TieneDeuda "tieneDeudaRequest" [] {
    cuit: Cuit => "m:cuit",
} ["m:cuitRepresentado" => "cuit", "m:token" => "token", "m:sign" => "sign"]);

record!(TieneDeudaV2 "tieneDeudaV2Request" [] {
    cuit: Cuit => "m:cuit",
} ["m:cuitRepresentado" => "cuit", "m:token" => "token", "m:sign" => "sign"]);

// Require an explicit answer. Absence must never be interpreted as no debt.
record!(TieneDeudaResponse "tieneDeudaResponse" [] {
    tiene_deuda: bool => "m:tieneDeuda",
    consulta_id: Option<i64> => "m:consultaId",
} []);

record!(TieneDeudaV2Response "tieneDeudaV2Response" [] {
    tiene_deuda: bool => "m:tieneDeuda",
    deudas: Option<Deudas> => "m:deudas",
    consulta_id: Option<i64> => "m:consultaId",
    metadata: Option<Metadata> => "m:metadata",
} []);

record!(Deudas "deudas" [] {
    deuda: Vec<Deuda> => "m:deuda",
} []);

record!(Deuda "deuda" [] {
    impuesto: i64 => "m:impuesto",
    periodo_fiscal: String => "m:periodoFiscal",
} []);

record!(Metadata "metadata" [] {
    fecha_hora: Option<String> => "m:fechaHora",
    servidor: Option<String> => "m:servidor",
} []);

operation!(TieneDeuda => TieneDeudaResponse, "tieneDeuda", "m:tieneDeudaRequest", "tieneDeudaResponse", "", true, false);
operation!(TieneDeudaV2 => TieneDeudaV2Response, "tieneDeudaV2", "m:tieneDeudaV2Request", "tieneDeudaV2Response", "", true, false);

#[cfg(test)]
mod tests;
