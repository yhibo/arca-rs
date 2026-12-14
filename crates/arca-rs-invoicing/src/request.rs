use arca_rs::{Nillable, services::wsfev1 as fe};

use crate::{Amount, Associated, Concept, Currency, Error, Validated, validation};

pub(super) const MAX_NUMBER: u32 = 99_999_999; // Rules 10008 and 10010.
const GOODS_WINDOW_DAYS: i64 = 5; // 10016, both directions.
const SERVICES_WINDOW_DAYS: i64 = 10;
const GOODS: i32 = 1;
const SERVICES: i32 = 2;
const MIXED: i32 = 3;

fn vat(invoice: &Validated<'_>) -> Result<Option<fe::ArrayOfAlicIva>, Error> {
    let groups = &invoice.totals.vat_breakdown;
    if groups.is_empty() {
        return Ok(None);
    }
    let mut entries = Vec::with_capacity(groups.len());
    for group in groups {
        entries.push(Nillable::Value(fe::AlicIva {
            id: group.rate as i32,
            base_imp: group.base.decimal()?,
            importe: group.amount.decimal()?,
        }));
    }
    Ok(Some(fe::ArrayOfAlicIva { alic_iva: entries }))
}

fn taxes(invoice: &Validated<'_>) -> Result<Option<fe::ArrayOfTributo>, Error> {
    if invoice.draft.taxes.is_empty() {
        return Ok(None);
    }
    let mut entries = Vec::with_capacity(invoice.draft.taxes.len());
    for (tax, amount) in invoice.draft.taxes.iter().zip(&invoice.totals.tax_amounts) {
        entries.push(Nillable::Value(fe::Tributo {
            id: i16::from(tax.id),
            desc: tax.description.map(str::to_owned),
            base_imp: tax.base.decimal()?,
            alic: Amount::from_cents(u64::from(tax.basis_points))?.decimal()?,
            importe: amount.decimal()?,
        }));
    }
    Ok(Some(fe::ArrayOfTributo { tributo: entries }))
}

fn references(
    invoice: &Validated<'_>,
    number: u32,
) -> Result<(Option<fe::ArrayOfCbteAsoc>, Option<fe::Periodo>), Error> {
    let draft = invoice.draft;
    match draft.associated {
        None => Ok((None, None)),
        Some(Associated::Period { start, end }) => Ok((
            None,
            Some(fe::Periodo {
                fch_desde: Some(start.to_owned()),
                fch_hasta: Some(end.to_owned()),
            }),
        )),
        Some(Associated::Vouchers(originals)) => {
            let mut entries = Vec::with_capacity(originals.len());
            for original in originals {
                if draft.voucher == original.voucher
                    && draft.point_of_sale == original.point_of_sale
                    && number == original.number
                {
                    return Err(Error::new("CbtesAsoc", "10060 prohibits self references"));
                }
                entries.push(Nillable::Value(fe::CbteAsoc {
                    tipo: original.voucher as i32,
                    pto_vta: i32::try_from(original.point_of_sale)
                        .map_err(|_| Error::new("CbteAsoc.PtoVta", "out of range"))?,
                    nro: original.number.into(),
                    cuit: Some(original.issuer.as_str().to_owned()),
                    cbte_fch: Some(original.issue_date.to_owned()),
                }));
            }
            Ok((Some(fe::ArrayOfCbteAsoc { cbte_asoc: entries }), None))
        }
    }
}

pub(super) fn detail(
    invoice: &Validated<'_>,
    number: u32,
    submission_date: &str,
) -> Result<fe::FeCaeDetRequest, Error> {
    if !(1..=MAX_NUMBER).contains(&number) {
        return Err(Error::new(
            "CbteDesde",
            "10008 requires a number from 1 to 99999999",
        ));
    }
    let submitted = validation::date(submission_date, "submission_date")?;
    if invoice
        .quote_cutoff
        .is_some_and(|cutoff| cutoff != submitted.min(invoice.date))
    {
        return Err(Error::new(
            "FchCotiz",
            "recheck the quote for the new reference date",
        ));
    }
    let draft = invoice.draft;
    let (concepto, period, window) = match draft.concept {
        Concept::Goods => (GOODS, None, GOODS_WINDOW_DAYS),
        Concept::Services(p) => (SERVICES, Some(p), SERVICES_WINDOW_DAYS),
        Concept::Mixed(p) => (MIXED, Some(p), SERVICES_WINDOW_DAYS),
    };
    if (submitted - invoice.date).whole_days().abs() > window
        || (period.is_none() && submitted.month() != invoice.date.month())
    {
        return Err(Error::new("CbteFch", "outside the WSFE 10016 issue window"));
    }
    let (cbtes_asoc, periodo_asoc) = references(invoice, number)?;
    let totals = &invoice.totals;
    let item = fe::FeCaeDetRequest {
        concepto,
        doc_tipo: invoice.buyer.document_type(),
        doc_nro: invoice.buyer.document_number(),
        cbte_desde: number.into(),
        cbte_hasta: number.into(),
        cbte_fch: Some(draft.issue_date.to_owned()),
        imp_total: totals.total.decimal()?,
        imp_tot_conc: totals.non_taxable.decimal()?,
        imp_neto: totals.net.decimal()?,
        imp_op_ex: totals.exempt.decimal()?,
        imp_trib: totals.taxes.decimal()?,
        imp_iva: totals.vat.decimal()?,
        fch_serv_desde: period.map(|p| p.start.to_owned()),
        fch_serv_hasta: period.map(|p| p.end.to_owned()),
        fch_vto_pago: period.map(|p| p.payment_due.to_owned()),
        mon_id: Some(draft.currency.code().to_owned()),
        mon_cotiz: invoice.quote.clone(),
        can_mis_mon_ext: match draft.currency {
            Currency::Pesos => None,
            Currency::Foreign { .. } => Some("N".to_owned()),
            Currency::SameForeignCurrency(_) => Some("S".to_owned()),
        },
        condicion_iva_receptor_id: Some(invoice.status as i32),
        cbtes_asoc,
        tributos: taxes(invoice)?,
        iva: vat(invoice)?,
        opcionales: invoice.options.as_ref().map(|group| group.fields().clone()),
        compradores: invoice.buyers.clone(),
        periodo_asoc,
        actividades: invoice.activities.clone(),
    };
    Ok(item)
}

pub(super) fn build(
    invoice: &Validated<'_>,
    number: u32,
    submission_date: &str,
) -> Result<fe::FeCaeSolicitar, Error> {
    let draft = invoice.draft;
    let item = detail(invoice, number, submission_date)?;
    Ok(fe::FeCaeSolicitar {
        fe_cae_req: Some(fe::FeCaeRequest {
            fe_cab_req: Some(fe::FeCaeCabRequest {
                cant_reg: 1,
                pto_vta: i32::try_from(draft.point_of_sale)
                    .map_err(|_| Error::new("PtoVta", "out of range"))?,
                cbte_tipo: draft.voucher as i32,
            }),
            fe_det_req: Some(fe::ArrayOfFecaeDetRequest {
                fe_cae_det_request: vec![item.into()],
            }),
        }),
    })
}
