//! Scripted keyboard flows. The callback is synthetic and never touches storage.
mod review_fields;
mod special;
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

fn operation(call: &[String]) -> &[String] {
    match call {
        [flag, _, args @ ..] if flag == "--profile" => args,
        _ => call,
    }
}

fn mock(call: &[String]) -> Response {
    let args = operation(call)
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>();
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
        calls.borrow_mut().push(operation(a).to_vec());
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
        assert_ne!(operation(a).len(), 4);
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
    assert!(app.picker.is_some());
    press(&mut app, &[Code::Esc, Code::Esc, Code::Char('n')]);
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
    press(&mut app, &[Code::Char('e'), Code::Right, Code::Tab]);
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
            Code::Enter,
            Code::Down,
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
        let a = operation(a);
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
            &[Code::Char('s'), Code::Enter, Code::Enter, Code::Char('e')],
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
        assert!(terminal::line(&mut app, ":opciones").is_err());
        assert!(app.approving());
        assert!(!calls.borrow().iter().flatten().any(|s| s == "--submit"));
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
            Code::F(5),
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
    press(&mut app, &[Code::Esc, Code::Char('s'), Code::Tab]);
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
        let call = operation(call);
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
    for (key, flag, path, format) in [
        ('j', "--save-draft", "venta.json", "JSON"),
        ('p', "--preview-pdf", "borrador.pdf", "PDF"),
    ] {
        press(&mut app, &[Code::Char(key)]);
        for (width, height) in [(35, 11), (110, 33)] {
            let frame = view::render(&app, width, height);
            let footer = &frame.lines[height - 2].text;
            assert!(footer.contains(&format!("F5 Guardar {format}")));
            assert!(!footer.contains("F5 Revisar"));
        }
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
        for (width, height) in [(35, 11), (110, 33)] {
            let frame = view::render(&app, width, height);
            assert_eq!(
                frame.lines[height - 3].text.trim(),
                format!("✓ {format} guardado · Datos privados")
            );
            assert!(!frame.lines.iter().any(|line| line.text.contains(path)));
        }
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
    press(&mut app, &[Code::Enter, Code::Right, Code::Enter]);
    assert!(app.draft["identification_not_required"].is_null());
    press(&mut app, &[Code::F(5)]);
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
        assert!(lines.contains("DOL 121,00"));
        assert!(!lines.contains("987.654321"));
    }
}

#[test]
fn palette_filters_titles_aliases_and_accents_without_executing_input() {
    let calls = RefCell::new(Vec::new());
    let mut dispatch = |args: &[String]| {
        calls.borrow_mut().push(args.to_vec());
        mock(args)
    };
    let mut app = App::start(&mut dispatch).unwrap();
    press(&mut app, &[Code::Char('/'), Code::End]);
    app.paste("HOMOLOGACION").unwrap();
    assert!(screen(&app).contains("Guía de homologación"));
    assert!(app.paste("\nF").is_err());
    assert!(app.paste(&"q".repeat(97)).is_err());
    press(&mut app, &[Code::Enter]);
    assert!(matches!(app.current(), Screen::Hub(Hub::Tutorial, 0)));
    press(&mut app, &[Code::Esc, Code::Char('/')]);
    app.paste("sin coincidencias").unwrap();
    assert!(app.key(Code::Enter, 10).is_err());
    press(&mut app, &[Code::Delete]);
    app.paste("pdf").unwrap();
    assert_eq!(calls.borrow().len(), 1, "search must stay local");
    press(&mut app, &[Code::Enter]);
    assert!(matches!(app.current(), Screen::Table(t) if t.kind == Kind::Invoices));
    assert_eq!(
        calls.borrow().last().unwrap(),
        &args(&["--profile", "Práctica", "invoice", "list"])
    );
}

#[test]
fn direct_invoice_shortcuts_open_an_editor_for_the_selected_record() {
    let mut callback = mock;
    let mut app = App::start(&mut callback).unwrap();
    press(&mut app, &[Code::Char('c'), Code::Char('p')]);
    assert!(matches!(app.current(), Screen::Form(f) if f.goal == Goal::Pdf && f.source == "C1"));
    press(
        &mut app,
        &[Code::Esc, Code::Char('/'), Code::Char('x'), Code::Enter],
    );
    assert!(app.key(Code::Char('r'), 10).is_err());
    press(&mut app, &[Code::Char('/'), Code::Esc, Code::Char('r')]);
    assert!(matches!(app.current(), Screen::Form(f) if f.goal == Goal::Customer));
}

