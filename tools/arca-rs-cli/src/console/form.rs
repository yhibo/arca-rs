//! Editors never take credentials. Parsing here provides immediate feedback.
//! The controller validates the complete document again before any write.
use super::{Code, Value, printable, read};
use time::{
    Date, OffsetDateTime,
    macros::{format_description, offset},
};

const CALENDAR: &[time::format_description::FormatItem<'_>] =
    format_description!("[year][month][day]");

pub(super) fn today() -> String {
    OffsetDateTime::now_utc()
        .to_offset(offset!(-3))
        .date()
        .format(CALENDAR)
        .expect("date-only format")
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Goal {
    Setup,
    Contact,
    Template,
    Export,
    Pdf,
    Services,
    Customer,
    Dates,
    Item,
}

impl Goal {
    pub(super) fn title(self) -> &'static str {
        match self {
            Self::Setup => "Crear perfil de simulación",
            Self::Contact => "Agregar a la agenda",
            Self::Template => "Guardar plantilla",
            Self::Export => "Exportar comprobantes",
            Self::Pdf => "Guardar PDF",
            Self::Services => "Buscar servicios",
            Self::Customer => "Comprobante  /  Receptor",
            Self::Dates => "Comprobante  /  Período de servicio",
            Self::Item => "Comprobante  /  Concepto",
        }
    }
}

type Options = &'static [(&'static str, &'static str)];
const CLASS: Options = &[("C", "C"), ("B", "B"), ("A", "A")];
const TYPE: Options = &[("0", "Factura"), ("1", "Recibo")];
const VAT: Options = &[
    ("5", "Consumidor final"),
    ("1", "Responsable inscripto"),
    ("6", "Monotributista"),
    ("4", "Exento"),
    ("7", "No categorizado"),
    ("15", "No alcanzado"),
];
const TAX: Options = &[
    ("21", "21 %"),
    ("10.5", "10,5 %"),
    ("27", "27 %"),
    ("5", "5 %"),
    ("2.5", "2,5 %"),
    ("0", "0 %"),
    ("exempt", "Exento"),
    ("non_taxable", "No gravado"),
];
const DOC: Options = &[("96", "DNI"), ("80", "CUIT"), ("86", "CUIL"), ("87", "CDI")];
const DOC_C: Options = &[
    ("96", "DNI"),
    ("80", "CUIT"),
    ("86", "CUIL"),
    ("87", "CDI"),
    ("99", "Sin identificar · 0"),
];
const CONCEPT: Options = &[
    ("1", "Productos"),
    ("2", "Servicios"),
    ("3", "Productos y servicios"),
];
const FORMAT: Options = &[("csv", "CSV"), ("json", "JSON")];

#[derive(Clone, Copy)]
enum Rule {
    Text,
    Choice(Options),
    Date,
    Price,
    Integer(u32),
    Document,
    Cuit,
}

pub(super) struct Field {
    pub name: &'static str,
    pub label: &'static str,
    pub hint: &'static str,
    pub value: String,
    pub cursor: usize,
    pub replace: bool,
    rule: Rule,
}

fn text(name: &'static str, label: &'static str, hint: &'static str, rule: Rule) -> Field {
    Field {
        name,
        label,
        hint,
        value: String::new(),
        cursor: 0,
        replace: false,
        rule,
    }
}

fn choice(name: &'static str, label: &'static str, options: Options) -> Field {
    let mut field = text(
        name,
        label,
        "Elegí con ← y → o escribí el código.",
        Rule::Choice(options),
    );
    field.set(options[0].0);
    field
}

fn date(name: &'static str, label: &'static str) -> Field {
    let mut field = text(
        name,
        label,
        "AAAAMMDD o DD/MM/AAAA · día local en Argentina",
        Rule::Date,
    );
    field.set(&today());
    field
}

impl Field {
    fn options(&self) -> Options {
        match self.rule {
            Rule::Choice(rows) => rows,
            _ => &[],
        }
    }

    pub fn is_choice(&self) -> bool {
        !self.options().is_empty()
    }

    pub fn display(&self) -> String {
        self.options()
            .iter()
            .find(|o| o.0 == self.value)
            .map_or_else(|| self.value.clone(), |o| o.1.to_owned())
    }

    pub fn set(&mut self, value: &str) {
        self.value = value.to_owned();
        self.cursor = self.value.len();
        self.replace = !value.is_empty();
    }

    pub fn insert(&mut self, value: &str) -> Result<(), String> {
        if value.is_empty() || value.len() > 512 || !value.chars().all(printable) {
            return Err("Ingresá una sola línea de texto, sin caracteres de control.".into());
        }
        if self.is_choice() {
            if let Some(&(code, _)) = self
                .options()
                .iter()
                .find(|&&(code, label)| code == value || label.eq_ignore_ascii_case(value))
            {
                self.set(code);
                return Ok(());
            }
            return Err("Usá ← o → para cambiar la opción.".into());
        }
        if self.replace {
            self.set("");
        }
        if self.value.len() + value.len() > 512 {
            return Err("El campo admite hasta 512 bytes.".into());
        }
        self.value.insert_str(self.cursor, value);
        self.cursor += value.len();
        Ok(())
    }

    pub fn edit(&mut self, key: Code) -> Result<(), String> {
        if let Code::Char(c) = key {
            return self.insert(&c.to_string());
        }
        let opts = self.options();
        if !opts.is_empty() {
            let count = opts.len();
            let pos = opts
                .iter()
                .position(|o| o.0 == self.value)
                .unwrap_or_default();
            let next = match key {
                Code::Left => (pos + count - 1) % count,
                Code::Right => (pos + 1) % count,
                Code::Home => 0,
                Code::End => count - 1,
                _ => return Ok(()),
            };
            self.set(opts[next].0);
            return Ok(());
        }
        if self.replace && matches!(key, Code::Backspace | Code::Delete) {
            self.set("");
            return Ok(());
        }
        self.replace = false;
        let prior = self.value[..self.cursor]
            .char_indices()
            .next_back()
            .map_or(0, |c| c.0);
        let next = self.cursor
            + self.value[self.cursor..]
                .chars()
                .next()
                .map_or(0, char::len_utf8);
        match key {
            Code::Left => self.cursor = prior,
            Code::Right => self.cursor = next,
            Code::Backspace => {
                self.value.drain(prior..self.cursor);
                self.cursor = prior;
            }
            Code::Delete => {
                self.value.drain(self.cursor..next);
            }
            Code::Home => self.cursor = 0,
            Code::End => self.cursor = self.value.len(),
            _ => {}
        }
        Ok(())
    }

    pub fn validate(&self) -> Result<(), String> {
        self.checked().map(drop)
    }

    fn checked(&self) -> Result<String, String> {
        let value = self.value.trim();
        let err = |msg: &str| format!("{} · {msg}", self.label);
        if value.is_empty() {
            return Err(err("Completá este campo."));
        }
        if !value.chars().all(printable) {
            return Err(err("Texto no válido."));
        }
        let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        match self.rule {
            Rule::Choice(options) if !options.iter().any(|o| o.0 == value) => {
                return Err(err("Elegí una opción disponible."));
            }
            Rule::Date => {
                let mut normalized = value.to_owned();
                if value.is_ascii()
                    && value.len() == 10
                    && value.as_bytes()[2] == b'/'
                    && value.as_bytes()[5] == b'/'
                {
                    normalized = format!("{}{}{}", &value[6..], &value[3..5], &value[..2]);
                }
                if !digits(&normalized) || Date::parse(&normalized, CALENDAR).is_err() {
                    return Err(err("Usá una fecha válida, por ejemplo 31/12/2026."));
                }
                return Ok(normalized);
            }
            Rule::Integer(max)
                if !digits(value)
                    || !value.parse::<u32>().is_ok_and(|n| (1..=max).contains(&n)) =>
            {
                return Err(err(&format!("Ingresá un entero entre 1 y {max}.")));
            }
            Rule::Cuit | Rule::Document => {
                let number = value.replace(['-', '.', ' '], "");
                if number == "0" && matches!(self.rule, Rule::Document) {
                    return Ok(number);
                }
                if !digits(&number)
                    || !matches!(number.len(), 7 | 8 | 11)
                    || number.bytes().all(|c| c == b'0')
                {
                    return Err(err(
                        "Usá 7 u 8 dígitos para DNI u 11 para un identificador fiscal.",
                    ));
                }
                if matches!(self.rule, Rule::Cuit) && number.len() != 11 {
                    return Err(err("Ingresá los 11 dígitos."));
                }
                return Ok(number);
            }
            Rule::Price => {
                let normalized = value.replace(',', ".");
                let (whole, decimals) = normalized.split_once('.').unwrap_or((&normalized, "00"));
                if !digits(whole)
                    || !digits(decimals)
                    || decimals.len() > 2
                    || whole.len() > 13
                    || !normalized.bytes().any(|b| matches!(b, b'1'..=b'9'))
                {
                    return Err(err(
                        "Ingresá un importe positivo sin separadores de miles, por ejemplo 9500,50.",
                    ));
                }
                let whole = whole.trim_start_matches('0');
                return Ok(format!(
                    "{}.{decimals:0<2}",
                    if whole.is_empty() { "0" } else { whole }
                ));
            }
            _ => {}
        }
        Ok(value.to_owned())
    }
}

pub(super) struct Form {
    pub goal: Goal,
    pub fields: Vec<Field>,
    pub focus: usize,
    pub item: Option<usize>,
    pub source: String,
}

impl Form {
    pub fn new(goal: Goal, class: &str) -> Self {
        let alias = || {
            text(
                "alias",
                "Nombre",
                "Un nombre breve para reconocerlo.",
                Rule::Text,
            )
        };
        let description = || {
            text(
                "description",
                "Descripción",
                "Detalle del producto o servicio.",
                Rule::Text,
            )
        };
        let amount = || {
            text(
                "unit_price",
                "Precio unitario",
                "Pesos · sin IVA ni separadores de miles. Ej. 1200,50",
                Rule::Price,
            )
        };
        let doc = || {
            text(
                "document_number",
                "Documento",
                "DNI o identificador fiscal del receptor.",
                Rule::Document,
            )
        };
        let vat = || choice("vat_status", "Condición de IVA", VAT);
        let output = || {
            text(
                "path",
                "Archivo nuevo",
                "Escribí la ruta completa con extensión. No se ejecutan comandos.",
                Rule::Text,
            )
        };
        let fields = match goal {
            Goal::Setup => vec![
                alias(),
                text(
                    "issuer",
                    "CUIT del emisor",
                    "11 dígitos · usá datos ficticios para simular.",
                    Rule::Cuit,
                ),
                text(
                    "point",
                    "Punto de venta",
                    "Número entre 1 y 99998.",
                    Rule::Integer(99998),
                ),
                choice("class", "Clase", CLASS),
            ],
            Goal::Contact => vec![alias(), doc(), vat()],
            Goal::Template => vec![alias(), description(), amount()],
            Goal::Export => vec![choice("format", "Formato", FORMAT), output()],
            Goal::Pdf => vec![output()],
            Goal::Services => vec![text(
                "query",
                "Servicio",
                "Ingresá un nombre. Por ejemplo, wsfev1.",
                Rule::Text,
            )],
            Goal::Customer => {
                let mut fields = vec![
                    choice("receipt", "Comprobante", TYPE),
                    date("issue_date", "Fecha"),
                    text(
                        "customer_name",
                        "Receptor",
                        "Escribí un nombre o elegí en la agenda con F2.",
                        Rule::Text,
                    ),
                ];
                if class != "A" {
                    fields.push(choice(
                        "document_type",
                        "Tipo de documento",
                        if class == "C" { DOC_C } else { DOC },
                    ));
                }
                fields.extend([doc(), vat(), choice("concept", "Concepto", CONCEPT)]);
                fields
            }
            Goal::Dates => vec![
                date("start", "Desde"),
                date("end", "Hasta"),
                date("due", "Vencimiento de pago"),
            ],
            Goal::Item => {
                let mut quantity = text(
                    "quantity",
                    "Cantidad",
                    "Unidades enteras.",
                    Rule::Integer(u32::MAX),
                );
                quantity.set("1");
                let mut fields = vec![description(), quantity, amount()];
                if class != "C" {
                    fields.push(choice("vat", "Alícuota de IVA", TAX));
                }
                fields
            }
        };
        let mut form = Self {
            goal,
            fields,
            focus: 0,
            item: None,
            source: String::new(),
        };
        if class == "A" {
            form.put("vat_status", "1");
        }
        form
    }

    pub fn put(&mut self, name: &str, value: &str) {
        if let Some(field) = self.fields.iter_mut().find(|f| f.name == name) {
            field.set(value);
        }
    }

    pub fn prefill(&mut self, data: &Value) {
        for field in &mut self.fields {
            let s = read(data, field.name);
            if !s.is_empty() {
                field.set(&s);
            }
        }
    }

    pub fn values(&mut self) -> Result<Value, String> {
        let mut result = Value::Object(Default::default());
        for (n, field) in self.fields.iter().enumerate() {
            match field.checked() {
                Ok(value) => result[field.name] = value.into(),
                Err(error) => {
                    self.focus = n;
                    return Err(error);
                }
            }
        }
        if self.goal == Goal::Dates && result["start"].as_str() > result["end"].as_str() {
            self.focus = 1;
            return Err("La fecha final debe ser igual o posterior al inicio.".into());
        }
        if self.goal == Goal::Customer && self.source.is_empty() {
            let kind = result["document_type"].as_str().unwrap_or("80");
            let number = read(&result, "document_number");
            if kind == "99"
                && (number != "0"
                    || result["receipt"] != "0"
                    || result["concept"] != "1"
                    || result["vat_status"] != "5")
            {
                return Err("Sin identificar requiere factura C de productos, documento 0 y consumidor final.".into());
            }
            if kind != "99" && (number == "0" || (kind == "96") == (number.len() == 11)) {
                self.focus = self
                    .fields
                    .iter()
                    .position(|f| f.name == "document_number")
                    .unwrap_or(0);
                return Err("El número no corresponde al tipo de documento elegido.".into());
            }
        }
        Ok(result)
    }
}
