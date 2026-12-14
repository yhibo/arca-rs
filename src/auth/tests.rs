use super::*;
use crate::Fault;
use std::sync::atomic::{AtomicUsize, Ordering};
use tokio::sync::oneshot;

mod signing;
pub(crate) use signing::test_credentials;

fn response_at(now: OffsetDateTime, ttl: time::Duration) -> String {
    let generation = (now - time::Duration::minutes(1)).format(&Rfc3339).unwrap();
    let expiration = (now + ttl).format(&Rfc3339).unwrap();
    format!(
        r#"<s:Envelope xmlns:s="{SOAP}"><s:Body><loginCmsResponse xmlns="{NS}">
      <loginCmsReturn><![CDATA[<?xml version="1.0" encoding="UTF-8"?>
        <loginTicketResponse version="1.0"><header>
          <source>cn=wsaahomo</source><destination>cn=test</destination>
          <uniqueId>1</uniqueId><generationTime>{generation}</generationTime>
          <expirationTime>{expiration}</expirationTime>
        </header>
        <credentials><token>sample-token</token><sign>sample-sign</sign></credentials>
        </loginTicketResponse>]]></loginCmsReturn></loginCmsResponse></s:Body></s:Envelope>"#
    )
}

pub(crate) fn test_response() -> String {
    response_at(OffsetDateTime::now_utc(), time::Duration::hours(1))
}

#[test]
fn service_names_follow_the_tra_contract() {
    let now = OffsetDateTime::now_utc();
    for valid in [
        "wsfe",
        "sire-ws",
        "ws_sr_constancia_inscripcion",
        "ws_sr_padron_a10",
        &"a".repeat(32),
    ] {
        assert!(ticket_request(valid, now).is_ok(), "{valid}");
    }
    for invalid in [
        "",
        "ab",
        "3wsa",
        "ws fe",
        "<wsfe/>",
        "wsfe\n",
        &"a".repeat(33),
    ] {
        assert_eq!(ticket_request(invalid, now), Err(AuthError::InvalidService));
    }
}

#[test]
fn escaped_response_preserves_opaque_credentials_and_redacts_debug() {
    let now = OffsetDateTime::now_utc().to_offset(time::macros::offset!(-3));
    let xml = response_at(now, time::Duration::hours(1));
    let (head, rest) = xml.split_once("<![CDATA[").unwrap();
    let (inner, tail) = rest.split_once("]]>").unwrap();
    let escaped = inner
        .replace("sample-sign", "sample&amp;sign")
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let ticket = response::parse(&format!("{head}{escaped}{tail}"), now).unwrap();
    assert_eq!(ticket.token(), "sample-token");
    assert_eq!(ticket.sign(), "sample&sign");
    assert!(!format!("{ticket:?}").contains("sample"));
}

#[test]
fn reject_ambiguous_incomplete_and_untrusted_ticket_xml() {
    let now = OffsetDateTime::now_utc();
    let xml = test_response();
    for bad in [
        xml.replace(NS, "urn:foreign"),
        xml.replace("loginCmsReturn", "wrongMethod"),
        xml.replace(
            "</loginCmsResponse>",
            "<loginCmsReturn>second</loginCmsReturn></loginCmsResponse>",
        ),
        xml.replace(
            "<loginTicketResponse ",
            "<!DOCTYPE a [<!ENTITY b 'data'>]><loginTicketResponse ",
        ),
        xml.replace("<credentials>", "<credentials xmlns='urn:foreign'>"),
        xml.replace("<credentials>", "<credentials><token>first</token>"),
        xml.replace("sample-token", "<x>wrapped</x>"),
        xml.replace("sample-token", "prefix<!--hidden-->suffix"),
        xml.replace("sample-sign", " "),
        xml.replace("<uniqueId>1", "<uniqueId>-1"),
        xml.replace("</header>", "<unexpected/></header>"),
        xml.replace("version=\"1.0\"><header>", "version=\"1.1\"><header>"),
    ] {
        let error = response::parse(&bad, now).unwrap_err();
        assert!(!format!("{error:?} {error}").contains("sample"));
    }
}

