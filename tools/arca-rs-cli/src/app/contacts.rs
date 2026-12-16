//! A contact's local alias is independent of the printed customer name.
//! Only identified recipients can be matched across journal entries.
use super::{Home, Options, Profile, Result, USAGE, Value, home::Entry, invoice, json, label};
use crate::billing::{self, CUSTOMER_TEXT_LIMIT, State};
use arca_rs::{Cuit, invoice::Buyer};

const MISSING: &str = "No existe ese cliente. Revisá arca contacts list.";
const BAD_DOCUMENT: &str = "Revisá el tipo, el número y la condición de IVA. CUIL, CDI y DNI requieren IVA 5. Sin identificar usá 99, número 0 e IVA 5.";
const IDENTIFIED: &str = "Esta operación requiere un receptor identificado.";
const BAD_EXPORT: &str =
    "Revisá el destino WSFEX (1 a 999), ID impositivo (50 bytes), nombre (200) y domicilio (300).";
const DOMESTIC: &str =
    "Cliente del exterior. Usá contacts update-export o invoice apply-customer para una factura E.";
const EXTERIOR: &str =
    "Se requiere un cliente del exterior. Usá contacts add-export para registrarlo.";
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
        [
            op @ ("add-export" | "update-export"),
            alias,
            destination,
            tax_id,
            rest @ ..,
        ] => {
            let mut options = Options::new(rest, &["--name", "--address"], &[])?;
            let row = export_row(
                alias,
                destination.parse().map_err(|_| BAD_EXPORT)?,
                tax_id,
                options.take("--name").ok_or("Indicá --name NOMBRE.")?,
                options
                    .take("--address")
                    .ok_or("Indicá --address DOMICILIO.")?,
            )?;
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

// The same digits can identify different documents. The destination also
// scopes a WSFEX tax ID, which is text and can contain leading zeroes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Identity<'a> {
    Domestic {
        kind: u16,
        number: i64,
    },
    Export {
        destination: i16,
        customer_id: &'a str,
    },
}

fn identity(row: &Value) -> Result<Identity<'_>> {
    if let Some(export) = row.get("export") {
        if ["doc", "document_type", "vat"]
            .iter()
            .any(|key| row.get(*key).is_some())
        {
            return Err(BAD_EXPORT.into());
        }
        let destination = export["destination"]
            .as_i64()
            .and_then(|n| i16::try_from(n).ok())
            .filter(|n| (1..=999).contains(n))
            .ok_or(BAD_EXPORT)?;
        let customer_id = export["customer_id"]
            .as_str()
            .filter(|id| billing::text(id, 50) && id.trim() == *id)
            .ok_or(BAD_EXPORT)?;
        return Ok(Identity::Export {
            destination,
            customer_id,
        });
    }
    let doc = row["doc"].as_str().ok_or(BAD_DOCUMENT)?;
    if !doc.bytes().all(|b| b.is_ascii_digit()) || (doc.starts_with('0') && doc != "0") {
        return Err(BAD_DOCUMENT.into());
    }
    // Only older profiles and new entries without an explicit type need inference.
    let code = match row.get("document_type") {
        Some(value) => value.as_u64().ok_or(BAD_DOCUMENT)?,
        None if doc == "0" => 99,
        None if doc.len() == 11 => 80,
        None => 96,
    };
    let buyer = match code {
        80 => Buyer::cuit(&doc.parse::<Cuit>().map_err(|_| BAD_DOCUMENT)?),
        86 => Buyer::cuil(doc),
        87 => Buyer::cdi(doc),
        96 => Buyer::dni(doc.parse().map_err(|_| BAD_DOCUMENT)?),
        99 if doc == "0" => Ok(Buyer::unidentified()),
        _ => return Err(BAD_DOCUMENT.into()),
    }
    .map_err(|_| BAD_DOCUMENT)?;
    Ok(Identity::Domestic {
        kind: buyer.document_type().try_into().map_err(|_| BAD_DOCUMENT)?,
        number: buyer.document_number(),
    })
}

pub(super) fn domestic(row: &Value) -> Result<(u16, i64)> {
    let Identity::Domestic { kind, number } = identity(row)? else {
        return Err(DOMESTIC.into());
    };
    match (kind, row["vat"].as_u64()) {
        (80, Some(1 | 4..=10 | 13 | 15 | 16)) | (_, Some(5)) => Ok((kind, number)),
        _ => Err(BAD_DOCUMENT.into()),
    }
}

fn export_row(
    alias: &str,
    destination: i16,
    customer_id: &str,
    name: &str,
    address: &str,
) -> Result<Value> {
    Ok(json!({
        "alias": label(alias, ALIAS_LIMIT)?,
        "name": printed(name)?,
        "address": export_address(address)?,
        "export": { "destination": destination, "customer_id": customer_id }
    }))
}

fn export_address(address: &str) -> Result<String> {
    if !billing::text(address, 300) {
        return Err(BAD_EXPORT.into());
    }
    label(address, 300)
}

pub(super) fn apply_export(
    profile: &Profile,
    alias: &str,
    req: &mut billing::Request,
) -> Result<()> {
    let row = get(profile, alias)?;
    let Identity::Export {
        destination,
        customer_id,
    } = identity(row)?
    else {
        return Err(EXTERIOR.into());
    };
    let info = req.export.as_mut().ok_or(BAD_EXPORT)?;
    req.customer_name = printed(row["name"].as_str().ok_or(BAD_EXPORT)?)?;
    info.address = export_address(row["address"].as_str().ok_or(BAD_EXPORT)?)?;
    info.destination = destination;
    customer_id.clone_into(&mut info.customer_id);
    Ok(())
}

