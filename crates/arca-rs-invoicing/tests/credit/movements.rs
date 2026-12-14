//! Independent synthetic WSFECRED register reads in three alternate scenarios.
//! The same invoice key is reused in separate tests. No command mutates a
//! fixture, moves funds or implies that a remote service accepted anything.

use super::*;
use arca_rs_invoicing::specialized::credit::Account;

const ACCEPTED: &str = "2026-12-10T14:00:00";
const REPORTED: &str = "2026-12-10T15:00:00";
const READ: &str = "2026-12-10T15:05:00";
const AGENT: i64 = 30_000_000_015;
const OPERATOR: i64 = 30_000_000_023;

fn intermediary(role: Role, actor: i64) -> (Scope, Evidence) {
    let s = Scope {
        issuer: cuit(actor),
        principal: 2,
        ..scope(role)
    };
    let e = Evidence::new(&s, role, DATE, Instant::now(), Duration::from_secs(60)).unwrap();
    (s, e)
}

fn approved() -> ws::OperacionFeCredReturnType {
    ws::OperacionFeCredReturnType {
        resultado: "A".into(),
        id_cta_cte: account_id(),
        evento: None,
        array_observaciones: None,
        array_errores: None,
        array_errores_formato: None,
    }
}

fn accepted(channel: &str) -> ws::CuentaCorrienteType {
    let mut record = ledger();
    record.estado_cta_cte = ws::EstadoCtaCteType {
        estado: "Aceptada".into(),
        fecha_hora_estado: ACCEPTED.into(),
    };
    record.factura.estado = ws::EstadoCmpType {
        estado: "Aceptado".into(),
        fecha_hora_estado: ACCEPTED.into(),
    };
    record.factura.opcion_transferencia = Some(channel.into());
    record.factura.tipo_acep = Some("Expresa".into());
    record.factura.fecha_hora_acep = Some(ACCEPTED.into());
    record.saldo_aceptado = Some(n("121"));
    record
}

fn agent_account() -> ws::CuentaEnAgenteType {
    ws::CuentaEnAgenteType {
        cuit_agente: AGENT,
        razon_social_agente: None,
        id_cuenta: "Example".into(),
        denominacion: None,
    }
}

fn directory() -> ws::ConsultarCuentasEnAgtDptoCltvResponse {
    ws::ConsultarCuentasEnAgtDptoCltvResponse {
        consultar_cuentas_en_agt_dpto_cltv_return: ws::ConsultarCuentasEnAgtDptoCltvReturnType {
            array_cuentas_en_agente: Some(ws::ArrayCuentasEnAgenteType {
                cuenta_en_agente: vec![agent_account()],
            }),
            array_observacion: None,
            array_errores: None,
            array_errores_formato: None,
        },
    }
}

fn forms() -> ws::ConsultarTiposFormasCancelacionResponse {
    ws::ConsultarTiposFormasCancelacionResponse {
        codigo_descripcion_return: codes(),
    }
}

// The histories have separate timelines. A new account state does not
// necessarily introduce a new voucher state (WSFECRED 2.0.3 §§2.4.19–20).
fn reconcile(
    account: &Account<'_, '_>,
    account_states: &[(&str, &str)],
    invoice_states: &[(&str, &str)],
) {
    let accounts = ws::ConsultarHistorialEstadosCtaCteResponse {
        consultar_historial_estados_cta_cte_return: ws::ConsultarHistorialEstadosCtaCteReturnType {
            id_cta_cte: account_id(),
            array_historial_estados: ws::ArrayHistorialEstadosCtaCteType {
                estado_historico: account_states
                    .iter()
                    .map(|&(name, time)| ws::EstadoCtaCteType {
                        estado: name.into(),
                        fecha_hora_estado: time.into(),
                    })
                    .collect(),
            },
            array_errores: None,
            array_errores_formato: None,
        },
    };
    let invoices = ws::ConsultarHistorialEstadosComprobanteResponse {
        consultar_historial_estados_comprobante_return:
            ws::ConsultarHistorialEstadosComprobanteReturnType {
                id_comprobante: invoice(),
                array_historial_estados: ws::ArrayHistorialEstadosComprobanteType {
                    estado_historico: invoice_states
                        .iter()
                        .map(|&(name, time)| ws::EstadoCmpType {
                            estado: name.into(),
                            fecha_hora_estado: time.into(),
                        })
                        .collect(),
                },
                array_errores: None,
                array_errores_formato: None,
            },
    };
    account.reconcile_histories(&accounts, &invoices).unwrap();
}

