//! Validate the requested transition before any network activity. The caller
//! holds the workspace lock from this check through reservation and dispatch.
use super::{
    BAD, BTreeMap, Entry, Profile, RESERVED, Request, Result, Value, allocate, billing, detail,
    home, identifier, json,
};
use serde::{Deserialize, Serialize};

const CORRECTION: &str = "Solo se puede corregir un rechazo explícito con el mismo ID y datos fiscales distintos. Conservá el intento anterior.";
const REJECTED: &str = "El intento fue rechazado. Corregí el archivo y agregá --correct-rejected antes de --submit --confirm ID o --issue AMBIENTE.";
const PENDING_EXPORT: &str = "Hay una operación E pendiente o en conflicto para este emisor. Conciliá el intento en su perfil antes de usar otro ID de WSFEX.";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub id: String,
    pub previous: Entry,
    pub archived_at: i64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Intent {
    Simulate,
    Submit,
    Correct,
}

// A short, reproducible confirmation for human review. It is not an
// authentication secret. Hash the parsed request, including printed fields.
pub(super) fn confirmation(p: &Profile, req: &impl Serialize) -> Result<String> {
    use sha2::{Digest, Sha256};
    let bytes = zeroize::Zeroizing::new(
        serde_json::to_vec(&(
            "arca-cli/approve/v1",
            &p.environment,
            &p.alias,
            p.issuer,
            &p.class,
            p.point_of_sale,
            req,
        ))
        .map_err(|_| BAD)?,
    );
    let digest = Sha256::digest(bytes.as_slice());
    let mut token = String::with_capacity(12);
    use std::fmt::Write;
    for byte in &digest[..6] {
        write!(token, "{byte:02X}").expect("writing to a String");
    }
    Ok(token)
}

impl Intent {
    // Unattended issuance has its own closed grammar. Never guess the
    // environment from an active profile or accept mixed approval methods.
    pub(super) fn direct(home: &home::Home, flags: &[&str]) -> Result<Option<Self>> {
        let (environment, correction) = match flags {
            ["--issue", env] => (*env, false),
            ["--correct-rejected", "--issue", env] => (*env, true),
            rest if rest.contains(&"--issue") => {
                return Err("Usá --issue AMBIENTE sin --submit, --confirm ni --approve.".into());
            }
            _ => return Ok(None),
        };
        if !home.explicitly_selected() {
            return Err(
                "La emisión directa requiere arca --profile NOMBRE antes del comando.".into(),
            );
        }
        let profile = home.profile()?;
        if environment != profile.environment {
            return Err(
                "El ambiente de --issue no coincide con el perfil indicado. No se envió.".into(),
            );
        }
        match (environment, correction) {
            ("sandbox", false) => Ok(Some(Self::Simulate)),
            ("production" | "homologation", false) => Ok(Some(Self::Submit)),
            ("production" | "homologation", true) => Ok(Some(Self::Correct)),
            _ => Err("Ambiente o corrección no admitida para --issue.".into()),
        }
    }

    pub(super) fn reviewed(
        profile: &Profile,
        id: &str,
        req: &Request,
        flags: &[&str],
    ) -> Result<Self> {
        if profile.environment != "production" {
            return Self::parse(profile, id, flags);
        }
        let (intent, token) = match flags {
            ["--submit", "--confirm", key, "--approve", token] if *key == id => {
                (Self::Submit, *token)
            }
            [
                "--correct-rejected",
                "--submit",
                "--confirm",
                key,
                "--approve",
                token,
            ] if *key == id => (Self::Correct, *token),
            _ => {
                return Err(format!(
                    "PRODUCCIÓN · Revisá el borrador y usá --submit --confirm {id} --approve TOKEN. No se envió."
                ));
            }
        };
        if confirmation(profile, req)? != token {
            return Err("La confirmación no corresponde al perfil y al borrador actual. Volvé a revisar el comprobante. No se envió.".into());
        }
        Ok(intent)
    }
    pub(super) fn parse(profile: &Profile, id: &str, flags: &[&str]) -> Result<Self> {
        match profile.environment.as_str() {
            "sandbox" if flags == ["--confirm"] => Ok(Self::Simulate),
            "sandbox" => Err(
                "Para confirmar la simulación local usá --confirm. Nunca se envían datos.".into(),
            ),
            "homologation" if flags == ["--submit", "--confirm", id] => Ok(Self::Submit),
            "homologation" if flags == ["--correct-rejected", "--submit", "--confirm", id] => {
                Ok(Self::Correct)
            }
            "homologation" => Err(format!(
                "Para enviar a homologación usá --submit --confirm {id}. Comprobá primero el perfil activo."
            )),
            _ => Err("Ambiente no permitido.".into()),
        }
    }
}

