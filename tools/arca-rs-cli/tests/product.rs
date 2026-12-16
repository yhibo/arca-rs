//! Exercise the installed interface in throwaway directories with synthetic profiles.
use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    process::{Child, Command, Stdio},
    time::Duration,
};
use tempfile::{TempDir, tempdir};

const ID: &str = "0001-00000001";
struct Workspace(TempDir);

impl Workspace {
    fn new() -> Self {
        Self(tempdir().unwrap())
    }
    fn cmd(&self, args: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_arca"));
        c.current_dir(self.0.path())
            .env("ARCA_HOME", self.0.path().join("data"))
            .env("ARCA_KEY_HOME", self.0.path().join("keys"))
            .stdin(Stdio::null())
            .arg("--json")
            .args(args);
        c
    }
    fn read(&self, args: &[&str]) -> Value {
        let r = self.cmd(args).output().unwrap();
        assert!(r.status.success(), "{args:?} {r:?}");
        serde_json::from_slice(&r.stdout).unwrap()
    }
    fn fail(&self, args: &[&str]) -> Value {
        let r = self.cmd(args).output().unwrap();
        assert!(!r.status.success(), "{args:?} {r:?}");
        assert!(r.stdout.is_empty(), "{r:?}");
        let e: Value = serde_json::from_slice(&r.stderr).unwrap();
        assert!(e["error"]["message"].is_string());
        e
    }
    fn file(&self, name: &str, v: &Value) {
        fs::write(self.0.path().join(name), v.to_string()).unwrap()
    }
    fn demo(&self) -> Value {
        assert_eq!(self.read(&["init", "--demo"])["environment"], "sandbox");
        self.read(&["invoice", "example", "C"])
    }
}

#[test]
fn offline_help_covers_every_command_and_nested_routes_without_a_profile() {
    let w = Workspace::new();
    let commands = w.read(&["help"])["commands"].as_array().unwrap().clone();
    assert!(!commands.is_empty());
    for command in &commands {
        let name = command.as_str().unwrap();
        let help = w.read(&[name, "--help"]);
        assert!(!help["help"].as_str().unwrap().is_empty(), "{name}");
    }
    for path in [
        &["invoice", "types"][..],
        &["contacts", "add-export"],
        &["profiles", "print", "example"],
        &["qr", "encode"],
        &["sandbox", "start"],
        &["mcp", "serve"],
        &["completions", "install"],
    ] {
        let long = w.read(&[&["help"][..], path].concat());
        assert_eq!(long, w.read(&[path, &["--help"]].concat()));
        assert_eq!(long, w.read(&[path, &["-h"]].concat()));
    }
    for (verb, expected) in [
        ("batch", "export.id"),
        ("types", "service"),
        ("create", "--passphrase-line"),
        ("pdf", "--output"),
        ("reconcile", "sin reemitir"),
    ] {
        let doc = w.read(&["invoice", verb, "--help"]);
        assert!(doc["help"].as_str().unwrap().contains(expected));
    }
    w.fail(&["invoice", "typo", "--help"]);
    assert_eq!(fs::read_dir(w.0.path()).unwrap().count(), 0);
}

