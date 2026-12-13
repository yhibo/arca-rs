//! Handwritten business cases complement the generated one-vector-per-operation tests.
//! All identifiers, dates, amounts, alerts and attachments are synthetic.
#![cfg(any(
    feature = "invoicing",
    feature = "agriculture",
    feature = "customs",
    feature = "registry",
    feature = "tax"
))]

use crate::{Error, Operation, http, wire};

fn decode<R: Operation>(payload: &str) -> Result<R::Response, Error> {
    let route = R::ROUTE;
    let soap = if route.service.soap12 {
        http::SOAP12
    } else {
        http::SOAP
    };
    let xml = format!(
        "<s:Envelope xmlns:s='{soap}' xmlns:xsi='{}'><s:Body>{payload}</s:Body></s:Envelope>",
        wire::XSI
    );
    wire::decode(&xml, route.service.namespace, route.output)
}

#[cfg(feature = "tax")]
#[test]
fn sud_dummy_needs_all_components_even_when_authentication_is_down() {
    use crate::services::sud_restricciones::Dummy;

    let request = "<dummyRequest xmlns='http://afip.gob.ar/ws/sud_restricciones'/>";
    let reply = "<dummyResponse xmlns='http://afip.gob.ar/ws/sud_restricciones'>\
                 <return><appserver>OK</appserver><authserver>ERROR</authserver>\
                 <dbserver>OK</dbserver></return></dummyResponse>";
    super::verify::<Dummy>(&format!("{request}\t{reply}"));
    let incomplete = reply.replace("<authserver>ERROR</authserver>", "");
    assert!(matches!(
        decode::<Dummy>(&incomplete),
        Err(Error::Malformed(_))
    ));
}

#[cfg(feature = "tax")]
#[test]
fn sud_debt_is_independent_of_the_optional_receipt() {
    use crate::services::sud_restricciones::TieneDeuda;

    let request = "<tieneDeudaRequest xmlns='http://afip.gob.ar/ws/sud'>\
                   <cuit>30000000007</cuit><cuitRepresentado>20123456786</cuitRepresentado>\
                   <token>sample-token</token><sign>sample-sign</sign></tieneDeudaRequest>";
    let reply = "<tieneDeudaResponse xmlns='http://afip.gob.ar/ws/sud'>\
                 <tieneDeuda>true</tieneDeuda></tieneDeudaResponse>";
    super::verify::<TieneDeuda>(&format!("{request}\t{reply}"));
    let debt = decode::<TieneDeuda>(reply).unwrap();
    assert!(debt.tiene_deuda && debt.consulta_id.is_none());
    let missing = reply.replace(
        "<tieneDeuda>true</tieneDeuda>",
        "<consultaId>42</consultaId>",
    );
    assert!(matches!(
        decode::<TieneDeuda>(&missing),
        Err(Error::Malformed(_))
    ));
}

#[cfg(feature = "tax")]
#[test]
fn sud_v2_rejects_incomplete_debt_instead_of_dropping_the_last_period() {
    use crate::services::sud_restricciones::TieneDeudaV2;

    let request = "<tieneDeudaV2Request xmlns='http://afip.gob.ar/ws/sud'>\
                   <cuit>30000000007</cuit><cuitRepresentado>20123456786</cuitRepresentado>\
                   <token>sample-token</token><sign>sample-sign</sign></tieneDeudaV2Request>";
    let reply = "<tieneDeudaV2Response xmlns='http://afip.gob.ar/ws/sud'>\
                 <tieneDeuda>true</tieneDeuda><deudas>\
                 <deuda><impuesto>301</impuesto><periodoFiscal>202512</periodoFiscal></deuda>\
                 <deuda><impuesto>301</impuesto><periodoFiscal>202601</periodoFiscal></deuda>\
                 </deudas><consultaId>42</consultaId></tieneDeudaV2Response>";
    super::verify::<TieneDeudaV2>(&format!("{request}\t{reply}"));
    let incomplete = reply.replace("<periodoFiscal>202601</periodoFiscal>", "");
    assert!(matches!(
        decode::<TieneDeudaV2>(&incomplete),
        Err(Error::Malformed(_))
    ));
}

