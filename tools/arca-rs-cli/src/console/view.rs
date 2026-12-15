//! Render a bounded character-cell viewport, also used in line-reader mode.
use super::{
    App, Approval, Form, Goal, Hub, Intent, Kind, Page, Screen, Table, Value, printable, read, rows,
};
use unicode_width::UnicodeWidthStr;

pub(super) const GUIDE: &[&str] = &[
    "PRODUCCIÓN",
    "Creá un perfil con N al empezar o con G → N desde Inicio.",
    "Vinculá el certificado desde L → V. L → I revisa el acceso, el punto de venta y la serie. R actualiza el resumen local.",
    "H abre la guía opcional de homologación. D al empezar crea un ejemplo sin conexión.",
    "",
    "FACTURAR",
    "F prepara un comprobante. F2 elige un receptor y F3 una plantilla.",
    "En Conceptos, A agrega, E edita y B quita. Enter revisa el total. En perfiles de ARCA también consulta el siguiente número.",
    "En simulación, S guarda en este equipo. En los otros ambientes revisá hasta el final y pulsá E. Escribí el código y pulsá Enter solo si querés enviar.",
    "En C, abrí el comprobante. P guarda un PDF. Si quedó pendiente o en conflicto, X concilia con ARCA. Evitá reenviar.",
    "",
    "TECLADO",
    "F1 abre o cierra esta guía. Esc vuelve. Ctrl+C sale.",
    "En listas, / filtra, Enter abre, Inicio y Fin van a los extremos. En la agenda y las plantillas, E edita y B quita.",
    "En formularios, Tab avanza y Mayús+Tab vuelve. Las flechas cambian opciones.",
    "Al escribir reemplazás el valor sugerido. Usá ← o → para editarlo. Ctrl+U limpia el campo activo. F5 valida el paso completo.",
    "Para lectura lineal, configurá ARCA_CONSOLE=plain antes de abrir arca.",
    "",
    "MÁS OPCIONES",
    "G → B guarda un respaldo privado de todos los perfiles.",
    "M abre la tabla local de monotributo. S simula una categoría. Con credenciales, C consulta en ARCA la categoría del emisor activo.",
    "J abre un comprobante JSON. Antes de importar, verificá la serie con L → N.",
    "Para exportación o crédito electrónico consultá arca invoice example E y arca invoice example FCE en otra terminal.",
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
    format!("{} {b}", pad(a, w - b.width() - 1))
}

fn wrap(s: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    let mut used = 0;
    let width = width.max(1);
    for word in safe(s).split_inclusive(' ') {
        if used > 0 && used + word.trim_end().width() > width {
            lines.push(current.trim_end().to_owned());
            current.clear();
            used = 0;
        }
        for ch in word.chars() {
            let cells = unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0);
            if used + cells > width {
                if ch == ' ' {
                    continue;
                }
                lines.push(std::mem::take(&mut current));
                used = 0;
            }
            current.push(ch);
            used += cells;
        }
    }
    lines.push(current);
    lines
}

pub(super) fn masked(s: &str) -> String {
    if s.len() > 4 && s.bytes().all(|b| b.is_ascii_digit()) {
        format!("••••{}", &s[s.len() - 4..])
    } else {
        s.to_owned()
    }
}

