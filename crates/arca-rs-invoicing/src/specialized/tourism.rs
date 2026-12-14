//! WSCT ordinary T invoices and linked notes for accommodation supplied to a nonresident
//! tourist. Covers direct relationships 1 and 5. Eligibility and payment
//! evidence remain the application's responsibility.

use super::{
    Amount, Error, Prepared, Scope, currency, fixed, included_vat, iso, issuer, numeric_code,
    optional, series, text,
};
use crate::Decision;
use crate::catalog::{Lookup, Snapshot};
use arca_rs::services::wsct as ws;
use std::time::Instant;

const INVOICE_T: i16 = 195;
const DEBIT_T: i16 = 196;
const CREDIT_T: i16 = 197;
const MAX_POINT_T: i16 = 9_999; // WSCT NumeroPuntoVentaSimpleType.
const GENERAL_ITEM: i16 = 0;
const LODGING: i16 = 1;
const BREAKFAST: i16 = 2;
const EXCESS: i16 = 5;
const VAT_CODE: i16 = 5;
const VAT_BPS: u32 = 2100;
const WINDOW: i64 = 10;

/// Provider classification verified independently for this issuer.
#[derive(Debug, Clone, Copy)]
pub enum Provider {
    /// An active accommodation activity, relationship 1.
    Accommodation,
    /// Registered resident travel agency, relationship 5.
    TravelAgency,
}

/// Context obtained from the current issuer and WSCT catalog checks.
pub struct Evidence<'a> {
    /// Use `None` when provider eligibility has not been established.
    pub provider: Option<Provider>,
    /// Authorized country rows indexed by their numeric code.
    pub countries: &'a Snapshot<ws::CodigoDescripcionStringType>,
    /// Current monotonic time to evaluate the country snapshot.
    pub now: Instant,
    /// Codes for eligible final consumers or foreign customers, from
    /// `consultarCondicionesIVA`. A missing catalog cannot establish eligibility.
    pub customer_statuses: &'a [&'a str],
}

fn customer(scope: &Scope, d: &ws::ComprobanteType, e: &Evidence<'_>) -> Result<(), Error> {
    if !matches!(
        (e.provider, d.codigo_relacion_emisor_receptor),
        (Some(Provider::Accommodation), 1) | (Some(Provider::TravelAgency), 5)
    ) {
        return Err(Error::new(
            "codigoRelacionEmisorReceptor",
            "352–353 require verified direct-provider eligibility",
        ));
    }
    let country = d
        .codigo_pais
        .ok_or(Error::new("codigoPais", "missing nonresident country"))?;
    if !(1..=999).contains(&country) || matches!(country, 200 | 250..=265 | 295 | 296) {
        return Err(Error::new(
            "codigoPais",
            "355 disallowed nonresident country",
        ));
    }
    match e.countries.lookup(scope, e.now, i64::from(country)) {
        Lookup::Found(row) if row.codigo.parse::<i16>().ok() == Some(country) => {}
        Lookup::Absent => {
            return Err(Error::new(
                "codigoPais",
                "307 country absent from complete catalog",
            ));
        }
        _ => {
            return Err(Error::new(
                "catalog",
                "missing, stale or inconsistent country evidence",
            ));
        }
    }
    if d.id_impositivo.trim().is_empty() || !e.customer_statuses.contains(&d.id_impositivo.as_str())
    {
        return Err(Error::new("idImpositivo", "308 unverified customer status"));
    }
    if !matches!(d.codigo_tipo_documento, 91 | 94 | 96)
        || d.numero_documento.is_empty()
        || !d
            .numero_documento
            .bytes()
            .all(|b| b.is_ascii_alphanumeric())
        || d.numero_documento == scope.issuer.as_str()
    {
        return Err(Error::new(
            "numeroDocumento",
            "312–315 and 356 require an alphanumeric tourist document",
        ));
    }
    text(d.domicilio_receptor.as_deref(), 300, "domicilioReceptor")
}

