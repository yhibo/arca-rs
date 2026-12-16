//! Center an opaque picker over the current form or document. Keep the
//! environment and footer visible, even in a 35 × 11 terminal.
use super::{
    super::picker::{Entry, Picker, Target},
    Frame, Line,
    Tone::*,
    pad, wrap,
};
use crossterm::event::KeyCode as Code;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

impl Line {
    fn overlay(&mut self, left: usize, content: &Line) {
        // Text is UTF-8, but the boundaries of a terminal overlay are cells.
        // Omit wide characters that straddle an edge instead of splitting them.
        let right = left + content.text.width();
        let (mut start, mut end, mut x) = (0, 0, 0);
        for (i, c) in self.text.char_indices() {
            if x >= right {
                break;
            }
            x += c.width().unwrap_or_default();
            end = i + c.len_utf8();
            if x <= left {
                start = end;
            }
        }
        let mut row = Self::default();
        row.push(Rule, &pad(&self.text[..start], left));
        row.append(content);
        if end < self.text.len() {
            row.push(Rule, &" ".repeat(x.saturating_sub(right)));
            row.push(Rule, &self.text[end..]);
        }
        *self = row;
    }
}

// Two borders, focus marker, gap and room for a check mark.
const ROW_CHROME: usize = 2 + 3 + 1 + 5;

fn option_hint(item: Entry, width: usize) -> String {
    let hint = item.hint();
    if matches!(item.target, Target::Field(_))
        && item.label.width() + hint.width() > width - ROW_CHROME
    {
        String::new()
    } else {
        hint
    }
}

impl Frame {
    fn option(&mut self, item: Entry, selected: bool, lines: &[String]) {
        let (marker, label, caption) = if selected {
            (Marker, ActiveValue, Focus)
        } else {
            (Badge, Caption, Caption)
        };
        let hint = option_hint(item, self.width);
        for (i, line) in lines.iter().enumerate() {
            let hint = if i == 0 { hint.as_str() } else { "" };
            let action = !hint.is_empty() && matches!(item.target, Target::Key(_));
            let code = if action {
                format!(" {hint} ")
            } else {
                hint.to_owned()
            };
            let key_tone = match (selected, action) {
                (true, true) => ActiveKey,
                (false, true) => SoftKey,
                (true, false) => Marker,
                (false, false) => Caption,
            };
            self.rich(&[
                (Sky, "│"),
                (marker, if selected && i == 0 { " › " } else { "   " }),
                (label, &pad(line, self.width - ROW_CHROME - hint.width())),
                (caption, " "),
                (key_tone, &code),
                (
                    marker,
                    if action {
                        "   "
                    } else if item.current && i == 0 {
                        "  ✓  "
                    } else {
                        "     "
                    },
                ),
                (Sky, "│"),
            ]);
        }
    }

    pub(super) fn picker(&mut self, picker: &Picker) {
        let rows = picker.rows();
        let count = rows.len();
        let active = rows.get(picker.selected);
        let width = self.width.min(56);
        let mut panel = self.panel(width);
        let selected = active
            .map(|row| {
                wrap(
                    row.label,
                    width - ROW_CHROME - option_hint(*row, width).width(),
                )
            })
            .unwrap_or_default();
        let position = format!(
            "{} / {count}",
            if count == 0 { 0 } else { picker.selected + 1 }
        );
        let rule = "─".repeat(width - 2);
        panel.line(Sky, format!("╭{rule}╮"));
        panel.rich(&[
            (Sky, "│"),
            (Panel, "  "),
            (Panel, &pad(picker.title, width - 6 - position.width())),
            (Badge, &position),
            (Panel, "  "),
            (Sky, "│"),
        ]);
        if picker.searchable {
            let search = if picker.query.trim().is_empty() {
                "Buscar por nombre o código".into()
            } else {
                format!("{}_", picker.query)
            };
            panel.rich(&[
                (Sky, "│"),
                (Badge, "  / "),
                (Caption, &pad(&search, width - 6)),
                (Sky, "│"),
            ]);
        }
        let extra = selected.len().saturating_sub(1);
        let available = self
            .height
            .saturating_sub(5 + panel.lines.len() + extra)
            .max(1);
        let roomy = available >= count + 2 && !self.plain;
        let size = available.saturating_sub(2 * usize::from(roomy)).max(1);
        let start = self.list_window(picker.selected, count, size);
        let blank = " ".repeat(width - 2);
        if roomy {
            panel.rich(&[(Sky, "│"), (Panel, &blank), (Sky, "│")]);
        }
        if count == 0 {
            panel.rich(&[
                (Sky, "│"),
                (Panel, &pad("   Sin coincidencias", width - 2)),
                (Sky, "│"),
            ]);
        }
        let spaced = roomy && size + 1 >= count * 2;
        for (i, &item) in rows.iter().enumerate().skip(start).take(size) {
            if spaced && i > start {
                panel.rich(&[(Sky, "│"), (Panel, &blank), (Sky, "│")]);
            }
            if i == picker.selected {
                panel.option(item, true, &selected);
            } else {
                panel.option(item, false, &[item.label.into()]);
            }
        }
        if roomy {
            panel.rich(&[(Sky, "│"), (Panel, &blank), (Sky, "│")]);
        }
        panel.line(Sky, format!("╰{rule}╯"));

        self.cursor = None;
        let footer = if self.plain {
            ":arriba   :abajo   Enter Elegir   :limpiar   :atras"
        } else if count == 0 {
            "Ctrl+U Limpiar  Esc Cerrar"
        } else if active.is_some_and(|row| row.target == Target::Key(Code::Char('s'))) {
            "↑↓ Mover  S Confirmar  Esc"
        } else if self.width >= 51 && picker.searchable {
            "↑↓ Mover  Enter Elegir  Ctrl+U Limpiar  Esc Cerrar"
        } else {
            "↑↓ Mover  Enter Elegir  Esc"
        };
        if self.plain {
            self.lines.truncate(1);
            self.lines.extend(panel.lines);
            self.shortcuts(footer);
            return;
        }
        self.shortcuts(footer);
        let top = (self.height - 1 - panel.lines.len()) / 2;
        let left = self.left + (self.width - width) / 2;
        for line in &mut self.lines[1..self.height - 3] {
            for (_, tone) in &mut line.runs {
                *tone = Rule;
            }
        }
        for (i, line) in panel.lines.iter().enumerate() {
            self.lines[top + i].overlay(left, line);
        }
    }
}