fn canonical_decimal(input: &str) -> String {
    let (whole, fraction) = input.split_once('.').unwrap_or((input, ""));
    let whole = whole.trim_start_matches('0');
    let whole = if whole.is_empty() { "0" } else { whole };
    let fraction = fraction.trim_end_matches('0');
    if fraction.is_empty() {
        whole.to_owned()
    } else {
        format!("{whole}.{fraction}")
    }
}

// WSFE receives totals grouped by tax treatment. Editing local labels, adding
// trailing zeroes or splitting a line cannot turn a replay into a correction.
fn fiscal_fields(req: &Request) -> Result<Value> {
    let mut data = serde_json::to_value(req).map_err(|_| BAD)?;
    let map = data.as_object_mut().ok_or(BAD)?;
    map.remove("issuer_name");
    map.remove("print");
    map.remove("identification_not_required");
    for key in ["foreign", "export"] {
        if let Some(Value::Object(info)) = map.get_mut(key) {
            info.remove("closures");
            if let Some(Value::String(rate)) = info.get_mut("rate") {
                *rate = canonical_decimal(rate);
            }
            if key == "export" && info.get("export_type").is_some_and(|v| v == 2) {
                info.remove("export_type");
            }
        }
    }
    if req.export.is_some() {
        if let Some(Value::Array(lines)) = map.get_mut("lines") {
            for line in lines {
                if let Some(Value::String(price)) = line.get_mut("unit_price") {
                    *price = canonical_decimal(price);
                }
            }
        }
    } else {
        map.remove("customer_name");
        let mut totals = BTreeMap::<&str, u64>::new();
        for row in &req.lines {
            let amount = row
                .unit_price
                .parse::<arca_rs_invoicing::Amount>()
                .and_then(|v| v.times(row.quantity))
                .map_err(|_| BAD)?;
            let sum = totals.entry(row.vat.as_str()).or_default();
            *sum = sum.checked_add(amount.cents()).ok_or(BAD)?;
        }
        map.insert("lines".into(), json!(totals));
        if let Some(Value::Array(originals)) = map.get_mut("originals") {
            originals.sort_by_cached_key(Value::to_string);
        }
    }
    Ok(data)
}

fn correction(profile: &Profile, id: &str, request: &Request) -> Result<()> {
    if profile.remote_environment().is_err()
        || request.point_of_sale != profile.point_of_sale
        || identifier(profile, request) != id
    {
        return Err(CORRECTION.into());
    }
    let previous = profile.invoices.get(id).ok_or(CORRECTION)?;
    let candidate = fiscal_fields(request)?;
    let archived = profile
        .rejected_attempts
        .iter()
        .filter(|record| record.id == id)
        .map(|r| &r.previous);
    for rejected in std::iter::once(previous).chain(archived) {
        if rejected.state != "rejected"
            || rejected.outcome.as_ref().is_none_or(|o| {
                o.state != billing::State::Rejected || o.cae.is_some() || o.expires.is_some()
            })
            || identifier(profile, &rejected.invoice) != id
            || candidate == fiscal_fields(&rejected.invoice)?
        {
            return Err(CORRECTION.into());
        }
    }
    Ok(())
}

