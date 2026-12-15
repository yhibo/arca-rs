//! Scripted keyboard flows. The callback is synthetic and never touches storage.
use super::*;
use serde_json::json;
use std::cell::RefCell;
use unicode_width::UnicodeWidthStr;

fn summary() -> Value {
    json!({"environment":"sandbox","profile":"Práctica","issuer":30_000_000_007_i64,"point_of_sale":8,"class":"C","next_number":2,
        "next_numbers":{"11":2,"12":3,"13":4,"15":9},"contact_count":1,"invoice_count":1,"template_count":1})
}

fn original() -> Value {
    json!({"issuer_name":"Práctica","voucher_type":11,"number":1,"issue_date":"20261201","point_of_sale":8,
        "document_number":12345678,"document_type":96,"customer_name":"Taller Sur","vat_status":5,"concept":1,
        "lines":[{"description":"Muestra","quantity":1,"unit_price":"121.00","vat":"class_c"}]})
}

fn mock(call: &[String]) -> Response {
    let args = call.iter().map(String::as_str).collect::<Vec<_>>();
    Ok(match args.as_slice() {
        ["summary"] => summary(),
        ["contacts", "list"] => json!({"rows":[{"alias":"Taller Sur","doc":12345678,"vat":5}]}),
        ["templates", "list"] => {
            json!({"rows":[{"alias":"Modelo","concept":"Muestra","amount":"121.00"}]})
        }
        ["invoice", "list"] => {
            json!({"rows":[{"id":"C1","customer_name":"Taller Sur","total":"121.00"}]})
        }
        ["invoice", "get", "C1"] => json!({"invoice":original(),"total":"121.00"}),
        ["invoice", "create-json", _] => json!({"total":"121.00","message":"Vista previa"}),
        ["invoice", "create-json", _, "--confirm"] => json!({"title":"Guardado","total":"121.00"}),
        _ => json!({"title":"Local","rows":[]}),
    })
}

fn press(app: &mut App<'_>, keys: &[Code]) {
    for &key in keys {
        app.key(key, 12).unwrap();
    }
}

fn preview(app: &App<'_>) -> Value {
    let Screen::Page(Page {
        intent: Intent::Confirm(cmd),
        ..
    }) = app.current()
    else {
        panic!("expected review")
    };
    assert_eq!(cmd[3], "--confirm");
    serde_json::from_str(&cmd[2]).unwrap()
}

fn basic(app: &mut App<'_>) {
    press(
        app,
        &[
            Code::Char('f'),
            Code::F(2),
            Code::Enter,
            Code::F(5),
            Code::F(3),
            Code::Enter,
            Code::F(5),
            Code::Enter,
        ],
    );
}

#[test]
fn complete_bill_uses_contacts_and_templates_and_confirms_exactly_once() {
    let calls = RefCell::new(Vec::new());
    let mut dispatch = |a: &[String]| {
        calls.borrow_mut().push(a.to_vec());
        mock(a)
    };
    let mut app = App::start(&mut dispatch).unwrap();
    basic(&mut app);
    let draft = preview(&app);
    assert_eq!(draft["number"], 2);
    assert_eq!(draft["lines"], original()["lines"]);
    assert_eq!(draft["document_number"], 12345678);
    press(&mut app, &[Code::Enter]);
    assert!(app.paste("s\n").is_err());
    assert!(!calls.borrow().iter().any(|a| a.len() == 4));
    press(&mut app, &[Code::Char('S'), Code::Char('s')]);
    let calls = calls.borrow();
    let write = calls.iter().filter(|a| a.len() == 4).collect::<Vec<_>>();
    assert_eq!(write.len(), 1);
    assert_eq!(write[0][2], calls.iter().find(|a| a.len() == 3).unwrap()[2]);
}

#[test]
fn cancellation_and_profile_changes_do_not_write() {
    let mut dispatch = |a: &[String]| {
        assert_ne!(a.len(), 4);
        mock(a)
    };
    let mut app = App::start(&mut dispatch).unwrap();
    basic(&mut app);
    press(&mut app, &[Code::Esc, Code::Enter]);
    app.summary["next_numbers"]["11"] = 9.into();
    assert!(app.key(Code::Char('s'), 10).is_err());
    assert!(matches!(app.current(), Screen::Home(_)));
    app.summary["environment"] = "homologation".into();
    press(&mut app, &[Code::Char('f')]);
    assert!(matches!(
        app.current(),
        Screen::Page(Page {
            intent: Intent::Access,
            ..
        })
    ));
}

#[test]
fn notes_preserve_the_original_and_lock_the_recipient() {
    for (key, kind, number) in [('n', 13, 4), ('d', 12, 3)] {
        let mut callback = mock;
        let mut app = App::start(&mut callback).unwrap();
        press(
            &mut app,
            &[
                Code::Char('c'),
                Code::Enter,
                Code::Char(key),
                Code::F(2),
                Code::Enter,
                Code::Enter,
            ],
        );
        let bill = preview(&app);
        assert_eq!(bill["voucher_type"], kind);
        assert_eq!(bill["number"], number);
        assert_eq!(
            bill["originals"],
            json!([{"point_of_sale":8,"number":1,"voucher_type":11,"issue_date":"20261201"}])
        );
        assert_eq!(bill["customer_name"], "Taller Sur");
        assert_eq!(bill["document_type"], 96);
    }
}

