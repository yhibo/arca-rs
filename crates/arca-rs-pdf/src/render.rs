use pdf_writer::{Content, Name, Pdf, Rect, Ref, Str};
use qrcode::{Color, QrCode};

use crate::{
    Error, Paper, Print,
    layout::{LOGO_HEIGHT, Layout, Row},
};

const CATALOG: Ref = Ref::new(1);
const PAGES: Ref = Ref::new(2);
const REGULAR: Ref = Ref::new(3);
const BOLD: Ref = Ref::new(4);
const QR: Ref = Ref::new(5);
const LOGO: Ref = Ref::new(6);
const FIRST_PAGE: Ref = Ref::new(7);

const TEXT: Name<'static> = Name(b"Body");
const STRONG: Name<'static> = Name(b"Heading");
const CODE: Name<'static> = Name(b"QR");
const BRAND: Name<'static> = Name(b"Logo");

fn qr_image(pdf: &mut Pdf, url: &str) -> Result<(), Error> {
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

fn place(canvas: &mut Content, name: Name<'_>, center: f32, top: f32, width: f32, height: f32) {
    canvas
        .save_state()
        .transform([width, 0., 0., height, center - width / 2., top - height])
        .x_object(name)
        .restore_state();
}

fn draw_text(canvas: &mut Content, style: &Layout, y: f32, bytes: &[u8], bold: bool) {
    canvas
        .begin_text()
        .set_font(if bold { STRONG } else { TEXT }, style.size)
        .next_line(style.margin, y)
        .show(Str(bytes))
        .end_text();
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
            resources.fonts().pair(TEXT, REGULAR).pair(STRONG, BOLD);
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
        if self.paper == Paper::A4 {
            canvas.set_fill_rgb(0.06, 0.26, 0.59);
        }
        y -= s.size;
        draw_text(&mut canvas, s, y, self.label.as_bytes(), true);
        y -= s.leading;
        let number = format!("Hoja {} / {}", self.index + 1, self.count);
        draw_text(&mut canvas, s, y, number.as_bytes(), false);
        canvas
            .rect(s.margin, y - s.leading * 0.45, s.width - 2. * s.margin, 0.8)
            .fill_nonzero();
        canvas.set_fill_gray(0.);
        y -= s.leading * 0.5;
        for row in rows {
            y -= s.leading;
            draw_text(&mut canvas, s, y, &row.bytes, row.bold);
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
                    s,
                    top - s.leading * 2.,
                    b"VERIFICAR COMPROBANTE",
                    true,
                );
                canvas.set_fill_gray(0.);
                draw_text(
                    &mut canvas,
                    s,
                    top - s.leading * 3.5,
                    b"www.arca.gob.ar/fe/qr/",
                    false,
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
    let mut next = FIRST_PAGE;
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