#[test]
fn home_hubs_actions_and_color_runs_fit_the_viewport() {
    for onboard in [true, false] {
        let mut callback = mock;
        let mut app = App::start(&mut callback).unwrap();
        if onboard {
            app.summary = json!({});
        } else {
            app.summary["rows"] = json!(vec![
                json!({
                    "issue_date": "20260101", "currency": "PES", "state": "simulated",
                    "customer_name": "Muestra 雪 larga \u{1b}[A", "total": "2500.00",
                });
                5
            ]);
        }
        for key in [
            Code::End,
            Code::Char('h'),
            Code::End,
            Code::Esc,
            Code::Char('/'),
            Code::End,
        ] {
            press(&mut app, &[key]);
            for (width, height) in [
                (35, 11),
                (43, 20),
                (68, 26),
                (79, 23),
                (80, 24),
                (90, 29),
                (110, 33),
                (163, 60),
            ] {
                let frame = view::render(&app, width, height);
                assert!(frame.lines.len() <= height);
                for line in frame.lines {
                    assert!(line.text.width() < width);
                    assert!(line.text.chars().all(printable));
                    let mut start = 0;
                    for (end, _) in line.runs {
                        assert!(line.text.get(start..end).is_some());
                        start = end;
                    }
                    assert_eq!(start, line.text.len());
                }
                if let Some((x, y)) = frame.cursor {
                    assert!(x < width && y < height);
                }
            }
        }
        press(&mut app, &[Code::Esc]);
        let plain = view::plain(&app);
        assert!(!plain.lines.iter().any(|row| row.text.contains('█')));
        assert!(
            plain
                .lines
                .iter()
                .any(|row| row.text.contains("Guía rápida"))
        );
    }
}

#[test]
fn currency_and_date_presentations_never_change_raw_documents() {
    for (input, text) in [
        ("32500.00", "$ 32.500,00"),
        ("99.04", "$ 99,04"),
        ("9999999999999.99", "$ 9.999.999.999.999,99"),
    ] {
        assert_eq!(view::price("PES", input), text);
    }
    assert_eq!(view::price("DOL", "9219.25"), "DOL 9.219,25");
    let mut callback = mock;
    let mut app = App::start(&mut callback).unwrap();
    basic(&mut app);
    let panel = screen(&app);
    assert!(panel.contains("Consumidor final"));
    assert!(panel.contains("$ 121,00"));
    assert!(!panel.contains("--confirm"));
    let draft = preview(&app);
    assert_eq!(draft["lines"][0]["unit_price"], "121.00");
    assert_eq!(draft["issue_date"].as_str().unwrap().len(), 8);
}

#[test]
fn wide_billing_surfaces_keep_masking_and_fall_back_to_full_review_when_needed() {
    let mut callback = mock;
    let mut app = App::start(&mut callback).unwrap();
    press(&mut app, &[Code::Char('f'), Code::F(2), Code::Enter]);
    let surface = |app: &App<'_>, width: usize| {
        view::render(app, width, 33)
            .lines
            .into_iter()
            .map(|row| row.text)
            .collect::<Vec<_>>()
            .join("\n")
    };
    let form = surface(&app, 110);
    assert!(form.contains("CAMPO ACTIVO"));
    assert!(!form.contains("12345678"));
    assert!(!form.contains("30000000007"));
    assert!(!surface(&app, 80).contains("CAMPO ACTIVO"));
    press(
        &mut app,
        &[Code::F(5), Code::F(3), Code::Enter, Code::F(5), Code::Enter],
    );
    let review = surface(&app, 110);
    for expected in [
        "RECEPTOR",
        "CONCEPTOS",
        "Muestra",
        "Taller Sur",
        "TOTAL",
        "121,00",
    ] {
        assert!(review.contains(expected), "missing {expected}");
    }
    assert!(!review.contains("12345678"));
    assert!(!review.contains("30000000007"));
    let Some(Screen::Page(page)) = app.stack.last_mut() else {
        panic!()
    };
    page.lines.extend(vec![String::from("Línea completa"); 40]);
    let fallback = surface(&app, 110);
    assert!(!fallback.contains("CONCEPTOS"));
    assert!(fallback.contains("Línea completa"));
}