#[test]
fn adc_handoff_requires_a_registered_destination_and_disables_competing_settlement() {
    let seller = evidence(Role::Issuer);
    let buyer = evidence(Role::Buyer);
    let (agent_scope, agent) = intermediary(Role::Depository, AGENT);
    let query = seller.account(&invoice()).unwrap();
    let original = detail(accepted("ADC"));
    let available = query.recover(&original).unwrap();
    let target = cuit(AGENT);
    let plan = available
        .report_to_agent(&directory(), &target, "Example")
        .unwrap();
    let request = plan.request(&scope(Role::Issuer), DATE).unwrap();
    assert_eq!(request.cta_agente, agent_account());
    assert_eq!(request.id_cta_cte, account_id());
    assert!(plan.request(&agent_scope, DATE).is_err());
    let buyer_view = buyer
        .account(&invoice())
        .unwrap()
        .recover(&original)
        .unwrap();
    assert!(
        buyer_view
            .report_to_agent(&directory(), &target, "Example")
            .is_err()
    );
    let mut ack = ws::InformarFacturaAgtDptoCltvResponse {
        operacion_fe_cred_return: approved(),
    };
    ack.operacion_fe_cred_return.id_cta_cte.cod_cta_cte = Some(RECORD + 1);
    assert!(plan.review(&ack).is_err());
    ack.operacion_fe_cred_return = approved();
    assert_eq!(plan.review(&ack).unwrap(), Outcome::Approved);

    let mut registered = accepted("ADC");
    registered.estado_cta_cte = ws::EstadoCtaCteType {
        estado: "InformadaAgDpto".into(),
        fecha_hora_estado: REPORTED.into(),
    };
    registered.factura.estado = ws::EstadoCmpType {
        estado: "InformadaAgDpto".into(),
        fecha_hora_estado: REPORTED.into(),
    };
    registered.factura.info_transferencia = Some(ws::InfoTransferenciaType {
        info_sca: None,
        info_agt_dpto_cltv: Some(ws::InfoAgtDptoCltvType {
            fecha_info: REPORTED.into(),
            cta_agente: agent_account(),
            recibida: "N".into(),
            fecha_lectura: None,
            fecha_recep: None,
            aceptada: None,
            motivo_rechazo: None,
            id_pago_agt_dpto_cltv: None,
            cbu_agt_dpto_cltv: None,
        }),
    });
    let latest = detail(registered);
    let posted = query.recover(&latest).unwrap();
    reconcile(
        &posted,
        &[
            ("Modificable", TIME),
            ("Aceptada", ACCEPTED),
            ("InformadaAgDpto", REPORTED),
        ],
        &[
            ("Recepcionado", TIME),
            ("Aceptado", ACCEPTED),
            ("InformadaAgDpto", REPORTED),
        ],
    );
    assert!(
        posted
            .report_to_agent(&directory(), &target, "Example")
            .is_err()
    );
    let refreshed = buyer.account(&invoice()).unwrap().recover(&latest).unwrap();
    assert!(
        refreshed
            .settle("121".parse().unwrap(), &forms(), 1)
            .is_err()
    );

    // The host correlates the separate intermediary feed before confirming it.
    let mut item = adc_item();
    item.fecha_hora_disponible = REPORTED.into();
    item.fecha_hora_lectura_agente = Some(READ.into());
    let bill = &posted.detail().factura;
    let info = bill
        .info_transferencia
        .as_ref()
        .unwrap()
        .info_agt_dpto_cltv
        .as_ref()
        .unwrap();
    assert_eq!(info.cta_agente, request.cta_agente);
    assert_eq!(item.cuenta_agente.cuenta_id, request.cta_agente.id_cuenta);
    assert_eq!(item.id_factura.cuit_emisor, bill.cuit_emisor);
    assert_eq!(item.id_factura.tipo_cmp, bill.cod_tipo_cmp);
    assert_eq!(item.id_factura.pto_vta, bill.ptovta);
    assert_eq!(item.id_factura.nro_cmp, bill.nro_cmp);
    assert_eq!(item.cuit_comprador, bill.cuit_receptor);
    assert_eq!(item.cod_moneda, bill.cod_moneda);
    assert_eq!(
        Some(&item.saldo_negociable),
        posted.detail().saldo_aceptado.as_ref()
    );
    assert!(seller.confirm_agent(&item, AgentDecision::Accept).is_err());
    assert!(agent.account(&invoice()).is_err());
    let confirm = agent.confirm_agent(&item, AgentDecision::Accept).unwrap();
    assert_eq!(
        confirm
            .request(&agent_scope, DATE)
            .unwrap()
            .facturas
            .factura[0]
            .aceptada,
        "S"
    );
    assert_eq!(confirm.review(&adc_reply()).unwrap(), Outcome::Approved);
}

