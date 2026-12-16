//! Top-down drawing in PDF points. Measurements never alter fiscal values.
use super::{Error, Status};
use crate::render::{QR, place, qr_image};
use pdf_writer::{Content, Name, Pdf, Rect, Ref, Str};

pub(super) const MM: f32 = 72. / 25.4;
pub(super) type Color = [u8; 3];
pub(super) const INK: Color = [21, 34, 53];
pub(super) const MUTED: Color = [66, 81, 100];
pub(super) const RULE: Color = [173, 186, 200];
pub(super) const SOFT: Color = [241, 245, 249];
pub(super) const ACCENT: Color = [12, 66, 115];
pub(super) const WHITE: Color = [255; 3];
pub(super) const BLACK: Color = [0; 3];
const REG: Name<'static> = Name(b"Regular");
const BOLD: Name<'static> = Name(b"Bold");
const CODE: Name<'static> = Name(b"QR");
const ROOT: Ref = Ref::new(1);
const PAGES: Ref = Ref::new(2);
const BODY: Ref = Ref::new(3);
const TITLE: Ref = Ref::new(4);
const START: Ref = Ref::new(7);

#[derive(Clone, Copy)]
pub(super) enum Align {
    Left,
    Right,
    Center,
}
pub(super) use Align::{Center, Left, Right};

#[derive(Clone, Copy)]
pub(super) struct Font {
    pub size: f32,
    bold: bool,
    color: Color,
}
pub(super) fn normal(size: f32) -> Font {
    Font {
        size,
        bold: false,
        color: INK,
    }
}
pub(super) fn bold(size: f32) -> Font {
    Font {
        bold: true,
        ..normal(size)
    }
}

// Advances in 1/1000 em for WinAnsi Helvetica and Helvetica-Bold. Wrapping
// uses the wider face for accents and uncommon punctuation.
fn advance(c: char, bold: bool) -> u16 {
    const ROMAN: [u16; 26] = [
        667, 667, 722, 722, 667, 611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667, 778, 722,
        667, 611, 722, 667, 944, 667, 667, 611,
    ];
    const HEAVY: [u16; 26] = [
        722, 722, 722, 722, 667, 611, 778, 722, 278, 556, 722, 611, 833, 722, 778, 667, 778, 722,
        667, 611, 722, 667, 944, 667, 667, 611,
    ];
    const LOWER: [u16; 26] = [
        556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500, 222, 833, 556, 556, 556, 556, 333,
        500, 278, 556, 500, 722, 500, 500, 500,
    ];
    const STRONG: [u16; 26] = [
        556, 611, 556, 611, 556, 333, 611, 611, 278, 278, 556, 278, 889, 611, 611, 611, 611, 389,
        556, 333, 611, 556, 778, 556, 556, 500,
    ];
    match c {
        '0'..='9' | '$' => 556,
        '.' | ',' | ' ' | '/' => 278,
        ':' => {
            if bold {
                333
            } else {
                278
            }
        }
        '(' | ')' | '-' => 333,
        '%' => 889,
        'º' | '°' | '·' => 410,
        'A'..='Z' => (if bold { HEAVY } else { ROMAN })[c as usize - 'A' as usize],
        'a'..='z' => (if bold { STRONG } else { LOWER })[c as usize - 'a' as usize],
        'á' | 'é' | 'í' | 'ó' | 'ú' | 'ñ' | 'ü' => 612,
        _ => 1100,
    }
}
impl Font {
    pub fn ink(self, color: Color) -> Self {
        Self { color, ..self }
    }
    pub fn width(self, s: &str) -> f32 {
        s.chars()
            .map(|c| u32::from(advance(c, self.bold)))
            .sum::<u32>() as f32
            * self.size
            / 1000.
    }
    pub fn fit(self, s: &str, width: f32) -> Self {
        let measured = self.width(s);
        if measured <= width {
            return self;
        }
        Self {
            size: self.size * width / measured,
            ..self
        }
    }
    pub fn wrap(self, s: &str, width: f32) -> Vec<String> {
        let mut rows = Vec::new();
        let mut rest = s.trim();
        while !rest.is_empty() {
            let mut used = 0.;
            let mut last_space = 0;
            let mut end = rest.len();
            for (i, c) in rest.char_indices() {
                if c == ' ' {
                    last_space = i;
                }
                used += f32::from(advance(c, self.bold)) * self.size / 1000.;
                if used > width && i > 0 {
                    end = if last_space > 0 { last_space } else { i };
                    break;
                }
            }
            rows.push(rest[..end].trim_end().to_owned());
            rest = rest[end..].trim_start();
        }
        rows
    }
}

