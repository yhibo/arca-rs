mod audiences;

use std::{collections::BTreeMap, fmt, sync::Arc, time::Duration};

use crate::{
    Credentials, Cuit, Environment, Error, Http,
    auth::{Auth, Shared, TICKET_KEY_BYTES, TicketStore},
    http::{DEFAULT_CONNECT_TIMEOUT, DEFAULT_EXCHANGE_TIMEOUT, DEFAULT_RESPONSE_LIMIT_BYTES, SOAP},
    wire::{self, Session, Wire, Writer, XSI},
};

#[derive(Clone, Copy)]
pub struct Service {
    pub extra_namespaces: &'static str,
    pub soap12: bool,
    pub id: &'static str,
    pub namespace: &'static str,
    pub sandbox: &'static str,
    pub production: &'static str,
    pub ticket: &'static str,
}

#[derive(Clone, Copy)]
pub struct Route {
    pub service: Service,
    pub input: &'static str,
    pub output: &'static str,
    pub action: &'static str,
    pub authenticated: bool,
    pub write: bool,
}

pub trait Sealed {
    const ROUTE: Route;
}

/// A request coupled to its unique response and service contract.
///
/// Implemented only by SDK bindings. Each binding fixes the destination,
/// SOAP action, payload type and authentication policy.
#[allow(private_bounds)]
pub trait Operation: Sealed + Wire + Send + Sync {
    /// The document returned by this operation. Inspect business errors even on HTTP success.
    type Response: Wire + Send;
    /// Operation name from the service description.
    const NAME: &'static str;
}

/// Client configuration. Building a client performs no network I/O.
pub struct ClientBuilder {
    identity: Option<(Cuit, Credentials)>,
    shared: Option<Shared>,
    environment: Environment,
    connect: Duration,
    timeout: Duration,
    limit: usize,
    tickets: BTreeMap<&'static str, &'static str>,
}

impl ClientBuilder {
    /// Bind a represented CUIT and signing identity to this client.
    #[must_use]
    pub fn identity(mut self, cuit: Cuit, credentials: Credentials) -> Self {
        self.identity = Some((cuit, credentials));
        self
    }

    /// Coordinate WSAA logins and reuse encrypted tickets across replicas.
    ///
    /// Requires [`Self::identity`]. Provide a dedicated random 32-byte key from
    /// a secret manager, common to this signer's replicas. Clear your own copy.
    /// [`TicketStore::authorize`] is mandatory, including for in-memory hits.
    /// The default client uses memory only. Store errors never trigger a fallback.
    ///
    /// ```no_run
    /// use arca_rs::{Client, Credentials, Cuit, Error, auth::{TicketStore, TICKET_KEY_BYTES}};
    /// use std::sync::Arc;
    /// fn replica(cuit: Cuit, credentials: Credentials, store: Arc<dyn TicketStore>,
    ///            key: &[u8; TICKET_KEY_BYTES]) -> Result<Client, Error> {
    ///     Client::builder().identity(cuit, credentials).shared_tickets(store, key).build()
    /// }
    /// ```
    #[must_use]
    pub fn shared_tickets(
        mut self,
        store: Arc<dyn TicketStore>,
        key: &[u8; TICKET_KEY_BYTES],
    ) -> Self {
        self.shared = Some(Shared::new(store, key));
        self
    }

    /// Select the live environment. Never used implicitly.
    #[cfg(feature = "production")]
    #[must_use]
    pub fn production(mut self) -> Self {
        self.environment = Environment::Production;
        self
    }

    /// Set connection and total per-exchange deadlines, respectively.
    #[must_use]
    pub fn timeouts(mut self, connect: Duration, total: Duration) -> Self {
        self.connect = connect;
        self.timeout = total;
        self
    }

    /// Set the maximum response size in bytes. Defaults to 8 MiB.
    #[must_use]
    pub fn response_limit(mut self, bytes: usize) -> Self {
        self.limit = bytes;
        self
    }

