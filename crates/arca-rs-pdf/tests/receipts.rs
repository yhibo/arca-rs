//! Synthetic renderer tests. No network, credentials, fonts or external images.
use arca_rs_documents::{Authorization, Document, DocumentData};
use arca_rs_pdf::{Copies, Error, Item, Logo, Paper, Print};
use std::io;

fn data() -> Document {
    Document::new(DocumentData {
        issue_date: "2024-02-29",
        issuer_cuit: "30000000007",
        point_of_sale: 10,
        voucher_type: 1,
        voucher_number: 94,
        amount: "120.05",
        currency: "PES",
        exchange_rate: "1",
        recipient: None,
        authorization: Authorization::Caea("00000000000001"),
    })
    .unwrap()
}

fn occurrences(bytes: &[u8], needle: &[u8]) -> usize {
    bytes.windows(needle.len()).filter(|w| *w == needle).count()
}

#[test]
fn prices_must_match_before_writing() {
    let doc = data();
    let items = [
        Item {
            description: "Servicios",
            hundredths: 13_000,
        },
        Item {
            description: "Descuento",
            hundredths: -995,
        },
    ];
    let mut out = Vec::new();
    let print = Print::new(&doc, "Ejemplo");
    assert_eq!(
        print
            .clone()
            .items(&items[..1])
            .write_to(Paper::A4, &mut out),
        Err(Error::Total)
    );
    assert!(out.is_empty());
    let job = print.items(&items);
    job.write_to(Paper::A4, &mut out).unwrap();
    assert_eq!(job.render(Paper::A4).unwrap(), out);
    assert_eq!(occurrences(&out, b"CAEA 00000000000001"), 1);
    assert_eq!(occurrences(&out, b"TOTAL PES 120.05"), 1);
    assert_eq!(occurrences(&out, b"-9.95"), 1);
    assert_eq!(
        job.write_to(Paper::A4, &mut [0; 1][..]),
        Err(Error::Write(io::ErrorKind::WriteZero))
    );
}

#[test]
fn drafts_have_no_code_or_copies() {
    for medium in [Paper::A4, Paper::Roll58, Paper::Roll80] {
        let pdf = Print::draft("Tienda")
            .copies(Copies::Triplicate)
            .render(medium)
            .unwrap();
        assert_eq!(occurrences(&pdf, b"BORRADOR - SIN VALIDEZ"), 1);
        assert_eq!(occurrences(&pdf, b"/QR"), 0);
        assert_eq!(occurrences(&pdf, b"CAE"), 0);
    }
}

#[test]
fn pages_share_resources_and_keep_copy_labels() {
    let doc = data();
    let lines = ["Av. de la Constitución"; 100];
    let job = Print::new(&doc, "Prueba")
        .copies(Copies::Triplicate)
        .lines(&lines)
        .logo(Logo {
            width: 3,
            height: 1,
            pixels: &[0, 127, 255],
        });
    for paper in [Paper::A4, Paper::Roll58, Paper::Roll80] {
        let pdf = job.render(paper).unwrap();
        assert_eq!(occurrences(&pdf, b"/Subtype /Image"), 2);
        assert_eq!(occurrences(&pdf, b"/QR Do"), 3);
        assert_eq!(occurrences(&pdf, b"/Logo Do"), 3);
        // WinAnsi text with an accented character is a hex PDF string.
        assert_eq!(
            occurrences(&pdf, b"41762E206465206C6120436F6E73746974756369F36E"),
            300
        );
        assert!(occurrences(&pdf, b"TRIPLICADO") > 1);
    }
}

#[test]
fn rejects_unsupported_text_and_oversized_jobs() {
    for txt in ["", "  ", "line\nbreak", "hello\0", "🧾"] {
        assert_eq!(Print::draft(txt).render(Paper::Roll58), Err(Error::Text));
    }
    let data = "x".repeat(131073);
    assert_eq!(Print::draft(&data).render(Paper::Roll58), Err(Error::Limit));
    assert_eq!(
        Print::draft("Demo")
            .logo(Logo {
                width: 2,
                height: 1,
                pixels: &[0]
            })
            .render(Paper::A4),
        Err(Error::Logo)
    );
    let odd = Item {
        description: "only in private output",
        hundredths: i64::MIN,
    };
    let job = Print::draft("PROTECTED DATA").items(std::slice::from_ref(&odd));
    assert!(!format!("{job:?} {odd:?}").contains("private"));
    assert!(!format!("{job:?}").contains("PROTECTED"));
    assert!(job.render(Paper::Roll80).is_ok());
}
