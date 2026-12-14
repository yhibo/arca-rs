//! Render a bounded character-cell viewport, also used in line-reader mode.
use super::{App, Form, Goal, Intent, Kind, Page, Screen, Table, Value, printable, read, rows};
use unicode_width::UnicodeWidthStr;

pub(super) const GUIDE: &[&str] = &[
    "La consola guarda comprobantes de práctica en tu equipo. No tienen validez fiscal.",
    "",
    "PRIMEROS PASOS",
    "1. Probá con datos ficticios o creá un perfil de simulación.",
    "2. En Facturar, elegí el tipo y completá el receptor. F2 abre tu agenda.",
    "3. Ingresá el precio unitario neto o usá F3 para elegir una plantilla.",
    "4. Agregá conceptos y revisá el total. Solo S guarda el borrador revisado.",
    "5. Desde Comprobantes podés ver el detalle, descargar un PDF o hacer una nota.",
    "",
    "TECLADO",
    "F1 abre o cierra esta guía. Esc vuelve al paso anterior. Ctrl+C sale.",
    "En una lista, / filtra. Enter abre la fila. Inicio y Fin saltan a los extremos.",
    "En formularios, Tab avanza y Mayús+Tab vuelve. Las flechas cambian opciones.",
    "Al escribir reemplazás el valor sugerido. Usá ← o → para editarlo sin reemplazarlo.",
    "F5 revisa todos los campos. Ctrl+U limpia el campo activo.",
    "Para lectura lineal, configurá ARCA_CONSOLE=plain antes de abrir arca.",
    "",
    "OTROS COMPROBANTES",
    "Para ver el formato JSON de exportación o crédito electrónico, ejecutá por separado",
    "arca invoice example E",
    "arca invoice example FCE",
    "Prepará el borrador local con arca invoice create factura.json.",
    "",
    "HOMOLOGACIÓN",
    "La consola no transmite a ARCA. Los permisos y certificados se gestionan por separado.",
    "arca init --profile ALIAS --issuer-file emisor.txt --point 1 --class C --env homologation",
    "arca login --help",
    "Nunca pegues claves, contraseñas ni certificados en esta consola.",
];

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Tone {
    #[default]
    Normal,
    Brand,
    Focus,
    Section,
    Warning,
}

#[derive(Default, PartialEq, Eq)]
pub(super) struct Line {
    pub text: String,
    pub tone: Tone,
}

pub(super) struct Frame {
    pub lines: Vec<Line>,
    pub cursor: Option<(usize, usize)>,
    width: usize,
    height: usize,
    left: usize,
}

fn safe(s: &str) -> String {
    s.chars()
        .map(|c| if printable(c) { c } else { ' ' })
        .collect()
}

fn clip(s: &str, w: usize) -> String {
    if w == 0 {
        return String::new();
    }
    if s.width() <= w {
        return s.to_owned();
    }
    let mut len = 0;
    let mut end = 0;
    for (i, ch) in s.char_indices() {
        len += unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0);
        if len >= w {
            break;
        }
        end = i + ch.len_utf8();
    }
    format!("{}…", &s[..end])
}

fn pad(s: &str, w: usize) -> String {
    let clipped = clip(s, w);
    let space = w.saturating_sub(clipped.width());
    format!("{clipped}{}", " ".repeat(space))
}

fn align(a: &str, b: &str, w: usize) -> String {
    if b.width() + 4 >= w {
        return clip(a, w);
    }
    format!("{}{b}", pad(a, w - b.width()))
}

fn wrap(s: &str, width: usize) -> Vec<String> {
    let mut current = String::new();
    let mut lines = vec![];
    for c in safe(s).chars() {
        if current.width() + unicode_width::UnicodeWidthChar::width(c).unwrap_or(0) > width {
            lines.push(std::mem::take(&mut current));
        }
        current.push(c);
    }
    lines.push(current);
    lines
}

