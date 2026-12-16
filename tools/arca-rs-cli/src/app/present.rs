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
const OVERVIEW: &str = "arca · ARCA en tu terminal
  arca guide                            Preparar producción o practicar primero
  arca init --demo                      Probar sin conexión con datos ficticios
  arca                                  Abrir el asistente interactivo
  arca [--json] [--profile NOMBRE] COMANDO

Empezá acá
  init · profiles · summary             Configuración y perfiles independientes
  login · logout · doctor · keygen      Certificados y WSAA por ambiente
  promote · readiness                   Activar producción y revisar el perfil
  services · operations · health        Catálogo y estado público de WSFE

Comprobantes
  invoice sample --output ejemplo.pdf   Ver una factura con QR de ejemplo
  invoice types                         Tipos, clases y servicios admitidos
  invoice example C                     Generar una entrada JSON de ejemplo
  invoice create ARCHIVO                Revisar el borrador, sin enviar
  invoice list · get · pdf · last       Historial, comprobantes y numeración
  invoice recent · lookup · reconcile   Consultas y recuperación sin reemitir
  profiles print show                   Preferencias del PDF por emisor
  contacts · templates · export         Agenda, conceptos y exportación
  points list · rates DOL               Consultas WSFE del perfil activo
  taxpayer lookup CUIT|self · verify QR Constancia y constatación WSCDC
  activities list · tables              Actividades y catálogos de WSFE
  fce threshold · monotributo           Umbral FCE y simulación local
  vat-book sales AAAA-MM                Validar o exportar el Libro IVA Ventas

Automatización
  sandbox start                         Simulador HTTP efímero en 127.0.0.1
  logs --follow                         Seguir eventos sin datos fiscales
  mcp serve · completions               Integración de herramientas y shells
  desktop create DIRECTORIO             Crear un acceso directo al asistente
  backup ARCHIVO · restore ARCHIVO      Respaldo y restauración en un espacio vacío
  manifest · preflight · status · qr    Diagnósticos locales

Ayuda por comando con arca help invoice. Usá arca --version para ver el backend.
Para emisión directa especificá --profile y --issue AMBIENTE. Ver arca help invoice.";
const GUIDE: &str = "1  Creá el perfil de uso diario con el punto habilitado para Web Services.
   arca init --profile Negocio --issuer-file emisor.txt --point PUNTO --class C --env production
2  Vinculá el certificado del ambiente. Usá --encrypted con contraseña por stdin si corresponde.
   arca --profile Negocio login --cert cert.pem --key clave.pem
3  Revisá el punto, las actividades y el último autorizado. Son consultas de lectura.
   arca --profile Negocio readiness
   arca --profile Negocio invoice last
4  Revisá la factura sin enviarla. Controlá perfil, datos, total e ID antes de decidir.
   arca --profile Negocio invoice create factura.json
   En producción con revisión usá --submit --confirm ID --approve TOKEN del borrador.
   Ante un resultado incierto usá invoice reconcile ID. No repitas el envío.

Tutorial opcional · Usá datos y credenciales de prueba en un perfil separado.
   arca init --profile Pruebas --issuer-file emisor.txt --point PUNTO --class C --env homologation
   arca --profile Pruebas login --cert prueba.pem --key clave-prueba.pem
   arca --profile Pruebas readiness
   arca --profile Pruebas promote --profile Negocio --point PUNTO
   Se copian solo el emisor y la clase. Continuá en el paso 2 con otro certificado.
   Para practicar sin conexión usá arca init --demo.";

