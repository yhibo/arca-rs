//! Drive the same keyboard handler as the terminal. All issuers, recipients,
//! authorization responses and destinations are synthetic and offline.
use super::*;
use arca_rs_pdf::Paper;
use std::cell::Cell;

const ISSUER: i64 = 30_000_000_007;
const CBU: &str = "0000001700000000000017";

fn simulated(class: &str, call: &[String]) -> Response {
    let fields = operation(call)
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>();
    match fields.as_slice() {
        ["summary"] => {
            let mut profile = summary();
            profile["class"] = class.into();
            for (kind, _, _) in crate::billing::VOUCHERS {
                profile["next_numbers"][kind.to_string()] = 1.into();
            }
            Ok(profile)
        }
        ["invoice", "last", kind] => Ok(
            json!({"point_of_sale":8,"voucher_type":kind.parse::<u16>().unwrap(),"last":0,"next":1,"last_export_id":12}),
        ),
        ["invoice", "create-json", raw] => {
            let request: crate::billing::Request = serde_json::from_str(raw).unwrap();
            let checked = crate::billing::validate(ISSUER, &request)?;
            let pdf = crate::billing::draft(ISSUER, &request, Paper::A4)?;
            assert!(pdf.starts_with(b"%PDF-"));
            Ok(json!({"total":checked.total,"currency":checked.currency}))
        }
        ["contacts", "list"] => Ok(
            json!({"rows":[{"name":"Exterior ficticio","address":"Dirección de prueba","export":{"customer_id":"XYZ123456","destination":212}}]}),
        ),
        _ => mock(call),
    }
}

fn fill(app: &mut App<'_>, values: &[(&str, &str)]) {
    let Some(Screen::Form(form)) = app.stack.last_mut() else {
        panic!("expected form")
    };
    for &(key, value) in values {
        assert!(form.fields.iter().any(|field| field.name == key), "{key}");
        form.put(key, value);
    }
}

fn preview_note(app: &mut App<'_>, invoice: &Value, key: char) -> Value {
    app.home();
    app.invoice_action(key, &json!({"invoice":invoice,"state":"simulated"}))
        .unwrap();
    press(app, &[Code::F(5), Code::Enter]);
    let note = preview(app);
    assert_eq!(note["customer_name"], invoice["customer_name"]);
    assert_eq!(note["originals"][0]["number"], invoice["number"]);
    assert_eq!(
        note["originals"][0]["voucher_type"],
        invoice["voucher_type"]
    );
    note
}

#[test]
fn guided_export_invoices_and_notes_round_trip_through_structural_validation_and_pdf() {
    for (key, kind) in [('b', 1), ('e', 2), ('o', 4)] {
        let mut dispatch = |call: &[String]| simulated("A", call);
        let mut app = App::start(&mut dispatch).unwrap();
        press(
            &mut app,
            &[Code::Char('t'), Code::Char(key), Code::F(2), Code::Enter],
        );
        fill(
            &mut app,
            &[("rate", "1000,00"), ("payment", "Transferencia")],
        );
        if kind == 1 {
            fill(&mut app, &[("incoterms", "fob"), ("permits", "sin")]);
        }
        press(
            &mut app,
            &[Code::F(5), Code::F(3), Code::Enter, Code::F(5), Code::Enter],
        );
        let draft = preview(&app);
        assert_eq!(draft["concept"], kind);
        assert_eq!(draft["export"]["id"], 13);
        assert_eq!(draft["lines"][0]["vat"], "export");
        assert_eq!(draft["export"]["payment_date"].is_string(), kind != 1);
        assert_eq!(draft["export"]["permits"].is_array(), kind == 1);
        assert!(!screen(&app).contains("XYZ123456"));
        for (key, kind) in [('n', 21), ('d', 20)] {
            let note = preview_note(&mut app, &draft, key);
            assert_eq!(note["voucher_type"], kind);
            assert!(note["export"].get("permits").is_none());
            assert!(note["export"].get("payment_date").is_none());
        }
    }
}