fn masked(s: &str) -> String {
    if s.len() > 4 && s.bytes().all(|b| b.is_ascii_digit()) {
        format!("••••{}", &s[s.len() - 4..])
    } else {
        s.to_owned()
    }
}

fn display(row: &Value, key: &str) -> String {
    let s = read(row, key);
    match key {
        "doc" | "issuer" | "document_number" => masked(&s),
        "issue_date" if s.len() == 8 && s.bytes().all(|b| b.is_ascii_digit()) => {
            format!("{}/{}/{}", &s[6..], &s[4..6], &s[..4])
        }
        "voucher_type" => match s.as_str() {
            "1" => "Factura A",
            "6" => "Factura B",
            "11" => "Factura C",
            "2" => "Débito A",
            "7" => "Débito B",
            "12" => "Débito C",
            "3" => "Crédito A",
            "8" => "Crédito B",
            "13" => "Crédito C",
            "4" => "Recibo A",
            "9" => "Recibo B",
            "15" => "Recibo C",
            "19" => "Factura E",
            "201" => "FCE A",
            "206" => "FCE B",
            "211" => "FCE C",
            _ => &s,
        }
        .into(),
        "vat" if s == "class_c" => "Clase C".into(),
        "environment" if s == "sandbox" => "Simulación".into(),
        "timestamp" => s
            .parse::<i64>()
            .ok()
            .and_then(|stamp| time::OffsetDateTime::from_unix_timestamp(stamp).ok())
            .and_then(|dt| dt.checked_to_offset(time::macros::offset!(-3)))
            .and_then(|dt| {
                dt.format(time::macros::format_description!(
                    "[day]/[month]/[year] [hour]:[minute]"
                ))
                .ok()
            })
            .unwrap_or_else(|| safe(&s)),
        "state" | "result" => match s.as_str() {
            "simulated" => "Simulado".into(),
            "approved" => "Aprobado".into(),
            "observed" => "Observado".into(),
            "rejected" => "Rechazado".into(),
            "conflict" => "Diferencia".into(),
            "pending" => "Pendiente".into(),
            "draft" => "Borrador".into(),
            "local" => "Local".into(),
            "add" => "Alta".into(),
            "removed" => "Baja".into(),
            "update" => "Cambio".into(),
            _ => safe(&s),
        },
        _ => safe(&s),
    }
}

type Column = (&'static str, &'static str);
const COMMON: &[Column] = &[
    ("alias", "Nombre"),
    ("customer_name", "Receptor"),
    ("service", "Servicio"),
    ("name", "Nombre"),
    ("operation", "Operación"),
    ("action", "Acción"),
    ("event", "Acción"),
    ("description", "Descripción"),
    ("concept", "Concepto"),
    ("date", "Fecha"),
    ("at", "Fecha"),
    ("timestamp", "Fecha"),
    ("time", "Hora"),
    ("status", "Estado"),
    ("state", "Estado"),
    ("result", "Resultado"),
    ("access", "Acceso"),
    ("methods", "Métodos"),
    ("label", "Etiqueta"),
    ("feature", "Feature"),
    ("protocol", "Protocolo"),
    ("operations", "Métodos"),
    ("named_operations", "Métodos"),
    ("group", "Grupo"),
    ("message", "Detalle"),
    ("profile", "Perfil"),
    ("id", "Referencia"),
    ("quantity", "Cantidad"),
    ("unit_price", "Precio"),
    ("vat", "IVA"),
    ("total", "Total"),
    ("currency", "Moneda"),
    ("path", "Archivo"),
    ("output", "Archivo"),
    ("environment", "Ambiente"),
    ("point_of_sale", "Punto de venta"),
    ("class", "Clase"),
    ("issuer", "Emisor"),
    ("number", "Número"),
    ("voucher_type", "Comprobante"),
    ("issue_date", "Fecha"),
    ("doc", "Documento"),
    ("amount", "Importe"),
    ("count", "Cantidad"),
];