fn amounts(d: &ws::ComprobanteType) -> Result<(), Error> {
    let mut gross = Amount::default();
    let mut vat = Amount::default();
    let mut refund = Amount::default();
    let mut lodging = false;
    for item in &d.array_items.item {
        text(Some(&item.descripcion), 4000, "descripcion")?;
        if item.tipo != GENERAL_ITEM
            || item.codigo_alicuota_iva != VAT_CODE
            || !matches!(item.codigo_turismo, Some(LODGING | BREAKFAST | EXCESS))
        {
            return Err(Error::new(
                "item",
                "400–403 require ordinary hotel or excess items at 21%",
            ));
        }
        let amount = fixed(&item.importe_item, "importeItem")?;
        let tax = included_vat(amount, VAT_BPS)?;
        if amount.cents() == 0 || fixed(&item.importe_iva, "importeIVA")? != tax {
            return Err(Error::new(
                "importeIVA",
                "413 inconsistent VAT on gross item price",
            ));
        }
        gross = gross.add(amount)?;
        vat = vat.add(tax)?;
        if item.codigo_turismo != Some(EXCESS) {
            lodging = true;
            refund = refund.add(tax)?;
        }
    }
    if d.array_items.item.is_empty() || (!lodging && d.codigo_tipo_comprobante == INVOICE_T) {
        return Err(Error::new(
            "codigoTurismo",
            "415 lodging is required for an invoice",
        ));
    }
    let invalid = Error::new(
        "importeReintegro",
        "364–366 expected the negative VAT on lodging only",
    );
    let encoded = match d.importe_reintegro.as_ref() {
        Some(value) => value.as_str(),
        None if !lodging => "0", // WSCT 365, notes containing excess items only.
        None => return Err(invalid),
    };
    let magnitude = encoded
        .strip_prefix('-')
        .or_else(|| (refund.cents() == 0).then_some(encoded))
        .ok_or(invalid)?;
    if magnitude.parse::<Amount>().ok() != Some(refund) {
        return Err(invalid);
    }
    let invalid = Error::new(
        "arraySubtotalesIVA",
        "500–504 expected one matching 21% subtotal",
    );
    let [group] = d
        .array_subtotales_iva
        .as_ref()
        .ok_or(invalid)?
        .subtotal_iva
        .as_slice()
    else {
        return Err(invalid);
    };
    if group.codigo != VAT_CODE || fixed(&group.importe, "subtotalIVA")? != vat {
        return Err(invalid);
    }
    if d.importe_gravado
        .as_ref()
        .map(|n| fixed(n, "importeGravado"))
        .transpose()?
        != Some(Amount::from_cents(gross.cents() - vat.cents())?)
        || optional(d.importe_exento.as_ref(), "importeExento")?.cents() != 0
        || optional(d.importe_no_gravado.as_ref(), "importeNoGravado")?.cents() != 0
        || optional(d.importe_otros_tributos.as_ref(), "importeOtrosTributos")?.cents() != 0
        || fixed(&d.importe_total, "importeTotal")?.cents() != gross.cents() - refund.cents()
    {
        return Err(Error::new(
            "importeTotal",
            "361–369 inconsistent taxable base or refunded total",
        ));
    }
    Ok(())
}

/// Prepare one invoice to a nonresident visitor using ISO dates. Supply
/// a current eligibility decision and catalog evidence. Avoid attaching
/// payment instruments to this local workflow.
///
/// # Errors
/// Rejects missing eligibility, country or item data, inconsistent refunds,
/// unsupported optional sections and any pre-existing approval.
pub fn prepare(
    scope: &Scope,
    d: ws::ComprobanteType,
    submitted: &str,
    evidence: &Evidence<'_>,
) -> Result<Prepared<ws::AutorizarComprobante>, Error> {
    if d.codigo_tipo_comprobante != INVOICE_T {
        return Err(Error::new("codigoTipoComprobante", "expected invoice T"));
    }
    prepare_record(scope, d, submitted, evidence)
}

