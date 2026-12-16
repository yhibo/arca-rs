//! One journal entry per environment, issuer, point, type and number.
//! Persist a pending entry before dispatch. Nothing retries a write.
mod batch;
mod catalog;
mod input;
mod journal;
mod queries;
#[cfg(test)]
mod tests;
use super::{
    Options, Result, Value,
    home::{self, Entry, Home, Profile},
    json, network,
};
use crate::{
    app::printing::Size,
    billing::{self, Request},
};
pub use catalog::{example, types};
use input::Input;
#[cfg(test)]
use input::input_source;
use journal::Intent;
pub use journal::Record;
use std::{collections::BTreeMap, path::Path};
use zeroize::Zeroizing;

pub const EXAMPLE_ISSUER: i64 = 30_000_000_007;
const EXAMPLE_BUYER: i64 = 20_000_000_001;
const EXAMPLE_DNI: i64 = 12_345_678;
const EXAMPLE_CBU: &str = "0000001700000000000017";
const BAD: &str = "Revisá el JSON de entrada. Generá un ejemplo con arca invoice example C.";
const MISSING: &str = "No hay un comprobante local con ese ID. Usá invoice list o invoice lookup ID para consultar ARCA.";
const RESERVED: &str = "El número ya está reservado. Consultá el original con invoice get o invoice reconcile. No se reenvió.";
const MAX_BATCH: usize = 100;
const MAX_NUMBER: u32 = 99_999_999;
pub fn identifier(p: &Profile, r: &Request) -> String {
    let base = format!("{:04}-{:08}", r.point_of_sale, r.number);
    if p.kind() == r.voucher_type {
        base
    } else {
        format!("{:03}-{base}", r.voucher_type)
    }
}
fn parse_id(p: &Profile, id: &str) -> Result<(u32, u16, u32)> {
    let fields = id.split('-').collect::<Vec<_>>();
    let bad = "Usá PUNTO-NÚMERO o TIPO-PUNTO-NÚMERO con dígitos decimales.";
    if fields
        .iter()
        .any(|x| x.is_empty() || !x.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(bad.into());
    }
    let (point, kind, number) = match fields.as_slice() {
        [a, b] => (*a, p.kind(), *b),
        [v, a, b] => (*a, v.parse::<u16>().map_err(|_| bad)?, *b),
        _ => return Err(bad.into()),
    };
    let point = point.parse().map_err(|_| bad)?;
    let number = number.parse().map_err(|_| bad)?;
    if point != p.point_of_sale || !(1..=MAX_NUMBER).contains(&number) {
        return Err("El ID no corresponde a este punto de venta o está fuera de rango.".into());
    }
    Ok((point, kind, number))
}
pub(super) fn entry<'a>(p: &'a Profile, id: &str) -> Result<(&'a str, &'a Entry)> {
    let (point, kind, number) = parse_id(p, id)?;
    p.invoices
        .iter()
        .find(|(_, e)| {
            (
                e.invoice.point_of_sale,
                e.invoice.voucher_type,
                e.invoice.number,
            ) == (point, kind, number)
        })
        .map(|(k, v)| (k.as_str(), v))
        .ok_or_else(|| MISSING.to_string())
}
pub fn summary(id: &str, e: &Entry) -> Value {
    json!({"id":id,"number":e.invoice.number,"voucher_type":e.invoice.voucher_type,"point_of_sale":e.invoice.point_of_sale,"issue_date":e.invoice.issue_date,"customer_name":e.invoice.customer_name,"currency":e.currency,"total":e.total,"state":e.state})
}
fn detail(id: &str, e: &Entry) -> Value {
    let mut result = summary(id, e);
    result["title"] = format!("Comprobante · {id}").into();
    result["invoice"] = json!(e.invoice);
    result["rows"] = json!(e.invoice.lines);
    if let Some(o) = &e.outcome {
        result["authorization"] = json!({"cae":o.cae,"expires":o.expires,"codes":o.codes});
    }
    result
}
pub fn listed(p: &Profile) -> Vec<Value> {
    p.invoices
        .iter()
        .rev()
        .map(|(k, e)| summary(k, e))
        .collect()
}
fn prepare(p: &Profile, mut r: Request) -> Result<Entry> {
    // A supplied print block is a complete snapshot, including an empty one.
    if r.print.is_none() && p.printing.is_some() && p.issuer_name() == r.issuer_name {
        r.print = Some(p.print_details(&r.issuer_name, r.export.is_some()));
    }
    if r.point_of_sale != p.point_of_sale {
        return Err("El punto de venta del JSON difiere del perfil activo.".into());
    }
    let data = if p.sandbox() {
        billing::validate(p.issuer, &r)?
    } else {
        billing::validate_for(p.remote_environment()?, p.issuer, &r)?
    };
    Ok(Entry {
        invoice: r,
        total: data.total,
        currency: data.currency,
        state: "draft".into(),
        outcome: None,
    })
}
fn record(home: &mut Home, id: &str, outcome: billing::Outcome, action: &str) -> Result<Value> {
    let state = match outcome.state {
        billing::State::Approved => "approved",
        billing::State::Observed => "observed",
        billing::State::Rejected => "rejected",
        billing::State::Conflict => "conflict",
        billing::State::Pending => "pending",
    };
    let e = home.profile_mut()?.invoices.get_mut(id).ok_or(MISSING)?;
    e.outcome = Some(outcome);
    e.state = state.into();
    let result = detail(id, e);
    home.commit(action,state).map_err(|_|"No se pudo guardar el resultado. Conservá el original y usá invoice reconcile. Nunca reenvíes automáticamente.")?;
    Ok(result)
}
fn allocate(p: &mut Profile, e: Entry) -> Result<String> {
    let id = identifier(p, &e.invoice);
    if p.invoices.contains_key(&id) {
        return Err(RESERVED.into());
    }
    if p.sandbox() && p.next(e.invoice.voucher_type) != e.invoice.number {
        return Err("Usá el número siguiente de la serie. Consultalo con invoice last.".into());
    }
    p.invoices.insert(id.clone(), e);
    Ok(id)
}
// File-only commands never enter the submission path. Do not export approval
// codes, pending reservations, file bindings or a new instruction to issue.
fn save_preview(p: &Profile, e: Entry, flags: &[&str]) -> Result<Value> {
    let (path, bytes, format, paper) = match flags {
        ["--save-draft", path] => (
            path,
            serde_json::to_vec_pretty(&e.invoice).map_err(|_| BAD)?,
            "json",
            None,
        ),
        ["--preview-pdf", path, rest @ ..] => {
            let mut opts = Options::new(rest, &["--paper"], &[])?;
            let size = Size::select(p, opts.take("--paper"))?;
            (
                path,
                billing::draft(p.issuer, &e.invoice, size.paper())?,
                "pdf",
                Some(size),
            )
        }
        _ => {
            return Err(
                "Elegí --save-draft ARCHIVO o --preview-pdf ARCHIVO sin opciones de emisión."
                    .into(),
            );
        }
    };
    if path.is_empty() || path.starts_with('-') {
        return Err("Indicá una ruta privada nueva para el borrador.".into());
    }
    home::save(Path::new(path), &bytes, false)?;
    Ok(
        json!({"title":"Borrador guardado", "format":format,"paper":paper,"bytes":bytes.len(),
        "state":"draft","submitted":false,"id":identifier(p, &e.invoice),"total":e.total,
        "currency":e.currency,"message":"Sin envío ni reserva de número. El archivo contiene datos privados."}),
    )
}