#[test]
fn fce_requires_cbu_checks_and_separate_attestations_then_links_product_notes() {
    for (class, kind) in [("A", 201), ("B", 206), ("C", 211)] {
        let mut dispatch = |call: &[String]| simulated(class, call);
        let mut app = App::start(&mut dispatch).unwrap();
        press(&mut app, &[Code::Char('t'), Code::Char('m')]);
        fill(
            &mut app,
            &[
                ("customer_name", "Cliente ficticio"),
                ("document_number", "20000000001"),
                ("cbu", "0000000000000000000000"),
            ],
        );
        assert!(app.key(Code::F(5), 10).unwrap_err().contains("22"));
        fill(&mut app, &[("cbu", CBU)]);
        assert!(app.key(Code::F(5), 10).unwrap_err().contains("CBU"));
        press(&mut app, &[Code::Right]);
        assert!(app.key(Code::F(5), 10).unwrap_err().contains("remitos"));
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
        let draft = preview(&app);
        assert_eq!(draft["voucher_type"], kind);
        assert_eq!(draft["credit"]["cbu"], CBU);
        assert!(!screen(&app).contains(CBU));
        for (key, offset) in [('n', 2), ('d', 1)] {
            let note = preview_note(&mut app, &draft, key);
            assert_eq!(note["voucher_type"], kind + offset);
            assert_eq!(note["credit_note"]["annulment"], false);
            assert!(note.get("credit").is_none());
        }
    }
}

#[test]
fn fce_service_uses_one_due_date_and_explicit_service_period() {
    let mut dispatch = |call: &[String]| simulated("A", call);
    let mut app = App::start(&mut dispatch).unwrap();
    press(&mut app, &[Code::Char('t'), Code::Char('m')]);
    fill(
        &mut app,
        &[
            ("customer_name", "Cliente ficticio"),
            ("document_number", "20000000001"),
            ("cbu", CBU),
            ("concept", "2"),
            ("owner_verified", "1"),
            ("no_delivery_notes", "1"),
        ],
    );
    press(&mut app, &[Code::F(5)]);
    assert!(
        matches!(app.current(),Screen::Form(form) if form.goal==Goal::Dates&&form.fields.len()==2)
    );
    press(
        &mut app,
        &[Code::F(5), Code::F(3), Code::Enter, Code::F(5), Code::Enter],
    );
    let draft = preview(&app);
    assert_eq!(draft["service"]["due"], draft["credit"]["due"]);
    assert!(app.reusable_type(&draft, 'n').is_err());
}

#[test]
fn combined_pdf_freezes_the_review_and_submits_once_even_when_print_fails() {
    for env in ["sandbox", "homologation", "production"] {
        let writes = RefCell::new(Vec::new());
        let mut dispatch = |call: &[String]| {
            if call.iter().any(|flag| flag == "--pdf") {
                writes.borrow_mut().push(call.to_vec());
                let state = if env == "sandbox" {
                    "simulated"
                } else {
                    "approved"
                };
                return Ok(
                    json!({"state":state,"invoice":original(),"id":REMOTE_ID,"pdf_saved":env=="sandbox"}),
                );
            }
            if env == "sandbox" {
                mock(call)
            } else {
                remote_mock(env, call)
            }
        };
        let mut app = App::start(&mut dispatch).unwrap();
        app.viewport = (35, 11);
        basic(&mut app);
        if env != "sandbox" {
            assert!(app.key(Code::Char('g'), 10).is_err());
        }
        press(
            &mut app,
            &[Code::End, Code::Char('g'), Code::Right, Code::Tab],
        );
        app.paste("Nuevo comprobante.pdf").unwrap();
        press(&mut app, &[Code::F(5)]);
        if env != "sandbox" {
            assert!(app.approving() && writes.borrow().is_empty());
            assert!(app.key(Code::Enter, 10).is_err());
            type_code(
                &mut app,
                if env == "production" {
                    APPROVAL
                } else {
                    REMOTE_ID
                },
            );
            press(&mut app, &[Code::Enter]);
            assert!(screen(&app).contains("PDF no guardado"));
            assert!(screen(&app).contains(&format!("arca invoice pdf {REMOTE_ID}")));
        } else {
            assert!(screen(&app).contains("PDF guardado"));
        }
        press(&mut app, &[Code::Char('s'), Code::Char('e')]);
        let calls = writes.borrow();
        assert_eq!(calls.len(), 1);
        let command = &calls[0];
        assert_eq!(
            &command[command.len() - 4..],
            ["--pdf", "Nuevo comprobante.pdf", "--paper", "58"]
        );
        assert_eq!(command.iter().any(|s| s == "--submit"), env != "sandbox");
        assert_eq!(
            command.iter().any(|s| s == "--approve"),
            env == "production"
        );
    }
}

