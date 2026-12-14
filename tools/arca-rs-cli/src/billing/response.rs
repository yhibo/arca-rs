//! Never copy arbitrary service messages into logs or the output record.
//! A read at the same key is insufficient unless fiscal details match too.
use super::*;
use arca_rs::{
    Decimal,
    invoice::{Authorization, Notices, Receipt, Reconciliation},
};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

const BAD_BINDING: &str = "No se pudo vincular el resultado al comprobante.";
const CAE_DIGITS: usize = 14;

fn digest(value: &impl Serialize) -> Result<[u8; 32]> {
    let bytes = Zeroizing::new(serde_json::to_vec(value).map_err(|_| BAD_BINDING)?);
    Ok(Sha256::digest(bytes.as_slice()).into())
}

pub(super) fn fingerprint(
    environment: Environment,
    issuer: i64,
    req: &Request,
) -> Result<[u8; 32]> {
    // Preserve existing homologation records. ARCA's QR and the voucher
    // number alone cannot distinguish two environments of the same issuer.
    let domain = match environment {
        Environment::Homologation => "arca-cli/homologation/v1",
        Environment::Production => "arca-cli/production/v1",
    };
    digest(&(domain, issuer, req))
}

impl Outcome {
    pub(super) fn unresolved(state: State, codes: Vec<i32>) -> Self {
        Self {
            state,
            cae: None,
            expires: None,
            codes,
            binding: None,
        }
    }

    pub(super) fn pending() -> Self {
        Self::unresolved(State::Pending, vec![])
    }

    pub(super) fn authorized(
        cae: String,
        expires: String,
        observed: bool,
        codes: Vec<i32>,
    ) -> Self {
        Self {
            state: if observed {
                State::Observed
            } else {
                State::Approved
            },
            cae: Some(cae),
            expires: Some(expires),
            codes,
            binding: None,
        }
    }

    fn checksum(&self, hash: [u8; 32]) -> Result<[u8; 32]> {
        digest(&(hash, self.state, &self.cae, &self.expires, &self.codes))
    }

    pub(super) fn bound(mut self, hash: [u8; 32]) -> Self {
        if matches!(self.state, State::Approved | State::Observed) {
            let Ok(binding) = self.checksum(hash) else {
                return Self::pending();
            };
            self.binding = Some(binding);
        }
        self
    }

    pub(crate) fn verify(
        &self,
        environment: Environment,
        issuer: i64,
        req: &Request,
    ) -> Result<(&str, &str)> {
        if !matches!(self.state, State::Approved | State::Observed)
            || self.binding != Some(self.checksum(fingerprint(environment, issuer, req)?)?)
            || !valid_cae(
                self.cae.as_deref(),
                Some(&req.issue_date),
                self.expires.as_deref(),
            )
        {
            return Err(BAD_BINDING);
        }
        Ok((
            self.cae.as_deref().ok_or(BAD_BINDING)?,
            self.expires.as_deref().ok_or(BAD_BINDING)?,
        ))
    }
}

pub(super) fn valid_cae(code: Option<&str>, issued: Option<&str>, expiry: Option<&str>) -> bool {
    let (Some(code), Some(issued), Some(expiry)) = (code, issued, expiry) else {
        return false;
    };
    code.len() == CAE_DIGITS
        && code.bytes().all(|c| c.is_ascii_digit())
        && code.bytes().any(|c| c != b'0')
        && date(issued).is_ok()
        && date(expiry).is_ok()
        && issued <= expiry
}

fn codes(notices: &Notices) -> Vec<i32> {
    notices
        .errors
        .iter()
        .chain(&notices.observations)
        .map(|n| n.code)
        .collect()
}

fn approved(receipt: Receipt) -> Outcome {
    Outcome::authorized(
        receipt.cae().into(),
        receipt.expires_on().into(),
        !receipt.notices.observations.is_empty(),
        codes(&receipt.notices),
    )
}