#[test]
fn reuse_as_receipt_with_service_dates_and_editable_lines() {
    let mut callback = mock;
    let mut app = App::start(&mut callback).unwrap();
    press(
        &mut app,
        &[Code::Char('c'), Code::Enter, Code::Char('r'), Code::Right],
    );
    let Some(Screen::Form(form)) = app.stack.last_mut() else {
        panic!()
    };
    form.put("concept", "2");
    press(
        &mut app,
        &[
            Code::F(5),
            Code::F(5),
            Code::Char('a'),
            Code::F(3),
            Code::Enter,
            Code::F(5),
            Code::Char('b'),
            Code::Char('e'),
        ],
    );
    let Some(Screen::Form(form)) = app.stack.last_mut() else {
        panic!()
    };
    form.put("unit_price", "0,02");
    press(&mut app, &[Code::F(5), Code::Enter]);
    let draft = preview(&app);
    assert_eq!(draft["voucher_type"], 15);
    assert_eq!(draft["number"], 9);
    assert!(draft["service"].is_object());
    assert_eq!(draft["lines"].as_array().unwrap().len(), 1);
    assert_eq!(draft["lines"][0]["unit_price"], "0.02");
    assert!(draft.get("originals").is_none());
}

#[test]
fn first_run_and_export_require_explicit_confirmation() {
    let mut dispatch = |a: &[String]| match a.first().map(String::as_str) {
        Some("summary") => Ok(json!({"profile":null,"environment":"sandbox"})),
        _ => panic!("unexpected write"),
    };
    let mut app = App::start(&mut dispatch).unwrap();
    press(&mut app, &[Code::Char('d'), Code::Enter]);
    let Screen::Page(Page {
        intent: Intent::Confirm(cmd),
        ..
    }) = app.current()
    else {
        panic!()
    };
    assert_eq!(cmd, &args(&["init", "--demo"]));
    press(&mut app, &[Code::Esc, Code::Char('n')]);
    let Some(Screen::Form(form)) = app.stack.last_mut() else {
        panic!()
    };
    form.put("alias", "Taller Sur");
    form.put("issuer", "30-00000000-7");
    form.put("point", "1");
    press(&mut app, &[Code::F(5)]);
    let Screen::Page(Page {
        intent: Intent::Confirm(cmd),
        ..
    }) = app.current()
    else {
        panic!()
    };
    assert_eq!(
        cmd,
        &args(&[
            "init",
            "--profile",
            "Taller Sur",
            "--issuer",
            "30000000007",
            "--point",
            "1",
            "--class",
            "C",
            "--env",
            "production"
        ])
    );
    let mut callback = mock;
    let mut app = App::start(&mut callback).unwrap();
    press(&mut app, &[Code::Char('e'), Code::Right, Code::Enter]);
    app.paste("carpeta de prueba/lista.json").unwrap();
    press(&mut app, &[Code::Enter]);
    let Screen::Page(Page {
        intent: Intent::Confirm(cmd),
        ..
    }) = app.current()
    else {
        panic!()
    };
    assert_eq!(
        cmd,
        &args(&["export", "json", "carpeta de prueba/lista.json"])
    );
}

#[test]
fn table_filters_and_pdf_actions_do_not_reinterpret_paths() {
    let mut callback = mock;
    let mut app = App::start(&mut callback).unwrap();
    press(&mut app, &[Code::Char('c'), Code::Char('/')]);
    app.paste("tAllEr").unwrap();
    press(
        &mut app,
        &[
            Code::Enter,
            Code::Enter,
            Code::Char('p'),
            Code::Right,
            Code::Enter,
        ],
    );
    app.paste("local/Informe de prueba.pdf").unwrap();
    press(&mut app, &[Code::Enter]);
    let Screen::Page(Page {
        intent: Intent::Confirm(cmd),
        ..
    }) = app.current()
    else {
        panic!()
    };
    assert_eq!(
        cmd,
        &args(&[
            "invoice",
            "pdf",
            "C1",
            "--output",
            "local/Informe de prueba.pdf",
            "--paper",
            "58"
        ])
    );
}

#[test]
fn calendar_price_and_unicode_editing_are_exact() {
    let mut dates = Form::new(Goal::Dates, "C");
    dates.put("start", "29/02/2025");
    assert!(dates.values().is_err());
    dates.put("start", "29/02/2024");
    dates.put("end", "20240229");
    assert_eq!(dates.values().unwrap()["start"], "20240229");
    let mut item = Form::new(Goal::Item, "C");
    let description = &mut item.fields[0];
    description.insert("Ñ雪").unwrap();
    description.edit(Code::Left).unwrap();
    description.edit(Code::Backspace).unwrap();
    assert_eq!(description.value, "雪");
    for price in ["0", "1.234,50", "0,003", "-1", "3e2", "1,", "0.00"] {
        item.put("unit_price", price);
        assert!(item.values().is_err());
    }
    item.put("unit_price", "00001,2");
    assert_eq!(item.values().unwrap()["unit_price"], "1.20");
}

