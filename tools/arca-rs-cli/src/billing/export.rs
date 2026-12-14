//! E invoices and single-original notes with a foreign tax ID.
//! Offline validation never invents an original or an authorization.
use super::*;
use arca_rs::{FixedDecimal, services::wsfexv1 as ws};
use arca_rs_invoicing::{
    Decision,
    catalog::{Coverage, Snapshot},
    specialized,
};

pub(super) type Plan = specialized::Prepared<ws::FexAuthorize>;
const INVOICE_E: i16 = 19;
const GOODS: i16 = 1;
const SERVICES: i16 = 2;
const OTHER: i16 = 4;
// Upper bound on consecutive FEXCheckPermiso reads in one preflight.
const MAX_PERMITS: usize = 32;
const MAX_REQUEST_ID: i64 = 999_999_999_999_999;
const BAD_EXPORT: &str = "Revisá los datos del comprobante E, el tipo de exportación y el pago.";
const BAD_ORIGINAL: &str =
    "La nota E requiere una factura E autorizada que coincida con la referencia.";
const BAD_ID: &str = "No se pudo confirmar el siguiente identificador de WSFEX.";
const BAD_CATALOG: &str =
    "WSFEX no confirmó los códigos del comprobante en sus catálogos vigentes.";

const BAD_PERMIT: &str =
    "Revisá los permisos de embarque y sus destinos. Solo corresponden a facturas E de bienes.";
const BAD_TERMS: &str =
    "Indicá un Incoterm de tres letras mayúsculas y hasta 20 caracteres de detalle.";

impl Export {
    pub(super) fn kind(&self) -> i16 {
        self.export_type.unwrap_or(SERVICES)
    }
}

fn decimal(text: &str) -> Result<FixedDecimal> {
    text.parse().map_err(|_| BAD_EXPORT)
}

