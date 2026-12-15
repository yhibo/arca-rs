//! Exercise the CLI with throwaway workspaces and synthetic, local invoices.
use serde_json::{Value, json};
use std::{
    fs,
    process::{Command, Stdio},
};
use tempfile::TempDir;

struct Demo(TempDir);

impl Demo {
    fn new() -> Self {
        let demo = Self(tempfile::tempdir().unwrap());
        demo.ok(&["init", "--demo"]);
        demo
    }

    fn run(&self, args: &[&str], success: bool) -> Value {
        let dir = self.0.path();
        let output = Command::new(env!("CARGO_BIN_EXE_arca"))
            .current_dir(dir)
            .env("ARCA_HOME", dir.join("data"))
            .env("ARCA_KEY_HOME", dir.join("keys"))
            .stdin(Stdio::null())
            .arg("--json")
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.success(), success, "{args:?} {output:?}");
        if success {
            serde_json::from_slice(&output.stdout).unwrap()
        } else {
            assert!(output.stdout.is_empty());
            let error: Value = serde_json::from_slice(&output.stderr).unwrap();
            assert!(error["error"]["message"].is_string());
            error
        }
    }

    fn ok(&self, args: &[&str]) -> Value {
        self.run(args, true)
    }

    fn fails(&self, args: &[&str]) {
        self.run(args, false);
    }

    fn save_invoice(&self, request: &Value) -> String {
        fs::write(self.0.path().join("sample.json"), request.to_string()).unwrap();
        let saved = self.ok(&["invoice", "create", "sample.json", "--confirm"]);
        assert_eq!(saved["state"], "simulated");
        saved["id"].as_str().unwrap().to_owned()
    }
}

#[test]
fn search_and_update_preserve_omitted_fields_and_clear_only_selected_ones() {
    let demo = Demo::new();
    demo.ok(&[
        "contacts",
        "add",
        "Sur",
        "87654321",
        "5",
        "--name",
        "Almacén del barrio",
        "--address",
        "Calle Ficticia 100",
        "--email",
        "caja@example.invalid",
    ]);
    for query in ["sUR", "ALMACÉN", "ficticia", "87.654.321", "CAJA@"] {
        let found = demo.ok(&["contacts", "search", query]);
        assert_eq!(found["count"], 1);
        assert_eq!(found["rows"][0]["alias"], "Sur");
    }
    assert_eq!(
        demo.ok(&["contacts", "search", "ausente"])["rows"],
        json!([])
    );
    demo.ok(&[
        "contacts",
        "update",
        "Sur",
        "87654321",
        "5",
        "--name",
        "Almacén Norte",
        "--clear-address",
    ]);
    let row = demo.ok(&["contacts", "get", "Sur"]);
    assert_eq!(row["name"], "Almacén Norte");
    assert_eq!(row["email"], "caja@example.invalid");
    assert!(row.get("address").is_none());
    demo.ok(&[
        "contacts",
        "update",
        "Sur",
        "87654321",
        "5",
        "--clear-name",
        "--clear-email",
    ]);
    let row = demo.ok(&["contacts", "get", "Sur"]);
    assert!(row.get("name").is_none() && row.get("email").is_none());
    assert_eq!(row["doc"], "87654321");
    let events = demo.ok(&["events"]).to_string();
    for field in ["87654321", "Almacén", "Ficticia", "example.invalid"] {
        assert!(!events.contains(field));
    }
}

#[test]
fn invalid_edits_leave_the_previous_contact_unchanged() {
    let demo = Demo::new();
    demo.ok(&["contacts", "add", "Sur", "87654321", "5"]);
    let before = demo.ok(&["contacts", "list"]);
    let long = "á".repeat(101);
    for options in [
        &["--email", "bad"][..],
        &["--email", "a@b@example.invalid"],
        &["--email", "caja@example.invalid", "--clear-email"],
        &["--address", "A\nB"],
        &["--name", &long],
        &["--name", "Primero", "--name", "Otro"],
        &["--clear-name", "--clear-name"],
    ] {
        demo.fails(&[&["contacts", "update", "Sur", "87654321", "5"][..], options].concat());
    }
    demo.fails(&["contacts", "add", "Otro", "12345678", "5"]);
    demo.fails(&["contacts", "add", "Otro", "7654321", "5", "--clear-name"]);
    demo.fails(&["contacts", "update", "Sur", "12345678", "5"]);
    demo.fails(&["contacts", "remove", "Sur"]);
    demo.fails(&["contacts", "search", " "]);
    assert_eq!(demo.ok(&["contacts", "list"]), before);
}

