//! One alternate-screen session. All terminal changes are reversed on return
//! and on unwinding. The accessible line reader never enters raw mode.
mod motion;

use super::{
    App, Code, Dispatch, Screen,
    view::{self, Frame, Line, Tone},
};
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, DisableBracketedPaste, EnableBracketedPaste, Event, KeyEventKind, KeyModifiers},
    execute, queue,
    style::{
        Attribute, Color, Print, ResetColor, SetAttribute, SetBackgroundColor, SetForegroundColor,
    },
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use motion::{Sample, Scene, Timeline};
use std::{
    cell::Cell,
    env,
    io::{self, IsTerminal, Write},
    time::{Duration, Instant},
};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

struct Session;

impl Drop for Session {
    fn drop(&mut self) {
        let _ = execute!(
            io::stdout(),
            DisableBracketedPaste,
            ResetColor,
            Show,
            LeaveAlternateScreen
        );
        let _ = terminal::disable_raw_mode();
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Colors {
    Mono,
    Basic,
    Indexed,
    True,
}

#[derive(Clone, Copy)]
struct Ink(u32, u8, Color);

const BASE: Ink = Ink(0x08131a, 233, Color::Black);
const PANEL: Ink = Ink(0x10232c, 235, Color::Black);
const FOCUS: Ink = Ink(0x153a42, 24, Color::DarkBlue);
const TEXT: Ink = Ink(0xdcecef, 253, Color::Grey);
const WHITE: Ink = Ink(0xeff9fb, 255, Color::White);
const SUBTLE: Ink = Ink(0x9db9c2, 110, Color::Grey);
const TEAL: Ink = Ink(0x51ebba, 79, Color::Cyan);
const BLUE: Ink = Ink(0x7adaf9, 117, Color::Blue);
const GOLD: Ink = Ink(0xffd79a, 222, Color::Yellow);

impl Colors {
    fn detect() -> Self {
        if env::var_os("NO_COLOR").is_some() {
            return Self::Mono;
        }
        if matches!(env::var("COLORTERM").as_deref(), Ok("truecolor" | "24bit")) {
            Self::True
        } else if env::var("TERM").is_ok_and(|term| term.contains("256color")) {
            Self::Indexed
        } else {
            Self::Basic
        }
    }

    fn ink(self, Ink(rgb, index, fallback): Ink) -> Color {
        match self {
            Self::True => Color::Rgb {
                r: (rgb >> 16) as u8,
                g: (rgb >> 8) as u8,
                b: rgb as u8,
            },
            Self::Indexed => Color::AnsiValue(index),
            _ => fallback,
        }
    }
}

#[derive(Clone, Copy)]
struct Brush {
    fg: Ink,
    bg: Ink,
    bold: bool,
}

impl Brush {
    fn new(tone: Tone) -> Self {
        let (fg, bg, bold) = match tone {
            Tone::Normal => (TEXT, BASE, false),
            Tone::Section => (WHITE, BASE, true),
            Tone::LogoWhite => (WHITE, BASE, false),
            Tone::Quiet => (Ink(0x75949f, 102, Color::Grey), BASE, false),
            Tone::SoftKey => (
                Ink(0xbad4d9, 152, Color::White),
                Ink(0x182e36, 236, Color::DarkGrey),
                false,
            ),
            Tone::Value => (WHITE, BASE, false),
            Tone::Brand => (TEAL, BASE, true),
            Tone::Muted => (SUBTLE, BASE, false),
            Tone::Rule => (Ink(0x2b4950, 239, Color::DarkGrey), BASE, false),
            Tone::Sky | Tone::LogoSky => (BLUE, BASE, false),
            Tone::LogoBlue => (Ink(0x67cfdf, 116, Color::Cyan), BASE, false),
            Tone::Warning | Tone::LogoGold => (GOLD, BASE, true),
            Tone::Key => (BLUE, BASE, true),
            Tone::Marker => (TEAL, FOCUS, true),
            Tone::ActiveKey => (BASE, TEAL, true),
            Tone::ActiveValue => (WHITE, FOCUS, true),
            Tone::Focus => (TEXT, FOCUS, false),
            Tone::Caption => (SUBTLE, PANEL, false),
            Tone::Panel => (WHITE, PANEL, true),
            Tone::Badge => (TEAL, PANEL, true),
            Tone::Alert => (BASE, GOLD, true),
        };
        Self { fg, bg, bold }
    }

    fn switch(&mut self, out: &mut impl Write, next: Self, colors: Colors) -> io::Result<()> {
        if colors.ink(self.fg) != colors.ink(next.fg) {
            queue!(out, SetForegroundColor(colors.ink(next.fg)))?;
        }
        if colors.ink(self.bg) != colors.ink(next.bg) {
            queue!(out, SetBackgroundColor(colors.ink(next.bg)))?;
        }
        if self.bold != next.bold {
            let weight = if next.bold {
                Attribute::Bold
            } else {
                Attribute::NormalIntensity
            };
            queue!(out, SetAttribute(weight))?;
        }
        *self = next;
        Ok(())
    }
}

fn draw_row(
    out: &mut impl Write,
    row: usize,
    line: &Line,
    colors: Colors,
    sample: Sample,
) -> io::Result<()> {
    if colors == Colors::Mono {
        return queue!(out, Print(&line.text));
    }
    let normal = Brush::new(Tone::Normal);
    let mut brush = normal;
    let mut start = 0;
    for &(end, tone) in &line.runs {
        let text = &line.text[start..end];
        let mut style = Brush::new(tone);
        sample.shade(row, tone, &mut style.fg, &mut style.bg);
        if sample.revealing(row, tone) {
            let mut column = line.text[..start].width();
            for ch in text.chars() {
                let fg = sample.cell(column, row, style.fg);
                brush.switch(out, Brush { fg, ..style }, colors)?;
                queue!(out, Print(ch))?;
                column += ch.width().unwrap_or(0);
            }
        } else {
            brush.switch(out, style, colors)?;
            queue!(out, Print(text))?;
        }
        start = end;
    }
    brush.switch(out, normal, colors)
}

fn paint(
    target: &mut impl Write,
    frame: &Frame,
    prior: Option<&Frame>,
    colors: Colors,
    previous: Sample,
    sample: Sample,
) -> io::Result<()> {
    // Batch one frame per write. A tint change can only dirty its own rows.
    // Erase the tail after overwriting shorter rows, never before drawing.
    let mut batch = Vec::new();
    let out = &mut batch;
    let cursor_changed = prior.is_none_or(|before| before.cursor != frame.cursor);
    if prior.is_none() || prior.is_some_and(|before| before.cursor.is_some()) {
        queue!(out, Hide)?;
    }
    if colors != Colors::Mono {
        queue!(
            out,
            SetBackgroundColor(colors.ink(BASE)),
            SetForegroundColor(colors.ink(TEXT))
        )?;
    }
    if prior.is_none() {
        queue!(out, Clear(ClearType::All))?;
    }
    let prelude = out.len();
    for (i, line) in frame.lines.iter().enumerate() {
        let old = prior.and_then(|f| f.lines.get(i));
        let same = old.is_some_and(|old| std::ptr::eq(old, line) || old == line);
        if same && !sample.changed(previous, i, &line.runs) {
            continue;
        }
        queue!(out, MoveTo(0, i as u16))?;
        draw_row(out, i, line, colors, sample)?;
        if !same && old.is_some_and(|o| o.text.width() > line.text.width()) {
            queue!(out, Clear(ClearType::UntilNewLine))?;
        }
    }
    for i in frame.lines.len()..prior.map_or(0, |f| f.lines.len()) {
        queue!(out, MoveTo(0, i as u16), Clear(ClearType::CurrentLine))?;
    }
    if out.len() == prelude && !cursor_changed {
        return Ok(());
    }
    if let Some((x, y)) = frame.cursor {
        queue!(out, MoveTo(x as u16, y as u16), Show)?;
    }
    if colors != Colors::Mono {
        queue!(out, ResetColor)?;
    }
    target.write_all(&batch)?;
    target.flush()
}

fn full(
    app: &mut App<'_>,
    redraw: &Cell<bool>,
    colors: Colors,
    mut animation: Timeline,
) -> io::Result<()> {
    terminal::enable_raw_mode()?;
    let _session = Session;
    let mut out = io::stdout();
    execute!(out, EnterAlternateScreen, Hide, EnableBracketedPaste)?;
    let mut prior = None;
    let start = Instant::now();
    let mut last = animation.sample(Duration::ZERO);
    loop {
        let (w, h) = terminal::size()?;
        app.viewport = (w.into(), h.into());
        if redraw.replace(false) {
            prior = None;
        }
        let frame = view::render(app, w.into(), h.into());
        let scene = match app.current() {
            _ if w < 35 || h < 11 || app.approving() => Scene::Still,
            Screen::Home(_) => Scene::Home,
            Screen::Palette(_) => Scene::Palette,
            _ => Scene::Work,
        };
        let mut now = start.elapsed();
        animation.enter(scene, &frame, now);
        let mut before = prior.as_ref();
        loop {
            let sample = animation.sample(now);
            paint(&mut out, &frame, before, colors, last, sample)?;
            last = sample;
            // Retain the rendered model between ticks. When there is nothing
            // to animate, use a blocking read with no polling or timer thread.
            let Some(delay) = animation.next(now) else {
                break;
            };
            if event::poll(delay.saturating_sub(start.elapsed().saturating_sub(now)))? {
                break;
            }
            before = Some(&frame);
            now = start.elapsed();
        }
        let page_step = frame.page_step;
        prior = Some(frame);
        let result = match event::read()? {
            Event::Resize(_, _) => {
                prior = None;
                continue;
            }
            Event::Key(k) if k.kind != KeyEventKind::Release => {
                if k.modifiers.contains(KeyModifiers::CONTROL) {
                    match k.code {
                        Code::Char('c' | 'd') => break,
                        Code::Char('k')
                            if w >= 35 && h >= 11 && matches!(app.current(), Screen::Home(_)) =>
                        {
                            app.key(Code::Char('/'), 1).ok();
                            continue;
                        }
                        Code::Char('u') => {
                            if app.approving()
                                || app.picker.is_some()
                                || matches!(app.current(), Screen::Palette(_))
                                || matches!(app.current(), Screen::Table(t) if t.searching)
                            {
                                app.key(Code::Delete, 1).ok();
                            } else if let Some(Screen::Form(f)) = app.stack.last_mut()
                                && !f.fields[f.focus].is_choice()
                            {
                                f.fields[f.focus].clear();
                            }
                            continue;
                        }
                        _ => continue,
                    }
                }
                if k.kind == KeyEventKind::Repeat
                    && matches!(k.code, Code::Enter | Code::Char('s' | 'S'))
                {
                    continue;
                }
                if matches!(app.current(), Screen::Home(_))
                    && matches!(k.code, Code::Char('q' | 'Q') | Code::Esc)
                {
                    break;
                }
                if w < 35 || h < 11 {
                    continue;
                }
                app.key(k.code, page_step)
            }
            Event::Paste(s) if w >= 35 && h >= 11 => app.paste(&s),
            _ => continue,
        };
        if let Err(msg) = result {
            app.notice = msg;
        }
    }
    Ok(())
}

pub(super) fn line(app: &mut App<'_>, value: &str) -> Result<(), String> {
    let key = match value {
        ":atras" => Code::Esc,
        ":arriba" => Code::Up,
        ":abajo" => Code::Down,
        ":anterior" => Code::Left,
        ":siguiente" => Code::Right,
        ":inicio" => Code::Home,
        ":fin" => Code::End,
        ":ayuda" => Code::F(1),
        ":agenda" => Code::F(2),
        ":plantilla" => Code::F(3),
        ":revisar" => Code::F(5),
        ":opciones"
            if app.picker.is_none()
                && matches!(app.current(), Screen::Form(f) if f.fields[f.focus].is_choice()) =>
        {
            Code::Enter
        }
        ":opciones" => return Err("Usá :opciones en un campo con varias opciones.".into()),
        ":limpiar"
            if app.picker.is_some() || matches!(app.current(), Screen::Table(t) if t.searching) =>
        {
            Code::Delete
        }
        "" if app.picker.is_some() => Code::Enter,
        _ if app.picker.as_ref().is_some_and(|p| p.searchable) => return app.paste(value),
        "" if !matches!(app.current(), Screen::Form(_)) => Code::Enter,
        _ if matches!(app.current(), Screen::Palette(_)) => return app.paste(value),
        _ if app.approving() => {
            if !value
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'-')
            {
                return Err("Escribí el código exacto o :atras para cancelar.".into());
            }
            app.key(Code::Delete, 12)?;
            for ch in value.chars() {
                app.key(Code::Char(ch), 12)?;
            }
            return Ok(());
        }
        _ if matches!(app.current(), Screen::Form(_)) => {
            if let Some(Screen::Form(f)) = app.stack.last_mut() {
                if !value.is_empty() {
                    f.edit_current(|field| {
                        field.replace = true;
                        field.insert(value)
                    })?;
                }
                // A complete line already accepts the value, including an option code.
                if f.focus + 1 < f.fields.len() {
                    return app.key(Code::Tab, 12);
                }
            }
            Code::F(5)
        }
        _ if matches!(app.current(),Screen::Table(t) if t.searching) => {
            app.paste(value)?;
            Code::Enter
        }
        _ if value.chars().count() == 1 => Code::Char(value.chars().next().expect("one character")),
        _ => return Err("Escribí un atajo o :ayuda.".into()),
    };
    app.key(key, 12)
}

fn plain(app: &mut App<'_>) -> io::Result<()> {
    let mut out = io::stdout();
    writeln!(
        out,
        "Modo lineal. Enter continúa. :opciones, :atras, :arriba, :abajo, :inicio, :fin, :anterior, :siguiente, :agenda, :plantilla, :revisar, :ayuda, :salir"
    )?;
    loop {
        app.viewport = (90, 20);
        let frame = view::plain(app);
        for row in frame.lines {
            let value = row.text.trim();
            if !value.is_empty() && !value.starts_with('─') {
                writeln!(out, "{value}")?;
            }
        }
        write!(out, "> ")?;
        out.flush()?;
        let mut buffer = String::new();
        if io::stdin().read_line(&mut buffer)? == 0 {
            break;
        }
        let value = buffer.trim_end_matches(['\r', '\n']);
        if value == ":salir"
            || matches!(app.current(), Screen::Home(_)) && value.eq_ignore_ascii_case("q")
        {
            break;
        }
        if let Err(error) = line(app, value) {
            app.notice = error;
        }
    }
    Ok(())
}

pub(super) fn run(dispatch: &mut Dispatch<'_>) -> Result<(), String> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(
            "La consola necesita una terminal interactiva. Usá arca --help para ver los comandos."
                .into(),
        );
    }
    let linear = env::var("TERM").as_deref() == Ok("dumb")
        || env::var("ARCA_CONSOLE").as_deref() == Ok("plain");
    let colors = Colors::detect();
    let animation = Timeline::new(colors, &env::var("ARCA_MOTION").unwrap_or_default());
    let moving = !linear && animation.enabled();
    let redraw = Cell::new(false);
    let mut controller = |action: &[String]| {
        if moving && let Some(label) = unattended(action) {
            return with_spinner(label, colors, &redraw, || dispatch(action));
        }
        // A network operation can display a private password prompt outside
        // our frame. Discard the old frame even when it returns an error.
        if let Some(message) = progress(action) {
            if linear {
                println!("{message}");
            } else {
                redraw.set(true);
                execute!(
                    io::stdout(),
                    Hide,
                    MoveTo(0, 0),
                    Clear(ClearType::All),
                    Print(message)
                )
                .map_err(|_| "No se pudo mostrar el estado de la operación.")?;
            }
        }
        dispatch(action)
    };
    let mut app = App::start(&mut controller)?;
    let result = if linear {
        plain(&mut app)
    } else {
        full(&mut app, &redraw, colors, animation)
    };
    result.map_err(|_| "No se pudo usar la terminal. Probá con ARCA_CONSOLE=plain.".to_string())
}

