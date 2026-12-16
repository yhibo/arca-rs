//! Invoice forms and previews can share a ledger with a contextual column.
//! Render off-screen first. If details would overflow, use the single-column
//! reader, which also handles scrolling and the final approval challenge.
use super::{
    App, Form, Frame, Goal, Page,
    Tone::{self, *},
    display, invoice, max_scroll, pad, read, wrap,
};
use unicode_width::UnicodeWidthStr;

const GAP: usize = 4;
const SUMMARY_WIDTH: usize = 34;

impl Frame {
    fn can_split(&self) -> bool {
        !self.plain && self.width >= 98 && self.room() >= 21
    }

    fn sidebar_line(&mut self, tone: Tone, value: &str) {
        for piece in wrap(value, self.width - 4) {
            self.rich(&[
                (Panel, "  "),
                (tone, &pad(&piece, self.width - 4)),
                (Panel, "  "),
            ]);
        }
    }

    fn sidebar_space(&mut self) {
        self.line(Panel, " ".repeat(self.width));
    }

    fn sidebar_value(&mut self, label: &str, value: &str) {
        if value.is_empty() {
            return;
        }
        let space = self.width - 4;
        if value.width() + label.width() + 2 <= space {
            self.rich(&[
                (Panel, "  "),
                (Caption, &pad(label, space - value.width())),
                (Panel, value),
                (Panel, "  "),
            ]);
        } else {
            self.sidebar_line(Caption, label);
            self.sidebar_line(Panel, value);
        }
    }

    fn sidebar_group(&mut self, title: &str) {
        self.sidebar_space();
        self.sidebar_line(Badge, title);
        self.sidebar_space();
    }

    pub(super) fn form(&mut self, form: &Form, app: &App<'_>) -> String {
        let bill = matches!(
            form.goal,
            Goal::Customer
                | Goal::Item
                | Goal::Dates
                | Goal::Foreign
                | Goal::Credit
                | Goal::ExportInvoice(_)
                | Goal::Adjustment
        );
        if !bill || !self.can_split() {
            return self.form_body(form, false);
        }
        let mut left = self.panel(self.width - SUMMARY_WIDTH - GAP);
        let mut panel = self.panel(SUMMARY_WIDTH);
        let focused = &form.fields[form.focus];
        // The form stays the single source of truth, including uncommitted edits.
        let current = |key: &str| {
            form.fields
                .iter()
                .find(|f| f.name == key)
                .map_or_else(|| display(&app.draft, key), |field| field.review())
        };
        let data = &app.summary;
        panel.sidebar_group("COMPROBANTE");
        panel.sidebar_value("Emisor", &read(data, "profile"));
        panel.sidebar_value("CUIT", &display(data, "issuer"));
        let export = matches!(form.goal, Goal::ExportInvoice(_)) || app.draft["export"].is_object();
        panel.sidebar_value("Clase", app.displayed_class());
        panel.sidebar_value("Punto de venta", &read(data, "point_of_sale"));
        panel.sidebar_group("RECEPTOR");
        let buyer = current("customer_name");
        if buyer.is_empty() {
            panel.sidebar_line(Caption, "Completá los datos del cliente.");
        } else {
            panel.sidebar_line(Panel, &buyer);
            if !export {
                panel.sidebar_line(Caption, &current("document_number"));
            }
        }
        panel.sidebar_group("CAMPO ACTIVO");
        panel.sidebar_line(Panel, focused.label);
        panel.sidebar_line(Caption, focused.hint);
        panel.sidebar_space();
        if form.can_pick_contact() {
            panel.sidebar_line(Badge, "F2  Abrir agenda");
        } else if form.goal == Goal::Item {
            panel.sidebar_line(Badge, "F3  Usar plantilla");
        }
        panel.sidebar_space();
        if panel.lines.len() > self.room()
            || form
                .fields
                .iter()
                .any(|f| f.display().width() + 30 > left.width)
        {
            return self.form_body(form, false);
        }
        let keys = left.form_body(form, true);
        self.join(&left, &panel);
        keys
    }

    fn paragraph(&mut self, tone: Tone, text: &str) {
        for part in wrap(text, self.width - 4) {
            self.rich(&[(Normal, "  "), (tone, &part)]);
        }
    }

    fn section(&mut self, title: &str) {
        self.space();
        self.rich(&[
            (Muted, "  "),
            (Sky, title),
            (Normal, "  "),
            (Rule, &"─".repeat(self.width - title.width() - 6)),
        ]);
        self.space();
    }

    pub(super) fn document(&mut self, page: &Page) -> bool {
        let data = &page.source;
        if !self.can_split()
            || !data["invoice"].is_object()
            || page.offset != 0
            || max_scroll(page, (self.width + 3, self.height)) != 0
        {
            return false;
        }
        // Keep every line produced by the controller. The only lines moved
        // into the summary are known fields whose exact text matches the source.
        let details = invoice(&data["invoice"]);
        let Some(start) = page
            .lines
            .windows(details.len())
            .position(|lines| lines == details)
        else {
            return false;
        };
        let mut left = self.panel(self.width - SUMMARY_WIDTH - GAP);
        let mut panel = self.panel(SUMMARY_WIDTH);
        let total = display(data, "total");
        if total.is_empty() || page.title.width() > left.width - 4 {
            return false;
        }
        let title = page
            .title
            .strip_suffix(&format!("  ·  {total}"))
            .unwrap_or(&page.title);
        left.review_title(title, "");
        left.space();
        for line in &page.lines[..start] {
            left.paragraph(Warning, line);
        }
        left.paragraph(Section, &details[0]);
        left.section("RECEPTOR");
        let client = details[1]
            .strip_prefix("Receptor  ·  ")
            .unwrap_or(&details[1]);
        if let Some((name, detail)) = client.split_once("   ") {
            left.paragraph(Value, name);
            left.paragraph(Muted, detail);
        } else {
            left.paragraph(Value, client);
        }
        let mut items = false;
        for line in &details[2..] {
            if line.is_empty() {
                items = true;
                left.section("CONCEPTOS");
            } else if items && let Some((name, amount)) = line.split_once("   ·   ") {
                left.paragraph(Value, name);
                left.paragraph(Brand, amount);
                left.space();
            } else {
                left.paragraph(Normal, line);
            }
        }
        panel.sidebar_group("TOTAL");
        panel.sidebar_line(Badge, &total);
        panel.sidebar_space();
        let tail = &page.lines[start + details.len()..];
        let mut extras: Vec<_> = tail.iter().collect();
        for (key, label) in [
            ("total", "Total"),
            ("currency", "Moneda"),
            ("state", "Estado"),
            ("id", "Referencia"),
            ("environment", "Ambiente"),
            ("profile", "Perfil"),
            ("issuer", "Emisor"),
        ] {
            let value = display(data, key);
            if value.is_empty() {
                continue;
            }
            let exact = format!("{label}  ·  {value}");
            if let Some(i) = extras.iter().position(|&line| line == &exact) {
                extras.remove(i);
                if key != "total" {
                    if key == "environment" {
                        panel.sidebar_group("ORIGEN");
                    }
                    panel.sidebar_value(label, &value);
                    panel.sidebar_space();
                }
            }
        }
        if !extras.is_empty() {
            left.section("DETALLE");
            for line in extras {
                left.paragraph(Normal, line.strip_prefix("Detalle  ·  ").unwrap_or(line));
            }
        }
        if panel.lines.len() > self.room() || left.lines.len() > self.room() {
            return false;
        }
        self.join(&left, &panel);
        true
    }
}
