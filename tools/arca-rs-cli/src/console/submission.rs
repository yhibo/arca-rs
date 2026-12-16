//! A remote preview cannot be sent with the single-key local save shortcut.
//! The challenge and exact payload live together until edited, canceled or used.
use super::{App, Code, Intent, Page, Screen, Value, args, read, view};

const APPROVAL_HEX_DIGITS: usize = 12;

pub(super) struct Approval {
    command: Vec<String>,
    pub expected: String,
    pub input: Option<String>,
    pdf: Option<Vec<String>>,
}

impl Approval {
    pub(super) fn begin(&mut self) {
        self.input = Some(String::new());
    }

    pub(super) fn with_pdf(&self) -> bool {
        self.pdf.is_some()
    }

    fn accept(&mut self) -> Result<Vec<String>, String> {
        if self.input.as_ref() != Some(&self.expected) {
            self.begin();
            return Err("No coincide. Escribí el código exacto o cancelá con Esc.".into());
        }
        if let Some(pdf) = self.pdf.take() {
            self.command.extend(pdf);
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
        command: Vec<String>,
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
        let correction = command.iter().any(|s| s == "--correct-rejected");
        let approval = self.authorization(command, &mut preview, id)?;
        let production = self.summary["environment"] == "production";
        preview["invoice"] = invoice;
        let mut lines = vec![
            if production {
                "PRODUCCIÓN  ·  Si ARCA autoriza el comprobante, tendrá validez fiscal.".into()
            } else {
                "HOMOLOGACIÓN  ·  Se enviará a ARCA como prueba sin validez fiscal.".into()
            },
            format!(
                "Emisor  ·  {}   Perfil {}   CUIT {}",
                read(&preview["invoice"], "issuer_name"),
                read(&self.summary, "profile"),
                view::masked(&read(&self.summary, "issuer"))
            ),
        ];
        if correction {
            lines.push("Corrección de un rechazo. Se conservará el intento anterior.".into());
        }
        lines.extend(view::details(&preview));
        lines.push(
            "E para enviar o G para enviar y guardar PDF. Ambos requieren confirmación.".into(),
        );
        self.page(
            &format!(
                "Revisá el borrador  ·  {}",
                view::price(&read(&preview, "currency"), &read(&preview, "total"))
            ),
            lines,
            Intent::Issue(approval),
            preview,
        );
        Ok(())
    }

    fn authorization(
        &self,
        mut command: Vec<String>,
        preview: &mut Value,
        id: String,
    ) -> Result<Approval, String> {
        command.extend(args(&["--submit", "--confirm", &id]));
        let production = self.summary["environment"] == "production";
        let expected = if production {
            let token = read(preview, "confirmation");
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
        Ok(Approval {
            command,
            expected,
            input: None,
            pdf: None,
        })
    }

    pub(super) fn import_batch(&mut self, path: &str) -> Result<(), String> {
        if path == "-" {
            return Err("Elegí el archivo JSON del lote. La consola usa el teclado.".into());
        }
        if self.remote() && !self.connected() {
            return self.access();
        }
        self.check_profile()?;
        let mut preview = self.scoped(&args(&["invoice", "batch", path]))?;
        let invalid = "No se pudo verificar el lote completo para este perfil. No se envió.";
        let payload = preview["invoices"].take();
        let invoices = payload.as_array().ok_or(invalid)?;
        let count = invoices.len();
        let id = read(&preview, "id");
        let digest = id.strip_prefix(&format!("LOTE-{count}-")).ok_or(invalid)?;
        let rows = super::rows(&preview);
        if !(1..=100).contains(&count)
            || count != rows.len()
            || digest.len() != APPROVAL_HEX_DIGITS
            || !digest.bytes().all(|byte| byte.is_ascii_hexdigit())
            || preview["state"] != "draft"
            || preview["submitted"] != false
            || preview["saved"] != false
            || ["environment", "profile", "issuer"]
                .iter()
                .any(|key| preview[*key] != self.summary[*key])
        {
            return Err(invalid.into());
        }
        let mut lines = vec![
            match self.summary["environment"].as_str() {
                Some("production") => "PRODUCCIÓN  ·  Las autorizaciones tienen validez fiscal.",
                Some("homologation") => "HOMOLOGACIÓN  ·  Envío de prueba sin validez fiscal.",
                Some("sandbox") => "SIMULACIÓN  ·  Solo en este equipo. Sin validez fiscal.",
                _ => return Err(invalid.into()),
            }
            .into(),
            format!(
                "Perfil  ·  {}   CUIT {}",
                read(&self.summary, "profile"),
                view::masked(&read(&self.summary, "issuer"))
            ),
        ];
        if self.remote() {
            lines.push(
                "Envío en orden. Si una fila falla, las autorizaciones anteriores se conservan."
                    .into(),
            );
        }
        for (index, (row, invoice)) in rows.iter().zip(invoices).enumerate() {
            if !invoice.is_object()
                || row["state"] != "draft"
                || invoice["point_of_sale"] != self.summary["point_of_sale"]
                || [
                    "point_of_sale",
                    "voucher_type",
                    "number",
                    "customer_name",
                    "issue_date",
                ]
                .iter()
                .any(|key| row[*key].is_null() || row[*key] != invoice[*key])
                || ["total", "currency", "id"]
                    .iter()
                    .any(|key| read(row, key).is_empty())
            {
                return Err(invalid.into());
            }
            lines.push(String::new());
            lines.push(format!("{} / {count}   ·   {}", index + 1, read(row, "id")));
            lines.push(format!("Emisor  ·  {}", read(invoice, "issuer_name")));
            lines.extend(view::invoice(invoice));
            lines.push(format!(
                "Total  ·  {}",
                view::price(&read(row, "currency"), &read(row, "total"))
            ));
        }
        let mut command = args(&["invoice", "batch-json", &payload.to_string()]);
        let intent = if self.remote() {
            lines.push("E abre la confirmación de todo el lote. Esc cancela.".into());
            Intent::Issue(self.authorization(command, &mut preview, id)?)
        } else {
            lines.push("S guarda el lote simulado. Esc cancela.".into());
            command.push("--confirm".into());
            Intent::Confirm(command)
        };
        self.page(
            &format!("Revisá el lote  ·  {count} comprobantes"),
            lines,
            intent,
            preview,
        );
        Ok(())
    }

    pub(super) fn attach_pdf(&mut self, path: &str, paper: &str) -> Result<(), String> {
        if path.starts_with('-') || !matches!(paper, "a4" | "58" | "80") {
            return Err("Elegí el papel y la ruta de un archivo PDF nuevo.".into());
        }
        let [.., Screen::Page(page), Screen::Form(_)] = self.stack.as_mut_slice() else {
            return Err("Volvé a revisar el comprobante.".into());
        };
        if !page.source["invoice"].is_object() {
            return Err("Revisá el comprobante individual antes de generar el PDF.".into());
        }
        let read_to_end = page.offset >= view::max_scroll(page, self.viewport);
        let pdf = args(&["--pdf", path, "--paper", paper]);
        match &mut page.intent {
            Intent::Issue(approval) if read_to_end => {
                approval.pdf = Some(pdf);
                approval.begin();
                self.back();
                Ok(())
            }
            Intent::Confirm(action) if self.summary["environment"] == "sandbox" => {
                let mut command = action.clone();
                command.extend(pdf);
                self.save(&command)
            }
            _ => {
                self.back();
                Err("Revisá el detalle hasta el final antes de enviar. Usá Fin.".into())
            }
        }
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
            Code::Esc => {
                approval.input = None;
                approval.pdf = None;
            }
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
                let id = if source["invoice"].is_object() {
                    read(source, "id")
                } else {
                    // Batch references are not invoice IDs in the local journal.
                    super::rows(source)
                        .iter()
                        .map(|row| read(row, "id"))
                        .collect::<Vec<_>>()
                        .join(", ")
                };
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
