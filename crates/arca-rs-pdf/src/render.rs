use pdf_writer::{Content, Name, Pdf, Rect, Ref, Str};
use qrcode::{Color, QrCode};

use crate::{
    Error, Paper, Print,
    layout::{LOGO_HEIGHT, Layout, Role, Row},
};

const CATALOG: Ref = Ref::new(1);
const PAGES: Ref = Ref::new(2);
const REGULAR: Ref = Ref::new(3);
const BOLD: Ref = Ref::new(4);
pub(crate) const QR: Ref = Ref::new(5);
const LOGO: Ref = Ref::new(6);
const SANS: Ref = Ref::new(7);
const SANS_BOLD: Ref = Ref::new(8);

const TEXT: Name<'static> = Name(b"Body");
const STRONG: Name<'static> = Name(b"Heading");
const COPY: Name<'static> = Name(b"Sans");
const DISPLAY: Name<'static> = Name(b"Display");
const CODE: Name<'static> = Name(b"QR");
const BRAND: Name<'static> = Name(b"Logo");

pub(crate) fn qr_image(pdf: &mut Pdf, url: &str) -> Result<(), Error> {
    // QR Model 2 requires a clear margin of four modules on every side.
    // One grayscale bit per module, row-padded to whole bytes per PDF.
    const BORDER: usize = 4;
    let qr = QrCode::new(url).map_err(|_| Error::Qr)?;
    let side = qr.width() + 2 * BORDER;
    let stride = side.div_ceil(8);
    let mut pixels = vec![u8::MAX; side * stride];
    for y in 0..qr.width() {
        for x in 0..qr.width() {
            if qr[(x, y)] == Color::Dark {
                let column = x + BORDER;
                pixels[(y + BORDER) * stride + column / 8] &= !(0x80 >> (column % 8));
            }
        }
    }
    let mut image = pdf.image_xobject(QR, &pixels);
    image
        .width(side as i32)
        .height(side as i32)
        .bits_per_component(1)
        .interpolate(false);
    image.color_space().device_gray();
    Ok(())
}

pub(crate) fn place(
    canvas: &mut Content,
    name: Name<'_>,
    center: f32,
    top: f32,
    width: f32,
    height: f32,
) {
    canvas
        .save_state()
        .transform([width, 0., 0., height, center - width / 2., top - height])
        .x_object(name)
        .restore_state();
}

fn draw_text(canvas: &mut Content, font: Name<'_>, size: f32, x: f32, y: f32, bytes: &[u8]) {
    canvas
        .begin_text()
        .set_font(font, size)
        .next_line(x, y)
        .show(Str(bytes))
        .end_text();
}

// Keep the same wrapping and page breaks across display styles. Use the
// original fixed-width face for aligned prices and rows too wide for sans.
fn a4_font(row: &Row, width: f32, size: f32) -> (Name<'static>, f32) {
    let bold = !matches!(row.role, Role::Body | Role::Item | Role::Footer);
    if !matches!(row.role, Role::Total | Role::Item) {
        // Upper bounds in ems for both standard Helvetica faces in WinAnsi.
        let advance: f32 = row
            .bytes
            .iter()
            .map(|&b| match b {
                b' ' | b'.' | b',' | b':' | b'i' | b'l' => 0.34,
                b'm' | b'w' => 0.90,
                b'a'..=b'z' | b'0'..=b'9' => 0.62,
                _ => 1.1,
            })
            .sum();
        if advance * size <= width {
            return (if bold { DISPLAY } else { COPY }, size);
        }
    }
    let fit = width / (row.bytes.len() as f32 * 0.6);
    (if bold { STRONG } else { TEXT }, size.min(fit))
}

impl Role {
    fn extra_space(self) -> f32 {
        match self {
            Self::Issuer | Self::Total => 22.,
            Self::Section => 19.,
            Self::Strong | Self::Footer => 8.,
            Self::Item | Self::Body => 3.,
        }
    }
}