#[test]
fn contacts_keep_explicit_document_types_in_create_edit_and_billing() {
    for (kind, label, doc) in [
        (80, "CUIT", "30000000007"),
        (86, "CUIL", "30000000007"),
        (87, "CDI", "30000000007"),
        (96, "DNI", "12345678"),
        (99, "Sin identificar", "0"),
    ] {
        let row = json!({"alias":"Ejemplo","doc":doc.parse::<u64>().unwrap(),"document_type":kind,
            "vat":5,"payment_terms":"Transferencia","note":"Gracias"});
        let mut dispatch = mock;
        let mut app = App::start(&mut dispatch).unwrap();
        for update in [false, true] {
            if update {
                app.record(Kind::Contacts, 'e', row.clone()).unwrap();
            } else {
                app.form(Goal::Contact);
                let Some(Screen::Form(form)) = app.stack.last_mut() else {
                    panic!()
                };
                form.put("alias", "Ejemplo");
                form.put("document_type", &kind.to_string());
                form.put("document_number", doc);
                form.put("payment_terms", "Transferencia");
                form.put("note", "Gracias");
            }
            assert!(screen(&app).contains(label));
            press(&mut app, &[Code::F(5)]);
            let Screen::Page(Page {
                intent: Intent::Confirm(command),
                ..
            }) = app.current()
            else {
                panic!()
            };
            assert_eq!(command[1], if update { "update" } else { "add" });
            assert!(
                command
                    .windows(2)
                    .any(|pair| pair[0] == "--document-type" && pair[1] == kind.to_string())
            );
            assert!(
                command
                    .windows(2)
                    .any(|pair| pair == ["--payment-terms", "Transferencia"])
            );
            assert!(command.windows(2).any(|pair| pair == ["--note", "Gracias"]));
            press(&mut app, &[Code::Esc, Code::Esc]);
        }
        app.begin(Some(&row), None, None).unwrap();
        let Some(Screen::Form(form)) = app.stack.last_mut() else {
            panic!()
        };
        let values = form.values().unwrap();
        assert_eq!(values["document_type"], kind.to_string());
        assert_eq!(values["payment_terms"], "Transferencia");
        assert_eq!(values["note"], "Gracias");
    }
}

#[test]
fn customer_preferences_reset_on_change_but_never_replace_manual_edits() {
    let defaults = json!({"payment_terms":"Contado","note":"Nota del emisor"});
    let mut customer = Form::new(Goal::Customer, "C");
    customer.prefill(&defaults);
    let first = json!({"alias":"Local","doc":12345678,"vat":5,
        "payment_terms":"Transferencia","note":"Solo local"});
    let second = json!({"alias":"Otro","doc":12345678,"vat":5});
    billing::contact(&mut customer, &first, &defaults).unwrap();
    assert_eq!(customer.values().unwrap()["note"], "Solo local");
    billing::contact(&mut customer, &second, &defaults).unwrap();
    let values = customer.values().unwrap();
    assert_eq!(values["payment_terms"], "Contado");
    assert_eq!(values["note"], "Nota del emisor");
    for field in &mut customer.fields {
        match field.name {
            "payment_terms" => field.insert("A convenir").unwrap(),
            "note" => field.edit(Code::Backspace).unwrap(),
            _ => {}
        }
    }
    billing::contact(&mut customer, &first, &defaults).unwrap();
    let values = customer.values().unwrap();
    assert_eq!(values["payment_terms"], "A convenir");
    assert_eq!(values["note"], "");
}

#[test]
fn contact_inference_only_applies_to_legacy_local_records() {
    for (doc, kind) in [(0_i64, "99"), (12345678, "96"), (30_000_000_007_i64, "80")] {
        assert_eq!(billing::contact_type(&json!({"doc":doc})).unwrap(), kind);
    }
    let mut a = Form::new(Goal::Customer, "A");
    for code in [86, 87, 91] {
        let row = json!({"document_type":code,"doc":30_000_000_007_i64,"alias":"Ejemplo","vat":1});
        assert!(billing::contact(&mut a, &row, &Value::Null).is_err());
    }
    let mut dispatch = mock;
    let mut app = App::start(&mut dispatch).unwrap();
    let foreign = json!({"alias":"Exterior","export":{"destination":212}});
    let msg = app.begin(Some(&foreign), None, None).unwrap_err();
    assert!(msg.contains("factura E") && msg.contains("JSON"));
    let msg = app.record(Kind::Contacts, 'e', foreign).unwrap_err();
    assert!(msg.contains("contacts update-export"));
    assert!(matches!(app.current(), Screen::Home(_)));
}

