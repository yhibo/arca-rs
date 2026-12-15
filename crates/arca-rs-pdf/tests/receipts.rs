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
fn section_indexes_apply_to_logical_lines_only_on_a4() {
    let wrapped = "W".repeat(200);
    let lines = [wrapped.as_str(), "Cliente", "TOTAL PES 100.00", "CAE"];
    let plain = Print::draft("Ejemplo").lines(&lines);
    let marked = plain.clone().emphasize_lines(&[1, 1]);
    let a4 = marked.render(Paper::A4).unwrap();
    assert_eq!(
        a4,
        plain
            .clone()
            .emphasize_lines(&[1])
            .render(Paper::A4)
            .unwrap()
    );
    let baseline = plain.render(Paper::A4).unwrap();
    assert_eq!(
        occurrences(&a4, b"/Display "),
        occurrences(&baseline, b"/Display ") + 1
    );
    assert_eq!(occurrences(&a4, b"W"), occurrences(&baseline, b"W"));
    assert_eq!(occurrences(&a4, b"TOTAL PES 100.00"), 1);
    assert_eq!(occurrences(&a4, b"/QR Do"), 0);
    for paper in [Paper::Roll58, Paper::Roll80] {
        assert_eq!(plain.render(paper).unwrap(), marked.render(paper).unwrap());
    }

    let mut output = Vec::new();
    assert_eq!(
        marked.lines(&["One"]).write_to(Paper::A4, &mut output),
        Err(Error::Field("emphasize_lines"))
    );
    assert!(output.is_empty());
}

#[test]
fn full_a4_page_fits_a_logo_dense_sections_and_the_approved_total() {
    let doc = data();
    // Four issuer fields, 25 wide section rows and three authorization rows.
    let wide = "@".repeat(72);
    let lines = [wide.as_str(); 25];
    let indexes: Vec<_> = (0..lines.len()).collect();
    let pdf = Print::new(&doc, "Ejemplo")
        .margin_mm(20)
        .logo(Logo {
            width: 1,
            height: 1,
            pixels: &[127],
        })
        .lines(&lines)
        .emphasize_lines(&indexes)
        .render(Paper::A4)
        .unwrap();
    assert_eq!(occurrences(&pdf, wide.as_bytes()), lines.len());
    assert_eq!(occurrences(&pdf, b"Hoja 1 / 1"), 1);
    assert_eq!(occurrences(&pdf, b"/Logo Do"), 1);
    assert_eq!(occurrences(&pdf, b"/QR Do"), 1);
    assert_eq!(occurrences(&pdf, b"TOTAL PES 120.05"), 1);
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