fn a4_body(
    canvas: &mut Content,
    s: &Layout,
    mut top: f32,
    bottom: f32,
    rows: &[Row],
    label: &str,
    number: &str,
) {
    const HEADER: f32 = 36.;
    const INSET: f32 = 9.;
    const COUNTER: f32 = 10.;
    let width = s.width - 2. * s.margin;
    let right = s.width - s.margin;
    canvas.set_fill_rgb(0.08, 0.28, 0.64);
    draw_text(canvas, DISPLAY, 12., s.margin, top - 13., label.as_bytes());
    draw_text(
        canvas,
        TEXT,
        COUNTER,
        right - number.len() as f32 * 0.6 * COUNTER,
        top - 13.,
        number.as_bytes(),
    );
    canvas.rect(s.margin, top - 24., width, 1.4).fill_nonzero();
    top -= HEADER;

    // Distribute only the space left after the logo, QR, and every baseline.
    // Even at the largest margin a full page has room for the base leading.
    let spare = top - bottom - s.leading * rows.len() as f32;
    debug_assert!(spare >= 0.);
    let desired: f32 = rows.iter().map(|row| row.role.extra_space()).sum();
    let scale = (spare / desired).clamp(0., 1.);
    for row in rows {
        let extra = row.role.extra_space() * scale;
        let gap = if matches!(row.role, Role::Section | Role::Total) {
            extra * 0.45
        } else {
            0.
        };
        let height = s.leading + extra - gap;
        top -= gap + height;
        let mut x = s.margin + INSET;
        let size: f32 = match row.role {
            Role::Issuer => {
                canvas.set_fill_rgb(0.05, 0.12, 0.23);
                x = s.margin;
                20.
            }
            Role::Section => {
                canvas
                    .set_fill_rgb(0.93, 0.96, 1.)
                    .rect(s.margin, top, width, height)
                    .fill_nonzero();
                canvas
                    .set_fill_rgb(0.08, 0.28, 0.64)
                    .rect(s.margin, top, 2.5, height)
                    .fill_nonzero();
                12.
            }
            Role::Total => {
                canvas
                    .set_fill_rgb(0.08, 0.28, 0.64)
                    .rect(s.margin, top, width, height)
                    .fill_nonzero();
                canvas.set_fill_gray(1.);
                15.
            }
            Role::Strong => {
                canvas.set_fill_rgb(0.08, 0.28, 0.64);
                12.
            }
            Role::Footer => {
                canvas.set_fill_rgb(0.26, 0.32, 0.40);
                10.
            }
            Role::Body | Role::Item => {
                canvas.set_fill_rgb(0.11, 0.17, 0.25);
                s.size
            }
        };
        let (font, size) = a4_font(row, width - 2. * INSET, size.min(height * 0.68));
        if row.role == Role::Total {
            x = right - INSET - row.bytes.len() as f32 * size * 0.6;
        }
        draw_text(
            canvas,
            font,
            size,
            x,
            top + height * 0.5 - size * 0.34,
            &row.bytes,
        );
    }
}

struct Page<'a> {
    job: &'a Print<'a>,
    style: &'a Layout,
    paper: Paper,
    label: &'static str,
    index: usize,
    count: usize,
}

