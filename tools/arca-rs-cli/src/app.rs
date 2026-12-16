//! All terminal and script paths share validation, locking and a write-ahead journal.
mod bridge;
mod completion;
mod contacts;
mod desktop;
mod health;
mod home;
mod invoice;
mod monotributo;
mod network;
mod present;
mod printing;
mod vat_book;
use home::{Home, Profile, label};
#[cfg(test)]
pub(crate) use invoice::example as example_invoice;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    io::{self, IsTerminal, Write},
    path::Path,
    process::ExitCode,
};
type Error = String;
type Result<T> = std::result::Result<T, Error>;
const USAGE: &str = "Comando o argumento incorrecto. Consultá arca help.";
const CONFIG: &str = "Empezá con arca guide, arca init --demo o arca init --help.";
const COMMANDS: &str = "guide promote readiness tables fce monotributo vat-book data events fa fb fc nca ncb ncc nda ndb ndc ra rb rc init profiles login logout summary ui desktop health points activities rates services operations invoice taxpayer contacts templates export backup restore logs sandbox mcp completions manifest status preflight service doctor keygen csr rotation relationship qr preview verify help";

struct Options<'a>(BTreeMap<&'a str, &'a str>);
impl<'a> Options<'a> {
    fn new(args: &[&'a str], fields: &[&str], flags: &[&str]) -> Result<Self> {
        let mut items = args.iter().copied();
        let mut map = BTreeMap::new();
        while let Some(k) = items.next() {
            let val = if fields.contains(&k) {
                items.next().filter(|s| !s.starts_with("--")).ok_or(USAGE)?
            } else if flags.contains(&k) {
                ""
            } else {
                return Err(USAGE.into());
            };
            if map.insert(k, val).is_some() {
                return Err("Una opción está repetida.".into());
            }
        }
        Ok(Self(map))
    }
    fn take(&mut self, key: &str) -> Option<&'a str> {
        self.0.remove(key)
    }
    fn flag(&mut self, key: &str) -> bool {
        self.take(key).is_some()
    }
    fn empty(&self) -> bool {
        self.0.is_empty()
    }
}