pub(super) fn display(row: &Value, key: &str) -> String {
    let s = read(row, key);
    match key {
        "doc" | "issuer" | "document_number" => masked(&s),
        "issue_date" | "closed" | "expires" | "date"
            if s.len() == 8 && s.bytes().all(|b| b.is_ascii_digit()) =>
        {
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
            "20" => "Débito E",
            "21" => "Crédito E",
            "202" => "Débito FCE A",
            "203" => "Crédito FCE A",
            "207" => "Débito FCE B",
            "208" => "Crédito FCE B",
            "212" => "Débito FCE C",
            "213" => "Crédito FCE C",
            "201" => "FCE A",
            "206" => "FCE B",
            "211" => "FCE C",
            _ => &s,
        }
        .into(),
        "vat" if s == "class_c" => "Clase C".into(),
        "environment" if s == "sandbox" => "Simulación".into(),
        "environment" if s == "homologation" => "Homologación".into(),
        "environment" if s == "production" => "PRODUCCIÓN".into(),
        "status" if s == "no_results" => "Sin resultados".into(),
        "status" if s == "unconfirmed" => "Sin confirmar".into(),
        "status" if s == "ok" => "Correcto".into(),
        "status" if s == "error" => "Error".into(),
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
    ("alias", "Alias"),
    ("name", "Razón social"),
    ("address", "Domicilio"),
    ("email", "Correo"),
    ("queried_at", "Consultado"),
    ("category", "Categoría de referencia"),
    ("partial", "Estimación parcial"),
    ("monthly_reference", "Cuota mensual de referencia"),
    ("income_margin", "Margen de ingresos"),
    ("max_income", "Ingresos anuales hasta"),
    ("services", "Cuota por servicios"),
    ("goods", "Cuota por venta de bienes"),
    ("max_area_m2", "Superficie máxima en m²"),
    ("max_energy_kwh", "Consumo máximo en kWh"),
    ("max_rent", "Alquiler anual máximo"),
    ("max_unit_price", "Precio unitario máximo"),
    ("services_tax", "Impuesto por servicios"),
    ("goods_tax", "Impuesto por bienes"),
    ("sipa", "SIPA"),
    ("health", "Obra social"),
    ("effective_from", "Desde"),
    ("review_by", "Revisar antes de"),
    ("source", "Fuente"),
    ("check", "Verificación"),
    ("app", "Aplicación"),
    ("database", "Base de datos"),
    ("auth", "Autenticación"),
    ("ready", "Listo para operar"),
    ("authenticated", "Autenticación"),
    ("first_name", "Nombre"),
    ("last_name", "Apellido"),
    ("point", "Punto de venta"),
    ("type", "Tipo"),
    ("blocked", "Bloqueado"),
    ("closed", "Baja"),
    ("order", "Orden"),
    ("rate", "Cotización"),
    ("last", "Último autorizado"),
    ("next", "Siguiente"),
    ("reused", "Registro existente"),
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
        Kind::Contacts | Kind::PickContact => &[
            ("alias", "Alias"),
            ("doc", "Documento"),
            ("vat", "IVA"),
            ("name", "Razón social"),
            ("email", "Correo"),
            ("address", "Domicilio"),
        ],
        Kind::Templates | Kind::PickTemplate => &[
            ("alias", "Plantilla"),
            ("concept", "Concepto"),
            ("amount", "Precio"),
        ],
        Kind::Points => &[
            ("point", "Punto"),
            ("type", "Emisión"),
            ("blocked", "Bloqueado"),
            ("closed", "Baja"),
        ],
        Kind::Activities => &[
            ("description", "Actividad"),
            ("id", "Código"),
            ("order", "Orden"),
        ],
        Kind::Categories => &[
            ("max_income", "Tope anual"),
            ("id", "Categoría"),
            ("services", "Servicios"),
            ("goods", "Bienes"),
        ],
        Kind::Health => &[
            ("service", "Servicio"),
            ("status", "Estado"),
            ("app", "App"),
            ("database", "Datos"),
            ("auth", "Acceso"),
        ],
        Kind::Recent => &[
            ("source", "Origen"),
            ("number", "Número"),
            ("total", "Total"),
            ("currency", "Moneda"),
            ("issue_date", "Fecha"),
            ("state", "Estado"),
        ],
        Kind::Profiles => &[
            ("alias", "Perfil"),
            ("environment", "Ambiente"),
            ("class", "Clase"),
            ("point_of_sale", "Punto"),
            ("issuer", "CUIT"),
        ],
        Kind::Invoices => &[
            ("customer_name", "Receptor"),
            ("total", "Total"),
            ("state", "Estado"),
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
    let export = &data["export"];
    let mut result = vec![
        format!(
            "{}   {}-{}   ·   {}",
            display(data, "voucher_type"),
            read(data, "point_of_sale"),
            read(data, "number"),
            display(data, "issue_date")
        ),
        if export.is_object() {
            format!(
                "Receptor  ·  {}   ID {}",
                read(data, "customer_name"),
                masked(&read(export, "customer_id"))
            )
        } else {
            format!(
                "Receptor  ·  {}   {}   IVA {}",
                read(data, "customer_name"),
                display(data, "document_number"),
                read(data, "vat_status")
            )
        },
    ];
    for (key, label) in [
        ("issuer_address", "Domicilio del emisor"),
        ("issuer_vat", "IVA del emisor"),
        ("gross_income", "Ingresos Brutos"),
        ("activity_start", "Inicio de actividades"),
        ("customer_address", "Domicilio del receptor"),
        ("payment_terms", "Condición de venta"),
        ("note", "Nota al pie"),
    ] {
        if let Some(text) = data["print"][key].as_str() {
            result.push(format!("{label}  ·  {text}"));
        }
    }
    let foreign = &data["foreign"];
    if foreign.is_object() {
        let payment = if foreign["same_currency"] == true {
            "misma moneda"
        } else {
            "otra moneda"
        };
        result.push(format!(
            "Moneda  ·  {} a {} PES   ·   Pago en {payment}",
            read(foreign, "currency"),
            read(foreign, "rate")
        ));
        let days = foreign["closures"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>();
        result.push(if days.is_empty() {
            "Sin cierres cambiarios adicionales.".into()
        } else {
            format!("Cierres cambiarios  ·  {}", days.join(", "))
        });
    }
    if data["identification_not_required"] == true {
        result.push("Consumidor final  ·  Confirmaste que no corresponde identificarlo.".into());
    }
    let credit = &data["credit"];
    if credit.is_object() {
        result.push(format!(
            "MiPyME  ·  CBU {}  ·  Canal {}  ·  Vence {}",
            masked(&read(credit, "cbu")),
            read(credit, "channel"),
            read(credit, "due")
        ));
        result.push(format!(
            "Titular verificado  ·  {}    Sin remitos  ·  {}",
            read(credit, "owner_verified"),
            read(credit, "no_delivery_notes")
        ));
    }
    if data["credit_note"].is_object() {
        result.push(format!(
            "Anulación  ·  {}",
            read(&data["credit_note"], "annulment")
        ));
    }
    if data["period"].is_object() {
        result.push(format!(
            "Período  ·  {} a {}",
            read(&data["period"], "start"),
            read(&data["period"], "end")
        ));
    }
    if export.is_object() {
        result.push(format!(
            "WSFEX  ·  ID {}  ·  Destino {}  ·  Idioma {}",
            read(export, "id"),
            read(export, "destination"),
            read(export, "language")
        ));
        result.push(format!("Domicilio  ·  {}", read(export, "address")));
        result.push(format!(
            "Pago  ·  {}  {}",
            read(export, "payment"),
            read(export, "payment_date")
        ));
        result.push(format!(
            "Moneda  ·  {} a {}  ·  Unidad {}",
            read(export, "currency"),
            read(export, "rate"),
            read(export, "unit")
        ));
    }
    for o in data["originals"].as_array().into_iter().flatten() {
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
                "{}. {}   ·   {} × {} {}   ·   {}",
                n + 1,
                read(line, "description"),
                read(line, "quantity"),
                export["currency"]
                    .as_str()
                    .or_else(|| foreign["currency"].as_str())
                    .unwrap_or("$"),
                read(line, "unit_price"),
                display(line, "vat")
            ));
        }
    }
    result
}