fn save(home: &mut Home, row: Value, action: &str) -> Result<Value> {
    let alias = row["alias"].as_str().ok_or(MISSING)?;
    let key = identity(&row)?;
    let contacts = &mut home.profile_mut()?.contacts;
    match (action, contacts.get(alias)) {
        ("update" | "update-export", None) => return Err(MISSING.into()),
        ("update", Some(old)) if old.get("export").is_some() => return Err(DOMESTIC.into()),
        ("update-export", Some(old)) if old.get("export").is_none() => return Err(EXTERIOR.into()),
        ("update" | "update-export", _) | (_, None) => {}
        (_, Some(_)) => {
            return Err(
                "El alias ya existe. Usá contacts update o update-export para editarlo.".into(),
            );
        }
    }
    if !matches!(key, Identity::Domestic { kind: 99, .. }) {
        for (other, candidate) in contacts.iter() {
            if other != alias && identity(candidate)? == key {
                return Err(
                    "Ya hay un cliente con ese documento. Buscalo con arca contacts search.".into(),
                );
            }
        }
    }
    contacts.insert(alias.to_owned(), row.clone());
    home.commit("contacts", action)?;
    Ok(json!({"title":"Clientes","message":"Guardado.","rows":[row]}))
}

fn details(row: &mut Value, previous: Option<&Value>, args: &[&str]) -> Result<()> {
    let mut options = Options::new(
        args,
        &[
            "--document-type",
            "--name",
            "--address",
            "--email",
            "--payment-terms",
            "--note",
        ],
        &[
            "--clear-name",
            "--clear-address",
            "--clear-email",
            "--clear-payment-terms",
            "--clear-note",
        ],
    )?;
    if let Some(code) = options.take("--document-type") {
        row["document_type"] = code.parse::<u16>().map_err(|_| BAD_DOCUMENT)?.into();
    } else if let Some(code) = previous.and_then(|old| old.get("document_type")) {
        row["document_type"] = code.clone();
    }
    row["document_type"] = domestic(row)?.0.into();
    for (field, set, clear) in [
        ("name", "--name", "--clear-name"),
        ("address", "--address", "--clear-address"),
        ("email", "--email", "--clear-email"),
        ("payment_terms", "--payment-terms", "--clear-payment-terms"),
        ("note", "--note", "--clear-note"),
    ] {
        let value = options.take(set);
        if options.flag(clear) {
            if previous.is_none() || value.is_some() {
                return Err("Usá --clear-* solo al editar y sin asignar el mismo campo.".into());
            }
            continue;
        }
        if let Some(value) = value.or_else(|| previous?[field].as_str()) {
            row[field] = match field {
                "email" => email(value)?,
                "name" | "address" => printed(value)?,
                _ => value.to_owned(),
            }
            .into();
        }
    }
    billing::PrintDetails {
        payment_terms: row["payment_terms"].as_str().map(str::to_owned),
        note: row["note"].as_str().map(str::to_owned),
        ..Default::default()
    }
    .validate()
    .map_err(str::to_owned)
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
            }) || row["export"]["customer_id"]
                .as_str()
                .is_some_and(|id| id.to_lowercase().contains(&query))
                || row["export"]["destination"]
                    .as_i64()
                    .is_some_and(|code| code.to_string() == query)
                || (!digits.is_empty()
                    && row["doc"].as_str().is_some_and(|doc| doc.contains(&digits)))
        })
        .collect::<Vec<_>>();
    Ok(json!({"title":"Clientes","count":rows.len(),"rows":rows}))
}

fn history(profile: &Profile, alias: &str) -> Result<Value> {
    let key = identity(get(profile, alias)?)?;
    if matches!(key, Identity::Domestic { kind: 99, .. }) {
        return Err(IDENTIFIED.into());
    }
    let mut omitted = 0_usize;
    let mut entries = profile
        .invoices
        .iter()
        .filter(|(_, entry)| {
            let req = &entry.invoice;
            req.point_of_sale == profile.point_of_sale
                && match key {
                    Identity::Domestic { kind, number } => {
                        req.export.is_none()
                            && req.document_type == kind
                            && req.document_number == number
                    }
                    Identity::Export {
                        destination,
                        customer_id,
                    } => req.export.as_ref().is_some_and(|info| {
                        info.destination == destination && info.customer_id == customer_id
                    }),
                }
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
    if let Some(info) = &req.export {
        return export_row(
            alias,
            info.destination,
            &info.customer_id,
            &req.customer_name,
            &info.address,
        );
    }
    if req.document_type == 99 {
        return Err(IDENTIFIED.into());
    }
    let mut row = json!({
        "alias":label(alias, ALIAS_LIMIT)?,
        "doc":req.document_number.to_string(),
        "document_type":req.document_type,
        "vat":req.vat_status,
        "name":printed(&req.customer_name)?
    });
    domestic(&row)?;
    if let Some(address) = req
        .print
        .as_ref()
        .and_then(|p| p.customer_address.as_deref())
    {
        row["address"] = printed(address)?.into();
    }
    Ok(row)
}
