//! Render only a local draft or an authorization bound to its environment.
//! WSFE reports totals, not line descriptions. Those come from the bound local request.
use super::*;
use arca_rs_documents::{Authorization, Document, DocumentData, Recipient};
use arca_rs_invoicing::VatRate;
use arca_rs_pdf::{
    Paper,
    invoice::{Invoice, Row, Status, recipient_label},
};

const PRINT_ERROR: &str = "No se pudo representar el comprobante en PDF.";
// Local UTF-8 byte budgets keep each extra field short on thermal paper.
pub(super) const TERM_LIMIT: usize = 120;
pub(super) const REGISTRATION_LIMIT: usize = 64;
const NOTE_LIMIT: usize = 200;

/// Local, immutable commercial data, never part of the SOAP request.
#[derive(Clone, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PrintDetails {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) issuer_address: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) issuer_vat: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) gross_income: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) activity_start: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) customer_address: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) payment_terms: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) note: Option<String>,
}

impl PrintDetails {
    pub(crate) fn validate(&self) -> Result<()> {
        for (field, limit, error) in [
            (
                &self.issuer_address,
                CUSTOMER_TEXT_LIMIT,
                "Revisá el domicilio del emisor.",
            ),
            (
                &self.issuer_vat,
                TERM_LIMIT,
                "Revisá la condición de IVA del emisor.",
            ),
            (
                &self.gross_income,
                REGISTRATION_LIMIT,
                "Revisá la inscripción en Ingresos Brutos.",
            ),
            (
                &self.customer_address,
                CUSTOMER_TEXT_LIMIT,
                "Revisá el domicilio del cliente.",
            ),
            (
                &self.payment_terms,
                TERM_LIMIT,
                "Revisá la condición de venta.",
            ),
            (&self.note, NOTE_LIMIT, "Revisá la nota para el PDF."),
        ] {
            if field.as_deref().is_some_and(|s| !text(s, limit)) {
                return Err(error);
            }
        }
        if let Some(start) = &self.activity_start {
            date(start).map_err(|_| "Indicá el inicio de actividades en formato AAAAMMDD.")?;
        }
        Ok(())
    }

    pub(super) fn validate_for(&self, req: &Request) -> Result<()> {
        self.validate()?;
        // Both dates are validated, fixed-width YYYYMMDD values.
        if self
            .activity_start
            .as_ref()
            .is_some_and(|start| start > &req.issue_date)
        {
            return Err("El inicio de actividades no puede ser posterior a la emisión.");
        }
        if req.export.is_some() && (self.customer_address.is_some() || self.payment_terms.is_some())
        {
            return Err(
                "En comprobantes E indicá el domicilio y el pago solo en export.address y export.payment.",
            );
        }
        Ok(())
    }
}

fn label(kind: u16) -> Result<(&'static str, &'static str)> {
    let class = match kind {
        1..=4 | 201..=203 => "A",
        6..=9 | 206..=208 => "B",
        11..=13 | 15 | 211..=213 => "C",
        19..=21 => "E",
        _ => return Err(INVALID_KEY),
    };
    let title = match kind {
        1 | 6 | 11 | 19 => "Factura",
        2 | 7 | 12 | 20 => "Nota de débito",
        3 | 8 | 13 | 21 => "Nota de crédito",
        4 | 9 | 15 => "Recibo",
        201 | 206 | 211 => "Factura de crédito electrónica MiPyME",
        202 | 207 | 212 => "Nota de débito MiPyME",
        203 | 208 | 213 => "Nota de crédito MiPyME",
        _ => return Err(INVALID_KEY),
    };
    Ok((title, class))
}

fn customer_vat(status: i32) -> Result<&'static str> {
    Ok(match status {
        1 => "IVA Responsable Inscripto",
        4 => "IVA Sujeto Exento",
        5 => "Consumidor final",
        6 => "Responsable Monotributo",
        7 => "Sujeto no categorizado",
        8 => "Proveedor del exterior",
        9 => "Cliente del exterior",
        10 => "IVA Liberado Ley 19.640",
        13 => "Monotributista Social",
        15 => "IVA No Alcanzado",
        16 => "Monotributo Trabajador Independiente Promovido",
        _ => return Err(INVALID),
    })
}

fn recipient(req: &Request) -> Result<Recipient> {
    // preview() has already validated the identity against the invoice class.
    match req.document_type {
        80 | 86 | 87 if req.document_number.to_string().len() == 11 => {}
        96 => {}
        99 if req.document_number == 0 => {}
        _ => return Err(INVALID),
    }
    Ok(Recipient {
        document_type: req.document_type,
        document_number: u128::try_from(req.document_number).map_err(|_| PRINT_ERROR)?,
    })
}

