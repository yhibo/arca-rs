//! The full-screen UI already owns a raw terminal with bracketed paste.
//! Never echo a passphrase or place it in the form, command or screen model.
use super::{Result, Zeroizing};
use crossterm::{
    cursor::MoveTo,
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    style::Print,
    terminal::{self, Clear, ClearType},
};
use std::io::{self, IsTerminal};

const LIMIT: usize = 4096;
const INVALID: &str = "Usá una contraseña no vacía de una sola línea.";
const CANCELED: &str = "Se canceló el acceso a la clave privada.";

pub(super) fn read() -> Result<Zeroizing<Vec<u8>>> {
    if !io::stdin().is_terminal()
        || !io::stdout().is_terminal()
        || !terminal::is_raw_mode_enabled().unwrap_or(false)
    {
        return crate::identity::secret()
            .map_err(|_| "Pasá la contraseña por entrada estándar desde tu gestor.".into());
    }
    let mut out = io::stdout();
    execute!(
        out,
        MoveTo(0, 0),
        Clear(ClearType::All),
        Print("Clave privada  ·  Contraseña oculta"),
        MoveTo(0, 2),
        Print("Enter para continuar. Esc para cancelar.")
    )
    .map_err(|_| CANCELED)?;
    let mut pass = Zeroizing::new(Vec::with_capacity(LIMIT));
    loop {
        match event::read().map_err(|_| CANCELED)? {
            Event::Key(k) if k.kind != KeyEventKind::Release => {
                if k.modifiers.contains(KeyModifiers::CONTROL) {
                    if matches!(k.code, KeyCode::Char('c' | 'd')) {
                        return Err(CANCELED.into());
                    }
                    continue;
                }
                match k.code {
                    KeyCode::Esc => return Err(CANCELED.into()),
                    KeyCode::Enter if pass.is_empty() => return Err(INVALID.into()),
                    KeyCode::Enter => return Ok(pass),
                    KeyCode::Backspace => {
                        if let Some((pos, _)) = std::str::from_utf8(&pass)
                            .map_err(|_| INVALID)?
                            .char_indices()
                            .next_back()
                        {
                            pass[pos..].fill(0);
                            pass.truncate(pos);
                        }
                    }
                    KeyCode::Char(c) if !c.is_control() => {
                        let mut buf = Zeroizing::new([0; 4]);
                        append(&mut pass, c.encode_utf8(&mut buf[..]))?;
                    }
                    _ => {}
                }
            }
            Event::Paste(s) => append(&mut pass, &Zeroizing::new(s))?,
            _ => {}
        }
    }
}

fn append(pass: &mut Vec<u8>, text: &str) -> Result<()> {
    if text.len() > LIMIT - pass.len() || text.chars().any(char::is_control) {
        return Err(INVALID.into());
    }
    pass.extend_from_slice(text.as_bytes());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paste_keeps_spaces_and_unicode_but_never_accepts_embedded_commands() {
        let mut v = Vec::new();
        append(&mut v, " café ").unwrap();
        for s in ["x\ny", "x\0y", "\r", &"z".repeat(LIMIT)] {
            assert!(append(&mut v, s).is_err());
        }
        assert_eq!(v, " café ".as_bytes());
    }
}
