//! Home, searchable actions and guided navigation share the same menu model.
use super::{
    super::{Menu, palette::Palette},
    App, Frame, Hub, Line,
    Tone::*,
    align, clip, display, pad, read, rows, wrap,
};
use unicode_width::UnicodeWidthStr;

// Four rows of half-blocks work on standard terminal fonts. Keep each
// layer a separate run so the renderer can light the mark independently.
const SIGN: [(&str, &str, &str, &str); 4] = [
    (
        "     ▄",
        "▄",
        "     ",
        "  ▄██████▄   ▄██▀██▄   ▄█████   ▄██████▄ ",
    ),
    (
        "    ▟█",
        "█▙",
        "    ",
        "  ▄▄▄▄▄███  ███  ▀▀▀  ███       ▄▄▄▄▄███ ",
    ),
    (
        "  ▄██▀",
        "▀██▄",
        "  ",
        " ███   ███  ███       ███      ███   ███ ",
    ),
    (
        " ▟██▀",
        "●",
        "▀██▙ ",
        "  ▀████▀██  ███        ▀█████   ▀████▀██ ",
    ),
];

fn key(m: &Menu) -> String {
    format!(" {} ", m.key.to_ascii_uppercase())
}

// Each mark is a fraction of the largest amount visible in this list.
// Never put receipts with different currencies, types or states on one scale.
fn amount_bars(rows: &[super::Value], columns: usize) -> Option<Vec<String>> {
    if rows.len() < 2 || columns < 6 {
        return None;
    }
    let same = ["currency", "voucher_type", "state"]
        .iter()
        .all(|&key| !rows[0][key].is_null() && rows.iter().all(|r| r[key] == rows[0][key]));
    if !same {
        return None;
    }
    let amounts: Vec<u64> = rows
        .iter()
        .map(|row| {
            let (units, cents) = super::decimal_parts(row["total"].as_str()?)?;
            format!("{units}{cents}").parse().ok()
        })
        .collect::<Option<_>>()?;
    let max = u128::from(*amounts.iter().max()?);
    if max == 0 {
        return None;
    }
    Some(
        amounts
            .iter()
            .map(|&cents| {
                let length = ((u128::from(cents) * columns as u128 + max / 2) / max) as usize;
                "▄".repeat(length)
            })
            .collect(),
    )
}

impl Frame {
    fn logo(&mut self) {
        for (i, (left, mid, right, word)) in SIGN.into_iter().enumerate() {
            let sign = if self.width >= 56 {
                left.width() + mid.width() + right.width() + 1
            } else {
                0
            };
            let space = " ".repeat(self.width.saturating_sub(sign + word.width()) / 2);
            if sign == 0 {
                self.rich(&[(Normal, &space), (LogoWhite, word)]);
            } else {
                self.rich(&[
                    (Normal, &space),
                    (LogoSky, left),
                    (if i == 3 { LogoGold } else { Brand }, mid),
                    (LogoBlue, right),
                    (Normal, " "),
                    (LogoWhite, word),
                ]);
            }
        }
    }

    fn action(&mut self, entry: &Menu, active: bool, hint: bool) {
        let (marker, keycap, title, caption) = if active {
            (Marker, ActiveKey, ActiveValue, Focus)
        } else {
            (Normal, Key, Normal, Muted)
        };
        let title_width = if hint { 25 } else { self.width - 6 };
        let desc = if hint { entry.hint } else { "" };
        self.rich(&[
            (marker, if active { "▌ " } else { "  " }),
            (keycap, &key(entry)),
            (title, " "),
            (title, &pad(entry.title, title_width)),
            (caption, &pad(desc, self.width - title_width - 6)),
        ]);
    }

    fn actions(&mut self, entries: &[&Menu], pos: usize) {
        let size = self.room();
        let spaced = size >= 2 * entries.len() && !self.plain;
        let start = self.list_window(pos, entries.len(), size);
        for (i, &m) in entries.iter().enumerate().skip(start).take(size) {
            self.action(m, i == pos, self.width >= 65);
            if spaced {
                self.space();
            }
        }
    }