/// Prepare a T note against one previously verified T invoice, from this
/// issuer's original request and its paired read-back. Supply an up-to-date
/// catalog of authorized types. Omit associations from the draft, as this
/// method adds the verified key. An excess-only note may omit its VAT refund.
///
/// # Errors
/// Rejects inconsistent issuer, key, approval, dates, party, type or amounts.
/// This workflow restricts notes to the same currency and country, and holds
/// oversized credits for manual review (807 is an observation at ARCA).
pub fn prepare_note(
    scope: &Scope,
    d: ws::ComprobanteType,
    submitted: &str,
    evidence: &Evidence<'_>,
    original: &Prepared<ws::AutorizarComprobante>,
    read: &ws::ConsultarComprobanteTipoPVentaNroResponse,
    types: &ws::ConsultarTiposComprobantesResponse,
) -> Result<Prepared<ws::AutorizarComprobante>, Error> {
    let source = original.recover(scope, read)?;
    let bad = Error::new(
        "comprobanteAsociado",
        "800–806 require a verified T invoice for this recipient",
    );
    let catalog = &types.consultar_tipos_comprobantes_return;
    if catalog.array_errores.is_some() || catalog.array_errores_formato.is_some() {
        return Err(bad);
    }
    super::check_codes(
        catalog
            .array_tipos_comprobantes
            .as_ref()
            .ok_or(bad)?
            .codigo_descripcion
            .iter()
            .map(|v| (v.codigo, v.descripcion.as_str())),
        [INVOICE_T, d.codigo_tipo_comprobante],
        "codigoTipoComprobante",
    )?;
    if !matches!(d.codigo_tipo_comprobante, DEBIT_T | CREDIT_T)
        || source.codigo_tipo_comprobante != INVOICE_T
        || source.codigo_tipo_documento != d.codigo_tipo_documento
        || source.numero_documento != d.numero_documento
        || source.codigo_pais != d.codigo_pais
        || source.codigo_moneda != d.codigo_moneda
        || iso(d.fecha_emision.as_deref())? < iso(source.fecha_emision.as_deref())?
    {
        return Err(bad);
    }
    if d.codigo_tipo_comprobante == CREDIT_T
        && fixed(&d.importe_total, "importeTotal")?.cents()
            > fixed(&source.importe_total, "importeTotal")?.cents()
    {
        return Err(Error::new(
            "importeTotal",
            "807 credit exceeds the original, review required",
        ));
    }
    let mut plan = prepare_record(scope, d, submitted, evidence)?;
    plan.request
        .comprobante_request
        .array_comprobantes_asociados = Some(ws::ArrayComprobantesAsociadosType {
        comprobante_asociado: vec![ws::ComprobanteAsociadoType {
            codigo_tipo_comprobante: source.codigo_tipo_comprobante,
            numero_punto_venta: source.numero_punto_venta,
            numero_comprobante: source.numero_comprobante,
        }],
    });
    Ok(plan)
}

fn prepare_record(
    scope: &Scope,
    d: ws::ComprobanteType,
    submitted: &str,
    evidence: &Evidence<'_>,
) -> Result<Prepared<ws::AutorizarComprobante>, Error> {
    issuer(scope)?;
    series(i32::from(d.numero_punto_venta), d.numero_comprobante)?;
    if d.numero_punto_venta > MAX_POINT_T {
        return Err(Error::new(
            "numeroPuntoVenta",
            "WSCT permits up to four digits",
        ));
    }
    if let Some(obs) = d.observaciones.as_deref() {
        text(Some(obs), 2000, "observaciones")?;
    }
    if d.codigo_tipo_autorizacion.as_deref() != Some("E")
        || d.codigo_autorizacion.is_some()
        || d.fecha_vencimiento.is_some()
        || (iso(d.fecha_emision.as_deref())? - iso(Some(submitted))?)
            .whole_days()
            .abs()
            > WINDOW
    {
        return Err(Error::new(
            "comprobante",
            "200–203 and 303 require a current T voucher for CAE",
        ));
    }
    if d.array_comprobantes_asociados.is_some()
        || d.array_otros_tributos.is_some()
        || d.array_formas_pago.is_some()
        || d.array_datos_adicionales.is_some()
    {
        return Err(Error::new(
            "comprobante",
            "use raw WSCT for associated or additional fields",
        ));
    }
    currency(
        Some(&d.codigo_moneda),
        d.cotizacion_moneda.as_ref(),
        d.cancela_en_misma_moneda_extranjera.as_deref(),
    )?;
    customer(scope, &d, evidence)?;
    amounts(&d)?;
    Ok(Prepared::new(
        scope,
        ws::AutorizarComprobante {
            comprobante_request: d,
        },
    ))
}

impl Prepared<ws::AutorizarComprobante> {
    /// Check the visitor document type against an authorized, current
    /// `consultarTiposDocumento` response. This cannot establish residency.
    ///
    /// # Errors
    /// Rejects changed scope, errors, absent or ambiguous catalog evidence.
    pub fn check_document_type(
        &self,
        scope: &Scope,
        reply: &ws::ConsultarTiposDocumentoResponse,
    ) -> Result<(), Error> {
        let code = self
            .request(scope)?
            .comprobante_request
            .codigo_tipo_documento;
        let result = &reply.consultar_tipos_documento_return;
        let invalid = Error::new("codigoTipoDocumento", "incomplete document catalog");
        if result.array_errores.is_some() || result.array_errores_formato.is_some() {
            return Err(invalid);
        }
        let rows = &result
            .array_tipos_documento
            .as_ref()
            .ok_or(invalid)?
            .codigo_descripcion;
        super::check_codes(
            rows.iter().map(|r| (r.codigo, r.descripcion.as_str())),
            [code],
            "codigoTipoDocumento",
        )
    }

