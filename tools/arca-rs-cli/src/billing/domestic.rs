//! WSFE A/B/C. Build an ordinary draft using the SDK first. Receipts only
//! share invoice arithmetic. Their actual code must pass the live catalog.
use super::*;
mod adjustment;
use arca_rs::{
    Cuit,
    invoice::{Buyer, InvoiceC, Pesos},
};
use arca_rs_invoicing::{
    Associated, Concept, Currency, Draft, Line as Item, Recipient, Reference, ServicePeriod,
    Treatment, Validated, VatRate, VatStatus, Voucher,
    regimes::{Kind, Regime},
    specialized::credit::{Channel, Evidence, InvoiceTerms, Role},
};

const BAD_CREDIT: &str =
    "FCE inválida o sin evidencia vigente de obligación, cuenta y vencimiento.";
const BAD_QUOTE: &str = "WSFE no confirmó la moneda, la fecha hábil o la cotización exacta. Revisá el calendario de cierres y la tasa.";
const MAX_CLOSURES: usize = 366;
const BAD_RECIPIENT: &str = "Revisá la identificación y la condición de IVA del receptor.";
const BAD_RECEIPT: &str = "El catálogo de WSFE no confirmó el recibo para esa fecha.";
const BAD_ORIGINAL: &str = "No se pudo vincular la nota con los originales autorizados.";

fn ordinary(kind: u16) -> Result<Voucher> {
    match kind {
        1 => Ok(Voucher::InvoiceA),
        2 => Ok(Voucher::DebitA),
        3 => Ok(Voucher::CreditA),
        6 => Ok(Voucher::InvoiceB),
        7 => Ok(Voucher::DebitB),
        8 => Ok(Voucher::CreditB),
        11 => Ok(Voucher::InvoiceC),
        12 => Ok(Voucher::DebitC),
        13 => Ok(Voucher::CreditC),
        _ => Err(INVALID_KEY),
    }
}

fn base(kind: u16) -> Result<Voucher> {
    match kind {
        4 | 201 => Ok(Voucher::InvoiceA),
        9 | 206 => Ok(Voucher::InvoiceB),
        15 | 211 => Ok(Voucher::InvoiceC),
        202 => Ok(Voucher::DebitA),
        203 => Ok(Voucher::CreditA),
        207 => Ok(Voucher::DebitB),
        208 => Ok(Voucher::CreditB),
        212 => Ok(Voucher::DebitC),
        213 => Ok(Voucher::CreditC),
        _ => ordinary(kind),
    }
}

fn vat_status(code: i32) -> Result<VatStatus> {
    match code {
        1 => Ok(VatStatus::Registered),
        4 => Ok(VatStatus::Exempt),
        5 => Ok(VatStatus::Consumer),
        6 => Ok(VatStatus::Monotributo),
        7 => Ok(VatStatus::Uncategorized),
        8 => Ok(VatStatus::ForeignSupplier),
        9 => Ok(VatStatus::ForeignCustomer),
        10 => Ok(VatStatus::Released),
        13 => Ok(VatStatus::SocialMonotributo),
        15 => Ok(VatStatus::OutsideScope),
        16 => Ok(VatStatus::PromotedWorker),
        _ => Err(BAD_RECIPIENT),
    }
}

fn treatment(vat: &str) -> Result<Treatment> {
    let rate = match vat {
        "class_c" => return Ok(Treatment::ClassC),
        "non_taxable" => return Ok(Treatment::NonTaxable),
        "exempt" => return Ok(Treatment::Exempt),
        "0" => VatRate::Zero,
        "2.5" => VatRate::Percent2_5,
        "5" => VatRate::Percent5,
        "10.5" => VatRate::Percent10_5,
        "21" => VatRate::Percent21,
        "27" => VatRate::Percent27,
        _ => return Err("Alícuota o tratamiento de IVA inválido."),
    };
    Ok(Treatment::Taxed(rate))
}

fn concept(req: &Request) -> Result<Concept<'_>> {
    let Some(service) = &req.service else {
        return if req.concept == 1 {
            Ok(Concept::Goods)
        } else {
            Err(INVALID)
        };
    };
    let dates = ServicePeriod {
        start: &service.start,
        end: &service.end,
        payment_due: &service.due,
    };
    match req.concept {
        2 => Ok(Concept::Services(dates)),
        3 => Ok(Concept::Mixed(dates)),
        _ => Err(INVALID),
    }
}

