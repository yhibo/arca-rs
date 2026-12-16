use super::{App, Code, Form, Goal, Kind, Screen, Table, Value, args, read, view};
use serde_json::json;

pub(super) fn integer(value: &Value, field: &str) -> Result<u64, String> {
    read(value, field)
        .parse()
        .map_err(|_| "Falta un dato numérico. Revisá el comprobante y el perfil.".into())
}

pub(super) fn contact_type(entry: &Value) -> Result<&'static str, String> {
    // Older local records predate explicit CUIL/CDI. Only those use length as a hint.
    match entry["document_type"].as_u64() {
        Some(80) => Ok("80"),
        Some(86) => Ok("86"),
        Some(87) => Ok("87"),
        Some(96) => Ok("96"),
        Some(99) => Ok("99"),
        None if entry["document_type"].is_null() => {
            let doc = read(entry, "doc");
            Ok(if doc == "0" {
                "99"
            } else if doc.len() == 11 {
                "80"
            } else {
                "96"
            })
        }
        _ => Err("Tipo de documento desconocido. Revisá la ficha en la agenda.".into()),
    }
}

pub(super) fn compatible(form: &Form, entry: &Value) -> Result<(), String> {
    if matches!(form.goal, Goal::ExportInvoice(_) | Goal::ExportContact) {
        if !entry["export"].is_object() {
            return Err("Para una factura E elegí una ficha del exterior.".into());
        }
        if !entry["export"]["customer_id"].is_string()
            || !entry["name"].is_string()
            || !entry["address"].is_string()
        {
            return Err(
                "Ficha del exterior incompleta. Revisala con arca contacts update-export.".into(),
            );
        }
        return Ok(());
    }
    if entry["export"].is_object() {
        return Err(
            "Cliente del exterior. Desde Inicio usá T para una factura E o J para importar JSON."
                .into(),
        );
    }
    let kind = contact_type(entry)?;
    let selector = form
        .fields
        .iter()
        .find(|field| field.name == "document_type");
    if form.goal == Goal::Credit
        && (kind != "80"
            || form
                .fields
                .iter()
                .any(|field| field.name == "vat_status" && !field.accepts(&read(entry, "vat"))))
    {
        return Err(
            "Elegí una ficha con CUIT y condición de IVA compatible con la factura MiPyME.".into(),
        );
    }
    if form.goal == Goal::Customer
        && form
            .fields
            .iter()
            .any(|field| field.name == "vat_status" && !field.accepts(&read(entry, "vat")))
    {
        return Err("La condición de IVA no corresponde a esta clase. Revisá la clase del comprobante o elegí otra ficha.".into());
    }
    if selector.is_none() && kind != "80" {
        return Err("La clase A requiere CUIT. Elegí otra ficha.".into());
    }
    if selector.is_some_and(|field| !field.accepts(kind)) {
        return Err("Este perfil no permite ese tipo de documento. Elegí otra ficha.".into());
    }
    Ok(())
}

pub(super) fn contact(form: &mut Form, entry: &Value, defaults: &Value) -> Result<(), String> {
    compatible(form, entry)?;
    if entry["export"].is_object() {
        form.put("customer_name", &read(entry, "name"));
        form.put("address", &read(entry, "address"));
        form.prefill(&entry["export"]);
        return Ok(());
    }
    let kind = contact_type(entry)?;
    let doc = read(entry, "doc");
    let name = entry["name"]
        .as_str()
        .unwrap_or_else(|| entry["alias"].as_str().unwrap_or_default());
    form.put("customer_name", name);
    form.put("customer_address", &read(entry, "address"));
    form.put("document_type", kind);
    form.put("document_number", &doc);
    form.put("vat_status", &read(entry, "vat"));
    // Switching customers must never carry over a previous customer's terms.
    // A manual edit, even clearing a default, always takes precedence.
    for field in &mut form.fields {
        if matches!(field.name, "payment_terms" | "note") && !field.edited {
            let text = entry[field.name]
                .as_str()
                .or_else(|| defaults[field.name].as_str());
            field.set(text.unwrap_or_default());
        }
    }
    Ok(())
}

pub(super) fn template(form: &mut Form, entry: &Value) {
    form.put("description", &read(entry, "concept"));
    form.put("unit_price", &read(entry, "amount"));
    form.focus = 1;
}

