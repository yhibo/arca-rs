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
    Batch,
    IssuePdf,
    SimulatePdf,
    ExportContact,
    ExportInvoice(u8),
    Credit,
    Adjustment,
    Setup,
    Access,
    Promote,
    Series,
    Recent,
    Import,
    Simulate,
    Lookup,
    Rate,
    Backup,
    Identification,
    Contact,
    Printing,
    Draft,
    Proof,
    Template,
    Export,
    Pdf,
    Services,
    Customer,
    Foreign,
    Dates,
    Item,
}

impl Goal {
    pub(super) fn title(self) -> &'static str {
        match self {
            Self::Batch => "Lote de comprobantes  /  Importar JSON",
            Self::IssuePdf => "Enviar y guardar PDF",
            Self::SimulatePdf => "Simular y guardar PDF",
            Self::ExportContact => "Agenda  /  Cliente del exterior",
            Self::ExportInvoice(1) => "Factura E  /  Bienes",
            Self::ExportInvoice(2) => "Factura E  /  Servicios",
            Self::ExportInvoice(_) => "Factura E  /  Otras exportaciones",
            Self::Credit => "Factura de crédito MiPyME",
            Self::Adjustment => "Nota vinculada",
            Self::Setup => "Nuevo perfil",
            Self::Promote => "Nuevo perfil de producción",
            Self::Access => "Vincular archivos privados",
            Self::Import => "Importar comprobante JSON",
            Self::Simulate => "Monotributo  /  Simular en este equipo",
            Self::Recent => "ARCA  /  Últimos comprobantes",
            Self::Series => "ARCA  /  Numeración",
            Self::Lookup => "ARCA  /  Consultar comprobante",
            Self::Rate => "ARCA  /  Cotización",
            Self::Backup => "Crear respaldo privado",
            Self::Identification => "Consumidor final sin identificar",
            Self::Printing => "Impresión del perfil activo",
            Self::Draft => "Guardar borrador JSON sin emitir",
            Self::Proof => "Vista previa en PDF sin emitir",
            Self::Contact => "Agregar a la agenda",
            Self::Template => "Guardar plantilla",
            Self::Export => "Exportar comprobantes",
            Self::Pdf => "Guardar PDF",
            Self::Services => "Buscar servicios",
            Self::Customer => "Comprobante  /  Receptor",
            Self::Foreign => "Comprobante  /  Moneda extranjera",
            Self::Dates => "Comprobante  /  Período de servicio",
            Self::Item => "Comprobante  /  Concepto",
        }
    }
}

pub(super) type Options = &'static [(&'static str, &'static str)];
const ENVIRONMENTS: Options = &[
    ("production", "Producción"),
    ("homologation", "Homologación"),
    ("sandbox", "Simulación local"),
];
const SERVICE: Options = &[
    ("wsfev1", "Facturación WSFE"),
    ("wsfexv1", "Exportación WSFEX"),
    ("wsfecred", "Crédito electrónico"),
    ("ws_sr_constancia_inscripcion", "Constancia de inscripción"),
    ("wscdc", "Constatación WSCDC"),
];
const ACTIVITY: Options = &[("services", "Servicios"), ("goods", "Venta de bienes")];
const ENCRYPTION: Options = &[("1", "Cifrada"), ("0", "Sin cifrar")];
const PAPER: Options = &[
    ("a4", "A4"),
    ("58", "Térmico 58 mm"),
    ("80", "Térmico 80 mm"),
];
const ATTESTATION: Options = &[
    ("0", "Revisar datos del receptor"),
    ("1", "Confirmo que no corresponde identificarlo"),
];
const CLASS: Options = &[("C", "C"), ("B", "B"), ("A", "A")];
const TYPE: Options = &[("0", "Factura"), ("1", "Recibo")];
pub(super) const VAT: Options = &[
    ("5", "Consumidor final"),
    ("1", "Responsable inscripto"),
    ("6", "Monotributista"),
    ("4", "Exento"),
    ("7", "No categorizado"),
    ("15", "No alcanzado"),
    ("8", "Proveedor del exterior"),
    ("9", "Cliente del exterior"),
    ("10", "IVA liberado"),
    ("13", "Monotributista social"),
    ("16", "Trabajador independiente promovido"),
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
pub(super) const DOC_C: Options = &[
    ("96", "DNI"),
    ("80", "CUIT"),
    ("86", "CUIL"),
    ("87", "CDI"),
    ("99", "Sin identificar · 0"),
];
pub(super) const CONCEPT: Options = &[
    ("1", "Productos"),
    ("2", "Servicios"),
    ("3", "Productos y servicios"),
];
const FORMAT: Options = &[("csv", "CSV"), ("json", "JSON")];

#[derive(Clone, Copy)]
enum Rule {
    Text,
    OptionalText,
    Choice(Options),
    Date,
    Price,
    Amount,
    OptionalAmount,
    Integer(u32),
    Document,
    Cuit,
    Cbu,
    ExportId,
    Path,
    Code,
    ExchangeRate,
    Closures,
    OptionalDate,
}

pub(super) struct Field {
    pub name: &'static str,
    pub label: &'static str,
    pub hint: &'static str,
    pub value: String,
    pub cursor: usize,
    pub replace: bool,
    pub edited: bool,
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
        edited: false,
        rule,
    }
}