pub(super) fn columns(kind: Kind, row: &Value) -> Vec<Column> {
    let preferred: &[Column] = match kind {
        Kind::Contacts | Kind::PickContact => {
            &[("alias", "Nombre"), ("doc", "Documento"), ("vat", "IVA")]
        }
        Kind::Templates | Kind::PickTemplate => &[
            ("alias", "Plantilla"),
            ("concept", "Concepto"),
            ("amount", "Precio"),
        ],
        Kind::Profiles => &[
            ("alias", "Perfil"),
            ("class", "Clase"),
            ("point_of_sale", "Punto"),
            ("environment", "Ambiente"),
            ("issuer", "CUIT"),
        ],
        Kind::Invoices => &[
            ("customer_name", "Receptor"),
            ("total", "Total"),
            ("voucher_type", "Tipo"),
            ("number", "Nro."),
            ("issue_date", "Fecha"),
            ("id", "Ref."),
        ],
        Kind::Events => &[
            ("timestamp", "Fecha"),
            ("action", "Acción"),
            ("result", "Resultado"),
        ],
        Kind::Services => &[
            ("service", "Servicio"),
            ("description", "Descripción"),
            ("feature", "Feature"),
            ("methods", "Métodos"),
            ("access", "Acceso"),
        ],
        Kind::Items => &[
            ("description", "Descripción"),
            ("quantity", "Cant."),
            ("unit_price", "Precio"),
            ("vat", "IVA"),
        ],
    };
    let valid = |cols: &[Column]| {
        cols.iter()
            .copied()
            .filter(|(key, _)| !read(row, key).is_empty())
            .collect::<Vec<_>>()
    };
    let cols = valid(preferred);
    if cols.is_empty() { valid(COMMON) } else { cols }
}

fn summary(row: &Value) -> String {
    columns(Kind::Invoices, row)
        .into_iter()
        .map(|(k, _)| display(row, k))
        .collect::<Vec<_>>()
        .join("  ·  ")
}

pub(super) fn invoice(data: &Value) -> Vec<String> {
    let mut result = vec![
        format!(
            "{}   {}-{}   ·   {}",
            display(data, "voucher_type"),
            read(data, "point_of_sale"),
            read(data, "number"),
            display(data, "issue_date")
        ),
        format!(
            "Receptor  ·  {}   {}   IVA {}",
            read(data, "customer_name"),
            display(data, "document_number"),
            read(data, "vat_status")
        ),
    ];
    if let Some(o) = data["originals"].as_array().and_then(|o| o.first()) {
        result.push(format!(
            "Origen  ·  {}   {}-{}   {}",
            display(o, "voucher_type"),
            read(o, "point_of_sale"),
            read(o, "number"),
            display(o, "issue_date")
        ));
    }
    let s = &data["service"];
    if s.is_object() {
        result.push(format!(
            "Servicio  ·  {} a {}   Vence {}",
            read(s, "start"),
            read(s, "end"),
            read(s, "due")
        ));
    }
    if let Some(lines) = data["lines"].as_array() {
        result.push(String::new());
        for (n, line) in lines.iter().enumerate() {
            result.push(format!(
                "{}. {}   ·   {} × $ {}   ·   {}",
                n + 1,
                read(line, "description"),
                read(line, "quantity"),
                read(line, "unit_price"),
                display(line, "vat")
            ));
        }
    }
    result
}

pub(super) fn details(data: &Value) -> Vec<String> {
    let mut lines = vec![];
    if data["invoice"].is_object() {
        lines.extend(invoice(&data["invoice"]));
    }
    for (key, label) in COMMON {
        if data["invoice"].is_object()
            && matches!(
                *key,
                "customer_name" | "voucher_type" | "point_of_sale" | "number" | "issue_date"
            )
        {
            continue;
        }
        let s = display(data, key);
        if !s.is_empty() {
            lines.push(format!("{label}  ·  {s}"));
        }
    }
    if !data["invoice"].is_object() {
        for row in rows(data) {
            let row = summary(row);
            if !row.is_empty() {
                lines.push(row);
            }
        }
    }
    if lines.is_empty() {
        lines.push("Sin más datos para mostrar.".into());
    }
    lines
}

