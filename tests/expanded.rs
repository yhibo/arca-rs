//! Separate checks for general catalogs and issuer configuration. No endpoint, service ID or business inputs
//! come from the environment. See docs/verification.md for the exact command.
#![cfg(all(feature = "agriculture", feature = "tax", feature = "invoicing"))]

#[path = "issuer/agro.rs"]
mod agro;
mod catalog;
#[path = "expanded/dispatch.rs"]
mod dispatch;
#[path = "expanded/grain.rs"]
mod grain;
#[path = "expanded/invoicing.rs"]
mod invoicing;
#[path = "issuer/sales.rs"]
mod sales;
#[path = "expanded/tourism.rs"]
mod tourism;

use arca_rs::{Error, Operation};
use catalog::{Result, Sandbox};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outcome {
    Pass,
    ServiceError,
    FormatError,
    NoData,
    InvalidReply,
}

impl Outcome {
    fn catalog(usable: bool) -> Self {
        if usable { Self::Pass } else { Self::NoData }
    }
}

fn coded(code: &str, description: &str) -> bool {
    !code.trim().is_empty() && !description.trim().is_empty()
}

// Never print descriptions. Call sites restrict diagnostics to public manual codes.
fn diagnostic(code: i64) {
    if std::env::var("ARCA_SHOW_CATALOG_CODES").as_deref() == Ok("1") {
        eprintln!("catalog-code {code}");
    }
}

fn follow_up(service: &str, operation: &str) -> bool {
    matches!(
        (service, operation),
        ("wsagr", "ConsultaObs")
            | ("wsbfe", "BFEGetCotizacion")
            | ("wscdc", "OpcionalesTipoConsultar")
            | (
                "wsct",
                "consultarMonedas" | "consultarFormasPago" | "consultarTiposTarjeta"
            )
            | ("wsfecredagente", "obtenerMotivosRechazo")
            | ("wsfexv1", "FEXGetPARAM_MON_CON_COTIZACION")
            | (
                "wstabaco",
                "consultarTiposComprobante" | "consultarTiposProductoElaborado"
            )
    )
}

struct Probe {
    recheck: bool,
    label: &'static str,
    sandbox: Sandbox,
    service: String,
    passed: usize,
    attempted: usize,
}

impl Probe {
    async fn check<R: Operation>(
        &mut self,
        request: R,
        inspect: impl FnOnce(R::Response) -> Outcome,
    ) -> Result<()> {
        let id = R::ROUTE.service.id;
        assert_eq!(id, self.service);
        if self.recheck && !follow_up(id, R::NAME) {
            return Ok(());
        }
        let result = match self.sandbox.read(request).await {
            Ok(reply) => inspect(reply),
            // Once this service has responded, its cached ticket lets us
            // distinguish a malformed catalog response from a login failure.
            Err(e)
                if self.attempted > 0
                    && matches!(e.downcast_ref::<Error>(), Some(Error::Malformed(_))) =>
            {
                Outcome::InvalidReply
            }
            Err(e) => return Err(e),
        };
        self.attempted += 1;
        self.passed += usize::from(result == Outcome::Pass);
        eprintln!("{} {id}::{} {result:?}", self.label, R::NAME);
        Ok(())
    }
}

#[tokio::test]
#[ignore = "requires explicitly authorized ARCA homologación catalog reads"]
async fn expanded_catalogs() -> Result<()> {
    if cfg!(feature = "production") {
        return Err("build without the production feature".into());
    }
    let selection =
        std::env::var("ARCA_CATALOG_GROUP").map_err(|_| "select an authorized catalog group")?;
    let mut probe = Probe {
        label: "catalog",
        recheck: std::env::var("ARCA_CATALOG_RECHECK").as_deref() == Ok("1"),
        sandbox: Sandbox::default(),
        service: selection.clone(),
        passed: 0,
        attempted: 0,
    };
    match selection.as_str() {
        "wsct" | "wsfecredagente" => tourism::run(&mut probe, &selection).await?,
        "wscpe" | "wslca" | "wslpg" | "wslsp" | "wsltv" | "wslum" => {
            grain::run(&mut probe, &selection).await?
        }
        "wsremcarne" | "wsremharina" | "wsremazucar" | "wstabaco" | "wsagr" | "wsicdb"
        | "wsccomu" => dispatch::run(&mut probe, &selection).await?,
        "wsfexv1" | "wscdc" | "wsseg" | "wsmtxca" | "wsfecred" => {
            invoicing::run(&mut probe, &selection).await?
        }
        "wsbfe-pair" => {
            for version in ["wsbfev1", "wsbfe"] {
                probe.service = version.into();
                invoicing::run(&mut probe, version).await?;
            }
        }
        _ => return Err("unsupported catalog group".into()),
    }
    if probe.attempted == 0 || probe.passed != probe.attempted {
        return Err("not all catalog checks passed".into());
    }
    Ok(())
}

// The catalog selector must never opt a user into issuer-specific operations.
#[tokio::test]
#[ignore = "requires explicit permission for the test issuer's own configuration"]
async fn issuer_setup() -> Result<()> {
    if cfg!(feature = "production") {
        return Err("build without the production feature".into());
    }
    let selection =
        std::env::var("ARCA_ISSUER_GROUP").map_err(|_| "select an authorized issuer group")?;
    let mut probe = Probe {
        label: "issuer",
        recheck: false,
        sandbox: Sandbox::default(),
        service: selection.clone(),
        passed: 0,
        attempted: 0,
    };
    match selection.as_str() {
        "wslca" | "wslpg" | "wslsp" | "wsltv" | "wslum" | "wsremcarne" | "wsremharina"
        | "wsremazucar" => agro::run(&mut probe, &selection).await?,
        "wsct" | "wsfexv1" | "wsmtxca" | "wsseg" => sales::run(&mut probe, &selection).await?,
        "wsbfe-pair" => {
            for service in ["wsbfev1", "wsbfe"] {
                probe.service = service.into();
                sales::run(&mut probe, service).await?;
            }
        }
        _ => return Err("unsupported issuer group".into()),
    }
    if probe.attempted == 0 || probe.passed != probe.attempted {
        return Err("not all issuer checks passed".into());
    }
    Ok(())
}
