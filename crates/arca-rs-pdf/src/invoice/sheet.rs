//! A4 portrait. The invoice identity and column headings repeat on every page.
//! Only the final page carries the total, authorization and verification mark.
use super::{Error, Invoice, Status, canvas::*, date, decimal, kind, money};

const WIDTH: f32 = 210. * MM;
const HEIGHT: f32 = 297. * MM;
const LEFT: f32 = 30.;
const RIGHT: f32 = WIDTH - LEFT;
const MID: f32 = WIDTH / 2.;
const INNER: f32 = RIGHT - LEFT;
const FOOT: f32 = HEIGHT - 142.;
const QR_SIZE: f32 = 38. * MM;
const LINE: f32 = 12.;
const SUMMARY_GAP: f32 = 14.;
const TITLE_TOP: f32 = 48.;
const COLUMN_WIDTH: f32 = INNER / 2. - 22.;
const TABLE_BAR: f32 = 24.;
const GUTTER: f32 = 8.;

fn field(page: &mut Page, x: f32, y: f32, w: f32, label: &str, value: &str) -> Result<(), Error> {
    let value = display(value);
    let caption = normal(8.).ink(MUTED);
    page.text(x, y, label, caption, Left);
    let offset = if label.is_empty() {
        0.
    } else {
        caption.width(label) + 4.
    };
    let f = bold(8.7).fit(value, w - offset);
    if f.size < 6.8 {
        return Err(Error::Limit);
    }
    page.text(x + offset, y, value, f, Left);
    Ok(())
}

fn display(value: &str) -> &str {
    if value.trim().is_empty() {
        "Sin informar"
    } else {
        value
    }
}

// Measure commercial identity once, then repeat the same header on each page.
struct Identity {
    name: Vec<String>,
    name_font: Font,
    address: Vec<String>,
    vat: Vec<String>,
    registration: Vec<String>,
    bottom: f32,
}
impl Identity {
    fn new(i: &Invoice) -> Self {
        let name_font = bold(16.).fit(&i.issuer_name, 223.);
        let name_font = if name_font.size < 10. {
            bold(10.)
        } else {
            name_font
        };
        let name = name_font.wrap(&i.issuer_name, 223.);
        let address = normal(9.5).wrap(display(&i.issuer_address), COLUMN_WIDTH);
        let vat = bold(8.7).wrap(display(&i.issuer_vat), COLUMN_WIDTH);
        let registration = bold(8.7).wrap(display(&i.gross_income), COLUMN_WIDTH - 70.);
        let extra_left = name.len().saturating_sub(2)
            + address.len().saturating_sub(2)
            + vat.len().saturating_sub(1);
        let extra_right = registration.len().saturating_sub(1);
        let bottom = TITLE_TOP + 126. + extra_left.max(extra_right) as f32 * LINE;
        Self {
            name,
            name_font,
            address,
            vat,
            registration,
            bottom,
        }
    }