pub fn guide() -> Value {
    json!({"title":"De la configuración a la primera factura","guide":GUIDE,"submitted":false})
}
pub fn help(name: &str, machine: bool) -> Result<()> {
    let text = match name {
        "" => OVERVIEW,
        "guide"|"promote"|"readiness" => GUIDE,
        "init" | "profiles" | "summary" => {
            "arca init --demo
arca init --profile NOMBRE (--issuer CUIT | --issuer-file RUTA) --point PUNTO --class A|B|C [--env production|homologation|sandbox]
Con opciones nombradas, el ambiente inicial es homologation. La demo es local.
arca --profile Pruebas promote --profile Negocio --point PUNTO
arca profiles list · arca profiles use NOMBRE · arca [--profile NOMBRE] summary
arca profiles print example > datos.json       Plantilla local de impresión
arca profiles print set datos.json             Reemplazar preferencias del perfil
arca profiles print set -                      Leer desde stdin
arca profiles print show · arca profiles print clear --confirm
ARCA_HOME define una carpeta privada absoluta. Por defecto se usa ~/.arca."
        }
        "invoice types" => "arca invoice types                            Listar los tipos disponibles sin conexión
arca --json invoice types                     Leer rows con id, class, name y service
arca invoice example 13 > credito-c.json      Acepta cada código del catálogo
arca invoice example batch > lote.json        Dos facturas C consecutivas de prueba
También podés usar A, B, C, E, E-goods, E-other, FCE y B-foreign.
Reemplazá los datos de prueba. La habilitación del emisor se verifica por separado.",
        "invoice create" => "arca invoice create ARCHIVO                   Revisar sin reservar el número
arca invoice create ARCHIVO --save-draft NUEVO.json
arca invoice create ARCHIVO --preview-pdf VISTA.pdf [--paper a4|58|80]
arca invoice create ARCHIVO --confirm         Guardar en sandbox
arca invoice create ARCHIVO --submit --confirm ID [--approve TOKEN]
arca --json --profile NOMBRE invoice create ARCHIVO --issue AMBIENTE [--pdf NUEVO.pdf [--paper a4|58|80]]
AMBIENTE debe coincidir con el perfil. sandbox simula, homologation prueba y production emite de verdad.
Con revisión, producción requiere el TOKEN del borrador. No mezcles --submit con --issue.
Usá - para JSON por stdin o - --passphrase-line al enviar con una clave cifrada y contraseña en la primera línea.
Solo tras un rechazo explícito, agregá --correct-rejected antes de --issue o --submit.
Con --issue, 3 indica rechazo, 4 requiere conciliación y 5 requiere recuperar solo el PDF.",
        "invoice batch" => "arca invoice batch ARCHIVO                    Revisar de 1 a 100 comprobantes
arca invoice batch ARCHIVO --confirm          Guardar en sandbox
arca invoice batch ARCHIVO --submit --confirm ID_LOTE [--approve TOKEN]
arca --json --profile NOMBRE invoice batch ARCHIVO --issue AMBIENTE
AMBIENTE debe coincidir con el perfil. sandbox simula, homologation prueba y production emite de verdad.
Con revisión, producción requiere el TOKEN del lote. Usá - para JSON por stdin.
Con clave cifrada y JSON por tubería, agregá --passphrase-line e ingresá la contraseña en la primera línea.
Cada tipo lleva su numeración. Las filas E comparten una secuencia de export.id.
Revisá rows. Un rechazo o una duda detienen el envío sin revertir aprobaciones.
Recuperá cada fila por ID con invoice get, invoice reconcile o invoice pdf. No reenvíes el lote.",
        "invoice pdf" => "arca invoice pdf ID --output NUEVO.pdf [--paper a4|58|80]
Genera una copia del comprobante guardado en el perfil, sin reenviar ni sobrescribir.
Usá invoice list para buscar el ID. Para una muestra con QR probá invoice sample --help.",
        "invoice queries" => "arca invoice list · arca invoice get ID       Comprobantes guardados en el perfil
arca invoice last [TIPO]                      Consultar sin reservar el número
arca invoice recent [TIPO [LÍMITE]] [--offline|--refresh]
arca invoice lookup ID [--offline|--refresh]
arca invoice reconcile ID                     Conciliar sin reemitir
ID = 0001-00000001 o TIPO-0001-00000001. El límite de recent va de 1 a 50.
--offline requiere una copia local de las últimas 24 h. --refresh consulta ARCA.
La conciliación siempre usa el servicio. Ante dudas preservá el original y evitá repetir envíos.",
        "invoice sample" => "arca invoice sample --output ejemplo.pdf [--paper a4|58|80]
Guarda una factura A ficticia con el QR de ejemplo de ARCA, sin validez fiscal.
Usá una ruta nueva. El tamaño predeterminado es A4. Los rollos son de 58 u 80 mm.
Funciona sin perfil ni conexión. Para revisar datos propios usá invoice create con --preview-pdf.",
        "fa"|"fb"|"fc"|"ra"|"rb"|"rc"|"nca"|"ncb"|"ncc"|"nda"|"ndb"|"ndc"|"invoice" => {
            "arca invoice sample --output ejemplo.pdf [--paper a4|58|80]
Genera una factura A ficticia con el QR de ejemplo de ARCA, sin perfil ni conexión.
No tiene validez fiscal. Los borradores propios se imprimen sin QR hasta su autorización.
arca invoice types                         Catálogo local, sin credenciales
arca invoice example A|B|C|E|FCE|B-foreign|E-goods|E-other > factura.json
arca invoice example 13 > credito-c.json   Cualquier código de invoice types
arca invoice example batch > lote.json     Dos facturas C consecutivas
También admite 19–21, 201–203, 206–208 y 211–213.
arca invoice create factura.json               Revisar sin enviar
arca invoice create factura.json --preview-pdf prueba.pdf [--paper a4|58|80]
arca invoice create factura.json --save-draft borrador.json
Ambas salidas también admiten invoice new y sus atajos. Nunca reservan un número.
arca invoice apply-customer ALIAS entrada.json --save-draft salida.json
Completa el receptor de una factura E nueva (tipo 19). Solo guarda un borrador local.
arca invoice create factura.json --confirm     Registrar en sandbox
arca invoice create factura.json --submit --confirm ID   Homologación
arca invoice create factura.json --submit --confirm ID --approve TOKEN   Producción
Usá confirmation del borrador revisado. También podés automatizar sin borrador previo.
arca --json --profile \"Taller Demo\" invoice create factura.json --issue sandbox --pdf salida.pdf
arca --json --profile Pruebas invoice create - --issue homologation
arca --json --profile Negocio invoice create venta.json --issue production --pdf venta.pdf
--issue production emite de verdad. El ambiente y --profile deben coincidir.
Para un comprobante podés agregar al final --pdf RUTA.pdf [--paper a4|58|80].
Con clave cifrada pasá la contraseña por stdin y el JSON en archivo. Para enviar
ambos por tubería usá - --passphrase-line y escribí contraseña, salto de línea y JSON.
En emisión directa la salida es 0 con éxito, 3 rechazo, 4 incertidumbre o 5 fallo del PDF.
El PDF se guarda después del comprobante. Ante un error de impresión usá invoice pdf.
Para corregir un rechazo explícito agregá --correct-rejected antes de --submit o --issue.
Si hay dudas sobre el resultado usá invoice reconcile ID antes de volver a operar.
arca invoice new --template NOMBRE [--customer NOMBRE] [--number N] [--confirm]
arca invoice new --amount 100.00 --description Muestra [--date AAAAMMDD]
Para producción revisá --issuer-name NOMBRE o profiles print y el número vigente.
--customer-address DOMICILIO · --payment-terms CONDICIÓN · --note NOTA
Solo si corresponde C de productos sin identificar, usá --identification-not-required.
Atajos de invoice new por clase · fa fb fc · ra rb rc · nca ncb ncc · nda ndb ndc
--quantity CANTIDAD · --original ID --original-date AAAAMMDD
--service-start AAAAMMDD --service-end AAAAMMDD --due AAAAMMDD
--name NOMBRE --document-type TIPO --document NÚMERO --vat-status CÓDIGO
arca invoice batch lote.json [--confirm]       Hasta 100. --confirm solo en sandbox.
Con revisión usá --submit --confirm ID_LOTE y agregá --approve TOKEN en producción.
arca --json --profile Negocio invoice batch lote.json --issue production
Para lotes también podés leer JSON de una tubería con -.
El lote se procesa en orden y se detiene ante el primer rechazo o resultado incierto.
arca invoice recent [TIPO [LÍMITE]]            De 1 a 50. Por defecto 5.
arca invoice list · arca invoice get ID · arca invoice last [TIPO]
arca invoice lookup ID · arca invoice reconcile ID
Para lookup y recent, --offline usa la copia local de 24 h y --refresh fuerza la consulta.
La numeración en línea y la conciliación siempre usan ARCA en perfiles remotos.
arca invoice pdf ID --output ticket.pdf [--paper a4|58|80]
ID = 0001-00000001 o TIPO-0001-00000001. Sin reenvío automático."
        }
        "contacts" | "templates" | "export" => {
            "arca contacts add|update ALIAS NÚMERO CODIGO_IVA [--document-type 80|86|87|96|99]
80 CUIT · 86 CUIL · 87 CDI · 96 DNI · 99 sin identificar (número 0).
Para CUIL o CDI indicá el tipo. Salvo CUIT, usá IVA 5.
--name RAZÓN_SOCIAL · --address DOMICILIO · --email CORREO
--payment-terms CONDICIÓN · --note NOTA         Se imprimen salvo que los cambies al facturar.
En update, --clear-name, --clear-address, --clear-email, --clear-payment-terms
y --clear-note quitan esos datos.
arca contacts add-export|update-export ALIAS DESTINO ID_IMPOSITIVO --name NOMBRE --address DOMICILIO
arca invoice apply-customer ALIAS entrada.json --save-draft salida.json   Solo factura E nueva
arca contacts search TEXTO · arca contacts history ALIAS
arca contacts from-invoice ALIAS ID             Guardar el receptor del comprobante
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
Certificado independiente por ambiente. Clave cifrada PKCS#8 con --encrypted, contraseña por stdin en cada uso.
El perfil guarda rutas, nunca contraseñas. La clave de caché se guarda por separado."
        }
        "vat-book" => "arca --profile Negocio vat-book sales AAAA-MM [--output CARPETA_NUEVA]
Valida el mes cerrado en todos los perfiles locales de producción del mismo emisor.
Incluye operaciones nacionales A y B autorizadas, también MiPyME. Rechaza casos no cubiertos.
Sin --output solo informa cantidades. Con --output crea dos TXT privados en moneda original.
Revisá el alcance y conciliá con ARCA y otros sistemas. No presenta ni envía datos.",
        "data"=>"arca data status · arca data backups   Revisá tamaño, espacio usado y copias diarias.",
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
        "tables" => "arca tables vouchers|documents|vat|recipient-vat|currencies|taxes|concepts|options|countries|points|activities
Usa WSFE del perfil activo. recipient-vat usa la clase del perfil.",
        "monotributo" => "arca monotributo categories [A..K | --full]   Tabla local de referencia
arca monotributo current    Consulta en Constancia v2 del emisor activo
arca monotributo simulate services|goods INGRESOS [--rent ARS] [--area M2] [--energy KWH] [--unit-price ARS]
arca monotributo simulate -    Leer JSON privado por stdin. Estimación local.",
        "fce" => "arca fce threshold CUIT AAAAMMDD    Consulta de obligación y umbral en pesos. Requiere WSFEcred.",
        "verify" => "arca verify ARCHIVO_QR    URL o JSON de QR
arca verify --manual ARCHIVO.json    WSCDC en pesos
Campos de texto: issuer_cuit, issue_date, amount, authorization (CAI|CAE|CAEA), authorization_code.
Números: point_of_sale, voucher_type, voucher_number. Si corresponde, document_type y document_number juntos.",
        "health" | "taxpayer" | "activities" | "points" | "rates" => {
            "arca health [--all | SERVICIO]    Estado de WSFE o de los cinco servicios en paralelo.
Servicios: wsfev1, wsfexv1, wsfecred, wscdc, ws_sr_constancia_inscripcion.
arca points list · arca activities list · arca rates DOL [AAAAMMDD]
arca taxpayer lookup CUIT|self · arca verify ARCHIVO_QR
health usa homologación sin perfil. Para consultar producción indicá arca --profile Negocio health --all."
        }
        "completions" => "arca completions bash|zsh|fish    Escribe el completado en stdout.
arca completions install bash|zsh|fish DIRECTORIO    Crea un archivo sin editar tu configuración.",
        "restore" | "backup" => {
            "arca backup ARCHIVO · arca restore ARCHIVO
Usá una carpeta vacía al restaurar. Revisá el estado en ARCA antes de reanudar."
        }
        "ui" => {
            "arca ui    Abrir el asistente. También podés ejecutar arca sin argumentos.
Inicio    F Facturas y recibos · T Exportación y MiPyME · O Lotes · C Comprobantes
Revisión  G Enviar y guardar PDF · P Vista previa · J Guardar JSON
Enter     Ver opciones o acciones · F1 Ayuda · Esc Volver · Ctrl+C Salir
ARCA_CONSOLE=plain usa texto por líneas. NO_COLOR desactiva el color.
ARCA_MOTION=off desactiva las animaciones."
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
    if data.is_empty() {
        return;
    };
    let w = if io::stdout().is_terminal() {
        crossterm::terminal::size().map_or(88, |s| s.0 as usize)
    } else {
        180
    };
    let mut keys = data
        .iter()
        .filter_map(Value::as_object)
        .flat_map(|row| row.keys().map(String::as_str))
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let order = [
        "id",
        "class",
        "service",
        "operation",
        "alias",
        "name",
        "doc",
        "vat",
        "address",
        "email",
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
        // A two-digit code should not consume the same space as a name.
        // Share the space unused by short fields among the longer ones.
        let mut widths: Vec<_> = keys
            .iter()
            .map(|key| {
                data.iter()
                    .map(|row| text(&row[key]).width())
                    .max()
                    .unwrap_or(0)
                    .max(key.width())
                    + 1
            })
            .collect();
        let mut available = w.saturating_sub(2);
        let mut indexes: Vec<_> = (0..keys.len()).collect();
        indexes.sort_unstable_by_key(|&i| widths[i]);
        for (n, i) in indexes.into_iter().enumerate() {
            widths[i] = widths[i].min(available / (keys.len() - n));
            available -= widths[i];
        }
        for (key, width) in keys.iter().zip(&widths) {
            out.push_str(&fit(&key.to_uppercase(), width - 1));
            out.push(' ')
        }
        out.push('\n');
        for entry in data {
            for (key, width) in keys.iter().zip(&widths) {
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
    if value["guide"].is_string() {
        return line(GUIDE);
    }
    let title = value["title"].as_str().unwrap_or("arca");
    let mut out = if io::stdout().is_terminal()
        && std::env::var_os("NO_COLOR").is_none()
        && std::env::var("TERM").as_deref() != Ok("dumb")
    {
        format!("\x1b[1;36m{}\x1b[0m\n", clean(title))
    } else {
        format!("{}\n", clean(title))
    };
    if value["environment"] == "production" {
        out.push_str("  PRODUCCIÓN · Ambiente fiscal real\n");
    }
    if let Some(map) = value.as_object() {
        for (key, v) in map {
            if !matches!(
                key.as_str(),
                "title" | "message" | "rows" | "invoice" | "invoices" | "next_numbers"
            ) && !v.is_null()
            {
                out.push_str(&format!("  {key:20} {}\n", text(v)));
            }
        }
    }
    if value["state"] == "draft" && (value["invoice"].is_object() || value["invoices"].is_array()) {
        out.push_str("  Datos completos del borrador\n");
        out.push_str(
            &serde_json::to_string_pretty(value.get("invoices").unwrap_or(&value["invoice"]))
                .map_err(|_| home::IO)?,
        );
        out.push('\n');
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