    fn recent(&mut self, items: &[super::Value], count: usize) {
        let shown = &items[..items.len().min(count)];
        self.rich(&[
            (Muted, &pad("  Últimos comprobantes", self.width - 16)),
            (Quiet, "Ver todos   "),
            (SoftKey, " C "),
        ]);
        self.space();
        let amount = 17;
        let date = if self.width >= 62 { 13 } else { 0 };
        let bars = amount_bars(shown, self.width.saturating_sub(60).min(10));
        let graph = bars
            .as_ref()
            .map_or(0, |r| r.iter().map(|v| v.width()).max().unwrap_or(0));
        let name = self.width - date - graph - amount - 17;
        for (i, item) in shown.iter().enumerate() {
            let value = super::price(&display(item, "currency"), &read(item, "total"));
            let bar = bars.as_ref().map_or("", |marks| marks[i].as_str());
            let tone = match item["state"].as_str() {
                Some("approved") => Brand,
                Some("simulated") => Sky,
                _ => Warning,
            };
            self.rich(&[
                (Normal, "  "),
                (Quiet, &pad(&display(item, "issue_date"), date)),
                (Normal, &pad(&display(item, "customer_name"), name)),
                (tone, "  • "),
                (Muted, &pad(&display(item, "state"), 10)),
                (Brand, bar),
                (Rule, &"▄".repeat(graph - bar.width())),
                (Value, &format!("{:>amount$}", clip(value.trim(), amount))),
            ]);
        }
    }

    // The three most useful actions are visible at rest. Arrow keys page
    // through the whole menu without ever moving the rest of the home page.
    fn launcher(&mut self, app: &App<'_>, pos: usize, first: bool) {
        let entries = app.menu();
        let items = rows(&app.summary);
        let margin = self.width.saturating_sub(76) / 2;
        self.width -= 2 * margin;
        self.left += margin;
        let spacious = self.room() >= 23;
        let count = if first {
            0
        } else {
            items.len().min(if spacious { 4 } else { 2 })
        };
        let history = if count > 0 { count + 3 } else { 2 };
        let required = if spacious { 15 } else { 12 };
        for _ in 0..self.room().saturating_sub(required + history) / 2 {
            self.space();
        }
        self.logo();
        self.space();
        if first {
            let title = "Facturación electrónica en tu terminal";
            self.rich(&[
                (Normal, &" ".repeat((self.width - title.width()) / 2)),
                (Muted, title),
            ]);
            self.space();
        }
        if spacious {
            self.space();
        }
        const ACTIONS_PER_PAGE: usize = 3;
        self.page_step = ACTIONS_PER_PAGE;
        let start = (pos / ACTIONS_PER_PAGE * ACTIONS_PER_PAGE)
            .min(entries.len().saturating_sub(ACTIONS_PER_PAGE));
        let hints = self.width >= 65;
        let column = if hints { 26 } else { self.width - 12 };
        for (i, entry) in entries
            .iter()
            .enumerate()
            .skip(start)
            .take(ACTIONS_PER_PAGE)
        {
            let active = i == pos;
            let (head, desc, cap) = if active {
                (ActiveValue, Focus, Marker)
            } else {
                (Normal, Muted, SoftKey)
            };
            let side = if active { Marker } else { Normal };
            if active {
                self.rich(&[(Marker, "▎"), (Focus, &" ".repeat(self.width - 1))]);
            }
            self.rich(&[
                (side, if active { "▎  " } else { "   " }),
                (
                    if active { cap } else { Normal },
                    if active { "›  " } else { "   " },
                ),
                (head, &pad(entry.title, column)),
                (
                    desc,
                    &pad(
                        if hints { entry.hint } else { "" },
                        self.width - column - 11,
                    ),
                ),
                (if active { ActiveKey } else { cap }, &key(entry)),
                (head, "  "),
            ]);
            if active {
                self.rich(&[(Marker, "▎"), (Focus, &" ".repeat(self.width - 1))]);
            }
            if spacious && i + 1 < start + ACTIONS_PER_PAGE {
                self.space();
            }
        }
        self.space();
        let search = if self.width < 55 {
            "Buscar"
        } else {
            "Todas las acciones"
        };
        let track = format!("  {:02} / {:02}", pos + 1, entries.len());
        let right = format!(" {search}  ");
        self.rich(&[
            (Quiet, &pad(&track, self.width - right.width() - 8)),
            (SoftKey, " Ctrl K "),
            (Muted, &right),
        ]);
        if spacious {
            self.space();
        }
        if count > 0 && self.room() >= count + 3 {
            self.space();
            self.recent(items, count);
        } else if !first && self.room() >= 2 {
            let text = if app.remote() && !app.connected() {
                "Vinculá tu certificado en Consultas ARCA con L y V."
            } else if app.remote() {
                "Verificá tu acceso en Consultas ARCA con L e I."
            } else {
                "Elegí Facturar para empezar una venta simulada."
            };
            self.space();
            self.line(Muted, format!("  {text}"));
        }
        self.left -= margin;
        self.width += 2 * margin;
    }

