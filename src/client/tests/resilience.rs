use super::*;
use crate::resilience::{MAX_ATTEMPTS, Outcome, ReadPolicy};

const ACTION: &str = "http://ar.gov.afip.dif.FEV1/FEDummy";
const BACKOFF: Duration = Duration::from_millis(5);

fn policy() -> ReadPolicy {
    ReadPolicy::new(3, Duration::from_secs(30), BACKOFF).unwrap()
}

#[test]
fn bounds_the_number_and_spacing_of_sends() {
    let budget = Duration::from_secs(1);
    for (attempts, delay) in [
        (0, BACKOFF),
        (MAX_ATTEMPTS + 1, BACKOFF),
        (2, Duration::ZERO),
        (3, budget),
    ] {
        assert!(ReadPolicy::new(attempts, budget, delay).is_err());
    }
    assert!(ReadPolicy::new(1, Duration::ZERO, BACKOFF).is_err());
    assert!(ReadPolicy::new(1, budget, Duration::ZERO).is_ok());
}

#[tokio::test]
async fn blocks_writes_before_login_and_rejects_deadline_overflow() {
    let mut server = Fixture::new(identity(), vec![]).await;
    let request = FeCaeSolicitar { fe_cae_req: None };
    assert!(matches!(
        policy().execute(&server.client, &request).await,
        Err(Error::Configuration(_))
    ));
    let huge = ReadPolicy::new(1, Duration::MAX, Duration::ZERO).unwrap();
    assert!(matches!(
        huge.execute(&server.client, &FeDummy {}).await,
        Err(Error::Configuration(_))
    ));
    server.assert_finished();
}

#[tokio::test]
async fn retries_only_the_read_and_returns_business_results_unchanged() {
    let mut server = Fixture::new(Client::builder(), vec![
        reply(502, String::new()),
        reply(504, String::new()),
        business("<FEDummyResponse><FEDummyResult><AppServer>DOWN</AppServer></FEDummyResult></FEDummyResponse>"),
    ]).await;
    let mut events = Vec::new();
    let response = policy()
        .observe(&server.client, &FeDummy {}, |e| events.push(e))
        .await
        .unwrap();
    assert_eq!(
        response.fe_dummy_result.unwrap().app_server.as_deref(),
        Some("DOWN")
    );
    assert_eq!(events.len(), 3);
    assert!(
        events
            .iter()
            .all(|event| event.ticket_elapsed.is_none() && event.ticket_source.is_none())
    );
    assert_eq!(events[0].outcome, Outcome::Http(502));
    assert_eq!(events[0].retry_after, Some(BACKOFF));
    assert_eq!(events[1].retry_after, Some(BACKOFF * 2));
    assert_eq!(events[2].outcome, Outcome::Decoded);
    assert!(events[2].retry_after.is_none());
    for (i, event) in events.iter().enumerate() {
        assert_eq!((event.service, event.operation), ("wsfev1", "FEDummy"));
        assert_eq!(usize::from(event.number), i + 1);
        assert!(event.elapsed >= event.preparation);
        server.next(ACTION);
    }
    server.assert_finished();
}

#[tokio::test]
async fn preparation_error_never_replays_login() {
    let mut server = Fixture::new(identity(), vec![reply(502, String::new())]).await;
    let mut events = Vec::new();
    let result = policy()
        .observe(&server.client, &lookup(), |e| events.push(e))
        .await;
    assert!(result.is_err());
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].outcome, Outcome::Preparation);
    assert!(events[0].retry_after.is_none());
    assert!(server.requests.try_recv().is_ok());
    server.assert_finished();
}

#[tokio::test]
async fn respects_throttling_and_soap_faults_and_limits_attempts() {
    let fault = format!(
        r#"<s:Envelope xmlns:s="{SOAP}"><s:Body><s:Fault><faultcode>s:Server</faultcode><faultstring>example</faultstring></s:Fault></s:Body></s:Envelope>"#
    );
    let mut server = Fixture::new(
        Client::builder(),
        vec![
            reply(429, String::new()),
            reply(503, String::new()),
            reply(503, fault),
            reply(504, String::new()),
            reply(504, String::new()),
            reply(504, String::new()),
        ],
    )
    .await;
    assert!(matches!(
        policy().execute(&server.client, &FeDummy {}).await,
        Err(Error::Http(429))
    ));
    assert!(matches!(
        policy().execute(&server.client, &FeDummy {}).await,
        Err(Error::Http(503))
    ));
    assert!(matches!(
        policy().execute(&server.client, &FeDummy {}).await,
        Err(Error::SoapFault(_))
    ));
    assert!(matches!(
        policy().execute(&server.client, &FeDummy {}).await,
        Err(Error::Http(504))
    ));
    for _ in 0..6 {
        server.next(ACTION);
    }
    server.assert_finished();
}