fn currency(req: &Request) -> Result<Currency<'_>> {
    let Some(info) = &req.foreign else {
        return Ok(Currency::Pesos);
    };
    if info.currency == "PES"
        || !valid_rate(&info.currency, &info.rate)
        || info.closures.len() > MAX_CLOSURES
        || info.closures.iter().any(|day| date(day).is_err())
    {
        return Err(BAD_QUOTE);
    }
    Ok(if info.same_currency {
        Currency::SameForeignCurrency(&info.currency)
    } else {
        Currency::Foreign {
            code: &info.currency,
            rate: &info.rate,
        }
    })
}

fn with_draft<T>(
    scope: &Scope,
    req: &Request,
    work: impl FnOnce(Validated<'_>) -> Result<T>,
) -> Result<T> {
    let currency = currency(req)?;
    let taxpayer: Cuit;
    let buyer: Buyer;
    let digits = req.document_number.to_string();
    let status = vat_status(req.vat_status)?;
    let recipient = if req.document_type == 80 {
        taxpayer = digits.parse().map_err(|_| BAD_RECIPIENT)?;
        Recipient::Taxpayer(&taxpayer, status)
    } else {
        if status != VatStatus::Consumer {
            return Err(BAD_RECIPIENT);
        }
        buyer = match req.document_type {
            86 => Buyer::cuil(&digits),
            87 => Buyer::cdi(&digits),
            96 => Buyer::dni(u32::try_from(req.document_number).map_err(|_| BAD_RECIPIENT)?),
            _ => return Err(BAD_RECIPIENT),
        }
        .map_err(|_| BAD_RECIPIENT)?;
        Recipient::Consumer(&buyer)
    };
    let items = req
        .lines
        .iter()
        .map(|line| Ok(Item::new(line.amount()?, treatment(&line.vat)?)))
        .collect::<Result<Vec<_>>>()?;
    let references = req
        .originals
        .iter()
        .map(|r| {
            Ok(Reference {
                issuer: &scope.issuer,
                voucher: if req.credit_note.is_some() && matches!(r.voucher_type, 201 | 206 | 211) {
                    base(r.voucher_type)?
                } else {
                    ordinary(r.voucher_type)?
                },
                point_of_sale: r.point_of_sale,
                number: r.number,
                issue_date: &r.issue_date,
                currency: currency.code(),
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let associated = match (references.is_empty(), &req.period) {
        (true, None) => None,
        (false, None) => Some(Associated::Vouchers(&references)),
        (true, Some(p)) => Some(Associated::Period {
            start: &p.start,
            end: &p.end,
        }),
        (false, Some(_)) => return Err(BAD_ORIGINAL),
    };
    let validated = Draft {
        issuer: &scope.issuer,
        recipient,
        voucher: base(req.voucher_type)?,
        point_of_sale: req.point_of_sale,
        issue_date: &req.issue_date,
        concept: concept(req)?,
        currency,
        lines: &items,
        taxes: &[],
        associated,
    }
    .validate()
    .map_err(|_| INVALID)?;
    work(validated)
}

// BCRA SNP3016. Check both independent blocks in offline previews too.
// The SDK repeats this check on the live path with actual registry evidence.
pub(crate) fn valid_cbu(cbu: &str) -> bool {
    const BANK: usize = 8;
    const ACCOUNT: usize = 14;
    const WEIGHTS: [u16; 4] = [3, 1, 7, 9];
    if cbu.len() != BANK + ACCOUNT
        || !cbu.bytes().all(|c| c.is_ascii_digit())
        || cbu.bytes().all(|c| c == b'0')
    {
        return false;
    }
    let (bank, account) = cbu.as_bytes().split_at(BANK);
    [bank, account].into_iter().all(|block| {
        let Some((&check, data)) = block.split_last() else {
            return false;
        };
        let weighted = data
            .iter()
            .rev()
            .zip(WEIGHTS.into_iter().cycle())
            .map(|(b, w)| u16::from(*b - b'0') * w)
            .sum::<u16>();
        (weighted + u16::from(check - b'0')).is_multiple_of(10)
    })
}

fn channel(credit: &Credit) -> Result<Channel> {
    match credit.channel.as_str() {
        "ADC" => Ok(Channel::Adc),
        "SCA" => Ok(Channel::Sca),
        _ => Err(BAD_CREDIT),
    }
}

// Expected representation for read-back only. Never submit a locally built
// FCE. Preflight requests a new SDK plan from dated registry evidence.
fn expected_credit(
    req: &Request,
    credit: &Credit,
    today: &str,
    body: &mut fe::FeCaeRequest,
) -> Result<()> {
    let issued = date(&req.issue_date)?;
    let submitted = date(today)?;
    let delta = (issued - submitted).whole_days();
    if req.document_type != 80
        || !matches!(req.vat_status, 1 | 4 | 6)
        || !(-5..=1).contains(&delta)
        || (delta > 0 && issued.month() != submitted.month())
        || date(&credit.due)? < issued.max(submitted)
        || !credit.owner_verified
        || !credit.no_delivery_notes
        || !valid_cbu(&credit.cbu)
    {
        return Err(BAD_CREDIT);
    }
    channel(credit)?;
    let [Nillable::Value(row)] = body
        .fe_det_req
        .as_mut()
        .ok_or(INVALID)?
        .fe_cae_det_request
        .as_mut_slice()
    else {
        return Err(INVALID);
    };
    if row
        .fch_vto_pago
        .as_ref()
        .is_some_and(|due| due != &credit.due)
    {
        return Err(BAD_CREDIT);
    }
    row.fch_vto_pago = Some(credit.due.clone());
    row.opcionales = Some(fe::ArrayOfOpcional {
        opcional: [("2101", &credit.cbu), ("27", &credit.channel)]
            .into_iter()
            .map(|(id, value)| {
                Nillable::Value(fe::Opcional {
                    id: Some(id.into()),
                    valor: Some(value.clone()),
                })
            })
            .collect(),
    });
    Ok(())
}

pub(super) fn build(
    scope: &Scope,
    req: &Request,
    today: &str,
    originals: Option<&[fe::FeCompConsultarResponse]>,
) -> Result<(fe::FeCaeSolicitar, Amount)> {
    with_draft(scope, req, |draft| {
        if let Some(replies) = originals {
            draft
                .check_originals(scope, replies)
                .map_err(|_| BAD_ORIGINAL)?;
        }
        let on = if req.credit.is_some() || req.credit_note.is_some() {
            &req.issue_date
        } else {
            today
        };
        let mut request = draft.request(req.number, on).map_err(|_| INVALID)?;
        let body = request.fe_cae_req.as_mut().ok_or(INVALID)?;
        body.fe_cab_req.as_mut().ok_or(INVALID)?.cbte_tipo = i32::from(req.voucher_type);
        // Same-currency drafts omit the official quote until confirmed.
        // Use the exact expected rate only for local rendering and read-back.
        // Live submissions always use the SDK's confirmed payload below.
        if let Some(info) = req.foreign.as_ref().filter(|info| info.same_currency) {
            let [Nillable::Value(row)] = body
                .fe_det_req
                .as_mut()
                .ok_or(INVALID)?
                .fe_cae_det_request
                .as_mut_slice()
            else {
                return Err(INVALID);
            };
            row.mon_cotiz = Some(info.rate.parse().map_err(|_| BAD_QUOTE)?);
        }
        if let Some(credit) = &req.credit {
            expected_credit(req, credit, today, body)?;
        }
        if let Some(note) = &req.credit_note {
            adjustment::expected(req, note, today, body)?;
        }
        Ok((request, draft.totals().total))
    })
}

pub(super) fn anonymous(req: &Request, today: &str) -> Result<(Amount, Buyer, Pesos)> {
    // InvoiceC::products_for, same date window and class as WSFE 10016.
    const GOODS_WINDOW: i64 = 5;
    let (issued, on) = (date(&req.issue_date)?, date(today)?);
    if req.voucher_type != 11
        || req.concept != 1
        || req.service.is_some()
        || req.document_type != 99
        || req.document_number != 0
        || req.vat_status != 5
        || !req.originals.is_empty()
        || req.period.is_some()
        || (issued - on).whole_days().abs() > GOODS_WINDOW
        || issued.month() != on.month()
    {
        return Err(
            "El receptor sin identificar requiere factura C de productos, IVA 5 y documento 99/0.",
        );
    }
    let amount = subtotal(req, "class_c")?;
    let total = Pesos::from_centavos(amount.cents()).map_err(|_| INVALID_AMOUNT)?;
    let buyer = if req.identification_not_required {
        Buyer::unidentified_for(&req.issue_date, total).map_err(
            |_| "La fecha o el importe requieren identificar al receptor de la factura C.",
        )?
    } else {
        Buyer::unidentified()
    };
    Ok((amount, buyer, total))
}

pub(super) fn anonymous_invoice(client: &Client, req: &Request, today: &str) -> Result<InvoiceC> {
    let (_, buyer, total) = anonymous(req, today)?;
    InvoiceC::products_for(
        client,
        req.point_of_sale,
        req.number,
        buyer,
        &req.issue_date,
        total,
    )
    .map_err(|_| INVALID)
}

pub(super) fn last_number(
    query: &fe::FeCompUltimoAutorizado,
    reply: fe::FeCompUltimoAutorizadoResponse,
) -> Result<u32> {
    let row = reply.fe_comp_ultimo_autorizado_result.ok_or(LAST_ERROR)?;
    if row.pto_vta != query.pto_vta
        || row.cbte_tipo != query.cbte_tipo
        || row
            .errors
            .as_ref()
            .is_some_and(|errors| !errors.err.is_empty())
    {
        return Err(LAST_ERROR);
    }
    u32::try_from(row.cbte_nro)
        .ok()
        .filter(|n| *n <= MAX_NUMBER)
        .ok_or(LAST_ERROR)
}

pub(super) async fn query(
    client: &Client,
    point: u32,
    kind: u16,
    number: u32,
) -> Result<fe::FeCompConsultarResponse> {
    let req = fe::FeCompConsultar {
        fe_comp_cons_req: Some(fe::FeCompConsultaReq {
            pto_vta: key(point, kind, number)?,
            cbte_tipo: i32::from(kind),
            cbte_nro: i64::from(number),
        }),
    };
    client.execute(&req).await.map_err(|_| READ_ERROR)
}

pub(super) fn receipt(req: &Request, catalog: &fe::FeParamGetTiposCbteResponse) -> Result<()> {
    let regime = match req.voucher_type {
        4 => Regime::OrdinaryA,
        9 => Regime::OrdinaryB,
        15 => {
            // Class C has no A/B legend classification in the SDK.
            let result = catalog
                .fe_param_get_tipos_cbte_result
                .as_ref()
                .filter(|r| r.errors.as_ref().is_none_or(|e| e.err.is_empty()))
                .and_then(|r| r.result_get.as_ref())
                .ok_or(BAD_RECEIPT)?;
            let mut matching = result.cbte_tipo.iter().filter_map(|entry| match entry {
                Nillable::Value(row) if row.id == i32::from(req.voucher_type) => Some(row),
                _ => None,
            });
            let row = matching.next().ok_or(BAD_RECEIPT)?;
            let issued = date(&req.issue_date)?;
            if matching.next().is_some()
                || row.desc.as_deref().is_none_or(|s| s.trim().is_empty())
                || date(row.fch_desde.as_deref().ok_or(BAD_RECEIPT)?)? > issued
                || row
                    .fch_hasta
                    .as_deref()
                    .map(date)
                    .transpose()?
                    .is_some_and(|day| day < issued)
            {
                return Err(BAD_RECEIPT);
            }
            return Ok(());
        }
        _ => return Err(BAD_RECEIPT),
    };
    let code = regime
        .wsfe_code(Kind::Receipt, &req.issue_date, catalog)
        .map_err(|_| BAD_RECEIPT)?;
    if code != i32::from(req.voucher_type) {
        return Err(BAD_RECEIPT);
    }
    Ok(())
}

async fn credit_invoice(
    client: &Client,
    scope: &Scope,
    req: &Request,
    today: &str,
    credit: &Credit,
) -> Result<fe::FeCaeSolicitar> {
    let on = date(today)?.to_string();
    let issued = date(&req.issue_date)?.to_string();
    let buyer = req
        .document_number
        .to_string()
        .parse()
        .map_err(|_| BAD_CREDIT)?;
    let evidence = Evidence::new(scope, Role::Issuer, &on, Instant::now(), PREFLIGHT_LIFETIME)
        .map_err(|_| BAD_CREDIT)?;
    let plan = evidence
        .threshold(&buyer, &issued)
        .map_err(|_| BAD_CREDIT)?;
    let reply = client
        .execute(plan.request(scope, &on).map_err(|_| BAD_CREDIT)?)
        .await
        .map_err(|_| BAD_CREDIT)?;
    confirmed_credit(scope, req, &on, credit, &plan, &reply)
}

pub(super) fn confirmed_credit(
    scope: &Scope,
    req: &Request,
    on: &str,
    credit: &Credit,
    plan: &arca_rs_invoicing::specialized::credit::Plan<
        '_,
        arca_rs::services::wsfecred::ConsultarMontoObligadoRecepcion,
    >,
    reply: &arca_rs::services::wsfecred::ConsultarMontoObligadoRecepcionResponse,
) -> Result<fe::FeCaeSolicitar> {
    with_draft(scope, req, |draft| {
        let terms = InvoiceTerms {
            due: &credit.due,
            registered_owner: &scope.issuer,
            registered_cbu: &credit.cbu,
            channel: channel(credit)?,
            delivery_notes: &[],
        };
        let prepared = plan
            .invoice(reply, &draft, req.number, &terms)
            .map_err(|_| BAD_CREDIT)?;
        Ok(prepared.request(scope, on).map_err(|_| BAD_CREDIT)?.clone())
    })
}

// The SDK owns the preceding-business-day calculation and quote matching.
// Scoped draft borrows cannot cross await, so rebuild the same plan from
// immutable inputs and compare its request before consuming the reply.
fn with_quote<T>(
    scope: &Scope,
    req: &Request,
    today: &str,
    catalog: &fe::FeParamGetTiposMonedasResponse,
    work: impl FnOnce(arca_rs_invoicing::QuotePlan<'_>) -> Result<T>,
) -> Result<T> {
    let info = req.foreign.as_ref().ok_or(BAD_QUOTE)?;
    let closed = info.closures.iter().map(String::as_str).collect::<Vec<_>>();
    with_draft(scope, req, |draft| {
        let plan = draft
            .quote_plan(scope, today, &closed, catalog)
            .map_err(|_| BAD_QUOTE)?;
        work(plan)
    })
}

pub(super) fn quote_request(
    scope: &Scope,
    req: &Request,
    today: &str,
    catalog: &fe::FeParamGetTiposMonedasResponse,
) -> Result<fe::FeParamGetCotizacion> {
    with_quote(scope, req, today, catalog, |plan| {
        plan.request(scope).cloned().map_err(|_| BAD_QUOTE)
    })
}

pub(super) fn quoted_request(
    scope: &Scope,
    req: &Request,
    today: &str,
    catalog: &fe::FeParamGetTiposMonedasResponse,
    query: &fe::FeParamGetCotizacion,
    reply: &fe::FeParamGetCotizacionResponse,
) -> Result<fe::FeCaeSolicitar> {
    let info = req.foreign.as_ref().ok_or(BAD_QUOTE)?;
    with_quote(scope, req, today, catalog, |plan| {
        if plan.request(scope).map_err(|_| BAD_QUOTE)? != query {
            return Err(BAD_QUOTE);
        }
        let checked = plan
            .confirm(scope, &info.rate, reply)
            .map_err(|_| BAD_QUOTE)?;
        let mut payload = checked.request(req.number, today).map_err(|_| BAD_QUOTE)?;
        // Receipts share the base invoice arithmetic but have their own code.
        let header = payload
            .fe_cae_req
            .as_mut()
            .and_then(|p| p.fe_cab_req.as_mut())
            .ok_or(INVALID)?;
        header.cbte_tipo = i32::from(req.voucher_type);
        Ok(payload)
    })
}

pub(super) async fn preflight(
    client: &Client,
    scope: &Scope,
    req: &Request,
    today: &str,
) -> Result<fe::FeCaeSolicitar> {
    let (expected, _) = build(scope, req, today, None)?;
    if let Some(credit) = &req.credit {
        let confirmed = credit_invoice(client, scope, req, today, credit).await?;
        if confirmed != expected {
            return Err(BAD_CREDIT);
        }
        return Ok(confirmed);
    }
    if req.credit_note.is_some() {
        let confirmed = adjustment::preflight(client, scope, req, today).await?;
        if confirmed != expected {
            return Err(BAD_CREDIT);
        }
        return Ok(confirmed);
    }
    if matches!(req.voucher_type, 4 | 9 | 15) {
        let catalog = client
            .execute(&fe::FeParamGetTiposCbte {})
            .await
            .map_err(|_| BAD_RECEIPT)?;
        receipt(req, &catalog)?;
    }
    if !req.originals.is_empty() {
        let mut originals = Vec::with_capacity(req.originals.len());
        for reference in &req.originals {
            originals.push(
                query(
                    client,
                    reference.point_of_sale,
                    reference.voucher_type,
                    reference.number,
                )
                .await?,
            );
        }
        build(scope, req, today, Some(&originals))?;
    }
    if req.foreign.is_some() {
        let catalog = client
            .execute(&fe::FeParamGetTiposMonedas {})
            .await
            .map_err(|_| BAD_QUOTE)?;
        let query = quote_request(scope, req, today, &catalog)?;
        let reply = client.execute(&query).await.map_err(|_| BAD_QUOTE)?;
        return quoted_request(scope, req, today, &catalog, &query, &reply);
    }
    Ok(expected)
}
