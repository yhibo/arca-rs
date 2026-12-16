//! Interactive workspace. Only the in-process controller touches the filesystem
//! or ARCA. The console never executes shell commands or accepts passwords.
mod billing;
mod form;
mod issuer;
mod palette;
mod picker;
mod special;
mod submission;
mod terminal;
#[cfg(test)]
mod tests;
mod view;

use crossterm::event::KeyCode as Code;
use form::{Form, Goal};
use issuer::Hub;
use picker::Picker;
use serde_json::{Value, json};
use submission::Approval;

type Response = Result<Value, String>;
type Dispatch<'a> = dyn FnMut(&[String]) -> Response + 'a;

pub(crate) fn run(mut dispatch: impl FnMut(&[String]) -> Response) -> Result<(), String> {
    terminal::run(&mut dispatch)
}

fn printable(ch: char) -> bool {
    !ch.is_control()
        && !matches!(ch,'\u{061c}'|'\u{200b}'..='\u{200f}'|'\u{2028}'..='\u{202e}'|'\u{2060}'..='\u{206f}'|'\u{feff}')
}

fn read(data: &Value, key: &str) -> String {
    match &data[key] {
        Value::String(v) => v.clone(),
        Value::Number(v) => v.to_string(),
        Value::Bool(true) => "Sí".into(),
        Value::Bool(false) => "No".into(),
        _ => String::new(),
    }
}

fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| (*v).to_owned()).collect()
}

fn rows(data: &Value) -> &[Value] {
    data["rows"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Profiles,
    Contacts,
    Templates,
    Invoices,
    Batch,
    Events,
    Services,
    Points,
    Activities,
    Recent,
    Health,
    Categories,
    PickContact,
    PickTemplate,
    Items,
}

impl Kind {
    fn title(self) -> &'static str {
        match self {
            Self::Profiles => "Perfiles",
            Self::Contacts => "Agenda",
            Self::Templates => "Plantillas",
            Self::Invoices => "Comprobantes",
            Self::Batch => "Lote  /  Resultados",
            Self::Events => "Actividad",
            Self::Services => "Servicios",
            Self::Points => "ARCA  /  Puntos de venta",
            Self::Recent => "ARCA  /  Últimos comprobantes",
            Self::Categories => "Monotributo  /  Categorías",
            Self::Health => "ARCA  /  Estado de servicios",
            Self::Activities => "ARCA  /  Actividades",
            Self::PickContact => "Elegí un receptor",
            Self::PickTemplate => "Elegí una plantilla",
            Self::Items => "Comprobante  /  Conceptos",
        }
    }
}

struct Table {
    kind: Kind,
    data: Value,
    selected: usize,
    visible: Vec<usize>,
    query: String,
    searching: bool,
}

impl Table {
    fn new(kind: Kind, data: Value) -> Self {
        let visible = (0..rows(&data).len()).collect();
        Self {
            kind,
            data,
            visible,
            selected: 0,
            query: String::new(),
            searching: false,
        }
    }
    fn row(&self) -> Option<&Value> {
        rows(&self.data).get(*self.visible.get(self.selected)?)
    }
    fn filter(&mut self) {
        let q = palette::normalize(self.query.trim());
        self.visible = rows(&self.data)
            .iter()
            .enumerate()
            .filter_map(|(i, row)| {
                (q.is_empty()
                    || view::columns(self.kind, row).iter().any(|(key, _)| {
                        palette::normalize(&read(row, key)).contains(&q)
                            || palette::normalize(&view::display(row, key)).contains(&q)
                    }))
                .then_some(i)
            })
            .collect();
        self.selected = 0;
    }
}

enum Intent {
    Help,
    Detail,
    Record(Kind),
    Saved,
    Invoice,
    Access,
    Issue(Approval),
    Confirm(Vec<String>),
}

struct Page {
    title: String,
    lines: Vec<String>,
    wrapped: std::cell::RefCell<view::WrappedLines>,
    offset: usize,
    intent: Intent,
    source: Value,
}

enum Screen {
    Home(usize),
    Palette(palette::Palette),
    Hub(Hub, usize),
    Table(Table),
    Form(Form),
    Page(Page),
}

struct App<'a> {
    dispatch: &'a mut Dispatch<'a>,
    summary: Value,
    stack: Vec<Screen>,
    picker: Option<Picker>,
    notice: String,
    draft: Value,
    items: Vec<Value>,
    viewport: (usize, usize),
}