#[test]
fn disable_control_injection_and_reflow_small_displays() {
    let mut callback = mock;
    let mut app = App::start(&mut callback).unwrap();
    app.summary["profile"] = "Árbol 雪\x1b[2J\u{202e}".into();
    for key in [
        Code::Down,
        Code::F(1),
        Code::Esc,
        Code::Char('f'),
        Code::F(2),
        Code::Enter,
    ] {
        press(&mut app, &[key]);
        for (cols, height) in [(10, 7), (35, 11), (42, 14), (80, 24), (160, 60)] {
            let frame = view::render(&app, cols, height);
            assert!(frame.lines.len() <= height);
            for l in frame.lines {
                assert!(l.text.width() <= cols);
                assert!(l.text.chars().all(printable));
            }
        }
    }
    assert!(app.paste("un dato\nS").is_err());
    assert!(app.paste("\x1b]8;;URL").is_err());
    assert!(
        !view::details(&json!({"secret":"nunca","password":"nunca","login":{"key":"nunca"}}))
            .join("")
            .contains("nunca")
    );
}

#[test]
fn controller_preview_displays_each_line_once_and_formats_local_events() {
    let mut dispatch = |a: &[String]| {
        if a.get(1).is_some_and(|v| v == "create-json") {
            let invoice: Value = serde_json::from_str(&a[2]).unwrap();
            Ok(
                json!({"total":"121.00","customer_name":"Taller Sur","invoice":invoice,"rows":invoice["lines"]}),
            )
        } else {
            mock(a)
        }
    };
    let mut app = App::start(&mut dispatch).unwrap();
    basic(&mut app);
    let Screen::Page(p) = app.current() else {
        panic!()
    };
    let visible = p.lines.join(" ");
    assert_eq!(visible.matches("Taller Sur").count(), 1);
    assert_eq!(visible.matches("Muestra").count(), 1);
    let event = view::details(&json!({"timestamp":0,"result":"simulated"})).join(" ");
    assert!(event.contains("31/12/1969 21:00"));
    assert!(event.contains("Simulado"));
}

const APPROVAL: &str = "AA66BBAA0044";
const REMOTE_ID: &str = "0008-00000017";

fn remote_mock(environment: &str, call: &[String]) -> Response {
    if call == ["summary"] {
        let mut value = summary();
        value["environment"] = environment.into();
        value["credentials_configured"] = true.into();
        return Ok(value);
    }
    assert_eq!(&call[..2], ["--profile", "Práctica"]);
    let fields = call[2..].iter().map(String::as_str).collect::<Vec<_>>();
    let mut value = match fields.as_slice() {
        ["invoice", "last", "11"] => {
            json!({"last":16,"next":17,"point_of_sale":8,"voucher_type":11})
        }
        ["invoice", "create-json", raw, rest @ ..] => {
            let invoice: Value = serde_json::from_str(raw).unwrap();
            assert_eq!(invoice["number"], 17);
            let mut draft = json!({"state":"draft","submitted":false,"profile":"Práctica","issuer":30_000_000_007_i64,"currency":"PES","total":"121.00",
               "id":REMOTE_ID,"number":17,"point_of_sale":8,"voucher_type":11,"invoice":invoice});
            if rest.is_empty() {
                if environment == "production" {
                    draft["confirmation"] = APPROVAL.into();
                }
            } else {
                if environment == "production" {
                    assert_eq!(
                        rest,
                        &["--submit", "--confirm", REMOTE_ID, "--approve", APPROVAL]
                    );
                } else {
                    assert_eq!(rest, &["--submit", "--confirm", REMOTE_ID]);
                }
                draft["state"] = "pending".into();
                draft["submitted"] = true.into();
            }
            draft
        }
        ["invoice", "reconcile", REMOTE_ID] => {
            json!({"id":REMOTE_ID,"state":"approved","invoice":original()})
        }
        ["points", "list"] => {
            json!({"status":"no_results","code":602,"message":"ARCA 602 · Sin puntos para mostrar.","rows":[]})
        }
        ["activities", "list"] => json!({"rows":[{"id":111,"description":"Práctica","order":1}]}),
        ["readiness"] => {
            json!({"ready":false,"authenticated":true,"rows":[{"check":"Punto de venta","status":"unconfirmed"}]})
        }
        ["invoice", "lookup", REMOTE_ID] => {
            json!({"number":17,"point_of_sale":8,"state":"approved"})
        }
        ["rates", "DOL"] => json!({"currency":"DOL","rate":"1000.00"}),
        ["taxpayer", "lookup", "self"] => json!({"status":"Activo"}),
        _ => mock(&call[2..])?,
    };
    value["environment"] = environment.into();
    Ok(value)
}

fn type_code(app: &mut App<'_>, code: &str) {
    for c in code.chars() {
        press(app, &[Code::Char(c)]);
    }
}