#[test]
fn canceling_a_pdf_challenge_clears_its_destination_before_regular_issue() {
    let mut dispatch = |call: &[String]| {
        assert!(!call.iter().any(|arg| arg == "--pdf"));
        remote_mock("production", call)
    };
    let mut app = App::start(&mut dispatch).unwrap();
    basic(&mut app);
    press(&mut app, &[Code::End, Code::Char('g'), Code::Tab]);
    app.paste("cancelado.pdf").unwrap();
    press(&mut app, &[Code::F(5), Code::Esc, Code::Char('e')]);
    type_code(&mut app, APPROVAL);
    press(&mut app, &[Code::Enter]);
    assert!(screen(&app).contains("conciliar"));
}

const BATCH_ID: &str = "LOTE-3-AAAABBBBCCCC";

fn lot(env: &str) -> Value {
    let mut invoices = vec![];
    let mut rows = vec![];
    for n in 1..=3 {
        let mut invoice = original();
        invoice["number"] = n.into();
        rows.push(json!({"id":format!("0008-{n:08}"),"number":n,"voucher_type":11,"point_of_sale":8,"customer_name":invoice["customer_name"],"issue_date":invoice["issue_date"],"total":"121.00","currency":"PES","state":"draft"}));
        invoices.push(invoice);
    }
    let mut lot = json!({"id":BATCH_ID,"invoices":invoices,"rows":rows,"state":"draft","issuer":ISSUER,"profile":"Práctica","environment":env,"submitted":false,"saved":false});
    if env == "production" {
        lot["confirmation"] = APPROVAL.into();
    }
    lot
}

#[test]
fn batch_uses_the_reviewed_array_and_surfaces_the_first_unresolved_row() {
    for env in ["sandbox", "homologation", "production"] {
        let reads = Cell::new(0);
        let writes = Cell::new(0);
        let mut dispatch = |action: &[String]| {
            if action == ["summary"] {
                return if env == "sandbox" {
                    mock(action)
                } else {
                    remote_mock(env, action)
                };
            }
            assert_eq!(&action[..2], ["--profile", "Práctica"]);
            let args = &action[2..];
            let fields = args.iter().map(String::as_str).collect::<Vec<_>>();
            match fields.as_slice() {
                ["invoice", "batch", "lote.json"] => {
                    reads.set(reads.get() + 1);
                    Ok(lot(env))
                }
                ["invoice", "batch-json", json, flags @ ..] => {
                    writes.set(writes.get() + 1);
                    assert_eq!(
                        serde_json::from_str::<Value>(json).unwrap(),
                        lot(env)["invoices"]
                    );
                    match env {
                        "production" => assert_eq!(
                            flags,
                            ["--submit", "--confirm", BATCH_ID, "--approve", APPROVAL]
                        ),
                        "homologation" => assert_eq!(flags, ["--submit", "--confirm", BATCH_ID]),
                        _ => assert_eq!(flags, ["--confirm"]),
                    }
                    let mut results = lot(env)["rows"].take();
                    let states = if env == "sandbox" {
                        ["simulated"; 3]
                    } else {
                        ["approved", "pending", "not_attempted"]
                    };
                    for (n, state) in states.iter().enumerate() {
                        results[n]["state"] = (*state).into();
                    }
                    Ok(
                        json!({"id":BATCH_ID,"state":if env=="sandbox"{"simulated"}else{"stopped"},"rows":results}),
                    )
                }
                ["invoice", "get", id] => {
                    assert_eq!(
                        *id,
                        if env == "sandbox" {
                            "0008-00000001"
                        } else {
                            "0008-00000002"
                        }
                    );
                    Ok(
                        json!({"id":id,"invoice":original(),"state":if env=="sandbox"{"simulated"}else{"pending"}}),
                    )
                }
                _ => panic!("unexpected command"),
            }
        };
        let mut app = App::start(&mut dispatch).unwrap();
        app.viewport = (35, 11);
        press(&mut app, &[Code::Char('o')]);
        app.paste("lote.json").unwrap();
        press(&mut app, &[Code::F(5)]);
        assert!(!screen(&app).contains(APPROVAL));
        press(&mut app, &[Code::Char('s')]);
        if env != "sandbox" {
            assert!(app.key(Code::Char('e'), 1).is_err());
            press(&mut app, &[Code::End, Code::Char('e')]);
            assert!(app.approving());
            let frame = view::render(&app, 35, 11);
            let code = if env == "production" {
                APPROVAL
            } else {
                BATCH_ID
            };
            assert!(frame.lines.iter().any(|line| line.text.contains(code)));
            assert!(frame.cursor.is_some());
            type_code(&mut app, code);
            assert_eq!(writes.get(), 0);
            press(&mut app, &[Code::Enter]);
            assert!(screen(&app).contains("Lote detenido"));
        }
        assert!(matches!(app.current(),Screen::Table(t) if t.kind==Kind::Batch));
        press(&mut app, &[Code::Enter]);
        if env == "sandbox" {
            assert!(screen(&app).contains("Simulado"));
        } else {
            assert!(screen(&app).contains("conciliar"));
            press(&mut app, &[Code::Esc, Code::Down, Code::Enter]);
            assert!(screen(&app).contains("Sin enviar"));
        }
        assert_eq!((reads.get(), writes.get()), (1, 1));
    }
}