// Notes require the actual original for SDK preparation. Check the same
// 4+6 quote shape and item math locally while that evidence is unavailable.
fn body(scope: &Scope, req: &Request, info: &Export) -> Result<(ws::ClsFexRequest, Amount)> {
    if !matches!(info.kind(), GOODS | SERVICES | OTHER) || i16::from(req.concept) != info.kind() {
        return Err(BAD_EXPORT);
    }
    let goods_invoice = req.voucher_type == 19 && info.kind() == GOODS;
    let (permit_flag, permits) = match (goods_invoice, info.permits.as_deref()) {
        (true, Some([])) => (Some("N".into()), None),
        (true, Some(rows)) if rows.len() <= MAX_PERMITS => (
            Some("S".into()),
            Some(ws::ArrayOfPermiso {
                permiso: rows
                    .iter()
                    .map(|row| {
                        Nillable::Value(ws::Permiso {
                            id_permiso: Some(row.id.clone()),
                            dst_merc: row.destination,
                        })
                    })
                    .collect(),
            }),
        ),
        (false, None) => (None, None),
        _ => return Err(BAD_PERMIT),
    };
    if (goods_invoice && info.incoterms.is_none())
        || info
            .incoterms
            .as_deref()
            .is_some_and(|c| c.len() != 3 || !c.bytes().all(|b| b.is_ascii_uppercase()))
        || info
            .incoterms_description
            .as_deref()
            .is_some_and(|d| info.incoterms.is_none() || !text(d, 20))
    {
        return Err(BAD_TERMS);
    }
    let reference = match (
        req.voucher_type,
        req.originals.as_slice(),
        &info.payment_date,
    ) {
        (19, [], None) if goods_invoice => None,
        (19, [], Some(payment_date)) if date(payment_date)? >= date(&req.issue_date)? => None,
        (20 | 21, [original], None)
            if original.voucher_type == 19
                && date(&original.issue_date)? <= date(&req.issue_date)? =>
        {
            Some(ws::ArrayOfCmpAsoc {
                cmp_asoc: vec![
                    ws::CmpAsoc {
                        cbte_tipo: INVOICE_E,
                        cbte_punto_vta: key(original.point_of_sale, 19, original.number)?,
                        cbte_nro: original.number.into(),
                        cbte_cuit: scope.issuer.as_str().parse().map_err(|_| BAD_ORIGINAL)?,
                    }
                    .into(),
                ],
            })
        }
        _ => return Err(BAD_EXPORT),
    };
    if req.document_type != 0
        || req.document_number != 0
        || req.vat_status != 0
        || req.service.is_some()
        || req.period.is_some()
        || !(1..=MAX_REQUEST_ID).contains(&info.id)
        || !(1..=999).contains(&info.destination)
        || !(1..=3).contains(&info.language)
        || !(1..=98).contains(&info.unit)
        || info.unit == 97
        || info.currency.len() != 3
        || !info
            .currency
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        || !valid_rate(&info.currency, &info.rate)
        || !text(&info.customer_id, 50)
        || !text(&info.address, 300)
        || !text(&info.payment, 50)
    {
        return Err(BAD_EXPORT);
    }
    let total = subtotal(req, "export")?;
    let item = req
        .lines
        .iter()
        .map(|row| {
            let quantity = i64::from(row.quantity).into();
            let price = decimal(&row.unit_price)?;
            let amount =
                specialized::line_total(&quantity, &price, None).map_err(|_| BAD_EXPORT)?;
            if amount != row.amount()? {
                return Err(BAD_EXPORT);
            }
            Ok(Nillable::Value(ws::Item {
                pro_codigo: None,
                pro_ds: Some(row.description.clone()),
                pro_qty: quantity,
                pro_umed: info.unit,
                pro_precio_uni: price,
                pro_bonificacion: 0.into(),
                pro_total_item: decimal(&amount.to_string())?,
            }))
        })
        .collect::<Result<Vec<_>>>()?;
    let body = ws::ClsFexRequest {
        id: info.id,
        fecha_cbte: Some(req.issue_date.clone()),
        cbte_tipo: i16::try_from(req.voucher_type).map_err(|_| BAD_EXPORT)?,
        punto_vta: series(req.point_of_sale, req.voucher_type)?,
        cbte_nro: req.number.into(),
        tipo_expo: info.kind(),
        permiso_existente: permit_flag,
        permisos: permits,
        dst_cmp: info.destination,
        cliente: Some(req.customer_name.clone()),
        cuit_pais_cliente: 0,
        domicilio_cliente: Some(info.address.clone()),
        id_impositivo: Some(info.customer_id.clone()),
        moneda_id: Some(info.currency.clone()),
        moneda_ctz: Some(decimal(&info.rate)?),
        can_mis_mon_ext: None,
        obs_comerciales: None,
        imp_total: decimal(&total.to_string())?,
        obs: None,
        cmps_asoc: reference,
        forma_pago: Some(info.payment.clone()),
        incoterms: info.incoterms.clone(),
        incoterms_ds: info.incoterms_description.clone(),
        idioma_cbte: info.language,
        items: Some(ws::ArrayOfItem { item }),
        opcionales: None,
        fecha_pago: info.payment_date.clone(),
        actividades: None,
    };
    Ok((body, total))
}

pub(super) fn validate(scope: &Scope, req: &Request, info: &Export) -> Result<Amount> {
    let (payload, total) = body(scope, req, info)?;
    if req.voucher_type == 19 {
        specialized::export::prepare(scope, payload, &req.issue_date, None)
            .map_err(|_| BAD_EXPORT)?;
    }
    Ok(total)
}

fn verified_plan(
    scope: &Scope,
    req: &Request,
    payload: ws::ClsFexRequest,
    today: &str,
    original: Option<&ws::ClsFexGetCmpr>,
) -> Result<Plan> {
    let matches_original = match (req.originals.as_slice(), original) {
        ([], None) => req.voucher_type == 19,
        ([source], Some(row)) => {
            row.fecha_cbte.as_deref() == Some(source.issue_date.as_str())
                && row.id != payload.id
                && (1..=MAX_REQUEST_ID).contains(&row.id)
                && response::valid_cae(
                    row.cae.as_deref(),
                    row.fecha_cbte.as_deref(),
                    row.fch_venc_cae.as_deref(),
                )
                && response::amount(&row.imp_total.clone().into())
                    .is_some_and(|value| value.cents() > 0)
        }
        _ => false,
    };
    if !matches_original {
        return Err(BAD_ORIGINAL);
    }
    specialized::export::prepare(scope, payload, today, original).map_err(|_| BAD_EXPORT)
}

