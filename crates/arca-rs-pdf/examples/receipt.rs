//! Render the public QR specification example, clearly labelled as a sample.
//! Run with a4, 58 or 80. Redirect standard output to a PDF file.

use arca_rs_documents::{Authorization, Document, DocumentData, Recipient};
use arca_rs_pdf::{Copies, Item, Paper, Print};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let paper = match std::env::args().nth(1).as_deref() {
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