fn item(line: &Line, unit: &str) -> Result<Row> {
    let tax = match line.vat.as_str() {
        "class_c" | "export" => String::new(),
        "non_taxable" => "No gravado".into(),
        "exempt" => "Exento".into(),
        rate => format!("{} %", rate.replace('.', ",")),
    };
    Ok(Row {
        description: line.description.clone(),
        quantity: line.quantity.to_string(),
        unit: unit.into(),
        unit_price: line.unit_price.clone(),
        tax,
        amount: line.amount()?.to_string(),
    })
}

// Keep the authoritative, once-rounded amounts per WSFE rate. Summing VAT
// rounded per line can change both a group's tax and the customer disclosure.
fn taxes(invoice: &mut Invoice, payload: &fe::FeCaeSolicitar, consumer: bool) -> Result<()> {
    let (_, row) = response::expected(payload).ok_or(INVALID)?;
    for (label, value) in [
        ("Importe neto gravado", &row.imp_neto),
        ("Importe exento", &row.imp_op_ex),
        ("Importe no gravado", &row.imp_tot_conc),
        ("Otros tributos", &row.imp_trib),
    ] {
        if response::amount(value).ok_or(INVALID)?.cents() > 0 {
            invoice.totals.push((label.into(), value.to_string()));
        }
    }
    if let Some(groups) = &row.iva {
        for group in &groups.alic_iva {
            let Nillable::Value(iva) = group else {
                return Err(INVALID);
            };
            let (_, label) = [
                (VatRate::Zero, "IVA 0%"),
                (VatRate::Percent2_5, "IVA 2,5%"),
                (VatRate::Percent5, "IVA 5%"),
                (VatRate::Percent10_5, "IVA 10,5%"),
                (VatRate::Percent21, "IVA 21%"),
                (VatRate::Percent27, "IVA 27%"),
            ]
            .into_iter()
            .find(|(rate, _)| *rate as i32 == iva.id)
            .ok_or(INVALID)?;
            invoice.totals.push((label.into(), iva.importe.to_string()));
        }
    }
    if consumer {
        invoice
            .notes
            .push("Régimen de Transparencia Fiscal al Consumidor (Ley 27.743)".into());
        invoice.notes.push(format!(
            "IVA Contenido: {} {}",
            invoice.currency,
            row.imp_iva.as_str().replace('.', ",")
        ));
        // This CLI currently accepts no additional taxes. A future extension
        // must classify them before reporting national indirect taxes here.
        if response::amount(&row.imp_trib).ok_or(INVALID)?.cents() == 0 {
            invoice.notes.push(format!(
                "Otros Impuestos Nacionales Indirectos: {} 0,00",
                invoice.currency
            ));
        }
    }
    Ok(())
}

fn day(ymd: &str) -> Result<String> {
    let value = date(ymd)?;
    Ok(format!(
        "{:02}/{:02}/{:04}",
        value.day(),
        value.month() as u8,
        value.year()
    ))
}

fn export_terms(invoice: &mut Invoice, export: &Export) -> Result<()> {
    invoice.customer_id = format!("ID impositivo {}", export.customer_id);
    invoice.customer_vat = "Cliente del exterior".into();
    invoice.customer_address = export.address.clone();
    invoice.payment_terms = export.payment.clone();
    let operation = match export.kind() {
        1 => "Exportación de bienes",
        2 => "Exportación de servicios",
        4 => "Otras exportaciones",
        _ => return Err(INVALID),
    };
    invoice.notes.push(format!(
        "{operation} / destino {} / idioma {}",
        export.destination, export.language
    ));
    if let Some(term) = &export.incoterms {
        invoice.notes.push(format!("Incoterm: {term}"));
        if let Some(description) = &export.incoterms_description {
            invoice.notes.push(description.clone());
        }
    }
    if let Some(permits) = &export.permits {
        if permits.is_empty() {
            invoice.notes.push("Sin despacho previo".into());
        }
        for permit in permits {
            invoice.notes.push(format!(
                "Permiso {} / destino {}",
                permit.id, permit.destination
            ));
        }
    }
    if let Some(due) = &export.payment_date {
        invoice
            .notes
            .push(format!("Vencimiento del pago: {}", day(due)?));
    }
    Ok(())
}

