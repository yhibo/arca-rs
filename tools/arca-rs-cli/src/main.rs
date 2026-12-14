//! Interactive and scripted workspace, local by default.
mod app;
mod billing;
mod console;
mod identity;
mod preflight;
mod qr_csv;
mod relationship;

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

const HELP: &str = "arca · diagnósticos locales (arca help para todos los comandos)
  arca manifest SERVICE...               Cargo declaration for the published SDK
  arca service SERVICE                   inspect support, gaps and retired names
  arca preflight ENV SERVICE OPERATION   inspect routing, access and possible effects
  arca relationship certificates|portal STAGE
  arca relationship delegate STAGE SERVICE READ_OPERATION
                                        next manual production enrollment step
  arca status SERVICE OPERATION          evidence from this development checkout
  arca qr check|encode|decode [--csv] [--input FILE]
                                        QR JSON or URL per line, or QR v1 CSV
  arca qr wscdc [--original-currency] [--csv] [--input FILE]
                                        validate offline WSCDC input (feature checks)
  arca preview a4|58|80                  one JSON or QR URL on stdin, draft PDF without QR
  arca doctor pem CERT KEY               inspect matching, unencrypted PEM files
  arca doctor encrypted CERT KEY         read passphrase from a pipe
  arca doctor pfx BUNDLE                 inspect local PKCS#12, passphrase from a pipe
  arca doctor --trust ENV ROOTS MODE ... verify chain for pem, encrypted or pfx
  arca rotation ENV ROOTS CURRENT NEXT   verify a local PEM rollover, no activation
  arca csr SUBJECT_JSON ENCRYPTED_KEY    generate CSR on stdout, passphrase from a pipe
Usage errors exit 2. Invalid input or I/O exits 1. These diagnostics make no network calls.";
const MAX_FILE: u64 = 1024 * 1024;
const MAX_BATCH: u64 = 8 * MAX_FILE;
const MAX_ROWS: usize = 10_000;
// The local CLI and the SDK are versioned independently. Update only when
// a compatible SDK release has been verified on crates.io.
const SDK_REQUIREMENT: &str = "0.1.0";

#[derive(Debug, PartialEq)]
enum Failure {
    Usage,
    Input,
    Size,
    Secret,
    Material,
    Output,
    Subject,
    #[cfg(not(feature = "openssl"))]
    RequiresOpenSsl,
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
    regular_file(path, MAX_FILE)
}

fn regular_file(path: &str, limit: u64) -> Result<Zeroizing<Vec<u8>>> {
    let f = File::open(path).map_err(|_| Failure::Input)?;
    if !f.metadata().map_err(|_| Failure::Input)?.is_file() {
        return Err(Failure::Input);
    }
    bounded(f, limit)
}

fn write(mut out: impl Write, data: impl AsRef<[u8]>) -> Result<()> {
    out.write_all(data.as_ref())
        .and_then(|()| out.flush())
        .map_err(|_| Failure::Output)
}

fn manifest(names: &[&str]) -> Result<String> {
    let mut feature = "";
    let mut services = BTreeMap::new();
    for line in include_str!("../catalog/services.txt").lines() {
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
        "arca-rs = {{ version = \"{SDK_REQUIREMENT}\", default-features = false{flags} }}\n"
    ))
}

