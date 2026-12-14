use super::{
    COMMANDS, Result, Value,
    home::{self, Home},
    json,
};
use std::{
    io::{self, IsTerminal, Write},
    time::Duration,
};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};
pub(super) const DECISION: &str = "Resultado pendiente de revisión.";
const OVERVIEW: &str = "arca · ARCA en tu terminal
  arca init --demo                      Crear un perfil local con datos de prueba
  arca                                  Abrir el asistente interactivo
  arca [--json] [--profile NOMBRE] COMANDO

Empezá acá
  init · profiles · summary             Configuración y perfiles independientes
  login · logout · doctor · keygen      Credenciales y WSAA de homologación
  services · operations · health        Catálogo y estado público de WSFE

Comprobantes
  invoice example C                     Generar una entrada JSON de ejemplo
  invoice create ARCHIVO                Revisar el borrador, sin enviar
  invoice list · get · pdf · last       Historial, comprobantes y numeración
  contacts · templates · export         Agenda, conceptos y exportación
  points list · rates DOL               Consultas WSFE de homologación
  taxpayer lookup CUIT|self · verify QR Constancia y constatación WSCDC
  activities list                       Actividades del emisor

Automatización
  sandbox start                         Simulador HTTP efímero en 127.0.0.1
  logs --follow                         Seguir eventos sin datos fiscales
  mcp serve · completions               Integración de herramientas y shells
  desktop create DIRECTORIO             Crear un acceso directo al asistente
  backup ARCHIVO · restore ARCHIVO      Respaldo y restauración en un espacio vacío
  manifest · preflight · status · qr    Diagnósticos locales