pub(super) struct Page {
    canvas: Content,
    width: f32,
    height: f32,
    code: bool,
}
impl Page {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            canvas: Content::new(),
            width,
            height,
            code: false,
        }
    }
    fn ink(&mut self, [r, g, b]: Color) {
        self.canvas.set_fill_rgb(
            f32::from(r) / 255.,
            f32::from(g) / 255.,
            f32::from(b) / 255.,
        );
    }
    pub fn fill(&mut self, x: f32, y: f32, w: f32, h: f32, color: Color) {
        self.ink(color);
        self.canvas
            .rect(x, self.height - y - h, w, h)
            .fill_nonzero();
    }
    pub fn frame(&mut self, x: f32, y: f32, w: f32, h: f32, color: Color) {
        const STROKE: f32 = 0.65;
        self.fill(x, y, w, STROKE, color);
        self.fill(x, y + h - STROKE, w, STROKE, color);
        self.fill(x, y, STROKE, h, color);
        self.fill(x + w - STROKE, y, STROKE, h, color);
    }
    pub fn text(&mut self, x: f32, baseline: f32, s: &str, font: Font, align: Align) {
        if s.is_empty() {
            return;
        }
        let x = match align {
            Left => x,
            Right => x - font.width(s),
            Center => x - font.width(s) * 0.5,
        };
        let bytes: Vec<_> = s.chars().map(|c| c as u8).collect();
        self.ink(font.color);
        self.canvas
            .begin_text()
            .set_font(if font.bold { BOLD } else { REG }, font.size)
            .next_line(x, self.height - baseline)
            .show(Str(&bytes))
            .end_text();
    }
    pub fn qr(&mut self, x: f32, y: f32, size: f32) {
        self.code = true;
        place(
            &mut self.canvas,
            CODE,
            x + size / 2.,
            self.height - y,
            size,
            size,
        );
    }
}

pub(super) fn finish(pages: Vec<Page>, status: Status<'_>) -> Result<Vec<u8>, Error> {
    let mut pdf = Pdf::new();
    pdf.catalog(ROOT).pages(PAGES);
    for (id, name) in [(BODY, Name(b"Helvetica")), (TITLE, Name(b"Helvetica-Bold"))] {
        pdf.type1_font(id)
            .base_font(name)
            .encoding_predefined(Name(b"WinAnsiEncoding"));
    }
    if let Some((doc, _)) = status.approval() {
        qr_image(&mut pdf, &doc.qr_url())?;
    }
    let mut next = START;
    let mut ids = Vec::new();
    for page in pages {
        let id = next.bump();
        let stream = next.bump();
        ids.push(id);
        {
            let mut node = pdf.page(id);
            node.media_box(Rect::new(0., 0., page.width, page.height))
                .parent(PAGES)
                .contents(stream);
            let mut resources = node.resources();
            resources.fonts().pair(REG, BODY).pair(BOLD, TITLE);
            if page.code {
                resources.x_objects().pair(CODE, QR);
            }
        }
        pdf.stream(stream, &page.canvas.finish());
    }
    let count = i32::try_from(ids.len()).map_err(|_| Error::Limit)?;
    pdf.pages(PAGES).kids(ids).count(count);
    Ok(pdf.finish())
}