pub(super) fn anonymous_result(
    result: std::result::Result<Authorization, arca_rs::Error>,
) -> Outcome {
    match result {
        Ok(Authorization::Approved(receipt)) => approved(receipt),
        Ok(Authorization::Rejected(notices)) => {
            Outcome::unresolved(State::Rejected, codes(&notices))
        }
        Err(_) => Outcome::pending(),
    }
}

pub(super) fn anonymous_lookup(result: Reconciliation) -> Outcome {
    match result {
        Reconciliation::Confirmed(receipt) => approved(receipt),
        Reconciliation::Conflict(notices) => Outcome::unresolved(State::Conflict, codes(&notices)),
        Reconciliation::Unresolved(notices) => Outcome::unresolved(State::Pending, codes(&notices)),
    }
}

fn observations(list: Option<&fe::ArrayOfObs>) -> Option<Vec<i32>> {
    list.into_iter()
        .flat_map(|v| &v.obs)
        .map(|v| match v {
            Nillable::Value(obs) => Some(obs.code),
            Nillable::Nil => None,
        })
        .collect()
}

fn errors(list: Option<&fe::ArrayOfErr>) -> Option<Vec<i32>> {
    list.into_iter()
        .flat_map(|v| &v.err)
        .map(|v| match v {
            Nillable::Value(err) => Some(err.code),
            Nillable::Nil => None,
        })
        .collect()
}

pub(super) fn expected(
    payload: &fe::FeCaeSolicitar,
) -> Option<(&fe::FeCaeCabRequest, &fe::FeCaeDetRequest)> {
    let body = payload.fe_cae_req.as_ref()?;
    let header = body.fe_cab_req.as_ref()?;
    let [Nillable::Value(row)] = body.fe_det_req.as_ref()?.fe_cae_det_request.as_slice() else {
        return None;
    };
    (header.cant_reg == 1).then_some((header, row))
}

pub(super) fn submitted(
    scope: &Scope,
    payload: &fe::FeCaeSolicitar,
    reply: &fe::FeCaeSolicitarResponse,
) -> Outcome {
    submitted_row(scope, payload, reply).unwrap_or_else(Outcome::pending)
}

fn submitted_row(
    scope: &Scope,
    payload: &fe::FeCaeSolicitar,
    reply: &fe::FeCaeSolicitarResponse,
) -> Option<Outcome> {
    let (header, origin) = expected(payload)?;
    let result = reply.fe_cae_solicitar_result.as_ref()?;
    let mut codes = errors(result.errors.as_ref())?;
    let Some(h) = &result.fe_cab_resp else {
        return Some(Outcome::unresolved(State::Pending, codes));
    };
    if scope.issuer.as_str().parse::<i64>().ok() != Some(h.cuit)
        || h.cant_reg != 1
        || h.pto_vta != header.pto_vta
        || h.cbte_tipo != header.cbte_tipo
        || !matches!(h.reproceso.as_deref(), None | Some("N"))
    {
        return None;
    }
    let rows = result
        .fe_det_resp
        .as_ref()
        .map(|d| d.fe_cae_det_response.as_slice())
        .unwrap_or_default();
    if rows.is_empty() && h.resultado.as_deref() == Some("R") && !codes.is_empty() {
        return Some(Outcome::unresolved(State::Rejected, codes));
    }
    let [Nillable::Value(row)] = rows else {
        return None;
    };
    if row.resultado != h.resultado
        || row.concepto != origin.concepto
        || row.cbte_desde != origin.cbte_desde
        || row.cbte_hasta != origin.cbte_hasta
        || row.doc_nro != origin.doc_nro
        || row.doc_tipo != origin.doc_tipo
        || row.cbte_fch != origin.cbte_fch
    {
        return None;
    }
    let notes = observations(row.observaciones.as_ref())?;
    match row.resultado.as_deref() {
        Some("R")
            if row.cae.as_deref().is_none_or(str::is_empty)
                && row.cae_fch_vto.as_deref().is_none_or(str::is_empty) =>
        {
            codes.extend(notes);
            Some(Outcome::unresolved(State::Rejected, codes))
        }
        Some("A")
            if codes.is_empty()
                && valid_cae(
                    row.cae.as_deref(),
                    row.cbte_fch.as_deref(),
                    row.cae_fch_vto.as_deref(),
                ) =>
        {
            Some(Outcome::authorized(
                row.cae.clone()?,
                row.cae_fch_vto.clone()?,
                !notes.is_empty(),
                notes,
            ))
        }
        _ => Some(Outcome::unresolved(State::Pending, codes)),
    }
}