    /// Supply a WSAA service name for a binding lacking a documented association.
    /// The key is its Rust module name, e.g. `"wsddjj"`. Fixed contract mappings
    /// take precedence. A profile setting overrides a directory-only default.
    #[must_use]
    pub fn ticket_service(mut self, module: &'static str, name: &'static str) -> Self {
        self.tickets.insert(module, name);
        self
    }

    /// Validate settings and initialize a reusable connection pool.
    ///
    /// # Errors
    /// Returns a configuration error for mismatched credentials, invalid limits or TLS setup.
    pub fn build(self) -> Result<Client, Error> {
        if self.connect.is_zero() || self.timeout < self.connect || self.limit == 0 {
            return Err(Error::Configuration("check deadlines and response limit"));
        }
        if self
            .identity
            .as_ref()
            .is_some_and(|(_, c)| c.environment() != self.environment)
        {
            return Err(Error::Configuration("credential environment mismatch"));
        }
        let identity = match (self.identity, self.shared) {
            (Some((id, credentials)), shared) => {
                let mut auth = Auth::new(credentials);
                if let Some(store) = shared {
                    auth = auth.with_shared(store, &id);
                }
                Some((id, auth))
            }
            (None, Some(_)) => {
                return Err(Error::Configuration(
                    "shared WSAA tickets require a client identity",
                ));
            }
            (None, None) => None,
        };
        let http = Http::new(self.connect, self.timeout, self.limit)?;
        Ok(Client(Arc::new(Inner {
            http,
            environment: self.environment,
            identity,
            tickets: self.tickets,
        })))
    }
}

struct Inner {
    environment: Environment,
    http: Http,
    identity: Option<(Cuit, Auth)>,
    tickets: BTreeMap<&'static str, &'static str>,
}

/// Reusable ARCA session. Clones share one pool and one in-memory ticket cache.
#[derive(Clone)]
pub struct Client(Arc<Inner>);

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Client")
            .field("environment", &self.0.environment)
            .finish_non_exhaustive()
    }
}

impl fmt::Debug for ClientBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ClientBuilder")
            .field("environment", &self.environment)
            .finish_non_exhaustive()
    }
}

impl Client {
    /// Start in homologación with a 5-second connection timeout and 30-second total deadline.
    #[must_use]
    pub fn builder() -> ClientBuilder {
        ClientBuilder {
            identity: None,
            shared: None,
            environment: Environment::Homologation,
            connect: DEFAULT_CONNECT_TIMEOUT,
            timeout: DEFAULT_EXCHANGE_TIMEOUT,
            limit: DEFAULT_RESPONSE_LIMIT_BYTES,
            tickets: BTreeMap::new(),
        }
    }

    /// Returns the destination shared by authentication and business calls.
    pub fn environment(&self) -> Environment {
        self.0.environment
    }

    /// Returns the represented taxpayer when the client has an identity.
    ///
    /// Keep this identifier out of diagnostic logs and telemetry.
    #[must_use]
    pub fn represented_cuit(&self) -> Option<&Cuit> {
        self.0.identity.as_ref().map(|(id, _)| id)
    }

    /// Acquire or reuse a WSAA ticket for an authenticated operation.
    ///
    /// This checks WSAA access without sending a business request. The ticket
    /// stays inside the client and the configured ticket store. A successful
    /// login does not establish the represented party's business permissions.
    ///
    /// # Errors
    /// Returns a configuration error for public operations, missing credentials
    /// or unavailable routes. Propagates WSAA and ticket-store errors.
    pub async fn authenticate<R: Operation>(&self) -> Result<(), Error> {
        let route = R::ROUTE;
        let service = route.service;
        let endpoint = match self.0.environment {
            Environment::Homologation => service.sandbox,
            Environment::Production => service.production,
        };
        if !route.authenticated || endpoint.is_empty() {
            return Err(Error::Configuration(
                "expected an authenticated route in this environment",
            ));
        }
        let (_, auth) = self
            .0
            .identity
            .as_ref()
            .ok_or(Error::Configuration("set a client identity"))?;
        let audience =
            service.audience(self.0.environment, self.0.tickets.get(service.id).copied())?;
        auth.ticket(audience, &self.0.http).await?;
        Ok(())
    }