Ayuda por comando con arca help invoice. Usá arca --version para ver el backend.
Sandbox es local. Homologación requiere perfil propio. Producción deshabilitada.";
pub fn help(name: &str, machine: bool) -> Result<()> {
    let text = match name {
        "" => OVERVIEW,
        "init" | "profiles" | "summary" => {
            "arca init --demo
arca init --profile NOMBRE (--issuer CUIT | --issuer-file RUTA) --point PUNTO --class A|B|C [--env sandbox|homologation]
arca profiles list · arca profiles use NOMBRE · arca [--profile NOMBRE] summary
ARCA_HOME define una carpeta privada absoluta. Por defecto se usa ~/.arca."
        }
        "invoice" => {
            "arca invoice example A|B|C|E|FCE > factura.json
También admite 19–21, 201–203, 206–208 y 211–213.
arca invoice create factura.json               Revisar sin enviar
arca invoice create factura.json --confirm     Registrar en sandbox
arca invoice create factura.json --submit --confirm ID   Solo homologación
Para corregir un rechazo explícito agregá --correct-rejected antes de --submit.
Si hay dudas sobre el resultado usá invoice reconcile ID antes de volver a operar.
arca invoice new --template NOMBRE [--customer NOMBRE] [--number N] [--confirm]
arca invoice new --amount 100.00 --description Muestra [--date AAAAMMDD]
arca invoice batch lote.json [--confirm]       Arreglo de hasta 100 comprobantes
arca invoice list · arca invoice get ID · arca invoice last [TIPO]
arca invoice lookup ID · arca invoice reconcile ID
arca invoice pdf ID --output ticket.pdf [--paper a4|58|80]
ID = 0001-00000001 o TIPO-0001-00000001. Sin reenvío automático."
        }
        "contacts" | "templates" | "export" => {
            "arca contacts add|update NOMBRE CUIT_O_DNI CODIGO_IVA
arca templates add|update NOMBRE DESCRIPCION IMPORTE
arca contacts|templates list · get NOMBRE · remove NOMBRE --confirm
arca export json|csv ARCHIVO     El archivo debe ser nuevo."
        }
        "login" | "logout" | "keygen" => {
            "arca keygen CLAVE.pem            Contraseña por stdin. Guardá la clave fuera de Git.
arca csr SUJETO.json CLAVE.pem > solicitud.csr
arca login --cert CERT.pem --key CLAVE.pem [--encrypted] [--service SERVICIO] [--ticket-key ARCHIVO]
arca login [--service wsfev1|wsfexv1|wsfecred|ws_sr_constancia_inscripcion|wscdc]
arca logout                      Desvincula las rutas. No revoca permisos.
Solo homologación. Clave cifrada PKCS#8 con --encrypted, contraseña por stdin en cada uso.
El perfil guarda rutas, nunca contraseñas. La clave de caché se guarda por separado."
        }
        "logs" | "events" => {
            "arca logs [--follow] [--limit N]   Hasta 2000 eventos de este espacio. Usá --json para NDJSON."
        }
        "sandbox" => {
            "arca sandbox start [--port 0] [--once]
Solo 127.0.0.1. GET /health · POST /v1/invoices · GET /v1/invoices/ID
Datos efímeros de prueba. Ctrl+C para salir."
        }
        "mcp" => {
            "arca mcp serve   JSON-RPC por stdin y stdout. Catálogo, preflight y validación sin acceso a cuentas."
        }
        "services" | "operations" => {
            "arca services [TEXTO] · arca operations [TEXTO] · arca service NOMBRE"
        }
        "desktop" => "arca desktop create DIRECTORIO_NUEVO    Genera un acceso directo a la consola local.",
        "health" | "taxpayer" | "activities" | "points" | "rates" | "verify" => {
            "arca health [--all | SERVICIO]    Estado de WSFE o de los cinco servicios en paralelo.
Servicios: wsfev1, wsfexv1, wsfecred, wscdc, ws_sr_constancia_inscripcion.
arca points list · arca activities list · arca rates DOL [AAAAMMDD]
arca taxpayer lookup CUIT|self · arca verify ARCHIVO_QR
Solo health funciona sin credenciales. Consultas de homologación."
        }
        "completions" => "arca completions bash|zsh|fish    Escribe el completado en stdout.",
        "restore" | "backup" => {
            "arca backup ARCHIVO · arca restore ARCHIVO
Usá una carpeta vacía al restaurar. Revisá el estado en ARCA antes de reanudar."
        }
        "ui" => {
            "arca ui    Asistente local. ARCA_CONSOLE=plain para usarlo por líneas. NO_COLOR desactiva colores."
        }
        _ if COMMANDS.split_ascii_whitespace().any(|n| n == name) => crate::HELP,
        _ => return Err(unknown(name)),
    };
    if machine {
        output(
            json!({"help":text,"commands":COMMANDS.split_ascii_whitespace().collect::<Vec<_>>()}),
            true,
        )
    } else {
        line(text)
    }
}
fn line(s: &str) -> Result<()> {
    writeln!(io::stdout().lock(), "{s}").map_err(|_| "No se pudo escribir el resultado.".into())
}
pub fn completions(shell: &str) -> Result<()> {
    line(&super::completion::script(shell)?)
}
pub fn unknown(input: &str) -> String {
    let query = input.chars().take(40).collect::<String>();
    let closest = COMMANDS
        .split_ascii_whitespace()
        .min_by_key(|s| {
            let mut prev = (0..=s.len()).collect::<Vec<_>>();
            for (i, a) in query.chars().enumerate() {
                let mut row = vec![i + 1];
                for (j, b) in s.chars().enumerate() {
                    row.push(
                        (prev[j] + usize::from(a != b))
                            .min(prev[j + 1] + 1)
                            .min(row[j] + 1),
                    );
                }
                prev = row;
            }
            prev[s.len()]
        })
        .unwrap_or("help");
    format!("Comando desconocido. ¿Quisiste usar arca {closest}? Consultá arca help.")
}
fn clean(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_control() && !matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
        .collect()
}
fn text(v: &Value) -> String {
    match v {
        Value::String(s) => clean(s),
        Value::Null => "—".into(),
        _ => clean(&v.to_string()),
    }
}
fn fit(raw: &str, width: usize) -> String {
    let mut s = String::new();
    let mut used = 0;
    let limit = if raw.width() > width {
        width.saturating_sub(1)
    } else {
        width
    };
    for c in raw.chars() {
        let n = c.width().unwrap_or(0);
        if used + n > limit {
            break;
        }
        used += n;
        s.push(c)
    }
    if raw.width() > width {
        s.push('…');
        used += 1
    }
    s + " ".repeat(width.saturating_sub(used)).as_str()
}
fn rows(out: &mut String, data: &[Value]) {
    let Some(fields) = data.first().and_then(Value::as_object) else {
        return;
    };
    let w = if io::stdout().is_terminal() {
        crossterm::terminal::size().map_or(88, |s| s.0 as usize)
    } else {
        180
    };
    let mut keys = fields.keys().map(String::as_str).collect::<Vec<_>>();
    let order = [
        "id",
        "service",
        "operation",
        "alias",
        "description",
        "issue_date",
        "customer_name",
        "quantity",
        "unit_price",
        "total",
        "currency",
        "state",
        "action",
        "result",
    ];
    keys.sort_by_key(|k| order.iter().position(|s| s == k).unwrap_or(order.len()));
    let width = w.saturating_sub(2).checked_div(keys.len()).unwrap_or(0);
    if width < 11 {
        for entry in data {
            let values = keys
                .iter()
                .map(|k| format!("{k} {}", text(&entry[k])))
                .collect::<Vec<_>>()
                .join("  ·  ");
            out.push_str(&format!("  {values}\n"));
        }
    } else {
        for key in &keys {
            out.push_str(&fit(&key.to_uppercase(), width - 1));
            out.push(' ')
        }
        out.push('\n');
        for entry in data {
            for key in &keys {
                out.push_str(&fit(&text(&entry[key]), width - 1));
                out.push(' ')
            }
            out.push('\n');
        }
    }
}
pub fn output(value: Value, machine: bool) -> Result<()> {
    if machine {
        return line(&value.to_string());
    }
    let title = value["title"].as_str().unwrap_or("arca");
    let mut out = if io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none() {
        format!("\x1b[1;36m{}\x1b[0m\n", clean(title))
    } else {
        format!("{}\n", clean(title))
    };
    if let Some(map) = value.as_object() {
        for (key, v) in map {
            if !matches!(
                key.as_str(),
                "title" | "message" | "rows" | "invoice" | "next_numbers"
            ) && !v.is_null()
            {
                out.push_str(&format!("  {key:20} {}\n", text(v)));
            }
        }
    }
    if let Some(entries) = value["rows"].as_array() {
        rows(&mut out, entries)
    }
    if let Some(m) = value["message"].as_str() {
        out.push_str(&format!("  {}\n", clean(m)))
    }
    line(out.trim_end())
}
pub fn logs(args: &[&str], machine: bool) -> Result<()> {
    let mut opts = super::Options::new(args, &["--limit"], &["--follow"])?;
    let n = opts
        .take("--limit")
        .unwrap_or("20")
        .parse::<usize>()
        .ok()
        .filter(|&v| v <= 2000)
        .ok_or("Usá un límite entre 0 y 2000.")?;
    let follow = opts.flag("--follow");
    let mut next = None;
    loop {
        let events = match Home::open(None) {
            Ok(home) => home.state.events,
            Err(m) if follow && m == home::LOCKED => {
                std::thread::sleep(Duration::from_millis(300));
                continue;
            }
            Err(m) => return Err(m),
        };
        let last = events.last().and_then(|v| v["seq"].as_u64()).unwrap_or(0);
        let after = next.unwrap_or_else(|| last.saturating_sub(n as u64));
        for event in events
            .iter()
            .filter(|v| v["seq"].as_u64().unwrap_or(0) > after)
        {
            if machine {
                line(&event.to_string())?
            } else {
                line(&format!(
                    "{:>6}  {}  {:20}  {}",
                    text(&event["seq"]),
                    text(&event["timestamp"]),
                    text(&event["action"]),
                    text(&event["result"])
                ))?
            }
        }
        if !follow {
            return Ok(());
        }
        next = Some(last);
        std::thread::sleep(Duration::from_millis(400));
    }
}