fn progress(action: &[String]) -> Option<&'static str> {
    let [prefix, _, command, rest @ ..] = action else {
        return None;
    };
    if prefix != "--profile" {
        return None;
    }
    match command.as_str() {
        "login" => Some("Vinculando con WSAA…"),
        "monotributo" if rest == ["current"] => Some("Consultando la constancia del emisor…"),
        "invoice" => match rest.first()?.as_str() {
            "create-json" | "batch-json" if rest.iter().any(|flag| flag == "--submit") => {
                Some("Enviando a ARCA. Esperá el resultado…")
            }
            "reconcile" => Some("Conciliando con ARCA…"),
            "last" | "lookup" | "recent" => Some("Consultando la serie…"),
            _ => None,
        },
        "activities" | "points" | "taxpayer" | "rates" | "health" | "readiness" => {
            Some("Consultando ARCA…")
        }
        _ => None,
    }
}

// Only these operations have no terminal input or private prompt. In particular,
// a login, lookup or submission can stop for the key passphrase at any point.
fn unattended(action: &[String]) -> Option<&'static str> {
    let action = match action {
        [flag, _, rest @ ..] if flag == "--profile" => rest,
        other => other,
    };
    let (cmd, args) = action.split_first()?;
    match cmd.as_str() {
        "export" => Some("Exportando registros…"),
        "backup" => Some("Guardando respaldo…"),
        "health" => Some("Consultando servicios…"),
        "invoice" => match args {
            [operation, ..] if operation == "pdf" => Some("Preparando PDF…"),
            [operation, _, flag, ..] if operation == "create-json" && flag == "--preview-pdf" => {
                Some("Preparando vista previa…")
            }
            _ => None,
        },
        _ => None,
    }
}

