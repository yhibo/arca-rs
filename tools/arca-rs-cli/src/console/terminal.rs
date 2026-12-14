//! One alternate-screen session. All terminal changes are reversed on return
//! and on unwinding. The accessible line reader never enters raw mode.
use super::{
    App, Code, Dispatch, Screen,
    view::{self, Frame, Tone},
};
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, DisableBracketedPaste, EnableBracketedPaste, Event, KeyEventKind, KeyModifiers},
    execute, queue,
    style::{Attribute, Color, Print, ResetColor, SetAttribute, SetForegroundColor},
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::{
    cell::Cell,
    env,
    io::{self, IsTerminal, Write},
};

struct Session;

impl Drop for Session {
    fn drop(&mut self) {
        let _ = execute!(
            io::stdout(),
            DisableBracketedPaste,
            Show,
            LeaveAlternateScreen
        );
        let _ = terminal::disable_raw_mode();
    }
}

fn tone(out: &mut impl Write, style: Tone) -> io::Result<()> {
    match style {
        Tone::Brand => queue!(out, SetForegroundColor(Color::Cyan)),
        Tone::Warning => queue!(out, SetForegroundColor(Color::Yellow)),
        Tone::Focus => queue!(out, SetAttribute(Attribute::Reverse)),
        Tone::Section => queue!(out, SetAttribute(Attribute::Bold)),
        Tone::Normal => Ok(()),
    }
}

fn paint(
    out: &mut impl Write,
    frame: &Frame,
    prior: Option<&Frame>,
    color: bool,
) -> io::Result<()> {
    queue!(out, Hide)?;
    if prior.is_none() {
        queue!(out, Clear(ClearType::All))?;
    }
    for (i, line) in frame.lines.iter().enumerate() {
        if prior.and_then(|f| f.lines.get(i)) == Some(line) {
            continue;
        }
        queue!(out, MoveTo(0, i as u16), Clear(ClearType::CurrentLine))?;
        if color {
            tone(out, line.tone)?;
        }
        queue!(out, Print(&line.text))?;
        if color && line.tone != Tone::Normal {
            queue!(out, ResetColor, SetAttribute(Attribute::Reset))?;
        }
    }
    for i in frame.lines.len()..prior.map_or(0, |f| f.lines.len()) {
        queue!(out, MoveTo(0, i as u16), Clear(ClearType::CurrentLine))?;
    }
    if let Some((x, y)) = frame.cursor {
        queue!(out, MoveTo(x as u16, y as u16), Show)?;
    }
    out.flush()
}

fn full(app: &mut App<'_>, redraw: &Cell<bool>) -> io::Result<()> {
    let color = env::var_os("NO_COLOR").is_none();
    terminal::enable_raw_mode()?;
    let _session = Session;
    let mut out = io::stdout();
    execute!(out, EnterAlternateScreen, Hide, EnableBracketedPaste)?;
    let mut prior = None;
    loop {
        let (w, h) = terminal::size()?;
        app.viewport = (w.into(), h.into());
        if redraw.replace(false) {
            prior = None;
        }
        let frame = view::render(app, w.into(), h.into());
        paint(&mut out, &frame, prior.as_ref(), color)?;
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
                        Code::Char('u') => {
                            if app.approving() {
                                app.key(Code::Delete, 1).ok();
                            } else if let Some(Screen::Form(f)) = app.stack.last_mut()
                                && !f.fields[f.focus].is_choice()
                            {
                                f.fields[f.focus].set("");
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
                app.key(k.code, usize::from(h.saturating_sub(7)).max(1))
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

fn line(app: &mut App<'_>, value: &str) -> Result<(), String> {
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
        "" => Code::Enter,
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
                let field = &mut f.fields[f.focus];
                field.replace = true;
                field.insert(value)?;
            }
            Code::Enter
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
        "Modo lineal. Enter continúa. :atras, :arriba, :abajo, :anterior, :siguiente, :agenda, :plantilla, :revisar, :ayuda, :salir"
    )?;
    loop {
        app.viewport = (90, 20);
        let frame = view::render(app, 90, 20);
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
    let redraw = Cell::new(false);
    let mut controller = |action: &[String]| {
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
        full(&mut app, &redraw)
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
            "create-json" if rest.iter().any(|flag| flag == "--submit") => {
                Some("Enviando a ARCA. Esperá el resultado…")
            }
            "reconcile" => Some("Conciliando con ARCA…"),
            "last" | "lookup" | "recent" => Some("Consultando la serie en ARCA…"),
            _ => None,
        },
        "activities" | "points" | "taxpayer" | "rates" | "health" | "readiness" => {
            Some("Consultando ARCA…")
        }
        _ => None,
    }
}