fn notes(invoice: &mut Invoice, req: &Request) -> Result<()> {
    if let Some(s) = &req.service {
        invoice.notes.push(format!(
            "Servicio del {} al {} / pago hasta el {}",
            day(&s.start)?,
            day(&s.end)?,
            day(&s.due)?
        ));
    }
    if let Some(p) = &req.period {
        invoice.notes.push(format!(
            "Período asociado del {} al {}",
            day(&p.start)?,
            day(&p.end)?
        ));
    }
    for r in &req.originals {
        invoice.notes.push(format!(
            "Asociado {:03} {:05}-{:08} del {}",
            r.voucher_type,
            r.point_of_sale,
            r.number,
            day(&r.issue_date)?
        ));
    }
    if let Some(c) = &req.credit {
        invoice.notes.push(format!(
            "Circulación {} / vence el {}",
            c.channel,
            day(&c.due)?
        ));
    }
    if let Some(note) = &req.credit_note {
        invoice.notes.push(
            if note.annulment {
                "Anulación total de FCE"
            } else {
                "Ajuste de FCE"
            }
            .into(),
        );
    }
    if let Some(note) = req.print.as_ref().and_then(|info| info.note.as_deref()) {
        invoice.notes.push(format!("Nota: {note}"));
    }
    Ok(())
}

pub(super) fn invoice(environment: Environment, issuer: i64, req: &Request) -> Result<Invoice> {
    let (summary, details) = preview(environment, issuer, req)?;
    let (title, class) = label(req.voucher_type)?;
    let info = req.print.clone().unwrap_or_default();
    let unit = req
        .export
        .as_ref()
        .map_or_else(|| "u.".into(), |e| e.unit.to_string());
    let mut invoice = Invoice {
        title: title.into(),
        class: class.into(),
        voucher_type: req.voucher_type,
        point_of_sale: req.point_of_sale,
        number: req.number,
        issue_date: req.issue_date.clone(),
        issuer_cuit: issuer.to_string(),
        issuer_name: req.issuer_name.clone(),
        issuer_address: info.issuer_address.unwrap_or_default(),
        issuer_vat: info.issuer_vat.unwrap_or_default(),
        gross_income: info.gross_income.unwrap_or_default(),
        activity_start: info.activity_start.unwrap_or_default(),
        customer_name: req.customer_name.clone(),
        customer_address: info.customer_address.unwrap_or_default(),
        payment_terms: info.payment_terms.unwrap_or_default(),
        currency: summary.currency,
        exchange_rate: req
            .export
            .as_ref()
            .map(|e| e.rate.as_str())
            .or_else(|| req.foreign.as_ref().map(|f| f.rate.as_str()))
            .unwrap_or("1")
            .into(),
        total: summary.total,
        items: req
            .lines
            .iter()
            .map(|line| item(line, &unit))
            .collect::<Result<_>>()?,
        ..Invoice::default()
    };
    if let Some(export) = &req.export {
        export_terms(&mut invoice, export)?;
    } else {
        invoice.customer_id = recipient_label(recipient(req)?);
        invoice.customer_vat = customer_vat(req.vat_status)?.into();
        if let Some(info) = &req.foreign {
            invoice.notes.push(
                if info.same_currency {
                    "Pago en la misma moneda"
                } else {
                    "Pago en otra moneda"
                }
                .into(),
            );
        }
        if req.vat_status == 5 {
            invoice.notes.push("A CONSUMIDOR FINAL".into());
        }
        invoice.notes.push(
            match req.concept {
                1 => "Concepto: Productos",
                2 => "Concepto: Servicios",
                3 => "Concepto: Productos y servicios",
                _ => return Err(INVALID),
            }
            .into(),
        );
        if matches!(class, "A" | "B") {
            taxes(
                &mut invoice,
                details.as_ref().ok_or(INVALID)?,
                class == "B" && req.vat_status == 5,
            )?;
        }
    }
    notes(&mut invoice, req)?;
    Ok(invoice)
}

pub fn draft(issuer: i64, req: &Request, paper: Paper) -> Result<Vec<u8>> {
    invoice(Environment::Homologation, issuer, req)?
        .render(paper, Status::Draft)
        .map_err(|_| PRINT_ERROR)
}