#[test]
fn batch_inconsistent_rows_or_context_never_reach_confirmation() {
    for pointer in [
        "/profile",
        "/environment",
        "/issuer",
        "/submitted",
        "/rows/1/number",
        "/rows/2/total",
        "/confirmation",
    ] {
        let mut dispatch = |call: &[String]| {
            if call == ["summary"] {
                return remote_mock("production", call);
            }
            assert_eq!(&call[2..], ["invoice", "batch", "lote.json"]);
            let mut data = lot("production");
            *data.pointer_mut(pointer).unwrap() = Value::Null;
            Ok(data)
        };
        let mut app = App::start(&mut dispatch).unwrap();
        assert!(app.import_batch("lote.json").is_err());
        assert!(!app.approving() && matches!(app.current(), Screen::Home(_)));
    }
}

#[test]
fn export_print_settings_never_copy_domestic_payment_terms() {
    let mut dispatch = |call: &[String]| {
        let mut data = simulated("C", call)?;
        if call == ["summary"] {
            data["printing"] = json!({"issuer_name":"Práctica","details":{"payment_terms":"Contado","note":"Ejemplo"}})
        }
        Ok(data)
    };
    let mut app = App::start(&mut dispatch).unwrap();
    press(
        &mut app,
        &[Code::Char('t'), Code::Char('e'), Code::F(2), Code::Enter],
    );
    fill(&mut app, &[("rate", "1000"), ("payment", "Transferencia")]);
    press(
        &mut app,
        &[Code::F(5), Code::F(3), Code::Enter, Code::F(5), Code::Enter],
    );
    let draft = preview(&app);
    assert!(draft["print"].get("payment_terms").is_none());
    assert_eq!(draft["print"]["note"], "Ejemplo");
}

#[test]
fn domestic_invoices_receipts_and_notes_validate_and_render_from_keyboard_drafts() {
    for (class, invoice, receipt) in [("A", 1, 4), ("B", 6, 9), ("C", 11, 15)] {
        let mut dispatch = |call: &[String]| simulated(class, call);
        let mut app = App::start(&mut dispatch).unwrap();
        for (choice, kind) in [("1", receipt), ("0", invoice)] {
            app.home();
            press(&mut app, &[Code::Char('f')]);
            fill(
                &mut app,
                &[
                    ("customer_name", "Cliente ficticio"),
                    ("receipt", choice),
                    (
                        "document_number",
                        if class == "A" {
                            "20000000001"
                        } else {
                            "12345678"
                        },
                    ),
                ],
            );
            press(
                &mut app,
                &[Code::F(5), Code::F(3), Code::Enter, Code::F(5), Code::Enter],
            );
            let draft = preview(&app);
            assert_eq!(draft["voucher_type"], kind);
            if kind == invoice {
                for (key, offset) in [('n', 2), ('d', 1)] {
                    let note = preview_note(&mut app, &draft, key);
                    assert_eq!(note["voucher_type"], kind + offset);
                }
            }
        }
    }
}