fn submit(
    home: &mut Home,
    e: Entry,
    flags: &[&str],
    password: Option<Zeroizing<Vec<u8>>>,
) -> Result<Value> {
    let p = home.profile()?;
    if matches!(flags.first(), Some(&"--save-draft" | &"--preview-pdf")) {
        return save_preview(p, e, flags);
    }
    let (action, output) = match flags {
        [action @ .., "--pdf", path, "--paper", paper] => (action, Some((*path, Some(*paper)))),
        [action @ .., "--pdf", path] => (action, Some((*path, None))),
        _ => (flags, None),
    };
    let print = if let Some((path, paper)) = output {
        if action.is_empty() || path.trim().is_empty() || path.starts_with('-') {
            return Err(
                "Usá --pdf ARCHIVO.pdf [--paper a4|58|80] al final de la confirmación.".into(),
            );
        }
        let size = Size::select(p, paper)?;
        match Path::new(path).symlink_metadata() {
            Ok(_) => {
                return Err(
                    "El destino del PDF ya existe. Elegí una ruta nueva. No se envió.".into(),
                );
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err(home::IO.into()),
        }
        Some((path, size))
    } else {
        None
    };
    let id = identifier(p, &e.invoice);
    let direct = Intent::direct(home, action)?;
    let mut connection = Connection {
        session: None,
        password,
    };
    let mut result = issue(home, e, action, direct, &mut connection)?;
    let p = home.profile()?;
    if direct.is_some() {
        mark_direct(&mut result, p);
    }
    if let Some((path, size)) = print {
        save_pdf(p, &mut result, &id, path, size);
    }
    Ok(result)
}

fn mark_direct(result: &mut Value, p: &Profile) {
    result["mode"] = "direct".into();
    result["profile"] = p.alias.clone().into();
    result["environment"] = p.environment.clone().into();
    result["issuer"] = p.issuer.into();
}

fn save_pdf(p: &Profile, result: &mut Value, id: &str, path: &str, size: Size) {
    if matches!(
        result["state"].as_str(),
        Some("approved" | "observed" | "simulated")
    ) {
        // The journal is already durable. A print failure must not turn
        // an authorization into a failed submission.
        let saved = render_pdf(p, id, path, size).is_ok();
        result["pdf_saved"] = saved.into();
        result["paper"] = json!(size);
        if !saved {
            result["message"]=format!("El comprobante {id} se guardó. Falló el PDF. En este perfil usá arca invoice pdf {id} --output otro.pdf sin reenviar.").into();
            result["pdf_recovery"] = json!([
                "arca",
                "--profile",
                p.alias,
                "invoice",
                "pdf",
                id,
                "--output",
                "otro.pdf",
                "--paper",
                size
            ]);
        }
    }
}

struct Connection {
    session: Option<Session>,
    password: Option<Zeroizing<Vec<u8>>>,
}

struct Session {
    client: arca_rs::Client,
    runtime: tokio::runtime::Runtime,
}
fn check_sample(p: &Profile, req: &Request, direct: bool) -> Result<()> {
    if p.environment == "production"
        && (req.issuer_name == "Taller Demo"
            || req.customer_name == "Cliente de prueba"
            || p.issuer == EXAMPLE_ISSUER
            || (direct
                && (matches!(req.document_number, EXAMPLE_BUYER | EXAMPLE_DNI)
                    || req
                        .credit
                        .as_ref()
                        .is_some_and(|info| info.cbu == EXAMPLE_CBU)))
            || req
                .export
                .as_ref()
                .is_some_and(|e| e.customer_id == "FICTICIO"))
    {
        return Err(
            "Hay datos del ejemplo en el comprobante. Sustituilos antes de emitir en producción."
                .into(),
        );
    }
    Ok(())
}

fn issue(
    home: &mut Home,
    e: Entry,
    flags: &[&str],
    direct: Option<Intent>,
    connection: &mut Connection,
) -> Result<Value> {
    let p = home.profile()?;
    let id = identifier(p, &e.invoice);
    if flags.is_empty() {
        let mut value = detail(&id, &e);
        value["submitted"] = false.into();
        value["profile"] = p.alias.clone().into();
        value["issuer"] = p.issuer.into();
        value["message"]= match p.environment.as_str() {
            "sandbox" => "Borrador validado. --confirm registra una simulación local.",
            "production" => {
                value["confirmation"]=journal::confirmation(p,&e.invoice)?.into();
                "PRODUCCIÓN · Revisá emisor, receptor, importe y número. Para emitir, agregá --submit --confirm ID --approve TOKEN usando el ID y la confirmación de este borrador."
            }
            _=>"Borrador validado. Revisá el emisor, el monto y la numeración antes de enviar a homologación."
        }.into();
        return Ok(value);
    }
    let intent = match direct {
        Some(intent) => intent,
        None => Intent::reviewed(p, &id, &e.invoice, flags)?,
    };
    issue_ready(home, e, intent, direct.is_some(), connection)
}

fn issue_ready(
    home: &mut Home,
    mut e: Entry,
    intent: Intent,
    direct: bool,
    connection: &mut Connection,
) -> Result<Value> {
    let p = home.profile()?;
    let id = identifier(p, &e.invoice);
    if let Some(existing) = journal::previous(p, &id, &e.invoice, intent)? {
        return Ok(existing);
    }
    if intent == Intent::Simulate {
        e.state = "simulated".into();
        let mut result = detail(&id, &e);
        result["submitted"] = false.into();
        result["message"] = "Simulación local guardada. Sin validez fiscal.".into();
        allocate(home.profile_mut()?, e)?;
        home.commit("invoice.create", "simulated")?;
        return Ok(result);
    }
    check_sample(p, &e.invoice, direct)?;
    journal::clear(&home.state.profiles, p, e.invoice.voucher_type)?;
    if connection.session.is_none() {
        connection.session = Some(Session {
            client: network::invoice_client(home, connection.password.take())?,
            runtime: network::runtime()?,
        });
    }
    let Session {
        client,
        runtime: rt,
    } = connection.session.as_ref().ok_or(BAD)?;
    let prepared = rt.block_on(billing::prepare(
        client,
        p.issuer,
        &e.invoice,
        &home::today(),
    ))?;
    dispatch_prepared(home, e, intent, || rt.block_on(prepared.submit()))
}

fn dispatch_prepared(
    home: &mut Home,
    e: Entry,
    intent: Intent,
    submit: impl FnOnce() -> billing::Outcome,
) -> Result<Value> {
    let id = identifier(home.profile()?, &e.invoice);
    journal::reserve(home.profile_mut()?, e, intent)?;
    let action = if intent == Intent::Correct {
        "invoice.correct_rejected"
    } else {
        "invoice.reserve"
    };
    home.commit(action, "pending")?;
    let outcome = submit();
    // If recording the response fails the durable reservation still exists.
    // Report uncertainty even when the connection already returned a CAE.
    let mut r = record(home, &id, outcome, "invoice.submit")
        .unwrap_or_else(|_| json!({"id":id, "state":"pending", "journal_saved":false}));
    if matches!(r["state"].as_str(), Some("pending" | "conflict")) {
        let reason = if r["journal_saved"] == false {
            "No se pudo guardar la respuesta"
        } else {
            "Resultado incierto"
        };
        r["message"] = format!(
            "{reason} para {id}. En este perfil usá arca invoice reconcile {id}. No reenvíes."
        )
        .into();
        r["recovery"] = json!([
            "arca",
            "--profile",
            home.profile()?.alias,
            "invoice",
            "reconcile",
            id
        ]);
    }
    r["submitted"] = true.into();
    Ok(r)
}

pub(super) fn shortcut(name: &str) -> Option<&'static str> {
    Some(match name {
        "fa" => "1",
        "nda" => "2",
        "nca" => "3",
        "ra" => "4",
        "fb" => "6",
        "ndb" => "7",
        "ncb" => "8",
        "rb" => "9",
        "fc" => "11",
        "ndc" => "12",
        "ncc" => "13",
        "rc" => "15",
        _ => return None,
    })
}

