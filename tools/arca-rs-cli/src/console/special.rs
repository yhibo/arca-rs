//! Guided WSFEX and MiPyME drafts. The existing controller remains the only
//! place that validates a complete request and submits it to the service.
use super::{App, Form, Goal, Screen, Value, billing::integer, read};
use serde_json::json;

fn permits(text: &str) -> Result<Value, String> {
    if text.eq_ignore_ascii_case("sin") {
        return Ok(json!([]));
    }
    let mut rows = Vec::new();
    for token in text.split(',') {
        let (id, destination) = token
            .trim()
            .split_once('/')
            .ok_or("Usá ID/destino por permiso, separados por comas, o SIN si no hay permisos.")?;
        if id.is_empty() || rows.iter().any(|row: &Value| row["id"] == id.trim()) {
            return Err("Cada permiso debe tener un ID único.".into());
        }
        let code = destination
            .trim()
            .parse::<u16>()
            .ok()
            .filter(|c| (1..=999).contains(c))
            .ok_or("El destino de cada permiso debe estar entre 1 y 999.")?;
        rows.push(json!({"id":id.trim(),"destination":code}));
    }
    Ok(Value::Array(rows))
}

fn export_invoice(values: &Value, kind: u8) -> Result<Value, String> {
    let unit = integer(values, "unit")?;
    if unit == 97 {
        return Err("Elegí otra unidad del catálogo WSFEX. El código 97 no está admitido.".into());
    }
    let mut export = json!({
        "export_type":kind,"customer_id":values["customer_id"],
        "destination":integer(values,"destination")?,"address":values["address"],
        "currency":values["currency"], "rate":values["rate"],
        "language":integer(values,"language")?,"unit":unit, "payment":values["payment"],
    });
    if kind == 1 {
        export["incoterms"] = values["incoterms"].clone();
        if values["incoterms_description"] != "" {
            export["incoterms_description"] = values["incoterms_description"].clone();
        }
        export["permits"] = permits(&read(values, "permits"))?;
    } else {
        if values["payment_date"].as_str() < values["issue_date"].as_str() {
            return Err("La fecha de pago no puede ser anterior a la emisión.".into());
        }
        export["payment_date"] = values["payment_date"].clone();
    }
    Ok(json!({
        "voucher_type":19, "concept":kind, "customer_name":values["customer_name"],
        "document_type":0,"document_number":0,"vat_status":0,"export":export,
    }))
}

