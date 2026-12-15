//! SETI payment orders (VEP), with JSON transport and an external WSAUTH bearer token.
//!
//! Access requires an agreement with ARCA. See the [developer manual 1.1.1](https://www.arca.gob.ar/ws/SETIWS-PAGO-API/Manual_para_el_desarrollador_setiws-pago-api.pdf)
//! and [sandbox OpenAPI 1.0.31](https://seti-setipago-api-qaext.arca.gob.ar/v3/api-docs).
//! Obtain a JWT separately for the selected environment and represented organization.
//! The owner is derived from that identity. Replace the client credentials when the
//! token expires. Never pass a WSAA SOAP ticket or a token for another environment.
//!
//! ```no_run
//! # async fn query(jwt: String, represented: arca_rs::Cuit) -> Result<(), arca_rs::seti::Error> {
//! use arca_rs::{Environment, seti::{Client, Lookup, Qr}};
//! let client = Client::new(Environment::Homologation)?.with_token(represented, jwt)?;
//! let result = client.lookup(Lookup::Transaction(42), Qr::Omit).await?;
//! if let Some(receipt) = result.data.receipt {
//!     let cancellation = receipt.cancelled_on;
//!     let currency = receipt.currency;
//! }
//! # Ok(()) }
//! ```
//!
//! Creation methods send a VEP to a payment entity. A cancelled future or
//! [uncertain outcome](Error::Uncertain) requires reconciliation by owner and transaction ID.
//! Use [`Client::lookup`] for v1 and [`Client::lookup_batch`] for v2. No automatic retry.
//! The v2, pre-VEP and key-set routes are documented in the sandbox OpenAPI only.
//! Some fields differ between revisions. For v1, the manual allows a single lookup
//! key despite OpenAPI marking both required. Responses accept `nroVEP` and `vepId`.

mod model;
pub use model::{
    Amount, Batch, Created, Detail, DetailDescription, FieldType, Health, Obligation,
    ObligationDescription, Options, Order, OrderDescriptions, PaymentIdentifier, Receipt, Record,
    Reference, Status, Vep,
};

use crate::{
    Cuit, Environment,
    http::{DEFAULT_CONNECT_TIMEOUT, DEFAULT_EXCHANGE_TIMEOUT, DEFAULT_RESPONSE_LIMIT_BYTES},
};
use reqwest::{
    Request, StatusCode, Url,
    header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE, HeaderValue},
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{collections::HashSet, fmt, sync::Arc};
use zeroize::Zeroizing;

const SANDBOX: &str = "https://seti-setipago-api-qaext.arca.gob.ar";
#[cfg(feature = "production")]
const PRODUCTION: &str = "https://setiws-pago-api.arca.gob.ar";
const MAX_JWT_BYTES: usize = 32 * 1024;
const SIGNED_JWT_SEGMENTS: usize = 3;
const MAX_PAYMENT_ENTITY: u16 = 9_999;
const REPRESENTED: &str = "wsaa-auth-proxy-representado";

type Result<T> = std::result::Result<T, Error>;

