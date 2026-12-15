//! A contact's local alias is independent of the printed customer name.
//! Only identified recipients can be matched across journal entries.
use super::{Home, Options, Profile, Result, USAGE, Value, home::Entry, invoice, json, label};
use crate::billing::{self, CUSTOMER_TEXT_LIMIT, State};
use arca_rs::{Cuit, invoice::Buyer};

const MISSING: &str = "No existe ese cliente. Revisá arca contacts list.";
const BAD_DOCUMENT: &str =
    "Revisá CUIT o DNI y condición de IVA. Para consumidor final sin identificar usá 0 y 5.";
const IDENTIFIED: &str = "Esta operación requiere un receptor identificado con CUIT o DNI.";
const UNCONFIRMED: &str =
    "Elegí un comprobante autorizado o una simulación guardada en este perfil.";
const ALIAS_LIMIT: usize = 64;
const EMAIL_LIMIT: usize = 254;

pub(super) fn run(home: &mut Home, args: &[&str]) -> Result<Value> {
    let profile = home.profile()?;
    match args {
        ["list"] => {
            Ok(json!({"title":"Clientes","rows":profile.contacts.values().collect::<Vec<_>>()}))
        }
        ["get", alias] => Ok(get(profile, alias)?.clone()),
        ["search", query] => search(profile, query),
        ["history", alias] => history(profile, alias),
        ["from-invoice", alias, id] => {
            let row = from_invoice(profile, alias, id)?;
            save(home, row, "from-invoice")
        }
        [op @ ("add" | "update"), alias, doc, vat, rest @ ..] => {
            let mut row = json!({
                "alias":label(alias, ALIAS_LIMIT)?,
                "doc":doc,
                "vat":vat.parse::<u16>().map_err(|_| "Indicá el código de condición IVA.")?
            });
            let previous = if *op == "update" {
                Some(get(profile, alias)?)
            } else {
                None
            };
            details(&mut row, previous, rest)?;
            save(home, row, op)
        }
        ["remove", alias, "--confirm"] => {
            home.profile_mut()?.contacts.remove(*alias).ok_or(MISSING)?;
            home.commit("contacts", "removed")?;
            Ok(
                json!({"title":"Clientes","message":"Cliente eliminado. Se conserva el historial de comprobantes."}),
            )
        }
        _ => Err(USAGE.into()),
    }
}

fn get<'a>(profile: &'a Profile, alias: &str) -> Result<&'a Value> {
    profile.contacts.get(alias).ok_or_else(|| MISSING.into())
}

/// A stored number must survive the numeric WSFE representation unchanged.
pub(super) fn document_type(doc: &str) -> Option<u16> {
    if doc.starts_with('0') || !doc.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let buyer = match doc.parse::<Cuit>() {
        Ok(cuit) => Buyer::cuit(&cuit).ok()?,
        Err(_) => Buyer::dni(doc.parse().ok()?).ok()?,
    };
    buyer.document_type().try_into().ok()
}

fn save(home: &mut Home, row: Value, action: &str) -> Result<Value> {
    let alias = row["alias"].as_str().ok_or(MISSING)?;
    let doc = row["doc"].as_str().ok_or(BAD_DOCUMENT)?;
    let vat = row["vat"].as_u64().ok_or(BAD_DOCUMENT)?;
    if !matches!(vat, 1 | 4..=10 | 13 | 15 | 16)
        || !(doc == "0" && vat == 5 || document_type(doc).is_some())
    {
        return Err(BAD_DOCUMENT.into());
    }
    let contacts = &mut home.profile_mut()?.contacts;
    if action != "update" && contacts.contains_key(alias) {
        return Err("El alias ya existe. Usá contacts update para editarlo.".into());
    }
    if doc != "0"
        && contacts
            .iter()
            .any(|(key, value)| key != alias && value["doc"] == doc)
    {
        return Err(
            "Ya hay un cliente con ese documento. Buscalo con arca contacts search.".into(),
        );
    }
    contacts.insert(alias.to_owned(), row.clone());
    home.commit("contacts", action)?;
    Ok(json!({"title":"Clientes","message":"Guardado.","rows":[row]}))
}

fn details(row: &mut Value, previous: Option<&Value>, args: &[&str]) -> Result<()> {
    let mut options = Options::new(
        args,
        &["--name", "--address", "--email"],
        &["--clear-name", "--clear-address", "--clear-email"],
    )?;
    for (field, set, clear) in [
        ("name", "--name", "--clear-name"),
        ("address", "--address", "--clear-address"),
        ("email", "--email", "--clear-email"),
    ] {
        let value = options.take(set);
        if options.flag(clear) {
            if previous.is_none() || value.is_some() {
                return Err("Usá --clear-* solo al editar y sin asignar el mismo campo.".into());
            }
            continue;
        }
        if let Some(value) = value.or_else(|| previous?[field].as_str()) {
            row[field] = if field == "email" {
                email(value)?
            } else {
                printed(value)?
            }
            .into();
        }
    }
    Ok(())
}