#[test]
fn import_uses_the_saved_snapshot_and_history_follows_the_document() {
    let demo = Demo::new();
    let mut request = demo.ok(&["invoice", "example", "C"]);
    request["customer_name"] = "Administración Norte".into();
    request["document_number"] = 87_654_321.into();
    request["print"] = json!({"customer_address":"Dirección de muestra","payment_terms":"Contado"});
    let id = demo.save_invoice(&request);
    let saved = demo.ok(&["contacts", "from-invoice", "Norte", &id]);
    let row = &saved["rows"][0];
    assert_eq!(row["name"], "Administración Norte");
    assert_eq!(row["address"], "Dirección de muestra");
    assert_eq!(row["doc"], "87654321");
    assert!(row.get("payment_terms").is_none());
    demo.fails(&["contacts", "from-invoice", "Repetido", &id]);
    demo.ok(&[
        "contacts",
        "update",
        "Norte",
        "87654321",
        "5",
        "--name",
        "Otro nombre",
        "--email",
        "demo@example.invalid",
    ]);
    let draft = demo.ok(&["fc", "--template", "Muestra", "--customer", "Norte"]);
    assert_eq!(draft["invoice"]["customer_name"], "Otro nombre");
    assert_eq!(
        draft["invoice"]["print"]["customer_address"],
        "Dirección de muestra"
    );
    assert!(!draft.to_string().contains("example.invalid"));
    assert_eq!(
        demo.ok(&["invoice", "get", &id])["customer_name"],
        "Administración Norte"
    );
    request["number"] = 2.into();
    request["document_number"] = 12_345_678.into();
    demo.save_invoice(&request);
    request["number"] = 3.into();
    request["document_number"] = 87_654_321.into();
    let newer = demo.save_invoice(&request);
    let history = demo.ok(&["contacts", "history", "Norte"]);
    assert_eq!(history["count"], 2);
    assert_eq!(history["rows"][0]["id"], newer);
    assert_eq!(history["rows"][1]["id"], id);
    assert!(history["rows"][0].get("invoice").is_none());
    demo.ok(&["init", "Otro perfil", "30000000007", "2", "C"]);
    demo.fails(&["contacts", "from-invoice", "Norte", &id]);
    demo.ok(&["contacts", "add", "Norte", "87654321", "5"]);
    assert_eq!(demo.ok(&["contacts", "history", "Norte"])["count"], 0);
    assert_eq!(
        demo.ok(&["--profile", "Taller Demo", "contacts", "history", "Norte"])["count"],
        2
    );
}

#[test]
fn anonymous_consumers_are_never_merged_into_a_shared_history() {
    let demo = Demo::new();
    for alias in ["Caja", "Mostrador"] {
        demo.ok(&["contacts", "add", alias, "0", "5"]);
        demo.fails(&["contacts", "history", alias]);
    }
    let saved = demo.ok(&[
        "fc",
        "--template",
        "Muestra",
        "--customer",
        "Caja",
        "--confirm",
    ]);
    demo.fails(&[
        "contacts",
        "from-invoice",
        "Otro",
        saved["id"].as_str().unwrap(),
    ]);
}

#[test]
fn a_cuil_does_not_match_a_cuit_with_the_same_digits() {
    let demo = Demo::new();
    let mut request = demo.ok(&["invoice", "example", "B"]);
    request["document_number"] = json!(20_000_000_001_i64);
    request["document_type"] = 86.into();
    let id = demo.save_invoice(&request);
    demo.fails(&["contacts", "from-invoice", "Persona", &id]);
    demo.ok(&["contacts", "add", "Contribuyente", "20000000001", "5"]);
    assert_eq!(
        demo.ok(&["contacts", "search", "20-00000000-1"])["count"],
        1
    );
    assert_eq!(
        demo.ok(&["contacts", "history", "Contribuyente"])["count"],
        0
    );
}

#[test]
fn an_unresolved_or_unbound_invoice_cannot_seed_the_address_book() {
    let demo = Demo::new();
    let mut req = demo.ok(&["invoice", "example", "C"]);
    req["document_number"] = 87_654_321.into();
    let id = demo.save_invoice(&req);
    demo.ok(&["contacts", "add", "Vinculado", "87654321", "5"]);
    let path = demo.0.path().join("data/workspace.json");
    let mut data: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    data["profiles"]["Taller Demo"]["environment"] = "homologation".into();
    for state in [
        "pending",
        "rejected",
        "conflict",
        "simulated",
        "approved",
        "observed",
    ] {
        let entry = &mut data["profiles"]["Taller Demo"]["invoices"][&id];
        entry["state"] = state.into();
        entry["outcome"] = if matches!(state, "approved" | "observed") {
            json!({"state":state,"cae":"11111111111111","expires":req["issue_date"],"codes":[]})
        } else {
            Value::Null
        };
        fs::write(&path, data.to_string()).unwrap();
        demo.fails(&["contacts", "from-invoice", "Destino", &id]);
        let history = demo.ok(&["contacts", "history", "Vinculado"]);
        assert_eq!(history["omitted"], 1);
        assert_eq!(history["rows"], json!([]));
    }
    assert_eq!(demo.ok(&["summary"])["contact_count"], 2);
}