/// SETI failures. Neither the remote error text nor request data appear in diagnostics.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// Unsupported environment or TLS setup failure.
    #[error("SETI configuration error: {0}")]
    Configuration(&'static str),
    /// Missing or malformed bearer credential.
    #[error("a valid external WSAUTH token is required")]
    Credentials,
    /// Local validation failed before sending.
    #[error("invalid SETI field: {0}")]
    Invalid(&'static str),
    /// Connection or response transfer timed out.
    #[error("SETI deadline exceeded")]
    Timeout,
    /// Connection or transfer failure.
    #[error("SETI transport error")]
    Transport,
    /// HTTP response without a usable result.
    #[error("SETI returned HTTP {status} ({reason:?})")]
    Http {
        /// HTTP status code.
        status: u16,
        /// Recognized rejection category.
        reason: Rejection,
    },
    /// Response too large to process.
    #[error("SETI response exceeded the size limit")]
    ResponseLimit,
    /// Invalid or mismatched response.
    #[error("invalid SETI reply")]
    Malformed,
    /// SETI may have registered a VEP. Reconcile before considering a retry.
    #[error("SETI creation outcome unknown, reconcile by transaction ID")]
    Uncertain(#[source] Box<Error>),
}

/// Selected stable SETI exceptions. Unknown messages are discarded.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Deserialize)]
#[non_exhaustive]
pub enum Rejection {
    /// Unrecognized form or invalid payment order.
    #[serde(rename = "VepCreationException", alias = "InputFormularioException")]
    Form,
    /// Form contents failed server validation.
    #[serde(
        rename = "ValidationException",
        alias = "MethodArgumentNotValidException"
    )]
    Validation,
    /// Taxpayer failed validation.
    #[serde(rename = "InvalidContribuyenteException")]
    Taxpayer,
    /// Missing authorization or ownership.
    #[serde(rename = "ForbiddenException", alias = "OwnerCuitException")]
    Forbidden,
    /// VEP not found.
    #[serde(rename = "VepNotFoundException")]
    NotFound,
    /// Unknown exception, including non-JSON responses.
    #[serde(other)]
    Other,
}

/// Select how to identify a VEP or a consolidated order.
#[derive(Copy, Clone, Eq, PartialEq)]
pub enum Lookup {
    /// ARCA-assigned VEP number.
    Number(u64),
    /// Owner-assigned transaction identifier.
    Transaction(u64),
}

impl fmt::Debug for Lookup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Lookup([redacted])")
    }
}

/// Whether to request a QR image for an outstanding VEP.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Qr {
    /// Skip optional QR data.
    #[default]
    Omit,
    /// Request a QR code where supported.
    Request,
}

/// JSON for a pre-VEP or key-set response whose schema is unspecified.
pub struct Document(Zeroizing<String>);

impl Document {
    /// Access untrusted, potentially sensitive JSON. Never log the content.
    pub fn as_json(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Document {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Document([redacted])")
    }
}

/// Typed SETI result with the original JSON for form-specific fields.
#[derive(Debug)]
#[non_exhaustive]
pub struct Response<T> {
    /// Fields understood by this SDK.
    pub data: T,
    /// Original response, including any fields outside the typed model.
    pub document: Document,
}

impl Response<Record> {
    /// Decode optional line descriptions from the original v1 `VEP` on demand.
    /// Matches the original line order, even if the caller has since modified `data`.
    ///
    /// # Errors
    /// Returns [`Error::Malformed`] for an invalid description or order structure.
    pub fn order_descriptions(&self) -> Result<OrderDescriptions> {
        #[derive(Deserialize)]
        struct Labels {
            #[serde(rename = "VEP")]
            order: OrderDescriptions,
        }
        serde_json::from_str::<Labels>(self.document.as_json())
            .map(|labels| labels.order)
            .map_err(|_| Error::Malformed)
    }
}

impl Response<Batch> {
    /// Decode line descriptions from the original v2 `vep` on demand. Batches
    /// with only references have no embedded order and return `Ok(None)`.
    ///
    /// # Errors
    /// Returns [`Error::Malformed`] for an invalid description or order structure.
    pub fn order_descriptions(&self) -> Result<Option<OrderDescriptions>> {
        #[derive(Deserialize)]
        struct Labels {
            vep: Option<OrderDescriptions>,
        }
        serde_json::from_str::<Labels>(self.document.as_json())
            .map(|labels| labels.vep)
            .map_err(|_| Error::Malformed)
    }
}

struct Identity {
    owner: Cuit,
    owner_header: HeaderValue,
    bearer: HeaderValue,
}

fn private_header(value: String) -> Result<HeaderValue> {
    let bytes = bytes::Bytes::from_owner(Zeroizing::new(value));
    let mut header = HeaderValue::from_maybe_shared(bytes).map_err(|_| Error::Credentials)?;
    header.set_sensitive(true);
    Ok(header)
}

fn json_body(value: &impl Serialize, field: &'static str) -> Result<reqwest::Body> {
    let mut buf = Zeroizing::new(Vec::new());
    serde_json::to_writer(&mut *buf, value).map_err(|_| Error::Invalid(field))?;
    Ok(bytes::Bytes::from_owner(buf).into())
}

/// A pooled SETI client restricted to one environment.
#[derive(Clone)]
pub struct Client {
    pool: reqwest::Client,
    identity: Option<Arc<Identity>>,
    environment: Environment,
    #[cfg(test)]
    fixture: Option<String>,
}

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("seti::Client")
            .field("environment", &self.environment)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Route {
    Status,
    Keys,
    PreVeps,
    Create,
    Query,
    BatchCreate,
    BatchQuery,
}

impl Route {
    fn write(self) -> bool {
        matches!(self, Self::Create | Self::BatchCreate)
    }