#[test]
fn contact_preference_limits_use_bytes_and_clear_explicitly() {
    let mut dispatch = mock;
    let mut app = App::start(&mut dispatch).unwrap();
    app.record(
        Kind::Contacts,
        'e',
        json!({"alias":"Ejemplo","doc":12345678,"vat":5,"note":"Antes"}),
    )
    .unwrap();
    let Some(Screen::Form(form)) = app.stack.last_mut() else {
        panic!()
    };
    for (field, limit) in [("payment_terms", 120), ("note", 200)] {
        form.put(field, &"á".repeat(limit / 2 + 1));
        assert!(form.values().is_err());
        assert_eq!(form.fields[form.focus].name, field);
        form.put(field, "");
    }
    press(&mut app, &[Code::F(5)]);
    let Screen::Page(Page {
        intent: Intent::Confirm(action),
        ..
    }) = app.current()
    else {
        panic!()
    };
    for flag in ["--clear-note", "--clear-payment-terms"] {
        assert!(action.iter().any(|arg| arg == flag));
    }
}

#[test]
fn paging_follows_the_visible_menu_and_palette_after_resize() {
    let mut callback = mock;
    let mut app = App::start(&mut callback).unwrap();
    let page = |app: &mut App<'_>, size: (usize, usize), key| {
        app.viewport = size;
        let frame = view::render(app, size.0, size.1);
        app.key(key, frame.page_step).unwrap();
    };
    let regular = (80, 24);
    let minimum = (35, 11);

    page(&mut app, regular, Code::PageDown);
    assert!(matches!(app.current(), Screen::Home(3)));
    page(&mut app, minimum, Code::PageDown);
    assert!(matches!(app.current(), Screen::Home(8)));
    page(&mut app, minimum, Code::PageUp);
    assert!(matches!(app.current(), Screen::Home(3)));
    page(&mut app, regular, Code::PageUp);
    assert!(matches!(app.current(), Screen::Home(0)));

    press(&mut app, &[Code::Char('/')]);
    for (key, expected) in [(Code::PageDown, 7), (Code::PageDown, 14), (Code::PageUp, 7)] {
        page(&mut app, regular, key);
        assert!(matches!(app.current(), Screen::Palette(p) if p.selected == expected));
    }
    press(&mut app, &[Code::Home]);
    page(&mut app, minimum, Code::PageDown);
    assert!(matches!(app.current(), Screen::Palette(p) if p.selected == 3));
    press(&mut app, &[Code::End]);
    assert!(
        matches!(app.current(), Screen::Palette(p) if p.selected == p.results(app.menu()).len() - 1)
    );
}

#[test]
fn page_step_excludes_hints_column_titles_and_filter_rows() {
    let mut callback = mock;
    let mut app = App::start(&mut callback).unwrap();
    press(&mut app, &[Code::Char('h')]);
    let hub = view::render(&app, 35, 11);
    let visible = Hub::Tutorial
        .entries()
        .iter()
        .filter(|item| hub.lines.iter().any(|line| line.text.contains(item.title)))
        .count();
    assert!(visible > 0 && visible < Hub::Tutorial.entries().len());
    app.key(Code::PageDown, hub.page_step).unwrap();
    assert!(matches!(app.current(), Screen::Hub(_, n) if *n == visible));

    let data =
        json!({"rows": vec![json!({"customer_name":"Demo","total":"10.00","currency":"PES"});30]});
    app.stack
        .push(Screen::Table(Table::new(Kind::Invoices, data)));
    let frame = view::render(&app, 35, 11);
    assert_eq!(frame.page_step, 4);
    press(&mut app, &[Code::Char('/'), Code::Char('d'), Code::Enter]);
    let filtered = view::render(&app, 35, 11);
    assert_eq!(filtered.page_step, 3);
    app.key(Code::PageDown, filtered.page_step).unwrap();
    assert!(matches!(app.current(), Screen::Table(t) if t.selected == 3));
}

