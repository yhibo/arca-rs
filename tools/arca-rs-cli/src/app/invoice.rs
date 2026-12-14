//! One journal entry per environment, issuer, point, type and number.
//! Persist a pending entry before dispatch. Nothing retries a write.
mod journal;
#[cfg(test)]
mod tests;
use super::{
    Options, Result, Value,
    home::{self, Entry, Home, Profile},
    json, network,
};
use crate::{
    Paper,
    billing::{self, Request},
};
use journal::Intent;
pub use journal::Record;
use std::{collections::BTreeMap, path::Path};
use time::{Duration, macros::format_description};

pub const EXAMPLE_ISSUER: i64 = 30_000_000_007;
const EXAMPLE_BUYER: i64 = 20_000_000_001;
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
fn entry<'a>(p: &'a Profile, id: &str) -> Result<(&'a str, &'a Entry)> {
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
pub fn example(kind: &str) -> Result<Value> {
    let (typ, doc, num, vat, rate) = match kind {
        "C" | "c" => (11, 96, 12_345_678, 5, "class_c"),
        "B" | "b" => (6, 96, 12_345_678, 5, "21"),
        "A" | "a" => (1, 80, EXAMPLE_BUYER, 1, "21"),
        "FCE" | "fce" | "201" => (201, 80, EXAMPLE_BUYER, 1, "21"),
        "206" => (206, 80, EXAMPLE_BUYER, 4, "21"),
        "211" => (211, 80, EXAMPLE_BUYER, 1, "class_c"),
        "E" | "e" | "19" => (19, 0, 0, 0, "export"),
        _ => {
            let (code, source) = match kind {
                "20" => (20, "19"),
                "21" => (21, "19"),
                "202" => (202, "201"),
                "203" => (203, "201"),
                "207" => (207, "206"),
                "208" => (208, "206"),
                "212" => (212, "211"),
                "213" => (213, "211"),
                _ => return Err("Elegí A, B, C, E, FCE o el código de una nota E o MiPyME.".into()),
            };
            let mut note = example(source)?;
            note["voucher_type"] = json!(code);
            let source_type = source.parse::<u16>().map_err(|_| BAD)?;
            let issue_date = note["issue_date"].clone();
            note["originals"] = json!([{
                "voucher_type":source_type, "point_of_sale":1,
                "number":1, "issue_date":issue_date,
            }]);
            if billing::export_kind(code) {
                note["export"]["id"] = 2.into();
                note["export"]
                    .as_object_mut()
                    .ok_or(BAD)?
                    .remove("payment_date");
            } else {
                note.as_object_mut().ok_or(BAD)?.remove("credit");
                note["credit_note"] = json!({"annulment":false});
            }
            return Ok(note);
        }
    };
    let date = home::today();
    let due = (home::now() + Duration::days(30))
        .format(format_description!("[year][month][day]"))
        .map_err(|_| BAD)?;
    let mut data = json!({"voucher_type":typ,"point_of_sale":1,"number":1,"issue_date":date,"issuer_name":"Taller Demo","customer_name":"Cliente de prueba","document_type":doc,"document_number":num,"vat_status":vat,"lines":[{"description":"Muestra","quantity":1,"unit_price":"100.00","vat":rate}]});
    if matches!(typ, 201 | 206 | 211) {
        data["credit"] = json!({"due":due,"cbu":"0000001700000000000017","channel":"ADC","owner_verified":true,"no_delivery_notes":true});
    }
    if typ == 19 {
        data["concept"] = 2.into();
        data["export"] = json!({"id":1,"destination":212,"language":1,"customer_id":"FICTICIO","address":"Simulada","payment":"Transferencia","payment_date":due,"currency":"DOL","rate":"1000.00","unit":7});
    }
    Ok(data)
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
fn prepare(p: &Profile, r: Request) -> Result<Entry> {
    if r.point_of_sale != p.point_of_sale {
        return Err("El punto de venta del JSON difiere del perfil activo.".into());
    }
    let data = billing::validate(p.issuer, &r)?;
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
fn submit(home: &mut Home, mut e: Entry, flags: &[&str]) -> Result<Value> {
    let p = home.profile()?;
    let id = identifier(p, &e.invoice);
    if flags.is_empty() {
        let mut value = detail(&id, &e);
        value["submitted"] = false.into();
        value["message"]=if p.sandbox(){"Borrador validado. --confirm registra una simulación local."}else{"Borrador validado. Revisá el emisor, el monto y la numeración antes de enviar a homologación."}.into();
        return Ok(value);
    }
    let intent = Intent::parse(p, &id, flags)?;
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
    journal::clear(&home.state.profiles, p, e.invoice.voucher_type)?;
    let c = network::client(home)?;
    let rt = network::runtime()?;
    let prepared = rt.block_on(billing::prepare(&c, p.issuer, &e.invoice, &home::today()))?;
    journal::reserve(home.profile_mut()?, e, intent)?;
    let action = if intent == Intent::Correct {
        "invoice.correct_rejected"
    } else {
        "invoice.reserve"
    };
    home.commit(action, "pending")?;
    let outcome = rt.block_on(prepared.submit());
    let mut r = record(home, &id, outcome, "invoice.submit")?;
    r["submitted"] = true.into();
    Ok(r)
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
        ],
        &[],
    )?;
    let mut v = example(&p.class)?;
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
    v["issuer_name"] = p.alias.clone().into();
    v["point_of_sale"] = p.point_of_sale.into();
    v["lines"][0]["unit_price"] = amount.into();
    v["lines"][0]["description"] = desc.into();
    if let Some(vat) = o.take("--vat") {
        v["lines"][0]["vat"] = vat.into();
    }
    if let Some(date) = o.take("--date") {
        v["issue_date"] = date.into()
    }
    if let Some(contact) = o.take("--customer") {
        let row = p.contacts.get(contact).ok_or("Cliente no registrado.")?;
        let doc = row["doc"].as_str().ok_or(BAD)?;
        v["customer_name"] = contact.into();
        v["document_number"] = doc.parse::<i64>().map_err(|_| BAD)?.into();
        v["document_type"] = if doc == "0" {
            99
        } else if doc.len() == 11 {
            80
        } else {
            96
        }
        .into();
        v["vat_status"] = row["vat"].clone();
    } else if p.class == "C" {
        v["customer_name"] = "Consumidor final".into();
        v["document_type"] = 99.into();
        v["document_number"] = 0.into();
        v["vat_status"] = 5.into();
    } else {
        return Err("Indicá un cliente con --customer.".into());
    }
    v["number"] = match o.take("--number") {
        Some(n) => n.parse::<u32>().map_err(|_| BAD)?,
        None if p.sandbox() => p.next(p.kind()),
        _ => return Err("Consultá invoice last y especificá --number.".into()),
    }
    .into();
    serde_json::from_value(v).map_err(|_| BAD.into())
}
fn input_source(p: &Profile, path: &str, flags: &[&str]) -> Result<()> {
    if path == "-"
        && flags.contains(&"--submit")
        && p.environment == "homologation"
        && p.login.as_ref().is_some_and(|files| files.encrypted)
    {
        return Err("Con clave cifrada usá invoice create ARCHIVO. Reservá la entrada estándar para la contraseña.".into());
    }
    Ok(())
}

fn next_number(last: u32) -> Option<u32> {
    last.checked_add(1).filter(|&n| n <= MAX_NUMBER)
}

fn parse_file(path: &str) -> Result<Request> {
    let bytes = if path == "-" {
        crate::bounded(std::io::stdin().lock(), crate::MAX_FILE)
            .map_err(|_| BAD)?
            .to_vec()
    } else {
        home::read(Path::new(path), crate::MAX_FILE)?
    };
    serde_json::from_slice(&bytes).map_err(|_| BAD.into())
}
fn batch(home: &mut Home, path: &str, flags: &[&str]) -> Result<Value> {
    let requests: Vec<Request> =
        serde_json::from_slice(&home::read(Path::new(path), crate::MAX_BATCH)?).map_err(|_| BAD)?;
    if requests.is_empty() || requests.len() > MAX_BATCH {
        return Err("El lote admite entre 1 y 100 comprobantes.".into());
    }
    let p = home.profile()?;
    let mut expected = BTreeMap::new();
    let mut entries = Vec::new();
    let mut rows = Vec::new();
    for (i, r) in requests.into_iter().enumerate() {
        let next = expected.entry(r.voucher_type).or_insert_with(|| {
            if p.sandbox() {
                p.next(r.voucher_type)
            } else {
                r.number
            }
        });
        if r.number != *next {
            return Err(format!("Numeración no consecutiva en fila {}.", i + 1));
        }
        *next = next.checked_add(1).ok_or(BAD)?;
        let e = prepare(p, r).map_err(|s| format!("Fila {} · {s}", i + 1))?;
        rows.push(summary(&identifier(p, &e.invoice), &e));
        entries.push(e);
    }
    if !flags.is_empty() {
        if !p.sandbox() || flags != ["--confirm"] {
            return Err("Los lotes solo se confirman en sandbox. En homologación revisá cada envío por separado.".into());
        }
        for (e, row) in entries.into_iter().zip(&mut rows) {
            let mut e = e;
            e.state = "simulated".into();
            row["state"] = "simulated".into();
            allocate(home.profile_mut()?, e)?;
        }
        home.commit("invoice.batch", "simulated")?;
    }
    Ok(json!({"title":"Lote validado","rows":rows,"submitted":false,"saved":!flags.is_empty()}))
}
fn pdf(p: &Profile, id: &str, args: &[&str]) -> Result<Value> {
    let mut opts = Options::new(args, &["--paper", "--output"], &[])?;
    let path = opts.take("--output").ok_or("Elegí --output ARCHIVO.pdf")?;
    let paper = match opts.take("--paper").unwrap_or("a4") {
        "a4" => Paper::A4,
        "58" => Paper::Roll58,
        "80" => Paper::Roll80,
        _ => return Err("Usá --paper a4, 58 u 80.".into()),
    };
    let (id, e) = entry(p, id)?;
    let bytes=match (&*e.state,&e.outcome){
        ("simulated",None) if p.sandbox()=>billing::draft(p.issuer,&e.invoice,paper)?,
        ("approved"|"observed",Some(outcome)) if !p.sandbox()=>billing::pdf(p.issuer,&e.invoice,outcome,paper)?,
        _=>return Err("No hay evidencia suficiente para imprimir. Revisá el resultado antes de emitir otra vez.".into())
    };
    home::save(Path::new(path), &bytes, false)?;
    Ok(
        json!({"title":"PDF guardado","id":id,"draft":p.sandbox(),"bytes":bytes.len(),"message":if p.sandbox(){"Borrador sin validez fiscal."}else{"Solo homologación. Sin validez fiscal."}}),
    )
}
pub fn run(home: &mut Home, args: &[&str]) -> Result<Value> {
    let p = home.profile()?;
    match args {
        ["create", path, flags @ ..] => {
            input_source(p, path, flags)?;
            submit(home, prepare(p, parse_file(path)?)?, flags)
        }
        ["create-json", data, flags @ ..] => submit(
            home,
            prepare(p, serde_json::from_str(data).map_err(|_| BAD)?)?,
            flags,
        ),
        ["new", opts @ ..] => {
            let end = opts
                .iter()
                .position(|s| matches!(*s, "--confirm" | "--submit" | "--correct-rejected"))
                .unwrap_or(opts.len());
            let req = simple(p, &opts[..end])?;
            submit(home, prepare(p, req)?, &opts[end..])
        }
        ["batch", path, flags @ ..] => batch(home, path, flags),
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
        ["lookup", id] => {
            let (point, kind, n) = parse_id(p, id)?;
            let c = network::client(home)?;
            let r = network::runtime()?.block_on(billing::lookup(&c, p.issuer, point, kind, n))?;
            Ok(r)
        }
        ["last"] | ["last", _] => {
            let kind = match args.get(1) {
                Some(k) => k.parse().map_err(|_| BAD)?,
                None => p.kind(),
            };
            billing::series(p.point_of_sale, kind)?;
            let (n, export_id) = if p.sandbox() {
                (p.next(kind) - 1, None)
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
