use super::*;

#[test]
fn review_distinguishes_imported_concepts_and_masks_recipient_numbers() {
    let mut sale = original();
    for (code, label) in [
        (1, "Productos"),
        (2, "Servicios"),
        (3, "Productos y servicios"),
    ] {
        sale["concept"] = code.into();
        let lines = view::invoice(&sale);
        assert!(lines[0].ends_with(label));
        assert!(lines[1].contains("DNI"));
        assert!(!lines[1].contains("12345678"));
    }
    sale["document_type"] = 99.into();
    sale["document_number"] = 0.into();
    assert!(view::invoice(&sale)[1].contains("Sin identificar"));
}

#[test]
fn export_review_includes_the_service_category_and_the_export_id() {
    for (example, category) in [
        ("E-goods", "Bienes"),
        ("E", "Servicios"),
        ("E-other", "Otras exportaciones"),
    ] {
        let req = crate::app::example_invoice(example).unwrap();
        let lines = view::invoice(&req);
        assert!(
            lines
                .iter()
                .any(|line| line.contains(category) && line.contains("ID 1"))
        );
        assert!(!lines.join(" ").contains("FICTICIO"));
    }
}