    pub(super) fn panel(&self, width: usize) -> Self {
        Self {
            width,
            height: self.room() + 3,
            page_step: self.page_step,
            left: 0,
            plain: false,
            lines: Vec::new(),
            cursor: None,
        }
    }

    pub(super) fn join(&mut self, nav: &Self, overview: &Self) {
        let gap = self.width - nav.width - overview.width;
        self.cursor = nav
            .cursor
            .map(|(x, y)| (x + self.left, y + self.lines.len()));
        for i in 0..nav.lines.len().max(overview.lines.len()) {
            let mut line = Line::default();
            line.push(Normal, &" ".repeat(self.left));
            let left = nav.lines.get(i);
            if let Some(row) = left {
                line.append(row);
            }
            let fill = nav.width - left.map_or(0, |row| row.text.width());
            line.push(Normal, &" ".repeat(fill + gap));
            if let Some(row) = overview.lines.get(i) {
                line.append(row);
            }
            self.lines.push(line);
        }
    }

    pub(super) fn menu(&mut self, app: &App<'_>, pos: usize) -> String {
        let menu = app.menu();
        let first = read(&app.summary, "profile").is_empty();
        if self.room() >= 16 && self.width >= 48 && !self.plain {
            self.launcher(app, pos, first);
            return "↑↓ Elegir  Enter Abrir  / Buscar  ? Ayuda  Q Salir".into();
        } else {
            let title = if first { "Primeros pasos" } else { "Inicio" };
            self.title(title, pos + 1, menu.len());
            if !first && self.room() > menu.len() {
                self.line(
                    Muted,
                    format!(
                        "{} comprobantes  ·  {} clientes  ·  {} plantillas",
                        read(&app.summary, "invoice_count"),
                        read(&app.summary, "contact_count"),
                        read(&app.summary, "template_count")
                    ),
                );
            }
            self.actions(&menu.iter().collect::<Vec<_>>(), pos);
        }
        if first {
            "↑↓ Elegir  Enter Abrir  / Buscar  F1 Ayuda  Q Salir".into()
        } else {
            "↑↓ Elegir  Enter Abrir  / Buscar  R Actualizar  F1 Ayuda  Q Salir".into()
        }
    }

    pub(super) fn hub(&mut self, hub: Hub, pos: usize) -> String {
        let entries = hub.entries();
        self.title(
            if hub == Hub::Tutorial {
                "Guía  /  Homologación"
            } else {
                "ARCA  /  Solo consultas"
            },
            pos + 1,
            entries.len(),
        );
        let description = wrap(entries[pos].hint, self.width);
        let size = self.room().saturating_sub(description.len() + 1).max(1);
        let big = !self.plain && self.width >= 95 && size >= entries.len() * 2;
        let start = self.list_window(pos, entries.len(), size);
        for (i, entry) in entries.iter().enumerate().skip(start).take(size) {
            self.action(entry, i == pos, big);
            if big {
                self.space();
            }
        }
        if !big {
            if self.room() > description.len() {
                self.space();
            }
            for line in description.iter().take(self.room()) {
                self.line(Brand, line);
            }
        }
        "↑↓ Elegir  Enter Abrir  Esc Volver".into()
    }