fn with_spinner<T>(
    label: &'static str,
    colors: Colors,
    redraw: &Cell<bool>,
    work: impl FnOnce() -> T,
) -> T {
    use std::sync::mpsc::{RecvTimeoutError, channel};
    use std::thread;
    thread::scope(|scope| {
        let (done, stop) = channel::<()>();
        // Never transfer the action, credentials or app state to a worker.
        // Dropping the sender also wakes this worker if the caller unwinds.
        let worker = thread::Builder::new().spawn_scoped(scope, move || {
            if stop.recv_timeout(Duration::from_millis(180)) != Err(RecvTimeoutError::Timeout) {
                return false;
            }
            let Ok((width, height)) = terminal::size() else {
                return false;
            };
            if height < 3 || usize::from(width) < label.width() + 6 {
                return false;
            }
            let mut out = io::stdout();
            let row = height - 2;
            if execute!(
                out,
                Hide,
                MoveTo(0, row),
                SetBackgroundColor(colors.ink(BASE)),
                Clear(ClearType::CurrentLine),
                SetForegroundColor(colors.ink(TEXT)),
                Print("     "),
                Print(label),
                ResetColor
            )
            .is_err()
            {
                return true;
            }
            let start = Instant::now();
            loop {
                if execute!(
                    out,
                    MoveTo(2, row),
                    SetBackgroundColor(colors.ink(BASE)),
                    SetForegroundColor(colors.ink(TEAL)),
                    Print(motion::spinner(start.elapsed())),
                    ResetColor
                )
                .is_err()
                    || stop.recv_timeout(Duration::from_millis(80))
                        != Err(RecvTimeoutError::Timeout)
                {
                    break;
                }
            }
            true
        });
        let result = work();
        drop(done);
        if let Ok(worker) = worker
            && worker.join().unwrap_or(true)
        {
            redraw.set(true);
        }
        result
    })
}