    /// Execute a typed request exactly once using the current Tokio runtime.
    ///
    /// An HTTP success may still contain business errors, warnings or partial
    /// approvals. Check the response before recording success. Cancelling a
    /// write future can leave the outcome unknown, just like a timeout.
    ///
    /// # Errors
    /// Authentication, transport and contract errors are distinct. For a write
    /// with an [uncertain outcome](Error::Uncertain), query its status first.
    pub async fn execute<R: Operation>(&self, request: &R) -> Result<R::Response, Error> {
        self.execute_once(request, |_| {}, || {}).await
    }

    // The boundary also distinguishes WSAA failures from transient read failures.
    pub(crate) async fn execute_once<R: Operation>(
        &self,
        request: &R,
        mut acquisition: impl FnMut(Option<crate::auth::TicketSource>),
        prepared: impl FnOnce(),
    ) -> Result<R::Response, Error> {
        let route = R::ROUTE;
        let service = route.service;
        let endpoint = match self.0.environment {
            Environment::Homologation => service.sandbox,
            Environment::Production => service.production,
        };
        if endpoint.is_empty() {
            return Err(Error::Configuration(
                "no documented endpoint for this environment",
            ));
        }
        let ticket;
        let session = if route.authenticated {
            let (cuit, auth) = self
                .0
                .identity
                .as_ref()
                .ok_or(Error::Configuration("set a client identity"))?;
            let name =
                service.audience(self.0.environment, self.0.tickets.get(service.id).copied())?;
            acquisition(None);
            let (usable, source) = auth.ticket(name, &self.0.http).await?;
            acquisition(Some(source));
            ticket = usable;
            Some(Session {
                token: ticket.token(),
                sign: ticket.sign(),
                cuit: cuit.as_str(),
            })
        } else {
            None
        };
        let envelope = encode(request, session)?;
        prepared();
        let result = self
            .0
            .http
            .exchange(
                endpoint,
                (!service.soap12).then_some(route.action),
                envelope,
            )
            .await
            .and_then(|xml| wire::decode(&xml, service.namespace, route.output));
        match result {
            Err(e) if route.write && !matches!(e, Error::Connect) => Err(Error::Uncertain {
                operation: R::NAME,
                source: Box::new(e),
            }),
            other => other,
        }
    }
}

pub(crate) fn encode<R: Operation>(
    request: &R,
    session: Option<Session<'_>>,
) -> Result<zeroize::Zeroizing<String>, Error> {
    let route = R::ROUTE;
    let ns = route.service.namespace;
    let soap = if route.service.soap12 {
        crate::http::SOAP12
    } else {
        SOAP
    };
    let extra = route.service.extra_namespaces;
    let mut w = Writer {
        xml: format!(
            r#"<s:Envelope xmlns:s="{soap}" xmlns:m="{ns}" xmlns:xsi="{XSI}"{extra}><s:Body>"#
        )
        .into(),
        session,
    };
    if let Some(s) = &w.session {
        // Size the opaque fields exactly and leave room for ordinary business data.
        const PAYLOAD_RESERVE_BYTES: usize = 1024;
        w.xml
            .reserve(s.token.len() + s.sign.len() + PAYLOAD_RESERVE_BYTES);
    }
    if !route.input.is_empty() {
        w.open(route.input);
        request.write(&mut w)?;
        w.close(route.input);
    }
    w.xml.push_str("</s:Body></s:Envelope>");
    Ok(w.xml)
}

#[cfg(test)]
pub(crate) mod tests;
