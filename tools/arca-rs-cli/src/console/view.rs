//! Render a bounded character-cell viewport, also used in line-reader mode.
mod chrome;
mod document;
mod navigation;
mod picker;

use super::{
    App, Approval, Form, Goal, Hub, Intent, Kind, Page, Screen, Table, Value, printable, read, rows,
};
use unicode_width::UnicodeWidthStr;

pub(super) const PDF_SAVED: &str = "PDF guardado · Datos privados";
pub(super) const JSON_SAVED: &str = "JSON guardado · Datos privados";

pub(super) const GUIDE: &[&str] = &[
    "PRODUCCIÓN",
    "Creá un perfil con N al empezar o con G → N desde Inicio.",
    "Vinculá el certificado desde L → V. L → I revisa el acceso, el punto de venta y la serie. R actualiza el resumen local.",
    "H abre la guía opcional de homologación. D al empezar crea un ejemplo sin conexión.",
    "",
    "FACTURAR",
    "F prepara un comprobante. F2 elige un receptor y F3 una plantilla.",
    "En perfiles A o B podés elegir la clase para esta factura, recibo o MiPyME. Las notas y repeticiones conservan la clase original.",
    "T guía facturas E y MiPyME. Para una nota, abrí el original en C y elegí N o D.",
    "O revisa un lote JSON. Los resultados se recuperan en C por referencia.",
    "En Conceptos, A agrega, E edita y B quita. Enter revisa el total. La consulta del número no lo reserva.",
    "G en la revisión permite guardar el PDF al confirmar. P solo guarda una vista previa.",
    "En simulación, S guarda en este equipo. En los otros ambientes revisá hasta el final y pulsá E. Escribí el código y pulsá Enter solo si querés enviar.",
    "En C, abrí el comprobante. P guarda un PDF. Si quedó pendiente o en conflicto, X concilia con ARCA. Evitá reenviar.",
    "",
    "TECLADO",
    "/ o Ctrl+K busca acciones desde Inicio. Escribí parte del nombre y presioná Enter.",
    "F1 abre o cierra esta guía. Esc vuelve. Ctrl+C sale.",
    "En listas, / filtra, Enter abre, Inicio y Fin van a los extremos. En la agenda y las plantillas, E edita y B quita.",
    "En formularios, Tab avanza y Mayús+Tab vuelve. En campos con opciones, Enter abre la lista. Buscá por nombre o código, elegí con Enter o cancelá con Esc.",
    "En revisiones, comprobantes, clientes y plantillas, Enter muestra las acciones. Esc cierra el menú. S confirma los cambios.",
    "Al escribir reemplazás el valor sugerido. Usá ← o → para editarlo. Ctrl+U limpia el campo activo. F5 valida el paso completo.",
    "Para lectura lineal, configurá ARCA_CONSOLE=plain antes de abrir arca.",
    "",
    "MÁS OPCIONES",
    "A → X agrega un cliente del exterior. F desde su ficha permite elegir el tipo de factura E.",
    "G → B guarda un respaldo privado de todos los perfiles.",
    "M abre la tabla local de monotributo. S simula una categoría. Con credenciales, C consulta en ARCA la categoría del emisor activo.",
    "J abre un comprobante JSON. Antes de importar, verificá la serie con L → N.",
    "En Comprobantes, R repite la selección y P abre las opciones de impresión.",
    "Para ver un ejemplo JSON usá arca invoice example E o arca invoice example FCE en otra terminal.",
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
    Sky,
    Muted,
    Rule,
    Panel,
    Caption,
    Marker,
    Key,
    ActiveKey,
    ActiveValue,
    Value,
    Badge,
    Alert,
    LogoBlue,
    LogoSky,
    LogoGold,
    LogoWhite,
    SoftKey,
    Quiet,
}

#[derive(Default, PartialEq, Eq)]
pub(super) struct Line {
    pub text: String,
    // The end byte offset of each run is always a UTF-8 boundary.
    pub runs: Vec<(usize, Tone)>,
}