#[cfg(feature = "registry")]
#[test]
fn registration_batch_keeps_success_nil_and_rejection_aligned() {
    use crate::{
        Nillable::{Nil, Value},
        services::ws_sr_constancia_inscripcion::GetPersonaListV3,
    };
    let xml = "<m:getPersonaList_v3Response xmlns:m='http://a5.soap.ws.server.puc.sr/'>
        <personaListReturn>
            <persona>
                <datosGenerales><idPersona>20123456786</idPersona></datosGenerales>
                <errorMonotributo><error>Sin registro</error></errorMonotributo>
            </persona>
            <persona xsi:nil='true'/>
            <persona><errorConstancia>
                <error>Sin constancia</error><error>Verificar datos</error><idPersona>30000000007</idPersona>
            </errorConstancia></persona>
        </personaListReturn>
    </m:getPersonaList_v3Response>";
    let reply = decode::<GetPersonaListV3>(xml)
        .unwrap()
        .persona_list_return
        .unwrap();
    let [Value(registered), Nil, Value(rejected)] = reply.persona.as_slice() else {
        panic!("partial registry results lost their original positions")
    };
    assert_eq!(
        registered.datos_generales.as_ref().unwrap().id_persona,
        Some(20_123_456_786)
    );
    assert_eq!(
        registered.error_monotributo.as_ref().unwrap().error,
        [Value("Sin registro".into())]
    );
    assert!(rejected.datos_generales.is_none());
    let errors = rejected.error_constancia.as_ref().unwrap();
    assert_eq!(errors.id_persona, Some(30_000_000_007));
    assert_eq!(
        errors.error,
        [
            Value("Sin constancia".into()),
            Value("Verificar datos".into())
        ]
    );
}

#[cfg(feature = "registry")]
#[test]
fn document_search_distinguishes_empty_results_from_missing_returns() {
    use crate::services::ws_sr_padron_a13::GetIdPersonaListByDocumento;
    let xml = "<m:getIdPersonaListByDocumentoResponse xmlns:m='http://a13.soap.ws.server.puc.sr/'>
        <idPersonaListReturn><metadata><servidor>fixture</servidor></metadata></idPersonaListReturn>
    </m:getIdPersonaListByDocumentoResponse>";
    let reply = decode::<GetIdPersonaListByDocumento>(xml)
        .unwrap()
        .id_persona_list_return
        .unwrap();
    assert!(reply.id_persona.is_empty());
    assert_eq!(reply.metadata.unwrap().servidor.as_deref(), Some("fixture"));
    let absent =
        "<m:getIdPersonaListByDocumentoResponse xmlns:m='http://a13.soap.ws.server.puc.sr/'/>";
    assert!(
        decode::<GetIdPersonaListByDocumento>(absent)
            .unwrap()
            .id_persona_list_return
            .is_none()
    );
}

#[cfg(feature = "agriculture")]
#[test]
fn grain_order_lookup_never_invents_a_starting_number_on_error() {
    use crate::services::wscpe::ConsultarUltNroOrden;
    let xml = "<m:ConsultarUltNroOrdenResp xmlns:m='https://serviciosjava.afip.gob.ar/wscpe/'>
        <respuesta><errores>
            <error><codigo>001</codigo><descripcion>Sucursal</descripcion></error>
            <error><codigo>002</codigo><descripcion>Tipo</descripcion></error>
        </errores></respuesta>
    </m:ConsultarUltNroOrdenResp>";
    let result = decode::<ConsultarUltNroOrden>(xml).unwrap().respuesta;
    assert_eq!(result.nro_orden, None);
    let diagnostics = result.errores.unwrap().error;
    let codes: Vec<_> = diagnostics
        .iter()
        .map(|error| error.codigo.as_str())
        .collect();
    assert_eq!(codes, ["001", "002"]);
    let malformed = xml.replace("<descripcion>Tipo</descripcion>", "");
    assert!(matches!(
        decode::<ConsultarUltNroOrden>(&malformed),
        Err(Error::Malformed(_))
    ));
}