#[test]
fn offline_catalog_templates_round_trip_without_fiscal_writes() {
    let w = Workspace::new();
    let catalog = w.read(&["invoice", "types"]);
    let codes = [
        1, 2, 3, 4, 6, 7, 8, 9, 11, 12, 13, 15, 19, 20, 21, 201, 202, 203, 206, 207, 208, 211, 212,
        213,
    ];
    let rows = catalog["rows"].as_array().unwrap();
    assert_eq!(rows.len(), codes.len());
    assert_eq!(catalog["count"], codes.len());
    w.demo();
    for (row, code) in rows.iter().zip(codes) {
        let kind = code.to_string();
        let service = if (19..=21).contains(&code) {
            "wsfexv1"
        } else {
            "wsfev1"
        };
        assert_eq!(row["id"], code);
        assert_eq!(row["service"], service);
        let req = w.read(&["invoice", "example", &kind]);
        assert_eq!(req["voucher_type"], code);
        let mut invalid = req.clone();
        invalid["lines"][0]["unit_price"] = "-10".into();
        w.file("bad.json", &invalid);
        w.fail(&["invoice", "create", "bad.json", "--confirm"]);
        w.file("one.json", &req);
        let preview = w.read(&["invoice", "create", "one.json"]);
        assert_eq!(preview["state"], "draft", "{code}");
        let saved = w.read(&["invoice", "create", "one.json", "--confirm"]);
        assert_eq!(saved["state"], "simulated");
        let id = saved["id"].as_str().unwrap();
        let stored = w.read(&["invoice", "get", id]);
        assert_eq!(stored["total"], preview["total"]);
        assert_eq!(stored["voucher_type"], code);
        assert_eq!(w.read(&["invoice", "last", &kind])["next"], 2);
        let name = format!("{kind}.pdf");
        w.read(&["invoice", "pdf", id, "--output", &name]);
        let pdf = fs::read(w.0.path().join(&name)).unwrap();
        assert!(pdf.windows(8).any(|s| s == b"BORRADOR"));
        assert!(!pdf.windows(6).any(|s| s == b"/QR Do"));
    }
    w.fail(&["invoice", "example", "999"]);
    assert_eq!(
        w.read(&["invoice", "list"])["rows"]
            .as_array()
            .unwrap()
            .len(),
        codes.len()
    );
}

#[test]
fn sample_prints_only_the_public_example_on_each_size_without_a_profile() {
    let w = Workspace::new();
    let help = w.read(&["invoice", "sample", "--help"]);
    assert!(
        help["help"]
            .as_str()
            .unwrap()
            .contains("arca invoice sample --output")
    );
    for paper in ["a4", "58", "80"] {
        let name = format!("sample-{paper}.pdf");
        let mut args = vec!["invoice", "sample", "--output", &name];
        if paper != "a4" {
            args.extend(["--paper", paper]);
        }
        let value = w.read(&args);
        assert_eq!(value["state"], "sample");
        assert_eq!(value["submitted"], false);
        assert_eq!(value["fiscal_validity"], false);
        assert_eq!(value["paper"], paper);
        let bytes = fs::read(w.0.path().join(&name)).unwrap();
        assert_eq!(value["bytes"], bytes.len());
        assert!(bytes.starts_with(b"%PDF-"));
        for marker in [
            "EJEMPLO",
            "SIN VALIDEZ FISCAL",
            "/Subtype /Image",
            "/QR Do",
            "70417054367476",
        ] {
            assert!(
                bytes.windows(marker.len()).any(|s| s == marker.as_bytes()),
                "paper {paper}, missing {marker}"
            );
        }
        w.fail(&args);
        assert_eq!(fs::read(w.0.path().join(&name)).unwrap(), bytes);
    }
    w.fail(&["invoice", "sample"]);
    w.fail(&[
        "--profile",
        "test",
        "invoice",
        "sample",
        "--output",
        "bad.pdf",
    ]);
    for extra in [
        &["--paper", "letter"][..],
        &["--submit"],
        &["--output", "empty.pdf"],
        &["--issuer-name", "Alias"],
        &["--customer", "Buyer"],
        &["invoice.json"],
    ] {
        w.fail(&[&["invoice", "sample", "--output", "bad.pdf"][..], extra].concat());
    }
    // No profile, key store, journal, or path from a rejected request.
    assert_eq!(fs::read_dir(w.0.path()).unwrap().count(), 3);
}