    fn header(
        &self,
        p: &mut Page,
        i: &Invoice,
        status: Status<'_>,
        index: usize,
        count: usize,
    ) -> Result<(), Error> {
        let y = TITLE_TOP;
        p.fill(LEFT, y - 21., 9., 9., ACCENT);
        p.text(
            LEFT + 15.,
            y - 13.,
            status.banner(),
            bold(9.).ink(ACCENT),
            Left,
        );
        if !status.live() {
            p.text(MID, y - 13., "SIN VALIDEZ FISCAL", bold(9.), Center);
        }
        p.text(
            RIGHT,
            y - 13.,
            &format!("Pág. {} / {count}", index + 1),
            normal(8.5).ink(MUTED),
            Right,
        );
        p.frame(LEFT, y, INNER, self.bottom - y, INK);
        p.fill(LEFT, y, INNER, 1.65, INK);
        p.fill(MID, y, 0.7, self.bottom - y, INK);
        p.fill(MID - 25., y, 50., 53., INK);
        p.text(MID, y + 33., &i.class, bold(31.).ink(WHITE), Center);
        p.text(
            MID,
            y + 45.,
            &format!("CÓD. {:03}", i.voucher_type),
            bold(7.6).ink(WHITE),
            Center,
        );
        let l = LEFT + 11.;
        p.text(l, y + 16., "RAZÓN SOCIAL", bold(7.5).ink(MUTED), Left);
        for (n, line) in self.name.iter().enumerate() {
            p.text(l, y + 34. + n as f32 * LINE, line, self.name_font, Left);
        }
        let addr_y = y + 65. + self.name.len().saturating_sub(2) as f32 * LINE;
        p.text(l, addr_y, "DOMICILIO COMERCIAL", bold(7.5).ink(MUTED), Left);
        for (n, line) in self.address.iter().enumerate() {
            p.text(l, addr_y + 13. + n as f32 * LINE, line, normal(9.5), Left);
        }
        let vat_y = addr_y + 37. + self.address.len().saturating_sub(2) as f32 * LINE;
        p.text(
            l,
            vat_y,
            "CONDICIÓN FRENTE AL IVA",
            bold(7.5).ink(MUTED),
            Left,
        );
        for (n, line) in self.vat.iter().enumerate() {
            p.text(l, vat_y + 13. + n as f32 * LINE, line, bold(8.7), Left);
        }
        let label = i.title.to_uppercase();
        let font = bold(18.).fit(&label, 224.);
        if font.size < 8. {
            return Err(Error::Limit);
        }
        p.text(MID + 35., y + 23., &label, font, Left);
        let serial = format!(
            "Punto de venta  {:05}    Comp. Nro.  {:08}",
            i.point_of_sale, i.number
        );
        p.text(
            MID + 35.,
            y + 39.,
            &serial,
            bold(9.3).fit(&serial, 224.),
            Left,
        );
        let x = MID + 11.;
        field(
            p,
            x,
            y + 66.,
            COLUMN_WIDTH,
            "Fecha de emisión:",
            &date(&i.issue_date)?,
        )?;
        field(p, x, y + 82., COLUMN_WIDTH, "CUIT:", &i.cuit())?;
        p.text(x, y + 98., "Ingresos Brutos:", normal(8.).ink(MUTED), Left);
        for (n, line) in self.registration.iter().enumerate() {
            p.text(x + 64., y + 98. + n as f32 * LINE, line, bold(8.7), Left);
        }
        let start = if i.activity_start.is_empty() {
            String::new()
        } else {
            date(&i.activity_start)?
        };
        field(
            p,
            x,
            y + 114. + self.registration.len().saturating_sub(1) as f32 * LINE,
            COLUMN_WIDTH,
            "Fecha de inicio de actividades:",
            &start,
        )?;
        Ok(())
    }
}