// SOAP doubles may be returned as 1E2, 100 or 100.00. Normalize exact
// hundredths for money and millionths for rates, without rounding.
pub(super) fn amount(value: &Decimal) -> Option<Amount> {
    Amount::from_cents(scaled(value, 2)?).ok()
}

fn scaled(value: &Decimal, scale: i64) -> Option<u64> {
    let raw = value.as_str();
    let (coefficient, exponent) = match raw.split_once(['e', 'E']) {
        Some((m, e)) => (m, i64::from(e.parse::<i32>().ok()?)),
        None => (raw, 0),
    };
    let unsigned = coefficient.strip_prefix('+').unwrap_or(coefficient);
    let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
    let digits = whole.bytes().chain(fraction.bytes());
    let mut significant = 0_u64;
    let mut zeroes = 0_i64;
    for digit in digits {
        if digit == b'0' {
            if significant != 0 {
                zeroes += 1;
            }
            continue;
        }
        if !digit.is_ascii_digit() {
            return None;
        }
        significant = significant
            .checked_mul(10_u64.checked_pow(u32::try_from(zeroes + 1).ok()?)?)?
            .checked_add(u64::from(digit - b'0'))?;
        zeroes = 0;
    }
    if significant == 0 {
        return Some(0);
    }
    let power = exponent + scale - i64::try_from(fraction.len()).ok()? + zeroes;
    let factor = 10_u64.checked_pow(u32::try_from(power).ok()?)?;
    significant.checked_mul(factor)
}

fn equal(a: &Decimal, b: &Decimal) -> bool {
    amount(a).zip(amount(b)).is_some_and(|(x, y)| x == y)
}

fn vat(expected: Option<&fe::ArrayOfAlicIva>, actual: Option<&fe::ArrayOfAlicIva>) -> bool {
    match (expected,actual) {
        (None,None) => true,
        (Some(a),Some(b)) if a.alic_iva.len()==b.alic_iva.len() => a.alic_iva.iter().all(|entry| {
            let Nillable::Value(line) = entry else { return false; };
            b.alic_iva.iter().any(|row| matches!(row,Nillable::Value(found)
                if line.id==found.id && equal(&line.base_imp,&found.base_imp) && equal(&line.importe,&found.importe)))
        }),
        _ => false,
    }
}

fn same_detail(origin: &fe::FeCaeDetRequest, row: &fe::FeCompConsResponse) -> bool {
    row.doc_nro == origin.doc_nro
        && row.doc_tipo == origin.doc_tipo
        && row.concepto == origin.concepto
        && row.cbte_fch == origin.cbte_fch
        && equal(&row.imp_total, &origin.imp_total)
        && equal(&row.imp_neto, &origin.imp_neto)
        && equal(&row.imp_tot_conc, &origin.imp_tot_conc)
        && equal(&row.imp_op_ex, &origin.imp_op_ex)
        && equal(&row.imp_trib, &origin.imp_trib)
        && equal(&row.imp_iva, &origin.imp_iva)
        && row.fch_serv_desde == origin.fch_serv_desde
        && row.fch_serv_hasta == origin.fch_serv_hasta
        && row.fch_vto_pago == origin.fch_vto_pago
        && row.mon_id == origin.mon_id
        && row
            .mon_cotiz
            .as_ref()
            .zip(origin.mon_cotiz.as_ref())
            .and_then(|(a, b)| scaled(a, 6).zip(scaled(b, 6)))
            .is_some_and(|(actual, expected)| expected > 0 && actual == expected)
        && row.can_mis_mon_ext == origin.can_mis_mon_ext
        && row.condicion_iva_receptor_id == origin.condicion_iva_receptor_id
        && row.cbtes_asoc == origin.cbtes_asoc
        && row.tributos == origin.tributos
        && vat(origin.iva.as_ref(), row.iva.as_ref())
        && row.opcionales == origin.opcionales
        && row.compradores == origin.compradores
        && row.periodo_asoc == origin.periodo_asoc
        && row.actividades == origin.actividades
}