fn window(pos: usize, count: usize, size: usize) -> usize {
    pos.saturating_sub(size / 2).min(count.saturating_sub(size))
}

impl Frame {
    fn line(&mut self, tone: Tone, text: impl AsRef<str>) {
        let body = clip(&safe(text.as_ref()), self.width);
        self.lines.push(Line {
            text: format!("{}{body}", " ".repeat(self.left)),
            tone,
        });
    }
    fn space(&mut self) {
        self.lines.push(Line::default());
    }
    fn room(&self) -> usize {
        self.height.saturating_sub(self.lines.len() + 3)
    }
    fn selected(&mut self, focus: bool, text: &str) {
        let sign = if focus { "› " } else { "  " };
        let tone = if focus { Tone::Focus } else { Tone::Normal };
        self.line(tone, format!("{sign}{}", pad(text, self.width - 2)));
    }

    fn menu(&mut self, app: &App<'_>, pos: usize) -> String {
        let menu = app.menu();
        let s = &app.summary;
        let first = read(s, "profile").is_empty();
        let counts = if first {
            "Elegí cómo empezar. Usá datos de prueba.".into()
        } else {
            let count = |key: &str, label: &str| {
                let n = s[key].as_u64().unwrap_or(0);
                let suffix = if n == 1 { "" } else { "s" };
                format!("{n} {label}{suffix}")
            };
            format!(
                "{}    {}    {}",
                count("invoice_count", "comprobante"),
                count("contact_count", "cliente"),
                count("template_count", "plantilla")
            )
        };
        self.line(
            Tone::Section,
            if first {
                "Te damos la bienvenida"
            } else {
                "Inicio"
            },
        );
        self.line(Tone::Normal, counts);
        if self.room() > menu.len() {
            self.space();
        }
        let start = window(pos, menu.len(), self.room());
        let wide = self.width >= 84;
        let nav = if wide { 29 } else { self.width };
        let recent = rows(s);
        for (i, item) in menu.iter().enumerate().skip(start).take(self.room()) {
            let title = format!("[{}]  {}", item.key.to_ascii_uppercase(), item.title);
            let hint = if wide {
                let text = if i == 0 {
                    "EN ESTE EQUIPO".to_owned()
                } else if i == 1 {
                    menu[pos].hint.into()
                } else if i == 3 && !recent.is_empty() {
                    "ÚLTIMOS COMPROBANTES".into()
                } else if i >= 4 {
                    recent.get(i - 4).map(summary).unwrap_or_default()
                } else {
                    String::new()
                };
                format!("{}   │   {text}", pad(&title, nav))
            } else if self.width > 65 {
                format!("{}  {}", pad(&title, 27), item.hint)
            } else {
                title
            };
            self.selected(i == pos, &hint);
        }
        "↑↓ Elegir   Enter Abrir   F1 Ayuda   Q Salir".into()
    }

