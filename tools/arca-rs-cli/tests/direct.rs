//! Integration contract with isolated, synthetic workspaces. Never login or
//! construct a live client. The remote cases stop at a local credential check.
use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    process::{Command, Stdio},
};
use tempfile::{TempDir, tempdir};

const DEMO: &str = "Taller Demo";
const ID: &str = "0001-00000001";
const SECRET: &str = "synthetic-test-input";

struct Workspace(TempDir);

impl Workspace {
    fn new() -> Self {
        Self(tempdir().unwrap())
    }

    fn run(&self, args: &[&str], data: &str, expected: i32) -> Value {
        let mut child = Command::new(env!("CARGO_BIN_EXE_arca"))
            .current_dir(self.0.path())
            .env("ARCA_HOME", self.0.path().join("data"))
            .env("ARCA_KEY_HOME", self.0.path().join("keys"))
            .arg("--json")
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut stdin = child.stdin.take().unwrap();
        if !data.is_empty() {
            stdin.write_all(data.as_bytes()).unwrap();
        }
        drop(stdin);
        let output = child.wait_with_output().unwrap();
        for bytes in [&output.stdout, &output.stderr] {
            assert!(!String::from_utf8_lossy(bytes).contains(SECRET));
        }
        assert_eq!(output.status.code(), Some(expected), "{args:?} {output:?}");
        if matches!(expected, 1 | 2) {
            assert!(output.stdout.is_empty());
            let error: Value = serde_json::from_slice(&output.stderr).unwrap();
            assert_eq!(error["error"]["code"], expected);
            return error["error"]["message"].clone();
        }
        assert!(output.stderr.is_empty());
        serde_json::from_slice(&output.stdout).unwrap()
    }

    fn example(&self, kind: &str) -> Value {
        self.run(&["invoice", "example", kind], "", 0)
    }

    fn sandbox(&self) {
        self.run(&["init", "--demo"], "", 0);
    }

    fn private(&self) -> std::path::PathBuf {
        self.0.path().join("data/workspace.json")
    }

    fn remote(&self, environment: &str) {
        self.run(
            &[
                "init",
                "--profile",
                "Local",
                "--issuer",
                "20123456786",
                "--point",
                "1",
                "--env",
                environment,
            ],
            "",
            0,
        );
    }
}

#[test]
fn catalog_examples_are_scriptable_without_an_account_and_cover_all_types() {
    let w = Workspace::new();
    let types = w.run(&["invoice", "types"], "", 0);
    assert_eq!(types["count"], 24);
    assert!(!w.private().exists());
    w.sandbox();
    for row in types["rows"].as_array().unwrap() {
        let kind = row["id"].to_string();
        let req = w.example(&kind);
        assert_eq!(req["voucher_type"], row["id"]);
        let path = format!("output-{kind}.pdf");
        let printed = w.run(
            &[
                "--profile",
                DEMO,
                "invoice",
                "create",
                "-",
                "--issue",
                "sandbox",
                "--pdf",
                &path,
                "--paper",
                "80",
            ],
            &req.to_string(),
            0,
        );
        assert_eq!(printed["environment"], "sandbox");
        assert_eq!(printed["profile"], DEMO);
        assert_eq!(printed["mode"], "direct");
        assert_eq!(printed["state"], "simulated");
        assert_eq!(printed["submitted"], false);
        assert_eq!(printed["pdf_saved"], true);
        assert_eq!(printed["paper"], "80");
        let bytes = fs::read(w.0.path().join(path)).unwrap();
        assert!(bytes.starts_with(b"%PDF-"));
        assert!(!bytes.windows(6).any(|s| s == b"/QR Do"));
        let id = printed["id"].as_str().unwrap();
        let read = w.run(&["invoice", "get", id], "", 0);
        assert_eq!(read["invoice"], printed["invoice"]);
        let numbers = w.run(&["invoice", "last", &kind], "", 0);
        assert_eq!(numbers["last"], 1);
        if row["service"] == "wsfexv1" {
            assert_eq!(numbers["last_export_id"], req["export"]["id"]);
        }
    }
}

