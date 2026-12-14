//! Test representations only. Drafts deliberately omit authorization and QR.
//! WSFE reports totals, not line descriptions. Those come from the bound local request.
use super::*;
use arca_rs_documents::{Authorization, Document, DocumentData, Recipient};
use arca_rs_pdf::{Paper, Print};

const PRINT_ERROR: &str = "No se pudo representar el comprobante en PDF.";
const NO_VALIDITY: &str = "SIN VALIDEZ FISCAL";

fn label(kind: u16) -> Result<&'static str> {
    Ok(match kind {
        1 => "Factura A",
        2 => "Nota de débito A",
        3 => "Nota de crédito A",
        4 => "Recibo A",
        6 => "Factura B",
        7 => "Nota de débito B",
        8 => "Nota de crédito B",
        9 => "Recibo B",
        11 => "Factura C",
        12 => "Nota de débito C",
        13 => "Nota de crédito C",
        15 => "Recibo C",
        19 => "Factura E de servicios",
        20 => "Nota de débito E de servicios",
        21 => "Nota de crédito E de servicios",
        201 => "Factura de crédito electrónica MiPyME A",
        202 => "Nota de débito MiPyME A",
        203 => "Nota de crédito MiPyME A",
        206 => "Factura de crédito electrónica MiPyME B",
        207 => "Nota de débito MiPyME B",
        208 => "Nota de crédito MiPyME B",
        211 => "Factura de crédito electrónica MiPyME C",
        212 => "Nota de débito MiPyME C",
        213 => "Nota de crédito MiPyME C",
        _ => return Err(INVALID_KEY),
    })
}

fn lines(issuer: i64, req: &Request, simulation: bool) -> Result<Vec<String>> {
    // A separate line remains legible even on the 58 mm roll. The footer
    // repeats the warning alongside the last page's authorization and QR.
    let mut rows = vec![NO_VALIDITY.to_owned(), label(req.voucher_type)?.to_owned()];
    if simulation {
        rows.push(format!("CUIT {issuer}"));
        rows.push(format!(
            "Tipo {:03}  {:05}-{:08}",
            req.voucher_type, req.point_of_sale, req.number
        ));
        rows.push(format!("Fecha {}", req.issue_date));
    }
    rows.push(format!("Cliente: {}", req.customer_name));
    if let Some(export) = &req.export {
        rows.push(format!("ID impositivo: {}", export.customer_id));
        rows.push(format!(
            "Destino {} / {}",
            export.destination, export.address
        ));
        if let Some(due) = &export.payment_date {
            rows.push(format!("Pago: {} / {due}", export.payment));
        } else {
            rows.push(format!("Forma de pago: {}", export.payment));
        }
        rows.push(format!(
            "Unidad: {} / idioma: {}",
            export.unit, export.language
        ));
    } else {
        if simulation {
            rows.push(format!(
                "Receptor {} / {}",
                req.document_type, req.document_number
            ));
        }
        rows.push(format!(
            "Condición IVA: {} / concepto: {}",
            req.vat_status, req.concept
        ));
    }
    if let Some(s) = &req.service {
        rows.push(format!(
            "Servicio {} a {} / vence {}",
            s.start, s.end, s.due
        ));
    }
    if let Some(p) = &req.period {
        rows.push(format!("Período asociado {} a {}", p.start, p.end));
    }
    for r in &req.originals {
        rows.push(format!(
            "Asociado {:03} {:05}-{:08} del {}",
            r.voucher_type, r.point_of_sale, r.number, r.issue_date
        ));
    }
    if let Some(c) = &req.credit {
        rows.push(format!("Circulación {} / vence {}", c.channel, c.due));
    }
    if let Some(note) = &req.credit_note {
        rows.push(
            if note.annulment {
                "Anulación total de FCE"
            } else {
                "Ajuste de FCE"
            }
            .to_owned(),
        );
    }
    for line in &req.lines {
        let tax = match line.vat.as_str() {
            "class_c" => "Clase C".into(),
            "export" => "Exportación".into(),
            "non_taxable" => "No gravado".into(),
            "exempt" => "Exento".into(),
            rate => format!("IVA {rate}%"),
        };
        rows.push(line.description.clone());
        rows.push(format!(
            "{} x {} = {} / {tax}",
            line.quantity,
            line.unit_price,
            line.amount()?
        ));
    }
    if req.export.is_none() && req.document_type != 99 {
        let (payload, _) = domestic::build(&scope(issuer)?, req, &req.issue_date, None)?;
        let (_, row) = response::expected(&payload).ok_or(INVALID)?;
        rows.push(format!("Neto {} / IVA {}", row.imp_neto, row.imp_iva));
        rows.push(format!(
            "Exento {} / No gravado {}",
            row.imp_op_ex, row.imp_tot_conc
        ));
    }
    Ok(rows)
}

pub fn draft(issuer: i64, req: &Request, paper: Paper) -> Result<Vec<u8>> {
    let summary = validate(issuer, req)?;
    let mut rows = lines(issuer, req, true)?;
    rows.push(format!("TOTAL {} {}", summary.currency, summary.total));
    if let Some(info) = &req.export {
        rows.push(format!("Cotización {}", info.rate));
    }
    let borrowed: Vec<_> = rows.iter().map(String::as_str).collect();
    let heading = format!("SIMULACIÓN LOCAL / {}", req.issuer_name);
    Print::draft(&heading)
        .lines(&borrowed)
        .footer(NO_VALIDITY)
        .render(paper)
        .map_err(|_| PRINT_ERROR)
}

pub fn pdf(issuer: i64, req: &Request, outcome: &Outcome, paper: Paper) -> Result<Vec<u8>> {
    let summary = validate(issuer, req)?;
    let (cae, expires) = outcome.verify(issuer, req)?;
    let recipient = if req.export.is_some() {
        None
    } else {
        Some(Recipient {
            document_type: req.document_type,
            document_number: u128::try_from(req.document_number).map_err(|_| PRINT_ERROR)?,
        })
    };
    let document = Document::new(DocumentData {
        issue_date: &req.issue_date,
        issuer_cuit: &issuer.to_string(),
        point_of_sale: req.point_of_sale,
        voucher_type: req.voucher_type,
        voucher_number: req.number,
        amount: &summary.total,
        currency: &summary.currency,
        exchange_rate: req.export.as_ref().map_or("1", |info| info.rate.as_str()),
        recipient,
        authorization: Authorization::Cae(cae),
    })
    .map_err(|_| PRINT_ERROR)?;
    let mut rows = lines(issuer, req, false)?;
    rows.push(format!("Vto. CAE {expires}"));
    let borrowed: Vec<_> = rows.iter().map(String::as_str).collect();
    let heading = format!("HOMOLOGACIÓN / {}", req.issuer_name);
    Print::new(&document, &heading)
        .lines(&borrowed)
        .footer(NO_VALIDITY)
        .render(paper)
        .map_err(|_| PRINT_ERROR)
}