#[test]
fn draft_confirm_replay_render_and_redact() {
    let w = Workspace::new();
    let mut req = w.demo();
    w.file("one.json", &req);
    let draft = w.read(&["invoice", "create", "one.json"]);
    assert_eq!(draft["state"], "draft");
    assert_eq!(draft["total"], "100.00");
    assert_eq!(draft["submitted"], false);
    assert_eq!(w.read(&["invoice", "list"])["rows"], json!([]));
    let confirm = ["invoice", "create", "one.json", "--confirm"];
    let saved = w.read(&confirm);
    assert_eq!(saved["state"], "simulated");
    assert_eq!(saved["id"], ID);
    assert_eq!(w.read(&confirm)["reused"], true);
    req["lines"][0]["unit_price"] = "90.00".into();
    w.file("one.json", &req);
    w.fail(&confirm);
    assert_eq!(w.read(&["invoice", "last", "11"])["next"], 2);
    assert_eq!(w.read(&["invoice", "get", ID])["total"], "100.00");
    for size in ["a4", "58", "80"] {
        let out = format!("receipt-{size}.pdf");
        let args = ["invoice", "pdf", ID, "--output", &out, "--paper", size];
        w.read(&args);
        let data = fs::read(w.0.path().join(&out)).unwrap();
        assert!(data.starts_with(b"%PDF-") && data.len() > 500);
        w.fail(&args);
    }
    let events = String::from_utf8(w.cmd(&["logs"]).output().unwrap().stdout).unwrap();
    for field in [
        "Cliente de prueba",
        "12345678",
        "100.00",
        "Taller Demo",
        "Muestra",
    ] {
        assert!(!events.contains(field));
    }
    assert!(events.contains("invoice.create"));
    for line in events.lines() {
        let row: Value = serde_json::from_str(line).unwrap();
        assert!(row["seq"].is_u64() && row["action"].is_string());
    }
}

#[test]
fn batch_is_atomic_and_backups_restore_to_an_empty_directory() {
    let w = Workspace::new();
    w.fail(&["backup", "empty.json"]);
    let req = w.demo();
    let mut second = req.clone();
    second["number"] = 3.into();
    let cmd = ["invoice", "batch", "batch.json", "--confirm"];
    w.file("batch.json", &json!([req, second]));
    w.fail(&cmd);
    assert_eq!(w.read(&["invoice", "last"])["next"], 1);
    second["number"] = 2.into();
    w.file("batch.json", &json!([req, second]));
    assert_eq!(w.read(&cmd)["saved"], true);
    w.fail(&cmd);
    w.read(&["backup", "archive.json"]);
    w.fail(&["backup", "archive.json"]);
    w.fail(&["restore", "archive.json"]);
    let fresh = Workspace::new();
    fresh.read(&["restore", w.0.path().join("archive.json").to_str().unwrap()]);
    assert_eq!(fresh.read(&["invoice", "last", "11"])["next"], 3);
    for format in ["json", "csv"] {
        let out = format!("invoices.{format}");
        let cmd = ["export", format, &out];
        fresh.read(&cmd);
        assert!(
            fs::read_to_string(fresh.0.path().join(&out))
                .unwrap()
                .contains(ID)
        );
        fresh.fail(&cmd);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for name in [
            "data",
            "data/workspace.json",
            "data/backups",
            "archive.json",
        ] {
            assert_eq!(
                fs::metadata(w.0.path().join(name))
                    .unwrap()
                    .permissions()
                    .mode()
                    & 0o077,
                0
            );
        }
    }
}

#[test]
fn contacts_and_templates_are_scoped_and_unknown_environments_are_rejected() {
    let w = Workspace::new();
    w.demo();
    w.read(&["contacts", "add", "Mostrador", "0", "5"]);
    w.read(&["templates", "add", "Caja", "Caja de muestra", "125.50"]);
    let cmd = [
        "invoice",
        "new",
        "--template",
        "Caja",
        "--customer",
        "Mostrador",
    ];
    assert_eq!(w.read(&cmd)["total"], "125.50");
    w.fail(&["contacts", "remove", "Mostrador"]);
    fs::write(w.0.path().join("id.txt"), "30000000007\n").unwrap();
    let mut args = [
        "init",
        "--profile",
        "Segundo",
        "--point",
        "2",
        "--issuer-file",
        "id.txt",
        "--env",
        "produccion",
    ];
    w.fail(&args);
    args[8] = "homologation";
    w.read(&args);
    w.fail(&cmd);
    w.fail(&["taxpayer", "lookup", "self"]);
    w.fail(&[
        "invoice",
        "new",
        "--description",
        "Muestra",
        "--amount",
        "10",
        "--confirm",
    ]);
    w.read(&["profiles", "use", "Taller Demo"]);
    w.read(&["contacts", "remove", "Mostrador", "--confirm"]);
    w.fail(&cmd);
    w.fail(&["login"]);
    w.fail(&["invoice", "last", "999"]);
}