#[test]
fn option_search_waits_for_a_complete_code_and_preserves_the_previous_value() {
    for (goal, name, old, input, expected) in [
        (Goal::Contact, "vat_status", "1", "15", "15"),
        (Goal::Item, "vat", "21", "10.5", "10.5"),
        (Goal::Item, "vat", "21", "10,5", "10.5"),
        (Goal::Item, "vat", "21", "5", "5"),
        (
            Goal::Setup,
            "environment",
            "production",
            "homologacion",
            "homologation",
        ),
        (
            Goal::Setup,
            "environment",
            "homologation",
            " ",
            "homologation",
        ),
    ] {
        let mut callback = mock;
        let mut app = App::start(&mut callback).unwrap();
        let mut form = Form::new(goal, "B");
        let index = form.fields.iter().position(|f| f.name == name).unwrap();
        let next = (index + 1).min(form.fields.len() - 1);
        form.focus = index;
        form.put(name, old);
        app.stack.push(Screen::Form(form));
        press(&mut app, &[Code::Enter, Code::Down, Code::Esc]);
        assert!(
            matches!(app.current(), Screen::Form(f) if f.focus == index && f.fields[index].value == old)
        );
        type_code(&mut app, input);
        assert!(app.picker.is_some());
        assert!(matches!(app.current(), Screen::Form(f) if f.fields[index].value == old));
        press(&mut app, &[Code::Enter]);
        assert!(app.picker.is_none());
        assert!(
            matches!(app.current(), Screen::Form(f) if f.focus == next && f.fields[index].value == expected),
            "{input}"
        );
    }
}

#[test]
fn picker_rejects_unmatched_input_and_never_edits_the_screen_underneath() {
    let mut callback = mock;
    let mut app = App::start(&mut callback).unwrap();
    press(&mut app, &[Code::Char('e'), Code::Right, Code::Enter]);
    assert!(app.paste("csv\n").is_err());
    app.paste("nada").unwrap();
    assert!(app.key(Code::Enter, 1).is_err());
    assert!(screen(&app).contains("Sin coincidencias"));
    press(&mut app, &[Code::F(5), Code::Delete]);
    assert_eq!(app.picker.as_ref().unwrap().selected, 1);
    app.paste("csv").unwrap();
    press(&mut app, &[Code::Esc]);
    assert!(
        matches!(app.current(), Screen::Form(f) if f.focus == 0 && f.fields[0].value == "json")
    );
    press(&mut app, &[Code::Tab]);
    assert!(matches!(app.current(), Screen::Form(f) if f.focus == 1));
}

#[test]
fn plain_reader_accepts_a_whole_option_or_an_explicit_picker() {
    let mut callback = mock;
    let mut app = App::start(&mut callback).unwrap();
    for command in ["e", "json"] {
        terminal::line(&mut app, command).unwrap();
    }
    assert!(app.picker.is_none());
    assert!(
        matches!(app.current(), Screen::Form(f) if f.focus == 1 && f.fields[0].value == "json")
    );
    assert!(terminal::line(&mut app, ":opciones").is_err());
    for command in [":arriba", ":opciones", "csv", ""] {
        terminal::line(&mut app, command).unwrap();
    }
    assert!(matches!(app.current(), Screen::Form(f) if f.focus == 1 && f.fields[0].value == "csv"));
}

#[test]
fn picker_bounds_and_focus_survive_resize_and_long_labels() {
    let mut callback = mock;
    let mut app = App::start(&mut callback).unwrap();
    press(&mut app, &[Code::Char('f')]);
    for (width, height) in [(35, 11), (80, 24)] {
        assert!(
            view::render(&app, width, height).lines[height - 2]
                .text
                .contains("F2 Agenda")
        );
    }
    for goal in [
        Goal::Setup,
        Goal::Access,
        Goal::Customer,
        Goal::Item,
        Goal::Identification,
        Goal::Proof,
        Goal::IssuePdf,
        Goal::ExportInvoice(1),
        Goal::Credit,
        Goal::Adjustment,
        Goal::Foreign,
    ] {
        let mut form = Form::new(goal, "B");
        for i in 0..form.fields.len() {
            if !form.fields[i].is_choice() {
                continue;
            }
            form.focus = i;
            app.stack.push(Screen::Form(form));
            press(&mut app, &[Code::Enter, Code::Home]);
            let count = app.picker.as_ref().unwrap().rows().len();
            for n in 0..count {
                let row = app.picker.as_ref().unwrap().rows()[n];
                for (cols, height) in [(35, 11), (48, 13), (80, 24), (140, 45)] {
                    let frame = view::render(&app, cols, height);
                    assert!(frame.lines.len() <= height && frame.cursor.is_none());
                    let mut label = String::new();
                    for line in &frame.lines {
                        assert!(line.text.width() <= cols);
                        assert!(
                            line.runs
                                .iter()
                                .all(|(end, _)| line.text.is_char_boundary(*end))
                        );
                        if line
                            .runs
                            .iter()
                            .any(|(_, tone)| *tone == view::Tone::ActiveValue)
                        {
                            label.push_str(&line.text);
                        }
                    }
                    for word in row.label.split_whitespace() {
                        assert!(
                            label.contains(word),
                            "{word} missing at {cols} × {height} in {label}"
                        );
                    }
                }
                press(&mut app, &[Code::Down]);
            }
            press(&mut app, &[Code::Esc]);
            let Screen::Form(saved) = app.stack.pop().unwrap() else {
                panic!()
            };
            form = saved;
        }
    }
}