fn correlated(row: &fe::FeCompConsResponse, point: i32, kind: i32, number: i64) -> bool {
    row.pto_vta == point
        && row.cbte_tipo == kind
        && row.cbte_desde == number
        && row.cbte_hasta == number
        && row.resultado.as_deref() == Some("A")
        && row.emision_tipo.as_deref() == Some("CAE")
        && valid_cae(
            row.cod_autorizacion.as_deref(),
            row.cbte_fch.as_deref(),
            row.fch_vto.as_deref(),
        )
}

pub(super) fn recovered(
    payload: &fe::FeCaeSolicitar,
    reply: &fe::FeCompConsultarResponse,
) -> Outcome {
    let Some((header, origin)) = expected(payload) else {
        return Outcome::pending();
    };
    let Some(result) = &reply.fe_comp_consultar_result else {
        return Outcome::pending();
    };
    let Some(problems) = errors(result.errors.as_ref()) else {
        return Outcome::pending();
    };
    if !problems.is_empty() {
        return Outcome::unresolved(State::Pending, problems);
    }
    let Some(row) = &result.result_get else {
        return Outcome::pending();
    };
    if !correlated(row, header.pto_vta, header.cbte_tipo, origin.cbte_desde) {
        return Outcome::pending();
    }
    let Some(codes) = observations(row.observaciones.as_ref()) else {
        return Outcome::pending();
    };
    if !same_detail(origin, row) {
        return Outcome::unresolved(State::Conflict, codes);
    }
    Outcome::authorized(
        row.cod_autorizacion.clone().unwrap_or_default(),
        row.fch_vto.clone().unwrap_or_default(),
        !codes.is_empty(),
        codes,
    )
}

pub(super) fn summary(
    point: i32,
    kind: u16,
    number: u32,
    issued: &str,
    total: Amount,
    currency: &str,
    observed: bool,
) -> Result<Value> {
    date(issued)?;
    if total.cents() == 0
        || currency.len() != 3
        || !currency
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
    {
        return Err(READ_ERROR);
    }
    Ok(serde_json::json!({
        "service":if export_kind(kind) {"wsfexv1"} else {"wsfev1"},
        "point_of_sale":point, "voucher_type":kind, "number":number,
        "issue_date":issued,"total":total.to_string(),"currency":currency,
        "state":if observed { State::Observed } else { State::Approved }
    }))
}

pub(super) async fn lookup(client: &Client, point: i32, kind: u16, number: u32) -> Result<Value> {
    let reply = domestic::query(
        client,
        u32::try_from(point).map_err(|_| INVALID_KEY)?,
        kind,
        number,
    )
    .await?;
    let row = reply
        .fe_comp_consultar_result
        .as_ref()
        .filter(|r| r.errors.as_ref().is_none_or(|e| e.err.is_empty()))
        .and_then(|r| r.result_get.as_ref())
        .filter(|row| correlated(row, point, kind.into(), number.into()))
        .ok_or(READ_ERROR)?;
    let codes = observations(row.observaciones.as_ref()).ok_or(READ_ERROR)?;
    summary(
        point,
        kind,
        number,
        row.cbte_fch.as_deref().ok_or(READ_ERROR)?,
        amount(&row.imp_total).ok_or(READ_ERROR)?,
        row.mon_id.as_deref().ok_or(READ_ERROR)?,
        !codes.is_empty(),
    )
}
