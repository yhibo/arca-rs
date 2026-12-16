//! Profile-scoped operations, onboarding and explicit read-only ARCA actions.
use super::{
    App, Form, Goal, Intent, Kind, Menu, Response, Screen, Table, Value, args, read, view,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Hub {
    Tutorial,
    Queries,
    Special,
    ExportContact,
}

const fn entry(key: char, title: &'static str, hint: &'static str) -> Menu {
    Menu { key, title, hint }
}

const GUIDE: &[Menu] = &[
    entry(
        'n',
        "1  Perfil de prueba",
        "Creá un perfil de homologación con su propio punto de venta.",
    ),
    entry(
        'v',
        "2  Vincular WSAA",
        "Asociá wsfe en WSASS y vinculá el certificado de homologación.",
    ),
    entry(
        'l',
        "3  Consultas",
        "Comprobá el punto de venta, las actividades y la serie.",
    ),
    entry(
        'f',
        "4  Primera factura",
        "Usá datos de prueba. Revisá el total antes de enviar a homologación.",
    ),
    entry(
        'c',
        "5  Resultado y PDF",
        "Abrí el comprobante. P guarda el PDF y X concilia un pendiente.",
    ),
    entry(
        'p',
        "6  Ir a producción",
        "Creá otro perfil. Vinculá su certificado y verificá su propio punto.",
    ),
    entry(
        'g',
        "Cambiar de perfil",
        "Si ya tenés un perfil, elegilo en la lista.",
    ),
];

const QUERIES: &[Menu] = &[
    entry(
        'i',
        "Verificar perfil",
        "Revisar WSAA, el punto, las actividades y la numeración.",
    ),
    entry(
        'p',
        "Puntos de venta",
        "Ver punto, tipo de emisión, bloqueo y fecha de baja.",
    ),
    entry(
        'a',
        "Actividades",
        "Ver códigos de actividad, descripción y orden.",
    ),
    entry(
        'n',
        "Numeración",
        "Consultar el último autorizado por tipo de comprobante.",
    ),
    entry(
        'u',
        "Últimos comprobantes",
        "Consultar la serie en ARCA sin cambiar el registro local.",
    ),
    entry(
        'c',
        "Comprobante por ID",
        "Consultar en ARCA sin cambiar el registro local.",
    ),
    entry(
        'd',
        "Mi constancia",
        "Consultar la constancia de inscripción del emisor.",
    ),
    entry(
        't',
        "Cotización",
        "Consultar una moneda y, si querés, una fecha.",
    ),
    entry(
        's',
        "Estado de servicios",
        "Comprobar disponibilidad sin credenciales.",
    ),
    entry(
        'v',
        "Credenciales",
        "Cómo vincular el certificado y la clave de este ambiente.",
    ),
];

const SPECIAL: &[Menu] = &[
    entry(
        'e',
        "Factura E · Servicios",
        "Servicios al exterior. Indicá destino, moneda y fecha de pago.",
    ),
    entry(
        'b',
        "Factura E · Bienes",
        "Venta de bienes. Requiere Incoterm y declaración de permisos.",
    ),
    entry(
        'o',
        "Factura E · Otras",
        "Otras exportaciones. Usá el tipo 4 de WSFEX solo si corresponde.",
    ),
    entry(
        'm',
        "Crédito MiPyME",
        "Elegí la clase según el perfil. Verificá la CBU, el canal y el vencimiento.",
    ),
    entry(
        'c',
        "Nota sobre una factura",
        "Abrí el original. N para crédito, D para débito.",
    ),
    entry(
        'j',
        "Desde JSON",
        "Importá un comprobante completo para revisarlo.",
    ),
];

impl Hub {
    pub(super) fn entries(self) -> &'static [Menu] {
        match self {
            Self::Tutorial => GUIDE,
            Self::Queries => QUERIES,
            Self::Special => SPECIAL,
            Self::ExportContact => &SPECIAL[..3],
        }
    }
}