pub(super) async fn verified(
    client: &Client,
    scope: &Scope,
    req: &Request,
    info: &Export,
    today: &str,
) -> Result<Plan> {
    let (payload, _) = body(scope, req, info)?;
    let original = if let [reference] = req.originals.as_slice() {
        Some(
            fetch(
                client,
                series(reference.point_of_sale, 19)?,
                19,
                reference.number,
            )
            .await?,
        )
    } else {
        None
    };
    verified_plan(scope, req, payload, today, original.as_ref())
}

#[cfg(test)]
pub(super) fn fixture_plan(
    scope: &Scope,
    req: &Request,
    original: Option<&ws::ClsFexGetCmpr>,
) -> Result<Plan> {
    let (payload, _) = body(scope, req, req.export.as_ref().ok_or(BAD_EXPORT)?)?;
    verified_plan(scope, req, payload, &req.issue_date, original)
}

fn clear(error: Option<&ws::ClsFexErr>) -> bool {
    error.is_none_or(|e| e.err_code == 0)
}

pub(super) async fn last(client: &Client, point: i32, kind: u16) -> Result<u32> {
    let query = ws::FexGetLastCmp {
        auth: ws::ClsFexLastCmp {
            pto_venta: point,
            cbte_tipo: i16::try_from(kind).map_err(|_| BAD_EXPORT)?,
        },
    };
    let result = client
        .execute(&query)
        .await
        .map_err(|_| LAST_ERROR)?
        .fex_get_last_cmp_result
        .filter(|r| clear(r.fex_err.as_ref()))
        .and_then(|r| r.fex_result_last_cmp)
        .ok_or(LAST_ERROR)?;
    u32::try_from(result.cbte_nro)
        .ok()
        .filter(|n| *n <= MAX_NUMBER)
        .ok_or(LAST_ERROR)
}

pub(super) fn extract_id(reply: ws::FexGetLastIdResponse) -> Result<i64> {
    let last = reply
        .fex_get_last_id_result
        .filter(|r| clear(r.fex_err.as_ref()))
        .and_then(|r| r.fex_result_get)
        .ok_or(BAD_ID)?
        .id;
    if !(0..=MAX_REQUEST_ID).contains(&last) {
        return Err(BAD_ID);
    }
    Ok(last)
}

pub(super) fn check_id(id: i64, last: i64) -> Result<()> {
    if last.checked_add(1) != Some(id) {
        return Err(BAD_ID);
    }
    Ok(())
}

fn current_code<T>(
    entries: &[Nillable<T>],
    issued: &str,
    inspect: impl Fn(&T) -> (bool, Option<&str>, Option<&str>),
) -> Result<()> {
    let issued = date(issued)?;
    let mut found = false;
    for entry in entries {
        let Nillable::Value(row) = entry else {
            return Err(BAD_CATALOG);
        };
        let (matches, start, end) = inspect(row);
        if !matches {
            continue;
        }
        if found
            || date(start.ok_or(BAD_CATALOG)?)? > issued
            || end.map(date).transpose()?.is_some_and(|end| end < issued)
        {
            return Err(BAD_CATALOG);
        }
        found = true;
    }
    found.then_some(()).ok_or(BAD_CATALOG)
}

pub(super) fn check_terms(
    reply: &ws::FexGetParamIncotermsResponse,
    terms: &str,
    issued: &str,
) -> Result<()> {
    let list = reply
        .fex_get_param_incoterms_result
        .as_ref()
        .filter(|r| clear(r.fex_err.as_ref()))
        .and_then(|r| r.fex_result_get.as_ref())
        .ok_or(BAD_CATALOG)?;
    current_code(&list.cls_fex_response_inc, issued, |r| {
        (
            r.inc_id.as_deref() == Some(terms),
            r.inc_vig_desde.as_deref(),
            r.inc_vig_hasta.as_deref(),
        )
    })
}