#[test]
fn discoverable_commands_and_provider() {
    let w = Workspace::new();
    let version = w.read(&["--version"]);
    assert_eq!(version["production"], true);
    assert_eq!(version["default_environment"], "homologation");
    assert_eq!(version["crypto_backend"], arca_rs::crypto_backend());
    assert_eq!(w.read(&["services"])["count"], 73);
    assert_eq!(w.read(&["operations"])["count"], 811);
    assert_eq!(w.read(&["operations", "FECAESolicitar"])["count"], 1);
    let typo = w.fail(&["invoic"]);
    assert!(
        typo["error"]["message"]
            .as_str()
            .unwrap()
            .contains("invoice")
    );
    for shell in ["bash", "fish", "zsh"] {
        let data = w.cmd(&["completions", shell]).output().unwrap();
        assert!(
            data.status.success() && String::from_utf8(data.stdout).unwrap().contains("invoice")
        );
    }
    assert!(!w.0.path().join("data").exists());
}

#[test]
fn mcp_validates_locally_without_exposing_accounts() {
    let w = Workspace::new();
    let req = w.read(&["invoice", "example", "C"]);
    let mut child = w
        .cmd(&["mcp", "serve"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    for (i,(method,params)) in [
        ("tools/list",json!({})),
        ("initialize",json!({"protocolVersion":"2025-06-18","clientInfo":{"name":"test","version":"1"},"capabilities":{}})),
        ("tools/list",json!({})),
        ("tools/call",json!({"name":"validate_invoice","arguments":{"invoice":req}})),
        ("tools/call",json!({"name":"login","arguments":{}})),
        ("no_such_method",json!({}))
    ].into_iter().enumerate(){
        writeln!(input,"{}",json!({"jsonrpc":"2.0","id":i,"method":method,"params":params})).unwrap();
        if method=="initialize" {
            writeln!(input,"{}",json!({"jsonrpc":"2.0","method":"notifications/initialized"})).unwrap();
        }
    }
    drop(input);
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let rows = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 6);
    assert!(rows[0]["error"].is_object());
    assert_eq!(rows[1]["result"]["protocolVersion"], "2025-06-18");
    let tools = rows[2]["result"]["tools"].as_array().unwrap();
    assert!(
        tools.len() >= 3
            && tools
                .iter()
                .all(|t| t["annotations"]["readOnlyHint"] == true)
    );
    let response: Value =
        serde_json::from_str(rows[3]["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(response["submitted"], false);
    assert_eq!(response["total"], "100.00");
    assert_eq!(rows[4]["result"]["isError"], true);
    assert_eq!(rows[5]["error"]["code"], -32601);
    assert!(!w.0.path().join("data").exists());
}

struct Server(Child);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn ephemeral_loopback_server_is_idempotent_and_separate_from_local_history() {
    let w = Workspace::new();
    let mut req = w.read(&["invoice", "example", "C"]);
    let mut server = Server(
        w.cmd(&["sandbox", "start", "--port", "0"])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let mut line = String::new();
    BufReader::new(server.0.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    let info: Value = serde_json::from_str(&line).unwrap();
    let addr = info["url"]
        .as_str()
        .unwrap()
        .strip_prefix("http://")
        .unwrap();
    assert!(addr.starts_with("127.0.0.1:"));
    let request = |path: &str, body: &str, code: u16| {
        let mut stream = TcpStream::connect(addr).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        write!(stream,"{path} HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
        let mut reply = String::new();
        stream.read_to_string(&mut reply).unwrap();
        assert!(reply.starts_with(&format!("HTTP/1.1 {code} ")), "{reply}");
        serde_json::from_str::<Value>(reply.split_once("\r\n\r\n").unwrap().1).unwrap()
    };
    assert_eq!(request("GET /health", "", 200)["submitted"], false);
    let route = "POST /v1/invoices";
    let created = request(route, &req.to_string(), 201);
    assert_eq!(created["id"], ID);
    assert_eq!(request(route, &req.to_string(), 200), created);
    req["lines"][0]["unit_price"] = "95.00".into();
    request(route, &req.to_string(), 409);
    assert_eq!(request(&format!("GET /v1/invoices/{ID}"), "", 200), created);
    assert!(!w.0.path().join("data").exists());
}

#[test]
fn guided_transition_opens_a_clean_production_profile_and_never_promotes_the_demo() {
    let w = Workspace::new();
    assert!(
        w.read(&["guide"])["guide"]
            .as_str()
            .unwrap()
            .contains("production")
    );
    assert!(!w.0.path().join("data").exists());
    w.demo();
    let promote = ["promote", "--profile", "Tienda", "--point", "1"];
    w.fail(&promote);
    w.fail(&["--profile", "Taller Demo", "health", "--all"]);
    let init = [
        "init",
        "--profile",
        "Pruebas",
        "--issuer",
        "20123456786",
        "--point",
        "1",
    ];
    assert_eq!(w.read(&init)["environment"], "homologation");
    w.read(&["contacts", "add", "Prueba", "12345678", "5"]);
    w.read(&["templates", "add", "Muestra", "Prueba", "25.50"]);
    w.read(&["profiles", "use", "Taller Demo"]);
    let result = w.read(&[
        "--profile",
        "Pruebas",
        "promote",
        "--profile",
        "Tienda",
        "--point",
        "1",
    ]);
    assert_eq!(result["environment"], "production");
    let s = w.read(&["summary"]);
    assert_eq!(s["profile"], "Tienda");
    assert_eq!(s["environment"], "production");
    assert_eq!(s["issuer"], 20123456786_i64);
    assert_eq!(s["credentials_configured"], false);
    for key in ["invoice_count", "contact_count", "template_count"] {
        assert_eq!(s[key], 0)
    }
    assert_eq!(
        w.read(&["--profile", "Pruebas", "summary"])["contact_count"],
        1
    );
    w.fail(&promote);
    w.fail(&["readiness"]);
    w.fail(&["invoice", "recent", "11", "51"]);
    w.fail(&[
        "init",
        "--profile",
        "Duplicado",
        "--issuer",
        "20123456786",
        "--point",
        "1",
        "--env",
        "production",
    ]);
    w.read(&["backup", "backup.json"]);
    let restored = Workspace::new();
    restored.read(&["restore", w.0.path().join("backup.json").to_str().unwrap()]);
    assert_eq!(restored.read(&["summary"])["environment"], "production");
    restored.fail(&["invoice", "last"]);
}

#[test]
fn production_approval_is_bound_to_profile_and_payload_before_any_access() {
    let w = Workspace::new();
    let mut req = w.read(&["invoice", "example", "C"]);
    req["issuer_name"] = "Ejemplo".into();
    req["customer_name"] = "Persona".into();
    w.file("issue.json", &req);
    let init = |name: &str, id: &str| {
        w.read(&[
            "init",
            "--profile",
            name,
            "--issuer",
            id,
            "--point",
            "1",
            "--env",
            "production",
        ])
    };
    init("Empresa", "20123456786");
    let preview = w.read(&["invoice", "create", "issue.json"]);
    let token = preview["confirmation"].as_str().unwrap();
    assert_eq!(token.len(), 12);
    assert_eq!(preview["submitted"], false);
    let action = [
        "invoice",
        "create",
        "issue.json",
        "--submit",
        "--confirm",
        ID,
        "--approve",
        token,
    ];
    for n in [4, 6, 7] {
        w.fail(&action[..n]);
    }
    assert!(
        w.fail(&action)["error"]["message"]
            .as_str()
            .unwrap()
            .contains("login")
    );
    for (key, value) in [
        ("customer_name", json!("Distinto")),
        ("document_number", json!(12345679)),
        ("number", json!(2)),
    ] {
        let mut changed = req.clone();
        changed[key] = value;
        w.file("issue.json", &changed);
        assert_ne!(
            w.read(&["invoice", "create", "issue.json"])["confirmation"],
            token
        );
        assert!(
            !w.fail(&action)["error"]["message"]
                .as_str()
                .unwrap()
                .contains("login")
        );
    }
    let mut changed = req.clone();
    changed["lines"][0]["unit_price"] = "100.01".into();
    w.file("issue.json", &changed);
    assert!(
        w.fail(&action)["error"]["message"]
            .as_str()
            .unwrap()
            .contains("confirmación")
    );
    w.file("issue.json", &req);
    init("Otra", "20000000001");
    assert!(
        w.fail(&action)["error"]["message"]
            .as_str()
            .unwrap()
            .contains("confirmación")
    );
    assert_eq!(w.read(&["invoice", "list"])["rows"], json!([]));
    assert_eq!(
        w.read(&["--profile", "Empresa", "invoice", "list"])["rows"],
        json!([])
    );
    assert!(!w.read(&["events"]).to_string().contains(token));
}

#[test]
fn printing_failure_is_distinct_from_the_saved_voucher() {
    let w = Workspace::new();
    w.file("one.json", &w.demo());
    let r = w
        .cmd(&[
            "invoice",
            "create",
            "one.json",
            "--confirm",
            "--pdf",
            "missing/one.pdf",
        ])
        .output()
        .unwrap();
    assert_eq!(r.status.code(), Some(3));
    let body: Value = serde_json::from_slice(&r.stdout).unwrap();
    assert_eq!(body["pdf_saved"], false);
    assert_eq!(body["state"], "simulated");
    let retry = w.read(&[
        "invoice",
        "create",
        "one.json",
        "--confirm",
        "--pdf",
        "one.pdf",
    ]);
    assert_eq!(retry["reused"], true);
    assert_eq!(retry["pdf_saved"], true);
    assert_eq!(w.read(&["invoice", "recent"])["count"], 1);
    w.fail(&[
        "invoice",
        "create",
        "one.json",
        "--confirm",
        "--pdf",
        "one.pdf",
    ]);
    assert!(
        fs::read(w.0.path().join("one.pdf"))
            .unwrap()
            .starts_with(b"%PDF")
    );
}

#[test]
fn remote_batch_approval_covers_every_detail_and_is_not_a_single_voucher_token() {
    let w = Workspace::new();
    w.read(&[
        "init",
        "--profile",
        "Empresa",
        "--issuer",
        "20123456786",
        "--point",
        "1",
        "--env",
        "production",
    ]);
    let mut a = w.read(&["invoice", "example", "C"]);
    a["issuer_name"] = "Ejemplo".into();
    a["customer_name"] = "Persona".into();
    let mut b = a.clone();
    b["number"] = 2.into();
    w.file("one.json", &a);
    w.file("batch.json", &json!([a, b]));
    let review = w.read(&["invoice", "batch", "batch.json"]);
    let id = review["id"].as_str().unwrap();
    let token = review["confirmation"].as_str().unwrap();
    let cmd = [
        "invoice",
        "batch",
        "batch.json",
        "--submit",
        "--confirm",
        id,
        "--approve",
        token,
    ];
    assert_eq!(review["invoices"].as_array().unwrap().len(), 2);
    assert_ne!(
        w.read(&["invoice", "create", "one.json"])["confirmation"],
        token
    );
    w.fail(&cmd[..6]);
    assert!(
        w.fail(&cmd)["error"]["message"]
            .as_str()
            .unwrap()
            .contains("login")
    );
    b["lines"][0]["description"] = "Cambio".into();
    w.file("batch.json", &json!([a, b]));
    assert!(
        w.fail(&cmd)["error"]["message"]
            .as_str()
            .unwrap()
            .contains("confirmación")
    );
    assert_eq!(w.read(&["data", "status"])["invoice_count"], 0);
}

#[test]
fn shortcuts_do_not_bypass_validation_or_review() {
    let w = Workspace::new();
    w.demo();
    let base = [
        "fc",
        "--amount",
        "12.34",
        "--description",
        "Prueba",
        "--quantity",
        "3",
    ];
    let draft = w.read(&base);
    assert_eq!(draft["total"], "37.02");
    assert_eq!(draft["submitted"], false);
    assert_eq!(draft["voucher_type"], 11);
    w.fail(&[
        "fc",
        "--amount",
        "3",
        "--description",
        "Prueba",
        "--kind",
        "6",
    ]);
    w.fail(&[
        "fc",
        "--amount",
        "3",
        "--description",
        "Prueba",
        "--document",
        "12345678",
    ]);
    w.fail(&[
        "ncc",
        "--amount",
        "3",
        "--description",
        "Prueba",
        "--customer",
        "Cliente de prueba",
    ]);
    w.fail(&[
        "fc",
        "--amount",
        "3",
        "--description",
        "Prueba",
        "--service-start",
        "20250101",
    ]);
    assert_eq!(w.read(&["data", "status"])["invoice_count"], 0);
    w.read(&["contacts", "add", "Consumidor", "87654321", "5"]);
    assert_eq!(
        w.read(&[
            "rc",
            "--amount",
            "50",
            "--description",
            "Muestra",
            "--customer",
            "Consumidor"
        ])["voucher_type"],
        15
    );
    assert!(
        !w.read(&["data", "backups"])["rows"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn extended_examples_validate_locally() {
    let w = Workspace::new();
    w.demo();
    for kind in ["B-foreign", "E-goods", "E-other"] {
        let draft = w.read(&["invoice", "example", kind]);
        w.file("check.json", &draft);
        let result = w.read(&["invoice", "create", "check.json"]);
        assert_eq!(result["submitted"], false, "{kind}");
        assert_eq!(result["currency"], "DOL");
    }
}

#[test]
fn private_previews_do_not_issue_reserve_or_overwrite() {
    let w = Workspace::new();
    w.demo();
    let pref = w.read(&["profiles", "print", "example"]);
    w.file("print.json", &pref);
    w.read(&["profiles", "print", "set", "print.json"]);
    assert_eq!(w.read(&["profiles", "print", "show"])["printing"], pref);
    let base = [
        "fc",
        "--template",
        "Muestra",
        "--customer",
        "Cliente de prueba",
    ];
    let cmd = |suffix: &[&str]| w.read(&[&base[..], suffix].concat());
    let draft = cmd(&["--save-draft", "review.json"]);
    assert_eq!(draft["submitted"], false);
    let file = w.0.path().join("review.json");
    let payload: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    assert_eq!(payload["print"], pref["details"]);
    assert_eq!(payload["issuer_name"], pref["issuer_name"]);
    assert!(payload.get("confirmation").is_none() && payload.get("profile").is_none());
    for paper in ["a4", "58", "80"] {
        let path = format!("review-{paper}.pdf");
        let preview = cmd(&["--preview-pdf", &path, "--paper", paper]);
        assert_eq!(preview["paper"], paper);
        assert_eq!(preview["submitted"], false);
        assert!(
            fs::read(w.0.path().join(&path))
                .unwrap()
                .starts_with(b"%PDF-")
        );
        w.fail(&["invoice", "create", "review.json", "--preview-pdf", &path]);
    }
    for args in [
        &["--save-draft", "review.json"][..],
        &["--save-draft", "extra.json", "--confirm"],
        &["--preview-pdf", "extra.pdf", "--submit"],
        &["--preview-pdf", "extra.pdf", "--paper", "letter"],
        &["--confirm", "--save-draft", "extra.json"],
        &["--save-draft", "--confirm"],
    ] {
        w.fail(&[&base[..], args].concat());
    }
    assert!(!w.0.path().join("extra.pdf").exists());
    assert!(!w.0.path().join("extra.json").exists());
    assert_eq!(w.read(&["invoice", "list"])["rows"], json!([]));
    assert_eq!(w.read(&["invoice", "last"])["next"], 1);
    assert_eq!(
        w.read(&["invoice", "create", "review.json"])["invoice"],
        payload
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(fs::metadata(file).unwrap().permissions().mode() & 0o077, 0);
    }
}

#[test]
fn printing_is_a_profile_default_not_a_retroactive_edit() {
    let w = Workspace::new();
    w.demo();
    let print = json!({"issuer_name":"Almacén del Sur","paper":"58",
        "details":{"issuer_address":"Local de prueba","payment_terms":"Contado","note":"Gracias"}});
    w.file("shop.json", &print);
    w.read(&["profiles", "print", "set", "shop.json"]);
    let saved = w.read(&[
        "fc",
        "--template",
        "Muestra",
        "--customer",
        "Cliente de prueba",
        "--customer-address",
        "Local 1",
        "--payment-terms",
        "Transferencia",
        "--confirm",
        "--pdf",
        "original.pdf",
    ]);
    assert_eq!(saved["pdf_saved"], true);
    let inv = &saved["invoice"];
    assert_eq!(inv["issuer_name"], print["issuer_name"]);
    assert_eq!(inv["print"]["customer_address"], "Local 1");
    assert_eq!(inv["print"]["payment_terms"], "Transferencia");
    let reprint = |file: &str| w.read(&["invoice", "pdf", ID, "--output", file]);
    assert_eq!(reprint("ticket.pdf")["paper"], "58");
    let mut changed = print.clone();
    changed["details"]["issuer_address"] = "Local 2".into();
    w.file("change.json", &changed);
    w.read(&["profiles", "print", "set", "change.json"]);
    w.read(&["profiles", "print", "clear", "--confirm"]);
    assert_eq!(w.read(&["profiles", "print", "show"])["configured"], false);
    assert_eq!(w.read(&["invoice", "get", ID])["invoice"], *inv);
    assert_eq!(reprint("a4.pdf")["paper"], "a4");
    w.read(&[
        "invoice", "pdf", ID, "--output", "copy.pdf", "--paper", "58",
    ]);
    assert_eq!(
        fs::read(w.0.path().join("original.pdf")).unwrap(),
        fs::read(w.0.path().join("copy.pdf")).unwrap()
    );
}

#[test]
fn conflicting_or_invalid_print_preferences_never_mix_issuers() {
    let w = Workspace::new();
    let mut req = w.demo();
    for invalid in [
        json!({"issuer_name":"Ejemplo","details":{"customer_address":"Receptor"}}),
        json!({"issuer_name":"Ejemplo","details":{"activity_start":"20260231"}}),
        json!({"issuer_name":"Ejemplo","details":{"issuer_vat":"texto\nextra"}}),
        json!({"issuer_name":"Ejemplo","paper":"Letter"}),
        json!({"issuer_name":"Ejemplo","unknown":"ignored?"}),
    ] {
        w.file("invalid.json", &invalid);
        w.fail(&["profiles", "print", "set", "invalid.json"]);
    }
    let mut pref = w.read(&["profiles", "print", "example"]);
    pref["issuer_name"] = "Otro negocio".into();
    w.file("settings.json", &pref);
    w.read(&["profiles", "print", "set", "settings.json"]);
    w.file("different.json", &req);
    assert!(
        w.read(&["invoice", "create", "different.json"])["invoice"]
            .get("print")
            .is_none()
    );
    req["issuer_name"] = pref["issuer_name"].clone();
    req["print"] = json!({"note":"Solo este comprobante"});
    w.file("own.json", &req);
    assert_eq!(
        w.read(&["invoice", "create", "own.json"])["invoice"]["print"],
        req["print"]
    );
    let mut export = w.read(&["invoice", "example", "E"]);
    export["issuer_name"] = pref["issuer_name"].clone();
    w.file("e.json", &export);
    let details = &w.read(&["invoice", "create", "e.json"])["invoice"]["print"];
    assert_eq!(details["issuer_address"], pref["details"]["issuer_address"]);
    assert!(details.get("payment_terms").is_none());
    w.read(&["init", "Otro", &30_000_000_007_i64.to_string(), "7", "C"]);
    assert_eq!(w.read(&["profiles", "print", "show"])["configured"], false);
}