fn choice(name: &'static str, label: &'static str, options: Options) -> Field {
    let mut field = text(
        name,
        label,
        "Enter abre las opciones. ← → cambian el valor.",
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

fn export_contact_fields() -> [Field; 4] {
    [
        text(
            "customer_name",
            "Receptor",
            "Nombre o razón social del comprador del exterior.",
            Rule::Text,
        ),
        text(
            "customer_id",
            "ID del receptor",
            "Identificador tributario en el país de destino.",
            Rule::ExportId,
        ),
        text(
            "destination",
            "Destino",
            "Código del país según el catálogo WSFEX.",
            Rule::Integer(999),
        ),
        text(
            "address",
            "Domicilio",
            "Domicilio del comprador en el exterior.",
            Rule::Text,
        ),
    ]
}

fn export_fields(kind: u8) -> Vec<Field> {
    let mut unit = text(
        "unit",
        "Unidad WSFEX",
        "Código del catálogo WSFEX. 7 para unidades.",
        Rule::Integer(98),
    );
    unit.set("7");
    let mut currency = text(
        "currency",
        "Moneda",
        "Código de tres caracteres. Por ejemplo, DOL o PES.",
        Rule::Code,
    );
    currency.set("DOL");
    let mut fields = vec![date("issue_date", "Fecha de emisión")];
    fields.extend(export_contact_fields());
    fields.extend([
        choice(
            "language",
            "Idioma",
            &[("1", "Español"), ("2", "Inglés"), ("3", "Portugués")],
        ),
        unit,
        currency,
        text(
            "rate",
            "Cotización",
            "Pesos por unidad de moneda. Si elegiste PES, ingresá 1.",
            Rule::ExchangeRate,
        ),
        text(
            "payment",
            "Forma de pago",
            "Indicá la condición de pago acordada.",
            Rule::Text,
        ),
    ]);
    if kind == 1 {
        fields.extend([
            text(
                "incoterms",
                "Incoterm",
                "Tres letras del catálogo WSFEX. Por ejemplo, FOB.",
                Rule::Code,
            ),
            text(
                "incoterms_description",
                "Detalle Incoterm",
                "Opcional. Hasta 20 caracteres.",
                Rule::OptionalText,
            ),
            text(
                "permits",
                "Permisos de embarque",
                "ID/destino separados por comas o SIN si no hay permisos.",
                Rule::Text,
            ),
        ]);
    } else {
        fields.push(date("payment_date", "Fecha de pago"));
    }
    fields
}

fn recipient_fields(class: &str, credit: bool) -> Vec<Field> {
    let vat: Options = match (class, credit) {
        ("A", true) => &[("1", "Responsable inscripto"), ("6", "Monotributista")],
        ("B", true) => &[("4", "Exento")],
        (_, true) => &[
            ("1", "Responsable inscripto"),
            ("6", "Monotributista"),
            ("4", "Exento"),
        ],
        ("A", false) => &[
            ("1", "Responsable inscripto"),
            ("6", "Monotributista"),
            ("13", "Monotributista social"),
            ("16", "Trabajador independiente promovido"),
        ],
        ("B", false) => &[
            ("5", "Consumidor final"),
            ("4", "Exento"),
            ("7", "No categorizado"),
            ("15", "No alcanzado"),
            ("8", "Proveedor del exterior"),
            ("9", "Cliente del exterior"),
            ("10", "IVA liberado"),
        ],
        _ => VAT,
    };
    let mut fields = if credit || class == "A" {
        vec![text(
            "document_number",
            "CUIT del receptor",
            "Ingresá los 11 dígitos de la CUIT.",
            Rule::Cuit,
        )]
    } else {
        vec![
            choice(
                "document_type",
                "Tipo de documento",
                if class == "C" { DOC_C } else { DOC },
            ),
            text(
                "document_number",
                "Documento",
                "DNI o identificador fiscal del receptor.",
                Rule::Document,
            ),
        ]
    };
    fields.push(choice("vat_status", "Condición de IVA", vat));
    fields
}

fn credit_fields(class: &str) -> Vec<Field> {
    let mut fields = vec![
        date("issue_date", "Fecha de emisión"),
        text(
            "customer_name",
            "Receptor",
            "Nombre o razón social del comprador.",
            Rule::Text,
        ),
    ];
    fields.extend(recipient_fields(class, true));
    fields.extend([
        choice("concept", "Concepto", CONCEPT),
        date("due", "Vencimiento de pago"),
        text(
            "cbu",
            "CBU del emisor",
            "Ingresá los 22 dígitos de la CBU en pesos.",
            Rule::Cbu,
        ),
        choice(
            "channel",
            "Circulación",
            &[
                ("ADC", "Agente de depósito colectivo"),
                ("SCA", "Circulación abierta"),
            ],
        ),
        choice(
            "owner_verified",
            "Titular de la CBU",
            &[
                ("0", "Pendiente de verificar"),
                ("1", "Verifiqué que es del emisor"),
            ],
        ),
        choice(
            "no_delivery_notes",
            "Remitos",
            &[
                ("0", "Pendiente de verificar"),
                ("1", "Confirmo que no hay remitos"),
            ],
        ),
    ]);
    fields
}

impl Field {
    pub(super) fn options(&self) -> Options {
        match self.rule {
            Rule::Choice(rows) => rows,
            _ => &[],
        }
    }

    pub fn accepts(&self, code: &str) -> bool {
        self.options().iter().any(|&(id, _)| id == code)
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

    pub fn review(&self) -> String {
        match self.rule {
            Rule::Cuit | Rule::Document => {
                super::view::masked(&self.value.replace(['-', '.', ' '], ""))
            }
            Rule::Path => "Ruta seleccionada".into(),
            Rule::Cbu | Rule::ExportId => super::view::private_id(&self.value),
            _ => self.display(),
        }
    }

    pub fn set(&mut self, value: &str) {
        self.value = value.to_owned();
        self.cursor = self.value.len();
        self.replace = !value.is_empty();
    }

    pub fn clear(&mut self) {
        self.set("");
        self.edited = true;
    }

    pub fn insert(&mut self, value: &str) -> Result<(), String> {
        if matches!(self.rule, Rule::Path)
            && (value.contains("-----BEGIN") || value.contains("PRIVATE KEY"))
        {
            return Err("Ingresá la ruta de un archivo. No pegues material de firma.".into());
        }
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
            return Err("Ingresá el código completo o elegí una opción con Enter.".into());
        }
        if self.replace {
            self.set("");
        }
        if self.value.len() + value.len() > 512 {
            return Err("El campo admite hasta 512 bytes.".into());
        }
        self.edited = true;
        self.value.insert_str(self.cursor, value);
        self.cursor += value.len();
        Ok(())
    }

    pub fn edit(&mut self, key: Code) -> Result<(), String> {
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
        if let Code::Char(c) = key {
            return self.insert(&c.to_string());
        }
        if matches!(key, Code::Backspace | Code::Delete) {
            self.edited = true;
            if self.replace {
                self.clear();
                return Ok(());
            }
        }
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
            _ => return Ok(()),
        }
        self.replace = false;
        Ok(())
    }

    pub fn validate(&self) -> Result<(), String> {
        self.checked().map(drop)
    }

    fn checked(&self) -> Result<String, String> {
        let value = self.value.trim();
        let err = |msg: &str| format!("{} · {msg}", self.label);
        if value.is_empty()
            && matches!(
                self.rule,
                Rule::OptionalDate | Rule::OptionalAmount | Rule::OptionalText | Rule::Closures
            )
        {
            return Ok(String::new());
        }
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
            Rule::Cbu if !crate::billing::valid_cbu(value) => {
                return Err(err(
                    "Verificá los 22 dígitos de la CBU y sus dígitos de control.",
                ));
            }
            Rule::ExchangeRate => {
                let normalized = value.replace(',', ".");
                if !crate::billing::positive_rate(&normalized) {
                    return Err(err(
                        "Usá una cotización positiva de hasta cuatro enteros y seis decimales.",
                    ));
                }
                return Ok(normalized);
            }
            Rule::Closures => {
                let mut closed = std::collections::BTreeSet::new();
                for day in value.split(',').map(str::trim) {
                    if crate::billing::date(day).is_err() || !closed.insert(day) {
                        return Err(err("Usá fechas AAAAMMDD sin repetir, separadas por comas."));
                    }
                }
                return Ok(closed.into_iter().collect::<Vec<_>>().join(","));
            }
            Rule::Code => {
                if value.len() != 3 || !value.bytes().all(|b| b.is_ascii_alphanumeric()) {
                    return Err(err("Indicá tres caracteres. Ejemplo DOL."));
                }
                return Ok(value.to_ascii_uppercase());
            }
            Rule::Path if !std::path::Path::new(value).is_absolute() => {
                return Err(err("Usá una ruta absoluta al archivo privado."));
            }
            Rule::Date | Rule::OptionalDate => {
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
            Rule::Price | Rule::Amount | Rule::OptionalAmount => {
                let normalized = value.replace(',', ".");
                let (whole, decimals) = normalized.split_once('.').unwrap_or((&normalized, "00"));
                if !digits(whole)
                    || !digits(decimals)
                    || decimals.len() > 2
                    || whole.len() > 13
                    || (matches!(self.rule, Rule::Price)
                        && !normalized.bytes().any(|b| matches!(b, b'1'..=b'9')))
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
                choice("environment", "Ambiente", ENVIRONMENTS),
                text(
                    "alias",
                    "Nombre de perfil",
                    "Un alias único. Aparecerá como emisor sugerido.",
                    Rule::Text,
                ),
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
            Goal::Promote => vec![
                alias(),
                text(
                    "point",
                    "Punto de venta",
                    "Punto de venta de producción habilitado para el servicio.",
                    Rule::Integer(99998),
                ),
            ],
            Goal::Access => vec![
                text(
                    "cert",
                    "Certificado PEM",
                    "Ruta absoluta al certificado de este ambiente.",
                    Rule::Path,
                ),
                text(
                    "key",
                    "Clave privada PEM",
                    "Solo la ruta absoluta a tu clave PEM.",
                    Rule::Path,
                ),
                choice("encrypted", "Protección", ENCRYPTION),
                choice("service", "Servicio", SERVICE),
            ],
            Goal::Series | Goal::Recent => {
                let mut kind = text(
                    "voucher_type",
                    "Tipo",
                    "Código de ARCA. Ej. 1, 6 u 11 para facturas A, B o C.",
                    Rule::Integer(u16::MAX.into()),
                );
                kind.set(match class {
                    "A" => "1",
                    "B" => "6",
                    _ => "11",
                });
                let mut fields = vec![kind];
                if goal == Goal::Recent {
                    let mut count = text(
                        "count",
                        "Cantidad",
                        "Los últimos 1 a 50 de la serie elegida.",
                        Rule::Integer(50),
                    );
                    count.set("5");
                    fields.push(count);
                }
                fields
            }
            Goal::Lookup => vec![text(
                "id",
                "Referencia",
                "PUNTO-NÚMERO o TIPO-PUNTO-NÚMERO del perfil.",
                Rule::Text,
            )],
            Goal::Rate => {
                let mut code = text(
                    "currency",
                    "Moneda",
                    "Código de ARCA, por ejemplo DOL.",
                    Rule::Code,
                );
                code.set("DOL");
                vec![
                    code,
                    text(
                        "date",
                        "Fecha opcional",
                        "AAAAMMDD o DD/MM/AAAA. En blanco para la última.",
                        Rule::OptionalDate,
                    ),
                ]
            }
            Goal::Batch => vec![text(
                "path",
                "Archivo JSON",
                "Ruta a un arreglo de 1 a 100 comprobantes. Se leerá una vez.",
                Rule::Text,
            )],
            Goal::ExportContact => {
                let mut fields = vec![alias()];
                fields.extend(export_contact_fields());
                fields
            }
            Goal::ExportInvoice(kind) => export_fields(kind),
            Goal::Credit => credit_fields(class),
            Goal::Adjustment => vec![
                date("issue_date", "Fecha de emisión"),
                choice(
                    "annulment",
                    "Anulación",
                    &[("0", "Ajuste sin anular"), ("1", "Solicitar anulación")],
                ),
            ],
            Goal::Import => vec![text(
                "path",
                "Archivo JSON",
                "Ruta a un comprobante. Se leerá una sola vez.",
                Rule::Text,
            )],
            Goal::Simulate => vec![
                choice("activity", "Actividad", ACTIVITY),
                text(
                    "income",
                    "Ingresos anuales",
                    "Importe en pesos, sin separadores de miles.",
                    Rule::Amount,
                ),
                text(
                    "rent",
                    "Alquiler anual",
                    "Pesos. Dejá en blanco si no conocés el valor.",
                    Rule::OptionalAmount,
                ),
                text(
                    "area",
                    "Superficie en m²",
                    "Opcional. El valor vacío no se toma como cero.",
                    Rule::OptionalAmount,
                ),
                text(
                    "energy",
                    "Energía en kWh",
                    "Opcional. Ingresá el consumo anual.",
                    Rule::OptionalAmount,
                ),
                text(
                    "unit_price",
                    "Precio máximo",
                    "Solo bienes. Precio máximo de venta por unidad.",
                    Rule::OptionalAmount,
                ),
            ],
            Goal::Backup => vec![output()],
            Goal::Identification => vec![choice("attest", "Identificación", ATTESTATION)],
            Goal::Contact => vec![
                alias(),
                choice("document_type", "Tipo de documento", DOC_C),
                doc(),
                vat(),
                text(
                    "name",
                    "Razón social",
                    "Opcional. Si lo dejás vacío, se imprime el alias.",
                    Rule::OptionalText,
                ),
                text(
                    "address",
                    "Domicilio",
                    "Opcional. Se copia al elegir el cliente.",
                    Rule::OptionalText,
                ),
                text(
                    "email",
                    "Correo",
                    "Opcional. Solo para buscarlo en la agenda.",
                    Rule::OptionalText,
                ),
                text(
                    "payment_terms",
                    "Condición de venta",
                    "Opcional. Se propone al facturar a este cliente.",
                    Rule::OptionalText,
                ),
                text(
                    "note",
                    "Nota al pie",
                    "Opcional. Se propone al facturar a este cliente.",
                    Rule::OptionalText,
                ),
            ],
            Goal::Printing => vec![
                text(
                    "issuer_name",
                    "Razón social",
                    "Se imprime en lugar del alias del perfil.",
                    Rule::Text,
                ),
                text(
                    "issuer_address",
                    "Domicilio",
                    "Opcional. Domicilio comercial del emisor.",
                    Rule::OptionalText,
                ),
                text(
                    "issuer_vat",
                    "Condición IVA",
                    "Opcional. Indicá la condición del emisor.",
                    Rule::OptionalText,
                ),
                text(
                    "gross_income",
                    "Ingresos Brutos",
                    "Opcional. Número o leyenda de la inscripción.",
                    Rule::OptionalText,
                ),
                text(
                    "activity_start",
                    "Inicio de actividades",
                    "Opcional. Usá AAAAMMDD.",
                    Rule::OptionalDate,
                ),
                text(
                    "payment_terms",
                    "Condición de venta",
                    "Opcional. Se puede cambiar por comprobante.",
                    Rule::OptionalText,
                ),
                text(
                    "note",
                    "Nota al pie",
                    "Opcional. Se imprime en los nuevos comprobantes.",
                    Rule::OptionalText,
                ),
                choice("paper", "Papel", PAPER),
            ],
            Goal::Draft => vec![output()],
            Goal::Template => vec![alias(), description(), amount()],
            Goal::Export => vec![choice("format", "Formato", FORMAT), output()],
            Goal::Pdf | Goal::Proof | Goal::IssuePdf | Goal::SimulatePdf => {
                vec![choice("paper", "Papel", PAPER), output()]
            }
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
                fields.extend(recipient_fields(class, false));
                fields.extend([
                    choice("concept", "Concepto", CONCEPT),
                    text(
                        "customer_address",
                        "Domicilio del receptor",
                        "Opcional. Revisá el domicilio si cambiaste el receptor.",
                        Rule::OptionalText,
                    ),
                    text(
                        "payment_terms",
                        "Condición de venta",
                        "Opcional. Se aplica solo a este comprobante.",
                        Rule::OptionalText,
                    ),
                    text(
                        "note",
                        "Nota al pie",
                        "Opcional. Revisá el texto que figurará en el PDF.",
                        Rule::OptionalText,
                    ),
                ]);
                let mut currency = text(
                    "currency",
                    "Moneda",
                    "Código de tres caracteres. PES para pesos o DOL para dólares.",
                    Rule::Code,
                );
                currency.set("PES");
                fields.push(currency);
                fields
            }
            Goal::Foreign => vec![
                text(
                    "rate",
                    "Cotización",
                    "Importe en pesos por unidad. Hasta seis decimales.",
                    Rule::ExchangeRate,
                ),
                choice(
                    "same_currency",
                    "Pago",
                    &[("1", "Misma moneda"), ("0", "Otra moneda")],
                ),
                text(
                    "closures",
                    "Cierres cambiarios",
                    "Fechas AAAAMMDD separadas por comas. Omití los fines de semana.",
                    Rule::Closures,
                ),
                choice(
                    "checked",
                    "Calendario",
                    &[
                        ("0", "Revisar fecha y cierres"),
                        ("1", "Revisé la cotización y los cierres"),
                    ],
                ),
            ],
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
                if matches!(class, "A" | "B") {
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
        if matches!(goal, Goal::Customer | Goal::Credit) && matches!(class, "A" | "B") {
            let mut select = choice(
                "invoice_class",
                "Clase del comprobante",
                &[("A", "A"), ("B", "B")],
            );
            select.hint = "Solo este borrador. Al cambiar de clase, revisá documento e IVA.";
            select.set(class);
            form.fields.insert(0, select);
        } else if class == "A" {
            form.put("vat_status", "1");
        }
        form
    }

    pub(super) fn invoice_class(&self) -> Option<&str> {
        self.fields
            .first()
            .filter(|f| f.name == "invoice_class")
            .map(|f| f.value.as_str())
    }

    // All four entry points (arrow keys, menu, paste, line reader) must change
    // the receiver controls together. Never reinterpret a DNI or CUIT under
    // the new class without asking for identification again.
    pub(super) fn edit_current(
        &mut self,
        edit: impl FnOnce(&mut Field) -> Result<(), String>,
    ) -> Result<(), String> {
        let field = &mut self.fields[self.focus];
        let before = (field.name == "invoice_class").then(|| field.value.clone());
        edit(field)?;
        if let Some(previous) = before
            && field.value != previous
        {
            let replacement = recipient_fields(&field.value, self.goal == Goal::Credit);
            let first = self
                .fields
                .iter()
                .position(|f| matches!(f.name, "document_type" | "document_number"))
                .ok_or("Falta el documento del receptor.")?;
            let last = self
                .fields
                .iter()
                .position(|f| f.name == "vat_status")
                .ok_or("Falta la condición de IVA.")?;
            self.fields.splice(first..=last, replacement);
        }
        Ok(())
    }

    pub(super) fn can_pick_contact(&self) -> bool {
        matches!(
            self.goal,
            Goal::Customer | Goal::Credit | Goal::ExportInvoice(_)
        ) && self.source.is_empty()
    }

    pub fn issuer(&mut self, name: &str) {
        let mut issuer = text(
            "issuer_name",
            "Emisor",
            "Nombre o razón social que aparecerá en el PDF.",
            Rule::Text,
        );
        issuer.set(name);
        self.fields.push(issuer);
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
        if self.goal == Goal::Credit {
            for (name, message) in [
                (
                    "owner_verified",
                    "Verificá que la CBU esté a nombre del emisor.",
                ),
                (
                    "no_delivery_notes",
                    "Confirmá que la operación no tiene remitos asociados.",
                ),
            ] {
                if result[name] != "1" {
                    self.focus = self
                        .fields
                        .iter()
                        .position(|field| field.name == name)
                        .unwrap_or(0);
                    return Err(message.into());
                }
            }
        }
        if self.goal == Goal::Simulate
            && result["activity"] == "services"
            && result["unit_price"] != ""
        {
            self.focus = self.fields.len() - 1;
            return Err(
                "El precio máximo solo se usa para venta de bienes. Dejalo en blanco.".into(),
            );
        }
        if self.goal == Goal::Foreign && result["checked"] != "1" {
            self.focus = self.fields.len() - 1;
            return Err("Revisá la cotización y los cierres cambiarios antes de continuar.".into());
        }
        if self.goal == Goal::Identification && result["attest"] != "1" {
            return Err(
                "Volvé con Esc para identificar al receptor o confirmá con → si corresponde."
                    .into(),
            );
        }
        if self.goal == Goal::Dates && result["start"].as_str() > result["end"].as_str() {
            self.focus = 1;
            return Err("La fecha final debe ser igual o posterior al inicio.".into());
        }
        if self.goal == Goal::Contact {
            for (key, limit) in [("payment_terms", 120), ("note", 200)] {
                if read(&result, key).len() > limit {
                    self.focus = self.fields.iter().position(|f| f.name == key).unwrap_or(0);
                    return Err(format!(
                        "{} admite hasta {limit} bytes.",
                        self.fields[self.focus].label
                    ));
                }
            }
        }
        if self.goal == Goal::Contact || (self.goal == Goal::Customer && self.source.is_empty()) {
            let kind = result["document_type"].as_str().unwrap_or("80");
            let number = read(&result, "document_number");
            // Repeats lock the currency in the draft, outside this form.
            // submit_invoice checks the effective currency before advancing.
            if kind == "99" {
                if let Some(index) = self.fields.iter().position(|field| match field.name {
                    "receipt" => result["receipt"] != "0",
                    "document_number" => number != "0",
                    "vat_status" => result["vat_status"] != "5",
                    "concept" => result["concept"] != "1",
                    "currency" => result["currency"] != "PES",
                    _ => false,
                }) {
                    self.focus = index;
                    return Err(if self.goal == Goal::Contact {
                        "Sin identificar requiere documento 0 y consumidor final.".into()
                    } else {
                        "Sin identificar requiere factura C de productos en pesos, documento 0 y consumidor final.".into()
                    });
                }
            } else if number == "0" || (kind == "96") == (number.len() == 11) {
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

#[cfg(test)]
mod tests {
    use super::{Code, Form, Goal, Rule, TAX, VAT, choice, text};

    #[test]
    fn choices_accept_complete_codes_without_applying_individual_digits() {
        for (options, code) in [(VAT, "15"), (TAX, "10.5")] {
            let mut field = choice("vat", "IVA", options);
            for digit in code.chars() {
                field.edit(Code::Char(digit)).unwrap();
                assert_eq!(field.value, options[0].0);
            }
            field.insert(code).unwrap();
            assert_eq!(field.value, code);
        }
    }

    #[test]
    fn ignored_keys_preserve_replacement_of_prefilled_text() {
        let mut field = text("name", "Nombre", "", Rule::Text);
        field.set("Ejemplo");
        field.edit(Code::PageDown).unwrap();
        field.edit(Code::Char('A')).unwrap();
        assert_eq!(field.value, "A");
    }

    #[test]
    fn unidentified_recipient_focuses_the_first_incompatible_field() {
        for goal in [Goal::Contact, Goal::Customer] {
            let mut form = Form::new(goal, "C");
            form.put("alias", "Ejemplo");
            form.put("customer_name", "Ejemplo");
            form.put("document_type", "99");
            form.put("document_number", "12345678");
            form.put("vat_status", "1");
            form.put("currency", "DOL");
            assert!(form.values().is_err());
            assert_eq!(form.fields[form.focus].name, "document_number");
            form.put("document_number", "0");
            assert!(form.values().is_err());
            assert_eq!(form.fields[form.focus].name, "vat_status");
            form.put("vat_status", "5");
            if goal == Goal::Customer {
                assert!(form.values().is_err());
                assert_eq!(form.fields[form.focus].name, "currency");
                form.put("currency", "pes");
            }
            form.values().unwrap();
        }
    }
}