pub(super) fn registry_category(data: &Value) -> Vec<String> {
    let mut lines = Vec::new();
    let reported = data["category"]
        .as_str()
        .filter(|id| data["status"] == "reported" && matches!(id.as_bytes(), [b'A'..=b'K']));
    if let Some(category) = reported {
        lines.push(format!("Categoría informada por ARCA  ·  {category}"));
        let period = read(data, "period");
        if period.len() == 6
            && period.bytes().all(|c| c.is_ascii_digit())
            && period[4..]
                .parse::<u8>()
                .is_ok_and(|month| (1..=12).contains(&month))
        {
            lines.push(format!("Período  ·  {}/{}", &period[4..], &period[..4]));
        } else {
            lines.push("Período sin informar.".into());
        }
    } else {
        lines.push("ARCA no confirmó la categoría de este perfil.".into());
    }
    for key in ["source", "message"] {
        let value = read(data, key);
        if !value.is_empty() {
            lines.push(value);
        }
    }
    let Some(category) = reported else {
        return lines;
    };
    if let (Some(start), Some(review)) =
        (data["effective_from"].as_str(), data["review_by"].as_str())
    {
        lines.push(format!("Tabla desde {start}  ·  Revisar al {review}"));
    }
    if let Some(url) = data["table_source"].as_str() {
        lines.push(format!("Fuente de los importes  ·  {url}"));
    }
    if data["in_period"] == false {
        return lines;
    }
    let current = category.as_bytes()[0];
    // These are local reference amounts, never a balance or a second
    // registration reported by the registry.
    for code in [current, current + 1] {
        if code > b'K' {
            break;
        }
        let id = char::from(code).to_string();
        let Some(row) = rows(data).iter().find(|row| row["id"] == id) else {
            break;
        };
        if ["max_income", "services", "goods"]
            .iter()
            .any(|key| read(row, key).is_empty())
        {
            break;
        }
        lines.push(String::new());
        let label = if code == current {
            "Tabla local"
        } else {
            "Categoría siguiente"
        };
        lines.push(format!("{label}  ·  {id}  ·  ARS"));
        lines.push(format!("Tope anual  ·  {}", read(row, "max_income")));
        lines.push(format!(
            "Cuota mensual  ·  Servicios {}  ·  Bienes {}",
            read(row, "services"),
            read(row, "goods")
        ));
    }
    lines
}