#[test]
fn sca_channel_change_precedes_buyer_acceptance_and_only_the_operator_can_confirm_receipt() {
    let seller = evidence(Role::Issuer);
    let buyer = evidence(Role::Buyer);
    let (operator_scope, operator) = intermediary(Role::OpenCirculation, OPERATOR);
    let opening = detail(ledger());
    let query = seller.account(&invoice()).unwrap();
    let account = query.recover(&opening).unwrap();
    let change = account.change_channel(Channel::Sca).unwrap();
    assert_eq!(
        change
            .request(&scope(Role::Issuer), DATE)
            .unwrap()
            .opcion_transferencia,
        "SCA"
    );
    assert_eq!(
        change
            .review(&ws::ModificarOpcionTransferenciaResponse {
                operacion_fe_cred_return: approved(),
            })
            .unwrap(),
        Outcome::Approved
    );

    let mut changed = ledger();
    changed.factura.opcion_transferencia = Some("SCA".into());
    let next = detail(changed);
    let receiver = buyer.account(&invoice()).unwrap();
    let current = receiver.recover(&next).unwrap();
    assert!(current.change_channel(Channel::Adc).is_err());
    let accept = current.accept("121".parse().unwrap()).unwrap();
    let request = accept.request(&scope(Role::Buyer), DATE).unwrap();
    assert_eq!(request.informa_cbu.as_deref(), Some("N"));
    assert_eq!(
        accept
            .review(&ws::AceptarFeCredResponse {
                operacion_fe_cred_return: approved(),
            })
            .unwrap(),
        Outcome::Approved
    );

    let latest = detail(accepted("SCA"));
    let active = query.recover(&latest).unwrap();
    reconcile(
        &active,
        &[("Modificable", TIME), ("Aceptada", ACCEPTED)],
        &[("Recepcionado", TIME), ("Aceptado", ACCEPTED)],
    );
    assert!(active.change_channel(Channel::Adc).is_err());
    assert!(
        active
            .report_to_agent(&directory(), &cuit(AGENT), "Example")
            .is_err()
    );
    assert!(
        receiver
            .recover(&latest)
            .unwrap()
            .settle("121".parse().unwrap(), &forms(), 1)
            .is_err()
    );

    let mut item = sca_item();
    item.estado_factura = "P".into();
    item.fecha_hora_disponible = ACCEPTED.into();
    item.fecha_hora_lectura_sca = Some(READ.into());
    let bill = &active.detail().factura;
    assert_eq!(item.id_factura.cuit_emisor, bill.cuit_emisor);
    assert_eq!(item.id_factura.tipo_cmp, bill.cod_tipo_cmp);
    assert_eq!(item.id_factura.pto_vta, bill.ptovta);
    assert_eq!(item.id_factura.nro_cmp, bill.nro_cmp);
    assert_eq!(item.cuit_comprador, bill.cuit_receptor);
    assert_eq!(item.saldo_aceptado, request.saldo_aceptado);
    assert_eq!(item.cod_moneda, request.cod_moneda);
    assert!(buyer.receive_sca(&item).is_err());
    assert!(evidence(Role::Depository).receive_sca(&item).is_err());
    assert!(operator.account(&invoice()).is_err());
    let confirm = operator.receive_sca(&item).unwrap();
    assert!(confirm.request(&scope(Role::Buyer), DATE).is_err());
    assert_eq!(
        confirm
            .request(&operator_scope, DATE)
            .unwrap()
            .facturas
            .factura[0]
            .id_factura,
        item.id_factura
    );
    assert_eq!(confirm.review(&sca_reply()).unwrap(), Outcome::Approved);
}

