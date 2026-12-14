//! Strict summary checks against an independently calculated, complete
//! record. Compare header and item identities separately. Wire decimals must
//! also match their expected spelling. Missing amounts never default to zero.
//! These checks do not compute VAT eligibility or round intermediate values.
use super::{Error, wslca, wslsp, wsltv, wslum};
use arca_rs::{Decimal, FixedDecimal};

const MONEY: Error = Error::Invalid("importe");
const MISMATCH: Error = Error::Invalid("resumenTotales");

// Parse only fixed-point, exact cents. Preserve negative adjustments and
// reject numeric overflow, exponent notation and sub-cent differences.
fn cents(raw: &str) -> Result<i128, Error> {
    const UNIT: i128 = 100;
    let magnitude = raw.strip_prefix(['+', '-']).unwrap_or(raw);
    let (whole, part) = magnitude.split_once('.').unwrap_or((magnitude, ""));
    let part = part.trim_end_matches('0');
    if whole.is_empty()
        || part.len() > 2
        || !whole
            .bytes()
            .chain(part.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return Err(MONEY);
    }
    let amount = whole
        .parse::<i128>()
        .map_err(|_| MONEY)?
        .checked_mul(UNIT)
        .ok_or(MONEY)?;
    let sub = match part.as_bytes() {
        [] => 0,
        [a] => i128::from(a - b'0') * 10,
        [a, b] => i128::from(a - b'0') * 10 + i128::from(b - b'0'),
        _ => return Err(MONEY),
    };
    let result = amount.checked_add(sub).ok_or(MONEY)?;
    Ok(if raw.starts_with('-') {
        -result
    } else {
        result
    })
}
fn fixed(value: &Option<FixedDecimal>) -> Result<i128, Error> {
    cents(value.as_ref().ok_or(MONEY)?.as_str())
}
fn amount(value: &Option<Decimal>) -> Result<i128, Error> {
    cents(value.as_ref().ok_or(MONEY)?.as_str())
}

fn sum(values: &[i128]) -> Result<i128, Error> {
    values
        .iter()
        .try_fold(0i128, |total, &n| total.checked_add(n).ok_or(MONEY))
}
fn matches<T: Eq>(actual: Option<&T>, expected: &T) -> Result<(), Error> {
    if actual == Some(expected) {
        Ok(())
    } else {
        Err(MISMATCH)
    }
}

/// Reconcile all WSLUM summary fields and verify both additive totals
/// (manual table 7). Supply the expected VAT rate and amount independently.
///
/// # Errors
/// Rejects missing, inconsistent or differing summary amounts and service errors.
pub fn dairy(
    reply: &wslum::ConsultarLiquidacionPorNroComprobanteResponse,
    expected: &wslum::ResumenTotalesLiquidacion,
) -> Result<(), Error> {
    let r = &reply.respuesta;
    if r.errores.is_some() {
        return Err(Error::Invalid("errores"));
    }
    matches(
        r.liquidacion
            .as_ref()
            .and_then(|d| d.resumen_totales.as_ref()),
        expected,
    )?;
    let e = expected;
    let gross = sum(&[
        amount(&e.total_basico)?,
        amount(&e.total_bonificaciones_calidad)?,
        -amount(&e.total_penalizaciones_calidad)?,
        amount(&e.total_bonificaciones_comerciales)?,
        -amount(&e.total_debitos_comerciales)?,
    ])?;
    if e.alicuota_iva.is_none()
        || gross != amount(&e.total_liquidacion)?
        || sum(&[
            gross,
            -amount(&e.total_otros_impuestos)?,
            amount(&e.importe_iva)?,
        ])? != amount(&e.total_neto_liquidacion)?
    {
        return Err(MISMATCH);
    }
    Ok(())
}

/// Compare all WSLCA summary fields and verify the taxable net amount,
/// general subtotal and total using the equations in §4.1.
///
/// # Errors
/// Rejects missing, inconsistent or differing summary amounts and service errors.
pub fn cane(
    reply: &wslca::ConsultarLiquidacionPorNroComprobanteResponse,
    expected: &wslca::ResumenTotalesRespuesta,
) -> Result<(), Error> {
    let r = &reply.respuesta;
    if r.errores.is_some() {
        return Err(Error::Invalid("errores"));
    }
    matches(r.resumen_totales.as_ref(), expected)?;
    let e = expected;
    let net = sum(&[
        fixed(&e.importe_subtotal)?,
        fixed(&e.importe_otros_conceptos)?,
    ])?;
    let subtotal = sum(&[net, fixed(&e.importe_iva)?])?;
    if net != fixed(&e.importe_neto_gravado)?
        || subtotal != fixed(&e.importe_subtotal_general)?
        || sum(&[subtotal, fixed(&e.importe_tributos)?])? != fixed(&e.importe_total)?
    {
        return Err(MISMATCH);
    }
    Ok(())
}

