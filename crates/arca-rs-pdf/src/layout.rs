use arca_rs_documents::Authorization;

use crate::{Copies, Error, Form, Paper, Print};

const MM: f32 = 72.0 / 25.4;
pub(super) const MAX_LINES: usize = 4_096;
const MAX_INPUT_BYTES: usize = 128 * 1024;
const MAX_LOGO: u16 = 1_024;
pub(crate) const LOGO_HEIGHT: f32 = 32.0;

pub(crate) struct Layout {
    pub width: f32,
    pub margin: f32,
    pub size: f32,
    pub leading: f32,
    pub qr: f32,
    pub capacity: usize,
    pub cols: usize,
}

impl Layout {
    pub fn for_paper(paper: Paper, custom_margin: Option<u8>) -> Result<Self, Error> {
        // Courier and Courier-Bold use a fixed advance of 600 units per em.
        let (width, default, margins, size, qr, capacity) = match paper {
            Paper::A4 => (210., 16, 12..=20, 11., 42., 32),
            Paper::Roll58 => (58., 5, 5..=8, 8., 42., 48),
            Paper::Roll80 => (80., 4, 4..=14, 9., 46., 48),
        };
        let selected = custom_margin.unwrap_or(default);
        if !margins.contains(&selected) {
            return Err(Error::Margin);
        }
        let margin = f32::from(selected);
        Ok(Self {
            width: width * MM,
            margin: margin * MM,
            size,
            qr: qr * MM,
            leading: size * 1.45,
            capacity,
            cols: (((width - 2. * margin) * MM) / (size * 0.6)).floor() as usize,
        })
    }

    pub fn height(&self, paper: Paper, rows: usize, logo: bool, qr: bool) -> f32 {
        if paper == Paper::A4 {
            return 297. * MM;
        }
        self.margin * 2.
            + self.leading * (rows + 3) as f32
            + if logo { LOGO_HEIGHT } else { 0. }
            + if qr { self.qr } else { 0. }
    }
}

/// The caller controls custom section headings, never the authorized total.
/// Keep the role through line wrapping so layout never has to parse a string.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Role {
    Body,
    Issuer,
    Strong,
    Section,
    Item,
    Total,
    Footer,
}

pub(crate) struct Row {
    pub bytes: Vec<u8>,
    pub role: Role,
    pub keep_next: bool,
}

struct Rows {
    cols: usize,
    remaining: usize,
    rows: Vec<Row>,
}

impl Rows {
    fn push(&mut self, text: &str, role: Role) -> Result<(), Error> {
        self.remaining = self.remaining.checked_sub(text.len()).ok_or(Error::Limit)?;
        if self.rows.len() >= MAX_LINES {
            return Err(Error::Limit);
        }
        if text.is_empty() {
            return Err(Error::Text);
        }
        let encoded = text
            .chars()
            .map(|c| match c {
                ' '..='~' | '\u{a0}'..='\u{ff}' => Ok(c as u8),
                _ => Err(Error::Text),
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut rest = encoded.as_slice();
        while !rest.is_empty() {
            if self.rows.len() >= MAX_LINES {
                return Err(Error::Limit);
            }
            let mut end = rest.len().min(self.cols);
            if end < rest.len()
                && rest[end] != b' '
                && let Some(i) = rest[..end].iter().rposition(|&c| c == b' ')
                && i > 0
            {
                end = i;
            }
            self.rows.push(Row {
                bytes: rest[..end].to_vec(),
                role,
                keep_next: false,
            });
            rest = &rest[end..];
            if rest.first() == Some(&b' ') {
                rest = &rest[1..];
            }
        }
        Ok(())
    }
}

impl Print<'_> {
    pub(crate) fn labels(&self) -> &'static [&'static str] {
        if self.document.is_none() {
            return &["BORRADOR - SIN VALIDEZ"];
        }
        match self.copies {
            Copies::Original => &["ORIGINAL"],
            Copies::Duplicate => &["ORIGINAL", "DUPLICADO"],
            Copies::Triplicate => &["ORIGINAL", "DUPLICADO", "TRIPLICADO"],
        }
    }