struct Buyer {
    left: Vec<(String, Font)>,
    right: Vec<(String, Font)>,
    height: f32,
}
impl Buyer {
    fn new(i: &Invoice) -> Self {
        let column = |fields: [(&str, &str); 3], width: f32| {
            let mut lines = Vec::new();
            for (label, value) in fields {
                if value.is_empty() {
                    continue;
                }
                lines.push((label.to_owned(), bold(7.6).ink(MUTED)));
                let font = bold(9.5);
                lines.extend(font.wrap(value, width).into_iter().map(|v| (v, font)));
            }
            lines
        };
        let left = column(
            [
                ("APELLIDO Y NOMBRE / RAZÓN SOCIAL", &i.customer_name),
                ("DOMICILIO", &i.customer_address),
                ("", ""),
            ],
            290.,
        );
        let right = column(
            [
                ("IDENTIFICACIÓN", &i.customer_id),
                ("CONDICIÓN FRENTE AL IVA", &i.customer_vat),
                ("CONDICIÓN DE VENTA", &i.payment_terms),
            ],
            196.,
        );
        let height = left.len().max(right.len()) as f32 * LINE + 14.;
        Self {
            left,
            right,
            height,
        }
    }
    fn draw(&self, p: &mut Page, top: f32) {
        p.fill(LEFT, top, INNER, self.height, SOFT);
        p.frame(LEFT, top, INNER, self.height, RULE);
        p.fill(LEFT + 313., top + 7., 0.5, self.height - 14., RULE);
        for (x, column) in [(LEFT + 11., &self.left), (LEFT + 324., &self.right)] {
            for (j, (value, font)) in column.iter().enumerate() {
                p.text(x, top + 15. + j as f32 * LINE, value, *font, Left);
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Column {
    label: &'static str,
    width: f32,
    align: Align,
}

fn columns(tax: bool) -> [Column; 6] {
    [
        Column {
            label: "Producto / Servicio",
            width: if tax { INNER - 338. } else { INNER - 287. },
            align: Left,
        },
        Column {
            label: "Cantidad",
            width: 55.,
            align: Right,
        },
        Column {
            label: "Unidad",
            width: 49.,
            align: Center,
        },
        Column {
            label: if tax { "P. unit. neto" } else { "P. unitario" },
            width: 88.,
            align: Right,
        },
        Column {
            label: "IVA",
            width: if tax { 51. } else { 0. },
            align: Center,
        },
        Column {
            label: if tax { "Subtotal neto" } else { "Subtotal" },
            width: 95.,
            align: Right,
        },
    ]
}

impl Column {
    fn anchor(self, x: f32) -> f32 {
        match self.align {
            Left => x + GUTTER,
            Center => x + self.width / 2.,
            Right => x + self.width - GUTTER,
        }
    }
}
struct Detail {
    values: Vec<Vec<String>>,
    height: f32,
}
impl Detail {
    fn new(values: [String; 6], cols: &[Column; 6]) -> Result<Self, Error> {
        let mut cells = Vec::new();
        for (j, (s, col)) in values.into_iter().zip(cols).enumerate() {
            let w = col.width - 2. * GUTTER;
            let rows = if s.is_empty() {
                Vec::new()
            } else if matches!(j, 1 | 3 | 5) {
                if normal(9.).fit(&s, w).size < 6.5 {
                    return Err(Error::Limit);
                }
                vec![s]
            } else {
                normal(9.).wrap(&s, w)
            };
            cells.push(rows);
        }
        let height = cells.iter().map(Vec::len).max().unwrap_or(1) as f32 * LINE + 13.;
        Ok(Self {
            values: cells,
            height,
        })
    }
    fn draw(&self, p: &mut Page, cols: &[Column; 6], y: f32) {
        let mut x = LEFT;
        for (j, (values, col)) in self.values.iter().zip(cols).enumerate() {
            for (k, text) in values.iter().enumerate() {
                let font = if j == 5 { bold(9.) } else { normal(9.) };
                p.text(
                    col.anchor(x),
                    y + 16. + k as f32 * LINE,
                    text,
                    font.fit(text, col.width - 2. * GUTTER),
                    col.align,
                );
            }
            x += col.width;
        }
        p.fill(LEFT, y + self.height - 0.5, INNER, 0.5, RULE);
    }
}

fn table(p: &mut Page, cols: &[Column; 6], top: f32, bottom: f32) {
    p.fill(LEFT, top, INNER, TABLE_BAR, INK);
    let mut x = LEFT;
    for col in cols {
        if col.width > 0. {
            p.text(
                col.anchor(x),
                top + 15.5,
                col.label,
                bold(8.1).ink(WHITE),
                col.align,
            );
            p.fill(x, top + TABLE_BAR, 0.45, bottom - top - TABLE_BAR, RULE);
        }
        x += col.width;
    }
    p.fill(
        RIGHT - 0.45,
        top + TABLE_BAR,
        0.45,
        bottom - top - TABLE_BAR,
        RULE,
    );
    p.fill(LEFT, bottom - 0.6, INNER, 0.6, RULE);
}

fn summary(p: &mut Page, i: &Invoice, y: f32) -> Result<(), Error> {
    let x = RIGHT - 244.;
    p.text(LEFT + 1., y + 11., "MONEDA", bold(7.7).ink(MUTED), Left);
    let label = match i.currency.as_str() {
        "DOL" => "Dólares estadounidenses (USD)",
        "PES" => "Pesos argentinos (ARS)",
        _ => i.currency_label(),
    };
    p.text(LEFT + 1., y + 27., label, bold(10.), Left);
    if i.currency != "PES" {
        p.text(
            LEFT + 1.,
            y + 44.,
            &format!("Tipo de cambio: {} ARS", money(&i.exchange_rate)),
            normal(9.),
            Left,
        );
    }
    for (j, (key, value)) in i.totals.iter().enumerate() {
        let line = y + 18. * j as f32;
        let font = normal(9.).fit(key, 131.);
        if font.size < 7. {
            return Err(Error::Limit);
        }
        p.text(x + 9., line + 12., key, font, Left);
        let amount = money(value);
        let amount_font = bold(9.).fit(&amount, 90.);
        if amount_font.size < 7. {
            return Err(Error::Limit);
        }
        p.text(RIGHT - 9., line + 12., &amount, amount_font, Right);
        p.fill(x, line + 17., RIGHT - x, 0.5, RULE);
    }
    let total = y + 18. * i.totals.len() as f32 + 3.;
    p.fill(x, total, RIGHT - x, 32., ACCENT);
    p.text(
        x + 10.,
        total + 20.,
        "Importe total",
        bold(11.).ink(WHITE),
        Left,
    );
    let text = format!("{} {}", i.currency_label(), money(&i.total));
    p.text(
        RIGHT - 10.,
        total + 20.,
        &text,
        bold(14.).ink(WHITE).fit(&text, 143.),
        Right,
    );
    Ok(())
}

fn footer(p: &mut Page, status: Status<'_>, last: bool) -> Result<(), Error> {
    p.fill(LEFT, FOOT, INNER, 1.1, INK);
    if !last {
        p.text(
            RIGHT,
            FOOT + 23.,
            "Continúa en la página siguiente",
            bold(9.),
            Right,
        );
        return Ok(());
    }
    if let Some((doc, expires)) = status.approval() {
        p.qr(LEFT, FOOT + 6., QR_SIZE);
        let x = LEFT + QR_SIZE + 9.;
        let (heading, caption) = match status {
            Status::Sample { .. } => (
                "Ejemplo de verificación",
                "Datos del ejemplo público de ARCA.",
            ),
            Status::Homologation { .. } => {
                ("Comprobante de prueba", "Entorno de homologación de ARCA.")
            }
            _ => (
                "Comprobante autorizado",
                "Verificación electrónica en ARCA.",
            ),
        };
        p.text(x, FOOT + 36., heading, bold(11.), Left);
        p.text(x, FOOT + 53., caption, normal(8.).ink(MUTED), Left);
        p.text(
            x,
            FOOT + 70.,
            if status.live() {
                "www.arca.gob.ar/fe/qr/"
            } else {
                "SIN VALIDEZ FISCAL"
            },
            bold(8.).ink(ACCENT),
            Left,
        );
        let auth = doc.data().authorization;
        p.text(
            RIGHT,
            FOOT + 29.,
            &format!("{} N°", kind(auth)),
            bold(8.).ink(MUTED),
            Right,
        );
        p.text(RIGHT, FOOT + 48., auth.code(), bold(15.), Right);
        p.text(
            RIGHT,
            FOOT + 68.,
            &format!("Fecha de Vto. de {}: {}", kind(auth), date(expires)?),
            normal(9.),
            Right,
        );
    } else {
        p.text(
            LEFT,
            FOOT + 29.,
            "BORRADOR · SIN VALIDEZ FISCAL",
            bold(11.),
            Left,
        );
        p.text(
            LEFT,
            FOOT + 47.,
            "Vista previa sin autorización. No se reservó numeración en ARCA.",
            normal(9.).ink(MUTED),
            Left,
        );
    }
    Ok(())
}

enum Block {
    Item(Detail),
    Note(String),
}
impl Block {
    fn height(&self) -> f32 {
        match self {
            Self::Item(row) => row.height,
            Self::Note(_) => LINE + 2.,
        }
    }
}
pub(super) fn layout(i: &Invoice, status: Status<'_>) -> Result<Vec<Page>, Error> {
    let buyer = Buyer::new(i);
    let id = Identity::new(i);
    let top = id.bottom + buyer.height + 20.;
    let cols = columns(i.tax_columns());
    let mut blocks = Vec::new();
    for row in &i.items {
        let cells = [
            row.description.clone(),
            decimal(&row.quantity, 0),
            row.unit.clone(),
            money(&row.unit_price),
            row.tax.clone(),
            money(&row.amount),
        ];
        blocks.push(Block::Item(Detail::new(cells, &cols)?));
    }
    for note in &i.notes {
        for s in normal(9.).wrap(note, INNER - 2. * GUTTER) {
            blocks.push(Block::Note(s));
        }
    }
    let reserved = (i.totals.len() as f32 * 18. + 35.).max(48.) + SUMMARY_GAP;
    let bottom = FOOT - reserved - SUMMARY_GAP;
    let available = bottom - top - TABLE_BAR;
    if available < 25. {
        return Err(Error::Limit);
    }
    let mut breaks = vec![0];
    let mut used = 0.;
    for (n, b) in blocks.iter().enumerate() {
        let h = b.height();
        if h > available {
            return Err(Error::Limit);
        }
        if used + h > available {
            breaks.push(n);
            used = 0.;
        }
        used += h;
    }
    let count = breaks.len();
    if count > 256 {
        return Err(Error::Limit);
    }
    breaks.push(blocks.len());
    let mut pages = Vec::new();
    for (index, window) in breaks.windows(2).enumerate() {
        let mut p = Page::new(WIDTH, HEIGHT);
        id.header(&mut p, i, status, index, count)?;
        buyer.draw(&mut p, id.bottom + 6.);
        let last = index + 1 == count;
        let rows = &blocks[window[0]..window[1]];
        let mut y = top + TABLE_BAR;
        let item_count = rows
            .iter()
            .take_while(|b| matches!(b, Block::Item(_)))
            .count();
        let (items, notes) = rows.split_at(item_count);
        let end = bottom - notes.iter().map(Block::height).sum::<f32>();
        if items.is_empty() {
            p.text(LEFT, top + 14., "Información adicional", bold(10.), Left);
        } else {
            table(&mut p, &cols, top, end);
            for row in items {
                if let Block::Item(detail) = row {
                    detail.draw(&mut p, &cols, y);
                    y += row.height();
                }
            }
            y = end;
        }
        for note in notes {
            if let Block::Note(s) = note {
                p.fill(LEFT, y, INNER, note.height(), SOFT);
                p.fill(LEFT, y, 2., note.height(), ACCENT);
                p.text(LEFT + GUTTER, y + 10., s, normal(9.), Left);
                y += note.height();
            }
        }
        if last {
            summary(&mut p, i, bottom + SUMMARY_GAP)?;
        }
        footer(&mut p, status, last)?;
        pages.push(p);
    }
    Ok(pages)
}