#[test]
fn ticket_times_are_checked_before_caching() {
    let now = OffsetDateTime::now_utc();
    for bad in [
        response_at(now, time::Duration::ZERO),
        response_at(now, time::Duration::hours(-1)),
        response_at(now, time::Duration::hours(25)),
        response_at(now + time::Duration::hours(1), time::Duration::hours(1)),
        response_at(now, time::Duration::hours(1))
            .replace("<expirationTime>", "<expirationTime>bad"),
    ] {
        assert!(matches!(
            response::parse(&bad, now),
            Err(Error::Auth(AuthError::InvalidTicketTime))
        ));
    }
}

async fn login() -> Result<Ticket, Error> {
    response::parse(&test_response(), OffsetDateTime::now_utc())
}

#[tokio::test(start_paused = true)]
async fn clients_and_services_are_isolated_and_renew_after_expiration() {
    let auth = Arc::new(Auth::new(test_credentials()));
    let calls = Arc::new(AtomicUsize::new(0));
    let mut clients = Vec::new();
    for _ in 0..32 {
        let auth = Arc::clone(&auth);
        let calls = Arc::clone(&calls);
        clients.push(tokio::spawn(async move {
            auth.cached("wsfe", || async move {
                calls.fetch_add(1, Ordering::Relaxed);
                tokio::task::yield_now().await;
                login().await
            })
            .await
            .unwrap()
        }));
    }
    let first = clients.pop().unwrap().await.unwrap();
    for client in clients {
        assert!(Arc::ptr_eq(&client.await.unwrap(), &first));
    }
    assert_eq!(calls.load(Ordering::Relaxed), 1);
    let other_service = auth.cached("wsfex", login).await.unwrap();
    let other_client = Auth::new(test_credentials())
        .cached("wsfe", login)
        .await
        .unwrap();
    assert!(!Arc::ptr_eq(&first, &other_service));
    assert!(!Arc::ptr_eq(&first, &other_client));
    tokio::time::advance(Duration::from_secs(3599)).await;
    assert!(Arc::ptr_eq(
        &first,
        &auth.cached("wsfe", login).await.unwrap()
    ));
    tokio::time::advance(Duration::from_secs(2)).await;
    let renewed = auth.cached("wsfe", login).await.unwrap();
    assert!(!Arc::ptr_eq(&first, &renewed));
}

#[tokio::test]
async fn cancelling_the_initiator_does_not_lose_a_ticket_or_block_other_services() {
    let auth = Arc::new(Auth::new(test_credentials()));
    let (started, pending) = oneshot::channel();
    let (done, release) = oneshot::channel();
    let task = {
        let auth = Arc::clone(&auth);
        tokio::spawn(async move {
            auth.cached("wsfe", || async {
                started.send(()).unwrap();
                release.await.unwrap();
                login().await
            })
            .await
        })
    };
    pending.await.unwrap();
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
    tokio::time::timeout(Duration::from_secs(2), auth.cached("wsfex", login))
        .await
        .unwrap()
        .unwrap();
    done.send(()).unwrap();
    let result = auth.cached("wsfe", || async { Err(Error::Timeout) }).await;
    assert!(result.is_ok(), "a second login was attempted");
}

#[tokio::test(start_paused = true)]
async fn login_failures_observe_wsaa_cooldowns_and_terminal_faults() {
    for (code, wait) in [
        ("wsaa.internalError", 60),
        ("wsn.unavailable", 60),
        ("coe.alreadyAuthenticated", 600),
    ] {
        let auth = Auth::new(test_credentials());
        let first = auth
            .cached("wsfe", || async move {
                Err(Error::SoapFault(Fault(code.into())))
            })
            .await;
        assert!(matches!(first, Err(Error::SoapFault(_))));
        tokio::time::advance(Duration::from_secs(wait - 1)).await;
        assert!(matches!(
            auth.cached("wsfe", login).await,
            Err(Error::Auth(AuthError::CoolingDown { .. }))
        ));
        tokio::time::advance(Duration::from_secs(1)).await;
        auth.cached("wsfe", login).await.unwrap();
    }
    let auth = Auth::new(test_credentials());
    auth.cached("wsfe", || async {
        Err(Error::SoapFault(Fault("coe.notAuthorized".into())))
    })
    .await
    .unwrap_err();
    tokio::time::advance(Duration::from_secs(3600)).await;
    assert!(matches!(
        auth.cached("wsfe", login).await,
        Err(Error::Auth(AuthError::Blocked))
    ));
    auth.cached("wsfex", login).await.unwrap();
}