    fn outcome(self, error: Error) -> Error {
        let rejected =
            matches!(&error, Error::Http { status, .. } if definitive_rejection(*status));
        if self.write() && !rejected {
            Error::Uncertain(Box::new(error))
        } else {
            error
        }
    }
}

// Other statuses can leave a write's outcome uncertain, including timeouts.
fn definitive_rejection(status: u16) -> bool {
    matches!(
        StatusCode::from_u16(status),
        Ok(StatusCode::BAD_REQUEST
            | StatusCode::UNAUTHORIZED
            | StatusCode::FORBIDDEN
            | StatusCode::NOT_FOUND
            | StatusCode::METHOD_NOT_ALLOWED
            | StatusCode::UNSUPPORTED_MEDIA_TYPE
            | StatusCode::UNPROCESSABLE_ENTITY)
    )
}

fn transfer(e: reqwest::Error) -> Error {
    if e.is_timeout() {
        Error::Timeout
    } else {
        Error::Transport
    }
}

impl Client {
    /// Initialize an HTTPS-only client. No network requests are made here.
    ///
    /// # Errors
    /// Fails if TLS setup fails or production was selected without its Cargo feature.
    pub fn new(environment: Environment) -> Result<Self> {
        if environment == Environment::Production && !cfg!(feature = "production") {
            return Err(Error::Configuration("enable the production feature first"));
        }
        let pool = crate::http::transport_builder()
            .map_err(|_| Error::Configuration("TLS initialization failed"))?
            .connect_timeout(DEFAULT_CONNECT_TIMEOUT)
            .timeout(DEFAULT_EXCHANGE_TIMEOUT)
            .build()
            .map_err(|_| Error::Configuration("TLS initialization failed"))?;
        Ok(Self {
            pool,
            identity: None,
            environment,
            #[cfg(test)]
            fixture: None,
        })
    }

    /// Bind a represented CUIT and a compact signed JWT obtained for this environment.
    ///
    /// Validates the header-safe compact format. ARCA validates signature, expiry and delegation.
    /// Existing clones keep their original credentials. The stored token is zeroized on final drop.
    ///
    /// # Errors
    /// Rejects malformed input, whitespace, header injection and oversized credentials.
    pub fn with_token(mut self, owner: Cuit, jwt: String) -> Result<Self> {
        let token = Zeroizing::new(jwt);
        let mut segments = token.split('.');
        if token.len() > MAX_JWT_BYTES
            || !(0..SIGNED_JWT_SEGMENTS).all(|_| {
                segments.next().is_some_and(|s| {
                    !s.is_empty()
                        && s.bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
                })
            })
            || segments.next().is_some()
        {
            return Err(Error::Credentials);
        }
        self.identity = Some(Arc::new(Identity {
            owner_header: private_header(owner.as_str().to_owned())?,
            owner,
            bearer: private_header(format!("Bearer {}", token.as_str()))?,
        }));
        Ok(self)
    }