pub(super) struct Frame {
    pub lines: Vec<Line>,
    pub cursor: Option<(usize, usize)>,
    // Page keys move by the rows actually rendered, including on resize.
    pub page_step: usize,
    width: usize,
    height: usize,
    left: usize,
    plain: bool,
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

pub(super) fn private_id(s: &str) -> String {
    let length = s.chars().count();
    if length <= 4 {
        "••••".into()
    } else {
        format!("••••{}", s.chars().skip(length - 4).collect::<String>())
    }
}

pub(super) fn masked(s: &str) -> String {
    if s.len() > 4 && s.bytes().all(|b| b.is_ascii_digit()) {
        format!("••••{}", &s[s.len() - 4..])
    } else {
        s.to_owned()
    }
}

// Locale-aware display only. Never parse a fiscal amount as a float or
// transform the strings sent to the controller or typed for authorization.
fn decimal_parts(amount: &str) -> Option<(&str, &str)> {
    let (units, cents) = amount.split_once('.')?;
    (cents.len() == 2
        && !units.is_empty()
        && units
            .bytes()
            .chain(cents.bytes())
            .all(|c| c.is_ascii_digit()))
    .then_some((units, cents))
}

pub(super) fn price(currency: &str, amount: &str) -> String {
    let code = match currency {
        "PES" => "$",
        other => other,
    };
    if code.is_empty() {
        money(amount)
    } else {
        format!("{code} {}", money(amount))
    }
}

fn money(amount: &str) -> String {
    let Some((units, cents)) = decimal_parts(amount) else {
        return amount.into();
    };
    let mut text = String::new();
    for (i, digit) in units.char_indices() {
        if i > 0 && (units.len() - i).is_multiple_of(3) {
            text.push('.');
        }
        text.push(digit);
    }
    format!("{text},{cents}")
}

fn vat_label(code: &str) -> String {
    super::form::VAT
        .iter()
        .find(|(id, _)| *id == code)
        .map_or_else(|| format!("IVA {code}"), |(_, label)| (*label).into())
}

fn date_text(s: &str) -> String {
    if s.len() == 8 && s.bytes().all(|b| b.is_ascii_digit()) {
        format!("{}/{}/{}", &s[6..], &s[4..6], &s[..4])
    } else {
        s.to_owned()
    }
}

pub(super) fn display(row: &Value, key: &str) -> String {
    let s = read(row, key);
    match key {
        "doc" if row["export"].is_object() => private_id(&read(&row["export"], "customer_id")),
        "destination" if row["export"].is_object() => read(&row["export"], "destination"),
        "doc" | "issuer" | "document_number" => masked(&s),
        "total" if row["invoice"].is_object() && !s.is_empty() => price(&read(row, "currency"), &s),
        "issue_date" | "closed" | "expires" | "date" => date_text(&s),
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
        "unit_price" | "amount" => money(&s),
        "document_type" if row.get("doc").is_some() || row["export"].is_object() => {
            if row["export"].is_object() {
                return "Exterior".into();
            }
            super::billing::contact_type(row)
                .ok()
                .and_then(|code| super::form::DOC_C.iter().find(|&&(id, _)| id == code))
                .map_or_else(|| "Desconocido".to_owned(), |(_, name)| (*name).to_owned())
        }
        "vat" if s == "class_c" => "Clase C".into(),
        "vat" if !s.is_empty() && row.get("doc").is_some() => vat_label(&s),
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
            "not_attempted" => "Sin enviar".into(),
            "check_journal" => "Verificar".into(),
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
    ("document_type", "Tipo de documento"),
    ("doc", "Documento"),
    ("payment_terms", "Condición de venta"),
    ("note", "Nota al pie"),
    ("amount", "Importe"),
    ("count", "Cantidad"),
];

pub(super) fn columns(kind: Kind, row: &Value) -> Vec<Column> {
    let preferred: &[Column] = match kind {
        Kind::Contacts | Kind::PickContact => &[
            ("alias", "Alias"),
            ("document_type", "Tipo"),
            ("doc", "Documento"),
            ("destination", "Destino"),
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
        Kind::Batch => &[
            ("id", "Referencia"),
            ("state", "Estado"),
            ("customer_name", "Receptor"),
            ("total", "Total"),
            ("voucher_type", "Tipo"),
            ("issue_date", "Fecha"),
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
            .filter(|(key, _)| {
                !read(row, key).is_empty()
                    || (*key == "document_type" && row.get("doc").is_some())
                    || (matches!(*key, "destination" | "doc" | "document_type")
                        && row["export"].is_object())
            })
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
                private_id(&read(export, "customer_id"))
            )
        } else {
            let doc = read(data, "document_type");
            let identity = match doc.as_str() {
                "99" => "Sin identificar".into(),
                _ => {
                    let name = super::form::DOC_C
                        .iter()
                        .find(|(id, _)| *id == doc)
                        .map_or(doc.as_str(), |(_, label)| *label);
                    format!("{name} {}", display(data, "document_number"))
                }
            };
            format!(
                "Receptor  ·  {}   {}   {}",
                read(data, "customer_name"),
                identity,
                vat_label(&read(data, "vat_status"))
            )
        },
    ];
    if !export.is_object() {
        // Imported JSON can omit the default goods concept.
        let code = read(data, "concept");
        let concept = super::form::CONCEPT
            .iter()
            .find(|(id, _)| *id == code || (code.is_empty() && *id == "1"))
            .map_or(code.as_str(), |(_, label)| *label);
        result[0].push_str(&format!("   ·   {concept}"));
    }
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
        let kind = read(export, "export_type");
        let category = match kind.as_str() {
            "1" => "Bienes",
            // The original service-only format omitted export_type.
            "" | "2" => "Servicios",
            "4" => "Otras exportaciones",
            _ => &kind,
        };
        result.push(format!(
            "WSFEX  ·  {category}  ·  ID {}  ·  Destino {}  ·  Idioma {}",
            read(export, "id"),
            read(export, "destination"),
            read(export, "language")
        ));
        result.push(format!("Domicilio  ·  {}", read(export, "address")));
        if let Some(term) = export["incoterms"].as_str() {
            result.push(format!(
                "Incoterm  ·  {term}  {}",
                read(export, "incoterms_description")
            ));
        }
        if let Some(permits) = export["permits"].as_array() {
            if permits.is_empty() {
                result.push("Sin permisos de embarque declarados.".into());
            }
            for permit in permits {
                result.push(format!(
                    "Permiso  ·  {}  ·  Destino {}",
                    read(permit, "id"),
                    read(permit, "destination")
                ));
            }
        }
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
                money(&read(line, "unit_price")),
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
        if data["pdf_saved"] == true {
            lines.push("PDF guardado  ·  Archivo privado.".into());
        } else if data["pdf_saved"] == false
            && matches!(
                data["state"].as_str(),
                Some("approved" | "observed" | "simulated")
            )
        {
            let id = read(data, "id");
            lines.push(format!(
                "PDF no guardado  ·  {id}. No reenvíes. Guardalo con P o ejecutá"
            ));
            lines.push(format!("arca invoice pdf {id} --output otro.pdf"));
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

impl Line {
    fn push(&mut self, tone: Tone, text: &str) {
        if text.is_empty() {
            return;
        }
        self.text.push_str(text);
        self.runs.push((self.text.len(), tone));
    }
}

impl Frame {
    fn list_window(&mut self, pos: usize, count: usize, capacity: usize) -> usize {
        self.page_step = capacity.min(count).max(1);
        window(pos, count, capacity)
    }

    fn line(&mut self, tone: Tone, text: impl AsRef<str>) {
        self.rich(&[(tone, text.as_ref())]);
    }

    fn rich(&mut self, spans: &[(Tone, &str)]) {
        let mut row = Line::default();
        row.push(Tone::Normal, &" ".repeat(self.left));
        let mut available = self.width;
        for &(tone, piece) in spans {
            if available == 0 {
                break;
            }
            let body = clip(&safe(piece), available);
            available = available.saturating_sub(body.width());
            row.push(tone, &body);
        }
        self.lines.push(row);
    }

    fn space(&mut self) {
        self.lines.push(Line::default());
    }
    fn room(&self) -> usize {
        self.height.saturating_sub(self.lines.len() + 3)
    }
    fn selected(&mut self, focus: bool, text: &str) {
        if focus {
            self.rich(&[
                (Tone::Marker, "▌ "),
                (Tone::ActiveValue, &pad(text, self.width - 2)),
            ]);
        } else {
            self.rich(&[(Tone::Normal, "  "), (Tone::Normal, text)]);
        }
    }

    fn form_body(&mut self, form: &Form, side_help: bool) -> String {
        let f = &form.fields[form.focus];
        let title = if form.goal == Goal::Import && !form.source.is_empty() {
            "Corregir comprobante rechazado"
        } else if form.source.is_empty() || form.goal == Goal::Pdf {
            form.goal.title()
        } else {
            &form.source
        };
        self.title(title, form.focus + 1, form.fields.len());
        let note = match form.goal {
            Goal::Foreign => {
                "Los precios se expresan en la moneda elegida. Revisá la cotización para esta venta."
            }
            Goal::Batch => "Se revisará cada comprobante antes de confirmar el lote.",
            Goal::SimulatePdf => "F5 guarda la simulación y el PDF. Sin validez fiscal.",
            Goal::IssuePdf => {
                "F5 abre la confirmación del envío. El PDF se guarda si ARCA autoriza."
            }
            Goal::Credit => {
                "Importes en pesos. Comprobá el régimen MiPyME y las condiciones de esta operación."
            }
            Goal::Adjustment => {
                "El receptor y la referencia se conservan. Revisá los conceptos antes de confirmar."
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
        if !note.is_empty() && self.room() > form.fields.len() + 2 {
            self.space();
        }
        let room = self.room().saturating_sub(1);
        let spacious = !self.plain && room > form.fields.len() * 2;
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
                if matches!(
                    field.name,
                    "issue_date" | "start" | "end" | "due" | "activity_start" | "payment_date"
                ) {
                    value = date_text(&value);
                } else if matches!(field.name, "unit_price" | "amount") {
                    value = money(&value);
                }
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
            self.field(active, name, &value, label);
            if spacious && i + 1 < form.fields.len() {
                self.space();
            }
        }
        if self.room() > 1 {
            self.space();
        }
        let hint = if self.plain && f.is_choice() {
            "Ingresá el código completo o usá :opciones para ver la lista."
        } else if f.hint.width() <= self.width {
            f.hint
        } else if f.is_choice() {
            "← y → cambian la opción."
        } else {
            match f.name {
                "cert" | "key" => "Ruta absoluta al archivo PEM.",
                "point" => "Punto de venta de 1 a 99998.",
                "issuer" => "CUIT de 11 dígitos.",
                "issue_date" | "start" | "end" | "due" => "AAAAMMDD o DD/MM/AAAA.",
                "customer_name" if form.can_pick_contact() => "Nombre o F2 para abrir agenda.",
                "customer_name" => "Nombre o razón social.",
                "destination" => "País según catálogo WSFEX.",
                "customer_id" => "ID tributario del exterior.",
                "unit" => "Código WSFEX. 7 para unidades.",
                "incoterms" => "Tres letras del catálogo WSFEX.",
                "permits" => "ID/destino,ID/destino o SIN.",
                "cbu" => "22 dígitos de la CBU en pesos.",
                "payment_date" => "AAAAMMDD o DD/MM/AAAA.",
                "unit_price" => "Sin miles. Ejemplo 9500,50.",
                _ => f.hint,
            }
        };
        if !side_help && !self.plain && self.room() >= 2 && hint.width() + 3 <= self.width {
            self.rich(&[(Tone::LogoGold, "▌  "), (Tone::Sky, hint)]);
        } else if !side_help {
            self.line(Tone::Brand, hint);
        }
        let action = match form.goal {
            Goal::SimulatePdf => "Simular y guardar PDF",
            Goal::IssuePdf => "Confirmación",
            Goal::Proof => "Guardar PDF",
            Goal::Draft => "Guardar JSON",
            Goal::Item => "Agregar",
            Goal::Series | Goal::Recent | Goal::Lookup | Goal::Rate => "Consultar",
            Goal::Simulate => "Simular",
            Goal::Services => "Buscar",
            Goal::Customer
            | Goal::Foreign
            | Goal::Dates
            | Goal::Identification
            | Goal::Adjustment
            | Goal::ExportInvoice(_)
            | Goal::Credit => "Continuar",
            _ => "Revisar",
        };
        let mut keys = Vec::new();
        let choice = f.is_choice() && !self.plain;
        let more = form.focus + 1 < form.fields.len();
        if choice {
            keys.push("Enter Opciones");
        } else if more {
            keys.push("Enter Sigue");
        }
        let pick = match form.goal {
            _ if form.can_pick_contact() => Some("F2 Agenda"),
            Goal::Item => Some("F3 Plantilla"),
            _ => None,
        };
        if let Some(pick) = pick {
            keys.push(pick);
        }
        if more && choice {
            keys.push("Tab Sigue");
        }
        let submit = format!("F5 {action}");
        keys.push(&submit);
        keys.push("Esc Atrás");
        let full = keys.join("  ");
        if full.width() <= self.width {
            return full;
        }
        if choice {
            let mut compact = format!("Enter Opciones  {}", pick.unwrap_or(&submit));
            if pick.is_some() && compact.width() + 4 <= self.width {
                compact.push_str("  F5");
            }
            compact
        } else {
            format!("{}  {submit}  Esc", pick.unwrap_or("↑↓ Campo"))
        }
    }

    fn table(&mut self, t: &Table, app: &App<'_>) -> String {
        let count = t.visible.len();
        let index = if count == 0 { 0 } else { t.selected + 1 };
        let title = if t.kind == Kind::Items {
            format!(
                "{}  ·  {}",
                t.kind.title(),
                app.draft["foreign"]["currency"]
                    .as_str()
                    .or_else(|| app.draft["export"]["currency"].as_str())
                    .unwrap_or("PES")
            )
        } else if t.kind == Kind::Batch {
            if t.data["state"] == "stopped" {
                "Lote detenido".into()
            } else if app.remote() {
                "Lote procesado".into()
            } else {
                "Lote simulado".into()
            }
        } else {
            t.kind.title().to_owned()
        };
        self.title(&title, index, count);
        if t.kind == Kind::Batch && t.data["state"] == "stopped" {
            self.line(
                Tone::Warning,
                if self.width < 60 {
                    "No reenvíes. Verificá cada fila."
                } else {
                    "Verificá cada fila antes de continuar. No reenvíes el lote."
                },
            );
        }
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
            let roomy = self.room() > 5;
            let available = self.room().saturating_sub(if roomy { 2 } else { 1 });
            let start = self.list_window(t.selected, count, available);
            let list_width = self.list_width(available, count);
            let mut cols = columns(t.kind, row);
            cols.truncate(((list_width - 4) / 14).clamp(2, 6));
            let count_cols = cols.len().max(1);
            let unit = (list_width - 2) / (count_cols + 1);
            // Keep right-aligned amounts next to their currency in the ledger.
            let amount =
                usize::from(matches!(t.kind, Kind::Invoices | Kind::Batch) && unit >= 12) * 4;
            let show = |data: Option<&Value>| {
                cols.iter()
                    .enumerate()
                    .map(|(i, (key, label))| {
                        let mut text = data.map_or_else(|| label.to_string(), |r| display(r, key));
                        let width = if i == 0 {
                            list_width - 3 - unit * (count_cols - 1) - amount
                        } else if matches!(t.kind, Kind::Invoices | Kind::Batch) && *key == "total"
                        {
                            if let Some(row) = data {
                                text = price(&display(row, "currency"), &read(row, "total"));
                            }
                            unit - 1 + amount
                        } else {
                            unit - 1
                        };
                        if matches!(*key, "total" | "quantity" | "amount" | "unit_price") {
                            format!("{:>width$}", clip(&text, width))
                        } else {
                            pad(&text, width)
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            let name = format!("  {}", show(None));
            let rendered = t
                .visible
                .iter()
                .enumerate()
                .skip(start)
                .take(available)
                .map(|(i, &row)| (i == t.selected, show(rows(&t.data).get(row))))
                .collect::<Vec<_>>();
            self.line(Tone::Muted, name);
            if roomy {
                self.line(Tone::Rule, "─".repeat(self.width));
            }
            let spacious = !self.plain && count <= 8 && available >= count * 2;
            self.scrollable(start, available, count, |frame| {
                for (active, record) in rendered {
                    frame.selected(active, &record);
                    if spacious {
                        frame.space();
                    }
                }
            });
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
                        Kind::PickContact => "Sin clientes compatibles. Esc para completar a mano.",
                        Kind::PickTemplate => "Lista vacía. Volvé con Esc para completar a mano.",
                        _ => "No hay resultados para mostrar.",
                    }
                },
            );
        }
        if t.searching {
            return "↑↓ Elegir  Enter Aplicar  Ctrl+U Limpiar  Esc Cancelar".into();
        }
        if count == 0 && !t.query.is_empty() {
            return "Enter Limpiar  / Editar filtro".into();
        }
        if count == 0 {
            return match t.kind {
                Kind::Contacts => "Enter Nuevo  X Exterior  Esc",
                Kind::Profiles | Kind::Templates => "Enter Crear  Esc Atrás",
                Kind::Invoices => "Enter Facturar  Esc Atrás",
                Kind::Items => "Enter Agregar  Esc Atrás",
                _ => "Enter Volver  Esc Atrás",
            }
            .into();
        }
        if !t.query.is_empty() {
            return "Enter Abrir  / Editar filtro  Esc Limpiar".into();
        }
        match t.kind {
            Kind::Categories if app.connected() => {
                "Enter Detalle  S Simular  C Consultar ARCA  / Filtrar  Esc Atrás"
            }
            Kind::Categories => "Enter Detalle  S Simular  / Filtrar  Esc Atrás",
            Kind::Profiles => {
                "P Impresión activa  Enter Cambiar  N Nuevo  V Acceso  B Respaldo  / Filtrar  Esc Atrás"
            }
            Kind::Contacts => "Enter Ver  F Facturar  H Historial  N Nuevo  X Exterior  E Editar  B Quitar  /",
            Kind::Templates => {
                "N Nuevo  E Editar  B Quitar  F Facturar  Enter Ver  / Filtrar  Esc Atrás"
            }
            Kind::Items if app.remote() && count > 0 => {
                "Enter Consultar número y revisar  A Agregar  E Editar  B Quitar  Esc Atrás"
            }
            Kind::Items => "Enter Revisar   A Agregar   E Editar   B Quitar   Esc Atrás",
            Kind::Batch => "Enter Ver resultado  / Filtrar  Esc Inicio",
            Kind::Invoices => "Enter Ver  R Repetir  P PDF  F Facturar  / Filtrar  Esc Atrás",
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
        let count = rows(&p.source).len();
        let amount = if invoice.is_object() {
            format!(
                "{} {}",
                read(&p.source, "currency"),
                read(&p.source, "total")
            )
        } else {
            format!("{count} comprobantes")
        };
        let summary = format!("{id}  ·  {amount}");
        if summary.width() <= self.width {
            self.line(Tone::Section, summary);
        } else {
            self.line(Tone::Normal, id);
            self.line(Tone::Section, amount);
        }
        if invoice.is_object() {
            self.line(
                Tone::Normal,
                format!("Para  ·  {}", read(invoice, "customer_name")),
            );
        } else if self.room() > 2 {
            self.line(Tone::Warning, "El envío del lote es secuencial.");
        }
        if self.room() > 2 && invoice.is_object() {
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
        if approval.with_pdf() {
            "Enter Enviar y guardar PDF  Esc".into()
        } else {
            "Enter Enviar a ARCA   Esc Volver".into()
        }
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
        if !self.document(p) {
            self.page_lines(p);
        }
        self.page_keys(p, app)
    }

    fn page_lines(&mut self, p: &Page) {
        let lines = p.wrapped_at(self.width);
        let visible = self.room().saturating_sub(1);
        let start = p.offset.min(lines.len().saturating_sub(visible));
        let notice = if lines.len() > visible {
            format!("{}–{} / {}", start + 1, start + visible, lines.len())
        } else {
            String::new()
        };
        self.review_title(&p.title, &notice);
        if lines.len() < self.room() {
            self.space();
        }
        let spacious = !self.plain && 2 * lines.len() <= self.room();
        for line in lines.iter().skip(start).take(self.room()) {
            if let Some((label, value)) = line.split_once("  ·  ") {
                let (left, right) = match label {
                    "Total" | "Aprobado" => (Tone::Brand, Tone::Brand),
                    "PRODUCCIÓN" | "Rechazado" => (Tone::Warning, Tone::Warning),
                    "Receptor" | "Emisor" => (Tone::Sky, Tone::Value),
                    _ => (Tone::Muted, Tone::Value),
                };
                self.rich(&[(left, label), (Tone::Rule, "  ·  "), (right, value)]);
            } else if line.is_empty() && p.source["invoice"].is_object() {
                self.line(Tone::Rule, "─".repeat(self.width));
            } else if !line.is_empty() && !line.chars().any(char::is_lowercase) {
                self.line(Tone::Section, line);
            } else {
                self.line(Tone::Normal, line);
            }
            if spacious {
                self.space();
            }
        }
    }

    fn page_keys(&self, p: &Page, app: &App<'_>) -> String {
        let actions = p.actions(app, (self.width + 3, self.height));
        if actions.is_empty() {
            return match p.intent {
                Intent::Saved => "Enter Inicio  ↑↓ Desplazar",
                _ => "Enter Volver  ↑↓ Desplazar",
            }
            .into();
        }
        let mut keys = String::from("Enter Acciones");
        for action in actions {
            let key = action.hint();
            if key.is_empty() {
                continue;
            }
            let hint = format!("  {key} {}", action.label);
            if keys.width() + hint.width() + "  Esc".width() > self.width {
                break;
            }
            keys.push_str(&hint);
        }
        keys.push_str(if keys.width() + "  Esc Volver".width() <= self.width {
            "  Esc Volver"
        } else {
            "  Esc"
        });
        keys
    }
}

// A frozen review can hold 100 invoices with hundreds of lines each.
// Keystrokes, menu availability and rendering share one layout. Resize
// replaces it instead of keeping a copy for each terminal width.
#[derive(Default)]
pub(super) struct WrappedLines {
    width: usize,
    source_len: usize,
    lines: Vec<String>,
}

impl Page {
    fn wrapped_at(&self, width: usize) -> std::cell::Ref<'_, [String]> {
        let cache = self.wrapped.borrow();
        if cache.width != width || cache.source_len != self.lines.len() {
            drop(cache);
            self.wrapped.replace(WrappedLines {
                width,
                source_len: self.lines.len(),
                lines: self.lines.iter().flat_map(|s| wrap(s, width)).collect(),
            });
        }
        std::cell::Ref::map(self.wrapped.borrow(), |cache| cache.lines.as_slice())
    }
}

pub(super) fn max_scroll(p: &Page, (w, h): (usize, usize)) -> usize {
    let width = w.saturating_sub(3).clamp(32, 112);
    p.wrapped_at(width)
        .len()
        .saturating_sub(h.min(60).saturating_sub(6))
}

fn compact_footer(app: &App<'_>) -> &'static str {
    match app.current() {
        Screen::Home(_) => "/ Buscar  Enter Abrir  Q Salir",
        Screen::Palette(_) => "↑↓ Elegir  Enter Abrir  Esc",
        Screen::Hub(_, _) => "↑↓ Elegir  Enter Abrir  Esc",
        Screen::Form(_) => "↑↓ Campo  F5 Continuar  Esc",
        Screen::Table(table) if table.searching => "Enter Aplicar  Esc Limpiar",
        Screen::Table(table) if !table.query.is_empty() => "Enter Abrir  /  Esc Limpiar",
        Screen::Table(table) => match table.kind {
            Kind::Items => "Enter Revisar A + E Editar B −",
            Kind::Invoices => "Enter Ver  R Repetir  P PDF  /",
            Kind::Categories if app.connected() => "C Consultar ARCA S Simular Esc",
            Kind::Categories => "Enter Detalle  S Simular  Esc",
            Kind::Contacts => "Enter Ver  N Alta  X Exterior  /",
            Kind::Templates => "Enter Ver  N Alta  E Editar  /",
            Kind::Profiles => "Enter Usar  N Alta  V WSAA  /",
            _ => "Enter Ver  / Filtrar  Esc Atrás",
        },
        Screen::Page(_) => "Enter Acciones  Esc Volver",
    }
}

pub(super) fn render(app: &App<'_>, cols: usize, height: usize) -> Frame {
    layout(app, cols, height, false)
}

pub(super) fn plain(app: &App<'_>) -> Frame {
    layout(app, 90, 20, true)
}

fn layout(app: &App<'_>, cols: usize, height: usize, plain: bool) -> Frame {
    let width = cols.saturating_sub(3).min(112);
    let left = cols.saturating_sub(width) / 2;
    let height = height.min(60);
    let mut frame = Frame {
        width,
        height,
        // Text pages retain one overlapping line. Lists set their own step.
        page_step: height.saturating_sub(7).max(1),
        left,
        plain,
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
    frame.header(s, &profile, env, app.displayed_class());
    let footer = match app.current() {
        Screen::Home(pos) => frame.menu(app, *pos),
        Screen::Palette(search) => frame.palette(app, search),
        Screen::Hub(hub, index) => frame.hub(*hub, *index),
        Screen::Table(table) => frame.table(table, app),
        Screen::Page(page) => frame.page(page, app),
        Screen::Form(form) => frame.form(form, app),
    };
    while frame.room() > 0 {
        frame.space();
    }
    if app.notice.is_empty() {
        if !plain && matches!(app.current(), Screen::Home(_)) {
            frame.space();
        } else {
            frame.line(Tone::Rule, "─".repeat(width));
        }
    } else if matches!(app.notice.as_str(), PDF_SAVED | JSON_SAVED) {
        frame.line(Tone::Brand, format!("✓ {}", app.notice));
    } else {
        frame.line(Tone::Warning, format!("! {}", app.notice));
    }
    if let Some(picker) = &app.picker {
        frame.picker(picker);
    } else {
        frame.shortcuts(if footer.width() > width {
            compact_footer(app)
        } else {
            &footer
        });
    }
    if !app.notice.is_empty() && app.notice.width() + 2 > width {
        let note = wrap(&app.notice, width - 2);
        if let Some(next) = note.get(1) {
            frame.line(Tone::Warning, next);
        }
    } else {
        let status = match env {
            "INICIO" => "Sin perfil activo",
            "SIMULACIÓN" if width < 42 => "Simulación · Sin validez fiscal",
            "PRODUCCIÓN" if width < 65 => "Producción · Emisión fiscal",
            "HOMOLOGACIÓN" if width < 36 => "Prueba · Sin validez fiscal",
            "SIMULACIÓN" => "Solo en este equipo · Sin validez fiscal",
            "PRODUCCIÓN" => "Producción · Los comprobantes autorizados tienen validez fiscal",
            "HOMOLOGACIÓN" => "ARCA de prueba · Sin validez fiscal",
            _ => "Revisá el ambiente activo en Configuración",
        };
        frame.status(status, env);
    }
    frame
}
