//! A bounded pipe can carry one passphrase line and a separately parsed
//! JSON document. The secret never belongs to the invoice or its journal.
use super::{BAD, Profile, Result, home};
use serde::de::DeserializeOwned;
use std::{
    io::{self, BufRead, IsTerminal, Read},
    path::Path,
};
use zeroize::Zeroizing;

const PASSPHRASE_LINE: &str = "--passphrase-line";
const SECRET_LIMIT: usize = 4096;
const INVALID: &str = "Usá una sola línea de contraseña seguida del JSON por tubería.";

pub(super) struct Input<'a, T> {
    pub data: T,
    pub flags: Vec<&'a str>,
    pub password: Option<Zeroizing<Vec<u8>>>,
}

pub(super) fn input_source(p: &Profile, path: &str, flags: &[&str]) -> Result<()> {
    let encrypted_pipe = path == "-"
        && (flags.contains(&"--submit") || flags.contains(&"--issue"))
        && !p.sandbox()
        && p.login.as_ref().is_some_and(|files| files.encrypted);
    match (encrypted_pipe, flags.iter().filter(|&&flag| flag == PASSPHRASE_LINE).count()) {
        (true, 1) | (false, 0) => Ok(()),
        (true, 0) => Err("Con clave cifrada usá un archivo JSON y reservá stdin para la contraseña, o usá - con --passphrase-line.".into()),
        _ => Err("--passphrase-line requiere entrada -, una clave cifrada y un envío explícito.".into()),
    }
}

fn line(reader: &mut impl BufRead) -> Result<Zeroizing<Vec<u8>>> {
    // Capacity includes CRLF. Do not grow the allocation while holding a secret.
    let mut password = Zeroizing::new(Vec::with_capacity(SECRET_LIMIT + 2));
    reader
        .take((SECRET_LIMIT + 2) as u64)
        .read_until(b'\n', &mut password)
        .map_err(|_| INVALID)?;
    if password.pop() != Some(b'\n') {
        return Err(INVALID.into());
    }
    if password.last() == Some(&b'\r') {
        password.pop();
    }
    if password.is_empty()
        || password.len() > SECRET_LIMIT
        || password.contains(&0)
        || password.contains(&b'\r')
    {
        return Err(INVALID.into());
    }
    Ok(password)
}

impl<'a, T: DeserializeOwned> Input<'a, T> {
    pub fn read(p: &Profile, path: &str, flags: &[&'a str], limit: u64) -> Result<Self> {
        input_source(p, path, flags)?;
        let mut flags = flags.to_vec();
        let mut password = None;
        let bytes = if path == "-" {
            let mut pipe = io::stdin().lock();
            if let Some(pos) = flags.iter().position(|s| *s == PASSPHRASE_LINE) {
                if pipe.is_terminal() {
                    return Err(INVALID.into());
                }
                flags.remove(pos);
                password = Some(line(&mut pipe)?);
            }
            crate::bounded(pipe, limit).map_err(|_| BAD)?
        } else {
            Zeroizing::new(home::read(Path::new(path), limit)?)
        };
        let data = serde_json::from_slice(&bytes).map_err(|_| BAD)?;
        Ok(Self {
            data,
            flags,
            password,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_is_bounded_nonempty_and_leaves_the_json_untouched() {
        for ending in ["\n", "\r\n"] {
            let test = format!("  café  {ending}{{\n \"test\":true\n}}");
            let mut input = test.as_bytes();
            assert_eq!(&**line(&mut input).unwrap(), "  café  ".as_bytes());
            assert_eq!(input, b"{\n \"test\":true\n}");
        }
        for invalid in [
            "\n{}",
            "\r\n{}",
            "\0\n{}",
            "missing LF",
            "a\rb\n{}",
            &format!("{}\n[]", "a".repeat(SECRET_LIMIT + 1)),
        ] {
            assert!(line(&mut invalid.as_bytes()).is_err());
        }
    }
}