pub(super) fn approved_document<'a>(
    environment: Environment,
    issuer: i64,
    req: &Request,
    outcome: &'a Outcome,
) -> Result<(Document, Invoice, &'a str)> {
    let (cae, expires) = outcome.verify(environment, issuer, req)?;
    let invoice = invoice(environment, issuer, req)?;
    // ARCA QR v1: include both recipient fields only where applicable.
    // Match InvoiceC::document for unidentified consumers.
    let recipient = if req.export.is_some() || req.document_type == 99 {
        None
    } else {
        Some(recipient(req)?)
    };
    let document = Document::new(DocumentData {
        issue_date: &invoice.issue_date,
        issuer_cuit: &invoice.issuer_cuit,
        point_of_sale: invoice.point_of_sale,
        voucher_type: invoice.voucher_type,
        voucher_number: invoice.number,
        amount: &invoice.total,
        currency: &invoice.currency,
        exchange_rate: &invoice.exchange_rate,
        recipient,
        authorization: Authorization::Cae(cae),
    })
    .map_err(|_| PRINT_ERROR)?;
    Ok((document, invoice, expires))
}

/// Reprint from a trusted, locally saved approval. A checksum prevents
/// accidental cross-environment reuse. It does not authenticate a modified archive.
pub fn pdf_for(
    environment: Environment,
    issuer: i64,
    req: &Request,
    outcome: &Outcome,
    paper: Paper,
) -> Result<Vec<u8>> {
    let (document, invoice, expires) = approved_document(environment, issuer, req, outcome)?;
    let status = match environment {
        Environment::Homologation => Status::Homologation {
            document: &document,
            expires,
        },
        Environment::Production => Status::Production {
            document: &document,
            expires,
        },
    };
    invoice.render(paper, status).map_err(|_| PRINT_ERROR)
}

/// The only accepted input is the paper size. The public QR v1 example
/// cannot be combined with an operator's profile, draft or saved receipt.
/// <https://www.arca.gob.ar/fe/qr/documentos/QRespecificaciones.pdf>
pub(crate) fn sample(paper: Paper) -> Result<Vec<u8>> {
    const ISSUER: i64 = 30_000_000_007;
    const CUSTOMER: i64 = 20_000_000_001;
    const CUSTOMER_TYPE: u16 = 80;
    const ISSUE: &str = "20201013";
    let document = Document::new(DocumentData {
        issue_date: ISSUE,
        issuer_cuit: &ISSUER.to_string(),
        point_of_sale: 10,
        voucher_type: 1,
        voucher_number: 94,
        amount: "12100",
        currency: "DOL",
        exchange_rate: "65",
        recipient: Some(Recipient {
            document_type: CUSTOMER_TYPE,
            document_number: CUSTOMER as u128,
        }),
        authorization: Authorization::Cae("70417054367476"),
    })
    .map_err(|_| PRINT_ERROR)?;
    let data = document.data();
    let product = |description: &str, quantity, price: &str| Line {
        description: description.into(),
        quantity,
        unit_price: price.into(),
        vat: "21".into(),
    };
    let req = Request {
        issuer_name: "Imprenta del Sur S.R.L.".into(),
        customer_name: "Estudio Horizonte".into(),
        point_of_sale: data.point_of_sale,
        voucher_type: data.voucher_type,
        number: data.voucher_number,
        issue_date: ISSUE.into(),
        document_type: CUSTOMER_TYPE,
        document_number: CUSTOMER,
        identification_not_required: false,
        vat_status: 1,
        concept: goods(),
        lines: vec![
            product("Catálogos A4 de 32 páginas a color", 2500, "2.40"),
            product("Carpetas con solapa y laminado mate", 1000, "2.50"),
            product("Cajas de presentación troqueladas", 500, "3.00"),
        ],
        print: Some(PrintDetails {
            issuer_address: Some("Av. del Papel 1240, Córdoba".into()),
            issuer_vat: Some("IVA Responsable Inscripto".into()),
            gross_income: Some("30-00000000-7".into()),
            activity_start: Some("20160401".into()),
            customer_address: Some("Pasaje de la Tinta 321, Córdoba".into()),
            payment_terms: Some("Transferencia bancaria".into()),
            note: None,
        }),
        foreign: Some(Foreign {
            currency: data.currency.into(),
            rate: data.exchange_rate.into(),
            same_currency: false,
            closures: vec![],
        }),
        service: None,
        originals: vec![],
        period: None,
        credit: None,
        credit_note: None,
        export: None,
    };
    let mut example = invoice(Environment::Homologation, ISSUER, &req)?;
    example
        .notes
        .push("Equivalente en pesos: $ 786.500,00".into());
    example
        .render(
            paper,
            Status::Sample {
                document: &document,
                expires: "2020-10-23",
            },
        )
        .map_err(|_| PRINT_ERROR)
}