    /// Environment fixed at construction.
    pub fn environment(&self) -> Environment {
        self.environment
    }

    fn identity(&self) -> Result<&Identity> {
        self.identity.as_deref().ok_or(Error::Credentials)
    }

    fn base(&self) -> Result<&str> {
        #[cfg(test)]
        if let Some(url) = &self.fixture {
            return Ok(url);
        }
        match self.environment {
            Environment::Homologation => Ok(SANDBOX),
            #[cfg(feature = "production")]
            Environment::Production => Ok(PRODUCTION),
            #[cfg(not(feature = "production"))]
            Environment::Production => Err(Error::Configuration("production disabled")),
        }
    }

    fn request(&self, route: Route, qr: Qr) -> Result<Request> {
        let path = match route {
            Route::Status => "/dummy",
            Route::Keys => "/.well-known/jwks.json",
            Route::PreVeps => "/api/v1/preveps/",
            Route::Query | Route::Create => "/api/v1/veps",
            Route::BatchCreate | Route::BatchQuery => "/api/v2/veps",
        };
        let mut url = Url::parse(self.base()?).map_err(|_| Error::Configuration("SETI URL"))?;
        url.set_path(path);
        if qr == Qr::Request {
            url.query_pairs_mut().append_pair("with-qr", "true");
        }
        let mut req = if route.write() {
            self.pool.post(url).header(CONTENT_TYPE, "application/json")
        } else {
            self.pool.get(url)
        }
        .header(ACCEPT, "application/json")
        .build()
        .map_err(|_| Error::Configuration("SETI request"))?;
        if route != Route::Status {
            let auth = self.identity()?;
            req.headers_mut().insert(AUTHORIZATION, auth.bearer.clone());
            req.headers_mut()
                .insert(REPRESENTED, auth.owner_header.clone());
        }
        Ok(req)
    }

    async fn exchange(&self, req: Request) -> Result<Document> {
        let mut res = self.pool.execute(req).await.map_err(transfer)?;
        let status = res.status();
        if res
            .content_length()
            .is_some_and(|n| n > DEFAULT_RESPONSE_LIMIT_BYTES as u64)
        {
            return Err(Error::ResponseLimit);
        }
        let mut bytes = Zeroizing::new(Vec::new());
        while let Some(chunk) = res.chunk().await.map_err(transfer)? {
            if chunk.len() > DEFAULT_RESPONSE_LIMIT_BYTES - bytes.len() {
                return Err(Error::ResponseLimit);
            }
            bytes.extend_from_slice(&chunk);
        }
        if !matches!(status, StatusCode::OK | StatusCode::CREATED) {
            #[derive(Deserialize)]
            struct Report {
                #[serde(rename = "type")]
                reason: Rejection,
            }
            let reason =
                serde_json::from_slice::<Report>(&bytes).map_or(Rejection::Other, |r| r.reason);
            return Err(Error::Http {
                status: status.as_u16(),
                reason,
            });
        }
        crate::http::response_text(bytes)
            .map(Document)
            .map_err(|()| Error::Malformed)
    }

    async fn typed<T: DeserializeOwned>(
        &self,
        route: Route,
        request: Request,
    ) -> Result<Response<T>> {
        let document = self.exchange(request).await.map_err(|e| route.outcome(e))?;
        let data = serde_json::from_str(document.as_json())
            .map_err(|_| route.outcome(Error::Malformed))?;
        Ok(Response { data, document })
    }

    async fn document(&self, req: Request) -> Result<Document> {
        let doc = self.exchange(req).await?;
        let raw = serde_json::from_str::<&serde_json::value::RawValue>(doc.as_json())
            .map_err(|_| Error::Malformed)?;
        if !raw.get().starts_with(['{', '[', '"']) {
            return Err(Error::Malformed);
        }
        Ok(doc)
    }

