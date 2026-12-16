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
        &["--note", "Con nota", "--clear-note"],
        &["--payment-terms", "Contado", "--clear-payment-terms"],
        &["--payment-terms", &"x".repeat(121)],
        &["--note", &long],
        &["--note", "🌾"],
        &["--document-type", "86"],
        &["--document-type", "1"],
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
    let row = demo.ok(&["contacts", "from-invoice", "Persona", &id]);
    assert_eq!(row["rows"][0]["document_type"], 86);
    demo.ok(&[
        "contacts",
        "update",
        "Persona",
        "20000000001",
        "5",
        "--name",
        "Nueva",
    ]);
    assert_eq!(
        demo.ok(&["contacts", "history", "Persona"])["rows"][0]["id"],
        id
    );
    assert_eq!(
        demo.ok(&["fc", "--template", "Muestra", "--customer", "Persona"])["invoice"]["document_type"],
        86
    );
    demo.fails(&[
        "contacts",
        "add",
        "Repetido",
        "20000000001",
        "5",
        "--document-type",
        "86",
    ]);
    demo.ok(&["contacts", "add", "Contribuyente", "20000000001", "5"]);
    assert_eq!(
        demo.ok(&["contacts", "search", "20-00000000-1"])["count"],
        2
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

#[test]
fn document_type_is_validated_before_saving_or_billing() {
    let demo = Demo::new();
    for (number, vat, kind) in [
        ("20000000000", "5", "86"),
        ("20000000000", "5", "87"),
        ("20000000001", "5", "96"),
        ("20000000001", "1", "86"),
        ("20000000001", "4", "87"),
        ("00000001", "5", "96"),
        ("12345677", "1", "96"),
        ("1", "5", "99"),
        ("0", "5", "96"),
        ("0", "1", "99"),
    ] {
        demo.fails(&[
            "contacts",
            "add",
            "Prueba",
            number,
            vat,
            "--document-type",
            kind,
        ]);
    }
    demo.ok(&[
        "contacts",
        "add",
        "Prueba",
        "20000000001",
        "5",
        "--document-type",
        "87",
    ]);
    let saved = demo.ok(&[
        "fc",
        "--template",
        "Muestra",
        "--customer",
        "Prueba",
        "--confirm",
    ]);
    assert_eq!(saved["invoice"]["document_type"], 87);
    assert_eq!(demo.ok(&["contacts", "history", "Prueba"])["count"], 1);
    demo.ok(&[
        "contacts",
        "update",
        "Prueba",
        "20000000001",
        "5",
        "--document-type",
        "80",
    ]);
    assert_eq!(demo.ok(&["contacts", "history", "Prueba"])["count"], 0);
    let id = saved["id"].as_str().unwrap();
    assert_eq!(
        demo.ok(&["contacts", "from-invoice", "Anterior", id])["rows"][0]["document_type"],
        87
    );
}

#[test]
fn contact_print_defaults_override_profile_and_yield_to_sale_flags() {
    let demo = Demo::new();
    let prefs = json!({"issuer_name":"Taller Demo","paper":"a4","details":{"payment_terms":"Contado","note":"Desde el perfil"}});
    fs::write(demo.0.path().join("prefs.json"), prefs.to_string()).unwrap();
    demo.ok(&["profiles", "print", "set", "prefs.json"]);
    demo.ok(&[
        "contacts",
        "add",
        "Taller",
        "34567890",
        "5",
        "--payment-terms",
        "Cuenta corriente",
        "--note",
        "Entregar en sucursal",
    ]);
    demo.ok(&[
        "contacts",
        "update",
        "Taller",
        "34567890",
        "5",
        "--name",
        "Taller Centro",
    ]);
    let bill = ["fc", "--template", "Muestra", "--customer", "Taller"];
    let defaults = demo.ok(&bill);
    assert_eq!(
        defaults["invoice"]["print"]["payment_terms"],
        "Cuenta corriente"
    );
    assert_eq!(defaults["invoice"]["print"]["note"], "Entregar en sucursal");
    let direct = demo.ok(&[
        &bill[..],
        &[
            "--payment-terms",
            "Transferencia",
            "--note",
            "Pago recibido",
        ],
    ]
    .concat());
    assert_eq!(direct["invoice"]["print"]["payment_terms"], "Transferencia");
    assert_eq!(direct["invoice"]["print"]["note"], "Pago recibido");
    assert_eq!(
        demo.ok(&bill)["invoice"]["print"],
        defaults["invoice"]["print"]
    );
    demo.ok(&[
        "contacts",
        "update",
        "Taller",
        "34567890",
        "5",
        "--clear-payment-terms",
        "--clear-note",
    ]);
    assert_eq!(demo.ok(&bill)["invoice"]["print"], prefs["details"]);
    let events = demo.ok(&["events"]).to_string();
    for item in ["Cuenta corriente", "Entregar en sucursal", "Pago recibido"] {
        assert!(!events.contains(item));
    }
}

#[test]
fn export_history_uses_destination_and_exact_tax_id() {
    let demo = Demo::new();
    let mut request = demo.ok(&["invoice", "example", "E"]);
    request["export"]["customer_id"] = "001-Original".into();
    let id = demo.save_invoice(&request);
    let saved = demo.ok(&["contacts", "from-invoice", "Destino", &id]);
    let row = &saved["rows"][0];
    assert_eq!(
        row["export"],
        json!({"destination":212,"customer_id":"001-Original"})
    );
    assert_eq!(row["address"], request["export"]["address"]);
    assert!(row.get("doc").is_none() && row.get("vat").is_none());
    demo.fails(&["contacts", "from-invoice", "Duplicado", &id]);
    for (i, (dest, tax_id)) in [(211, "001-Original"), (212, "001-Otro")]
        .into_iter()
        .enumerate()
    {
        request["number"] = json!(i + 2);
        request["export"]["id"] = json!(i + 2);
        request["export"]["destination"] = json!(dest);
        request["export"]["customer_id"] = tax_id.into();
        demo.save_invoice(&request);
    }
    let history = demo.ok(&["contacts", "history", "Destino"]);
    assert_eq!(history["count"], 1);
    assert_eq!(history["rows"][0]["id"], id);
    let fields = ["--name", "Nuevo destino", "--address", "Plaza Demo"];
    demo.ok(&[
        &["contacts", "add-export", "Segundo", "211", "001-Original"][..],
        &fields,
    ]
    .concat());
    assert_eq!(demo.ok(&["contacts", "search", "001-original"])["count"], 2);
    assert_eq!(
        demo.ok(&["contacts", "history", "Segundo"])["rows"][0]["number"],
        2
    );
    demo.fails(
        &[
            &[
                "contacts",
                "update-export",
                "Segundo",
                "212",
                "001-Original",
            ][..],
            &fields,
        ]
        .concat(),
    );
    demo.ok(&[
        &["contacts", "update-export", "Segundo", "212", "001-Otro"][..],
        &fields,
    ]
    .concat());
    assert_eq!(
        demo.ok(&["contacts", "history", "Segundo"])["rows"][0]["number"],
        3
    );
    assert_eq!(
        demo.ok(&["invoice", "get", &id])["invoice"]["export"]["customer_id"],
        "001-Original"
    );
    assert!(!demo.ok(&["events"]).to_string().contains("001-Original"));
}

#[test]
fn apply_customer_only_saves_a_new_export_draft() {
    let demo = Demo::new();
    let fields = ["--name", "Norte exterior", "--address", "Plaza 7"];
    for (code, tax_id) in [
        ("0", "Prueba"),
        ("1000", "Prueba"),
        ("212", " "),
        ("212", "\n"),
        ("212", &"x".repeat(51)),
    ] {
        demo.fails(
            &[
                &["contacts", "add-export", "Exterior", code, tax_id][..],
                &fields,
            ]
            .concat(),
        );
    }
    demo.fails(&[
        "contacts",
        "add-export",
        "Exterior",
        "211",
        "001-EX",
        "--name",
        "Exterior",
    ]);
    demo.ok(&[
        &["contacts", "add-export", "Exterior", "211", "001-EX"][..],
        &fields,
    ]
    .concat());
    demo.fails(&["contacts", "update", "Exterior", "34567890", "5"]);
    demo.fails(
        &[
            &[
                "contacts",
                "update-export",
                "Cliente de prueba",
                "211",
                "001-OT",
            ][..],
            &fields,
        ]
        .concat(),
    );
    demo.fails(&["fc", "--template", "Muestra", "--customer", "Exterior"]);
    let apply = [
        "invoice",
        "apply-customer",
        "Exterior",
        "original.json",
        "--save-draft",
        "draft.json",
    ];
    let input = demo.0.path().join("original.json");
    let output = demo.0.path().join("draft.json");
    for class in ["C", "20", "21"] {
        let request = demo.ok(&["invoice", "example", class]);
        fs::write(&input, request.to_string()).unwrap();
        demo.fails(&apply);
        assert!(!output.exists());
    }
    let mut request = demo.ok(&["invoice", "example", "E"]);
    request["print"] = json!({"note":"Conservar"});
    fs::write(&input, request.to_string()).unwrap();
    demo.fails(&[
        "invoice",
        "apply-customer",
        "Cliente de prueba",
        "original.json",
        "--save-draft",
        "draft.json",
    ]);
    demo.fails(&[&apply[..], &["--submit"]].concat());
    let result = demo.ok(&apply);
    assert_eq!(result["submitted"], false);
    assert_eq!(result["state"], "draft");
    assert_eq!(demo.ok(&["summary"])["invoice_count"], 0);
    assert_eq!(fs::read_to_string(&input).unwrap(), request.to_string());
    demo.fails(&apply);
    let draft: Value = serde_json::from_slice(&fs::read(&output).unwrap()).unwrap();
    let mut expected = request.clone();
    expected["customer_name"] = "Norte exterior".into();
    expected["export"]["address"] = "Plaza 7".into();
    expected["export"]["destination"] = 211.into();
    expected["export"]["customer_id"] = "001-EX".into();
    assert_eq!(draft, expected);
    demo.save_invoice(&request);
    demo.fails(&[
        "invoice",
        "apply-customer",
        "Exterior",
        "original.json",
        "--save-draft",
        "new.json",
    ]);
    assert!(!demo.0.path().join("new.json").exists());
}