    fn form(&mut self, form: &Form) -> String {
        let f = &form.fields[form.focus];
        let step = format!("{} / {}", form.focus + 1, form.fields.len());
        let title = if form.source.is_empty() || form.goal == Goal::Pdf {
            form.goal.title()
        } else {
            &form.source
        };
        self.line(Tone::Section, align(title, &step, self.width));
        let room = self.room().saturating_sub(1);
        let start = window(form.focus, form.fields.len(), room);
        let label = (self.width / 3).min(22);
        for (i, field) in form.fields.iter().enumerate().skip(start).take(room) {
            let mut value = field.display();
            let active = i == form.focus;
            if field.is_choice() {
                value = format!("‹ {value} ›");
            } else if active {
                let w = self.width - label - 6;
                let before = &field.value[..field.cursor];
                let offset = before.width().saturating_sub(w);
                let mut chars = before.chars();
                let mut removed = 0;
                while removed < offset {
                    let Some(c) = chars.next() else { break };
                    removed += unicode_width::UnicodeWidthChar::width(c).unwrap_or(0);
                }
                value = format!("{}{}", chars.as_str(), &field.value[field.cursor..]);
                self.cursor = Some((
                    self.left + label + 4 + chars.as_str().width(),
                    self.lines.len(),
                ));
            } else if value.is_empty() {
                value = "—".into();
            }
            self.selected(active, &format!("{}  {value}", pad(field.label, label)));
        }
        if self.room() > 1 {
            self.space();
        }
        self.line(Tone::Brand, f.hint);
        match form.goal {
            Goal::Customer if form.source.is_empty() => {
                "Enter Sigue  F2 Agenda  F5 Revisar  Esc Atrás"
            }
            Goal::Item => "Enter Sigue  F3 Plantilla  F5 Agregar  Esc Atrás",
            _ => "Enter Sigue  ↑↓ Campo  F5 Revisar  Esc Atrás",
        }
        .into()
    }

