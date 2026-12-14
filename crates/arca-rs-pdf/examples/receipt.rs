//! Render the public QR specification example, clearly labelled as a sample.
//! Run with a4, 58 or 80. Add "long" for a multipage triplicate sample.
//! Redirect standard output to a PDF file.

use arca_rs_documents::{Authorization, Document, DocumentData, Recipient};
use arca_rs_pdf::{Copies, Details, Form, Item, Paper, Print};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let paper = match args.next().as_deref() {
        None | Some("a4") => Paper::A4,
        Some("58") => Paper::Roll58,
        Some("80") => Paper::Roll80,
        _ => return Err("expected a4, 58 or 80".into()),
    };
    let doc = Document::new(DocumentData {
        issue_date: "2020-10-13",
        issuer_cuit: "30000000007",
        point_of_sale: 10,
        voucher_type: 1,
        voucher_number: 94,
        amount: "12100",
        currency: "DOL",
        exchange_rate: "65",
        recipient: Some(Recipient {
            document_type: 80,
            document_number: 20_000_000_001,
        }),
        authorization: Authorization::Cae("70417054367476"),
    })?;
    if let Some(mode) = args.next() {
        if mode != "long" || args.next().is_some() {
            return Err("expected optional long mode".into());
        }
        let description = "Servicio con nombre extenso y texto de prueba ".repeat(80);
        let items = [
            Item {
                description: &description,
                hundredths: 1_211_500,
            },
            Item {
                description: "Descuento",
                hundredths: -1_500,
            },
        ];
        let sample = Details {
            issuer: "EJEMPLO SIN VALIDEZ",
            customer: "Cliente de prueba",
            expires: "2020-10-23",
            items: &items,
            form: Form::Domestic,
        };
        let margin = match paper {
            Paper::A4 => 20,
            Paper::Roll58 => 8,
            Paper::Roll80 => 14,
        };
        Print::from_approval(&doc, sample)
            .copies(Copies::Triplicate)
            .margin_mm(margin)
            .footer("Prueba de lectura del código QR")
            .write_to(paper, std::io::stdout().lock())?;
        return Ok(());
    }
    let items = [
        Item {
            description: "Servicio de impresión (ejemplo)",
            hundredths: 1_000_000,
        },
        Item {
            description: "IVA 21%",
            hundredths: 210_000,
        },
    ];
    Print::new(&doc, "EJEMPLO SIN VALIDEZ")
        .items(&items)
        .copies(Copies::Duplicate)
        .footer("Prueba de lectura del código QR")
        .write_to(paper, std::io::stdout().lock())?;
    Ok(())
}