#[test]
fn foreign_contacts_are_editable_filtered_and_available_for_each_export_type() {
    let mut dispatch = |call: &[String]| {
        if operation(call) == ["contacts", "list"] {
            return Ok(json!({"rows":[{"alias":"Local","doc":"12345678","vat":5},
                {"alias":"Cliente","name":"Cliente exterior","address":"Dirección de prueba","export":{"customer_id":"AB12345","destination":212}}]}));
        }
        mock(call)
    };
    let mut app = App::start(&mut dispatch).unwrap();
    press(&mut app, &[Code::Char('a'), Code::Char('x')]);
    fill(
        &mut app,
        &[
            ("alias", "Empresa"),
            ("customer_name", "Empresa ficticia"),
            ("address", "Muestra"),
            ("destination", "212"),
            ("customer_id", "ABC12345"),
        ],
    );
    press(&mut app, &[Code::F(5)]);
    assert!(!screen(&app).contains("ABC12345"));
    assert!(
        matches!(app.current(),Screen::Page(Page{intent:Intent::Confirm(cmd),..}) if cmd[1]=="add-export"&&cmd[2]=="Empresa"&&cmd[4]=="ABC12345")
    );
    press(
        &mut app,
        &[
            Code::Esc,
            Code::Esc,
            Code::Down,
            Code::Char('e'),
            Code::F(5),
        ],
    );
    assert!(
        matches!(app.current(),Screen::Page(Page{intent:Intent::Confirm(cmd),..}) if cmd[1]=="update-export"&&cmd[2]=="Cliente"&&cmd[4]=="AB12345")
    );
    press(
        &mut app,
        &[Code::Esc, Code::Esc, Code::Enter, Code::Char('f')],
    );
    for (key, kind) in [('e', 2), ('b', 1), ('o', 4)] {
        press(&mut app, &[Code::Char(key)]);
        assert!(
            matches!(app.current(),Screen::Form(f) if f.goal==Goal::ExportInvoice(kind)&&f.fields.iter().any(|field|field.value=="AB12345"))
        );
        press(&mut app, &[Code::F(2)]);
        assert!(
            matches!(app.current(),Screen::Table(t) if t.visible.len()==1&&t.row().unwrap()["alias"]=="Cliente")
        );
        press(&mut app, &[Code::Esc, Code::Esc]);
    }
    app.home();
    press(&mut app, &[Code::Char('f'), Code::F(2)]);
    assert!(
        matches!(app.current(),Screen::Table(t) if t.visible.len()==1&&t.row().unwrap()["alias"]=="Local")
    );
}

#[test]
fn export_goods_require_an_explicit_permit_declaration() {
    let mut dispatch = |call: &[String]| simulated("C", call);
    let mut app = App::start(&mut dispatch).unwrap();
    press(
        &mut app,
        &[Code::Char('t'), Code::Char('b'), Code::F(2), Code::Enter],
    );
    fill(
        &mut app,
        &[
            ("rate", "1000"),
            ("payment", "Transferencia"),
            ("incoterms", "FOB"),
        ],
    );
    for invalid in ["", "ID", "ID/0", "ID/1000", "ID/212,ID/212"] {
        fill(&mut app, &[("permits", invalid)]);
        assert!(app.key(Code::F(5), 10).is_err());
    }
    fill(&mut app, &[("permits", "ID/212,OTRO/203")]);
    press(&mut app, &[Code::F(5)]);
    assert_eq!(
        app.draft["export"]["permits"],
        json!([{"id":"ID","destination":212},{"id":"OTRO","destination":203}])
    );
}

