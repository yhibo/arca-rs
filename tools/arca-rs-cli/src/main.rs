//! Offline diagnostics. Never dispatches requests or reads implicit account settings.
mod identity;

use arca_rs_documents::Document;
use arca_rs_pdf::{Paper, Print};
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    fs::File,
    io::{self, IsTerminal, Read, Write},
    process::ExitCode,
};
use zeroize::Zeroizing;

const HELP: &str = "arca · offline tools / herramientas locales
  arca manifest SERVICE...               minimal Cargo declaration
  arca status SERVICE OPERATION          evidence for an exact operation
  arca qr check|encode|decode            JSON or URL per line on stdin
  arca preview a4|58|80                  one JSON or QR URL on stdin, sample PDF on stdout
  arca doctor pem CERT KEY               inspect matching, unencrypted PEM files
  arca doctor encrypted CERT KEY         read passphrase from a pipe
  arca doctor pfx BUNDLE                 inspect local PKCS#12, passphrase from a pipe
  arca csr SUBJECT_JSON ENCRYPTED_KEY    generate CSR on stdout, passphrase from a pipe
Usage errors exit 2. Invalid input or I/O exits 1. No network calls.";
const MAX_FILE: u64 = 1024 * 1024;
const MAX_BATCH: u64 = 8 * MAX_FILE;
const MAX_ROWS: usize = 10_000;

#[derive(Debug, PartialEq)]
enum Failure {
    Usage,
    Input,
    Size,
    Secret,
    Material,
    Output,
    Subject,
}
type Result<T> = std::result::Result<T, Failure>;

fn bounded(reader: impl Read, limit: u64) -> Result<Zeroizing<Vec<u8>>> {
    let mut bytes = Zeroizing::new(Vec::new());
    reader
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| Failure::Input)?;
    if bytes.len() as u64 > limit {
        return Err(Failure::Size);
    }
    Ok(bytes)
}

fn file(path: &str) -> Result<Zeroizing<Vec<u8>>> {
    let f = File::open(path).map_err(|_| Failure::Input)?;
    if !f.metadata().map_err(|_| Failure::Input)?.is_file() {
        return Err(Failure::Input);
    }
    bounded(f, MAX_FILE)
}

fn write(mut out: impl Write, data: impl AsRef<[u8]>) -> Result<()> {
    out.write_all(data.as_ref())
        .and_then(|()| out.flush())
        .map_err(|_| Failure::Output)
}

fn manifest(names: &[&str]) -> Result<String> {
    let mut feature = "";
    let mut services = BTreeMap::new();
    for line in include_str!("../../../docs/services.md").lines() {
        if let Some(group) = line.strip_prefix("## ") {
            feature = group;
        }
        if let Some(row) = line.strip_prefix("| [")
            && let Some((key, _)) = row.split_once(']')
        {
            services.insert(key, feature);
        }
    }
    let mut needed = BTreeSet::new();
    for name in names {
        let group = *services.get(*name).ok_or(Failure::Input)?;
        if group != "core" {
            needed.insert(group);
        }
    }
    let flags = if needed.is_empty() {
        String::new()
    } else {
        format!(
            ", features = [{}]",
            needed
                .into_iter()
                .map(|name| format!("\"{name}\""))
                .collect::<Vec<_>>()
                .join(", ")
        )
    };
    Ok(format!(
        "arca-rs = {{ version = \"{}\", default-features = false{flags} }}\n",
        env!("CARGO_PKG_VERSION")
    ))
}

fn status(service: &str, operation: &str) -> Result<String> {
    for line in include_str!("../../../docs/coverage.md")
        .lines()
        .filter(|row| row.starts_with("| ") && !row.starts_with("| Service |"))
    {
        let fields: Vec<_> = line.split('|').map(str::trim).collect();
        if fields.len() == 9 && fields[1] == service && fields[2] == operation {
            let output = serde_json::json!({"service":service,"operation":operation,"implementation":fields[3],"local":fields[4],"homologation":fields[5]});
            return Ok(format!("{output}\n"));
        }
    }
    Err(Failure::Input)
}

fn document(line: &str) -> Result<Document> {
    if line.starts_with('{') {
        Document::from_qr_json(line)
    } else {
        Document::from_qr_url(line)
    }
    .map_err(|_| Failure::Input)
}

fn batch(mode: &str, input: &str) -> Result<String> {
    if input.is_empty() {
        return Err(Failure::Input);
    }
    let mut output = String::new();
    for (index, line) in input.lines().enumerate() {
        if index >= MAX_ROWS {
            return Err(Failure::Size);
        }
        let doc = document(line)?;
        match mode {
            "encode" => output.push_str(&doc.qr_url()),
            "decode" => output.push_str(&doc.qr_json()),
            "check" => output.push_str("{\"valid_structure\":true}"),
            _ => return Err(Failure::Usage),
        }
        output.push('\n');
    }
    Ok(output)
}

fn run(args: &[String]) -> Result<()> {
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    let mut output = io::stdout().lock();
    match args.as_slice() {
        ["--help" | "-h"] => writeln!(output, "{HELP}").map_err(|_| Failure::Output),
        ["manifest", _, ..] => write(output, manifest(&args[1..])?),
        ["status", service, op] => write(output, status(service, op)?),
        ["qr", mode @ ("encode" | "decode" | "check")] => {
            let input = bounded(io::stdin().lock(), MAX_BATCH)?;
            write(
                output,
                batch(
                    mode,
                    std::str::from_utf8(&input).map_err(|_| Failure::Input)?,
                )?,
            )
        }
        ["preview", medium] => {
            let paper = match *medium {
                "a4" => Paper::A4,
                "58" => Paper::Roll58,
                "80" => Paper::Roll80,
                _ => return Err(Failure::Usage),
            };
            let input = bounded(io::stdin().lock(), MAX_FILE)?;
            let line = std::str::from_utf8(&input)
                .map_err(|_| Failure::Input)?
                .trim_end_matches(['\r', '\n']);
            let doc = document(line)?;
            let bytes = Print::new(&doc, "VISTA PREVIA - SIN VALIDEZ")
                .render(paper)
                .map_err(|_| Failure::Input)?;
            write(output, bytes)
        }
        ["doctor", rest @ ..] => write(output, identity::doctor(rest)?),
        ["csr", subject, key] => {
            if output.is_terminal() {
                return Err(Failure::Output);
            }
            write(output, identity::csr(subject, key)?)
        }
        _ => Err(Failure::Usage),
    }
}

fn main() -> ExitCode {
    let args: Option<Vec<_>> = env::args_os()
        .skip(1)
        .map(|arg| arg.into_string().ok())
        .collect();
    let result = args.as_deref().ok_or(Failure::Usage).and_then(run);
    if let Err(error) = result {
        let message = match error {
            Failure::Usage => HELP,
            Failure::Input => "Invalid or unavailable input",
            Failure::Size => "Input limit exceeded",
            Failure::Output => "Output unavailable or unsafe destination",
            Failure::Material => "Invalid, expired, unsupported or mismatched credential material",
            Failure::Secret => "Provide a nonempty passphrase using a pipe",
            Failure::Subject => "Invalid certificate request subject",
        };
        eprintln!("{message}");
        return ExitCode::from(if error == Failure::Usage { 2 } else { 1 });
    }
    ExitCode::SUCCESS
}