    /// Prepare a query by type, point of sale and number.
    ///
    /// # Errors
    /// Rejects changes to the original authorization scope.
    pub fn lookup(&self, scope: &Scope) -> Result<ws::ConsultarComprobanteTipoPVentaNro, Error> {
        let d = &self.request(scope)?.comprobante_request;
        Ok(ws::ConsultarComprobanteTipoPVentaNro {
            codigo_tipo_comprobante: d.codigo_tipo_comprobante,
            numero_punto_venta: d.numero_punto_venta,
            numero_comprobante: d.numero_comprobante,
        })
    }

    /// Classify the reply to this exact call. A business rejection has no
    /// echoed voucher key. The host must bind it to the original transport.
    pub fn decision(&self, scope: &Scope, reply: &ws::AutorizarComprobanteResponse) -> Decision {
        let result = &reply.autorizar_comprobante_return;
        if result.resultado == "R"
            && self.request(scope).is_ok()
            && result.comprobante_response.is_none()
            && result
                .array_errores
                .as_ref()
                .is_some_and(|a| !a.codigo_descripcion.is_empty())
            && result.array_errores_formato.is_none()
        {
            return Decision::Rejected;
        }
        if self.approval(scope, reply).is_err() {
            return Decision::Pending;
        }
        Decision::authorized(
            result.resultado == "O"
                || result
                    .array_observaciones
                    .as_ref()
                    .is_some_and(|a| !a.codigo_descripcion.is_empty()),
        )
    }

    /// Check the original voucher key, issuer, date and approval.
    ///
    /// # Errors
    /// Rejects incomplete, inconsistent or unapproved responses.
    pub fn approval<'a>(
        &self,
        scope: &Scope,
        reply: &'a ws::AutorizarComprobanteResponse,
    ) -> Result<&'a ws::ComprobanteResponseType, Error> {
        let d = &self.request(scope)?.comprobante_request;
        let result = &reply.autorizar_comprobante_return;
        let bad = Error::new("comprobante", "unconfirmed WSCT approval");
        let row = result.comprobante_response.as_ref().ok_or(bad)?;
        if !matches!(result.resultado.as_str(), "A" | "O")
            || (result.resultado == "O"
                && result
                    .array_observaciones
                    .as_ref()
                    .is_none_or(|rows| rows.codigo_descripcion.is_empty()))
            || result.array_errores.is_some()
            || result.array_errores_formato.is_some()
            || row.cuit != issuer(scope)?
            || row.numero_punto_venta != d.numero_punto_venta
            || row.numero_comprobante != d.numero_comprobante
            || row.codigo_tipo_comprobante != d.codigo_tipo_comprobante
            || d.fecha_emision.as_deref() != Some(row.fecha_emision.as_str())
            || !numeric_code(row.cae)
            || iso(Some(&row.fecha_vencimiento_cae))? < iso(Some(&row.fecha_emision))?
        {
            return Err(bad);
        }
        Ok(row)
    }

    /// Classify a read-back paired with this issuer and reserved number.
    /// A failed or missing lookup never establishes rejection.
    pub fn recovery_status(
        &self,
        scope: &Scope,
        reply: &ws::ConsultarComprobanteTipoPVentaNroResponse,
    ) -> Decision {
        let result = &reply.consultar_comprobante_return;
        super::lookup_decision(self.recover(scope, reply), |_| {
            result
                .array_observaciones
                .as_ref()
                .is_some_and(|a| !a.codigo_descripcion.is_empty())
        })
    }

    /// Recover an exact match, preserving the returned authorization details.
    ///
    /// # Errors
    /// Missing details, faults and business differences stay unresolved.
    pub fn recover<'a>(
        &self,
        scope: &Scope,
        reply: &'a ws::ConsultarComprobanteTipoPVentaNroResponse,
    ) -> Result<&'a ws::ComprobanteType, Error> {
        let d = &self.request(scope)?.comprobante_request;
        let result = &reply.consultar_comprobante_return;
        let bad = Error::new("comprobante", "inconclusive WSCT lookup");
        let row = result.comprobante.as_ref().ok_or(bad)?;
        if result.array_errores.is_some()
            || result.array_errores_formato.is_some()
            || row.codigo_tipo_comprobante != d.codigo_tipo_comprobante
            || row.numero_punto_venta != d.numero_punto_venta
            || row.numero_comprobante != d.numero_comprobante
            || !row.codigo_autorizacion.is_some_and(numeric_code)
            || iso(row.fecha_vencimiento.as_deref())? < iso(row.fecha_emision.as_deref())?
        {
            return Err(bad);
        }
        let mut original = row.clone();
        original.codigo_autorizacion = None;
        original.fecha_vencimiento = None;
        if &original != d {
            return Err(super::CONFLICT);
        }
        Ok(row)
    }
}