#[derive(Clone, Copy)]
struct Menu {
    key: char,
    title: &'static str,
    hint: &'static str,
}

const START: &[Menu] = &[
    Menu {
        key: 'n',
        title: "Configurar producción",
        hint: "Crear el perfil de tu emisor",
    },
    Menu {
        key: 'h',
        title: "Guía de homologación",
        hint: "Practicar con ARCA paso a paso",
    },
    Menu {
        key: 'd',
        title: "Probar sin conexión",
        hint: "Simular con datos ficticios",
    },
    Menu {
        key: 's',
        title: "Explorar servicios",
        hint: "Buscar en el catálogo local",
    },
    Menu {
        key: 'm',
        title: "Monotributo",
        hint: "Categorías y simulador local",
    },
    Menu {
        key: '?',
        title: "Guía rápida",
        hint: "Teclado, envíos y consultas",
    },
];

const MENU: &[Menu] = &[
    Menu {
        key: 'f',
        title: "Facturar",
        hint: "Nueva factura o recibo",
    },
    Menu {
        key: 'c',
        title: "Comprobantes",
        hint: "Consultar, repetir o hacer notas",
    },
    Menu {
        key: 'a',
        title: "Agenda",
        hint: "Clientes y condición de IVA",
    },
    Menu {
        key: 't',
        title: "Otras facturas",
        hint: "Exportación E y crédito MiPyME",
    },
    Menu {
        key: 'o',
        title: "Procesar lote",
        hint: "Revisar comprobantes desde JSON",
    },
    Menu {
        key: 'j',
        title: "Importar factura JSON",
        hint: "Revisar E, MiPyME y otras series",
    },
    Menu {
        key: 'l',
        title: "Consultas ARCA",
        hint: "Puntos, actividades y numeración",
    },
    Menu {
        key: 'p',
        title: "Plantillas",
        hint: "Conceptos y precios",
    },
    Menu {
        key: 'e',
        title: "Exportar",
        hint: "Archivos CSV y JSON",
    },
    Menu {
        key: 'v',
        title: "Actividad",
        hint: "Historial de acciones",
    },
    Menu {
        key: 's',
        title: "Servicios",
        hint: "Catálogo del SDK",
    },
    Menu {
        key: 'g',
        title: "Configuración",
        hint: "Crear o cambiar de perfil",
    },
    Menu {
        key: 'h',
        title: "Guía de homologación",
        hint: "Del primer ensayo a producción",
    },
    Menu {
        key: 'm',
        title: "Monotributo",
        hint: "Categorías y simulador local",
    },
    Menu {
        key: '?',
        title: "Guía rápida",
        hint: "Teclado, envíos y consultas",
    },
];

fn navigate(key: Code, pos: &mut usize, length: usize, page: usize) -> bool {
    let last = length.saturating_sub(1);
    *pos = match key {
        Code::Up | Code::BackTab => pos.saturating_sub(1),
        Code::Down | Code::Tab => pos.saturating_add(1).min(last),
        Code::PageUp => pos.saturating_sub(page),
        Code::PageDown => pos.saturating_add(page).min(last),
        Code::Home => 0,
        Code::End => last,
        _ => return false,
    };
    true
}

impl<'a> App<'a> {
    fn start(dispatch: &'a mut Dispatch<'a>) -> Result<Self, String> {
        let summary = dispatch(&args(&["summary"]))?;
        Ok(Self {
            dispatch,
            summary,
            stack: vec![Screen::Home(0)],
            picker: None,
            notice: String::new(),
            draft: Value::Null,
            items: vec![],
            viewport: (80, 24),
        })
    }

    fn current(&self) -> &Screen {
        self.stack.last().expect("home stays on stack")
    }