    pub(crate) fn rows(&self, style: &Layout) -> Result<Vec<Row>, Error> {
        let cols = style.cols;
        if let Some(logo) = self.logo
            && (!(1..=MAX_LOGO).contains(&logo.width)
                || !(1..=MAX_LOGO).contains(&logo.height)
                || logo.pixels.len() != usize::from(logo.width) * usize::from(logo.height))
        {
            return Err(Error::Logo);
        }
        if self.lines.len() > MAX_LINES
            || self.items.len() > MAX_LINES
            || self.emphasis.len() > MAX_LINES
        {
            return Err(Error::Limit);
        }
        let mut emphasis = vec![false; self.lines.len()];
        for &index in self.emphasis {
            *emphasis
                .get_mut(index)
                .ok_or(Error::Field("emphasize_lines"))? = true;
        }
        let mut out = Rows {
            cols,
            remaining: MAX_INPUT_BYTES,
            rows: Vec::new(),
        };
        if self.issuer.trim().is_empty() {
            return Err(Error::Text);
        }
        if let Some(details) = self.details {
            let doc = self.document.ok_or(Error::Field("approval"))?;
            let title = details.title(doc, self.items)?;
            out.push(title, Role::Strong)?;
        }
        out.push(self.issuer, Role::Issuer)?;
        if let Some(doc) = self.document {
            let d = doc.data();
            out.push(&format!("CUIT {}", d.issuer_cuit), Role::Body)?;
            out.push(
                &format!(
                    "Tipo {:03}  {:05}-{:08}",
                    d.voucher_type, d.point_of_sale, d.voucher_number
                ),
                Role::Strong,
            )?;
            out.push(&format!("Fecha {}", d.issue_date), Role::Body)?;
            if let Some(details) = self.details {
                details.disclosures(|text| out.push(text, Role::Body))?;
                details.associations(doc, |group| {
                    let start = out.rows.len();
                    for text in group {
                        out.push(text, Role::Body)?;
                    }
                    let end = out.rows.len().saturating_sub(1).max(start);
                    for row in &mut out.rows[start..end] {
                        row.keep_next = true;
                    }
                    Ok(())
                })?;
            }
            if let Some(r) = d.recipient {
                out.push(
                    &format!("Receptor {} / {}", r.document_type, r.document_number),
                    Role::Body,
                )?;
            }
        }
        for (line, heading) in self.lines.iter().zip(emphasis) {
            out.push(line, if heading { Role::Section } else { Role::Body })?;
        }
        let mut sum = 0_i128;
        for (index, item) in self.items.iter().enumerate() {
            if item.description.trim().is_empty() {
                return Err(Error::Text);
            }
            sum += i128::from(item.hundredths);
            if matches!(self.details.map(|d| d.form), Some(Form::Tourism { refund_index, .. }|Form::TourismNote{refund_index:Some(refund_index),..}) if refund_index == index)
            {
                out.push("REINTEGRO IVA", Role::Strong)?;
            }
            out.push(item.description, Role::Item)?;
            let n = item.hundredths.unsigned_abs();
            let sign = if item.hundredths < 0 { "-" } else { "" };
            let price = format!("{sign}{}.{:02}", n / 100, n % 100);
            // Keep the amount with the description whenever the final row has space.
            if let Some(row) = out.rows.last_mut()
                && row.bytes.len() + 2 + price.len() <= cols
            {
                row.bytes.resize(cols - price.len(), b' ');
                row.bytes.extend_from_slice(price.as_bytes());
            } else {
                if let Some(row) = out.rows.last_mut() {
                    row.keep_next = true;
                }
                out.push(&format!("{price:>cols$}"), Role::Item)?;
            }
        }
        if let Some(doc) = self.document {
            let d = doc.data();
            if !self.items.is_empty() && d.amount.replace('.', "").parse::<i128>().ok() != Some(sum)
            {
                return Err(Error::Total);
            }
            let total = out.rows.len();
            out.push(&format!("TOTAL {} {}", d.currency, d.amount), Role::Total)?;
            out.push(&format!("Cotización {}", d.exchange_rate), Role::Body)?;
            let auth = match d.authorization {
                Authorization::Cae(code) => format!("CAE {code}"),
                Authorization::Caea(code) => format!("CAEA {code}"),
            };
            out.push(&auth, Role::Strong)?;
            // Keep a short footer with the authorization and the final QR.
            // Longer disclosures can still paginate independently.
            let last_auth = out.rows.len() - 1;
            if !self.footer.is_empty() {
                out.push(self.footer, Role::Footer)?;
            }
            let through = if out.rows.len() - total <= style.capacity {
                out.rows.len() - 1
            } else {
                last_auth
            };
            for row in &mut out.rows[total..through] {
                row.keep_next = true;
            }
        } else if !self.footer.is_empty() {
            out.push(self.footer, Role::Footer)?;
        }
        Ok(out.rows)
    }
}
