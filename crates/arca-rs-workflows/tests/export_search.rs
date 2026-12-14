//! Stateful WSCEC continuation, with no query initiation.
#![cfg(feature = "tax")]
use arca_rs::{Environment, services::wscec::*};
use arca_rs_workflows::{
    tax::{Contract, ExportSearch, Profile, Progress},
    transition::Grant,
};

fn grant(version: &str) -> Grant<Profile> {
    Grant {
        key: Profile {
            environment: Environment::Homologation,
            represented: "30000000007".parse().unwrap(),
            contract: Contract::Exports(version.into()),
        },
        revision: 1.try_into().unwrap(),
    }
}
fn meta() -> DatosConsultaType {
    DatosConsultaType {
        codigo_consulta: 42,
        fecha_consulta: "2026-02-28".into(),
        cuit: 20_123_456_786,
        estado: "PE".into(),
        periodo_desde: 202601,
        periodo_hasta: 202602,
    }
}
fn page(
    status: &str,
    n: i16,
    more: &str,
    items: &[i64],
) -> ConsultarComprobantesExpoCodigoConsultaResponse {
    let rows = items
        .iter()
        .map(|&number| ComprobanteExportacionType {
            punto_venta: 1,
            tipo_comprobante: 19,
            numero: number,
            tipo_exportacion: 1,
            destino: None,
            fecha: "2026-02-14".into(),
            cliente: "fixture".into(),
            cuit_pais: None,
            clave_tributaria_destino: None,
            moneda: "PES".into(),
            cotizacion_moneda: "1.00".parse().unwrap(),
            importe_total: "1.00".parse().unwrap(),
            comprobantes_asociados: None,
            cae: None,
            fecha_vencimiento: None,
            items: ArrayItemType {
                item_comprobante_exportacion: vec![],
            },
        })
        .collect();
    ConsultarComprobantesExpoCodigoConsultaResponse {
        consultar_comprobantes_expo_return: ConsultarComprobantesExpoReturnType {
            datos_consulta: Some(DatosConsultaType {
                estado: status.into(),
                ..meta()
            }),
            comprobantes_exportacion: Some(ArrayComprobantesExportacionType {
                comprobante_exportacion: rows,
            }),
            pagina: Some(n),
            hay_mas: more.into(),
            errores: None,
            errores_formato: None,
        },
    }
}
#[test]
fn the_query_can_finish_before_its_last_page_is_read() {
    let original = grant("fixture");
    let current = Some(&original);
    let mut cursor = ExportSearch::new(original.clone(), meta()).unwrap();
    assert_eq!(
        cursor.accept(current, &page("PE", 1, "N", &[])),
        Ok(Progress::Pending)
    );
    assert_eq!(cursor.request(current).unwrap().pagina, 1);
    assert!(cursor.accept(None, &page("TE", 1, "S", &[1])).is_err());
    assert_eq!(
        cursor.accept(current, &page("TE", 1, "S", &[1])),
        Ok(Progress::More)
    );
    let second = cursor.request(current).unwrap();
    assert_eq!((second.codigo_consulta, second.pagina), (42, 2));
    assert!(
        cursor
            .accept(Some(&grant("rotated")), &page("TE", 2, "N", &[2]))
            .is_err()
    );
    assert!(
        cursor
            .accept(current, &page("TE", 2, "N", &[2, 1]))
            .is_err()
    );
    assert!(cursor.accept(current, &page("TE", 1, "N", &[2])).is_err());
    assert!(cursor.accept(current, &page("PE", 2, "N", &[])).is_err());
    assert_eq!(
        cursor.accept(current, &page("TE", 2, "N", &[2])),
        Ok(Progress::Complete)
    );
    assert!(cursor.request(current).is_err());
}

#[test]
fn a_cancellation_requires_explicit_error_evidence_and_the_saved_period() {
    let original = grant("fixture");
    let current = Some(&original);
    let mut cursor = ExportSearch::new(original.clone(), meta()).unwrap();
    let mut reply = page("CA", 1, "N", &[]);
    assert!(cursor.accept(current, &reply).is_err());
    reply.consultar_comprobantes_expo_return.errores = Some(ArrayErroresType {
        error: vec![CodigoDescripcionType {
            codigo: 1,
            descripcion: "fixture".into(),
        }],
    });
    reply
        .consultar_comprobantes_expo_return
        .datos_consulta
        .as_mut()
        .unwrap()
        .periodo_desde = 202501;
    assert!(cursor.accept(current, &reply).is_err());
    reply
        .consultar_comprobantes_expo_return
        .datos_consulta
        .as_mut()
        .unwrap()
        .periodo_desde = 202601;
    assert_eq!(cursor.accept(current, &reply), Ok(Progress::Cancelled));
    assert!(cursor.request(current).is_err());
}