    fn menu(&self) -> &'static [Menu] {
        if read(&self.summary, "profile").is_empty() {
            START
        } else {
            MENU
        }
    }

    fn form(&mut self, goal: Goal) {
        let mut form = Form::new(goal, &read(&self.summary, "class"));
        let preferences = &self.summary["printing"];
        if goal == Goal::Printing {
            form.prefill(preferences);
            form.prefill(&preferences["details"]);
        } else if matches!(goal, Goal::Proof | Goal::IssuePdf | Goal::SimulatePdf) {
            form.prefill(preferences);
        }
        self.stack.push(Screen::Form(form));
    }

    fn page(&mut self, title: &str, lines: Vec<String>, intent: Intent, source: Value) {
        self.stack.push(Screen::Page(Page {
            title: title.into(),
            lines,
            wrapped: Default::default(),
            offset: 0,
            intent,
            source,
        }));
    }

    fn review(&mut self, title: &str, lines: Vec<String>, action: Vec<String>) {
        self.page(title, lines, Intent::Confirm(action), Value::Null);
    }

    fn list(&mut self, kind: Kind) -> Result<(), String> {
        let command = match kind {
            Kind::Profiles => &["profiles", "list"][..],
            Kind::Contacts | Kind::PickContact => &["contacts", "list"],
            Kind::Templates | Kind::PickTemplate => &["templates", "list"],
            Kind::Invoices => &["invoice", "list"],
            Kind::Events => &["events"],
            Kind::Points => &["points", "list"],
            Kind::Activities => &["activities", "list"],
            Kind::Health => &["health", "--all"],
            Kind::Categories => &["monotributo", "categories"],
            Kind::Services | Kind::Items | Kind::Recent | Kind::Batch => {
                return Err("Seleccioná primero un origen.".into());
            }
        };
        let mut data = self.scoped(&args(command))?;
        if kind == Kind::PickContact
            && let Screen::Form(form) = self.current()
            && let Some(entries) = data["rows"].as_array_mut()
        {
            entries.retain(|entry| billing::compatible(form, entry).is_ok());
        }
        self.stack.push(Screen::Table(Table::new(kind, data)));
        Ok(())
    }

    fn home(&mut self) {
        self.stack.truncate(1);
        self.items.clear();
        self.draft = Value::Null;
        if let Some(Screen::Home(pos)) = self.stack.first_mut() {
            *pos = 0;
        }
    }

    fn help(&mut self) {
        self.page(
            "Guía rápida",
            view::GUIDE.iter().map(|s| (*s).into()).collect(),
            Intent::Help,
            Value::Null,
        );
    }

    fn open(&mut self, key: char) -> Result<(), String> {
        match key {
            'd' => self.review(
                "Empezar con datos ficticios",
                args(&[
                    "Se creará un perfil de práctica en este equipo.",
                    "Podés cambiar de perfil desde Configuración.",
                    "Los comprobantes de prueba no tienen validez fiscal.",
                ]),
                args(&["init", "--demo"]),
            ),
            'n' => self.form(Goal::Setup),
            'h' => self.hub(Hub::Tutorial),
            'l' => self.hub(Hub::Queries),
            'm' => self.list(Kind::Categories)?,
            't' => self.hub(Hub::Special),
            'o' => self.form(Goal::Batch),
            'j' => self.form(Goal::Import),
            'r' => self.reload()?,
            'b' => self.form(Goal::Backup),
            'f' => self.begin(None, None, None)?,
            'c' => self.list(Kind::Invoices)?,
            'a' => self.list(Kind::Contacts)?,
            'p' => self.list(Kind::Templates)?,
            'e' => self.form(Goal::Export),
            'v' => self.list(Kind::Events)?,
            'g' => self.list(Kind::Profiles)?,
            's' => self.form(Goal::Services),
            '?' => self.help(),
            _ => {}
        }
        Ok(())
    }

    fn back(&mut self) {
        if self.stack.len() > 1 {
            self.stack.pop();
        }
        if matches!(self.current(),Screen::Table(t) if t.kind==Kind::Items) {
            self.refresh_items();
        }
        if matches!(self.current(), Screen::Home(_)) {
            self.items.clear();
            self.draft = Value::Null;
        }
    }

    fn check_profile(&mut self) -> Result<(), String> {
        let latest = (self.dispatch)(&args(&["summary"]))?;
        let fields = [
            "profile",
            "environment",
            "issuer",
            "point_of_sale",
            "class",
            "credentials_configured",
            "printing",
            "next_numbers",
            "next_number",
        ];
        if fields.iter().any(|k| latest[*k] != self.summary[*k]) {
            self.summary = latest;
            self.home();
            return Err(
                "Cambió el perfil o la numeración. Revisá el estado antes de continuar.".into(),
            );
        }
        Ok(())
    }

    fn save(&mut self, action: &[String]) -> Result<(), String> {
        self.check_profile()?;
        let saved = if action.first().is_some_and(|a| a == "profiles")
            && action.get(1).is_some_and(|a| a == "edit-print")
        {
            let mut pinned = args(&["--profile", &read(&self.summary, "profile")]);
            pinned.extend_from_slice(action);
            (self.dispatch)(&pinned)?
        } else if matches!(
            action.first().map(String::as_str),
            Some("init" | "profiles")
        ) {
            (self.dispatch)(action)?
        } else {
            self.scoped(action)?
        };
        self.home();
        let refreshed = (self.dispatch)(&args(&["summary"]));
        let batch = action.get(1).is_some_and(|op| op == "batch-json");
        let changed = refreshed.as_ref().ok().is_none_or(|latest| {
            ["profile", "issuer", "environment", "point_of_sale", "class"]
                .iter()
                .any(|key| latest[*key] != self.summary[*key])
        });
        if batch && !changed && !rows(&saved).is_empty() {
            self.summary = refreshed?;
            let mut table = Table::new(Kind::Batch, saved);
            table.selected = rows(&table.data)
                .iter()
                .position(|row| {
                    !matches!(
                        row["state"].as_str(),
                        Some("approved" | "observed" | "simulated")
                    )
                })
                .unwrap_or(0);
            self.stack.push(Screen::Table(table));
            return Ok(());
        }
        let mut lines = view::details(&saved);
        let mut intent = Intent::Saved;
        if (saved["invoice"].is_object() || batch) && changed {
            intent = Intent::Detail;
            lines.insert(
                0,
                format!(
                    "Guardado en {}. El perfil activo cambió. Volvé a elegir el original desde G.",
                    read(&self.summary, "profile")
                ),
            );
        }
        match refreshed {
            Ok(latest) => self.summary = latest,
            Err(_) => lines
                .push("El cambio se guardó. Volvé a abrir la consola antes de continuar.".into()),
        }
        if self.remote()
            && !action.get(1).is_some_and(|a| a == "edit-print")
            && matches!(
                action.first().map(String::as_str),
                Some("init" | "profiles" | "promote")
            )
        {
            lines.push(if self.connected() {
                "L abre las consultas de ARCA. F prepara un comprobante.".into()
            } else {
                "Vinculá las credenciales del ambiente con V. H abre el recorrido de prueba.".into()
            });
        }
        let title = read(&saved, "title");
        self.page(
            if title.is_empty() { "Listo" } else { &title },
            lines,
            intent,
            saved,
        );
        Ok(())
    }

    fn invoice_detail(&mut self, row: &Value) -> Response {
        let mut detail = self.scoped(&args(&["invoice", "get", &read(row, "id")]))?;
        if detail.get("id").is_none() {
            detail["id"] = row["id"].clone();
        }
        Ok(detail)
    }

    fn choose(&mut self, kind: Kind, row: Value) -> Result<(), String> {
        match kind {
            Kind::Profiles => {
                let alias = read(&row, "alias");
                self.review(
                    "Cambiar de perfil",
                    view::details(&row),
                    args(&["profiles", "use", &alias]),
                );
            }
            Kind::Categories => {
                let data = self.scoped(&args(&["monotributo", "categories", &read(&row, "id")]))?;
                self.page(
                    &read(&data, "title"),
                    view::details(&data),
                    Intent::Detail,
                    data,
                );
            }
            Kind::Batch if row["state"] == "not_attempted" => {
                let lines=vec![
                    format!("Referencia  ·  {}",read(&row,"id")),
                    "El lote se detuvo antes de esta fila. Revisá la numeración y los resultados antes de preparar otro lote.".into()
                ];
                self.page("Sin enviar", lines, Intent::Detail, row);
            }
            Kind::Batch | Kind::Invoices => {
                let detail = match self.invoice_detail(&row) {
                    Ok(detail) => detail,
                    Err(error) if kind == Kind::Batch && row["state"] == "check_journal" => {
                        let lines=vec![
                            format!("Referencia  ·  {}",read(&row,"id")),
                            error,
                            "No reenvíes el lote. Consultá el comprobante en ARCA con L → C y verificá el historial del perfil antes de continuar.".into(),
                        ];
                        self.page("Verificá el registro", lines, Intent::Detail, row);
                        return Ok(());
                    }
                    Err(error) => return Err(error),
                };
                self.page(
                    "Detalle del comprobante",
                    view::details(&detail),
                    Intent::Invoice,
                    detail,
                );
            }
            Kind::PickContact | Kind::PickTemplate => {
                self.back();
                if let Some(Screen::Form(form)) = self.stack.last_mut() {
                    if kind == Kind::PickContact {
                        billing::contact(form, &row, &self.summary["printing"]["details"])?;
                    } else {
                        billing::template(form, &row);
                    }
                }
            }
            Kind::Contacts | Kind::Templates => {
                self.page(kind.title(), view::details(&row), Intent::Record(kind), row);
            }
            _ => self.page(kind.title(), view::details(&row), Intent::Detail, row),
        }
        Ok(())
    }

    fn submit(
        &mut self,
        goal: Goal,
        values: Value,
        source: String,
        index: Option<usize>,
        lines: Vec<String>,
    ) -> Result<(), String> {
        let v = |key| read(&values, key);
        let command = match goal {
            Goal::Setup => args(&[
                "init",
                "--profile",
                &v("alias"),
                "--issuer",
                &v("issuer"),
                "--point",
                &v("point"),
                "--class",
                &v("class"),
                "--env",
                &v("environment"),
            ]),
            Goal::Promote => {
                let mut review = vec![
                    "Se creará un perfil independiente de producción.".into(),
                    format!(
                        "Emisor  ·  {}   Clase {}",
                        view::masked(&read(&self.summary, "issuer")),
                        read(&self.summary, "class")
                    ),
                    "Las credenciales, contactos y comprobantes de prueba quedan en homologación."
                        .into(),
                ];
                review.extend(lines);
                self.review(
                    "Pasar a PRODUCCIÓN",
                    review,
                    args(&["promote", "--profile", &v("alias"), "--point", &v("point")]),
                );
                return Ok(());
            }
            Goal::Access => {
                let mut review = vec![
                    format!("Perfil  ·  {}", read(&self.summary, "profile")),
                    "Se pedirá un ticket a WSAA para el servicio elegido.".into(),
                    "El perfil guardará las rutas. Conservá los archivos en un directorio privado."
                        .into(),
                ];
                review.extend(lines);
                let mut command = args(&[
                    "login",
                    "--cert",
                    &v("cert"),
                    "--key",
                    &v("key"),
                    "--service",
                    &v("service"),
                ]);
                if values["encrypted"] == "1" {
                    command.push("--encrypted".into());
                    review.push(
                        "Antes de cada operación remota se pedirá la contraseña sin mostrarla."
                            .into(),
                    );
                }
                self.review("Vincular certificado y clave", review, command);
                return Ok(());
            }
            Goal::Batch => return self.import_batch(&v("path")),
            Goal::IssuePdf | Goal::SimulatePdf => return self.attach_pdf(&v("path"), &v("paper")),
            Goal::ExportInvoice(_) | Goal::Credit | Goal::Adjustment => {
                return self.submit_special(goal, values);
            }
            Goal::Import => return self.import(&v("path"), &source),
            Goal::Simulate => {
                let mut action = args(&["monotributo", "simulate", &v("activity"), &v("income")]);
                for (key, option) in [
                    ("area", "--area"),
                    ("energy", "--energy"),
                    ("rent", "--rent"),
                    ("unit_price", "--unit-price"),
                ] {
                    if !v(key).is_empty() {
                        action.extend(args(&[option, &v(key)]));
                    }
                }
                let data = self.scoped(&action)?;
                self.page(
                    &read(&data, "title"),
                    view::details(&data),
                    Intent::Detail,
                    data,
                );
                return Ok(());
            }
            Goal::Backup => args(&["backup", &v("path")]),
            Goal::Series | Goal::Lookup | Goal::Rate | Goal::Recent => {
                return self.read_form(goal, &values);
            }
            Goal::Printing => {
                let mut details = values.clone();
                if let Some(map) = details.as_object_mut() {
                    map.retain(|key, value| key != "issuer_name" && key != "paper" && value != "");
                }
                let data =
                    json!({"issuer_name":v("issuer_name"),"paper":v("paper"),"details":details});
                args(&["profiles", "edit-print", &data.to_string()])
            }
            Goal::Draft | Goal::Proof => {
                self.check_profile()?;
                let [.., Screen::Page(page), Screen::Form(_)] = self.stack.as_slice() else {
                    return Err("Revisá el borrador antes de guardarlo.".into());
                };
                let invoice = page.source["invoice"]
                    .as_object()
                    .ok_or("Falta el borrador.")?;
                let mut action = args(&["invoice", "create-json", &json!(invoice).to_string()]);
                if goal == Goal::Draft {
                    action.extend(args(&["--save-draft", &v("path")]));
                } else {
                    action.extend(args(&["--preview-pdf", &v("path"), "--paper", &v("paper")]));
                }
                self.scoped(&action)?;
                self.back();
                self.notice = if goal == Goal::Proof {
                    view::PDF_SAVED
                } else {
                    view::JSON_SAVED
                }
                .into();
                return Ok(());
            }
            Goal::ExportContact => args(&[
                "contacts",
                if source.is_empty() {
                    "add-export"
                } else {
                    "update-export"
                },
                if source.is_empty() {
                    values["alias"].as_str().unwrap_or_default()
                } else {
                    &source
                },
                &v("destination"),
                &v("customer_id"),
                "--name",
                &v("customer_name"),
                "--address",
                &v("address"),
            ]),
            Goal::Contact => {
                let mut action = args(&[
                    "contacts",
                    if source.is_empty() { "add" } else { "update" },
                    &if source.is_empty() {
                        v("alias")
                    } else {
                        source.clone()
                    },
                    &v("document_number"),
                    &v("vat_status"),
                    "--document-type",
                    &v("document_type"),
                ]);
                for key in ["name", "address", "email", "payment_terms", "note"] {
                    let option = key.replace('_', "-");
                    if !v(key).is_empty() {
                        action.extend([format!("--{option}"), v(key)]);
                    } else if !source.is_empty() {
                        action.push(format!("--clear-{option}"));
                    }
                }
                action
            }
            Goal::Template => args(&[
                "templates",
                if source.is_empty() { "add" } else { "update" },
                &if source.is_empty() {
                    v("alias")
                } else {
                    source.clone()
                },
                &v("description"),
                &v("unit_price"),
            ]),
            Goal::Pdf => args(&[
                "invoice",
                "pdf",
                &source,
                "--output",
                &v("path"),
                "--paper",
                &v("paper"),
            ]),
            Goal::Export => args(&["export", &v("format"), &v("path")]),
            Goal::Services => {
                let result = (self.dispatch)(&args(&["services", &v("query")]))?;
                self.stack
                    .push(Screen::Table(Table::new(Kind::Services, result)));
                return Ok(());
            }
            Goal::Customer | Goal::Foreign | Goal::Dates | Goal::Item | Goal::Identification => {
                return self.submit_invoice(goal, values, index);
            }
        };
        let mut lines = lines;
        if matches!(goal, Goal::Contact | Goal::ExportContact | Goal::Template)
            && !source.is_empty()
        {
            lines.insert(0, format!("Nombre  ·  {source}"));
        }
        if goal == Goal::Printing {
            lines.insert(
                0,
                format!("Perfil activo  ·  {}", read(&self.summary, "profile")),
            );
            lines.push("Reemplaza las preferencias. Los datos ya impresos se conservan.".into());
        }
        if goal == Goal::Backup {
            lines.push("Incluye todos los perfiles y su historial. Guardá el archivo en una carpeta privada.".into());
        }
        if goal == Goal::Pdf {
            lines.insert(0, format!("Comprobante  ·  {source}"));
        }
        let title = match goal {
            Goal::Setup if values["environment"] == "production" => "Crear perfil  /  PRODUCCIÓN",
            Goal::Setup => "Crear perfil",
            _ => "Revisá antes de guardar",
        };
        self.review(title, lines, command);
        Ok(())
    }

    fn paste(&mut self, paste: &str) -> Result<(), String> {
        if let Some(picker) = &mut self.picker {
            self.notice.clear();
            return picker.filter(paste);
        }
        if self.approving() {
            self.approve_key(Code::Delete)?;
            return Err("Escribí el código a mano para confirmar el envío.".into());
        }
        match self.stack.last_mut() {
            Some(Screen::Palette(p)) => p.filter(paste),
            Some(Screen::Form(f)) => f.edit_current(|field| field.insert(paste)),
            Some(Screen::Table(t))
                if t.searching
                    && paste.len() + t.query.len() <= 128
                    && paste.chars().all(printable) =>
            {
                t.query.push_str(paste);
                t.filter();
                Ok(())
            }
            _ => Err("Pegá texto en un campo editable.".into()),
        }
    }

    fn key(&mut self, key: Code, page: usize) -> Result<(), String> {
        self.notice.clear();
        if self.picker.is_some() && key != Code::F(1) {
            return self.picker_key(key, page);
        }
        if key == Code::F(1) {
            self.picker = None;
            if matches!(
                self.current(),
                Screen::Page(Page {
                    intent: Intent::Help,
                    ..
                })
            ) {
                self.back();
            } else {
                self.help();
            }
            return Ok(());
        }
        if self.approving() {
            return self.approve_key(key);
        }
        if let Some(Screen::Table(t)) = self.stack.last_mut()
            && (t.searching || key == Code::Esc && !t.query.is_empty())
        {
            if navigate(key, &mut t.selected, t.visible.len(), page) {
                return Ok(());
            }
            match key {
                Code::Esc | Code::Delete => {
                    t.searching = key != Code::Esc;
                    t.query.clear();
                    t.filter();
                }
                Code::Enter => t.searching = false,
                Code::Backspace => {
                    t.query.pop();
                    t.filter();
                }
                Code::Char(c) if printable(c) && t.query.len() + c.len_utf8() <= 128 => {
                    t.query.push(c);
                    t.filter();
                }
                _ => {}
            }
            return Ok(());
        }
        if key == Code::Esc {
            self.back();
            return Ok(());
        }
        if key == Code::Enter
            && let Screen::Page(p) = self.current()
        {
            let actions = p.actions(self, self.viewport);
            if !actions.is_empty() {
                self.picker = Some(Picker::actions(actions));
                return Ok(());
            }
        }
        let menu = self.menu();
        let shortcut = match key {
            Code::Char(c) => c.to_ascii_lowercase(),
            _ => '\0',
        };
        match self.stack.last_mut().expect("home stays on stack") {
            Screen::Palette(_) => return self.palette_key(key, page),
            Screen::Home(_) if shortcut == '/' => {
                self.stack
                    .push(Screen::Palette(palette::Palette::default()));
            }
            Screen::Home(index) => {
                if navigate(key, index, menu.len(), page) {
                    return Ok(());
                }
                let target = if key == Code::Enter {
                    menu[*index].key
                } else {
                    shortcut
                };
                if menu.iter().any(|m| m.key == target) || target == 'r' {
                    self.open(target)?;
                }
            }
            Screen::Hub(hub, index) => {
                let area = *hub;
                let entries = area.entries();
                if navigate(key, index, entries.len(), page) {
                    return Ok(());
                }
                let target = if key == Code::Enter {
                    entries[*index].key
                } else {
                    shortcut
                };
                self.select_hub(area, target)?;
            }
            Screen::Form(form) => {
                let goal = form.goal;
                let field = &form.fields[form.focus];
                if field.is_choice() && matches!(key, Code::Enter | Code::Char(_)) {
                    let mut picker = Picker::field(field);
                    if let Code::Char(ch) = key {
                        picker.filter(&ch.to_string())?;
                    }
                    self.picker = Some(picker);
                    return Ok(());
                }
                match key {
                    Code::F(2) if form.can_pick_contact() => self.list(Kind::PickContact)?,
                    Code::F(3) if goal == Goal::Item => self.list(Kind::PickTemplate)?,
                    Code::Up | Code::BackTab => form.focus = form.focus.saturating_sub(1),
                    Code::Enter | Code::Tab | Code::Down if form.focus + 1 < form.fields.len() => {
                        form.fields[form.focus].validate()?;
                        form.focus += 1;
                    }
                    Code::Enter | Code::F(5) => {
                        let values = form.values()?;
                        let details = form
                            .fields
                            .iter()
                            .map(|f| format!("{}  ·  {}", f.label, f.review()))
                            .collect();
                        let source = form.source.clone();
                        let index = form.item;
                        self.submit(goal, values, source, index, details)?;
                    }
                    _ => form.edit_current(|field| field.edit(key))?,
                }
            }
            Screen::Table(t) => {
                if navigate(key, &mut t.selected, t.visible.len(), page) {
                    return Ok(());
                }
                let kind = t.kind;
                let index = t.selected;
                let row = t.row().cloned();
                if shortcut == '/' && kind != Kind::Items {
                    t.searching = true;
                    return Ok(());
                }
                if kind == Kind::Items {
                    return self.basket_key(key, index);
                }
                if key == Code::Enter && row.is_none() {
                    if !t.query.is_empty() {
                        t.query.clear();
                        t.filter();
                    } else {
                        match kind {
                            Kind::Profiles => self.form(Goal::Setup),
                            Kind::Contacts => self.form(Goal::Contact),
                            Kind::Templates => self.form(Goal::Template),
                            Kind::Invoices => self.begin(None, None, None)?,
                            _ => self.back(),
                        }
                    }
                    return Ok(());
                }
                match (kind, shortcut) {
                    (Kind::Categories, 's') => self.form(Goal::Simulate),
                    (Kind::Categories, 'c') => self.current_category()?,
                    (Kind::Profiles, 'n') => self.form(Goal::Setup),
                    (Kind::Profiles, 'p') => self.form(Goal::Printing),
                    (Kind::Profiles, 'v') => self.access()?,
                    (Kind::Profiles, 'b') => self.open('b')?,
                    (Kind::Contacts, 'n') => self.form(Goal::Contact),
                    (Kind::Contacts, 'x') => self.form(Goal::ExportContact),
                    (Kind::Templates, 'n') => self.form(Goal::Template),
                    (Kind::Contacts | Kind::Templates, 'e' | 'b' | 'f') | (Kind::Contacts, 'h') => {
                        self.record(kind, shortcut, row.ok_or("Elegí una fila.")?)?;
                    }
                    (Kind::Invoices, 'f') => self.begin(None, None, None)?,
                    (Kind::Invoices, 'r' | 'p') => {
                        let selected = row.ok_or("Elegí un comprobante.")?;
                        let detail = self.invoice_detail(&selected)?;
                        self.invoice_action(shortcut, &detail)?;
                    }
                    _ if key == Code::Enter => {
                        self.choose(kind, row.ok_or("No hay filas para abrir.")?)?;
                    }
                    _ => {}
                }
            }
            Screen::Page(p) => {
                let limit = view::max_scroll(p, self.viewport);
                p.offset = p.offset.min(limit);
                if navigate(key, &mut p.offset, limit + 1, page) {
                    return Ok(());
                }
                match &mut p.intent {
                    Intent::Issue(_) | Intent::Confirm(_)
                        if p.source["invoice"].is_object() && matches!(shortcut, 'j' | 'p') =>
                    {
                        self.form(if shortcut == 'j' {
                            Goal::Draft
                        } else {
                            Goal::Proof
                        });
                    }
                    Intent::Issue(_) | Intent::Confirm(_)
                        if p.source["invoice"].is_object() && shortcut == 'g' =>
                    {
                        if matches!(p.intent, Intent::Issue(_)) && p.offset < limit {
                            return Err(
                                "Revisá el detalle hasta el final antes de enviar. Usá Fin.".into(),
                            );
                        }
                        let remote = matches!(p.intent, Intent::Issue(_));
                        self.form(if remote {
                            Goal::IssuePdf
                        } else {
                            Goal::SimulatePdf
                        });
                    }
                    Intent::Confirm(action) if shortcut == 's' => {
                        let command = action.clone();
                        self.save(&command)?;
                    }
                    Intent::Issue(approval) if shortcut == 'e' => {
                        if p.offset < limit {
                            return Err(
                                "Revisá el detalle hasta el final antes de enviar. Usá Fin.".into(),
                            );
                        }
                        approval.begin();
                    }
                    Intent::Record(kind) if matches!(shortcut, 'e' | 'b' | 'f' | 'h') => {
                        let kind = *kind;
                        let row = p.source.clone();
                        self.record(kind, shortcut, row)?;
                    }
                    Intent::Access if shortcut == 'v' => self.form(Goal::Access),
                    Intent::Access if shortcut == 'r' => self.reload()?,
                    Intent::Saved if shortcut == 'h' => self.hub(Hub::Tutorial),
                    Intent::Saved if shortcut == 'v' => self.access()?,
                    Intent::Saved if shortcut == 'f' => self.open('f')?,
                    Intent::Saved if shortcut == 'l' && !p.source["invoice"].is_object() => {
                        self.hub(Hub::Queries)
                    }
                    Intent::Invoice | Intent::Saved
                        if p.source["invoice"].is_object()
                            && matches!(shortcut, 'r' | 'n' | 'd' | 'p' | 'x' | 'l' | 'k') =>
                    {
                        let data = p.source.clone();
                        self.invoice_action(shortcut, &data)?;
                    }
                    Intent::Saved if key == Code::Enter => self.home(),
                    Intent::Help | Intent::Detail | Intent::Invoice if key == Code::Enter => {
                        self.back()
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }
}