/// Compare the full WSLTV summary, including freight, bonus, VAT,
/// withholdings and other taxes. This checks supplied figures without
/// inferring an accounting formula from examples in the manual.
///
/// # Errors
/// Rejects incomplete or different totals, service errors and sub-cent amounts.
pub fn tobacco(
    reply: &wsltv::ConsultarLiquidacionXNroComprobanteResponse,
    expected: &wsltv::TotalesOperacion,
) -> Result<(), Error> {
    let r = &reply.respuesta;
    if r.errores.is_some() {
        return Err(Error::Invalid("errores"));
    }
    matches(
        r.liquidacion
            .as_ref()
            .and_then(|d| d.totales_operacion.as_ref()),
        expected,
    )?;
    let e = expected;
    for field in [
        &e.importe_flete,
        &e.importe_bonificacion,
        &e.importe_neto,
        &e.importe_iva,
        &e.subtotal,
        &e.total_retenciones,
        &e.total_tributos,
        &e.total,
    ] {
        amount(field)?;
    }
    if e.alicuota_iva.is_none() {
        return Err(MISMATCH);
    }
    Ok(())
}

fn animal_total(
    operation: i32,
    poultry: bool,
    head: Option<&wslsp::CabeceraLiquidacionRespuesta>,
    actual: Option<&wslsp::ResumenTotalesRespuesta>,
    expected: &wslsp::ResumenTotalesRespuesta,
) -> Result<(), Error> {
    if head.and_then(|h| h.cod_operacion) != Some(operation) {
        return Err(Error::Invalid("codOperacion"));
    }
    matches(actual, expected)?;
    // WSLSP §4.4.4, p. 152. Gross already incorporates poultry bonuses
    // and penalties. Adding them again would double count those items.
    let add = match (poultry, operation) {
        (false, 1 | 2 | 3 | 5 | 101 | 102 | 103 | 105) | (true, 201 | 202 | 203 | 205 | 207) => {
            false
        }
        (false, 4 | 6 | 104 | 106) | (true, 204 | 206 | 208) => true,
        _ => return Err(Error::Catalog("codOperacion")),
    };
    let e = expected;
    if poultry {
        fixed(&e.importe_bonificaciones)?;
        fixed(&e.importe_penalizaciones)?;
    }
    let base = sum(&[fixed(&e.importe_bruto)?, fixed(&e.importe_iva_sobre_bruto)?])?;
    let costs = sum(&[
        fixed(&e.importe_total_gastos)?,
        fixed(&e.importe_iva_sobre_gastos)?,
        fixed(&e.importe_total_tributos)?,
    ])?;
    let net = if add {
        base.checked_add(costs)
    } else {
        base.checked_sub(costs)
    }
    .ok_or(MONEY)?;
    if net != fixed(&e.importe_total_neto)? {
        return Err(MISMATCH);
    }
    Ok(())
}

/// Match the WSLSP livestock operation and summary and check the signed net.
///
/// # Errors
/// Rejects unknown operations, errors, missing amounts and inconsistent totals.
pub fn livestock(
    reply: &wslsp::ConsultarLiquidacionPorNroComprobanteResponse,
    operation: i32,
    expected: &wslsp::ResumenTotalesRespuesta,
) -> Result<(), Error> {
    let r = &reply.respuesta;
    if r.errores.is_some() {
        return Err(Error::Invalid("errores"));
    }
    animal_total(
        operation,
        false,
        r.cabecera.as_ref(),
        r.resumen_totales.as_ref(),
        expected,
    )
}

/// Match the poultry summary including bonuses and penalties, and check
/// the net using the original WSLSP operation.
///
/// # Errors
/// Rejects unknown operations, errors, missing amounts and inconsistent totals.
pub fn poultry(
    reply: &wslsp::ConsultarLiquidacionAvicolaPorNroCompResponse,
    operation: i32,
    expected: &wslsp::ResumenTotalesRespuesta,
) -> Result<(), Error> {
    let r = &reply.respuesta;
    if r.errores.is_some() {
        return Err(Error::Invalid("errores"));
    }
    animal_total(
        operation,
        true,
        r.cabecera.as_ref(),
        r.resumen_totales.as_ref(),
        expected,
    )
}
