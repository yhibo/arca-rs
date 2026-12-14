//! MiPyME goods notes. The registry decides which transition is possible.
//! A declared annulment is a request, never evidence of registry status.
use super::*;
use arca_rs::services::wsfecred as registry;
use arca_rs_invoicing::specialized::credit::Plan;

const ANNULMENT_ID: &str = "22";
const MAX_NOTE_AGE: i64 = 5;

fn original(req: &Request) -> Result<&Original> {
    let [r] = req.originals.as_slice() else {
        return Err(BAD_ORIGINAL);
    };
    let class = match req.voucher_type {
        202 | 203 => 201,
        207 | 208 => 206,
        212 | 213 => 211,
        _ => return Err(BAD_CREDIT),
    };
    if r.voucher_type != class {
        return Err(BAD_ORIGINAL);
    }
    Ok(r)
}

// Construct the expected lookup shape without manufacturing a registry
// response. Dispatch always uses the independently prepared SDK plan.
pub(super) fn expected(
    req: &Request,
    note: &CreditNote,
    today: &str,
    body: &mut fe::FeCaeRequest,
) -> Result<()> {
    let source = original(req)?;
    if req.document_type != 80
        || !matches!(req.vat_status, 1 | 4 | 6)
        || req.concept != 1
        || !(0..=MAX_NOTE_AGE).contains(&(date(today)? - date(&req.issue_date)?).whole_days())
        || note.annulment && !matches!(req.voucher_type, 203 | 208 | 213)
    {
        return Err(BAD_CREDIT);
    }
    let [Nillable::Value(row)] = body
        .fe_det_req
        .as_mut()
        .ok_or(INVALID)?
        .fe_cae_det_request
        .as_mut_slice()
    else {
        return Err(INVALID);
    };
    let [Nillable::Value(reference)] = row
        .cbtes_asoc
        .as_mut()
        .ok_or(BAD_ORIGINAL)?
        .cbte_asoc
        .as_mut_slice()
    else {
        return Err(BAD_ORIGINAL);
    };
    reference.tipo = source.voucher_type.into();
    row.opcionales = Some(fe::ArrayOfOpcional {
        opcional: vec![
            fe::Opcional {
                id: Some(ANNULMENT_ID.into()),
                valor: Some(if note.annulment { "S" } else { "N" }.into()),
            }
            .into(),
        ],
    });
    Ok(())
}

fn account_key(scope: &Scope, req: &Request) -> Result<registry::IdComprobanteType> {
    let r = original(req)?;
    Ok(registry::IdComprobanteType {
        cuit_emisor: scope.issuer.as_str().parse().map_err(|_| BAD_CREDIT)?,
        cod_tipo_cmp: i16::try_from(r.voucher_type).map_err(|_| BAD_ORIGINAL)?,
        pto_vta: key(r.point_of_sale, r.voucher_type, r.number)?,
        nro_cmp: r.number.into(),
    })
}

// Check that the WSFE CAE and registry account describe the same original.
// The account recovery and note APIs independently check the participants,
// dates, invoice class, acceptance window, amount limits and current status.
fn corroborate(
    req: &Request,
    bill: &registry::ComprobanteType,
    reply: &fe::FeCompConsultarResponse,
) -> Result<()> {
    let source = original(req)?;
    let row = reply
        .fe_comp_consultar_result
        .as_ref()
        .filter(|r| r.errors.as_ref().is_none_or(|e| e.err.is_empty()))
        .and_then(|r| r.result_get.as_ref())
        .ok_or(BAD_ORIGINAL)?;
    if row.resultado.as_deref() != Some("A")
        || row.emision_tipo.as_deref() != Some("CAE")
        || bill.tipo_cod_auto != "E"
        || !response::valid_cae(
            row.cod_autorizacion.as_deref(),
            row.cbte_fch.as_deref(),
            row.fch_vto.as_deref(),
        )
        || row
            .cod_autorizacion
            .as_deref()
            .and_then(|s| s.parse::<i64>().ok())
            != Some(bill.cod_autorizacion)
        || row.cbte_fch.as_deref() != Some(source.issue_date.as_str())
        || row.cbte_tipo != i32::from(bill.cod_tipo_cmp)
        || row.pto_vta != bill.ptovta
        || row.cbte_desde != bill.nro_cmp
        || row.cbte_hasta != bill.nro_cmp
        || row.doc_tipo != 80
        || row.doc_nro != bill.cuit_receptor
        || row.doc_nro != req.document_number
        || row.mon_id.as_deref() != Some("PES")
        || response::amount(&row.imp_total)
            .zip(response::amount(&bill.importe_total.clone().into()))
            .is_none_or(|(a, b)| a != b)
    {
        return Err(BAD_ORIGINAL);
    }
    Ok(())
}

fn confirmed(
    scope: &Scope,
    req: &Request,
    on: &str,
    query: &Plan<'_, registry::ConsultarCtaCte>,
    reply: &registry::ConsultarCtaCteResponse,
    original: &fe::FeCompConsultarResponse,
) -> Result<fe::FeCaeSolicitar> {
    let account = query.recover(reply).map_err(|_| BAD_CREDIT)?;
    corroborate(req, &account.detail().factura, original)?;
    with_draft(scope, req, |draft| {
        let plan = account.note(&draft, req.number).map_err(|_| BAD_CREDIT)?;
        Ok(plan.request(scope, on).map_err(|_| BAD_CREDIT)?.clone())
    })
}

pub(super) async fn preflight(
    client: &Client,
    scope: &Scope,
    req: &Request,
    today: &str,
) -> Result<fe::FeCaeSolicitar> {
    let source = original(req)?;
    let on = date(today)?.to_string();
    let evidence = Evidence::new(scope, Role::Issuer, &on, Instant::now(), PREFLIGHT_LIFETIME)
        .map_err(|_| BAD_CREDIT)?;
    let plan = evidence
        .account(&account_key(scope, req)?)
        .map_err(|_| BAD_CREDIT)?;
    let approved = query(
        client,
        source.point_of_sale,
        source.voucher_type,
        source.number,
    )
    .await?;
    let reply = client
        .execute(plan.request(scope, &on).map_err(|_| BAD_CREDIT)?)
        .await
        .map_err(|_| BAD_CREDIT)?;
    confirmed(scope, req, &on, &plan, &reply, &approved)
}

#[cfg(test)]
mod tests;