fn voucher_class(invoice: &Value) -> Option<&'static str> {
    let kind = invoice["voucher_type"].as_u64()?;
    crate::billing::VOUCHERS
        .iter()
        .find_map(|&(code, class, _)| (u64::from(code) == kind).then_some(class))
}

fn receipt_type(base: u64) -> u64 {
    if base == 11 { 15 } else { base + 3 }
}

impl App<'_> {
    pub(super) fn billable(&self) -> Result<(), String> {
        if self.connected()
            || self.summary["environment"] == "sandbox"
                && !read(&self.summary, "profile").is_empty()
        {
            Ok(())
        } else {
            Err(
                "Elegí un perfil con G. En un perfil de ARCA, vinculá tu certificado con L → V."
                    .into(),
            )
        }
    }

    pub(super) fn displayed_class(&self) -> &str {
        let profile = self.summary["class"].as_str().unwrap_or_default();
        let draft = voucher_class(&self.draft).unwrap_or(profile);
        let current = match self.stack.as_slice() {
            [.., parent, Screen::Table(table)]
                if matches!(table.kind, Kind::PickContact | Kind::PickTemplate) =>
            {
                parent
            }
            _ => self.current(),
        };
        match current {
            Screen::Page(page) => voucher_class(&page.source["invoice"]).unwrap_or(profile),
            Screen::Form(form) => match form.goal {
                Goal::ExportInvoice(_) => "E",
                Goal::Customer | Goal::Credit => form.invoice_class().unwrap_or(draft),
                Goal::Item
                | Goal::Adjustment
                | Goal::Dates
                | Goal::Foreign
                | Goal::Identification => draft,
                Goal::IssuePdf | Goal::SimulatePdf | Goal::Proof | Goal::Draft | Goal::Pdf => self
                    .stack
                    .iter()
                    .rev()
                    .nth(1)
                    .and_then(|screen| match screen {
                        Screen::Page(page) => voucher_class(&page.source["invoice"]),
                        Screen::Table(table) => table.row().and_then(voucher_class),
                        _ => None,
                    })
                    .unwrap_or(profile),
                _ => profile,
            },
            Screen::Table(table) if table.kind == Kind::Items => draft,
            _ => profile,
        }
    }

    fn base_for(&self, chosen: Option<&str>) -> Result<u64, String> {
        let profile = self.summary["class"].as_str().unwrap_or_default();
        match (profile, chosen.unwrap_or(profile)) {
            ("A" | "B", "A") => Ok(1),
            ("A" | "B", "B") => Ok(6),
            ("C", "C") => Ok(11),
            _ => Err("La clase no corresponde al perfil. Revisá el comprobante.".into()),
        }
    }

    pub(super) fn selected_base(&self, values: &Value) -> Result<u64, String> {
        self.base_for(
            values["invoice_class"]
                .as_str()
                .or_else(|| voucher_class(&self.draft)),
        )
    }

    pub(super) fn reusable_type(&self, original: &Value, key: char) -> Result<u64, String> {
        let kind = integer(original, "voucher_type")?;
        let note = key != 'r';
        if note && kind == 19 && original["export"].is_object() {
            return Ok(kind);
        }
        let base = self.base_for(voucher_class(original))?;
        let receipt = receipt_type(base);
        if kind == base + 200 && original["credit"].is_object() {
            if note && !matches!(original["concept"].as_u64(), None | Some(1)) {
                return Err("Las notas MiPyME requieren una factura de productos.".into());
            }
            return Ok(kind);
        }
        if kind != base
            && !(kind == receipt && !note)
            && !(note
                && matches!(kind, 2 | 3 | 7 | 8 | 12 | 13)
                && (base..=base + 2).contains(&kind))
        {
            return Err(
                "Elegí una factura de la clase del perfil, o repetí un recibo de esa clase.".into(),
            );
        }
        if note && integer(original, "document_number")? == 0 {
            return Err("La nota requiere un receptor identificado.".into());
        }
        Ok(kind)
    }

    pub(super) fn begin(
        &mut self,
        customer: Option<&Value>,
        preset: Option<&Value>,
        prior: Option<(&Value, char)>,
    ) -> Result<(), String> {
        if self.remote() && !self.connected() {
            return self.access();
        }
        self.billable()?;
        let original_class = prior.and_then(|(original, _)| voucher_class(original));
        let class =
            original_class.unwrap_or_else(|| self.summary["class"].as_str().unwrap_or_default());
        let mut form = Form::new(Goal::Customer, class);
        let printing = &self.summary["printing"];
        form.prefill(&printing["details"]);
        let mut draft = json!({});
        let mut items = vec![];
        if let Some(row) = customer {
            contact(&mut form, row, &printing["details"])?;
        }
        if let Some(row) = preset {
            draft["template"] = row.clone();
        }
        if let Some((original, key)) = prior {
            let kind = self.reusable_type(original, key)?;
            let note = key != 'r';
            let lines = original["lines"]
                .as_array()
                .filter(|r| !r.is_empty() && r.len() <= 100)
                .ok_or("Se necesitan entre 1 y 100 conceptos para reutilizar el comprobante.")?;
            if matches!(kind, 19 | 201 | 206 | 211) {
                if !note {
                    return self.repeat_credit(
                        original,
                        lines,
                        original_class.ok_or("Revisá la clase de la factura MiPyME.")?,
                    );
                }
                return self.begin_special_note(original, key, kind, lines);
            }
            let base = self.base_for(Some(class))?;
            draft["voucher_type"] = kind.into();
            // Item prices are denominated in the original currency. Reuse
            // its code, never the previous exchange rate or closure calendar.
            form.fields
                .retain(|f| !matches!(f.name, "currency" | "invoice_class"));
            if original["foreign"].is_object() {
                let currency = original["foreign"]["currency"]
                    .as_str()
                    .ok_or("Falta la moneda del comprobante original.")?;
                draft["foreign"] = json!({"currency":currency});
            }
            items = lines.clone();
            form.prefill(original);
            form.put(
                "customer_address",
                &read(&original["print"], "customer_address"),
            );
            form.put("issue_date", &super::form::today());
            if note {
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
                // Keep linked notes on the short date-only path. Their address
                // belongs to the original buyer, not to a mutable address book.
                form.fields.retain(|f| f.name == "issue_date");
                if let Some(address) = original["print"]["customer_address"].as_str() {
                    draft["print"] = json!({"customer_address":address});
                }
                form.source = if key == 'n' {
                    "Nota de crédito"
                } else {
                    "Nota de débito"
                }
                .into();
            } else if kind == receipt_type(base) {
                form.put("receipt", "1");
            }
        }
        if self.remote() {
            let name = printing["issuer_name"]
                .as_str()
                .unwrap_or_else(|| self.summary["profile"].as_str().unwrap_or_default());
            form.issuer(name);
        }
        self.items = items;
        self.draft = draft;
        self.stack.push(Screen::Form(form));
        Ok(())
    }

    pub(super) fn invoice_action(&mut self, key: char, detail: &Value) -> Result<(), String> {
        let id = read(detail, "id");
        if self.remote() {
            let state = detail["state"].as_str();
            match key {
                'l' => return self.query(&["invoice", "lookup", &id]),
                'k' if state == Some("rejected") && !id.is_empty() => {
                    let mut form = Form::new(Goal::Import, "");
                    form.source = id;
                    self.stack.push(Screen::Form(form));
                    return Ok(());
                }
                'k' => return Err("Solo podés corregir un rechazo explícito.".into()),
                'x' if matches!(state, Some("pending" | "conflict")) => {
                    if !self.connected() {
                        return self.access();
                    }
                    self.review(
                        "Conciliar con ARCA",
                        vec![
                            format!("Comprobante  ·  {id}"),
                            "Se consultará el original para actualizar su estado local.".into(),
                            "Esta operación nunca reenvía el comprobante.".into(),
                        ],
                        args(&["invoice", "reconcile", &id]),
                    );
                    return Ok(());
                }
                'x' => return Err("Solo se concilian pendientes o diferencias.".into()),
                _ if !matches!(state, Some("approved" | "observed")) => {
                    return Err("Verificá la autorización en ARCA antes de continuar.".into());
                }
                _ => {}
            }
        } else if matches!(key, 'l' | 'x' | 'k') {
            return Err("Las simulaciones no se consultan en ARCA.".into());
        }
        if key == 'p' {
            if id.is_empty() {
                return Err("Falta la referencia local para guardar el PDF.".into());
            }
            let mut form = Form::new(Goal::Pdf, "");
            form.prefill(&self.summary["printing"]);
            form.source = id;
            self.stack.push(Screen::Form(form));
            return Ok(());
        }
        self.begin(None, None, Some((&detail["invoice"], key)))
    }

    fn add_item(&mut self, index: Option<usize>) {
        let mut form = Form::new(Goal::Item, self.displayed_class());
        if let Some(row) = index.and_then(|i| self.items.get(i)) {
            form.prefill(row);
            form.item = index;
        } else if let Some(preset) = self.draft.get("template") {
            template(&mut form, preset);
        }
        if let Some(code) = self.draft["foreign"]["currency"]
            .as_str()
            .or_else(|| self.draft["export"]["currency"].as_str())
        {
            if let Some(field) = form
                .fields
                .iter_mut()
                .find(|field| field.name == "unit_price")
            {
                field.hint = "En la moneda del comprobante, sin IVA ni separadores de miles.";
            }
            form.source = format!("Concepto  ·  Precios en {code}");
        }
        self.stack.push(Screen::Form(form));
    }

    pub(super) fn show_items(&mut self) {
        self.stack
            .push(Screen::Table(Table::new(Kind::Items, Value::Null)));
        self.refresh_items();
        if self.items.is_empty() {
            self.add_item(None);
        }
    }

    fn currency_or_items(&mut self) {
        if let Some(code) = self.draft["foreign"]["currency"].as_str() {
            let mut form = Form::new(Goal::Foreign, "");
            form.source = format!("Cotización y pago  ·  {code}");
            self.stack.push(Screen::Form(form));
        } else {
            self.show_items();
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
        self.billable()?;
        let class = read(&self.summary, "class");
        match goal {
            Goal::Customer => {
                if self.draft.get("originals").is_none() {
                    let base = self.selected_base(&values)?;
                    let kind = if values["receipt"] == "1" {
                        receipt_type(base)
                    } else {
                        base
                    };
                    self.draft["voucher_type"] = kind.into();
                    self.draft["customer_name"] = values["customer_name"].take();
                    self.draft["document_type"] = if base == 1 {
                        80.into()
                    } else {
                        integer(&values, "document_type")?.into()
                    };
                    for key in ["document_number", "vat_status", "concept"] {
                        self.draft[key] = integer(&values, key)?.into();
                    }
                }
                if self.remote() {
                    self.draft["issuer_name"] = values["issuer_name"].take();
                } else {
                    self.draft["issuer_name"] = self.summary["printing"]
                        .get("issuer_name")
                        .unwrap_or(&self.summary["profile"])
                        .clone();
                }
                let defaults = &self.summary["printing"];
                let mut print = if defaults["issuer_name"] == self.draft["issuer_name"]
                    && defaults["details"].is_object()
                {
                    defaults["details"].clone()
                } else {
                    json!({})
                };
                if let Some(map) = print.as_object_mut() {
                    for key in ["customer_address", "payment_terms", "note"] {
                        if let Some(text) = values[key].as_str() {
                            map.remove(key);
                            if !text.is_empty() {
                                map.insert(key.into(), text.into());
                            }
                        } else if let Some(text) = self.draft["print"][key].as_str() {
                            map.insert(key.into(), text.into());
                        }
                    }
                    if defaults.is_object() || !map.is_empty() {
                        self.draft["print"] = print;
                    } else if let Some(obj) = self.draft.as_object_mut() {
                        obj.remove("print");
                    }
                }
                self.draft["point_of_sale"] = integer(&self.summary, "point_of_sale")?.into();
                self.draft["issue_date"] = values["issue_date"].take();
                if let Some(obj) = self.draft.as_object_mut() {
                    obj.remove("identification_not_required");
                }
                if let Some(currency) = values["currency"].as_str() {
                    let current = self.draft["foreign"]["currency"].as_str().unwrap_or("PES");
                    if !self.items.is_empty() && currency != current {
                        return Err("Los importes ya cargados corresponden a otra moneda. Iniciá un nuevo borrador.".into());
                    }
                    if currency == "PES" {
                        if let Some(obj) = self.draft.as_object_mut() {
                            obj.remove("foreign");
                        }
                    } else {
                        self.draft["foreign"] = json!({"currency":currency});
                    }
                }
                if self.draft["foreign"].is_object() && self.draft["document_type"] == 99 {
                    return Err("Identificá al receptor para facturar en moneda extranjera.".into());
                }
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
                    if self.summary["environment"] == "production"
                        && self.draft["document_type"] == 99
                    {
                        self.form(Goal::Identification);
                    } else {
                        self.currency_or_items();
                    }
                }
            }
            Goal::Identification => {
                if values["attest"] != "1" || self.draft["document_type"] != 99 {
                    return Err("Revisá la identificación del receptor.".into());
                }
                self.draft["identification_not_required"] = true.into();
                self.show_items();
            }
            Goal::Dates => {
                if self.draft["credit"].is_object() {
                    values["due"] = self.draft["credit"]["due"].clone();
                }
                self.draft["service"] = values;
                self.currency_or_items();
            }
            Goal::Foreign => {
                let closures = read(&values, "closures");
                self.draft["foreign"]["closures"] = json!(
                    closures
                        .split(',')
                        .filter(|s| !s.is_empty())
                        .collect::<Vec<_>>()
                );
                self.draft["foreign"]["rate"] = values["rate"].take();
                self.draft["foreign"]["same_currency"] = (values["same_currency"] == "1").into();
                self.show_items();
            }
            Goal::Item => {
                values["quantity"] = integer(&values, "quantity")?.into();
                if self.draft["export"].is_object() {
                    values["vat"] = "export".into();
                } else if class == "C" {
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

    fn next(&mut self, draft: &mut Value) -> Result<u64, String> {
        let kind = read(draft, "voucher_type");
        if self.remote() || draft["export"].is_object() {
            self.check_profile()?;
            let series = self.scoped(&args(&["invoice", "last", &kind]))?;
            if series["point_of_sale"] != self.draft["point_of_sale"]
                || series["voucher_type"] != self.draft["voucher_type"]
                || !series["next"].as_u64().is_some_and(|n| n > 0)
                || series["last"].as_u64().and_then(|n| n.checked_add(1)) != series["next"].as_u64()
            {
                return Err(
                    "ARCA no confirmó el siguiente número de esta serie. Revisá L → N.".into(),
                );
            }
            if draft["export"].is_object() {
                draft["export"]["id"] = series["last_export_id"]
                    .as_u64()
                    .and_then(|id| id.checked_add(1))
                    .ok_or(
                        "No se pudo calcular el identificador WSFEX. Verificá la serie con L → N.",
                    )?
                    .into();
            }
            return integer(&series, "next");
        }
        let numbers = &self.summary["next_numbers"];
        if numbers.is_object() {
            integer(numbers, &kind)
        } else if self.base_for(None)?.to_string() == kind {
            integer(&self.summary, "next_number")
        } else {
            Err("El perfil no indica la numeración de este tipo.".into())
        }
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
                self.billable()?;
                let mut draft = self.draft.clone();
                if let Some(obj) = draft.as_object_mut() {
                    obj.remove("template");
                }
                draft["lines"] = json!(self.items);
                draft["number"] = self.next(&mut draft)?.into();
                let mut command = args(&["invoice", "create-json", &draft.to_string()]);
                let preview = self.scoped(&command)?;
                let total = read(&preview, "total");
                if total.is_empty() {
                    return Err(
                        "El borrador no tiene un total confirmado. Revisá el detalle.".into(),
                    );
                }
                if self.remote() {
                    return self.review_issue(command, preview, draft);
                }
                let currency = preview["currency"].as_str().unwrap_or("PES").to_string();
                let mut review = preview;
                review["message"] =
                    "S guarda una simulación en este equipo. Sin validez fiscal.".into();
                review["invoice"] = draft;
                let lines = view::details(&review);
                command.push("--confirm".into());
                self.page(
                    &format!("Revisá el borrador  ·  {}", view::price(&currency, &total)),
                    lines,
                    super::Intent::Confirm(command),
                    review,
                );
            }
            _ => {}
        }
        Ok(())
    }
}