fn status(service: &str, operation: &str) -> Result<String> {
    for line in include_str!("../catalog/coverage.txt")
        .lines()
        .filter(|row| row.starts_with("| ") && !row.starts_with("| Service |"))
    {
        let fields: Vec<_> = line.split('|').map(str::trim).collect();
        if fields.len() == 9 && fields[1] == service && fields[2] == operation {
            let output = serde_json::json!({
                "catalog_source": "workspace",
                "cli_version": env!("CARGO_PKG_VERSION"),
                "manifest_sdk_requirement": SDK_REQUIREMENT,
                "service": service,
                "operation": operation,
                "implementation": fields[3],
                "local": fields[4],
                "homologation": fields[5],
            });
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

fn preview(document: &Document, paper: Paper) -> Result<Vec<u8>> {
    // A scanned QR supplies unverified data. Keep it out of the renderer's
    // confirmed-document path, including its copy labels and authorization.
    let data = document.data();
    let kind = format!("Tipo {:03}", data.voucher_type);
    let date = format!("Fecha {}", data.issue_date);
    let total = format!("TOTAL {} {}", data.currency, data.amount);
    Print::draft("VISTA PREVIA")
        .lines(&[&kind, &date, &total])
        .render(paper)
        .map_err(|_| Failure::Input)
}

#[derive(Clone, Copy)]
enum QrMode {
    Encode,
    Decode,
    Check,
    #[cfg(feature = "checks")]
    Wscdc {
        original_currency: bool,
    },
}

fn batch(mode: QrMode, args: &[&str]) -> Result<Zeroizing<String>> {
    let (csv, args) = match args {
        ["--csv", rest @ ..] => (true, rest),
        other => (false, other),
    };
    let input = match args {
        [] => bounded(io::stdin().lock(), MAX_BATCH)?,
        ["--input", path] => regular_file(path, MAX_BATCH)?,
        _ => return Err(Failure::Usage),
    };
    let mut lines = std::str::from_utf8(&input)
        .map_err(|_| Failure::Input)?
        .lines();
    if csv && lines.next() != Some(qr_csv::HEADER) {
        return Err(Failure::Input);
    }
    let mut lines = lines.peekable();
    if lines.peek().is_none() {
        return Err(Failure::Input);
    }
    let mut output = Zeroizing::new(String::new());
    for (index, line) in lines.enumerate() {
        if index >= MAX_ROWS {
            return Err(Failure::Size);
        }
        let doc = if csv {
            qr_csv::parse(line)?
        } else {
            document(line)?
        };
        match mode {
            QrMode::Encode => output.push_str(&doc.qr_url()),
            QrMode::Decode => output.push_str(&doc.qr_json()),
            QrMode::Check => output.push_str("{\"valid_structure\":true}"),
            #[cfg(feature = "checks")]
            QrMode::Wscdc { original_currency } => {
                use arca_rs_checks::Check;
                if original_currency {
                    Check::from_original_currency(&doc)
                } else {
                    Check::from_document(&doc)
                }
                .map_err(|_| Failure::Input)?;
                output.push_str(
                    r#"{"valid_request":true,"submitted":false,"authorization":"unchecked"}"#,
                );
            }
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
        ["service", name] => {
            writeln!(output, "{}", preflight::service_info(name)?).map_err(|_| Failure::Output)
        }
        ["preflight", env, service, op] => write(output, preflight::inspect(env, service, op)?),
        ["relationship", rest @ ..] => write(output, relationship::guide(rest)?),
        ["status", service, op] => write(output, status(service, op)?),
        ["qr", command, args @ ..] => {
            let (mode, rest) = match (*command, args) {
                ("encode", rest) => (QrMode::Encode, rest),
                ("decode", rest) => (QrMode::Decode, rest),
                ("check", rest) => (QrMode::Check, rest),
                #[cfg(feature = "checks")]
                ("wscdc", ["--original-currency", rest @ ..]) => (
                    QrMode::Wscdc {
                        original_currency: true,
                    },
                    rest,
                ),
                #[cfg(feature = "checks")]
                ("wscdc", rest) => (
                    QrMode::Wscdc {
                        original_currency: false,
                    },
                    rest,
                ),
                _ => return Err(Failure::Usage),
            };
            write(output, batch(mode, rest)?.as_bytes())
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
            write(output, preview(&document(line)?, paper)?)
        }
        ["rotation", env, roots, current, next] => {
            write(output, identity::rotation(env, roots, current, next)?)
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
    if let Some(ref args) = args
        && let Some(code) = app::route(args)
    {
        return code;
    }
    match args {
        Some(a) => legacy(&a),
        None => {
            eprintln!("Invalid arguments");
            ExitCode::from(2)
        }
    }
}

fn legacy(args: &[String]) -> ExitCode {
    let result = run(args);
    if let Err(error) = result {
        let message = match error {
            Failure::Usage => HELP,
            Failure::Input => "Invalid or unavailable input",
            Failure::Size => "Input limit exceeded",
            Failure::Output => "Output unavailable or unsafe destination",
            Failure::Material => "Invalid, expired, unsupported or mismatched credential material",
            Failure::Secret => "Provide a nonempty passphrase using a pipe",
            Failure::Subject => "Invalid certificate request subject",
            #[cfg(not(feature = "openssl"))]
            Failure::RequiresOpenSsl => "Este formato requiere la feature opcional openssl.",
        };
        eprintln!("{message}");
        return ExitCode::from(if error == Failure::Usage { 2 } else { 1 });
    }
    ExitCode::SUCCESS
}