fn simple(p: &Profile, args: &[&str]) -> Result<Request> {
    let mut o = Options::new(
        args,
        &[
            "--amount",
            "--description",
            "--customer",
            "--template",
            "--vat",
            "--date",
            "--number",
            "--issuer-name",
            "--payment-terms",
            "--customer-address",
            "--note",
            "--kind",
            "--quantity",
            "--original",
            "--original-date",
            "--service-start",
            "--service-end",
            "--due",
            "--name",
            "--document-type",
            "--document",
            "--vat-status",
        ],
        &["--identification-not-required"],
    )?;
    let kind = o
        .take("--kind")
        .map(|s| s.parse::<u16>())
        .transpose()
        .map_err(|_| BAD)?
        .unwrap_or_else(|| p.kind());
    let class = match kind {
        1..=4 => "A",
        6..=9 => "B",
        11..=13 | 15 => "C",
        _ => return Err("Para comprobantes E y FCE usá invoice create ARCHIVO.".into()),
    };
    let mut v = example(class)?;
    v["voucher_type"] = kind.into();
    let qty = o
        .take("--quantity")
        .unwrap_or("1")
        .parse::<u32>()
        .map_err(|_| BAD)?;
    v["lines"][0]["quantity"] = qty.into();
    match (
        o.take("--service-start"),
        o.take("--service-end"),
        o.take("--due"),
    ) {
        (Some(start), Some(end), Some(due)) => {
            v["concept"] = 2.into();
            v["service"] = json!({"start":start,"end":end,"due":due});
        }
        (None, None, None) => {}
        _ => {
            return Err(
                "Los servicios requieren --service-start, --service-end y --due en AAAAMMDD."
                    .into(),
            );
        }
    }
    let note = matches!(kind, 2 | 3 | 7 | 8 | 12 | 13);
    match (note,o.take("--original"),o.take("--original-date")){
        (true,Some(id),Some(issued))=>{
            let (point,typ,number)=parse_id(p,id)?;
            v["originals"]=json!([{"point_of_sale":point,"voucher_type":typ,"number":number,"issue_date":issued}]);
        }
        (false,None,None)=>{},
        _=>return Err("Para notas indicá --original ID --original-date AAAAMMDD. Para otras operaciones omití ambos.".into())
    }
    let template = o
        .take("--template")
        .map(|alias| p.templates.get(alias).ok_or("No existe la plantilla."))
        .transpose()?;
    let amount = o
        .take("--amount")
        .or_else(|| template?.get("amount")?.as_str())
        .ok_or("Indicá --amount o --template.")?;
    let desc = o
        .take("--description")
        .or_else(|| template?.get("concept")?.as_str())
        .ok_or("Indicá --description o --template.")?;
    let issuer = o.take("--issuer-name").unwrap_or_else(|| p.issuer_name());
    v["issuer_name"] = issuer.into();
    let mut print = p.print_details(issuer, false);
    if o.flag("--identification-not-required") {
        v["identification_not_required"] = true.into();
    }
    v["point_of_sale"] = p.point_of_sale.into();
    v["lines"][0]["unit_price"] = amount.into();
    v["lines"][0]["description"] = desc.into();
    if let Some(vat) = o.take("--vat") {
        v["lines"][0]["vat"] = vat.into();
    }
    if let Some(date) = o.take("--date") {
        v["issue_date"] = date.into()
    }
    if let Some(name) = o.take("--name") {
        v["customer_name"] = name.into();
        v["document_number"] = o
            .take("--document")
            .ok_or("Indicá --document.")?
            .parse::<i64>()
            .map_err(|_| BAD)?
            .into();
        v["document_type"] = o
            .take("--document-type")
            .ok_or("Indicá --document-type.")?
            .parse::<u16>()
            .map_err(|_| BAD)?
            .into();
        v["vat_status"] = o
            .take("--vat-status")
            .ok_or("Indicá --vat-status.")?
            .parse::<i32>()
            .map_err(|_| BAD)?
            .into();
    } else if let Some(contact) = o.take("--customer") {
        let row = p.contacts.get(contact).ok_or("Cliente no registrado.")?;
        let (kind, number) = super::contacts::domestic(row)?;
        v["customer_name"] = row["name"].as_str().unwrap_or(contact).into();
        print.customer_address = row["address"].as_str().map(str::to_owned);
        if let Some(terms) = row["payment_terms"].as_str() {
            print.payment_terms = Some(terms.to_owned());
        }
        if let Some(note) = row["note"].as_str() {
            print.note = Some(note.to_owned());
        }
        v["document_number"] = number.into();
        v["document_type"] = kind.into();
        v["vat_status"] = row["vat"].clone();
    } else if class == "C" && kind == 11 && v["service"].is_null() {
        v["customer_name"] = "Consumidor final".into();
        v["document_type"] = 99.into();
        v["document_number"] = 0.into();
        v["vat_status"] = 5.into();
    } else {
        return Err("Indicá un cliente con --customer.".into());
    }
    for (key, field) in [
        ("--customer-address", &mut print.customer_address),
        ("--payment-terms", &mut print.payment_terms),
        ("--note", &mut print.note),
    ] {
        if let Some(s) = o.take(key) {
            *field = Some(s.to_owned());
        }
    }
    if print != billing::PrintDetails::default() {
        v["print"] = json!(print);
    }
    v["number"] = match o.take("--number") {
        Some(n) => n.parse::<u32>().map_err(|_| BAD)?,
        None if p.sandbox() => p.next(kind),
        _ => return Err("Consultá invoice last y especificá --number.".into()),
    }
    .into();
    if !o.empty() {
        return Err("Elegí --customer o --name con el documento y la condición de IVA.".into());
    }
    serde_json::from_value(v).map_err(|_| BAD.into())
}
fn next_number(last: u32) -> Option<u32> {
    last.checked_add(1).filter(|&n| n <= MAX_NUMBER)
}