fn profile_info(p: &Profile) -> Value {
    json!({"alias":p.alias,"issuer":p.issuer,"class":p.class,"point_of_sale":p.point_of_sale,"environment":p.environment})
}
fn init(home: &mut Home, args: &[&str]) -> Result<Value> {
    let demo = args == ["--demo"];
    let (alias, issuer, point, class, environment) = match args {
        ["--demo"] => ("Taller Demo", invoice::EXAMPLE_ISSUER, 1, "C", "sandbox"),
        [name, issuer, p, class] if !name.starts_with('-') => (
            *name,
            issuer.parse().map_err(|_| CONFIG)?,
            p.parse().map_err(|_| CONFIG)?,
            *class,
            "sandbox",
        ),
        _ => {
            let mut o = Options::new(
                args,
                &[
                    "--profile",
                    "--issuer",
                    "--issuer-file",
                    "--point",
                    "--class",
                    "--env",
                ],
                &[],
            )?;
            let issuer = match (o.take("--issuer"), o.take("--issuer-file")) {
                (Some(id), None) => id.parse().map_err(|_| CONFIG)?,
                (None, Some(file)) => {
                    let raw = home::read(Path::new(file), 64)?;
                    std::str::from_utf8(&raw)
                        .map_err(|_| CONFIG)?
                        .trim()
                        .parse()
                        .map_err(|_| CONFIG)?
                }
                _ => return Err(CONFIG.into()),
            };
            let point = o
                .take("--point")
                .ok_or(CONFIG)?
                .parse()
                .map_err(|_| CONFIG)?;
            (
                o.take("--profile").ok_or(CONFIG)?,
                issuer,
                point,
                o.take("--class").unwrap_or("C"),
                o.take("--env").unwrap_or("homologation"),
            )
        }
    };
    let alias = label(alias, 64)?;
    if !matches!(class, "A" | "B" | "C")
        || !(1..=99_998).contains(&point)
        || issuer.to_string().parse::<arca_rs::Cuit>().is_err()
    {
        return Err("Revisá CUIT, clase A/B/C y punto de venta.".into());
    }
    if !matches!(environment, "sandbox" | "homologation" | "production") {
        return Err(
            "Elegí sandbox, homologation o production. Usá arca guide para ver los pasos.".into(),
        );
    }
    if home.state.profiles.contains_key(&alias) {
        if demo
            && home.state.profiles[&alias].sandbox()
            && home.state.profiles[&alias].issuer == issuer
        {
            return use_profile(home, &alias);
        }
        return Err("El perfil ya existe. Usá arca profiles use NOMBRE.".into());
    }
    if home
        .state
        .profiles
        .values()
        .any(|p| p.issuer == issuer && p.point_of_sale == point && p.environment == environment)
    {
        return Err(
            "El emisor y punto ya tienen un historial en este ambiente. Usá profiles list.".into(),
        );
    }
    let mut p = Profile {
        alias: alias.clone(),
        issuer,
        point_of_sale: point,
        class: class.into(),
        environment: environment.into(),
        ..Default::default()
    };
    if demo {
        p.contacts.insert(
            "Cliente de prueba".into(),
            json!({"alias":"Cliente de prueba","doc":"12345678","vat":5}),
        );
        p.templates.insert(
            "Muestra".into(),
            json!({"alias":"Muestra","concept":"Muestra","amount":"100.00"}),
        );
    }
    let mut info = profile_info(&p);
    home.state.profiles.insert(alias.clone(), p);
    home.state.active = Some(alias);
    home.follow_active();
    home.commit("profile.init", "local")?;
    info["title"] = "Perfil creado".into();
    info["message"] = if environment == "sandbox" {
        "Simulación local. Abrí arca o probá arca invoice example C."
    } else if environment == "production" {
        "PRODUCCIÓN · Vinculá tu certificado de producción con arca login y ejecutá arca readiness antes de emitir."
    } else {
        "Homologación. Configurá WSAA con arca login --help."
    }
    .into();
    Ok(info)
}
fn promote(home: &mut Home, args: &[&str]) -> Result<Value> {
    let mut options = Options::new(args, &["--profile", "--point"], &[])?;
    let p = home.profile()?;
    if p.environment != "homologation" {
        return Err("Elegí el perfil de homologación con arca --profile Pruebas promote --profile Negocio --point PUNTO.".into());
    }
    let issuer = p.issuer.to_string();
    let class = p.class.clone();
    let mut info = init(
        home,
        &[
            "--profile",
            options.take("--profile").ok_or(USAGE)?,
            "--issuer",
            &issuer,
            "--point",
            options.take("--point").ok_or(USAGE)?,
            "--class",
            &class,
            "--env",
            "production",
        ],
    )?;
    info["title"] = "Producción · perfil nuevo y activo".into();
    info["credentials_configured"] = false.into();
    info["message"] = "Solo se conservaron el emisor y la clase. Vinculá un certificado de producción con arca login. Luego ejecutá arca readiness.".into();
    Ok(info)
}
fn use_profile(home: &mut Home, alias: &str) -> Result<Value> {
    let p = home
        .state
        .profiles
        .get(alias)
        .ok_or("No existe ese perfil.")?;
    let mut r = profile_info(p);
    r["title"] = "Perfil activo".into();
    home.state.active = Some(alias.into());
    home.follow_active();
    home.commit("profile.use", "local")?;
    Ok(r)
}
fn summary(home: &Home) -> Result<Value> {
    if home.state.active.is_none() {
        return Ok(
            json!({"title":"Bienvenido a arca","profile":null,"environment":"sandbox","rows":[],"message":CONFIG}),
        );
    }
    let p = home.profile()?;
    let mut r = profile_info(p);
    let next = [
        1, 2, 3, 4, 6, 7, 8, 9, 11, 12, 13, 15, 19, 20, 21, 201, 202, 203, 206, 207, 208, 211, 212,
        213,
    ]
    .map(|k| (k.to_string(), p.next(k)))
    .into_iter()
    .collect::<BTreeMap<_, _>>();
    r["profile"] = p.alias.clone().into();
    r["title"] = "Resumen".into();
    if let Some(print) = &p.printing {
        r["printing"] = json!(print);
    }
    r["invoice_count"] = p.invoices.len().into();
    r["contact_count"] = p.contacts.len().into();
    r["template_count"] = p.templates.len().into();
    r["next_number"] = p.next(p.kind()).into();
    r["next_numbers"] = json!(next);
    r["rows"] = json!(invoice::listed(p).into_iter().take(5).collect::<Vec<_>>());
    r["credentials_configured"] = p.login.is_some().into();
    r["message"] = if p.sandbox() {
        "Sandbox local · sin conexión ni validez fiscal"
    } else if p.environment == "production" {
        "PRODUCCIÓN · Las emisiones son reales. Confirmá la numeración con invoice last."
    } else {
        "Homologación · numeración local orientativa. Revisá invoice last."
    }
    .into();
    Ok(r)
}
fn templates(home: &mut Home, args: &[&str]) -> Result<Value> {
    let collection = &mut home.profile_mut()?.templates;
    let title = "Plantillas";
    let kind = "templates";
    match args {
        ["list"] => Ok(json!({"title":title,"rows":collection.values().collect::<Vec<_>>()})),
        ["get", alias] => collection
            .get(*alias)
            .cloned()
            .ok_or_else(|| "No existe ese nombre.".into()),
        [op @ ("add" | "update"), alias, a, b] => {
            let key = label(alias, 64)?;
            if collection.contains_key(&key) != (*op == "update") {
                return Err("Revisá el nombre. Usá add para crear o update para editar.".into());
            }
            let row = {
                let amount = b
                    .parse::<arca_rs_invoicing::Amount>()
                    .map_err(|_| "Usá un importe exacto, por ejemplo 1500.00.")?;
                if amount.cents() == 0 {
                    return Err("El importe debe ser positivo.".into());
                }
                json!({"alias":key,"concept":label(a,200)?,"amount":amount.to_string()})
            };
            collection.insert(key, row.clone());
            home.commit(kind, op)?;
            Ok(json!({"title":title,"message":"Guardado.","rows":[row]}))
        }
        ["remove", alias, "--confirm"] => {
            collection.remove(*alias).ok_or("No existe ese nombre.")?;
            home.commit(kind, "removed")?;
            Ok(
                json!({"title":title,"message":"Registro eliminado. Se conserva el historial de comprobantes."}),
            )
        }
        _ => Err(USAGE.into()),
    }
}

