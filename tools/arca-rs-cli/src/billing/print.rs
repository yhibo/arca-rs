//! Render only a local draft or an authorization bound to its environment.
//! WSFE reports totals, not line descriptions. Those come from the bound local request.
use super::*;
use arca_rs_documents::{Authorization, Document, DocumentData, Recipient};
use arca_rs_pdf::{Paper, Print};

const PRINT_ERROR: &str = "No se pudo representar el comprobante en PDF.";
const NO_VALIDITY: &str = "SIN VALIDEZ FISCAL";
// Local UTF-8 byte budgets keep each extra field short on thermal paper.
const TERM_LIMIT: usize = 120;
const REGISTRATION_LIMIT: usize = 64;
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
        19 => "Factura E",
        20 => "Nota de débito E",
        21 => "Nota de crédito E",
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

// A line's role is assigned by the formatter. A customer's name or an item
// description that happens to look like a total is still ordinary content.
#[derive(Default)]
pub(super) struct ReceiptLines {
    pub(super) text: Vec<String>,
    sections: Vec<usize>,
}

impl ReceiptLines {
    fn push(&mut self, line: String) {
        self.text.push(line);
    }

    fn section(&mut self, line: String) {
        self.sections.push(self.text.len());
        self.push(line);
    }

    fn render(&self, job: Print<'_>, paper: Paper) -> Result<Vec<u8>> {
        let borrowed: Vec<_> = self.text.iter().map(String::as_str).collect();
        job.lines(&borrowed)
            .emphasize_lines(&self.sections)
            .render(paper)
            .map_err(|_| PRINT_ERROR)
    }
}

fn lines(
    environment: Environment,
    issuer: i64,
    req: &Request,
    simulation: bool,
    paper: Paper,
) -> Result<(Summary, ReceiptLines)> {
    let (summary, details) = preview(environment, issuer, req)?;
    let mut rows = ReceiptLines::default();
    // Repeat the test warning beside the QR, even on a 58 mm roll.
    if environment == Environment::Homologation {
        rows.push(NO_VALIDITY.to_owned());
    }
    rows.section(label(req.voucher_type)?.to_owned());
    if simulation {
        rows.push(format!("CUIT {issuer}"));
        rows.push(format!(
            "Tipo {:03}  {:05}-{:08}",
            req.voucher_type, req.point_of_sale, req.number
        ));
        rows.push(format!("Fecha {}", req.issue_date));
    }
    if let Some(info) = &req.print {
        if let Some(address) = &info.issuer_address {
            rows.push(format!("Domicilio emisor: {address}"));
        }
        if let Some(vat) = &info.issuer_vat {
            rows.push(format!("IVA emisor: {vat}"));
        }
        if let Some(registration) = &info.gross_income {
            rows.push(format!("Ingresos Brutos: {registration}"));
        }
        if let Some(start) = &info.activity_start {
            rows.push(format!("Inicio de actividades: {start}"));
        }
    }
    rows.section(format!("Cliente: {}", req.customer_name));
    if let Some(info) = &req.print {
        if let Some(address) = &info.customer_address {
            rows.push(format!("Domicilio cliente: {address}"));
        }
        if let Some(terms) = &info.payment_terms {
            rows.push(format!("Condición de venta: {terms}"));
        }
    }
    if let Some(export) = &req.export {
        rows.push(
            match export.kind() {
                1 => "Exportación de bienes",
                2 => "Exportación de servicios",
                4 => "Otras exportaciones",
                _ => return Err(INVALID),
            }
            .into(),
        );
        if let Some(term) = &export.incoterms {
            rows.push(format!("Incoterm: {term}"));
            if let Some(description) = &export.incoterms_description {
                rows.push(description.clone());
            }
        }
        if let Some(permits) = &export.permits {
            if permits.is_empty() {
                rows.push("Sin despacho previo".into());
            }
            for permit in permits {
                rows.push(format!(
                    "Permiso {} / destino {}",
                    permit.id, permit.destination
                ));
            }
        }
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
        if let Some(info) = &req.foreign {
            rows.push(
                if info.same_currency {
                    "Pago en la misma moneda"
                } else {
                    "Pago en otra moneda"
                }
                .into(),
            );
        }
        if req.vat_status == 5 {
            rows.push("A CONSUMIDOR FINAL".into());
        }
        if simulation || req.document_type == 99 {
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
    if paper == Paper::A4 {
        rows.section("Detalle".into());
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
    if let Some(payload) = details {
        let (_, row) = response::expected(&payload).ok_or(INVALID)?;
        rows.push(format!("Neto {} / IVA {}", row.imp_neto, row.imp_iva));
        rows.push(format!(
            "Exento {} / No gravado {}",
            row.imp_op_ex, row.imp_tot_conc
        ));
    }
    if let Some(note) = req.print.as_ref().and_then(|info| info.note.as_deref()) {
        rows.push(format!("Nota: {note}"));
    }
    Ok((summary, rows))
}

fn exchange_rate(req: &Request) -> Option<&str> {
    req.export
        .as_ref()
        .map(|info| info.rate.as_str())
        .or_else(|| req.foreign.as_ref().map(|info| info.rate.as_str()))
}

pub fn draft(issuer: i64, req: &Request, paper: Paper) -> Result<Vec<u8>> {
    let (summary, mut rows) = lines(Environment::Homologation, issuer, req, true, paper)?;
    rows.section(format!("TOTAL {} {}", summary.currency, summary.total));
    if let Some(rate) = exchange_rate(req) {
        rows.push(format!("Cotización {rate}"));
    }
    let heading = format!("SIMULACIÓN LOCAL / {}", req.issuer_name);
    rows.render(Print::draft(&heading).footer(NO_VALIDITY), paper)
}

pub(super) fn approved_document(
    environment: Environment,
    issuer: i64,
    req: &Request,
    outcome: &Outcome,
    paper: Paper,
) -> Result<(Document, ReceiptLines)> {
    let (cae, expires) = outcome.verify(environment, issuer, req)?;
    let (summary, mut rows) = lines(environment, issuer, req, false, paper)?;
    // ARCA QR v1: include both recipient fields only where applicable.
    // Match InvoiceC::document for unidentified consumers.
    let recipient = if req.export.is_some() || req.document_type == 99 {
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
        exchange_rate: exchange_rate(req).unwrap_or("1"),
        recipient,
        authorization: Authorization::Cae(cae),
    })
    .map_err(|_| PRINT_ERROR)?;
    rows.push(format!("Vto. CAE {expires}"));
    Ok((document, rows))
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
    let (document, rows) = approved_document(environment, issuer, req, outcome, paper)?;
    let heading;
    let job = match environment {
        Environment::Homologation => {
            heading = format!("HOMOLOGACIÓN / {}", req.issuer_name);
            Print::new(&document, &heading).footer(NO_VALIDITY)
        }
        Environment::Production => Print::new(&document, &req.issuer_name),
    };
    rows.render(job, paper)
}