impl App<'_> {
    fn special_form(&mut self, mut form: Form) {
        if self.remote() {
            form.issuer(
                self.summary["printing"]["issuer_name"]
                    .as_str()
                    .unwrap_or_else(|| self.summary["profile"].as_str().unwrap_or_default()),
            );
        }
        self.stack.push(Screen::Form(form));
    }

    pub(super) fn begin_special(&mut self, key: char) -> Result<(), String> {
        let goal = match key {
            'e' => Goal::ExportInvoice(2),
            'b' => Goal::ExportInvoice(1),
            'o' => Goal::ExportInvoice(4),
            'm' => Goal::Credit,
            'j' | 'c' => return self.open(key),
            _ => return Err("Elegí un tipo de comprobante.".into()),
        };
        if self.remote() && !self.connected() {
            return self.access();
        }
        self.billable()?;
        self.items.clear();
        self.draft = Value::Null;
        let mut form = Form::new(goal, &read(&self.summary, "class"));
        if matches!(self.current(), Screen::Hub(super::Hub::ExportContact, _)) {
            let buyer = match self.stack.iter().rev().nth(1) {
                Some(Screen::Page(page)) => Some(&page.source),
                Some(Screen::Table(table)) => table.row(),
                _ => None,
            }
            .ok_or("Elegí un cliente del exterior.")?;
            super::billing::contact(&mut form, buyer, &Value::Null)?;
        }
        self.special_form(form);
        Ok(())
    }

    pub(super) fn repeat_credit(
        &mut self,
        original: &Value,
        lines: &[Value],
        class: &str,
    ) -> Result<(), String> {
        let mut form = Form::new(Goal::Credit, class);
        form.fields.retain(|field| field.name != "invoice_class");
        for key in ["customer_name", "document_number", "vat_status", "concept"] {
            if !original[key].is_null() {
                form.put(key, &read(original, key));
            }
        }
        form.put("channel", &read(&original["credit"], "channel"));
        // Every repeat needs fresh dates, bank details and declarations.
        self.draft = json!({"voucher_type":original["voucher_type"]});
        self.items = lines.to_vec();
        self.special_form(form);
        Ok(())
    }

    pub(super) fn begin_special_note(
        &mut self,
        original: &Value,
        key: char,
        kind: u64,
        lines: &[Value],
    ) -> Result<(), String> {
        let credit = key == 'n';
        let mut draft = json!({
            "originals":[{"voucher_type":kind,"point_of_sale":original["point_of_sale"],
                "number":original["number"],"issue_date":original["issue_date"]}],
            "voucher_type":kind+if credit {2}else{1},
            "concept":original["concept"].as_u64().unwrap_or(1),
            "document_type":original["document_type"], "document_number":original["document_number"],
            "customer_name":original["customer_name"], "vat_status":original["vat_status"],
        });
        let mut form = Form::new(Goal::Adjustment, "");
        form.source = format!(
            "Nota de {}  ·  {}",
            if credit { "crédito" } else { "débito" },
            if kind == 19 { "E" } else { "MiPyME" }
        );
        if !credit || kind == 19 {
            form.fields.retain(|f| f.name != "annulment");
        }
        if kind == 19 {
            let mut export = original["export"].clone();
            let info = export
                .as_object_mut()
                .ok_or("Faltan los datos del comprobante E original.")?;
            for field in ["id", "payment_date", "permits"] {
                info.remove(field);
            }
            draft["export"] = export;
        } else if let Some(address) = original["print"]["customer_address"].as_str() {
            draft["print"] = json!({"customer_address":address});
        }
        self.draft = draft;
        self.items = lines.to_vec();
        self.special_form(form);
        Ok(())
    }

    pub(super) fn submit_special(&mut self, goal: Goal, values: Value) -> Result<(), String> {
        let mut draft = match goal {
            Goal::ExportInvoice(kind) => {
                if !self.items.is_empty() && values["currency"] != self.draft["export"]["currency"]
                {
                    return Err("Los importes ya cargados corresponden a otra moneda. Iniciá un nuevo borrador.".into());
                }
                export_invoice(&values, kind)?
            }
            Goal::Credit => {
                if values["due"].as_str() < values["issue_date"].as_str() {
                    return Err("El vencimiento no puede ser anterior a la emisión.".into());
                }
                json!({
                    "voucher_type":self.selected_base(&values)?+200, "concept":integer(&values,"concept")?,
                    "customer_name":values["customer_name"],"document_type":80,
                    "document_number":integer(&values,"document_number")?,
                    "vat_status":integer(&values,"vat_status")?,
                    "credit":{"due":values["due"],"cbu":values["cbu"],"channel":values["channel"],
                        "owner_verified":values["owner_verified"]=="1","no_delivery_notes":values["no_delivery_notes"]=="1"}
                })
            }
            Goal::Adjustment => {
                let mut draft = self.draft.clone();
                if values["issue_date"].as_str() < draft["originals"][0]["issue_date"].as_str() {
                    return Err(
                        "La nota debe tener fecha igual o posterior al comprobante original."
                            .into(),
                    );
                }
                if !draft["export"].is_object() {
                    draft["credit_note"] = json!({"annulment":values["annulment"]=="1"});
                }
                draft
            }
            _ => return Err("Tipo de comprobante no disponible.".into()),
        };
        let prefs = &self.summary["printing"];
        draft["point_of_sale"] = integer(&self.summary, "point_of_sale")?.into();
        draft["issuer_name"] = values
            .get("issuer_name")
            .or_else(|| prefs.get("issuer_name"))
            .unwrap_or(&self.summary["profile"])
            .clone();
        draft["issue_date"] = values["issue_date"].clone();
        if prefs["issuer_name"] == draft["issuer_name"] && prefs["details"].is_object() {
            let mut details = prefs["details"].clone();
            // WSFEX owns both fields. Do not inherit domestic payment terms.
            if draft["export"].is_object()
                && let Some(fields) = details.as_object_mut()
            {
                fields.remove("customer_address");
                fields.remove("payment_terms");
            }
            if let Some(address) = draft["print"]["customer_address"].as_str() {
                details["customer_address"] = address.into();
            }
            draft["print"] = details;
        }
        let dates = goal == Goal::Credit && integer(&draft, "concept")? > 1;
        self.draft = draft;
        if dates {
            let mut form = Form::new(Goal::Dates, "");
            form.fields.retain(|f| f.name != "due");
            for field in &mut form.fields {
                field.set(&read(&self.draft, "issue_date"));
            }
            self.stack.push(Screen::Form(form));
        } else {
            self.show_items();
        }
        Ok(())
    }
}
