use arca_rs::{Client, Environment, Error, Operation};

#[path = "../../examples/support/mod.rs"]
mod support;

pub(super) type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

// Load credentials only after selecting a fixed reference request.
// Keep the client for both bindings when checking the shared BFE audience.
#[derive(Default)]
pub(super) struct Sandbox(Option<Client>);

impl Sandbox {
    // The selector never determines an endpoint, WSAA name or taxpayer identifier.
    pub(super) async fn read<R: Operation>(&mut self, request: R) -> Result<R::Response> {
        let route = R::ROUTE;
        assert!(route.authenticated && !route.write);
        let host = route
            .service
            .sandbox
            .strip_prefix("https://")
            .and_then(|url| url.split_once('/'));
        assert!(matches!(
            host,
            Some((
                "wswhomo.afip.gov.ar"
                    | "fwshomo.afip.gov.ar"
                    | "cpea-ws-qaext.afip.gob.ar"
                    | "stable-middleware-tecno-ext.afip.gob.ar",
                _
            ))
        ));
        let client = match &self.0 {
            Some(client) => client,
            None => self.0.insert(support::sandbox()?),
        };
        assert_eq!(client.environment(), Environment::Homologation);
        // Preserve the retry advice from the WSAA specification without printing
        // the remote fault, the certificate or any service response.
        match client.execute(&request).await {
            Ok(reply) => Ok(reply),
            Err(Error::SoapFault(fault)) if fault.code() == "coe.notAuthorized" => Err(
                "WSAA authorization required. Check the service in WSASS before retrying.".into(),
            ),
            Err(Error::SoapFault(fault)) if fault.code() == "coe.alreadyAuthenticated" => {
                Err("WSAA already issued a ticket. Respect the login wait before retrying.".into())
            }
            Err(error) => Err(error.into()),
        }
    }
}
