//! All rows are validated before starting. Remote writes are sequential and
//! journaled individually. There is no rollback and no implicit resend.
use super::{
    BAD, BTreeMap, Connection, Entry, Home, Input, Intent, MAX_BATCH, Request, Result, Value,
    allocate, check_sample, identifier, issue_ready, journal, json, mark_direct, prepare, summary,
};

pub(super) fn run(home: &mut Home, input: Input<'_, Vec<Request>>) -> Result<Value> {
    let requests = input.data;
    let flags = input.flags.as_slice();
    if requests.is_empty() || requests.len() > MAX_BATCH {
        return Err("El lote admite entre 1 y 100 comprobantes.".into());
    }
    let p = home.profile()?;
    if flags.contains(&"--pdf") || flags.contains(&"--paper") {
        return Err("Para imprimir un lote usá invoice pdf ID --output ARCHIVO por cada comprobante guardado. No se envió.".into());
    }
    let direct = Intent::direct(home, flags)?;
    if direct == Some(Intent::Correct) {
        return Err(
            "Corregí cada rechazo con invoice create antes de continuar con el lote.".into(),
        );
    }
    let mut expected = BTreeMap::new();
    let mut export_id = None;
    let mut entries = Vec::with_capacity(requests.len());
    let mut rows = Vec::with_capacity(requests.len());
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
        if let Some(info) = &r.export {
            if export_id.is_some_and(|last: i64| last.checked_add(1) != Some(info.id)) {
                return Err(format!(
                    "Fila {} · Los identificadores WSFEX deben ser consecutivos en el lote.",
                    i + 1
                ));
            }
            export_id = Some(info.id);
        }
        let e = prepare(p, r).map_err(|s| format!("Fila {} · {s}", i + 1))?;
        rows.push(summary(&identifier(p, &e.invoice), &e));
        entries.push(e);
    }
    let production = !p.sandbox() && p.remote_environment()? == arca_rs::Environment::Production;
    let invoices = entries.iter().map(|e| &e.invoice).collect::<Vec<_>>();
    let batch_id = format!(
        "LOTE-{}-{}",
        entries.len(),
        journal::confirmation(p, &("batch-id", &invoices))?
    );
    let token = if production && direct.is_none() {
        Some(journal::confirmation(p, &("review-batch", &invoices))?)
    } else {
        None
    };
    if flags.is_empty() {
        let mut preview = json!({"title":"Lote · Revisá cada comprobante","state":"draft","profile":p.alias,
            "environment":p.environment,"issuer":p.issuer,"id":batch_id,"rows":rows,"invoices":invoices,"saved":false,"submitted":false,
            "message":"El envío es secuencial. Una operación autorizada no se revierte si otra falla. Revisá todas las filas antes de confirmar."});
        if let Some(token) = token {
            preview["confirmation"] = token.into()
        } else if p.sandbox() {
            preview["message"] = "Simulación local. Revisá las filas antes de guardar.".into();
        }
        return Ok(preview);
    }
    let mut result = if p.sandbox() {
        if flags != ["--confirm"] && direct.is_none() {
            return Err("En sandbox usá --confirm. No se envían datos.".into());
        }
        for (mut e, row) in entries.into_iter().zip(&mut rows) {
            e.state = "simulated".into();
            row["state"] = "simulated".into();
            allocate(home.profile_mut()?, e)?;
        }
        home.commit("invoice.batch", "simulated")?;
        json!({"title":"Lote validado","id":batch_id,"state":"simulated","rows":rows,
          "completed":rows.len(),"submitted_count":0,"submitted":false,"saved":true})
    } else {
        let valid = if direct.is_some() {
            true
        } else if let Some(token) = token {
            flags == ["--submit", "--confirm", &batch_id, "--approve", &token]
        } else {
            flags == ["--submit", "--confirm", &batch_id]
        };
        if !valid {
            return Err("La confirmación no coincide con este lote y perfil. Revisá invoice batch ARCHIVO y arca help invoice. No se envió.".into());
        }

        let mut connection = Connection {
            session: None,
            password: input.password,
        };
        remote(
            home,
            &batch_id,
            entries,
            rows,
            direct.is_some(),
            &mut connection,
        )?
    };
    if direct.is_some() {
        mark_direct(&mut result, home.profile()?);
    }
    Ok(result)
}

fn remote(
    home: &mut Home,
    batch_id: &str,
    entries: Vec<Entry>,
    rows: Vec<Value>,
    direct: bool,
    connection: &mut Connection,
) -> Result<Value> {
    let p = home.profile()?;
    // Reject known conflicts before the first write. Include every item in
    // the approval digest, even where the result is already in the journal.
    for e in &entries {
        let req = &e.invoice;
        let id = identifier(p, req);
        check_sample(p, req, direct)?;
        journal::previous(p, &id, req, Intent::Submit)?;
        journal::clear(&home.state.profiles, p, req.voucher_type)?;
    }

    process(batch_id, entries, rows, |e| {
        issue_ready(home, e, Intent::Submit, direct, connection)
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
                for key in [
                    "authorization",
                    "recovery",
                    "reused",
                    "message",
                    "journal_saved",
                ] {
                    if let Some(value) = v.get(key) {
                        row[key] = value.clone();
                    }
                }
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
            let mut result = process("LOTE", vec![1, 2, 3, 4], rows(), |id| {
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
            assert_eq!(crate::app::status(&result), std::process::ExitCode::from(3));
            result["mode"] = "direct".into();
            let code = if state == "rejected" { 3 } else { 4 };
            assert_eq!(
                crate::app::status(&result),
                std::process::ExitCode::from(code)
            );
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
