//! Transient choices. Only accepting a row changes the underlying screen.
//! Action rows reuse the same key handling as the visible shortcuts.
use super::{
    App, Code, Intent, Kind, Page, Screen, form::Field, navigate, palette::normalize, printable,
    view,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Target {
    Field(&'static str),
    Key(Code),
}

#[derive(Clone, Copy)]
pub(super) struct Entry {
    pub label: &'static str,
    pub target: Target,
    pub current: bool,
}

impl Entry {
    fn action(key: Code, label: &'static str) -> Self {
        Self {
            target: Target::Key(key),
            label,
            current: false,
        }
    }

    pub fn hint(self) -> String {
        match self.target {
            Target::Key(Code::Char(c)) => c.to_ascii_uppercase().to_string(),
            Target::Key(Code::End) => "Fin".into(),
            Target::Field(id) if id.len() <= 12 && !id.eq_ignore_ascii_case(self.label) => {
                id.into()
            }
            _ => String::new(),
        }
    }
}

impl Page {
    pub(super) fn actions(&self, app: &App<'_>, viewport: (usize, usize)) -> Vec<Entry> {
        use Code::{Char, End};
        let action = Entry::action;
        let invoice = &self.source["invoice"];
        let mut items = Vec::new();
        match &self.intent {
            Intent::Confirm(command) => {
                let label = match (
                    command.first().map(String::as_str),
                    command.get(1).map(String::as_str),
                ) {
                    (Some("init"), Some("--demo")) => "Crear perfil de práctica",
                    (Some("profiles"), Some("use")) => "Cambiar de perfil",
                    (Some("login"), _) => "Vincular con WSAA",
                    (_, Some("reconcile")) => "Conciliar con ARCA",
                    (_, Some("batch-json")) => "Simular lote",
                    (_, Some("remove")) => "Confirmar baja",
                    _ if invoice.is_object() => "Simular",
                    _ => "Guardar",
                };
                items.push(action(Char('s'), label));
            }
            Intent::Issue(_) if self.offset < view::max_scroll(self, viewport) => {
                items.push(action(End, "Ir al final de la revisión"));
            }
            Intent::Issue(_) => items.push(action(Char('e'), "Confirmar envío")),
            Intent::Record(kind) => {
                items.push(action(Char('f'), "Facturar"));
                items.push(action(Char('e'), "Editar"));
                if *kind == Kind::Contacts {
                    items.push(action(Char('h'), "Historial"));
                }
                items.push(action(Char('b'), "Quitar del perfil"));
            }
            Intent::Access => {
                items.push(action(Char('v'), "Vincular certificado"));
                items.push(action(Char('r'), "Actualizar inicio"));
            }
            Intent::Invoice | Intent::Saved if invoice.is_object() => {
                let remote = app.remote();
                match self.source["state"].as_str() {
                    Some("pending" | "conflict") if remote => {
                        items.push(action(Char('x'), "Conciliar"))
                    }
                    Some("rejected") if remote => {
                        items.push(action(Char('k'), "Corregir con JSON"))
                    }
                    state if !remote || matches!(state, Some("approved" | "observed")) => {
                        if self.source["id"].as_str().is_some_and(|s| !s.is_empty()) {
                            items.push(action(Char('p'), "Guardar PDF"));
                        }
                        if app.reusable_type(invoice, 'r').is_ok() {
                            items.push(action(Char('r'), "Repetir"));
                        }
                        if app.reusable_type(invoice, 'n').is_ok() {
                            items.push(action(Char('n'), "Nota de crédito"));
                            items.push(action(Char('d'), "Nota de débito"));
                        }
                    }
                    _ => {}
                }
                if remote {
                    items.push(action(Char('l'), "Consultar ARCA"));
                }
            }
            Intent::Saved if app.remote() => {
                if app.connected() {
                    items.push(action(Char('l'), "Consultas ARCA"));
                    items.push(action(Char('f'), "Facturar"));
                } else {
                    items.push(action(Char('v'), "Vincular WSAA"));
                }
                items.push(action(Char('h'), "Guía de homologación"));
            }
            _ => return items,
        }
        if matches!(self.intent, Intent::Issue(_) | Intent::Confirm(_)) && invoice.is_object() {
            if !app.remote() || self.offset >= view::max_scroll(self, viewport) {
                items.push(action(
                    Char('g'),
                    if app.remote() {
                        "Enviar y guardar PDF"
                    } else {
                        "Simular y guardar PDF"
                    },
                ));
            }
            items.push(action(Char('p'), "Vista PDF"));
            items.push(action(Char('j'), "Borrador JSON"));
        }
        if items.len() == 1 && matches!(self.intent, Intent::Confirm(_)) {
            items.push(action(Code::Esc, "Volver sin confirmar"));
        }
        items
    }
}

pub(super) struct Picker {
    pub title: &'static str,
    pub selected: usize,
    pub query: String,
    entries: Vec<Entry>,
    pub searchable: bool,
}

impl Picker {
    pub fn field(field: &Field) -> Self {
        let entries: Vec<_> = field
            .options()
            .iter()
            .map(|&(id, label)| Entry {
                target: Target::Field(id),
                label,
                current: field.value == id,
            })
            .collect();
        let selected = entries
            .iter()
            .position(|row| row.current)
            .unwrap_or_default();
        Self {
            title: field.label,
            entries,
            selected,
            query: String::new(),
            searchable: true,
        }
    }

    pub fn actions(entries: Vec<Entry>) -> Self {
        Self {
            title: "Acciones",
            entries,
            selected: 0,
            query: String::new(),
            searchable: false,
        }
    }

    fn reset_focus(&mut self) {
        self.selected = if self.query.trim().is_empty() {
            self.entries
                .iter()
                .position(|row| row.current)
                .unwrap_or_default()
        } else {
            0
        };
    }

    pub fn filter(&mut self, text: &str) -> Result<(), String> {
        if !self.searchable {
            return Err("Elegí una acción con las flechas o su atajo.".into());
        }
        if self.query.len() + text.len() > 64 || !text.chars().all(printable) {
            return Err("Usá una sola línea corta para buscar.".into());
        }
        if self.query.is_empty() {
            self.query.push_str(text.trim_start());
        } else {
            self.query.push_str(text);
        }
        self.reset_focus();
        Ok(())
    }

    pub fn rows(&self) -> Vec<Entry> {
        let query = normalize(self.query.trim()).replace(',', ".");
        if query.is_empty() {
            return self.entries.clone();
        }
        let mut rows: Vec<_> = self
            .entries
            .iter()
            .copied()
            .filter(|row| {
                let Target::Field(id) = row.target else {
                    return false;
                };
                normalize(id).starts_with(&query)
                    || normalize(row.label).replace(',', ".").contains(&query)
            })
            .collect();
        // Exact codes win even when a different option contains those digits.
        rows.sort_by_key(
            |row| !matches!(row.target, Target::Field(id) if id.eq_ignore_ascii_case(&query)),
        );
        rows
    }
}

impl App<'_> {
    pub(super) fn picker_key(&mut self, key: Code, step: usize) -> Result<(), String> {
        let Some(picker) = self.picker.as_mut() else {
            return Ok(());
        };
        let rows = picker.rows();
        let key = match key {
            Code::Left => Code::Up,
            Code::Right => Code::Down,
            Code::Char(c) if !picker.searchable => Code::Char(c.to_ascii_lowercase()),
            _ => key,
        };
        // Fin on an unfinished review refers to the document below the menu.
        let review_end =
            key == Code::End && rows.iter().any(|row| row.target == Target::Key(Code::End));
        if !review_end && navigate(key, &mut picker.selected, rows.len(), step) {
            return Ok(());
        }
        let target = match key {
            Code::Esc => {
                self.picker = None;
                return Ok(());
            }
            Code::Backspace | Code::Delete if picker.searchable => {
                if key == Code::Delete {
                    picker.query.clear();
                } else {
                    picker.query.pop();
                }
                picker.reset_focus();
                return Ok(());
            }
            Code::Char(c) if picker.searchable => return picker.filter(&c.to_string()),
            Code::Enter => {
                rows.get(picker.selected)
                    .ok_or("Sin coincidencias. Cambiá el filtro.")?
                    .target
            }
            _ if rows.iter().any(|row| row.target == Target::Key(key)) => Target::Key(key),
            _ => return Ok(()),
        };
        self.picker = None;
        match target {
            Target::Field(id) => {
                if let Some(Screen::Form(form)) = self.stack.last_mut() {
                    form.edit_current(|field| field.insert(id))?;
                    if form.focus + 1 < form.fields.len() {
                        form.focus += 1;
                    }
                }
                Ok(())
            }
            // Holding Enter must never write, reconcile or authorize a voucher.
            Target::Key(Code::Char('s')) if key == Code::Enter => {
                self.notice = "Presioná S para confirmar o Esc para volver.".into();
                Ok(())
            }
            Target::Key(shortcut) => self.key(shortcut, step),
        }
    }
}