#[test]
fn adc_payment_report_matches_three_ledger_snapshots_and_precludes_handoff() {
    let buyer = evidence(Role::Buyer);
    let seller = evidence(Role::Issuer);
    let query = buyer.account(&invoice()).unwrap();
    let first = detail(ledger());
    let opened = query.recover(&first).unwrap();
    let accept = opened.accept("121".parse().unwrap()).unwrap();
    assert_eq!(
        accept
            .review(&ws::AceptarFeCredResponse {
                operacion_fe_cred_return: approved(),
            })
            .unwrap(),
        Outcome::Approved
    );
    let second = detail(accepted("ADC"));
    let balance = query.recover(&second).unwrap();
    let issuer = seller.account(&invoice()).unwrap();
    let total = "121".parse().unwrap();
    assert!(
        issuer
            .recover(&second)
            .unwrap()
            .settle(total, &forms(), 1)
            .is_err()
    );
    assert!(balance.settle("120".parse().unwrap(), &forms(), 1).is_err());
    let paid = balance.settle(total, &forms(), 1).unwrap();
    let request = paid.request(&scope(Role::Buyer), DATE).unwrap();
    assert_eq!(request.id_cta_cte, account_id());
    assert_eq!(request.importe_cancelacion, balance.detail().saldo);
    assert_eq!(
        paid.review(&ws::InformarCancelacionTotalFeCredResponse {
            operacion_fe_cred_return: approved(),
        })
        .unwrap(),
        Outcome::Approved
    );

    // One synthetic PES account without notes, withholdings or adjustments.
    // The third snapshot is an independent read, not a computed balance.
    let mut settled = accepted("ADC");
    settled.estado_cta_cte = ws::EstadoCtaCteType {
        estado: "CanceladaTotal".into(),
        fecha_hora_estado: REPORTED.into(),
    };
    settled.importe_cancelado = Some(n("121"));
    settled.saldo = n("0");
    settled.array_formas_cancelacion = codes().array_codigo_descripcion;
    let third = detail(settled);
    let closed = query.recover(&third).unwrap();
    reconcile(
        &closed,
        &[
            ("Modificable", TIME),
            ("Aceptada", ACCEPTED),
            ("CanceladaTotal", REPORTED),
        ],
        &[("Recepcionado", TIME), ("Aceptado", ACCEPTED)],
    );
    let movements = [opened.detail(), balance.detail(), closed.detail()].map(|row| {
        (
            row.estado_cta_cte.estado.as_str(),
            row.saldo.as_str(),
            row.saldo_aceptado.as_ref().map(FixedDecimal::as_str),
            row.importe_cancelado.as_ref().map(FixedDecimal::as_str),
        )
    });
    assert_eq!(
        movements,
        [
            ("Modificable", "121", None, None),
            ("Aceptada", "121", Some("121"), None),
            ("CanceladaTotal", "0", Some("121"), Some("121")),
        ]
    );
    assert_eq!(
        closed.detail().importe_cancelado.as_ref(),
        Some(&request.importe_cancelacion)
    );
    assert!(closed.settle(total, &forms(), 1).is_err());
    assert!(
        issuer
            .recover(&third)
            .unwrap()
            .report_to_agent(&directory(), &cuit(AGENT), "Example")
            .is_err()
    );
}