#[cfg(feature = "agriculture")]
#[test]
fn tobacco_product_catalog_requires_products_but_allows_missing_announcements() {
    use crate::services::wstabaco::ConsultarTiposProductoElaborado;

    // WSTABACO 1.0 pp. 151–152 allows the service to omit eventos.
    let products = "<arrayTiposProductoElaborado><codigoDescripcion>
        <codigo>A</codigo><descripcion>Producto</descripcion>
    </codigoDescripcion></arrayTiposProductoElaborado>";
    let events = "<eventos><codigoDescripcion>
        <codigo>B</codigo><descripcion>Aviso</descripcion>
    </codigoDescripcion></eventos>";
    let parse = |items: &str, announcements: &str| {
        decode::<ConsultarTiposProductoElaborado>(&format!(
            "<m:consultarTiposProductoElaboradoResponse xmlns:m='http://ar.gob.afip.wstabaco/TabacoService/'>
                {items}{announcements}
            </m:consultarTiposProductoElaboradoResponse>"
        ))
    };
    let plain = parse(products, "").unwrap();
    assert!(plain.eventos.is_none());
    let list = plain.array_tipos_producto_elaborado;
    assert_eq!(list.codigo_descripcion[0].codigo, "A");
    let announced = parse(products, events).unwrap();
    assert_eq!(announced.array_tipos_producto_elaborado, list);
    assert_eq!(announced.eventos.unwrap().codigo_descripcion[0].codigo, "B");
    for invalid in [
        parse("", events),
        parse("<arrayTiposProductoElaborado/>", ""),
        parse(products, "<eventos/>"),
    ] {
        assert!(matches!(invalid, Err(Error::Malformed(_))));
    }
}

#[cfg(feature = "agriculture")]
#[test]
fn sugar_dispatch_validates_alternate_recipient_and_cargo_before_serializing() {
    use crate::{
        client,
        services::wsremazucar::{
            ArrayMercaderiaAltaType, GenerarRemito, MercaderiaAltaType, ReceptorComplexType,
            ReceptorExtranjeroComplexType, ReceptorNacionalComplexType, RemitoBaseType,
        },
    };
    let mut request = GenerarRemito {
        id_req_cliente: 1,
        remito: RemitoBaseType {
            es_entrega_mostrador: None,
            punto_emision: 1,
            cuit_titular_mercaderia: None,
            tipo_titular_mercaderia: 1,
            numero_maquila: None,
            cuit_autorizado_retirar: None,
            receptor: ReceptorComplexType {
                cuit_pais_receptor: 30_000_000_007,
                receptor_nacional: None,
                receptor_extranjero: Some(ReceptorExtranjeroComplexType {
                    denominacion_receptor: "Comercio & Asociados".into(),
                    domicilio_receptor: "Domicilio de prueba".into(),
                    cuit_despachante: 20_123_456_786,
                    codigo_aduana: "001".into(),
                    numero_factura: None,
                }),
            },
            viaje: None,
            array_mercaderias: ArrayMercaderiaAltaType {
                mercaderia: vec![MercaderiaAltaType {
                    orden: 1,
                    anio_zafra: 2025,
                    cantidad: 2,
                    tipo_producto: "1".into(),
                    unidad_medida: "1".into(),
                    tipo_embalaje: "1".into(),
                }],
            },
            importe_cot: None,
            comentarios: None,
        },
    };
    let encode = |req: &GenerarRemito| {
        client::encode(
            req,
            Some(wire::Session {
                cuit: "20123456786",
                token: "sample-token",
                sign: "sample-sign",
            }),
        )
    };
    let xml = encode(&request).unwrap();
    assert!(xml.contains(
        "<receptorExtranjero><denominacionReceptor>Comercio &amp; Asociados</denominacionReceptor>"
    ));
    assert!(!xml.contains("<receptorNacional>"));
    request.remito.receptor.receptor_nacional = Some(ReceptorNacionalComplexType {
        cuit_receptor: 30_000_000_007,
        cod_dom_receptor: None,
    });
    assert!(matches!(encode(&request), Err(Error::Invalid(_))));
    request.remito.receptor.receptor_extranjero = None;
    assert!(encode(&request).is_ok());
    request.remito.array_mercaderias.mercaderia.clear();
    assert!(matches!(encode(&request), Err(Error::Invalid(_))));
}

