//! All rows are validated before starting. Remote writes are sequential and
//! journaled individually. There is no rollback and no implicit resend.
use super::{Entry, Home, Intent, Result, Value, check_sample, identifier, issue, journal, json};

pub(super) fn remote(
    home: &mut Home,
    entries: Vec<Entry>,
    rows: Vec<Value>,
    flags: &[&str],
) -> Result<Value> {
    let p = home.profile()?;
    let production = p.remote_environment()? == arca_rs::Environment::Production;
    let invoices = entries.iter().map(|e| &e.invoice).collect::<Vec<_>>();
    let batch_id = format!(
        "LOTE-{}-{}",
        entries.len(),
        journal::confirmation(p, &("batch-id", &invoices))?
    );
    let token = journal::confirmation(p, &("review-batch", &invoices))?;
    if flags.is_empty() {
        let mut preview = json!({"title":"Lote · Revisá cada comprobante","state":"draft","profile":p.alias,
            "issuer":p.issuer,"id":batch_id,"rows":rows,"invoices":invoices,"saved":false,"submitted":false,
            "message":"El envío es secuencial. Una operación autorizada no se revierte si otra falla. Revisá todas las filas antes de confirmar."});
        if production {
            preview["confirmation"] = token.into()
        }
        return Ok(preview);
    }
    let valid = if production {
        flags == ["--submit", "--confirm", &batch_id, "--approve", &token]
    } else {
        flags == ["--submit", "--confirm", &batch_id]
    };
    if !valid {
        return Err("La confirmación no coincide con este lote y perfil. Revisá invoice batch ARCHIVO y arca help invoice. No se envió.".into());
    }

    // Reject known conflicts before the first write. Include every item in
    // the approval digest, even where the result is already in the journal.
    let mut export_id = None;
    for e in &entries {
        let req = &e.invoice;
        let id = identifier(p, req);
        check_sample(p, req)?;
        journal::previous(p, &id, req, Intent::Submit)?;
        journal::clear(&home.state.profiles, p, req.voucher_type)?;
        if let Some(info) = &req.export {
            if export_id.is_some_and(|last: i64| last.checked_add(1) != Some(info.id)) {
                return Err("Los identificadores WSFEX deben ser consecutivos en el lote.".into());
            }
            export_id = Some(info.id);
        }
    }

    let mut session = None;
    process(&batch_id, entries, rows, |e| {
        let p = home.profile()?;
        let id = identifier(p, &e.invoice);
        let approval = journal::confirmation(p, &e.invoice)?;
        let mut args = vec!["--submit", "--confirm", &id];
        if production {
            args.extend(["--approve", &approval]);
        }
        issue(home, e, &args, &mut session)
    })
}

fn process<T>(
    batch_id: &str,
    entries: Vec<T>,
    mut rows: Vec<Value>,
    mut send: impl FnMut(T) -> Result<Value>,
) -> Result<Value> {
    let mut sent = 0;
    let mut completed = 0;
    let mut stop = None;
    for row in &mut rows {
        row["state"] = "not_attempted".into()
    }
    for (e, row) in entries.into_iter().zip(&mut rows) {
        let id = row["id"].as_str().ok_or(super::BAD)?.to_owned();
        match send(e) {
            Ok(v) => {
                row["state"] = v["state"].clone();
                row["submitted"] = v["submitted"].clone();
                if v["submitted"] == true {
                    sent += 1
                }
                if !matches!(v["state"].as_str(), Some("approved" | "observed")) {
                    stop = Some(format!(
                        "Lote detenido en {id}. Consultá invoice get antes de continuar."
                    ));
                    break;
                }
                completed += 1;
            }
            Err(message) => {
                if completed == 0 {
                    return Err(message);
                }
                row["state"] = "check_journal".into();
                stop = Some(format!(
                    "Se detuvo el lote en {id}. {message} Verificá el registro antes de continuar."
                ));
                break;
            }
        }
    }
    Ok(
        json!({"title":"Resultado del lote","id":batch_id,"rows":rows,
        "state":if stop.is_some(){"stopped"}else{"completed"},"completed":completed,
        "submitted":sent>0,"submitted_count":sent,"message":stop}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rows() -> Vec<Value> {
        (1..=4).map(|i| json!({"id":format!("ID-{i}")})).collect()
    }

    #[test]
    fn preserve_approvals_and_stop_on_the_first_uncertain_or_unsuccessful_result() {
        for state in ["rejected", "pending", "conflict", "unexpected", "error"] {
            let mut calls = Vec::new();
            let result = process("LOTE", vec![1, 2, 3, 4], rows(), |id| {
                calls.push(id);
                match id {
                    1 => Ok(json!({"state":"approved","submitted":false})),
                    2 => Ok(json!({"state":"observed","submitted":true})),
                    _ if state == "error" => Err("Se interrumpió el envío.".into()),
                    _ => Ok(json!({"state":state,"submitted":true})),
                }
            })
            .unwrap();
            assert_eq!(calls, [1, 2, 3]);
            assert_eq!(result["state"], "stopped");
            assert_eq!(result["completed"], 2);
            assert_eq!(
                result["submitted_count"],
                if state == "error" { 1 } else { 2 }
            );
            assert_eq!(result["rows"][3]["state"], "not_attempted");
        }
    }

    #[test]
    fn completed_replay_sends_nothing() {
        let result = process("LOTE", vec![1, 2, 3, 4], rows(), |_| {
            Ok(json!({"state":"approved","submitted":false}))
        })
        .unwrap();
        assert_eq!(result["state"], "completed");
        assert_eq!(result["completed"], 4);
        assert_eq!(result["submitted"], false);
    }
}
