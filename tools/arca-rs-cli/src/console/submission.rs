//! A remote preview cannot be sent with the single-key local save shortcut.
//! The challenge and exact payload live together until edited, canceled or used.
use super::{App, Code, Intent, Page, Screen, Value, args, read, view};

const APPROVAL_HEX_DIGITS: usize = 12;

pub(super) struct Approval {
    command: Vec<String>,
    pub expected: String,
    pub input: Option<String>,
}

impl Approval {
    pub(super) fn begin(&mut self) {
        self.input = Some(String::new());
    }

    fn accept(&mut self) -> Result<Vec<String>, String> {
        if self.input.as_ref() != Some(&self.expected) {
            self.begin();
            return Err("No coincide. Escribí el código exacto o cancelá con Esc.".into());
        }
        Ok(std::mem::take(&mut self.command))
    }
}

impl App<'_> {
    pub(super) fn import(&mut self, path: &str, correction: &str) -> Result<(), String> {
        if path == "-" {
            return Err(
                "Elegí un archivo JSON. La entrada de la consola se reserva al teclado.".into(),
            );
        }
        if self.remote() && !self.connected() {
            return self.access();
        }
        self.check_profile()?;
        let mut preview = self.scoped(&args(&["invoice", "create", path]))?;
        if !preview["invoice"].is_object()
            || read(&preview, "total").is_empty()
            || preview["state"] != "draft"
            || preview["submitted"] != false
        {
            return Err("El archivo no produjo un borrador verificable.".into());
        }
        // Freeze the validated controller representation instead of reopening a
        // user-editable file at the irreversible step.
        let mut command = args(&["invoice", "create-json", &preview["invoice"].to_string()]);
        if !correction.is_empty() {
            if !self.remote() || preview["id"] != correction {
                return Err(
                    "El archivo corregido debe conservar el ID del comprobante rechazado.".into(),
                );
            }
            command.push("--correct-rejected".into());
        }
        if self.remote() {
            let invoice = preview["invoice"].take();
            self.review_issue(command, preview, invoice)
        } else if self.summary["environment"] == "sandbox" {
            command.push("--confirm".into());
            self.page(
                "Revisá el borrador importado",
                view::details(&preview),
                Intent::Confirm(command),
                preview,
            );
            Ok(())
        } else {
            Err("Elegí el ambiente del perfil antes de importar.".into())
        }
    }

    pub(super) fn review_issue(
        &mut self,
        mut command: Vec<String>,
        mut preview: Value,
        invoice: Value,
    ) -> Result<(), String> {
        let id = read(&preview, "id");
        if preview["state"] != "draft"
            || preview["submitted"] != false
            || preview["environment"] != self.summary["environment"]
            || preview["profile"] != self.summary["profile"]
            || preview["issuer"] != self.summary["issuer"]
            || preview["number"] != invoice["number"]
            || preview["point_of_sale"] != invoice["point_of_sale"]
            || preview["voucher_type"] != invoice["voucher_type"]
            || id.is_empty()
            || !id.bytes().all(|c| c.is_ascii_digit() || c == b'-')
        {
            return Err(
                "La vista previa no corresponde al perfil o a la serie. No se envió.".into(),
            );
        }
        command.extend(args(&["--submit", "--confirm", &id]));
        let production = self.summary["environment"] == "production";
        let expected = if production {
            let token = read(&preview, "confirmation");
            if token.len() != APPROVAL_HEX_DIGITS || !token.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err("Falta la confirmación de producción. No se envió.".into());
            }
            command.extend(args(&["--approve", &token]));
            token
        } else if self.summary["environment"] == "homologation" {
            id
        } else {
            return Err("El perfil no permite envíos.".into());
        };
        // Never display controller flags or challenge values in generic detail pages.
        preview["confirmation"] = Value::Null;
        preview["message"] = Value::Null;
        preview["issuer"] = Value::Null;
        preview["invoice"] = invoice;
        let mut lines = vec![
            if production {
                "PRODUCCIÓN  ·  Si ARCA autoriza el comprobante, tendrá validez fiscal.".into()
            } else {
                "HOMOLOGACIÓN  ·  Se enviará a ARCA como prueba sin validez fiscal.".into()
            },
            format!(
                "Emisor  ·  {}   CUIT {}",
                read(&preview["invoice"], "issuer_name"),
                view::masked(&read(&self.summary, "issuer"))
            ),
        ];
        if command.iter().any(|s| s == "--correct-rejected") {
            lines.push("Corrección de un rechazo. Se conservará el intento anterior.".into());
        }
        lines.extend(view::details(&preview));
        lines.push("E abre la confirmación manual. Esc permite corregir el borrador.".into());
        self.page(
            &format!(
                "Revisá el borrador  ·  {} {}",
                read(&preview, "currency"),
                read(&preview, "total")
            ),
            lines,
            Intent::Issue(Approval {
                command,
                expected,
                input: None,
            }),
            preview,
        );
        Ok(())
    }

    pub(super) fn approving(&self) -> bool {
        matches!(
            self.current(),
            Screen::Page(Page {
                intent: Intent::Issue(Approval { input: Some(_), .. }),
                ..
            })
        )
    }

    pub(super) fn approve_key(&mut self, key: Code) -> Result<(), String> {
        let Some(Screen::Page(Page {
            intent: Intent::Issue(approval),
            source,
            ..
        })) = self.stack.last_mut()
        else {
            return Err("Volvé a revisar el borrador.".into());
        };
        let Some(input) = approval.input.as_mut() else {
            return Err("Revisá el borrador antes de confirmar.".into());
        };
        match key {
            Code::Esc => approval.input = None,
            Code::Backspace => {
                input.pop();
            }
            Code::Delete => input.clear(),
            Code::Char(c)
                if (c.is_ascii_alphanumeric() || c == '-')
                    && input.len() < approval.expected.len() =>
            {
                input.push(c.to_ascii_uppercase());
            }
            Code::Char(_) => {
                input.clear();
                return Err("Usá solo los caracteres del código. Supr limpia el campo.".into());
            }
            Code::Enter => {
                let command = approval.accept()?;
                let id = read(source, "id");
                if let Err(error) = self.save(&command) {
                    // The journal may already contain a reservation. Discard the
                    // authorization even on errors, and never offer a blind retry.
                    if self.approving() {
                        self.home();
                        self.page("Verificá el estado antes de continuar", vec![
                            format!("Referencia  ·  {id}"), error,
                            "Abrí Comprobantes y buscá la referencia. Si está pendiente o en conflicto, usá X para conciliar. No reenvíes sin verificar el resultado.".into(),
                        ], Intent::Detail, Value::Null);
                    } else {
                        return Err(error);
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }
}
