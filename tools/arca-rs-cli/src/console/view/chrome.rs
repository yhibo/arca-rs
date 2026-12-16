//! Reusable title, keyboard and status strips. Readable without ANSI.
use super::{Frame, Tone::*, Value as Json, align, clip, pad, read, safe};
use unicode_width::UnicodeWidthStr;

impl Frame {
    pub(super) fn header(&mut self, data: &Json, alias: &str, env: &str) {
        let pv = read(data, "point_of_sale");
        let class = read(data, "class");
        let badge = if env == "PRODUCCIÓN" { Alert } else { Brand };
        if alias.is_empty() && !self.plain && self.width >= 48 {
            self.rich(&[(Muted, "  arca"), (Rule, "  /  "), (Quiet, "Inicio")]);
        } else {
            let path = if alias.is_empty() {
                "Primeros pasos".into()
            } else {
                safe(alias)
            };
            let name = if self.width >= 50 {
                "  arca   /   "
            } else {
                ""
            };
            let suffix = if alias.is_empty() {
                String::new()
            } else if self.width >= 60 {
                format!("Clase {class}   ·   PV {pv}    ")
            } else {
                format!("  PV {pv}  ")
            };
            let tag = format!(" ● {env} ");
            let width = self
                .width
                .saturating_sub(name.width() + suffix.width() + tag.width());
            self.rich(&[
                (Quiet, name),
                (Section, &pad(&path, width)),
                (Muted, &suffix),
                (badge, &tag),
            ]);
        }
        self.space();
    }

    pub(super) fn status(&mut self, status: &str, env: &str) {
        let text = if env == "PRODUCCIÓN" { Warning } else { Muted };
        let version = concat!("arca v", env!("CARGO_PKG_VERSION"));
        if self.plain || status.width() + version.len() + 5 > self.width {
            self.line(text, status);
        } else {
            self.rich(&[
                (text, &pad(status, self.width - version.len())),
                (Muted, version),
            ]);
        }
    }

    pub(super) fn shortcuts(&mut self, commands: &str) {
        if self.plain {
            self.line(Section, commands);
            return;
        }
        let roomy = commands.width() + commands.matches("  ").count() * 2 <= self.width;
        let mut spans = vec![];
        for command in commands
            .split("  ")
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let (key, verb) = command.split_once(' ').unwrap_or((command, ""));
            if !spans.is_empty() {
                spans.push((Normal, if roomy { "    " } else { "  " }));
            }
            spans.push((
                if matches!(key, "Enter" | "F5") {
                    Brand
                } else {
                    Key
                },
                key,
            ));
            if !verb.is_empty() {
                spans.push((Normal, " "));
                spans.push((Normal, verb));
            }
        }
        self.rich(&spans);
    }

    pub(super) fn title(&mut self, title: &str, index: usize, count: usize) {
        let pos = format!("{index} / {count}");
        let rule = if self.width >= 68 && count > 1 {
            let n = (index * 10).div_ceil(count).min(10);
            format!("{}{}  ", "━".repeat(n), "─".repeat(10 - n))
        } else {
            String::new()
        };
        self.rich(&[
            (Section, &pad(title, self.width - pos.len() - rule.width())),
            (Sky, &rule),
            (Muted, &pos),
        ]);
        if self.room() > count + 1 && self.room() >= 9 {
            self.space();
        }
    }

    pub(super) fn field(&mut self, active: bool, name: &str, value: &str, label: usize) {
        let label = pad(name, label);
        let width = self.width - label.width() - 4;
        if active {
            self.rich(&[
                (Marker, "▌ "),
                (Focus, &label),
                (Focus, "  "),
                (ActiveValue, &pad(value, width)),
            ]);
        } else {
            self.rich(&[
                (Normal, "  "),
                (Muted, &label),
                (Normal, "  "),
                (if value == "—" { Rule } else { Value }, &clip(value, width)),
            ]);
        }
    }

    pub(super) fn review_title(&mut self, title: &str, notice: &str) {
        let text = if notice.is_empty() {
            title.to_string()
        } else {
            align(title, notice, self.width.saturating_sub(4))
        };
        self.rich(&[(Marker, "▌ "), (ActiveValue, &pad(&text, self.width - 2))]);
    }
}
