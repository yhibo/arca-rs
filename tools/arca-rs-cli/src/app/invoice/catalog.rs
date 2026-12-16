//! Offline discovery and runnable, fictitious JSON. Availability for a
//! particular issuer must still be checked against the live service.
use super::{BAD, EXAMPLE_BUYER, EXAMPLE_CBU, EXAMPLE_DNI, Result, Value, billing, home, json};
use time::{Duration, macros::format_description};

pub fn types() -> Value {
    let rows: Vec<_> = billing::VOUCHERS
        .iter()
        .map(|&(id, class, name)| {
            let service = if billing::export_kind(id) {
                "wsfexv1"
            } else {
                "wsfev1"
            };
            json!({"id":id,"class":class,"name":name,"service":service})
        })
        .collect();
    json!({"title":"Tipos de comprobante admitidos", "count":rows.len(),"rows":rows,
      "message":"Generá una plantilla con arca invoice example CÓDIGO. La habilitación depende del emisor y del servicio."})
}

pub fn example(kind: &str) -> Result<Value> {
    match kind {
        "batch" => {
            let first = example("C")?;
            let mut second = first.clone();
            second["number"] = 2.into();
            second["lines"][0]["description"] = "Segunda muestra".into();
            return Ok(json!([first, second]));
        }
        "E-goods" | "E-other" => {
            let mut sample = example("E")?;
            let goods = kind == "E-goods";
            let code = if goods { 1 } else { 4 };
            sample["concept"] = code.into();
            let info = &mut sample["export"];
            info["export_type"] = code.into();
            if goods {
                info["incoterms"] = "FOB".into();
                info["incoterms_description"] = "Puerto de prueba".into();
                info["permits"] = json!([]);
                info.as_object_mut().ok_or(BAD)?.remove("payment_date");
            }
            return Ok(sample);
        }
        "B-foreign" => {
            let mut sample = example("B")?;
            sample["foreign"] =
                json!({"currency":"DOL","rate":"1000.123456","same_currency":true,"closures":[]});
            return Ok(sample);
        }
        _ => {}
    }
    let kind = super::shortcut(kind).unwrap_or(kind);
    let (typ, doc, num, vat, rate) = match kind {
        "C" | "c" | "11" => (11, 96, EXAMPLE_DNI, 5, "class_c"),
        "B" | "b" | "6" => (6, 96, EXAMPLE_DNI, 5, "21"),
        "A" | "a" | "1" => (1, 80, EXAMPLE_BUYER, 1, "21"),
        "FCE" | "fce" | "201" => (201, 80, EXAMPLE_BUYER, 1, "21"),
        "206" => (206, 80, EXAMPLE_BUYER, 4, "21"),
        "211" => (211, 80, EXAMPLE_BUYER, 1, "class_c"),
        "E" | "e" | "19" => (19, 0, 0, 0, "export"),
        _ => {
            let (code, source) = match kind {
                "2" => (2, "1"),
                "3" => (3, "1"),
                "4" => (4, "1"),
                "7" => (7, "6"),
                "8" => (8, "6"),
                "9" => (9, "6"),
                "12" => (12, "11"),
                "13" => (13, "11"),
                "15" => (15, "11"),
                "20" => (20, "19"),
                "21" => (21, "19"),
                "202" => (202, "201"),
                "203" => (203, "201"),
                "207" => (207, "206"),
                "208" => (208, "206"),
                "212" => (212, "211"),
                "213" => (213, "211"),
                _ => {
                    return Err(
                        "Elegí un tipo de arca invoice types o usá arca invoice example batch."
                            .into(),
                    );
                }
            };
            let mut document = example(source)?;
            document["voucher_type"] = json!(code);
            // Receipts use the same example buyer as their invoice class,
            // but do not refer to an original voucher.
            if matches!(code, 4 | 9 | 15) {
                return Ok(document);
            }
            let source_type = source.parse::<u16>().map_err(|_| BAD)?;
            let issue_date = document["issue_date"].clone();
            document["originals"] = json!([{
                "voucher_type":source_type, "point_of_sale":1,
                "number":1, "issue_date":issue_date,
            }]);
            if billing::export_kind(code) {
                document["export"]["id"] = 2.into();
                document["export"]
                    .as_object_mut()
                    .ok_or(BAD)?
                    .remove("payment_date");
            } else if document["credit"].is_object() {
                document.as_object_mut().ok_or(BAD)?.remove("credit");
                document["credit_note"] = json!({"annulment":false});
            }
            return Ok(document);
        }
    };
    let date = home::today();
    let due = (home::now() + Duration::days(30))
        .format(format_description!("[year][month][day]"))
        .map_err(|_| BAD)?;
    let mut data = json!({"voucher_type":typ,"point_of_sale":1,"number":1,"issue_date":date,"issuer_name":"Taller Demo","customer_name":"Cliente de prueba","document_type":doc,"document_number":num,"vat_status":vat,"lines":[{"description":"Muestra","quantity":1,"unit_price":"100.00","vat":rate}]});
    if matches!(typ, 201 | 206 | 211) {
        data["credit"] = json!({"due":due,"cbu":EXAMPLE_CBU,"channel":"ADC","owner_verified":true,"no_delivery_notes":true});
    }
    if typ == 19 {
        data["concept"] = 2.into();
        data["export"] = json!({"id":1,"destination":212,"language":1,"customer_id":"FICTICIO","address":"Simulada","payment":"Transferencia","payment_date":due,"currency":"DOL","rate":"1000.00","unit":7});
    }
    Ok(data)
}