#[test]
fn record_menu_reuses_shortcuts_and_never_confirms_deletion_with_enter() {
    let mut dispatch = |a: &[String]| {
        assert!(!a.iter().any(|arg| arg == "remove"));
        mock(a)
    };
    let mut app = App::start(&mut dispatch).unwrap();
    for key in ['a', 'p'] {
        press(&mut app, &[Code::Char(key), Code::Enter, Code::Enter]);
        assert!(screen(&app).contains("Quitar del perfil"));
        assert_eq!(screen(&app).contains("Historial"), key == 'a');
        press(&mut app, &[Code::End, Code::Enter]);
        assert!(
            matches!(app.current(), Screen::Page(Page {intent: Intent::Confirm(cmd), ..}) if cmd[1] == "remove")
        );
        press(&mut app, &[Code::Enter, Code::Enter]);
        assert!(app.notice.contains("S para confirmar"));
        press(&mut app, &[Code::Esc, Code::Esc, Code::Esc]);
    }
}

#[test]
fn access_actions_and_review_end_keep_manual_authorization_separate() {
    let mut dispatch = |a: &[String]| {
        assert!(!a.iter().any(|arg| arg == "--submit"));
        remote_mock("production", a)
    };
    let mut app = App::start(&mut dispatch).unwrap();
    app.viewport = (35, 11);
    app.access().unwrap();
    press(&mut app, &[Code::Enter, Code::Enter]);
    assert!(matches!(app.current(), Screen::Form(f) if f.goal == Goal::Access));
    app.home();
    basic(&mut app);
    press(&mut app, &[Code::Enter]);
    assert!(!screen(&app).contains(APPROVAL));
    press(&mut app, &[Code::End]);
    assert!(app.picker.is_none() && !app.approving());
    assert!(
        matches!(app.current(), Screen::Page(p) if p.offset > 0 && p.offset == view::max_scroll(p, app.viewport))
    );
    press(&mut app, &[Code::Enter, Code::Enter]);
    assert!(app.approving());
    assert!(app.key(Code::Enter, 1).is_err());
}

#[test]
fn table_search_navigates_clears_and_recovers_empty_lists() {
    let mut callback = mock;
    let mut app = App::start(&mut callback).unwrap();
    let contacts = json!({"rows":[{"alias":"Árbol"}, {"alias":"Árbol Sur"}, {"alias":"Centro"}]});
    app.stack
        .push(Screen::Table(Table::new(Kind::Contacts, contacts)));
    press(&mut app, &[Code::Char('/')]);
    app.paste("arbol").unwrap();
    press(&mut app, &[Code::Down, Code::Enter]);
    assert!(
        matches!(app.current(), Screen::Table(t) if !t.searching && t.selected == 1 && t.visible.len() == 2)
    );
    press(
        &mut app,
        &[Code::Esc, Code::Char('/'), Code::Char('z'), Code::Delete],
    );
    assert!(matches!(app.current(), Screen::Table(t) if t.searching && t.visible.len() == 3));
    press(&mut app, &[Code::Char('z'), Code::Enter, Code::Enter]);
    assert!(
        matches!(app.current(), Screen::Table(t) if !t.searching && t.query.is_empty() && t.visible.len() == 3)
    );
    app.stack.push(Screen::Table(Table::new(
        Kind::Contacts,
        json!({"rows":[]}),
    )));
    press(&mut app, &[Code::Enter]);
    assert!(matches!(app.current(), Screen::Form(f) if f.goal == Goal::Contact));
}