async fn catalog_checks(client: &Client, info: &Export, issued: &str) -> Result<()> {
    let types = client
        .execute(&ws::FexGetParamTipoExpo {})
        .await
        .map_err(|_| BAD_CATALOG)?
        .fex_get_param_tipo_expo_result
        .filter(|r| clear(r.fex_err.as_ref()))
        .and_then(|r| r.fex_result_get)
        .ok_or(BAD_CATALOG)?;
    current_code(&types.cls_fex_response_tex, issued, |r| {
        (
            r.tex_id == info.kind(),
            r.tex_vig_desde.as_deref(),
            r.tex_vig_hasta.as_deref(),
        )
    })?;
    let units = client
        .execute(&ws::FexGetParamUMed {})
        .await
        .map_err(|_| BAD_CATALOG)?
        .fex_get_param_u_med_result
        .filter(|r| clear(r.fex_err.as_ref()))
        .and_then(|r| r.fex_result_get)
        .ok_or(BAD_CATALOG)?;
    current_code(&units.cls_fex_response_u_med, issued, |r| {
        (
            i32::from(r.umed_id) == info.unit,
            r.umed_vig_desde.as_deref(),
            r.umed_vig_hasta.as_deref(),
        )
    })?;
    let currencies = client
        .execute(&ws::FexGetParamMon {})
        .await
        .map_err(|_| BAD_CATALOG)?
        .fex_get_param_mon_result
        .filter(|r| clear(r.fex_err.as_ref()))
        .and_then(|r| r.fex_result_get)
        .ok_or(BAD_CATALOG)?;
    current_code(&currencies.cls_fex_response_mon, issued, |r| {
        (
            r.mon_id.as_deref() == Some(info.currency.as_str()),
            r.mon_vig_desde.as_deref(),
            r.mon_vig_hasta.as_deref(),
        )
    })?;
    if let Some(terms) = &info.incoterms {
        let reply = client
            .execute(&ws::FexGetParamIncoterms {})
            .await
            .map_err(|_| BAD_CATALOG)?;
        check_terms(&reply, terms, issued)?;
    }
    Ok(())
}

pub(super) async fn preflight(
    client: &Client,
    scope: &Scope,
    plan: &Plan,
    info: &Export,
) -> Result<()> {
    let issued = plan
        .request(scope)
        .map_err(|_| BAD_EXPORT)?
        .cmp
        .as_ref()
        .and_then(|r| r.fecha_cbte.as_deref())
        .ok_or(BAD_EXPORT)?;
    catalog_checks(client, info, issued).await?;
    let languages = client
        .execute(&ws::FexGetParamIdiomas {})
        .await
        .map_err(|_| BAD_CATALOG)?;
    plan.check_language(scope, &languages)
        .map_err(|_| BAD_CATALOG)?;
    let fetched = Instant::now();
    let rows = client
        .execute(&ws::FexGetParamDstPais {})
        .await
        .map_err(|_| BAD_CATALOG)?
        .fex_get_param_dst_pais_result
        .filter(|r| clear(r.fex_err.as_ref()))
        .and_then(|r| r.fex_result_get)
        .ok_or(BAD_CATALOG)?
        .cls_fex_response_dst_pais;
    let countries = rows
        .into_iter()
        .map(|item| {
            let Nillable::Value(row) = item else {
                return Err(BAD_CATALOG);
            };
            let code = row
                .dst_codigo
                .as_deref()
                .ok_or(BAD_CATALOG)?
                .parse::<i64>()
                .map_err(|_| BAD_CATALOG)?;
            Ok((code, row))
        })
        .collect::<Result<Vec<_>>>()?;
    let snapshot = Snapshot::new(
        scope,
        fetched,
        PREFLIGHT_LIFETIME,
        Coverage::Complete,
        countries,
    )
    .map_err(|_| BAD_CATALOG)?;
    plan.check_destinations(scope, &snapshot, Instant::now())
        .map_err(|_| BAD_CATALOG)?;
    for check in plan.permit_checks(scope).map_err(|_| BAD_PERMIT)? {
        // The reply only carries status. Pair it with this exact request.
        let query = check.request(scope).map_err(|_| BAD_PERMIT)?;
        let reply = client.execute(query).await.map_err(|_| BAD_PERMIT)?;
        check
            .confirm_permit(scope, &reply)
            .map_err(|_| BAD_PERMIT)?;
    }
    check_id(info.id, last_export_id(client).await?)
}