    pub(super) fn palette(&mut self, app: &App<'_>, search: &Palette) -> String {
        let entries = search.results(app.menu());
        let inset = if self.plain {
            0
        } else {
            self.width.saturating_sub(80) / 2
        };
        self.left += inset;
        self.width -= 2 * inset;
        let modal = !self.plain && self.room() >= 13 && self.width >= 48;
        if modal {
            for _ in 0..self.room().saturating_sub(21) / 2 {
                self.space();
            }
        }
        let count = if entries.is_empty() {
            "Sin resultados".into()
        } else {
            format!("{} / {}", search.selected + 1, entries.len())
        };
        self.line(Section, align("Buscar acciones", &count, self.width));
        if self.room() > 6 {
            self.space();
        }
        let mut text = search.query.as_str();
        while text.width() > self.width - 5 {
            text = &text[text.chars().next().expect("non-empty").len_utf8()..];
        }
        if modal {
            self.line(Panel, " ".repeat(self.width));
        }
        self.cursor = Some((self.left + 4 + text.width(), self.lines.len()));
        let (tone, query) = if text.is_empty() {
            (Caption, " Escribí una acción, por ejemplo «factura»")
        } else {
            (Panel, text)
        };
        self.rich(&[(Badge, "  / "), (tone, &pad(query, self.width - 4))]);
        if modal {
            self.line(Panel, " ".repeat(self.width));
        }
        self.space();
        if entries.is_empty() {
            self.line(Muted, "Probá con otra palabra.");
        } else if modal {
            let gap = self.room() >= 13;
            let size = ((self.room() + usize::from(gap)) / (1 + usize::from(gap))).min(8);
            let start = self.list_window(search.selected, entries.len(), size);
            for (n, entry) in entries.iter().enumerate().skip(start).take(size) {
                if gap && n > start {
                    self.space();
                }
                let selected = n == search.selected;
                let marker = if selected { Marker } else { Normal };
                let title = if selected { ActiveValue } else { Value };
                let hint = if selected { Focus } else { Muted };
                let width = if self.width >= 64 {
                    26
                } else {
                    self.width - 10
                };
                self.rich(&[
                    (marker, if selected { "  ›  " } else { "     " }),
                    (title, &pad(entry.title, width)),
                    (hint, &pad(entry.hint, self.width - width - 10)),
                    (if selected { ActiveKey } else { SoftKey }, &key(entry)),
                    (hint, "  "),
                ]);
            }
        } else {
            self.actions(&entries, search.selected);
        }
        self.left -= inset;
        self.width += 2 * inset;
        "↑↓ Elegir  Enter Abrir  Ctrl+U Limpiar  Esc Volver".into()
    }
}

impl Line {
    fn append(&mut self, other: &Self) {
        let offset = self.text.len();
        self.text.push_str(&other.text);
        self.runs
            .extend(other.runs.iter().map(|(end, tone)| (offset + end, *tone)));
    }
}

#[cfg(test)]
mod tests {
    use super::amount_bars;
    use serde_json::json;

    #[test]
    fn chart_is_proportional_and_hides_for_unrelated_or_missing_values() {
        let row =
            json!({"currency":"PES", "voucher_type":11, "state":"simulated", "total":"41.00"});
        let mut data = [row.clone(), row];
        data[1]["total"] = "82.00".into();
        assert_eq!(amount_bars(&data, 8).unwrap(), ["▄▄▄▄", "▄▄▄▄▄▄▄▄"]);
        assert!(amount_bars(&data, 3).is_none());
        assert!(amount_bars(&data[..1], 8).is_none());
        for (key, value) in [
            ("voucher_type", json!(12)),
            ("currency", json!("DOL")),
            ("state", json!("rejected")),
            ("total", json!("sin importe")),
            ("total", json!(null)),
        ] {
            let mut changed = data.clone();
            changed[1][key] = value;
            assert!(amount_bars(&changed, 8).is_none());
        }
    }
}