fn printed(value: &str) -> Result<String> {
    if !billing::text(value, CUSTOMER_TEXT_LIMIT) {
        return Err(format!(
            "Revisá el nombre y el domicilio. Usá texto latino de hasta {CUSTOMER_TEXT_LIMIT} bytes por campo."
        ));
    }
    label(value, CUSTOMER_TEXT_LIMIT)
}

// Basic input checks for a local note. No DNS lookups or mail delivery.
fn email(value: &str) -> Result<String> {
    let email = label(value, EMAIL_LIMIT)?;
    if value.len() > EMAIL_LIMIT
        || value.chars().any(char::is_whitespace)
        || !value.split_once('@').is_some_and(|(user, host)| {
            !user.is_empty()
                && !host.contains('@')
                && host.contains('.')
                && host.split('.').all(|part| !part.is_empty())
        })
    {
        return Err("Revisá el correo del cliente. Usá una sola dirección.".into());
    }
    Ok(email)
}

fn search(profile: &Profile, query: &str) -> Result<Value> {
    let query = label(query, EMAIL_LIMIT)?.to_lowercase();
    let digits = query.replace(['.', '-', ' '], "");
    let rows = profile
        .contacts
        .values()
        .filter(|row| {
            ["alias", "name", "address", "email"].iter().any(|key| {
                row[*key]
                    .as_str()
                    .is_some_and(|value| value.to_lowercase().contains(&query))
            }) || (!digits.is_empty()
                && row["doc"].as_str().is_some_and(|doc| doc.contains(&digits)))
        })
        .collect::<Vec<_>>();
    Ok(json!({"title":"Clientes","count":rows.len(),"rows":rows}))
}

fn history(profile: &Profile, alias: &str) -> Result<Value> {
    let doc = get(profile, alias)?["doc"].as_str().ok_or(IDENTIFIED)?;
    let kind = document_type(doc).ok_or(IDENTIFIED)?;
    let number = doc.parse::<i64>().map_err(|_| IDENTIFIED)?;
    let mut omitted = 0_usize;
    let mut entries = profile
        .invoices
        .iter()
        .filter(|(_, entry)| {
            let req = &entry.invoice;
            req.point_of_sale == profile.point_of_sale
                && req.document_type == kind
                && req.document_number == number
        })
        .filter(|(_, entry)| {
            if confirmed(profile, entry).is_err() {
                omitted += 1;
                return false;
            }
            true
        })
        .collect::<Vec<_>>();
    entries.sort_unstable_by_key(|(id, entry)| std::cmp::Reverse((&entry.invoice.issue_date, *id)));
    let rows = entries
        .into_iter()
        .map(|(id, entry)| invoice::summary(id, entry))
        .collect::<Vec<_>>();
    let mut result = json!({"title":"Historial local del cliente","count":rows.len(),"omitted":omitted,"rows":rows});
    if omitted != 0 {
        result["message"] = "Hay comprobantes sin confirmación verificable. Revisá arca invoice list antes de continuar.".into();
    }
    Ok(result)
}

fn confirmed(profile: &Profile, entry: &Entry) -> Result<()> {
    match (profile.sandbox(), entry.state.as_str(), &entry.outcome) {
        (true, "simulated", None) => {}
        (false, state, Some(outcome))
            if matches!(
                (state, outcome.state),
                ("approved", State::Approved) | ("observed", State::Observed)
            ) =>
        {
            outcome.verify(
                profile.remote_environment()?,
                profile.issuer,
                &entry.invoice,
            )?;
        }
        _ => return Err(UNCONFIRMED.into()),
    }
    Ok(())
}

fn from_invoice(profile: &Profile, alias: &str, id: &str) -> Result<Value> {
    let (_, entry) = invoice::entry(profile, id)?;
    confirmed(profile, entry)?;
    let req = &entry.invoice;
    let doc = req.document_number.to_string();
    // Never silently turn a CUIL, CDI or foreign document into a CUIT.
    if document_type(&doc) != Some(req.document_type) {
        return Err(IDENTIFIED.into());
    }
    let mut row = json!({
        "alias":label(alias, ALIAS_LIMIT)?,
        "doc":doc,
        "vat":req.vat_status,
        "name":printed(&req.customer_name)?
    });
    if let Some(address) = req
        .print
        .as_ref()
        .and_then(|p| p.customer_address.as_deref())
    {
        row["address"] = printed(address)?.into();
    }
    Ok(row)
}