/// Last WSFEX request identifier for the represented issuer, across points.
pub async fn last_export_id(client: &Client) -> Result<i64> {
    let id = client
        .execute(&ws::FexGetLastId {})
        .await
        .map_err(|_| BAD_ID)?;
    extract_id(id)
}

fn result(
    decision: Decision,
    code: Option<&str>,
    expiry: Option<&str>,
    error: Option<&ws::ClsFexErr>,
) -> Outcome {
    let codes = error
        .map(|e| e.err_code)
        .filter(|code| *code != 0)
        .into_iter()
        .collect();
    match (decision, code, expiry) {
        (Decision::Approved | Decision::Observed, Some(cae), Some(expires)) => Outcome::authorized(
            cae.into(),
            expires.into(),
            decision == Decision::Observed,
            codes,
        ),
        (Decision::Rejected, _, _) => Outcome::unresolved(State::Rejected, codes),
        (Decision::Conflict, _, _) => Outcome::unresolved(State::Conflict, codes),
        _ => Outcome::unresolved(State::Pending, codes),
    }
}

pub(super) fn submitted(scope: &Scope, plan: &Plan, reply: &ws::FexAuthorizeResponse) -> Outcome {
    let Some(response) = &reply.fex_authorize_result else {
        return Outcome::pending();
    };
    let row = response.fex_result_auth.as_ref();
    if row.is_some_and(|r| !matches!(r.reproceso.as_deref(), None | Some("N"))) {
        return Outcome::pending();
    }
    result(
        plan.decision(scope, reply),
        row.and_then(|r| r.cae.as_deref()),
        row.and_then(|r| r.fch_venc_cae.as_deref()),
        response.fex_err.as_ref(),
    )
}

pub(super) async fn submit(client: &Client, scope: &Scope, plan: &Plan) -> Outcome {
    let Ok(payload) = plan.request(scope) else {
        return Outcome::pending();
    };
    match client.execute(payload).await {
        Ok(reply) => submitted(scope, plan, &reply),
        Err(_) => Outcome::pending(),
    }
}

pub(super) async fn consult(client: &Client, scope: &Scope, plan: &Plan) -> Result<Outcome> {
    let query = plan.lookup(scope).map_err(|_| READ_ERROR)?;
    let reply = client.execute(&query).await.map_err(|_| READ_ERROR)?;
    let Some(response) = &reply.fex_get_cmp_result else {
        return Ok(Outcome::pending());
    };
    let row = response.fex_result_get.as_ref();
    Ok(result(
        plan.recovery_status(scope, &reply),
        row.and_then(|r| r.cae.as_deref()),
        row.and_then(|r| r.fch_venc_cae.as_deref()),
        response.fex_err.as_ref(),
    ))
}

async fn fetch(client: &Client, point: i32, kind: u16, number: u32) -> Result<ws::ClsFexGetCmpr> {
    let query = ws::FexGetCmp {
        cmp: Some(ws::ClsFexGetCmp {
            cbte_tipo: i16::try_from(kind).map_err(|_| BAD_EXPORT)?,
            punto_vta: point,
            cbte_nro: number.into(),
        }),
    };
    let row = client
        .execute(&query)
        .await
        .map_err(|_| READ_ERROR)?
        .fex_get_cmp_result
        .filter(|r| clear(r.fex_err.as_ref()))
        .and_then(|r| r.fex_result_get)
        .ok_or(READ_ERROR)?;
    if u16::try_from(row.cbte_tipo).ok() != Some(kind)
        || row.punto_vta != point
        || row.cbte_nro != i64::from(number)
        || row.resultado.as_deref() != Some("A")
        || !response::valid_cae(
            row.cae.as_deref(),
            row.fecha_cbte.as_deref(),
            row.fch_venc_cae.as_deref(),
        )
    {
        return Err(READ_ERROR);
    }
    Ok(row)
}

pub(super) async fn lookup(client: &Client, point: i32, kind: u16, number: u32) -> Result<Value> {
    let row = fetch(client, point, kind, number).await?;
    response::summary(
        point,
        kind,
        number,
        row.fecha_cbte.as_deref().ok_or(READ_ERROR)?,
        response::amount(&row.imp_total.into()).ok_or(READ_ERROR)?,
        row.moneda_id.as_deref().ok_or(READ_ERROR)?,
        row.motivos_obs
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty()),
    )
}