#[cfg(feature = "customs")]
#[test]
fn export_refunds_distinguish_nil_dates_from_missing_dates_and_preserve_scale() {
    use crate::{Nillable, services::wconsrecaudacion::BeneficiosExpoDestinaciones};
    let xml = "<BeneficiosExpoDestinacionesResponse xmlns='Ar.Gob.Afip.Dga.wconsrecaudacion'>
        <BeneficiosExpoDestinacionesResult>
            <TimeStamp>2026-01-01T00:00:00Z</TimeStamp>
            <Declaraciones><DeclaracionDetallada>
                <IdentificadorDeclaracion>ref-001</IdentificadorDeclaracion>
                <FechaOficializacion xsi:nil='true'/>
                <FechaEstadoDeclaracion>2025-12-31T23:30:00-03:00</FechaEstadoDeclaracion>
                <MontoReintegroDolar>1234567890123456.7800</MontoReintegroDolar>
            </DeclaracionDetallada></Declaraciones>
        </BeneficiosExpoDestinacionesResult>
    </BeneficiosExpoDestinacionesResponse>";
    let report = decode::<BeneficiosExpoDestinaciones>(xml)
        .unwrap()
        .beneficios_expo_destinaciones_result
        .unwrap();
    let declarations = report.declaraciones.unwrap().declaracion_detallada;
    let [Nillable::Value(row)] = declarations.as_slice() else {
        panic!("missing refund")
    };
    assert_eq!(row.fecha_oficializacion, Nillable::Nil);
    assert_eq!(
        row.fecha_estado_declaracion,
        Nillable::Value("2025-12-31T23:30:00-03:00".to_owned())
    );
    assert_eq!(row.monto_reintegro_dolar.as_str(), "1234567890123456.7800");
    for malformed in [
        xml.replace("<FechaOficializacion xsi:nil='true'/>", ""),
        xml.replace("1234567890123456.7800", "1.2e3"),
    ] {
        assert!(matches!(
            decode::<BeneficiosExpoDestinaciones>(&malformed),
            Err(Error::Malformed(_))
        ));
    }
}

#[cfg(feature = "tax")]
#[test]
fn withholding_certificate_can_be_queried_verbatim_but_needs_its_security_code() {
    use crate::{
        client,
        services::sire::{ConsultarCertificadoPorNumero, Emitir},
    };
    let xml = "<m:emitirResponse xmlns:m='http://www.afip.gob.ar/sire/c2005/'>
        <certificadoNro>0000000000000000000000001</certificadoNro>
        <codigoSeguridad>synthetic</codigoSeguridad>
    </m:emitirResponse>";
    let result = decode::<Emitir>(xml).unwrap();
    let query = ConsultarCertificadoPorNumero {
        numero_certificado: result.certificado_nro,
    };
    let request = client::encode(
        &query,
        Some(wire::Session {
            token: "sample-token",
            sign: "sample-sign",
            cuit: "20123456786",
        }),
    )
    .unwrap();
    assert!(request.contains("<numeroCertificado>0000000000000000000000001</numeroCertificado>"));
    assert!(!request.contains("synthetic"));
    let incomplete = xml.replace("<codigoSeguridad>synthetic</codigoSeguridad>", "");
    assert!(matches!(
        decode::<Emitir>(&incomplete),
        Err(Error::Malformed(_))
    ));
}

#[cfg(feature = "tax")]
#[test]
fn electronic_inbox_requires_a_typed_items_container_even_on_an_empty_page() {
    use crate::services::wsccomu::ConsultarComunicaciones;
    let xml =
        "<m:consultarComunicacionesResponse xmlns:m='http://ve.tecno.afip.gov.ar/domain/service/ws'
                     xmlns:t='http://ve.tecno.afip.gov.ar/domain/service/ws/types'>
        <m:RespuestaPaginada>
            <pagina>1</pagina><totalPaginas>0</totalPaginas>
            <itemsPorPagina>10</itemsPorPagina><totalItems>0</totalItems><t:items/>
        </m:RespuestaPaginada>
    </m:consultarComunicacionesResponse>";
    let result = decode::<ConsultarComunicaciones>(xml)
        .unwrap()
        .respuesta_paginada
        .unwrap();
    assert_eq!(result.total_items, 0);
    assert!(result.items.comunicacion_simplificada.is_empty());
    for malformed in [
        xml.replace("<t:items/>", ""),
        xml.replace("<t:items/>", "<m:items/>"),
    ] {
        assert!(matches!(
            decode::<ConsultarComunicaciones>(&malformed),
            Err(Error::Malformed(_))
        ));
    }
}

// These fragments model error-only and incomplete results. The same error
// collection is valid for a neighboring operation in each service.
#[cfg(any(feature = "invoicing", feature = "agriculture"))]
const ARRAY_ERRORS: &str = "<arrayErrores><codigoDescripcion><codigo>1</codigo>\
    <descripcion>TEST</descripcion></codigoDescripcion></arrayErrores>";