impl App<'_> {
    pub(super) fn remote(&self) -> bool {
        matches!(
            self.summary["environment"].as_str(),
            Some("production" | "homologation")
        ) && !read(&self.summary, "profile").is_empty()
    }

    pub(super) fn connected(&self) -> bool {
        self.remote() && self.summary["credentials_configured"] == true
    }

    // The active alias can change between keystrokes. Even a local invoice
    // number can refer to a different taxpayer in another terminal's profile.
    pub(super) fn scoped(&mut self, action: &[String]) -> Response {
        let local_scope = matches!(
            action.first().map(String::as_str),
            Some("invoice" | "contacts" | "templates" | "export")
        );
        if !self.remote() && !local_scope {
            // Global commands, including demo health checks, need no profile.
            return (self.dispatch)(action);
        }
        let alias = read(&self.summary, "profile");
        if alias.is_empty() {
            return Err("Elegí un perfil con G antes de continuar.".into());
        }
        let mut command = args(&["--profile", &alias]);
        command.extend_from_slice(action);
        let value = (self.dispatch)(&command)?;
        if !action.first().is_some_and(|cmd| cmd == "promote")
            && value.get("environment").is_some()
            && value["environment"] != self.summary["environment"]
        {
            return Err("El ambiente cambió. Actualizá el perfil con R antes de continuar.".into());
        }
        Ok(value)
    }

    pub(super) fn reload(&mut self) -> Result<(), String> {
        self.summary = (self.dispatch)(&args(&["summary"]))?;
        self.home();
        self.notice = "Resumen actualizado desde el registro local.".into();
        Ok(())
    }

    pub(super) fn hub(&mut self, area: Hub) {
        let selected = if area == Hub::Tutorial && self.summary["environment"] == "homologation" {
            if !self.connected() {
                1
            } else if self.summary["invoice_count"].as_u64().unwrap_or_default() > 0 {
                4
            } else {
                2
            }
        } else {
            0
        };
        self.stack.push(Screen::Hub(area, selected));
    }

    pub(super) fn access(&mut self) -> Result<(), String> {
        if !self.remote() {
            return Err(
                "Elegí un perfil de producción o de homologación para vincular WSAA.".into(),
            );
        }
        let prereq = if self.summary["environment"] == "production" {
            "Usá un certificado de producción con el servicio de facturación autorizado para el emisor."
        } else {
            "Asociá el certificado de prueba a wsfe en WSASS para este emisor."
        };
        self.page("Acceso  /  WSAA", args(&[
            prereq, "",
            "V  Vincular archivos",
            "Indicá las rutas del certificado y la clave PEM. Nunca pegues el contenido de esos archivos.",
            "",
            "CLAVE CIFRADA",
            "La consola interactiva pedirá la contraseña en una pantalla aparte, sin mostrarla, antes de cada operación que use tu clave. Nunca la escribas en el formulario.",
            "En modo lineal, realizá estas operaciones desde otra terminal. Consultá arca login --help y usá --encrypted con la contraseña de tu gestor por entrada estándar.",
            "",
            "R  Volver al inicio y actualizar el perfil local.",
        ]), Intent::Access, Value::Null);
        Ok(())
    }

    pub(super) fn select_hub(&mut self, area: Hub, key: char) -> Result<(), String> {
        if !area.entries().iter().any(|item| item.key == key) {
            return Ok(());
        }
        if matches!(area, Hub::Special | Hub::ExportContact) {
            return self.begin_special(key);
        }
        if area == Hub::Tutorial {
            match key {
                'p' if self.summary["environment"] == "homologation" && self.remote() => {
                    self.form(Goal::Promote);
                    return Ok(());
                }
                'n' | 'p' => {
                    let mut form = Form::new(Goal::Setup, "");
                    form.put(
                        "environment",
                        if key == 'p' {
                            "production"
                        } else {
                            "homologation"
                        },
                    );
                    self.stack.push(Screen::Form(form));
                    return Ok(());
                }
                'g' => return self.open('g'),
                _ if self.summary["environment"] != "homologation" || !self.remote() => {
                    return Err("La guía es de prueba. Elegí un perfil de homologación con G o crealo con N.".into());
                }
                'v' => return self.access(),
                _ => return self.open(key),
            }
        }
        if key == 's' && self.remote() {
            return self.list(Kind::Health);
        }
        if key == 'v' || !self.connected() {
            return self.access();
        }
        match key {
            'i' => self.query(&["readiness"])?,
            'p' => self.list(Kind::Points)?,
            'a' => self.list(Kind::Activities)?,
            'n' => self.form(Goal::Series),
            'u' => self.form(Goal::Recent),
            'c' => self.form(Goal::Lookup),
            'd' => self.query(&["taxpayer", "lookup", "self"])?,
            't' => self.form(Goal::Rate),
            _ => {}
        }
        Ok(())
    }

    pub(super) fn current_category(&mut self) -> Result<(), String> {
        if !self.connected() {
            return Err(
                "Para consultar tu categoría en ARCA, vinculá un perfil desde L → V.".into(),
            );
        }
        self.check_profile()?;
        let data = self.scoped(&args(&["monotributo", "current"]))?;
        self.page(
            data["title"]
                .as_str()
                .unwrap_or("Monotributo  /  Mi categoría"),
            view::registry_category(&data),
            Intent::Detail,
            Value::Null,
        );
        Ok(())
    }

    pub(super) fn query(&mut self, command: &[&str]) -> Result<(), String> {
        if !self.connected() {
            return self.access();
        }
        let data = self.scoped(&args(command))?;
        let title = read(&data, "title");
        self.page(
            if title.is_empty() {
                "Consulta de ARCA"
            } else {
                &title
            },
            view::details(&data),
            Intent::Detail,
            data,
        );
        Ok(())
    }

    pub(super) fn read_form(&mut self, goal: Goal, data: &Value) -> Result<(), String> {
        match goal {
            Goal::Recent => {
                if !self.connected() {
                    return self.access();
                }
                let data = self.scoped(&args(&[
                    "invoice",
                    "recent",
                    &read(data, "voucher_type"),
                    &read(data, "count"),
                ]))?;
                self.stack
                    .push(Screen::Table(Table::new(Kind::Recent, data)));
                Ok(())
            }
            Goal::Series => self.query(&["invoice", "last", &read(data, "voucher_type")]),
            Goal::Lookup => self.query(&["invoice", "lookup", &read(data, "id")]),
            Goal::Rate if data["date"] == "" => self.query(&["rates", &read(data, "currency")]),
            Goal::Rate => self.query(&["rates", &read(data, "currency"), &read(data, "date")]),
            _ => Err("Consulta no disponible.".into()),
        }
    }

    pub(super) fn record(&mut self, kind: Kind, key: char, row: Value) -> Result<(), String> {
        let contact = kind == Kind::Contacts;
        let name = read(&row, "alias");
        let foreign = contact && row["export"].is_object();
        if key == 'f' {
            if foreign {
                self.hub(Hub::ExportContact);
                return Ok(());
            }
            return if contact {
                self.begin(Some(&row), None, None)
            } else {
                self.begin(None, Some(&row), None)
            };
        }
        if key == 'h' {
            if contact {
                let data = self.scoped(&args(&["contacts", "history", &name]))?;
                if data["omitted"].as_u64().unwrap_or_default() > 0 {
                    self.notice = "Solo se muestran comprobantes confirmados.".into();
                }
                self.stack
                    .push(Screen::Table(Table::new(Kind::Invoices, data)));
            }
            return Ok(());
        }
        if key == 'b' {
            let mut lines = view::details(&row);
            lines.push("Se conservarán los comprobantes existentes.".into());
            self.review(
                "Quitar del perfil",
                lines,
                args(&[
                    if contact { "contacts" } else { "templates" },
                    "remove",
                    &name,
                    "--confirm",
                ]),
            );
            return Ok(());
        }
        let mut form = Form::new(
            if foreign {
                Goal::ExportContact
            } else if contact {
                Goal::Contact
            } else {
                Goal::Template
            },
            "",
        );
        form.fields.retain(|field| field.name != "alias");
        form.source = name;
        if foreign {
            super::billing::contact(&mut form, &row, &Value::Null)?;
        } else if contact {
            form.prefill(&row);
            form.put("document_type", super::billing::contact_type(&row)?);
            form.put("document_number", &read(&row, "doc"));
            form.put("vat_status", &read(&row, "vat"));
        } else {
            form.put("description", &read(&row, "concept"));
            form.put("unit_price", &read(&row, "amount"));
        }
        self.stack.push(Screen::Form(form));
        Ok(())
    }
}