#[test]
fn long_batch_review_reflows_after_resize_before_enabling_submission() {
    let mut data = lot("production");
    let invoice = original();
    let row = data["rows"][0].clone();
    let count = 100;
    data["id"] = format!("LOTE-{count}-AAAABBBBCCCC").into();
    for n in 4..=count {
        let mut next = invoice.clone();
        next["number"] = n.into();
        let mut line = row.clone();
        line["number"] = n.into();
        line["id"] = format!("0008-{n:08}").into();
        data["invoices"].as_array_mut().unwrap().push(next);
        data["rows"].as_array_mut().unwrap().push(line);
    }
    let mut dispatch = |call: &[String]| {
        if call == ["summary"] {
            return remote_mock("production", call);
        }
        assert_eq!(&call[2..], ["invoice", "batch", "lote.json"]);
        Ok(data.clone())
    };
    let mut app = App::start(&mut dispatch).unwrap();
    app.viewport = (120, 45);
    app.import_batch("lote.json").unwrap();
    press(&mut app, &[Code::End]);
    app.viewport = (35, 11);
    assert!(app.key(Code::Char('e'), 1).is_err());
    press(&mut app, &[Code::End, Code::Char('e')]);
    assert!(app.approving());
    let frame = view::render(&app, 35, 11);
    assert!(frame.cursor.is_some() && frame.lines.iter().any(|line| line.text.contains(APPROVAL)));
    press(&mut app, &[Code::Esc, Code::Home]);
    assert!(!screen(&app).contains(APPROVAL));
}

#[test]
fn profiles_a_and_b_select_a_series_per_draft_and_keep_it_on_notes_and_repeats() {
    for (profile, selected, invoice, receipt) in [("A", "B", 6, 9), ("B", "A", 1, 4)] {
        let mut dispatch = |call: &[String]| simulated(profile, call);
        let mut app = App::start(&mut dispatch).unwrap();
        for (choice, kind) in [("0", invoice), ("1", receipt)] {
            app.home();
            press(&mut app, &[Code::Char('f')]);
            assert_eq!(app.displayed_class(), profile);
            press(
                &mut app,
                &[
                    Code::Enter,
                    Code::Char(selected.chars().next().unwrap()),
                    Code::Enter,
                ],
            );
            assert_eq!(app.displayed_class(), selected);
            fill(
                &mut app,
                &[
                    ("receipt", choice),
                    (
                        "document_number",
                        if selected == "A" {
                            "20000000001"
                        } else {
                            "12345678"
                        },
                    ),
                    ("customer_name", "Receptor ficticio"),
                ],
            );
            press(
                &mut app,
                &[Code::F(5), Code::F(3), Code::Enter, Code::F(5), Code::Enter],
            );
            let draft = preview(&app);
            assert_eq!(draft["voucher_type"], kind);
            assert_eq!(app.displayed_class(), selected);
            assert_eq!(app.summary["class"], profile);
            assert!(draft.get("invoice_class").is_none());
            app.home();
            app.begin(None, None, Some((&draft, 'r'))).unwrap();
            assert!(matches!(app.current(),Screen::Form(f) if f.invoice_class().is_none()));
            press(&mut app, &[Code::F(5), Code::Enter]);
            assert_eq!(preview(&app)["voucher_type"], kind);
            if choice == "0" {
                for (key, offset) in [('d', 1), ('n', 2)] {
                    let note = preview_note(&mut app, &draft, key);
                    assert_eq!(note["voucher_type"], kind + offset);
                    assert_eq!(app.displayed_class(), selected);
                }
            }
        }
    }
}