#[tokio::test]
async fn dropping_a_blocked_read_prevents_further_attempts() {
    let mut server = Fixture::new(Client::builder(), vec![Reply::Stall]).await;
    let client = server.client.clone();
    let task = tokio::spawn(async move { policy().execute(&client, &FeDummy {}).await });
    let first = tokio::time::timeout(Duration::from_secs(10), server.requests.recv())
        .await
        .unwrap();
    assert!(first.is_some());
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
    tokio::time::sleep(BACKOFF * 4).await;
    server.assert_finished();
}

#[tokio::test]
async fn expires_during_transfer_and_does_not_schedule_more_work() {
    let mut server = Fixture::new(Client::builder(), vec![Reply::Stall]).await;
    let mut events = Vec::new();
    let bounded = ReadPolicy::new(3, Duration::from_millis(500), BACKOFF).unwrap();
    let result = bounded
        .observe(&server.client, &FeDummy {}, |e| events.push(e))
        .await;
    assert!(matches!(result, Err(Error::Timeout)));
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].outcome, Outcome::Deadline);
    assert!(events[0].retry_after.is_none());
    server.next(ACTION);
    server.assert_finished();
}

#[tokio::test]
async fn truncated_error_bodies_preserve_the_status_and_stop_retries() {
    for status in [403, 429, 503] {
        let partial = format!(
            "HTTP/1.1 {status} Error\r\nContent-Length: 16\r\nConnection: close\r\n\r\nshort"
        );
        let mut server =
            Fixture::new(Client::builder(), vec![Reply::Raw(partial.into_bytes())]).await;
        let mut attempts = Vec::new();
        let result = policy()
            .observe(&server.client, &FeDummy {}, |event| attempts.push(event))
            .await;
        assert!(matches!(result, Err(Error::Http(code)) if code == status));
        assert_eq!(attempts.len(), 1);
        assert_eq!(attempts[0].outcome, Outcome::Http(status));
        assert!(attempts[0].retry_after.is_none());
        server.next(ACTION);
        server.assert_finished();
    }
}

#[tokio::test]
async fn reports_ticket_source_and_elapsed_time_without_credentials() {
    use crate::auth::{TICKET_KEY_BYTES, TestStore, TicketSource};
    let store = Arc::new(TestStore::default());
    let build = || identity().shared_tickets(store.clone(), &[2; TICKET_KEY_BYTES]);
    let mut events = Vec::new();
    let first = Fixture::new(
        build(),
        vec![reply(200, test_response()), last_number(), last_number()],
    )
    .await;
    for _ in 0..2 {
        policy()
            .observe(&first.client, &lookup(), |event| events.push(event))
            .await
            .unwrap();
    }
    let restarted = Fixture::new(build(), vec![last_number()]).await;
    policy()
        .observe(&restarted.client, &lookup(), |event| events.push(event))
        .await
        .unwrap();
    store
        .denied
        .store(true, std::sync::atomic::Ordering::SeqCst);
    assert!(
        policy()
            .observe(&restarted.client, &lookup(), |event| events.push(event))
            .await
            .is_err()
    );
    assert_eq!(events.len(), 4);
    let expected = [
        Some(TicketSource::Login),
        Some(TicketSource::Memory),
        Some(TicketSource::Shared),
        None,
    ];
    for (event, source) in events.iter().zip(expected) {
        assert_eq!(event.ticket_source, source);
        assert!(event.ticket_elapsed.unwrap() <= event.preparation);
    }
    assert_eq!(events[3].outcome, Outcome::Preparation);
    let debug = format!("{events:?}");
    for field in [CUIT, "sample-token", "sample-sign"] {
        assert!(!debug.contains(field));
    }
}