    /// Check the unauthenticated application and database status.
    ///
    /// # Errors
    /// Returns an HTTP, transport, size or decoding error.
    pub async fn status(&self) -> Result<Status> {
        Ok(self
            .typed(Route::Status, self.request(Route::Status, Qr::Omit)?)
            .await?
            .data)
    }

    /// Read SETI's key-set document. The SDK does not use it as a trust anchor.
    ///
    /// # Errors
    /// Requires a token and a valid bounded JSON response.
    pub async fn jwks(&self) -> Result<Document> {
        self.document(self.request(Route::Keys, Qr::Omit)?).await
    }

    /// Retrieve pre-VEPs for a taxpayer and the specified group filter.
    ///
    /// # Errors
    /// Requires credentials, a nonempty group string and valid JSON.
    pub async fn pre_veps(&self, taxpayer: &Cuit, groups: &str) -> Result<Document> {
        if groups.trim().is_empty() {
            return Err(Error::Invalid("groups"));
        }
        let mut req = self.request(Route::PreVeps, Qr::Omit)?;
        req.url_mut()
            .set_path(&format!("/api/v1/preveps/{}", taxpayer.as_str()));
        req.url_mut()
            .query_pairs_mut()
            .append_pair("groups", groups);
        self.document(req).await
    }

    fn query(&self, route: Route, key: Lookup, qr: Qr) -> Result<Request> {
        let mut req = self.request(route, qr)?;
        let (param, id) = match key {
            Lookup::Number(id) => ("nro-vep", id),
            Lookup::Transaction(id) if route == Route::Query => ("owner-transaction-id", id),
            Lookup::Transaction(id) => ("owner-transaccion-id", id),
        };
        model::valid_id(id)?;
        req.url_mut()
            .query_pairs_mut()
            .append_pair(param, &id.to_string());
        if route == Route::Query {
            req.url_mut()
                .query_pairs_mut()
                .append_pair("owner-cuit", self.identity()?.owner.as_str());
        }
        Ok(req)
    }

    /// Query a v1 order and any payment receipt.
    ///
    /// Verify [`Order::matches_obligations`] and compare against your intent.
    /// Check receipt currency, amount and cancellation separately.
    ///
    /// # Errors
    /// Rejects invalid input, missing credentials, service failures and mismatched records.
    pub async fn lookup(&self, key: Lookup, qr: Qr) -> Result<Response<Record>> {
        let result: Response<Record> = self
            .typed(Route::Query, self.query(Route::Query, key, qr)?)
            .await?;
        let order = &result.data.order;
        let mismatch = match key {
            Lookup::Number(id) => id != order.number,
            Lookup::Transaction(id) => order.transaction_id != Some(id),
        };
        let owner = &self.identity()?.owner;
        if mismatch
            || order.owner.as_ref() != Some(owner)
            || order
                .transaction_id
                .is_none_or(|n| model::valid_id(n).is_err())
            || model::valid_id(order.number).is_err()
            || order.obligations.is_empty()
            || order.obligations.iter().any(|line| !line.valid_tax())
            || result
                .data
                .receipt
                .as_ref()
                .is_some_and(|r| r.number != order.number || r.conflicts_with(order))
        {
            return Err(Error::Malformed);
        }
        Ok(result)
    }

    /// Create and submit a v1 VEP once, using the designated payment entity.
    ///
    /// # Errors
    /// Invalid forms fail locally. Reconcile [`Error::Uncertain`] with [`Self::lookup`].
    pub async fn create(
        &self,
        vep: &Vep,
        payment_entity: u16,
        qr: Qr,
    ) -> Result<Response<Created>> {
        #[derive(Serialize)]
        struct Body<'a> {
            #[serde(rename = "entidadDePago")]
            entity: u16,
            vep: model::Form<'a>,
        }
        if payment_entity > MAX_PAYMENT_ENTITY {
            return Err(Error::Invalid("entidadDePago"));
        }
        let mut request = self.request(Route::Create, qr)?;
        let body = Body {
            entity: payment_entity,
            vep: vep.wire(&self.identity()?.owner)?,
        };
        *request.body_mut() = Some(json_body(&body, "vep")?);
        let out: Response<Created> = self.typed(Route::Create, request).await?;
        if model::valid_id(out.data.number).is_err() {
            return Err(Route::Create.outcome(Error::Malformed));
        }
        Ok(out)
    }