fn pdf(p: &Profile, id: &str, args: &[&str]) -> Result<Value> {
    let mut opts = Options::new(args, &["--paper", "--output"], &[])?;
    let path = opts.take("--output").ok_or("Elegí --output ARCHIVO.pdf")?;
    let size = Size::select(p, opts.take("--paper"))?;
    render_pdf(p, id, path, size)
}
fn render_pdf(p: &Profile, id: &str, path: &str, size: Size) -> Result<Value> {
    let paper = size.paper();
    let (id, e) = entry(p, id)?;
    let bytes=match (&*e.state,&e.outcome){
        ("simulated",None) if p.sandbox()=>billing::draft(p.issuer,&e.invoice,paper)?,
        ("approved"|"observed",Some(outcome)) if !p.sandbox()=>billing::pdf_for(p.remote_environment()?,p.issuer,&e.invoice,outcome,paper)?,
        _=>return Err("No hay evidencia suficiente para imprimir. Revisá el resultado antes de emitir otra vez.".into())
    };
    home::save(Path::new(path), &bytes, false)?;
    Ok(
        json!({"title":"PDF guardado","id":id,"paper":size,"draft":p.sandbox(),"bytes":bytes.len(),"message":if p.sandbox(){"Borrador sin validez fiscal."}else if p.environment=="production" {"Comprobante de producción. Archivo privado."} else {"Solo homologación. Sin validez fiscal."}}),
    )
}
pub fn run(home: &mut Home, args: &[&str]) -> Result<Value> {
    let p = home.profile()?;
    match args {
        ["apply-customer", alias, input, "--save-draft", output] => {
            let mut req = Input::<Request>::read(p, input, &[], crate::MAX_FILE)?.data;
            if req.voucher_type != 19
                || req.export.is_none()
                || !req.originals.is_empty()
                || req.credit_note.is_some()
                || req.period.is_some()
            {
                return Err(
                    "Usá una factura E nueva (tipo 19), sin referencias a comprobantes anteriores."
                        .into(),
                );
            }
            if p.invoices.contains_key(&identifier(p, &req)) {
                return Err(RESERVED.into());
            }
            super::contacts::apply_export(p, alias, &mut req)?;
            save_preview(p, prepare(p, req)?, &["--save-draft", output])
        }
        ["create", path, flags @ ..] => {
            let req = Input::read(p, path, flags, crate::MAX_FILE)?;
            submit(home, prepare(p, req.data)?, &req.flags, req.password)
        }
        ["create-json", data, flags @ ..] => submit(
            home,
            prepare(p, serde_json::from_str(data).map_err(|_| BAD)?)?,
            flags,
            None,
        ),
        ["new", opts @ ..] => {
            let end = opts
                .iter()
                .position(|s| {
                    matches!(
                        *s,
                        "--confirm"
                            | "--submit"
                            | "--issue"
                            | "--correct-rejected"
                            | "--save-draft"
                            | "--preview-pdf"
                    )
                })
                .unwrap_or(opts.len());
            let req = simple(p, &opts[..end])?;
            submit(home, prepare(p, req)?, &opts[end..], None)
        }
        ["batch", path, flags @ ..] => {
            let input = Input::read(p, path, flags, crate::MAX_BATCH)?;
            batch::run(home, input)
        }
        ["batch-json", data, flags @ ..] => {
            let requests = serde_json::from_str(data).map_err(|_| BAD)?;
            batch::run(
                home,
                Input {
                    data: requests,
                    flags: flags.to_vec(),
                    password: None,
                },
            )
        }
        ["list"] => Ok(json!({"title":"Comprobantes","rows":listed(p)})),
        ["get", id] => {
            let (id, e) = entry(p, id)?;
            let mut result = detail(id, e);
            let attempts = journal::history(p, id);
            if !attempts.is_empty() {
                result["rejected_attempts"] = Value::Array(attempts);
            }
            Ok(result)
        }
        ["lookup" | "recent", ..] => queries::run(home, args),
        ["last"] | ["last", _] => {
            let kind = match args.get(1) {
                Some(k) => k.parse().map_err(|_| BAD)?,
                None => p.kind(),
            };
            billing::series(p.point_of_sale, kind)?;
            let (n, export_id) = if p.sandbox() {
                let last = billing::export_kind(kind).then(|| {
                    p.invoices
                        .values()
                        .filter_map(|entry| entry.invoice.export.as_ref().map(|info| info.id))
                        .max()
                        .unwrap_or(0)
                });
                (p.next(kind) - 1, last)
            } else {
                let client = network::client(home)?;
                let rt = network::runtime()?;
                let n = rt.block_on(billing::last(&client, p.point_of_sale, kind))?;
                let id = if billing::export_kind(kind) {
                    Some(rt.block_on(billing::last_export_id(&client))?)
                } else {
                    None
                };
                (n, id)
            };
            let mut data = json!({"title":"Numeración de la serie","voucher_type":kind,"point_of_sale":p.point_of_sale,"last":n,"next":next_number(n)});
            if let Some(id) = export_id {
                data["last_export_id"] = id.into();
            }
            Ok(data)
        }
        ["pdf", id, options @ ..] => pdf(p, id, options),
        ["reconcile", id] => {
            let (id, e) = entry(p, id)?;
            if !matches!(e.state.as_str(), "pending" | "conflict") {
                return Err("Solo se concilian comprobantes pendientes o con conflicto.".into());
            }
            let id = id.to_owned();
            let c = network::client(home)?;
            let outcome =
                network::runtime()?.block_on(billing::consult(&c, p.issuer, &e.invoice))?;
            record(home, &id, outcome, "invoice.reconcile")
        }
        _ => Err("Usá arca invoice --help para ver las operaciones disponibles.".into()),
    }
}
