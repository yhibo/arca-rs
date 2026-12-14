//! Two isolated, opt-in boundaries. Neither accepts file paths or account access.
use super::{Options, Result, Value, home::Profile, invoice, json, network};
use crate::billing::{self, Request};
use http_body_util::{BodyExt, Full, Limited};
use hyper::{
    Request as HttpRequest, Response,
    body::{Bytes, Incoming},
    server::conn::http1,
    service::service_fn,
};
use hyper_util::rt::TokioIo;
use std::{
    collections::BTreeMap,
    convert::Infallible,
    io::{self, BufRead, Read, Write},
    net::Ipv4Addr,
    sync::{Arc, Mutex},
    time::Duration,
};

const MAX_REQUEST: usize = 128 * 1024;
const MAX_ENTRIES: usize = 256;
const BAD: &str = "Entrada inválida.";
type Records = Arc<Mutex<BTreeMap<String, Value>>>;
fn reply(status: u16, data: Value) -> Response<Full<Bytes>> {
    Response::builder()
        .status(status)
        .header("content-type", "application/json; charset=utf-8")
        .header("cache-control", "no-store")
        .body(Full::new(Bytes::from(data.to_string())))
        .expect("static response headers")
}
fn simulate(data: &[u8], entries: &Records) -> Response<Full<Bytes>> {
    let Ok(req) = serde_json::from_slice::<Request>(data) else {
        return reply(400, json!({"error":"invalid_json"}));
    };
    let Ok(info) = billing::validate(invoice::EXAMPLE_ISSUER, &req) else {
        return reply(422, json!({"error":"invalid_invoice"}));
    };
    let id = invoice::identifier(
        &Profile {
            class: "C".into(),
            ..Default::default()
        },
        &req,
    );
    let row = json!({"id":id,"invoice":req,"currency":info.currency,"total":info.total,"submitted":false,"state":"simulated"});
    let Ok(mut store) = entries.lock() else {
        return reply(503, json!({"error":"unavailable"}));
    };
    match store.get(&id) {
        Some(existing) if *existing == row => reply(200, row),
        Some(_) => reply(409, json!({"error":"number_conflict"})),
        None if store.len() >= MAX_ENTRIES => reply(507, json!({"error":"sandbox_full"})),
        None => {
            store.insert(id, row.clone());
            reply(201, row)
        }
    }
}
async fn http(
    req: HttpRequest<Incoming>,
    entries: Records,
    port: u16,
) -> std::result::Result<Response<Full<Bytes>>, Infallible> {
    let headers = req.headers();
    let allowed = format!("127.0.0.1:{port}");
    if headers
        .get("host")
        .is_none_or(|v| v.as_bytes() != allowed.as_bytes())
        || headers.contains_key("origin")
        || headers.contains_key("authorization")
        || headers.contains_key("cookie")
    {
        return Ok(reply(403, json!({"error":"loopback_only"})));
    }
    let result = match (req.method().as_str(), req.uri().path()) {
        ("GET", "/health") => reply(
            200,
            json!({"environment":"sandbox","network":"loopback","submitted":false}),
        ),
        ("GET", path) if path.starts_with("/v1/invoices/") => {
            let id = path.trim_start_matches("/v1/invoices/");
            match entries.lock().ok().and_then(|s| s.get(id).cloned()) {
                Some(row) => reply(200, row),
                None => reply(404, json!({"error":"missing_invoice"})),
            }
        }
        ("POST", "/v1/invoices") => {
            if headers
                .get("content-type")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.split(';').next())
                != Some("application/json")
            {
                return Ok(reply(415, json!({"error":"expected_json"})));
            }
            match Limited::new(req.into_body(), MAX_REQUEST).collect().await {
                Ok(data) => simulate(&data.to_bytes(), &entries),
                Err(_) => reply(413, json!({"error":"body_unavailable"})),
            }
        }
        _ => reply(404, json!({"error":"unknown_route"})),
    };
    Ok(result)
}
pub(super) fn serve(args: &[&str], machine: bool) -> Result<()> {
    let mut options = Options::new(args, &["--port"], &["--once"])?;
    let port = options
        .take("--port")
        .unwrap_or("0")
        .parse::<u16>()
        .map_err(|_| "Puerto inválido.")?;
    let once = options.flag("--once");
    network::runtime()?.block_on(listen(port, once, machine))
}