fn export(p: &Profile, format: &str, path: &str) -> Result<Value> {
    let rows = invoice::listed(p);
    let bytes = match format {
        "json" => serde_json::to_vec_pretty(&rows).map_err(|_| home::IO)?,
        "csv" => {
            let header = [
                "id",
                "voucher_type",
                "point_of_sale",
                "number",
                "issue_date",
                "customer_name",
                "total",
                "currency",
                "state",
            ];
            let mut csv = header.join(",") + "\r\n";
            for row in &rows {
                let fields = header.map(|key| {
                    let v = &row[key];
                    let mut text = v.as_str().map_or_else(|| v.to_string(), str::to_owned);
                    if text.trim_start().starts_with(['=', '+', '-', '@']) {
                        text.insert(0, '\'')
                    }
                    format!("\"{}\"", text.replace('"', "\"\""))
                });
                csv.push_str(&fields.join(","));
                csv.push_str("\r\n");
            }
            csv.into_bytes()
        }
        _ => return Err("Elegí json o csv.".into()),
    };
    home::save(Path::new(path), &bytes, false)?;
    Ok(
        json!({"title":"Exportación completa","count":rows.len(),"format":format,"message":"El archivo contiene datos privados."}),
    )
}
fn catalog(args: &[&str]) -> Result<Value> {
    if args.len() > 2 {
        return Err(USAGE.into());
    }
    let query = args.get(1).unwrap_or(&"").to_lowercase();
    let mut rows = Vec::new();
    if args[0] == "operations" {
        for line in include_str!("../catalog/coverage.txt")
            .lines()
            .filter(|s| s.starts_with("| ") && !s.starts_with("| Service |"))
        {
            let c = line.split('|').map(str::trim).collect::<Vec<_>>();
            if c.len() == 9
                && (c[1].to_lowercase().contains(&query) || c[2].to_lowercase().contains(&query))
            {
                rows.push(
                    json!({"service":c[1],"operation":c[2],"binding":c[3],"homologation":c[5]}),
                );
            }
        }
    } else {
        for line in include_str!("../catalog/sources.txt")
            .lines()
            .filter(|s| s.starts_with("| ") && !s.starts_with("| Service |"))
        {
            let c = line.split('|').map(str::trim).collect::<Vec<_>>();
            if c.len() == 11
                && [c[1], c[2], c[5]]
                    .iter()
                    .any(|s| s.to_lowercase().contains(&query))
            {
                rows.push(json!({"service":c[1],"description":c[2],"access":c[3],"methods":c[4],"feature":c[5]}));
            }
        }
    }
    Ok(
        json!({"title":if args[0]=="services"{"Servicios"}else{"Operaciones"},"count":rows.len(),"rows":rows}),
    )
}
fn dispatch(args: &[&str], profile: Option<String>) -> Result<Value> {
    match args {
        ["services" | "operations", ..] => return catalog(args),
        ["guide"] => return Ok(present::guide()),
        ["monotributo", rest @ ..] if rest != ["current"] => return monotributo::run(rest),
        ["health", rest @ ..] => {
            let env = if profile.is_some() {
                Home::open(profile)?.profile()?.remote_environment()?
            } else {
                arca_rs::Environment::Homologation
            };
            return health::check(env, rest);
        }
        ["desktop", "create", path] => return desktop::create(path),
        ["invoice", "types"] => return Ok(invoice::types()),
        ["invoice", "example", kind] => return invoice::example(kind),
        ["invoice", "sample", opts @ ..] => {
            if profile.is_some() {
                return Err(
                    "El ejemplo usa datos fijos. Ejecutá arca invoice sample sin --profile.".into(),
                );
            }
            return printing::sample(opts);
        }
        ["keygen", path] => {
            let key = crate::identity::generate_key()
                .map_err(|_| "Usá una contraseña segura desde tu gestor por entrada estándar.")?;
            home::save(Path::new(path), &key, false)?;
            return Ok(
                json!({"title":"Clave cifrada guardada","message":"Conservá la contraseña por separado. Generá el pedido con arca csr."}),
            );
        }
        _ => {}
    }
    let mut h = Home::open(profile)?;
    let mut value = match args {
        ["summary"] => summary(&h),
        ["monotributo", "current"] => network::query(&h, args),
        ["data", action] => h.inventory(action),
        ["vat-book", rest @ ..] => vat_book::run(&h, rest),
        [alias, opts @ ..] if invoice::shortcut(alias).is_some() => {
            let kind = invoice::shortcut(alias).ok_or(USAGE)?;
            invoice::run(&mut h, &[&["new", "--kind", kind][..], opts].concat())
        }
        ["promote", rest @ ..] => promote(&mut h, rest),
        ["readiness"] => network::readiness(&h),
        ["init", rest @ ..] => init(&mut h, rest),
        ["profiles", "print", rest @ ..] => printing::run(&mut h, rest),
        ["profiles", "list"] => Ok(
            json!({"title":"Perfiles","active":h.state.active,"rows":h.state.profiles.values().map(profile_info).collect::<Vec<_>>()}),
        ),
        ["profiles", "use", a] => use_profile(&mut h, a),
        ["login", rest @ ..] => network::login(&mut h, rest),
        ["logout"] => {
            h.profile_mut()?.login = None;
            h.commit("logout", "unlinked")?;
            Ok(
                json!({"title":"Perfil desvinculado","message":"Se quitaron las rutas del perfil. El ticket cifrado vence en WSAA. No se revocaron permisos ni se borraron claves."}),
            )
        }
        [
            "points" | "activities" | "taxpayer" | "rates" | "tables" | "fce",
            ..,
        ] => network::query(&h, args),
        #[cfg(feature = "checks")]
        ["verify", path] => network::verify(&h, path, false),
        #[cfg(feature = "checks")]
        ["verify", "--manual", path] => network::verify(&h, path, true),
        ["invoice", tail @ ..] => invoice::run(&mut h, tail),
        ["contacts", rest @ ..] => contacts::run(&mut h, rest),
        ["templates", rest @ ..] => templates(&mut h, rest),
        ["export", format, path] => export(h.profile()?, format, path),
        ["backup", path] => {
            h.backup(path)?;
            Ok(
                json!({"title":"Respaldo local","message":"Guardalo de forma privada. No incluye el material de firma."}),
            )
        }
        ["restore", path] => {
            h.restore(path)?;
            Ok(
                json!({"title":"Respaldo restaurado","message":"Revisá los perfiles y volvé a vincular las credenciales."}),
            )
        }
        ["events"] => Ok(
            json!({"title":"Actividad","rows":h.state.events.iter().rev().take(100).collect::<Vec<_>>()}),
        ),
        _ => Err(USAGE.into()),
    }?;
    if let Ok(p) = h.profile() {
        value["environment"] = p.environment.clone().into();
    }
    Ok(value)
}
// Legacy commands keep the original review code (3). Only explicit
// --issue opts callers into separate uncertainty and print codes.
fn status(result: &Value) -> ExitCode {
    let state = result["state"].as_str();
    if result["mode"] == "direct" {
        if result["pdf_saved"] == false {
            return ExitCode::from(5);
        }
        // A stopped batch only counts as a rejection if an actual row
        // reports one. Treat unknown or missing outcomes as uncertain.
        if matches!(state, Some("pending" | "conflict"))
            || (state == Some("stopped")
                && !result["rows"]
                    .as_array()
                    .is_some_and(|rows| rows.iter().any(|row| row["state"] == "rejected")))
        {
            return ExitCode::from(4);
        }
    }
    if result["healthy"] == false
        || result["ready"] == false
        || result["pdf_saved"] == false
        || matches!(state, Some("rejected" | "conflict" | "pending" | "stopped"))
    {
        return ExitCode::from(3);
    }
    ExitCode::SUCCESS
}