    fn table(&mut self, t: &Table) -> String {
        let count = t.visible.len();
        let index = if count == 0 { 0 } else { t.selected + 1 };
        self.line(
            Tone::Section,
            align(t.kind.title(), &format!("{index} / {count}"), self.width),
        );
        if t.searching || !t.query.is_empty() {
            self.line(
                Tone::Brand,
                format!(
                    "Filtrar  /  {}{}",
                    t.query,
                    if t.searching { "_" } else { "" }
                ),
            );
        }
        if let Some(row) = t.row() {
            let mut cols = columns(t.kind, row);
            cols.truncate(((self.width - 4) / 14).clamp(2, 6));
            let count_cols = cols.len().max(1);
            let unit = (self.width - 2) / (count_cols + 1);
            let show = |data: Option<&Value>| {
                cols.iter()
                    .enumerate()
                    .map(|(i, (key, label))| {
                        let s = data.map_or_else(|| label.to_string(), |r| display(r, key));
                        pad(&s, if i == 0 { unit * 2 - 1 } else { unit - 1 })
                    })
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            self.line(Tone::Brand, format!("  {}", show(None)));
            let start = window(t.selected, count, self.room());
            for (i, &row) in t.visible.iter().enumerate().skip(start).take(self.room()) {
                self.selected(i == t.selected, &show(rows(&t.data).get(row)));
            }
        } else {
            self.space();
            self.line(
                Tone::Normal,
                if !t.query.is_empty() {
                    "Sin coincidencias. Probá otro filtro."
                } else {
                    match t.kind {
                        Kind::Contacts | Kind::Templates | Kind::Profiles => {
                            "Sin registros. Presioná N para crear uno."
                        }
                        Kind::Items => "Agregá el primer concepto con A.",
                        Kind::Invoices => "Todavía no hay comprobantes. F para empezar.",
                        Kind::PickContact | Kind::PickTemplate => {
                            "Lista vacía. Volvé con Esc para completar a mano."
                        }
                        _ => "No hay resultados para mostrar.",
                    }
                },
            );
        }
        if t.searching {
            return "Enter Aplicar   Esc Limpiar".into();
        }
        match t.kind {
            Kind::Profiles => "Enter Cambiar   N Nuevo   / Filtrar   Esc Atrás",
            Kind::Templates | Kind::Contacts => {
                "N Agregar   F Facturar   Enter Ver   / Filtrar   Esc Atrás"
            }
            Kind::Items => "Enter Revisar   A Agregar   E Editar   B Quitar   Esc Atrás",
            Kind::Invoices => "Enter Ver   F Facturar   / Filtrar   Esc Atrás",
            Kind::PickContact | Kind::PickTemplate => "Enter Elegir   / Filtrar   Esc Atrás",
            _ => "Enter Detalle   / Filtrar   Esc Atrás",
        }
        .into()
    }

    fn page(&mut self, p: &Page) -> String {
        let lines = p
            .lines
            .iter()
            .flat_map(|s| wrap(s, self.width))
            .collect::<Vec<_>>();
        let visible = self.room().saturating_sub(1);
        let start = p.offset.min(lines.len().saturating_sub(visible));
        let title = if lines.len() > visible {
            align(
                &p.title,
                &format!("{}–{} / {}", start + 1, start + visible, lines.len()),
                self.width,
            )
        } else {
            p.title.clone()
        };
        self.line(Tone::Section, title);
        for line in lines.iter().skip(start).take(self.room()) {
            self.line(Tone::Normal, line);
        }
        match p.intent {
            Intent::Confirm(_) => "S Guardar   Esc Corregir   ↑↓ Desplazar",
            Intent::Invoice => "P PDF   R Repetir   N Crédito   D Débito   Esc Atrás",
            Intent::Saved => "Enter Inicio   ↑↓ Desplazar",
            _ => "Esc Volver   ↑↓ Desplazar   Inicio / Fin",
        }
        .into()
    }
}

pub(super) fn max_scroll(p: &Page, (w, h): (usize, usize)) -> usize {
    let width = w.saturating_sub(3).clamp(32, 112);
    p.lines
        .iter()
        .map(|s| wrap(s, width).len())
        .sum::<usize>()
        .saturating_sub(h.min(60).saturating_sub(6))
}

pub(super) fn render(app: &App<'_>, cols: usize, height: usize) -> Frame {
    let width = cols.saturating_sub(3).min(112);
    let left = cols.saturating_sub(width) / 2;
    let mut frame = Frame {
        width,
        height: height.min(60),
        left,
        lines: vec![],
        cursor: None,
    };
    if width < 32 || height < 11 {
        frame.line(
            Tone::Warning,
            "Ampliá la terminal a 35 × 11. Ctrl+C para salir.",
        );
        return frame;
    }
    let s = &app.summary;
    let env = match s["environment"].as_str() {
        Some("sandbox") => "SIMULACIÓN",
        Some("homologation") => "HOMOLOGACIÓN",
        _ => "LOCAL",
    };
    let profile = read(s, "profile");
    let identification = if profile.is_empty() {
        "arca  /  consola".into()
    } else {
        format!(
            "arca  /  {profile}  ·  {}  ·  PV {}",
            read(s, "class"),
            read(s, "point_of_sale")
        )
    };
    frame.line(Tone::Brand, align(&identification, env, width));
    frame.line(Tone::Brand, "─".repeat(width));
    let footer = match app.current() {
        Screen::Home(pos) => frame.menu(app, *pos),
        Screen::Table(table) => frame.table(table),
        Screen::Page(page) => frame.page(page),
        Screen::Form(form) => frame.form(form),
    };
    while frame.room() > 0 {
        frame.space();
    }
    if app.notice.is_empty() {
        frame.line(Tone::Brand, "─".repeat(width));
    } else {
        frame.line(Tone::Warning, format!("! {}", app.notice));
    }
    frame.line(Tone::Section, footer);
    if !app.notice.is_empty() && app.notice.width() + 2 > width {
        let note = wrap(&app.notice, width - 2);
        if let Some(next) = note.get(1) {
            frame.line(Tone::Warning, next);
        }
    } else if !profile.is_empty() {
        frame.line(
            Tone::Normal,
            if env == "SIMULACIÓN" {
                "Solo en este equipo · Sin validez fiscal"
            } else {
                "Consultas locales · Sin envíos a ARCA"
            },
        );
    }
    frame
}
