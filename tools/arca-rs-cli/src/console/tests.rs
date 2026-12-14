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
    assert!(app.key(Code::Char('f'), 12).is_err());
    assert!(matches!(app.current(), Screen::Home(_)));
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
    press(&mut app, &[Code::Enter, Code::Enter]);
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
    assert_eq!(cmd, &args(&["init", "Taller Sur", "30000000007", "1", "C"]));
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
    press(&mut app, &[Code::Enter, Code::Enter, Code::Char('p')]);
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
            "local/Informe de prueba.pdf"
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
