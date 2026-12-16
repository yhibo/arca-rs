//! Variable length roll with a four-module quiet zone on a 42 mm symbol.
use super::{Error, Invoice, Status, canvas::*, date, decimal, kind, money};
use crate::Paper;

enum Line {
    Text(String, Font, Align),
    Pair(String, String, Font),
    Rule,
    Code,
}
const MARK: f32 = 42. * MM;
struct Roll {
    width: f32,
    margin: f32,
    lines: Vec<Line>,
}

impl Roll {
    fn width(&self) -> f32 {
        self.width - self.margin * 2.
    }
    fn write(&mut self, s: &str, font: Font, align: Align) {
        for part in font.wrap(s, self.width()) {
            self.lines.push(Line::Text(part, font, align));
        }
    }
    fn row(&mut self, k: &str, v: &str, font: Font) {
        if v.is_empty() {
            return;
        }
        if font.width(k) + font.width(v) + 6. <= self.width() {
            self.lines
                .push(Line::Pair(k.to_owned(), v.to_owned(), font));
        } else {
            self.write(k, font, Left);
            self.write(v, font, Right);
        }
    }
    fn rule(&mut self) {
        self.lines.push(Line::Rule);
    }
    fn pages(self, status: Status<'_>, serial: &str, footer: usize) -> Result<Vec<Page>, Error> {
        const LEADING: f32 = 1.4;
        const RULE_HEIGHT: f32 = 9.;
        const CODE_HEIGHT: f32 = MARK + 8.;
        const LENGTH: f32 = 600. * MM;
        let height = |line: &Line| match line {
            Line::Text(_, font, _) | Line::Pair(_, _, font) => font.size * LEADING,
            Line::Rule => RULE_HEIGHT,
            Line::Code => CODE_HEIGHT,
        };
        let footer_height: f32 = self.lines[footer..].iter().map(height).sum();
        let footer_lines = self.lines.len() - footer;
        let mut pages = Vec::new();
        let mut lines = self.lines.as_slice();
        while !lines.is_empty() {
            if pages.len() >= 256 {
                return Err(Error::Limit);
            }
            let repeat = if pages.is_empty() { 0. } else { 38. };
            let mut h = self.margin * 2. + repeat;
            let mut count = 0;
            for (index, line) in lines.iter().enumerate() {
                // Start another page before the authorization, never between
                // its code and the symbol on a long roll.
                if index > 0
                    && (h + height(line) > LENGTH
                        || (lines.len() - index == footer_lines && h + footer_height > LENGTH))
                {
                    break;
                }
                h += height(line);
                count += 1;
            }
            let mut page = Page::new(self.width, h);
            let mut y = self.margin;
            let mid = self.width / 2.;
            if !pages.is_empty() {
                page.text(mid, y + 9., serial, bold(9.).ink(BLACK), Center);
                page.text(mid, y + 20., status.banner(), bold(8.).ink(BLACK), Center);
                if !status.live() {
                    page.text(
                        mid,
                        y + 31.,
                        "SIN VALIDEZ FISCAL",
                        bold(8.).ink(BLACK),
                        Center,
                    );
                }
                y += repeat;
            }
            for line in &lines[..count] {
                match line {
                    Line::Text(s, font, align) => {
                        let x = match align {
                            Left => self.margin,
                            Right => self.width - self.margin,
                            Center => mid,
                        };
                        page.text(x, y + font.size, s, font.ink(BLACK), *align);
                    }
                    Line::Pair(a, b, font) => {
                        page.text(self.margin, y + font.size, a, font.ink(BLACK), Left);
                        page.text(
                            self.width - self.margin,
                            y + font.size,
                            b,
                            font.ink(BLACK),
                            Right,
                        );
                    }
                    Line::Rule => page.fill(self.margin, y + 4., self.width(), 0.65, BLACK),
                    Line::Code => page.qr(mid - MARK / 2., y + 4., MARK),
                }
                y += height(line);
            }
            pages.push(page);
            lines = &lines[count..];
        }
        Ok(pages)
    }
}

pub(super) fn layout(i: &Invoice, status: Status<'_>, paper: Paper) -> Result<Vec<Page>, Error> {
    let narrow = paper == Paper::Roll58;
    let body = normal(if narrow { 8. } else { 9. });
    let strong = bold(body.size);
    let mut t = Roll {
        width: if narrow { 58. * MM } else { 80. * MM },
        margin: 5. * MM,
        lines: Vec::new(),
    };
    t.write(status.banner(), strong, Center);
    if !status.live() {
        t.write("SIN VALIDEZ FISCAL", strong, Center);
    }
    t.rule();
    t.write(&i.issuer_name, bold(11.), Center);
    t.write(&format!("CUIT {}", i.cuit()), strong, Center);
    t.write(&i.issuer_vat, body, Center);
    t.write(&i.issuer_address, body, Center);
    t.row("Ingresos Brutos", &i.gross_income, body);
    if !i.activity_start.is_empty() {
        t.row("Inicio de actividades", &date(&i.activity_start)?, body);
    }
    t.rule();
    t.write(
        &format!("{} {}", i.title.to_uppercase(), i.class),
        bold(11.),
        Center,
    );
    t.write(&i.serial(), bold(11.), Center);
    t.row(
        &format!("Cód. {:03}", i.voucher_type),
        &date(&i.issue_date)?,
        body,
    );
    t.rule();
    t.write("CLIENTE", strong, Left);
    for s in [
        &i.customer_name,
        &i.customer_id,
        &i.customer_vat,
        &i.customer_address,
    ] {
        t.write(s, body, Left);
    }
    t.row("Venta", &i.payment_terms, body);
    t.rule();
    t.row(
        if i.tax_columns() {
            "DETALLE NETO"
        } else {
            "DETALLE"
        },
        i.currency_label(),
        strong,
    );
    for item in &i.items {
        t.write(&item.description, strong, Left);
        let line = format!(
            "{} {} x {}",
            decimal(&item.quantity, 0),
            item.unit,
            money(&item.unit_price)
        );
        t.row(&line, &money(&item.amount), body);
        if !item.tax.is_empty() {
            t.row("IVA", &item.tax, body);
        }
    }
    t.rule();
    for (k, v) in &i.totals {
        t.row(k, &money(v), body);
    }
    t.row(
        &format!("TOTAL {}", i.currency_label()),
        &money(&i.total),
        bold(10.),
    );
    if i.currency != "PES" {
        t.row("Tipo de cambio", &money(&i.exchange_rate), body);
    }
    for note in &i.notes {
        t.write(note, body, Left);
    }
    let footer = t.lines.len();
    t.rule();
    if let Some((doc, expiry)) = status.approval() {
        let a = doc.data().authorization;
        t.write(
            if status.live() {
                "Comprobante autorizado"
            } else {
                status.banner()
            },
            strong,
            Center,
        );
        t.row(kind(a), a.code(), strong);
        t.row(&format!("Vto. {}", kind(a)), &date(expiry)?, body);
        t.lines.push(Line::Code);
        t.write(
            if status.live() {
                "www.arca.gob.ar/fe/qr/"
            } else {
                "SIN VALIDEZ FISCAL"
            },
            strong,
            Center,
        );
    } else {
        t.write("BORRADOR", strong, Center);
        t.write("SIN VALIDEZ FISCAL", strong, Center);
    }
    t.pages(status, &i.serial(), footer)
}