impl Page<'_> {
    fn write(&self, pdf: &mut Pdf, id: Ref, stream: Ref, rows: &[Row]) {
        let s = self.style;
        let logo = self.job.logo.filter(|_| self.index == 0);
        let code = self.job.document.is_some() && self.index + 1 == self.count;
        let height = s.height(self.paper, rows.len(), logo.is_some(), code);
        {
            let mut page = pdf.page(id);
            page.media_box(Rect::new(0., 0., s.width, height))
                .parent(PAGES)
                .contents(stream);
            let mut resources = page.resources();
            {
                let mut fonts = resources.fonts();
                fonts.pair(TEXT, REGULAR).pair(STRONG, BOLD);
                if self.paper == Paper::A4 {
                    fonts.pair(COPY, SANS).pair(DISPLAY, SANS_BOLD);
                }
            }
            if code || logo.is_some() {
                let mut images = resources.x_objects();
                if code {
                    images.pair(CODE, QR);
                }
                if logo.is_some() {
                    images.pair(BRAND, LOGO);
                }
            }
        }
        let mut canvas = Content::new();
        let mut y = height - s.margin;
        if let Some(mark) = logo {
            let scale = ((s.width - s.margin * 2.) / f32::from(mark.width))
                .min((LOGO_HEIGHT - 4.) / f32::from(mark.height));
            place(
                &mut canvas,
                BRAND,
                s.width / 2.,
                y,
                f32::from(mark.width) * scale,
                f32::from(mark.height) * scale,
            );
            y -= LOGO_HEIGHT;
        }
        let number = format!("Hoja {} / {}", self.index + 1, self.count);
        if self.paper == Paper::A4 {
            let bottom = s.margin + if code { s.qr + s.leading } else { 0. };
            a4_body(&mut canvas, s, y, bottom, rows, self.label, &number);
        } else {
            y -= s.size;
            draw_text(
                &mut canvas,
                STRONG,
                s.size,
                s.margin,
                y,
                self.label.as_bytes(),
            );
            y -= s.leading;
            draw_text(&mut canvas, TEXT, s.size, s.margin, y, number.as_bytes());
            canvas
                .rect(s.margin, y - s.leading * 0.45, s.width - 2. * s.margin, 0.8)
                .fill_nonzero();
            canvas.set_fill_gray(0.);
            y -= s.leading * 0.5;
            for row in rows {
                y -= s.leading;
                let bold = matches!(row.role, Role::Issuer | Role::Strong | Role::Total);
                draw_text(
                    &mut canvas,
                    if bold { STRONG } else { TEXT },
                    s.size,
                    s.margin,
                    y,
                    &row.bytes,
                );
            }
        }
        if code {
            let (center, top) = if self.paper == Paper::A4 {
                let top = s.margin + s.qr;
                canvas.set_fill_rgb(0.06, 0.26, 0.59);
                canvas
                    .rect(s.margin, top + s.leading / 2., s.width - 2. * s.margin, 0.8)
                    .fill_nonzero();
                draw_text(
                    &mut canvas,
                    DISPLAY,
                    13.,
                    s.margin,
                    top - s.leading * 2.,
                    b"VERIFICAR COMPROBANTE",
                );
                canvas.set_fill_gray(0.);
                draw_text(
                    &mut canvas,
                    TEXT,
                    s.size,
                    s.margin,
                    top - s.leading * 3.5,
                    b"www.arca.gob.ar/fe/qr/",
                );
                (s.width - s.margin - s.qr / 2., top)
            } else {
                (s.width / 2., y - s.leading * 0.5)
            };
            place(&mut canvas, CODE, center, top, s.qr, s.qr);
        }
        pdf.stream(stream, &canvas.finish());
    }
}

pub(crate) fn render(job: &Print<'_>, paper: Paper) -> Result<Vec<u8>, Error> {
    let style = Layout::for_paper(paper, job.margin_mm)?;
    let rows = job.rows(&style)?;
    let mut pdf = Pdf::new();
    pdf.catalog(CATALOG).pages(PAGES);
    for (id, font) in [(REGULAR, Name(b"Courier")), (BOLD, Name(b"Courier-Bold"))] {
        pdf.type1_font(id)
            .base_font(font)
            .encoding_predefined(Name(b"WinAnsiEncoding"));
    }
    if paper == Paper::A4 {
        for (id, font) in [
            (SANS, Name(b"Helvetica")),
            (SANS_BOLD, Name(b"Helvetica-Bold")),
        ] {
            pdf.type1_font(id)
                .base_font(font)
                .encoding_predefined(Name(b"WinAnsiEncoding"));
        }
    }
    if let Some(doc) = job.document {
        qr_image(&mut pdf, &doc.qr_url())?;
    }
    if let Some(logo) = job.logo {
        let mut image = pdf.image_xobject(LOGO, logo.pixels);
        image
            .width(i32::from(logo.width))
            .height(i32::from(logo.height))
            .bits_per_component(8);
        image.color_space().device_gray();
    }
    let mut pages = Vec::with_capacity(rows.len().div_ceil(style.capacity));
    let mut remaining = rows.as_slice();
    while !remaining.is_empty() {
        let mut end = remaining.len().min(style.capacity);
        while end > 0 && remaining[end - 1].keep_next {
            end -= 1;
        }
        if end == 0 {
            return Err(Error::Limit);
        }
        let (page, rest) = remaining.split_at(end);
        pages.push(page);
        remaining = rest;
    }
    let count = pages.len();
    let mut ids = Vec::with_capacity(count * job.labels().len());
    let mut next = Ref::new(if paper == Paper::A4 { 9 } else { 7 });
    for label in job.labels() {
        for (index, chunk) in pages.iter().enumerate() {
            let id = next.bump();
            ids.push(id);
            Page {
                job,
                style: &style,
                paper,
                label,
                index,
                count,
            }
            .write(&mut pdf, id, next.bump(), chunk);
        }
    }
    let pages = i32::try_from(ids.len()).map_err(|_| Error::Limit)?;
    pdf.pages(PAGES).kids(ids).count(pages);
    Ok(pdf.finish())
}