#[test]
fn credit_class_switch_resets_identity_and_repeats_require_fresh_bank_declarations() {
    for (profile, selected, kind, vat) in [("A", "B", 206, 4), ("B", "A", 201, 1)] {
        let mut dispatch = |call: &[String]| simulated(profile, call);
        let mut app = App::start(&mut dispatch).unwrap();
        press(&mut app, &[Code::Char('t'), Code::Char('m')]);
        assert_eq!(app.displayed_class(), profile);
        fill(
            &mut app,
            &[
                ("customer_name", "Receptor ficticio"),
                ("document_number", "20000000001"),
            ],
        );
        press(&mut app, &[Code::Right]);
        assert_eq!(app.displayed_class(), selected);
        assert!(
            matches!(app.current(),Screen::Form(f) if f.fields.iter().any(|field| field.name=="document_number" && field.value.is_empty()))
        );
        let claims = [
            ("cbu", CBU),
            ("owner_verified", "1"),
            ("no_delivery_notes", "1"),
        ];
        fill(&mut app, &[("document_number", "20000000001")]);
        fill(&mut app, &claims);
        press(
            &mut app,
            &[Code::F(5), Code::F(3), Code::Enter, Code::F(5), Code::Enter],
        );
        let draft = preview(&app);
        assert_eq!(draft["voucher_type"], kind);
        assert_eq!(draft["vat_status"], vat);
        assert_eq!(app.summary["class"], profile);
        let note = preview_note(&mut app, &draft, 'n');
        assert_eq!(note["voucher_type"], kind + 2);
        app.home();
        app.begin(None, None, Some((&draft, 'r'))).unwrap();
        assert_eq!(app.displayed_class(), selected);
        assert!(app.key(Code::F(5), 10).unwrap_err().contains("CBU"));
        fill(&mut app, &[("cbu", CBU)]);
        assert!(app.key(Code::F(5), 10).unwrap_err().contains("CBU"));
        fill(&mut app, &claims);
        press(&mut app, &[Code::F(5), Code::Enter]);
        assert_eq!(preview(&app)["voucher_type"], kind);
    }
}

#[test]
fn class_picker_updates_agenda_for_paste_and_arrows_but_keeps_c_profiles_fixed() {
    let mut dispatch = |call: &[String]| {
        if operation(call) == ["contacts", "list"] {
            return Ok(
                json!({"rows":[{"alias":"Consumidor","doc":"12345678","vat":5},{"alias":"Inscripto","doc":"20000000001","vat":1}]}),
            );
        }
        simulated("A", call)
    };
    let mut app = App::start(&mut dispatch).unwrap();
    press(&mut app, &[Code::Char('f'), Code::F(2)]);
    assert!(
        matches!(app.current(),Screen::Table(t) if t.visible.len()==1&&t.row().unwrap()["alias"]=="Inscripto")
    );
    press(&mut app, &[Code::Enter]);
    app.paste("B").unwrap();
    press(&mut app, &[Code::F(2)]);
    assert_eq!(app.displayed_class(), "B");
    assert!(
        matches!(app.current(),Screen::Table(t) if t.visible.len()==1&&t.row().unwrap()["alias"]=="Consumidor")
    );
    press(&mut app, &[Code::Enter, Code::Left]);
    assert!(
        matches!(app.current(),Screen::Form(f) if f.invoice_class()==Some("A")&&f.fields.iter().all(|field|field.name!="document_type"))
    );
    let mut sandbox = mock;
    let mut c = App::start(&mut sandbox).unwrap();
    for goal in [Goal::Customer, Goal::Credit] {
        assert!(Form::new(goal, "C").invoice_class().is_none());
    }
    let mut original = original();
    original["voucher_type"] = 1.into();
    assert!(c.begin(None, None, Some((&original, 'r'))).is_err());
    assert!(c.begin(None, None, Some((&original, 'n'))).is_err());
}

#[test]
fn demo_pins_reads_and_writes_while_global_commands_stay_unscoped() {
    let switched = Cell::new(false);
    let mut dispatch = |call: &[String]| {
        let fields = operation(call);
        if fields == ["summary"] {
            let mut data = summary();
            if switched.get() {
                data["profile"] = "Otro".into();
            }
            return Ok(data);
        }
        if matches!(
            fields[0].as_str(),
            "invoice" | "contacts" | "templates" | "export"
        ) {
            assert_eq!(&call[..2], ["--profile", "Práctica"]);
        } else {
            assert_eq!(fields, call);
        }
        mock(call)
    };
    let mut app = App::start(&mut dispatch).unwrap();
    press(&mut app, &[Code::Char('c')]);
    switched.set(true);
    press(&mut app, &[Code::Enter]);
    assert!(screen(&app).contains("Taller Sur"));
    app.home();
    for command in [
        &["health", "--all"][..],
        &["profiles", "list"],
        &["events"],
        &["monotributo", "categories"],
    ] {
        app.scoped(&args(command)).unwrap();
    }
    switched.set(false);
    basic(&mut app);
    press(&mut app, &[Code::Char('s')]);
}