pub(super) fn previous(
    profile: &Profile,
    id: &str,
    request: &Request,
    intent: Intent,
) -> Result<Option<Value>> {
    if intent == Intent::Correct {
        correction(profile, id, request)?;
        return Ok(None);
    }
    let Some(entry) = profile.invoices.get(id) else {
        return Ok(None);
    };
    if entry.state == "rejected" {
        return Err(REJECTED.into());
    }
    if matches!(
        (intent, entry.state.as_str()),
        (Intent::Simulate, "simulated") | (Intent::Submit, "approved" | "observed")
    ) && serde_json::to_value(request).map_err(|_| BAD)?
        == serde_json::to_value(&entry.invoice).map_err(|_| BAD)?
    {
        if intent == Intent::Submit {
            let outcome = entry.outcome.as_ref().ok_or(RESERVED)?;
            if !matches!(
                (entry.state.as_str(), outcome.state),
                ("approved", billing::State::Approved) | ("observed", billing::State::Observed)
            ) {
                return Err(RESERVED.into());
            }
            outcome.verify(profile.remote_environment()?, profile.issuer, request)?;
        }
        let mut result = detail(id, entry);
        result["reused"] = true.into();
        result["submitted"] = false.into();
        return Ok(Some(result));
    }
    Err(RESERVED.into())
}

pub(super) fn clear(
    profiles: &BTreeMap<String, Profile>,
    profile: &Profile,
    kind: u16,
) -> Result<()> {
    for scope in profiles
        .values()
        .filter(|p| p.environment == profile.environment && p.issuer == profile.issuer)
    {
        if scope.point_of_sale == profile.point_of_sale && scope.alias != profile.alias {
            return Err(
                "Hay perfiles duplicados para este emisor, ambiente y punto. Revisá el respaldo."
                    .into(),
            );
        }
        if scope.point_of_sale != profile.point_of_sale && !billing::export_kind(kind) {
            continue;
        }
        if scope.invoices.values().any(|e| {
            (e.invoice.voucher_type == kind
                || billing::export_kind(kind) && billing::export_kind(e.invoice.voucher_type))
                && matches!(e.state.as_str(), "pending" | "conflict")
        }) {
            return Err(if billing::export_kind(kind) {
                PENDING_EXPORT
            } else {
                RESERVED
            }
            .into());
        }
    }
    Ok(())
}

pub(super) fn reserve(profile: &mut Profile, mut entry: Entry, intent: Intent) -> Result<()> {
    entry.state = "pending".into();
    if intent == Intent::Correct {
        let id = identifier(profile, &entry.invoice);
        correction(profile, &id, &entry.invoice)?;
        let target = profile.invoices.get_mut(&id).ok_or(CORRECTION)?;
        let previous = std::mem::replace(target, entry);
        profile.rejected_attempts.push(Record {
            id,
            previous,
            archived_at: home::now().unix_timestamp(),
        });
        Ok(())
    } else if intent == Intent::Submit {
        allocate(profile, entry).map(drop)
    } else {
        Err(RESERVED.into())
    }
}

pub(super) fn history(profile: &Profile, id: &str) -> Vec<Value> {
    profile
        .rejected_attempts
        .iter()
        .filter(|record| record.id == id)
        .map(|record| {
            json!({
                "archived_at":record.archived_at,
                "state":record.previous.state,
                "codes":record.previous.outcome.as_ref().map(|o|&o.codes),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commercial_details_change_the_approval_but_not_the_fiscal_request() {
        let profile = Profile {
            environment: "production".into(),
            ..Profile::default()
        };
        for kind in ["C", "E", "FCE"] {
            let mut req: Request =
                serde_json::from_value(super::super::example(kind).unwrap()).unwrap();
            let original = fiscal_fields(&req).unwrap();
            let reviewed = confirmation(&profile, &req).unwrap();
            req.print = Some(billing::PrintDetails {
                note: Some("Entrega en local".into()),
                ..Default::default()
            });
            assert_eq!(fiscal_fields(&req).unwrap(), original);
            assert_ne!(confirmation(&profile, &req).unwrap(), reviewed);
        }
    }

    #[test]
    fn reformatting_a_rate_is_not_a_fiscal_correction() {
        assert_eq!(canonical_decimal("0001.00"), "1");
        assert_eq!(canonical_decimal("000.012300"), "0.0123");
        let mut req: Request =
            serde_json::from_value(super::super::example("B-foreign").unwrap()).unwrap();
        let original = fiscal_fields(&req).unwrap();
        let info = req.foreign.as_mut().unwrap();
        info.rate = "01000.1234560".into();
        info.closures.push("20261012".into());
        assert_eq!(original, fiscal_fields(&req).unwrap());
        req.foreign.as_mut().unwrap().rate = "1000.123457".into();
        assert_ne!(original, fiscal_fields(&req).unwrap());
    }
}
