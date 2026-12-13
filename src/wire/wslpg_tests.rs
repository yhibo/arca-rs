//! WSLPG uses the same unqualified oReturn tag for xs:all and xs:sequence.
use super::decode;
use crate::{Error, Operation, http, services::wslpg};

fn settlement_response(body: &str) -> Result<wslpg::LsgConsultarXCoeResponse, Error> {
    response::<wslpg::LsgConsultarXCoe>("lsgConsultarXCoeResp", body)
}

fn response<R: Operation>(name: &str, body: &str) -> Result<R::Response, Error> {
    let xml = format!(
        "<s:Envelope xmlns:s='{}' xmlns:m='http://serviciosjava.afip.gob.ar/wslpg/'>\
         <s:Body><m:{name}><oReturn>{body}</oReturn></m:{name}></s:Body></s:Envelope>",
        http::SOAP
    );
    decode(&xml, R::ROUTE.service.namespace, R::ROUTE.output)
}

#[test]
fn settlement_sequence_keeps_all_rows_in_source_order() {
    // Both a three-row permutation and a page exceeding the bounded xs:all
    // buffer must work. LsgConsultaReturnType allows unbounded liquidaciones.
    for count in [3, 40] {
        let mut rows = String::new();
        for number in 1..=count {
            use std::fmt::Write;
            write!(
                rows,
                "<liquidaciones><autorizacion><ptoEmision>1</ptoEmision>\
                    <nroOrden>{number}</nroOrden></autorizacion></liquidaciones>"
            )
            .unwrap();
        }
        let result = settlement_response(&rows).unwrap();
        let numbers = result
            .o_return
            .liquidaciones
            .into_iter()
            .map(|row| row.autorizacion.unwrap().nro_orden);
        assert!(numbers.eq(1..=count));
    }
}

#[test]
fn settlement_groups_reject_rows_after_the_pdf() {
    let xml = "<pdf>ZGVtbw==</pdf><liquidaciones/>";
    assert!(matches!(settlement_response(xml), Err(Error::Malformed(_))));
}

#[test]
fn cancellation_groups_accept_permutations_but_reject_duplicate_statuses() {
    // CgSolicitarAnulacionReturnType is the only xs:all type in the WSDL.
    let fields = "<pdf>ZGVtbw==</pdf><estadoCertificado>AN</estadoCertificado>";
    let request =
        response::<wslpg::CgSolicitarAnulacion>("cgSolicitarAnulacionResp", fields).unwrap();
    let confirmation =
        response::<wslpg::CgConfirmarAnulacion>("cgConfirmarAnulacionResp", fields).unwrap();
    for group in [request.o_return, confirmation.o_return] {
        assert_eq!(group.estado_certificado.as_deref(), Some("AN"));
        assert_eq!(group.pdf.as_deref(), Some("ZGVtbw=="));
    }
    let duplicate = format!("{fields}<estadoCertificado>AN</estadoCertificado>");
    assert!(matches!(
        response::<wslpg::CgConfirmarAnulacion>("cgConfirmarAnulacionResp", &duplicate),
        Err(Error::Malformed(_))
    ));
}
