use super::{App, Code, Form, Goal, Kind, Screen, Table, Value, args, read, view};
use serde_json::json;

fn integer(value: &Value, field: &str) -> Result<u64, String> {
    read(value, field)
        .parse()
        .map_err(|_| "Falta un dato numérico. Revisá el comprobante y el perfil.".into())
}

pub(super) fn contact(form: &mut Form, entry: &Value) -> Result<(), String> {
    let doc = read(entry, "doc");
    let kind = if doc == "0" {
        "99"
    } else if doc.len() == 11 {
        "80"
    } else {
        "96"
    };
    if !form.fields.iter().any(|f| f.name == "document_type") && kind != "80" {
        return Err("La clase A requiere CUIT. Elegí otra ficha.".into());
    }
    form.put("customer_name", &read(entry, "alias"));
    form.put("document_type", kind);
    form.put("document_number", &doc);
    form.put("vat_status", &read(entry, "vat"));
    Ok(())
}

pub(super) fn template(form: &mut Form, entry: &Value) {
    form.put("description", &read(entry, "concept"));
    form.put("unit_price", &read(entry, "amount"));
    form.focus = 1;
}

impl App<'_> {
    pub(super) fn sandbox(&self) -> Result<(), String> {
        if self.summary["environment"] != "sandbox" || read(&self.summary, "profile").is_empty() {
            return Err("Para practicar, elegí un perfil de simulación. F1 muestra la guía de homologación.".into());
        }
        Ok(())
    }

    fn base(&self) -> Result<u64, String> {
        match read(&self.summary, "class").as_str() {
            "A" => Ok(1),
            "B" => Ok(6),
            "C" => Ok(11),
            _ => Err("Elegí un perfil de clase A, B o C.".into()),
        }
    }

    pub(super) fn begin(
        &mut self,
        customer: Option<&Value>,
        preset: Option<&Value>,
        prior: Option<(&Value, char)>,
    ) -> Result<(), String> {
        self.sandbox()?;
        let base = self.base()?;
        let class = read(&self.summary, "class");
        let mut form = Form::new(Goal::Customer, &class);
        let mut draft = json!({});
        let mut items = vec![];
        if let Some(row) = customer {
            contact(&mut form, row)?;
        }
        if let Some(row) = preset {
            draft["template"] = row.clone();
        }
        if let Some((original, key)) = prior {
            let kind = integer(original, "voucher_type")?;
            let receipt = if base == 11 { 15 } else { base + 3 };
            let note = key != 'r';
            if kind != base
                && !(kind == receipt && !note)
                && !(note
                    && matches!(kind, 2 | 3 | 7 | 8 | 12 | 13)
                    && (base..=base + 2).contains(&kind))
            {
                return Err(
                    "Elegí una factura de la clase del perfil, o repetí un recibo de esa clase."
                        .into(),
                );
            }
            let lines = original["lines"]
                .as_array()
                .filter(|r| !r.is_empty() && r.len() <= 100)
                .ok_or("Se necesitan entre 1 y 100 conceptos para reutilizar el comprobante.")?;
            items = lines.clone();
            form.prefill(original);
            form.put("issue_date", &super::form::today());
            if note {
                if integer(original, "document_number")? == 0 {
                    return Err("La nota requiere un receptor identificado.".into());
                }
                let voucher = if key == 'n' { base + 2 } else { base + 1 };
                draft["voucher_type"] = voucher.into();
                draft["originals"] = json!([{
                    "voucher_type":kind,"point_of_sale":original["point_of_sale"],
                    "number":original["number"],"issue_date":original["issue_date"],
                }]);
                // Preserve the original recipient. Do not silently allow a note
                // for a substituted contact, document or tax status.
                for field in [
                    "document_type",
                    "document_number",
                    "customer_name",
                    "vat_status",
                    "concept",
                ] {
                    draft[field] = original[field].clone();
                }
                if draft["concept"].is_null() {
                    draft["concept"] = 1.into();
                }
                form.fields.retain(|f| f.name == "issue_date");
                form.source = if key == 'n' {
                    "Nota de crédito"
                } else {
                    "Nota de débito"
                }
                .into();
            } else if kind == receipt {
                form.put("receipt", "1");
            }
        }
        self.items = items;
        self.draft = draft;
        self.stack.push(Screen::Form(form));
        Ok(())
    }

    pub(super) fn invoice_action(&mut self, key: char, detail: &Value) -> Result<(), String> {
        if key == 'p' {
            let id = read(detail, "id");
            if id.is_empty() {
                return Err("Falta la referencia local para guardar el PDF.".into());
            }
            let mut form = Form::new(Goal::Pdf, "");
            form.source = id;
            self.stack.push(Screen::Form(form));
            return Ok(());
        }
        self.begin(None, None, Some((&detail["invoice"], key)))
    }

    fn add_item(&mut self, index: Option<usize>) {
        let mut form = Form::new(Goal::Item, &read(&self.summary, "class"));
        if let Some(row) = index.and_then(|i| self.items.get(i)) {
            form.prefill(row);
            form.item = index;
        } else if let Some(preset) = self.draft.get("template") {
            template(&mut form, preset);
        }
        self.stack.push(Screen::Form(form));
    }

    fn show_items(&mut self) {
        self.stack
            .push(Screen::Table(Table::new(Kind::Items, Value::Null)));
        self.refresh_items();
        if self.items.is_empty() {
            self.add_item(None);
        }
    }

    pub(super) fn refresh_items(&mut self) {
        if let Some(Screen::Table(t)) = self.stack.last_mut() {
            let selected = t.selected.min(self.items.len().saturating_sub(1));
            *t = Table::new(Kind::Items, json!({"rows":self.items}));
            t.selected = selected;
        }
    }

    pub(super) fn submit_invoice(
        &mut self,
        goal: Goal,
        mut values: Value,
        index: Option<usize>,
    ) -> Result<(), String> {
        self.sandbox()?;
        let class = read(&self.summary, "class");
        match goal {
            Goal::Customer => {
                if self.draft.get("originals").is_none() {
                    let base = self.base()?;
                    let kind = if values["receipt"] == "1" {
                        if base == 11 { 15 } else { base + 3 }
                    } else {
                        base
                    };
                    self.draft["voucher_type"] = kind.into();
                    self.draft["customer_name"] = values["customer_name"].take();
                    self.draft["document_type"] = if class == "A" {
                        80.into()
                    } else {
                        integer(&values, "document_type")?.into()
                    };
                    for key in ["document_number", "vat_status", "concept"] {
                        self.draft[key] = integer(&values, key)?.into();
                    }
                }
                let kind = read(&self.draft, "voucher_type");
                let numbers = &self.summary["next_numbers"];
                let number = if numbers.is_object() {
                    integer(numbers, &kind).or_else(|_| {
                        if numbers.get(&kind).is_none() {
                            Ok(1)
                        } else {
                            Err("Numeración inválida.")
                        }
                    })?
                } else if self.base()?.to_string() == kind {
                    integer(&self.summary, "next_number")?
                } else {
                    return Err("El perfil no indica la numeración de este tipo.".into());
                };
                self.draft["number"] = number.into();
                self.draft["issuer_name"] = self.summary["profile"].clone();
                self.draft["point_of_sale"] = integer(&self.summary, "point_of_sale")?.into();
                self.draft["issue_date"] = values["issue_date"].take();
                if integer(&self.draft, "concept")? > 1 {
                    let mut form = Form::new(Goal::Dates, &class);
                    for field in &mut form.fields {
                        field.set(&read(&self.draft, "issue_date"));
                    }
                    form.prefill(&self.draft["service"]);
                    self.stack.push(Screen::Form(form));
                } else {
                    if let Some(obj) = self.draft.as_object_mut() {
                        obj.remove("service");
                    }
                    self.show_items();
                }
            }
            Goal::Dates => {
                self.draft["service"] = values;
                self.show_items();
            }
            Goal::Item => {
                values["quantity"] = integer(&values, "quantity")?.into();
                if class == "C" {
                    values["vat"] = "class_c".into();
                }
                if let Some(i) = index {
                    self.items[i] = values;
                } else {
                    if self.items.len() >= 100 {
                        return Err("La consola admite hasta 100 conceptos por comprobante.".into());
                    }
                    self.items.push(values);
                }
                if let Some(obj) = self.draft.as_object_mut() {
                    obj.remove("template");
                }
                self.back();
            }
            _ => return Err("Paso no disponible.".into()),
        }
        Ok(())
    }

    pub(super) fn basket_key(&mut self, key: Code, index: usize) -> Result<(), String> {
        match key {
            Code::Char('a' | 'A') => self.add_item(None),
            Code::Char('e' | 'E') if !self.items.is_empty() => self.add_item(Some(index)),
            Code::Delete | Code::Char('b' | 'B') if !self.items.is_empty() => {
                self.items.remove(index);
                self.refresh_items();
            }
            Code::Enter if self.items.is_empty() => self.add_item(None),
            Code::Enter => {
                self.sandbox()?;
                let mut draft = self.draft.clone();
                if let Some(obj) = draft.as_object_mut() {
                    obj.remove("template");
                }
                draft["lines"] = json!(self.items);
                let mut command = args(&["invoice", "create-json", &draft.to_string()]);
                let preview = (self.dispatch)(&command)?;
                let total = read(&preview, "total");
                if total.is_empty() {
                    return Err(
                        "El borrador no tiene un total confirmado. Revisá el detalle.".into(),
                    );
                }
                let mut review = preview;
                review["invoice"] = draft;
                let lines = view::details(&review);
                command.push("--confirm".into());
                self.review(&format!("Revisá el borrador  ·  $ {total}"), lines, command);
            }
            _ => {}
        }
        Ok(())
    }
}