#[cfg(any(feature = "invoicing", feature = "agriculture"))]
fn diagnostic_response<R: Operation>(
    result: &str,
    fields: &str,
    errors: &str,
) -> Result<R::Response, Error> {
    let root = R::ROUTE.output;
    let ns = R::ROUTE.service.namespace;
    decode::<R>(&format!(
        "<m:{root} xmlns:m='{ns}'><{result}>{fields}{errors}</{result}></m:{root}>"
    ))
}

#[cfg(feature = "invoicing")]
#[test]
fn credit_errors_cannot_replace_a_required_history() {
    use crate::services::wsfecred::{
        ConsultarHistorialEstadosComprobante, ConsultarHistorialEstadosCtaCte, ObtenerRemitos,
    };
    // All-zero selectors are intentionally invalid. The identifier is present,
    // but the required history is absent.
    let account = "<idCtaCte><codCtaCte>0</codCtaCte></idCtaCte>";
    let invoice = "<idComprobante><CUITEmisor>0</CUITEmisor><codTipoCmp>0</codTipoCmp>\
                   <ptoVta>0</ptoVta><nroCmp>0</nroCmp></idComprobante>";
    assert!(matches!(
        diagnostic_response::<ConsultarHistorialEstadosCtaCte>(
            "consultarHistorialEstadosCtaCteReturn",
            account,
            ARRAY_ERRORS
        ),
        Err(Error::Malformed("arrayHistorialEstados"))
    ));
    assert!(matches!(
        diagnostic_response::<ConsultarHistorialEstadosComprobante>(
            "consultarHistorialEstadosComprobanteReturn",
            invoice,
            ARRAY_ERRORS
        ),
        Err(Error::Malformed("arrayHistorialEstados"))
    ));
    let control = diagnostic_response::<ObtenerRemitos>("obtenerRemitosReturn", "", ARRAY_ERRORS)
        .unwrap()
        .obtener_remitos_return;
    assert!(control.array_ids_remitos.is_none());
    assert_eq!(
        control.array_errores.unwrap().codigo_descripcion[0].descripcion,
        "TEST"
    );
}

#[cfg(feature = "agriculture")]
#[test]
fn grain_errors_cannot_replace_a_certificate_or_a_nonempty_list() {
    use crate::services::wslpg::{
        CgBuscarCertConSaldoDisponible, CgBuscarCtg, CgConsultarXCoe, CgConsultarXNroOrden,
        LiquidacionXCoeConsultar,
    };
    let errors =
        "<errores><error><codigo>1</codigo><descripcion>TEST</descripcion></error></errores>";
    assert!(matches!(
        diagnostic_response::<CgConsultarXCoe>("oReturn", "", errors),
        Err(Error::Malformed("autorizacion"))
    ));
    assert!(matches!(
        diagnostic_response::<CgConsultarXNroOrden>("oReturn", "", errors),
        Err(Error::Malformed("autorizacion"))
    ));
    assert!(matches!(
        diagnostic_response::<CgBuscarCtg>("oReturn", "", errors),
        Err(Error::Malformed(reason)) if reason.starts_with("CgBuscarCtgReturnType.ctg length")
    ));
    assert!(matches!(
        diagnostic_response::<CgBuscarCertConSaldoDisponible>("oReturn", "", errors),
        Err(Error::Malformed(reason)) if reason.starts_with("CgBuscarCertConSaldoDisponibleReturnType.certificado length")
    ));
    let control = diagnostic_response::<LiquidacionXCoeConsultar>("liqConsReturn", "", errors)
        .unwrap()
        .liq_cons_return;
    assert!(control.liquidacion.is_none());
    assert_eq!(control.errores.unwrap().error[0].descripcion, "TEST");
}

#[cfg(feature = "agriculture")]
#[test]
fn sugar_errors_cannot_replace_a_required_dispatch_history() {
    use crate::services::wsremazucar::{ConsultarCodigosDomicilio, ConsultarEstadosRemito};
    assert!(matches!(
        diagnostic_response::<ConsultarEstadosRemito>(
            "consultarEstadosRemitoReturn",
            "",
            ARRAY_ERRORS
        ),
        Err(Error::Malformed("arrayEstadosRemito"))
    ));
    let control = diagnostic_response::<ConsultarCodigosDomicilio>(
        "consultarCodigosDomicilioReturn",
        "",
        ARRAY_ERRORS,
    )
    .unwrap()
    .consultar_codigos_domicilio_return;
    assert!(control.array_domicilios.is_none());
    assert_eq!(
        control.array_errores.unwrap().codigo_descripcion[0].descripcion,
        "TEST"
    );
}