#[test]
fn direct_scope_cannot_be_implicit_mixed_or_downgraded() {
    let w = Workspace::new();
    w.sandbox();
    let req = w.example("C").to_string();
    let base = ["--profile", DEMO, "invoice", "create", "-"];
    let before = fs::read(w.private()).unwrap();
    w.run(&["invoice", "create", "-", "--issue", "sandbox"], &req, 1);
    for args in [
        &["--issue", "production"][..],
        &["--issue", "homologation"],
        &["--issue", "sandbox", "--confirm"],
        &["--submit", "--issue", "sandbox"],
        &["--issue", "sandbox", "--approve", "x"],
        &["--correct-rejected", "--issue", "sandbox"],
        &["--issue", "sandbox", "--issue", "sandbox"],
        &["--issue", "sandbox", "--passphrase-line"],
        &["--issue", "sandbox", "--pdf", "a.pdf", "--paper", "letter"],
        &["--issue", "sandbox", "--pdf", "-"],
    ] {
        w.run(&[&base[..], args].concat(), &req, 1);
    }
    fs::write(w.0.path().join("taken.pdf"), b"keep").unwrap();
    w.run(
        &[&base[..], &["--issue", "sandbox", "--pdf", "taken.pdf"]].concat(),
        &req,
        1,
    );
    assert_eq!(fs::read(w.0.path().join("taken.pdf")).unwrap(), b"keep");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("missing", w.0.path().join("link.pdf")).unwrap();
        w.run(
            &[&base[..], &["--issue", "sandbox", "--pdf", "link.pdf"]].concat(),
            &req,
            1,
        );
    }
    assert_eq!(fs::read(w.private()).unwrap(), before);
    let preview = w.run(&base, &req, 0);
    assert_eq!(preview["state"], "draft");
    assert!(preview["mode"].is_null());
}