fn screen(app: &App<'_>) -> String {
    view::render(app, 90, 32)
        .lines
        .iter()
        .map(|row| row.text.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn remote_issue_requires_typed_challenge_and_matching_destination() {
    for (environment, code) in [("production", APPROVAL), ("homologation", REMOTE_ID)] {
        let calls = RefCell::new(Vec::new());
        let mut controller = |action: &[String]| {
            calls.borrow_mut().push(action.to_vec());
            remote_mock(environment, action)
        };
        let mut app = App::start(&mut controller).unwrap();
        app.viewport = (42, 14);
        basic(&mut app);
        assert!(screen(&app).contains(REMOTE_ID));
        assert!(!screen(&app).contains(APPROVAL));
        assert!(app.key(Code::Char('e'), 8).is_err());
        press(
            &mut app,
            &[Code::Char('s'), Code::Enter, Code::End, Code::Char('e')],
        );
        assert!(app.approving());
        assert!(screen(&app).contains(code));
        assert!(app.paste(code).is_err());
        type_code(&mut app, "FFF");
        assert!(app.key(Code::Enter, 8).is_err());
        type_code(&mut app, code);
        press(&mut app, &[Code::Esc, Code::Char('e')]);
        assert!(app.key(Code::Enter, 8).is_err());
        assert!(!calls.borrow().iter().flatten().any(|s| s == "--submit"));
        type_code(&mut app, code);
        press(&mut app, &[Code::Enter]);
        assert!(screen(&app).contains("Conciliar"));
        assert!(app.key(Code::Char('p'), 8).is_err());
        press(&mut app, &[Code::Char('x'), Code::Enter]);
        assert!(!calls.borrow().iter().flatten().any(|s| s == "reconcile"));
        press(&mut app, &[Code::Char('s'), Code::Char('p'), Code::Enter]);
        assert!(matches!(app.current(),Screen::Form(form) if form.goal==Goal::Pdf));
        let calls = calls.borrow();
        let creates: Vec<_> = calls
            .iter()
            .filter(|v| v.get(3).is_some_and(|op| op == "create-json"))
            .collect();
        assert_eq!(creates.len(), 2);
        assert_eq!(creates[0][4], creates[1][4]);
        assert_eq!(
            calls
                .iter()
                .flatten()
                .filter(|s| s.as_str() == "--submit")
                .count(),
            1
        );
    }
}

#[test]
fn profile_switch_during_confirmation_cancels_issue() {
    let mut checks = 0;
    let mut controller = |action: &[String]| {
        assert!(!action.iter().any(|s| s == "--submit"));
        let mut value = remote_mock("production", action)?;
        if action == ["summary"] {
            checks += 1;
            if checks == 3 {
                value["profile"] = "Otro perfil".into();
            }
        }
        Ok(value)
    };
    let mut app = App::start(&mut controller).unwrap();
    basic(&mut app);
    press(&mut app, &[Code::End, Code::Char('e')]);
    type_code(&mut app, APPROVAL);
    assert!(app.key(Code::Enter, 10).is_err());
    assert!(matches!(app.current(), Screen::Home(_)));
}

#[test]
fn error_after_authorization_never_offers_a_resend() {
    let mut attempts = 0;
    let mut controller = |action: &[String]| {
        if action.iter().any(|s| s == "--submit") {
            attempts += 1;
            return Err("No hay respuesta.".into());
        }
        remote_mock("production", action)
    };
    let mut app = App::start(&mut controller).unwrap();
    basic(&mut app);
    press(&mut app, &[Code::End, Code::Char('e')]);
    type_code(&mut app, APPROVAL);
    press(&mut app, &[Code::Enter]);
    assert!(screen(&app).contains("No reenvíes"));
    assert!(!screen(&app).contains(APPROVAL));
    press(&mut app, &[Code::Char('s'), Code::Enter, Code::Esc]);
    assert_eq!(attempts, 1);
}

#[test]
fn disclosures_are_required_for_unidentified_production_customers() {
    let mut controller = |action: &[String]| remote_mock("production", action);
    let mut app = App::start(&mut controller).unwrap();
    press(&mut app, &[Code::Char('f')]);
    let Some(Screen::Form(form)) = app.stack.last_mut() else {
        panic!()
    };
    form.put("document_type", "99");
    form.put("document_number", "0");
    form.put("customer_name", "Consumidor final");
    press(&mut app, &[Code::F(5)]);
    assert!(app.key(Code::F(5), 10).is_err());
    assert!(app.draft["identification_not_required"].is_null());
    press(
        &mut app,
        &[
            Code::Right,
            Code::Enter,
            Code::F(3),
            Code::Enter,
            Code::F(5),
            Code::Enter,
        ],
    );
    assert!(app.draft["identification_not_required"] == true);
    press(&mut app, &[Code::Esc, Code::Esc, Code::Esc]);
    let Some(Screen::Form(form)) = app.stack.last_mut() else {
        panic!()
    };
    form.put("document_type", "96");
    form.put("document_number", "12345678");
    press(&mut app, &[Code::F(5)]);
    assert!(app.draft["identification_not_required"].is_null());
}

#[test]
fn tutorial_never_opens_production_issuance_for_a_practice_step() {
    let mut controller = |action: &[String]| {
        assert_eq!(action, ["summary"]);
        remote_mock("production", action)
    };
    let mut app = App::start(&mut controller).unwrap();
    press(&mut app, &[Code::Char('h')]);
    for k in ['f', 'c', 'v', 'l'] {
        assert!(app.key(Code::Char(k), 10).is_err());
    }
    press(&mut app, &[Code::Char('n')]);
    assert!(matches!(app.current(),Screen::Form(f) if f.fields[0].value=="homologation"));
    let mut controller = |action: &[String]| remote_mock("homologation", action);
    let mut app = App::start(&mut controller).unwrap();
    press(&mut app, &[Code::Char('h'), Code::Char('p')]);
    app.paste("Mi producción").unwrap();
    press(&mut app, &[Code::Enter, Code::Char('7'), Code::Enter]);
    assert!(
        matches!(app.current(),Screen::Page(Page {intent:Intent::Confirm(action),..}) if action== &args(&["promote","--profile","Mi producción","--point","7"]))
    );
    assert!(!screen(&app).contains("30000000007"));
}

#[test]
fn queries_show_no_results_distinctly_and_never_submit() {
    let mut controller = |action: &[String]| {
        assert!(!action.iter().any(|s| s == "--submit"));
        remote_mock("homologation", action)
    };
    let mut app = App::start(&mut controller).unwrap();
    press(&mut app, &[Code::Char('l'), Code::Char('p')]);
    assert!(screen(&app).contains("602"));
    press(&mut app, &[Code::Esc, Code::Char('a')]);
    assert!(screen(&app).contains("111"));
    press(&mut app, &[Code::Esc, Code::Char('i')]);
    assert!(screen(&app).contains("Sin confirmar"));
    press(&mut app, &[Code::Esc, Code::Char('n'), Code::Enter]);
    assert!(screen(&app).contains("Siguiente  ·  17"));
    press(
        &mut app,
        &[Code::Esc, Code::Esc, Code::Char('t'), Code::F(5)],
    );
    assert!(screen(&app).contains("1000.00"));
    press(&mut app, &[Code::Esc, Code::Esc, Code::Char('d')]);
    assert!(screen(&app).contains("Activo"));
    press(&mut app, &[Code::Esc, Code::Char('c')]);
    app.paste(REMOTE_ID).unwrap();
    press(&mut app, &[Code::Enter]);
    assert!(screen(&app).contains("Aprobado"));
}

#[test]
fn login_review_masks_paths_and_only_sends_key_options_to_controller() {
    let cert = if cfg!(windows) {
        r"C:\demo\issuer.pem"
    } else {
        "/demo/issuer.pem"
    };
    let private = if cfg!(windows) {
        r"C:\demo\private.pem"
    } else {
        "/demo/private.pem"
    };
    for encrypted in [true, false] {
        let mut calls = 0;
        let mut controller = |action: &[String]| {
            if action.get(2).is_some_and(|name| name == "login") {
                let mut expected = args(&[
                    "--profile",
                    "Práctica",
                    "login",
                    "--cert",
                    cert,
                    "--key",
                    private,
                    "--service",
                    "wsfev1",
                ]);
                if encrypted {
                    expected.push("--encrypted".into());
                }
                assert_eq!(action, expected);
                calls += 1;
                return Ok(json!({"authenticated":true,"environment":"production"}));
            }
            remote_mock("production", action)
        };
        let mut app = App::start(&mut controller).unwrap();
        press(
            &mut app,
            &[Code::Char('l'), Code::Char('v'), Code::Char('v')],
        );
        assert!(app.paste("-----BEGIN").is_err());
        app.paste(cert).unwrap();
        press(&mut app, &[Code::Enter]);
        app.paste(private).unwrap();
        press(&mut app, &[Code::Enter]);
        if !encrypted {
            press(&mut app, &[Code::Right]);
        }
        press(&mut app, &[Code::F(5)]);
        let review = screen(&app);
        assert!(!review.contains(cert));
        assert!(!review.contains(private));
        assert_eq!(review.contains("sin mostrarla"), encrypted);
        press(&mut app, &[Code::Char('s')]);
        assert_eq!(calls, 1);
    }
}

#[test]
fn imported_export_and_credit_use_only_the_payload_reviewed_in_memory() {
    for kind in [19, 201] {
        let id = format!("{kind:03}-0008-00000017");
        let mut invoice = original();
        invoice["voucher_type"] = kind.into();
        invoice["number"] = 17.into();
        let currency = if kind == 19 { "DOL" } else { "PES" };
        if kind == 19 {
            invoice["export"] = json!({"id":8,"destination":212,"language":1,"customer_id":"Prueba","address":"Simulada","payment":"Transferencia","currency":currency,"rate":"1000.00","unit":7});
        } else {
            invoice["credit"] = json!({"due":"20270131","cbu":"0000000000000000001234","channel":"ADC","owner_verified":true,"no_delivery_notes":true});
        }
        let mut imports = 0;
        let mut sends = 0;
        let mut controller = |action: &[String]| {
            let fields = action.iter().map(String::as_str).collect::<Vec<_>>();
            match fields.as_slice() {
                [
                    "--profile",
                    "Práctica",
                    "invoice",
                    "create",
                    "mi archivo.json",
                ] => {
                    imports += 1;
                    Ok(
                        json!({"id":id,"invoice":invoice,"number":17,"voucher_type":kind,"point_of_sale":8,
                      "issuer":30_000_000_007_i64,"profile":"Práctica","state":"draft","environment":"production",
                      "submitted":false,"confirmation":APPROVAL,"total":"121.00","currency":currency}),
                    )
                }
                [
                    "--profile",
                    "Práctica",
                    "invoice",
                    "create-json",
                    json,
                    "--submit",
                    "--confirm",
                    confirmed,
                    "--approve",
                    APPROVAL,
                ] => {
                    sends += 1;
                    assert_eq!(serde_json::from_str::<Value>(json).unwrap(), invoice);
                    assert_eq!(*confirmed, id);
                    Ok(
                        json!({"id":id,"state":"pending","invoice":invoice,"environment":"production"}),
                    )
                }
                _ => remote_mock("production", action),
            }
        };
        let mut app = App::start(&mut controller).unwrap();
        press(&mut app, &[Code::Char('j')]);
        app.paste("-").unwrap();
        assert!(app.key(Code::Enter, 12).is_err());
        press(&mut app, &[Code::Backspace]);
        app.paste("mi archivo.json").unwrap();
        press(&mut app, &[Code::Enter, Code::Char('s')]);
        let text = screen(&app);
        assert!(text.contains(currency));
        assert!(text.contains(if kind == 19 { "WSFEX" } else { "MiPyME" }));
        assert!(!text.contains("0000000000000000001234"));
        press(&mut app, &[Code::End, Code::Char('e')]);
        type_code(&mut app, APPROVAL);
        press(&mut app, &[Code::Enter]);
        assert_eq!((imports, sends), (1, 1));
    }
}

#[test]
fn correction_is_only_offered_for_rejections_and_keeps_the_same_reference() {
    let mut issued = 0;
    let mut controller = |action: &[String]| {
        let fields = action.iter().map(String::as_str).collect::<Vec<_>>();
        match fields.as_slice() {
            ["--profile", "Práctica", "invoice", "get", "C1"] => {
                Ok(json!({"id":REMOTE_ID,"state":"rejected","invoice":original()}))
            }
            ["--profile", "Práctica", "invoice", "create", path] => {
                let mut invoice = original();
                invoice["number"] = 17.into();
                let mut draft = remote_mock(
                    "production",
                    &args(&[
                        "--profile",
                        "Práctica",
                        "invoice",
                        "create-json",
                        &invoice.to_string(),
                    ]),
                )?;
                if *path == "otro.json" {
                    draft["id"] = "otra-serie".into();
                }
                Ok(draft)
            }
            [
                "--profile",
                "Práctica",
                "invoice",
                "create-json",
                _,
                "--correct-rejected",
                "--submit",
                "--confirm",
                REMOTE_ID,
                "--approve",
                APPROVAL,
            ] => {
                issued += 1;
                Ok(json!({"id":REMOTE_ID,"state":"pending","invoice":original()}))
            }
            _ => remote_mock("production", action),
        }
    };
    let mut app = App::start(&mut controller).unwrap();
    press(&mut app, &[Code::Char('c'), Code::Enter, Code::Char('k')]);
    app.paste("otro.json").unwrap();
    assert!(app.key(Code::Enter, 12).is_err());
    press(&mut app, &[Code::Esc, Code::Char('k')]);
    app.paste("corregido.json").unwrap();
    press(&mut app, &[Code::Enter]);
    assert!(screen(&app).contains("Corrección de un rechazo"));
    press(&mut app, &[Code::End, Code::Char('e')]);
    type_code(&mut app, APPROVAL);
    press(&mut app, &[Code::Enter]);
    assert_eq!(issued, 1);
}

#[test]
fn local_category_table_and_estimate_are_available_without_a_profile() {
    let mut controller = |action: &[String]| {
        let fields = action.iter().map(String::as_str).collect::<Vec<_>>();
        Ok(match fields.as_slice() {
            ["summary"] => json!({"profile":null,"environment":"sandbox"}),
            ["monotributo", "categories"] => {
                json!({"in_period":true,"effective_from":"2026-08-01","rows":[{"id":"A","max_income":"100.00","goods":"10.00","services":"10.00"}]})
            }
            ["monotributo", "categories", "A"] => {
                json!({"id":"A","title":"Categoría A","max_income":"100.00"})
            }
            [
                "monotributo",
                "simulate",
                "services",
                "25.50",
                "--area",
                "0.00",
            ] => json!({"title":"Prueba local","partial":true,"monthly_reference":"10.00"}),
            _ => panic!("unexpected operation"),
        })
    };
    let mut app = App::start(&mut controller).unwrap();
    press(&mut app, &[Code::Char('m')]);
    assert!(screen(&app).contains("S Simular"));
    press(&mut app, &[Code::Enter]);
    assert!(screen(&app).contains("100.00"));
    press(&mut app, &[Code::Esc, Code::Char('s'), Code::Enter]);
    app.paste("25,5").unwrap();
    press(
        &mut app,
        &[Code::Enter, Code::Enter, Code::Char('0'), Code::F(5)],
    );
    assert!(screen(&app).contains("Estimación parcial  ·  Sí"));
}

#[test]
fn invalid_approval_or_unmatched_series_never_reach_confirmation() {
    for field in [
        "confirmation",
        "environment",
        "profile",
        "issuer",
        "next",
        "last",
        "voucher_type",
    ] {
        let mut controller = |action: &[String]| {
            assert!(!action.iter().any(|s| s == "--submit"));
            let mut data = remote_mock("production", action)?;
            if action.get(2).is_some_and(|s| s == "invoice") && data.get(field).is_some() {
                data[field] = Value::Null;
            }
            Ok(data)
        };
        let mut app = App::start(&mut controller).unwrap();
        press(
            &mut app,
            &[
                Code::Char('f'),
                Code::F(2),
                Code::Enter,
                Code::F(5),
                Code::F(3),
                Code::Enter,
                Code::F(5),
            ],
        );
        assert!(app.key(Code::Enter, 12).is_err());
        assert!(matches!(app.current(),Screen::Table(t) if t.kind==Kind::Items));
    }
}

#[test]
fn approval_keeps_entire_code_amount_and_destination_at_minimum_and_plain_widths() {
    for (width, height) in [(35, 11), (90, 20)] {
        let mut controller = |action: &[String]| {
            let mut data = remote_mock("production", action)?;
            if action.get(3).is_some_and(|cmd| cmd == "create-json") {
                data["total"] = "9999999999999.99".into();
            }
            Ok(data)
        };
        let mut app = App::start(&mut controller).unwrap();
        app.viewport = (width, height);
        basic(&mut app);
        press(&mut app, &[Code::End, Code::Char('e')]);
        let frame = view::render(&app, width, height);
        assert!(frame.lines.len() <= height);
        assert!(frame.lines.iter().all(|line| line.text.width() <= width));
        let lines = frame
            .lines
            .iter()
            .map(|row| row.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        for text in [
            APPROVAL,
            "PRODUCCIÓN",
            "PV 8",
            REMOTE_ID,
            "9999999999999.99",
            "Enviar a ARCA",
        ] {
            assert!(lines.contains(text), "{text} must fit at {width}×{height}");
        }
        type_code(&mut app, APPROVAL);
        let (x, y) = view::render(&app, width, height).cursor.unwrap();
        assert!(x < width && y < height);
    }
}

#[test]
fn registered_category_requires_an_explicit_read_for_the_pinned_profile() {
    let calls = std::cell::Cell::new(0);
    let mut controller = |action: &[String]| {
        let fields = action.iter().map(String::as_str).collect::<Vec<_>>();
        match fields.as_slice() {
            ["summary"] => remote_mock("production", action),
            ["--profile", "Práctica", "monotributo", "categories"] => {
                Ok(json!({"rows":[{"id":"A","max_income":"100.00"}]}))
            }
            ["--profile", "Práctica", "monotributo", "current"] => {
                calls.set(calls.get() + 1);
                Ok(
                    json!({"environment":"production","title":"Mi categoría","category":"B","period":202612,
                    "status":"reported","source":"Constancia v2","message":"Consulta del emisor.",
                    "rows":[{"id":"B","max_income":"200.00","services":"20.00","goods":"15.00"},
                       {"id":"C","max_income":"300.00","services":"30.00","goods":"25.00"}]}),
                )
            }
            _ => panic!("unexpected action"),
        }
    };
    let mut app = App::start(&mut controller).unwrap();
    press(&mut app, &[Code::Char('m')]);
    assert!(screen(&app).contains("C Consultar ARCA"));
    assert!(
        view::render(&app, 35, 11)
            .lines
            .iter()
            .any(|l| l.text.contains("C Consultar ARCA"))
    );
    press(&mut app, &[Code::Char('/'), Code::Char('c'), Code::Esc]);
    assert_eq!(calls.get(), 0);
    press(&mut app, &[Code::Char('c')]);
    let display = screen(&app);
    for text in [
        "Constancia v2",
        "12/2026",
        "informada por ARCA  ·  B",
        "Tabla local  ·  B",
        "Categoría siguiente  ·  C",
        "200.00",
        "300.00",
        "Servicios 20.00",
        "Bienes 25.00",
    ] {
        assert!(display.contains(text), "{text} missing");
    }
    press(&mut app, &[Code::Esc, Code::Esc]);
    assert_eq!(calls.get(), 1);
}

#[test]
fn category_read_never_infers_a_missing_registration_from_local_amounts() {
    let mut controller = |action: &[String]| {
        if action == ["--profile", "Práctica", "monotributo", "current"] {
            return Ok(
                json!({"status":"unconfirmed","source":"Constancia v2","period":null,
                "category":null,"message":"Datos insuficientes.","rows":[{"id":"A","max_income":"999.00"}]}),
            );
        }
        remote_mock("homologation", action)
    };
    let mut app = App::start(&mut controller).unwrap();
    press(&mut app, &[Code::Char('m'), Code::Char('c')]);
    let display = screen(&app);
    assert!(
        display.contains("no confirmó la categoría") && display.contains("Datos insuficientes.")
    );
    assert!(!display.contains("999.00"));
    let mut controller = |action: &[String]| {
        assert!(!action.iter().any(|s| s == "current"));
        mock(action)
    };
    let mut app = App::start(&mut controller).unwrap();
    press(&mut app, &[Code::Char('m')]);
    assert!(!screen(&app).contains("C Consultar ARCA"));
    assert!(app.key(Code::Char('c'), 12).is_err());
}

#[test]
fn stale_table_omits_amounts_without_hiding_a_reported_category() {
    let data = json!({"category":"K","period":null,"status":"reported","source":"Constancia v2",
        "in_period":false,"effective_from":"2026-08-01","review_by":"2027-01-31",
        "rows":[{"id":"K","max_income":"300.00","services":"30.00","goods":"25.00"}]});
    let text = view::registry_category(&data).join(" ");
    assert!(text.contains("informada por ARCA  ·  K"));
    assert!(text.contains("Período sin informar"));
    assert!(text.contains("2027-01-31"));
    assert!(!text.contains("300.00"));
}

#[test]
fn preferences_and_saved_contact_appear_in_review_and_file_only_actions() {
    let calls = RefCell::new(Vec::new());
    let mut dispatch = |call: &[String]| {
        calls.borrow_mut().push(call.to_vec());
        match call.join(" ").as_str() {
            "summary" => {
                let mut info = summary();
                info["printing"] = json!({"issuer_name":"Lo de Ana","paper":"80","details":{"issuer_address":"Plaza 1","payment_terms":"Transferencia"}});
                Ok(info)
            }
            "contacts list" => Ok(
                json!({"rows":[{"alias":"Sur","name":"Taller Sur","address":"Local 2","doc":"12345678","vat":5,"email":"sur@example.invalid"}]}),
            ),
            _ => mock(call),
        }
    };
    let mut app = App::start(&mut dispatch).unwrap();
    basic(&mut app);
    let first = preview(&app);
    assert_eq!(first["issuer_name"], "Lo de Ana");
    assert_eq!(first["customer_name"], "Taller Sur");
    assert_eq!(first["print"]["issuer_address"], "Plaza 1");
    assert_eq!(first["print"]["customer_address"], "Local 2");
    assert_eq!(first["print"]["payment_terms"], "Transferencia");
    assert!(!first.to_string().contains("example.invalid"));
    for (key, flag, path) in [
        ('j', "--save-draft", "venta.json"),
        ('p', "--preview-pdf", "borrador.pdf"),
    ] {
        press(&mut app, &[Code::Char(key)]);
        let Some(Screen::Form(form)) = app.stack.last_mut() else {
            panic!()
        };
        form.put("path", path);
        press(&mut app, &[Code::F(5)]);
        let log = calls.borrow();
        let action = log.last().unwrap();
        assert_eq!(action[3], flag);
        assert_eq!(action[4], path);
        if key == 'p' {
            assert_eq!(&action[5..], ["--paper", "80"]);
        }
        assert!(
            !action
                .iter()
                .any(|s| matches!(s.as_str(), "--confirm" | "--submit" | "--approve"))
        );
        assert_eq!(preview(&app), first);
    }
}

#[test]
fn profile_print_editor_saves_to_the_active_profile_even_with_another_row_selected() {
    let mut dispatch = |call: &[String]| match call.join(" ").as_str() {
        "profiles list" => Ok(json!({"rows":[{"alias":"Otro perfil"}]})),
        _ => mock(call),
    };
    let mut app = App::start(&mut dispatch).unwrap();
    press(&mut app, &[Code::Char('g'), Code::Char('p')]);
    let Some(Screen::Form(form)) = app.stack.last_mut() else {
        panic!()
    };
    form.put("issuer_name", "Práctica");
    form.put("activity_start", "01/10/2024");
    form.put("paper", "58");
    press(&mut app, &[Code::F(5)]);
    let Screen::Page(Page {
        intent: Intent::Confirm(action),
        lines,
        ..
    }) = app.current()
    else {
        panic!()
    };
    assert!(lines[0].contains("Práctica"));
    assert_eq!(action[1], "edit-print");
    let data: Value = serde_json::from_str(&action[2]).unwrap();
    assert_eq!(
        data,
        json!({"issuer_name":"Práctica","paper":"58","details":{"activity_start":"20241001"}})
    );
}

#[test]
fn repeating_an_unidentified_peso_sale_keeps_the_buyer_and_renews_the_declaration() {
    let mut prior = original();
    prior["customer_name"] = "Consumidor final".into();
    prior["document_type"] = 99.into();
    prior["document_number"] = 0.into();

    let mut dispatch = mock;
    let mut app = App::start(&mut dispatch).unwrap();
    app.begin(None, None, Some((&prior, 'r'))).unwrap();
    press(&mut app, &[Code::F(5), Code::Enter]);
    let draft = preview(&app);
    assert_eq!(draft["voucher_type"], 11);
    assert_eq!(draft["number"], 2);
    assert_eq!(draft["document_type"], 99);
    assert_eq!(draft["document_number"], 0);
    assert!(draft["foreign"].is_null());

    prior["identification_not_required"] = true.into();
    let mut controller = |action: &[String]| remote_mock("production", action);
    let mut app = App::start(&mut controller).unwrap();
    app.begin(None, None, Some((&prior, 'r'))).unwrap();
    press(&mut app, &[Code::F(5)]);
    assert!(app.key(Code::F(5), 10).is_err());
    assert!(app.draft["identification_not_required"].is_null());
    press(&mut app, &[Code::Right, Code::Enter]);
    assert_eq!(app.draft["identification_not_required"], true);
}

#[test]
fn foreign_reuse_and_notes_preserve_denomination_but_require_a_fresh_rate() {
    for operation in ['r', 'n', 'd'] {
        let mut dispatch = mock;
        let mut app = App::start(&mut dispatch).unwrap();
        let mut prior = original();
        prior["foreign"] = json!({"currency":"DOL","rate":"987.654321","closures":["20261211"],"same_currency":false});
        app.begin(None, None, Some((&prior, operation))).unwrap();
        press(&mut app, &[Code::F(5)]);
        let Some(Screen::Form(form)) = app.stack.last_mut() else {
            panic!()
        };
        assert!(form.goal == Goal::Foreign);
        assert!(form.source.contains("DOL"));
        assert!(form.values().is_err());
        form.put("rate", "1234,567890");
        assert!(form.values().is_err());
        form.put("checked", "1");
        form.put("closures", "20260231");
        assert!(form.values().is_err());
        form.put("closures", "20261209, 20261208");
        press(&mut app, &[Code::F(5), Code::Enter]);
        let req = preview(&app);
        assert_eq!(
            req["foreign"],
            json!({"currency":"DOL","rate":"1234.567890","same_currency":true,"closures":["20261208","20261209"]})
        );
        let lines = view::invoice(&req).join(" ");
        assert!(lines.contains("DOL a 1234.567890 PES"));
        assert!(lines.contains("DOL 121.00"));
        assert!(!lines.contains("987.654321"));
    }
}