pub(super) fn details(data: &Value) -> Vec<String> {
    let mut lines = vec![];
    if data["invoice"].is_object() {
        match data["state"].as_str() {
            Some("pending" | "conflict") => {
                lines.push("No reenvíes. Usá X para conciliar el registro con ARCA.".into())
            }
            Some("rejected") => lines.push(
                "ARCA rechazó el envío. Consultá arca invoice --help antes de corregirlo.".into(),
            ),
            Some("approved" | "observed") => {
                let authorization = &data["authorization"];
                lines.push(format!(
                    "{}   ·   CAE {}   ·   Vence {}",
                    display(data, "state"),
                    masked(&read(authorization, "cae")),
                    display(authorization, "expires")
                ));
            }
            _ => {}
        }
        if let Some(codes) = data["authorization"]["codes"].as_array() {
            let text = codes
                .iter()
                .filter_map(|v| v.as_i64().map(|n| n.to_string()))
                .collect::<Vec<_>>()
                .join(", ");
            if !text.is_empty() {
                lines.push(format!("Códigos de ARCA  ·  {text}"));
            }
        }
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
            let row = if row["check"].is_string() {
                format!("{}   ·   {}", read(row, "check"), display(row, "status"))
            } else {
                summary(row)
            };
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
        let counts = if first && self.width < 64 {
            "Elegí cómo empezar.".into()
        } else if first {
            "Elegí tu ambiente. Podés cambiar de perfil en cualquier momento.".into()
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
        if self.width < 56 && !first {
            self.line(
                Tone::Normal,
                format!(
                    "{} comprob.  ·  {} clientes",
                    read(s, "invoice_count"),
                    read(s, "contact_count")
                ),
            );
        } else {
            self.line(Tone::Normal, counts);
        }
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
                    if first {
                        "PRIMEROS PASOS"
                    } else if app.connected() {
                        "CREDENCIALES VINCULADAS"
                    } else if app.remote() {
                        "VINCULÁ WSAA CON L → V"
                    } else {
                        "EN ESTE EQUIPO"
                    }
                    .to_owned()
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
        "↑↓ Elegir   Enter Abrir   R Actualizar   F1 Ayuda   Q Salir".into()
    }

    fn hub(&mut self, hub: Hub, pos: usize) -> String {
        let entries = hub.entries();
        let title = if hub == Hub::Tutorial {
            "Guía  /  Homologación"
        } else {
            "ARCA  /  Solo consultas"
        };
        self.line(
            Tone::Section,
            align(
                title,
                &format!("{} / {}", pos + 1, entries.len()),
                self.width,
            ),
        );
        let hint = wrap(entries[pos].hint, self.width);
        let size = self.room().saturating_sub(hint.len() + 1).max(1);
        let start = window(pos, entries.len(), size);
        for (i, item) in entries.iter().enumerate().skip(start).take(size) {
            self.selected(
                pos == i,
                &format!("[{}]  {}", item.key.to_ascii_uppercase(), item.title),
            );
        }
        if self.room() > hint.len() {
            self.space();
        }
        for line in hint.iter().take(self.room()) {
            self.line(Tone::Brand, line);
        }
        "↑↓ Elegir   Enter Abrir   Esc Atrás".into()
    }

    fn form(&mut self, form: &Form) -> String {
        let f = &form.fields[form.focus];
        let step = format!("{} / {}", form.focus + 1, form.fields.len());
        let title = if form.goal == Goal::Import && !form.source.is_empty() {
            "Corregir comprobante rechazado"
        } else if form.source.is_empty() || form.goal == Goal::Pdf {
            form.goal.title()
        } else {
            &form.source
        };
        self.line(Tone::Section, align(title, &step, self.width));
        let note = match form.goal {
            Goal::Foreign => {
                "Los precios se expresan en la moneda elegida. Revisá la cotización para esta venta."
            }
            Goal::Draft | Goal::Proof => {
                "Archivo privado nuevo. No reserva un número ni envía datos a ARCA."
            }
            Goal::Printing => "Solo el perfil activo. F5 revisa los datos antes de guardarlos.",
            Goal::Setup if form.fields[0].value == "production" => {
                "Producción  ·  Las emisiones autorizadas tienen validez fiscal."
            }
            Goal::Setup if form.fields[0].value == "homologation" => {
                "Homologación  ·  Usá el certificado y el punto de prueba."
            }
            Goal::Setup => "Simulación  ·  Solo en este equipo, con datos ficticios.",
            Goal::Promote => {
                "Nuevo perfil, mismo emisor y clase. Necesitás un certificado de producción."
            }
            Goal::Identification => {
                "Verificá si corresponde identificar al receptor, incluso si solicita deducción."
            }
            Goal::Access => {
                "Solo rutas absolutas. La contraseña se pide por separado, sin mostrarla."
            }
            Goal::Import if !form.source.is_empty() => {
                "Usá un archivo corregido con el mismo ID y los datos fiscales actualizados."
            }
            Goal::Import => {
                "Las series E y MiPyME también se pueden importar. Revisá el número y el emisor del archivo."
            }
            Goal::Simulate => "Referencia local. Si omitís parámetros, la simulación será parcial.",
            _ => "",
        };
        if !note.is_empty() {
            for line in wrap(note, self.width)
                .into_iter()
                .take(self.room().saturating_sub(2))
            {
                self.line(Tone::Warning, line);
            }
        }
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
            } else {
                value = field.review();
            }
            let name = if field.label.width() <= label {
                field.label
            } else {
                match field.name {
                    "alias" => "Nombre",
                    "issuer" => "CUIT",
                    "point" => "Punto",
                    "cert" => "Cert. PEM",
                    "key" => "Clave PEM",
                    "encrypted" => "Clave",
                    "document_type" => "Tipo doc.",
                    "vat_status" => "IVA",
                    "issue_date" => "Fecha",
                    "unit_price" => "Precio",
                    "attest" => "Condición",
                    "path" => "Archivo",
                    _ => field.label,
                }
            };
            self.selected(active, &format!("{}  {value}", pad(name, label)));
        }
        if self.room() > 1 {
            self.space();
        }
        let hint = if f.hint.width() <= self.width {
            f.hint
        } else if f.is_choice() {
            "← y → cambian la opción."
        } else {
            match f.name {
                "cert" | "key" => "Ruta absoluta al archivo PEM.",
                "point" => "Punto de venta de 1 a 99998.",
                "issuer" => "CUIT de 11 dígitos.",
                "issue_date" | "start" | "end" | "due" => "AAAAMMDD o DD/MM/AAAA.",
                "customer_name" => "Nombre o F2 para abrir agenda.",
                "unit_price" => "Sin miles. Ejemplo 9500,50.",
                _ => f.hint,
            }
        };
        self.line(Tone::Brand, hint);
        match form.goal {
            Goal::Customer if form.source.is_empty() => {
                "Enter Sigue  F2 Agenda  F5 Revisar  Esc Atrás"
            }
            Goal::Item => "Enter Sigue  F3 Plantilla  F5 Agregar  Esc Atrás",
            Goal::Lookup | Goal::Rate | Goal::Series | Goal::Recent => {
                "F5 Consultar en ARCA   Esc Atrás"
            }
            _ => "Enter Sigue  ↑↓ Campo  F5 Revisar  Esc Atrás",
        }
        .into()
    }

    fn table(&mut self, t: &Table, app: &App<'_>) -> String {
        let count = t.visible.len();
        let index = if count == 0 { 0 } else { t.selected + 1 };
        self.line(
            Tone::Section,
            align(
                &if t.kind == Kind::Items {
                    format!(
                        "{}  ·  {}",
                        t.kind.title(),
                        app.draft["foreign"]["currency"].as_str().unwrap_or("PES")
                    )
                } else {
                    t.kind.title().to_owned()
                },
                &format!("{index} / {count}"),
                self.width,
            ),
        );
        if t.kind == Kind::Categories {
            if t.data["in_period"] == true {
                self.line(
                    Tone::Brand,
                    format!(
                        "Desde {}   ·   Topes anuales y cuotas mensuales en ARS",
                        read(&t.data, "effective_from")
                    ),
                );
            } else {
                self.line(
                    Tone::Warning,
                    "Tabla histórica. Verificá los topes vigentes en ARCA.",
                );
            }
        }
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
        } else if t.query.is_empty()
            && matches!(t.kind, Kind::Activities | Kind::Points)
            && let Some(message) = t.data["message"].as_str()
        {
            if t.data["code"].is_number() {
                self.line(
                    Tone::Warning,
                    format!("WSFE {}  ·  Sin resultados", read(&t.data, "code")),
                );
            }
            for line in wrap(message, self.width).into_iter().take(self.room()) {
                self.line(Tone::Warning, line);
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
            Kind::Categories if app.connected() => {
                "Enter Detalle  S Simular  C Consultar ARCA  / Filtrar  Esc Atrás"
            }
            Kind::Categories => "Enter Detalle  S Simular  / Filtrar  Esc Atrás",
            Kind::Profiles => {
                "P Impresión activa  Enter Cambiar  N Nuevo  V Acceso  B Respaldo  / Filtrar  Esc Atrás"
            }
            Kind::Contacts => "F Facturar  H Historial  N Nuevo  E Editar  B Quitar  Enter Ver  / Filtrar",
            Kind::Templates => {
                "N Nuevo  E Editar  B Quitar  F Facturar  Enter Ver  / Filtrar  Esc Atrás"
            }
            Kind::Items if app.remote() && count > 0 => {
                "Enter Consultar número y revisar  A Agregar  E Editar  B Quitar  Esc Atrás"
            }
            Kind::Items => "Enter Revisar   A Agregar   E Editar   B Quitar   Esc Atrás",
            Kind::Invoices => "Enter Ver   F Facturar   / Filtrar   Esc Atrás",
            Kind::PickContact | Kind::PickTemplate => "Enter Elegir   / Filtrar   Esc Atrás",
            _ => "Enter Detalle   / Filtrar   Esc Atrás",
        }
        .into()
    }

    fn challenge(
        &mut self,
        p: &Page,
        approval: &Approval,
        input: &str,
        production: bool,
    ) -> String {
        let invoice = &p.source["invoice"];
        self.line(
            Tone::Warning,
            if production {
                "PRODUCCIÓN  /  Emisión fiscal"
            } else {
                "HOMOLOGACIÓN  /  Prueba"
            },
        );
        let id = read(&p.source, "id");
        let amount = format!(
            "{} {}",
            read(&p.source, "currency"),
            read(&p.source, "total")
        );
        let summary = format!("{id}  ·  {amount}");
        if summary.width() <= self.width {
            self.line(Tone::Section, summary);
        } else {
            self.line(Tone::Normal, id);
            self.line(Tone::Section, amount);
        }
        self.line(
            Tone::Normal,
            format!("Para  ·  {}", read(invoice, "customer_name")),
        );
        if self.room() > 2 {
            self.line(
                Tone::Normal,
                format!("De  ·  {}", read(invoice, "issuer_name")),
            );
        }
        if self.room() > 2 {
            self.space();
        }
        self.line(Tone::Brand, format!("Escribí  {}", approval.expected));
        self.cursor = Some((self.left + 2 + input.width(), self.lines.len()));
        self.selected(true, input);
        "Enter Enviar a ARCA   Esc Volver".into()
    }

    fn page(&mut self, p: &Page, app: &App<'_>) -> String {
        if let Intent::Issue(approval) = &p.intent
            && let Some(input) = approval.input.as_deref()
        {
            return self.challenge(
                p,
                approval,
                input,
                app.summary["environment"] == "production",
            );
        }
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
            Intent::Confirm(ref action) if action.first().is_some_and(|a| a == "login") => {
                "S Vincular con WSAA   Esc Volver"
            }
            Intent::Confirm(ref action) if action.get(1).is_some_and(|a| a == "reconcile") => {
                "S Conciliar con ARCA   Esc Volver"
            }
            Intent::Confirm(ref action) if action.get(1).is_some_and(|a| a == "remove") => {
                "S Confirmar baja   Esc Volver"
            }
            Intent::Confirm(_) if p.source["invoice"].is_object() => {
                "S Simular  J Borrador JSON  P Vista PDF  Esc Corregir"
            }
            Intent::Confirm(_) => "S Guardar   Esc Corregir   ↑↓ Desplazar",
            Intent::Issue(_) if start + visible < lines.len() => {
                "Fin Revisar hasta el final  J Borrador JSON  P Vista PDF  Esc Corregir"
            }
            Intent::Issue(_) => "E Confirmar envío  J Borrador JSON  P Vista PDF  Esc Corregir",
            Intent::Access => "V Vincular   R Actualizar   Esc Volver",
            Intent::Invoice | Intent::Saved if p.source["invoice"].is_object() => {
                match p.source["state"].as_str() {
                    Some("pending" | "conflict") => "X Conciliar  L Consultar ARCA  Esc Volver",
                    Some("rejected") => "K Corregir con JSON  L Consultar ARCA  Esc Volver",
                    _ if p.source["invoice"]["voucher_type"]
                        .as_u64()
                        .is_some_and(|kind| kind >= 19)
                        && app.remote() =>
                    {
                        "P PDF  L Consultar ARCA  Esc Volver"
                    }
                    _ if p.source["invoice"]["voucher_type"]
                        .as_u64()
                        .is_some_and(|kind| kind >= 19) =>
                    {
                        "P PDF  Esc Volver"
                    }
                    _ if app.remote() => {
                        "P PDF  L Consultar  R Repetir  N Crédito  D Débito  Esc Volver"
                    }
                    _ => "P PDF   R Repetir   N Crédito   D Débito   Esc Volver",
                }
            }
            Intent::Saved if app.remote() && !app.connected() => {
                "V Vincular WSAA  H Guía  Enter Inicio"
            }
            Intent::Saved if app.remote() => "L Consultas  F Facturar  H Guía  Enter Inicio",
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

fn compact_footer(app: &App<'_>) -> &'static str {
    match app.current() {
        Screen::Home(_) => "↑↓ Elegir  Enter Abrir  Q Salir",
        Screen::Hub(_, _) => "↑↓ Elegir  Enter Abrir  Esc",
        Screen::Form(form) => match form.goal {
            Goal::Customer if form.source.is_empty() => "F2 Agenda  F5 Revisar  Esc Atrás",
            Goal::Item => "F3 Plantilla  F5 Agregar  Esc",
            Goal::Series | Goal::Lookup | Goal::Rate | Goal::Recent => "F5 Consultar  Esc Atrás",
            _ => "↑↓ Campo  F5 Revisar  Esc Atrás",
        },
        Screen::Table(table) if table.searching => "Enter Aplicar  Esc Limpiar",
        Screen::Table(table) => match table.kind {
            Kind::Items => "Enter Revisar A + E Editar B −",
            Kind::Categories if app.connected() => "C Consultar ARCA S Simular Esc",
            Kind::Categories => "Enter Detalle  S Simular  Esc",
            Kind::Contacts => "F Factura H Historial N Alta E Editar B Baja",
            Kind::Templates => "N Alta E Editar B Baja F Factura",
            Kind::Profiles => "P Impresión activa  Enter Usar  N Alta  V WSAA  B Copia",
            _ => "Enter Ver  / Filtrar  Esc Atrás",
        },
        Screen::Page(Page {
            intent: Intent::Issue(approval),
            ..
        }) if approval.input.is_some() => "Enter Enviar a ARCA  Esc Volver",
        Screen::Page(Page {
            intent: Intent::Issue(_),
            ..
        }) => "Fin Revisar  E Confirmar  Esc",
        Screen::Page(Page {
            intent: Intent::Confirm(action),
            ..
        }) if action.get(1).is_some_and(|a| a == "reconcile") => "S Conciliar con ARCA  Esc Volver",
        Screen::Page(Page {
            intent: Intent::Confirm(_),
            ..
        }) => "S Confirmar  Esc Volver",
        Screen::Page(Page {
            intent: Intent::Access,
            ..
        }) => "V Vincular  R Actualizar  Esc",
        Screen::Page(p) if p.source["invoice"].is_object() => match p.source["state"].as_str() {
            Some("pending" | "conflict") => "X Conciliar  L Consultar  Esc",
            Some("rejected") => "K Corregir  L Consultar  Esc",
            _ => "P PDF  R Repetir  Esc Volver",
        },
        Screen::Page(Page {
            intent: Intent::Saved,
            ..
        }) => "Enter Inicio  V WSAA  H Guía",
        _ => "↑↓ Leer  Esc Volver",
    }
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
        _ if read(s, "profile").is_empty() => "INICIO",
        Some("production") => "PRODUCCIÓN",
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
    let accent = if env == "PRODUCCIÓN" {
        Tone::Warning
    } else {
        Tone::Brand
    };
    let heading = if width < 50 && !profile.is_empty() {
        align(
            &profile,
            &format!("PV {}  {env}", read(s, "point_of_sale")),
            width,
        )
    } else {
        align(&identification, env, width)
    };
    frame.line(accent, heading);
    frame.line(Tone::Brand, "─".repeat(width));
    let footer = match app.current() {
        Screen::Home(pos) => frame.menu(app, *pos),
        Screen::Hub(hub, index) => frame.hub(*hub, *index),
        Screen::Table(table) => frame.table(table, app),
        Screen::Page(page) => frame.page(page, app),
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
    if footer.width() > width {
        frame.line(Tone::Section, compact_footer(app));
    } else {
        frame.line(Tone::Section, footer);
    }
    if !app.notice.is_empty() && app.notice.width() + 2 > width {
        let note = wrap(&app.notice, width - 2);
        if let Some(next) = note.get(1) {
            frame.line(Tone::Warning, next);
        }
    } else if !profile.is_empty() {
        frame.line(
            Tone::Normal,
            match env {
                "SIMULACIÓN" if width < 42 => "Simulación · Sin validez fiscal",
                "PRODUCCIÓN" if width < 65 => "Producción · Emisión fiscal",
                "HOMOLOGACIÓN" if width < 36 => "Prueba · Sin validez fiscal",
                "SIMULACIÓN" => "Solo en este equipo · Sin validez fiscal",
                "PRODUCCIÓN" => "Producción · Los comprobantes autorizados tienen validez fiscal",
                "HOMOLOGACIÓN" => "ARCA de prueba · Sin validez fiscal",
                _ => "Revisá el ambiente activo en Configuración",
            },
        );
    }
    frame
}