async fn listen(port: u16, once: bool, machine: bool) -> Result<()> {
    const CONNECTION_LIMIT: usize = 16;
    const DEADLINE: Duration = Duration::from_secs(5);
    let server = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, port))
        .await
        .map_err(|_| "No se puede reservar ese puerto local.")?;
    let port = server.local_addr().map_err(|_| BAD)?.port();
    let url = format!("http://127.0.0.1:{port}");
    super::present::output(
        json!({"title":"Sandbox · solo en memoria","url":url,"message":"Usá solo datos ficticios. GET /health · POST /v1/invoices · GET /v1/invoices/ID · Ctrl+C para salir"}),
        machine,
    )?;
    io::stdout().flush().map_err(|_| BAD)?;
    let entries = Records::default();
    let mut tasks = tokio::task::JoinSet::new();
    loop {
        while tasks.try_join_next().is_some() {}
        if tasks.len() >= CONNECTION_LIMIT {
            tasks.join_next().await;
        }
        let (stream, _) = server
            .accept()
            .await
            .map_err(|_| "Conexión interrumpida.")?;
        let data = entries.clone();
        let run = async move {
            let conn = http1::Builder::new().keep_alive(false).serve_connection(
                TokioIo::new(stream),
                service_fn(move |r| http(r, data.clone(), port)),
            );
            let _ = tokio::time::timeout(DEADLINE, conn).await;
        };
        if once {
            run.await;
            return Ok(());
        }
        tasks.spawn(run);
    }
}

const PROTOCOL: &str = "2025-06-18";
fn tools() -> Value {
    let list = [
        (
            "services",
            "Buscar en el catálogo local",
            json!({"query":{"type":"string"}}),
            json!([]),
        ),
        (
            "preflight",
            "Inspeccionar una operación sin ejecutarla",
            json!({"service":{"type":"string"},"operation":{"type":"string"}}),
            json!(["service", "operation"]),
        ),
        (
            "validate_invoice",
            "Validar un borrador con emisor de prueba",
            json!({"invoice":{"type":"object"}}),
            json!(["invoice"]),
        ),
    ];
    json!({"tools":list.into_iter().map(|(name,description,properties,required)|json!({
        "name":name,"description":description,"inputSchema":{"type":"object","properties":properties,"required":required,"additionalProperties":false},
        "annotations":{"readOnlyHint":true,"destructiveHint":false,"openWorldHint":false}
    })).collect::<Vec<_>>()})
}
fn run_tool(p: &Value) -> Result<Value> {
    let args = &p["arguments"];
    match p["name"].as_str() {
        Some("services") => super::catalog(&["services", args["query"].as_str().unwrap_or("")]),
        Some("preflight") => crate::preflight::plan(
            "homologation",
            args["service"].as_str().ok_or(BAD)?,
            args["operation"].as_str().ok_or(BAD)?,
        )
        .map_err(|_| BAD.into()),
        Some("validate_invoice") => {
            let req: Request = serde_json::from_value(args["invoice"].clone()).map_err(|_| BAD)?;
            let info = billing::validate(invoice::EXAMPLE_ISSUER, &req)?;
            Ok(
                json!({"total":info.total,"currency":info.currency,"service":info.service,"submitted":false}),
            )
        }
        _ => Err("Herramienta no disponible.".into()),
    }
}
fn rpc(request: Value, ready: &mut bool) -> Option<Value> {
    let id = &request["id"];
    let error = |code: i32, message: &str| json!({"id":id,"jsonrpc":"2.0","error":{"code":code,"message":message}});
    if request["jsonrpc"] != "2.0" || !request["method"].is_string() {
        return Some(error(-32600, "Invalid request"));
    }
    request.get("id")?;
    if !(id.is_string() || id.is_i64() || id.is_u64()) {
        return Some(error(-32600, "Invalid id"));
    }
    let result = match request["method"].as_str()? {
        "initialize" => {
            *ready = true;
            json!({"protocolVersion":PROTOCOL,"serverInfo":{"name":"arca","version":env!("CARGO_PKG_VERSION")},"capabilities":{"tools":{"listChanged":false}}})
        }
        "ping" => json!({}),
        _ if !*ready => return Some(error(-32600, "Initialize first")),
        "tools/list" => tools(),
        "tools/call" => match run_tool(&request["params"]) {
            Ok(v) => json!({"content":[{"type":"text","text":v.to_string()}],"isError":false}),
            Err(e) => json!({"content":[{"type":"text","text":e}],"isError":true}),
        },
        _ => return Some(error(-32601, "Method not found")),
    };
    Some(json!({"jsonrpc":"2.0","id":id,"result":result}))
}
pub(super) fn mcp() -> Result<()> {
    let mut input = io::stdin().lock();
    let mut out = io::stdout().lock();
    let mut initialized = false;
    loop {
        let mut buf = Vec::new();
        let n = (&mut input)
            .take(MAX_REQUEST as u64 + 1)
            .read_until(b'\n', &mut buf)
            .map_err(|_| BAD)?;
        if n == 0 {
            return Ok(());
        }
        if n > MAX_REQUEST {
            return Err("Mensaje MCP demasiado grande.".into());
        }
        let answer = match serde_json::from_slice(&buf) {
            Ok(p) => rpc(p, &mut initialized),
            Err(_) => Some(
                json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Parse error"}}),
            ),
        };
        if let Some(v) = answer {
            writeln!(out, "{v}")
                .and_then(|_| out.flush())
                .map_err(|_| BAD)?
        }
    }
}