fn execute(args: &[&str], machine: bool) -> Result<ExitCode> {
    let (profile, cmd) = match args {
        ["--profile", alias, rest @ ..] => (Some(label(alias, 64)?), rest),
        _ => (None, args),
    };
    match cmd {
        [] | ["ui"] => {
            if machine || !io::stdin().is_terminal() || !io::stdout().is_terminal() {
                return if cmd.is_empty() {
                    present::help("", machine).map(|()| ExitCode::SUCCESS)
                } else {
                    Err("Abrí una terminal interactiva o usá arca --json summary.".into())
                };
            }
            if profile.is_some() {
                return Err("Usá profiles use para cambiar el perfil del asistente.".into());
            }
            crate::console::run(|action| {
                let fields = action.iter().map(String::as_str).collect::<Vec<_>>();
                match fields.as_slice() {
                    ["--profile", name, "profiles", "edit-print", data] => {
                        let mut home = Home::open(Some(label(name, 64)?))?;
                        printing::edit(&mut home, data)
                    }
                    ["--profile", name, rest @ ..] => dispatch(rest, Some(label(name, 64)?)),
                    other => dispatch(other, None),
                }
            })
        }
        ["--version" | "-V" | "version"] => present::output(
            json!({"title":"arca","version":env!("CARGO_PKG_VERSION"),"production":true,"default_environment":"homologation","crypto_backend":arca_rs::crypto_backend()}),
            machine,
        ),
        ["--help" | "-h" | "help"] | ["help", "--help" | "-h" | "help"] => present::help("", machine),
        ["help", name] | [name, "-h" | "--help"] => present::help(name, machine),
        ["help", path @ ..] | [path @ .., "-h" | "--help"] => {
            present::help(completion::help_topic(path).ok_or(USAGE)?, machine)
        }
        // Serialized review data is supplied by the TUI, not a shell argument.
        ["invoice", "batch-json", ..] => Err(USAGE.into()),
        ["completions", "install", shell, dir] => {
            present::output(completion::install(shell, dir)?, machine)
        }
        ["completions", shell] => present::completions(shell),
        ["logs", tail @ ..] => present::logs(tail, machine),
        ["sandbox", "start", opts @ ..] => bridge::serve(opts, machine),
        ["mcp"] | ["mcp", "serve"] => bridge::mcp(),
        ["invoice", "example", _] | ["profiles", "print", "example"] => {
            let v = if cmd[0] == "invoice" {
                invoice::example(cmd[2])?
            } else {
                printing::example()
            };
            writeln!(
                io::stdout().lock(),
                "{}",
                serde_json::to_string_pretty(&v).map_err(|_| home::IO)?
            )
            .map_err(|_| home::IO.into())
        }
        [first, ..] => {
            if !COMMANDS.split_ascii_whitespace().any(|name| name == *first) {
                return Err(present::unknown(first));
            }
            let result = dispatch(cmd, profile)?;
            let exit = status(&result);
            present::output(result, machine)?;
            return Ok(exit);
        }
    }.map(|()| ExitCode::SUCCESS)
}
pub fn route(args: &[String]) -> Option<ExitCode> {
    let mut a = args.iter().map(String::as_str).collect::<Vec<_>>();
    let machine = a.first() == Some(&"--json") || a.last() == Some(&"--json");
    if machine {
        if a.first() == Some(&"--json") {
            a.remove(0);
        } else {
            a.pop();
        }
    }
    if let [first, ..] = a.as_slice()
        && matches!(
            *first,
            "manifest"
                | "status"
                | "preflight"
                | "service"
                | "doctor"
                | "rotation"
                | "csr"
                | "relationship"
                | "qr"
                | "preview"
        )
        && !matches!(a.last(), Some(&"--help" | &"-h"))
    {
        return if machine {
            Some(crate::legacy(
                &a.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
            ))
        } else {
            None
        };
    }
    Some(match execute(&a, machine) {
        Ok(code) => code,
        Err(e) => {
            let code = if e == USAGE || e == CONFIG || e.starts_with("Comando desconocido") {
                2
            } else {
                1
            };
            if machine {
                let _ = writeln!(
                    io::stderr().lock(),
                    "{}",
                    json!({"error":{"code":code,"message":e}})
                );
            } else {
                let _ = writeln!(io::stderr().lock(), "Error · {e}");
            }
            ExitCode::from(code)
        }
    })
}