#[test]
fn failed_print_produces_actionable_argv_without_changing_the_saved_invoice() {
    let w = Workspace::new();
    w.sandbox();
    let invoice = w.example("C").to_string();
    let args = [
        "--profile",
        DEMO,
        "invoice",
        "create",
        "-",
        "--issue",
        "sandbox",
    ];
    let result = w.run(
        &[&args[..], &["--pdf", "missing/a.pdf", "--paper", "58"]].concat(),
        &invoice,
        5,
    );
    assert_eq!(result["state"], "simulated");
    assert_eq!(result["id"], ID);
    assert_eq!(result["pdf_saved"], false);
    let argv = result["pdf_recovery"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(argv[0], "arca");
    assert_eq!(w.run(&argv[1..], "", 0)["paper"], "58");
    assert!(w.0.path().join("otro.pdf").is_file());
    let before = fs::read(w.private()).unwrap();
    let replay = w.run(&args, &invoice, 0);
    assert_eq!(replay["reused"], true);
    assert_eq!(replay["submitted"], false);
    let legacy = w.run(
        &[
            "invoice",
            "create",
            "-",
            "--confirm",
            "--pdf",
            "missing/a.pdf",
        ],
        &invoice,
        3,
    );
    assert_eq!(legacy["pdf_saved"], false);
    assert_eq!(fs::read(w.private()).unwrap(), before);
}

#[test]
fn export_ids_are_consecutive_across_types_even_during_batch_review() {
    let w = Workspace::new();
    w.sandbox();
    let invoice = w.example("19");
    let mut note = w.example("21");
    let regular = w.example("11");
    let preview = ["invoice", "batch", "-"];
    let submit = [
        "--profile",
        DEMO,
        "invoice",
        "batch",
        "-",
        "--issue",
        "sandbox",
    ];
    for invalid in [1, 3] {
        note["export"]["id"] = invalid.into();
        let batch = json!([invoice, regular, note]).to_string();
        for args in [&preview[..], &submit[..]] {
            let error = w.run(args, &batch, 1);
            assert!(
                error
                    .as_str()
                    .unwrap()
                    .contains("Fila 3 · Los identificadores WSFEX")
            );
        }
    }
    assert_eq!(w.run(&["invoice", "list"], "", 0)["rows"], json!([]));
    note["export"]["id"] = 2.into();
    let valid = json!([invoice, regular, note]).to_string();
    assert_eq!(w.run(&preview, &valid, 0)["state"], "draft");
    assert_eq!(w.run(&submit, &valid, 0)["completed"], 3);
}

#[test]
fn direct_batch_reads_stdin_validates_all_rows_and_matches_the_frozen_preview() {
    let w = Workspace::new();
    w.sandbox();
    let batch = w.example("batch");
    let args = [
        "--profile",
        DEMO,
        "invoice",
        "batch",
        "-",
        "--issue",
        "sandbox",
    ];
    let before = fs::read(w.private()).unwrap();
    let preview = w.run(&args[..5], &batch.to_string(), 0);
    assert_eq!(preview["profile"], DEMO);
    assert_eq!(preview["state"], "draft");
    assert_eq!(preview["invoices"].as_array().unwrap().len(), 2);
    assert_eq!(preview["saved"], false);
    assert!(preview["id"].as_str().unwrap().starts_with("LOTE-2-"));
    let mut invalid = batch.clone();
    invalid[1]["number"] = 3.into();
    w.run(&args, &invalid.to_string(), 1);
    w.run(&args, "[]", 1);
    w.run(&args, &json!(vec![&batch[0]; 101]).to_string(), 1);
    assert_eq!(before, fs::read(w.private()).unwrap());
    let saved = w.run(&args, &preview["invoices"].to_string(), 0);
    assert_eq!(saved["id"], preview["id"]);
    assert_eq!(saved["submitted"], false);
    assert_eq!(saved["completed"], 2);
    assert_eq!(saved["rows"][1]["state"], "simulated");
}

#[test]
fn direct_submission_requires_the_bound_profile_even_when_no_token_is_supplied() {
    for env in ["homologation", "production"] {
        let w = Workspace::new();
        w.remote(env);
        let mut invoice = w.example("C");
        invoice["issuer_name"] = "Ejemplo".into();
        invoice["customer_name"] = "Persona".into();
        invoice["document_number"] = 12_345_679.into();
        let before = fs::read(w.private()).unwrap();
        for (kind, data) in [("create", invoice.clone()), ("batch", json!([invoice]))] {
            let args = ["--profile", "Local", "invoice", kind, "-", "--issue", env];
            let error = w.run(&args, &data.to_string(), 1);
            assert!(error.as_str().unwrap().contains("login"), "{error}");
            let implicit = w.run(&args[2..], &data.to_string(), 1);
            assert!(implicit.as_str().unwrap().contains("--profile"));
        }
        assert_eq!(before, fs::read(w.private()).unwrap());
    }
}

#[test]
fn passphrase_and_json_share_a_pipe_but_neither_is_logged() {
    let w = Workspace::new();
    w.remote("homologation");
    let mut profile: Value = serde_json::from_slice(&fs::read(w.private()).unwrap()).unwrap();
    // Invalid bytes reach credential validation but cannot build a client.
    // Reading the passphrase from stdin a second time would fail earlier.
    for name in ["mock-cert", "mock-key"] {
        let path = w.0.path().join(name);
        fs::write(&path, b"invalid synthetic fixture").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
        }
    }
    profile["profiles"]["Local"]["login"] = json!({
        "cert":"mock-cert","key":"mock-key","ticket_key":"absent.ticket","encrypted":true
    });
    fs::write(w.private(), profile.to_string()).unwrap();
    let invoice = w.example("C");
    for (kind, data) in [("create", invoice.clone()), ("batch", json!([invoice]))] {
        let args = [
            "--profile",
            "Local",
            "invoice",
            kind,
            "-",
            "--issue",
            "homologation",
            "--passphrase-line",
        ];
        let rejected = w.run(&args[..7], "", 1);
        assert!(rejected.as_str().unwrap().contains("--passphrase-line"));
        let valid = w.run(&args, &format!("{SECRET}\r\n{data}"), 1);
        assert!(
            valid.as_str().unwrap().contains("validar el certificado"),
            "{valid}"
        );
        let preview = w.run(&args[..5], &data.to_string(), 0);
        let reviewed = [
            &args[..5],
            &[
                "--passphrase-line",
                "--submit",
                "--confirm",
                preview["id"].as_str().unwrap(),
            ],
        ]
        .concat();
        let valid = w.run(&reviewed, &format!("{SECRET}\n{data}"), 1);
        assert!(valid.as_str().unwrap().contains("validar el certificado"));
        for body in [
            SECRET.to_owned(),
            format!("{SECRET}\n{{bad"),
            format!("\n{data}"),
        ] {
            w.run(&args, &body, 1);
        }
    }
    assert_eq!(
        fs::read_to_string(w.private()).unwrap(),
        profile.to_string()
    );
}

#[test]
fn other_processes_cannot_reserve_a_number_while_the_workspace_is_locked() {
    let w = Workspace::new();
    w.sandbox();
    let invoice = w.example("C").to_string();
    let before = fs::read(w.private()).unwrap();
    let lock = fs::OpenOptions::new()
        .write(true)
        .open(w.0.path().join("data/workspace.lock"))
        .unwrap();
    lock.lock().unwrap();
    let args = [
        "--profile",
        DEMO,
        "invoice",
        "create",
        "-",
        "--issue",
        "sandbox",
    ];
    let msg = w.run(&args, "", 1);
    assert!(msg.as_str().unwrap().contains("otro comando"));
    assert_eq!(fs::read(w.private()).unwrap(), before);
    drop(lock);
    assert_eq!(w.run(&args, &invoice, 0)["id"], ID);
}