    async fn batch(&self, route: Route, request: Request, key: Lookup) -> Result<Response<Batch>> {
        let result: Response<Batch> = self.typed(route, request).await?;
        let data = &result.data;
        if data.consolidated.is_none()
            && data.order.is_none()
            && data.orders.as_ref().is_none_or(Vec::is_empty)
        {
            return Err(route.outcome(Error::Malformed));
        }
        let owner = &self.identity()?.owner;
        let mismatch = match key {
            Lookup::Transaction(id) => data.transaction_id != Some(id),
            Lookup::Number(id) => !data.references(id),
        };
        if mismatch
            || data.owner.as_ref().is_some_and(|o| o != owner)
            || data
                .order
                .as_ref()
                .and_then(|o| o.owner.as_ref())
                .is_some_and(|o| o != owner)
            || data.numbers().any(|n| model::valid_id(n).is_err())
            || data.receipts.iter().flatten().any(|receipt| {
                model::valid_id(receipt.number).is_err()
                    || data.order.as_ref().is_some_and(|order| {
                        receipt.number == order.number && receipt.conflicts_with(order)
                    })
            })
        {
            return Err(route.outcome(Error::Malformed));
        }
        Ok(result)
    }

    /// Query a v2 consolidated payment or batch.
    ///
    /// [`Batch::references`] checks which receipt numbers can be associated with
    /// returned orders. Keep unmatched receipts pending for reconciliation.
    ///
    /// # Errors
    /// Rejects invalid input, missing credentials, service failures and malformed records.
    pub async fn lookup_batch(&self, key: Lookup, qr: Qr) -> Result<Response<Batch>> {
        self.batch(
            Route::BatchQuery,
            self.query(Route::BatchQuery, key, qr)?,
            key,
        )
        .await
    }

    /// Submit a v2 list with an owner-assigned batch transaction ID.
    ///
    /// # Errors
    /// Rejects empty or duplicate orders. Reconcile uncertain outcomes by batch ID.
    pub async fn create_batch(
        &self,
        transaction_id: u64,
        veps: &[Vep],
        payment_entity: u16,
        qr: Qr,
    ) -> Result<Response<Batch>> {
        #[derive(Serialize)]
        struct Body<'a> {
            veps: Vec<model::Form<'a>>,
        }
        if veps.is_empty() || payment_entity > MAX_PAYMENT_ENTITY {
            return Err(Error::Invalid("batch"));
        }
        let key = Lookup::Transaction(transaction_id);
        let mut req = self.query(Route::BatchCreate, key, qr)?;
        req.url_mut()
            .query_pairs_mut()
            .append_pair("entidad-de-pago", &payment_entity.to_string());
        let owner = &self.identity()?.owner;
        let mut ids = HashSet::with_capacity(veps.len());
        let forms = veps
            .iter()
            .map(|vep| {
                if !ids.insert(vep.transaction_id) {
                    return Err(Error::Invalid("duplicate ownerTransactionId"));
                }
                vep.wire(owner)
            })
            .collect::<Result<_>>()?;
        *req.body_mut() = Some(json_body(&Body { veps: forms }, "veps")?);
        let reply = self.batch(Route::BatchCreate, req, key).await?;
        if let Some(orders) = &reply.data.orders
            && (orders.len() != ids.len()
                || orders
                    .iter()
                    .any(|r| !r.transaction_id.is_some_and(|id| ids.remove(&id))))
        {
            return Err(Route::BatchCreate.outcome(Error::Malformed));
        }
        Ok(reply)
    }
}

#[cfg(test)]
mod tests;
