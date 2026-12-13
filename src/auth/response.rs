//! WSAA returns the ticket as XML *text* inside the SOAP payload.
use roxmltree::{Document, Node, ParsingOptions};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use tokio::time::Instant;
use zeroize::Zeroizing;

use super::{AuthError, CLOCK_SKEW, NS, Ticket};
use crate::{Error, http};

const MAX_TICKET_NODES: u32 = 128;
pub(super) const MAX_TICKET_LIFETIME: time::Duration = time::Duration::hours(24);

pub(super) fn parse(xml: &str, now: OffsetDateTime) -> Result<Ticket, Error> {
    let outer = http::document(xml)?;
    let operation = http::payload(&outer)?;
    if !operation.has_tag_name((NS, "loginCmsResponse")) {
        return Err(AuthError::InvalidResponse.into());
    }
    let [inner] = sequence(operation, Some(NS), ["loginCmsReturn"])?;
    Ok(parse_ticket(leaf(inner)?.trim(), now)?)
}

fn parse_ticket(xml: &str, now: OffsetDateTime) -> Result<Ticket, AuthError> {
    let options = ParsingOptions {
        allow_dtd: false,
        nodes_limit: MAX_TICKET_NODES,
        ..Default::default()
    };
    let doc = Document::parse_with_options(xml, options).map_err(|_| AuthError::InvalidResponse)?;
    let root = doc.root_element();
    if !root.has_tag_name("loginTicketResponse")
        || root.tag_name().namespace().is_some()
        || !matches!(root.attribute("version"), None | Some("1.0" | "1"))
    {
        return Err(AuthError::InvalidResponse);
    }
    let [header, credentials] = sequence(root, None, ["header", "credentials"])?;
    let [source, destination, id, generation, expiration] = sequence(
        header,
        None,
        [
            "source",
            "destination",
            "uniqueId",
            "generationTime",
            "expirationTime",
        ],
    )?;
    leaf(source)?;
    leaf(destination)?;
    // The response ID is assigned by WSAA. The official example differs from the TRA.
    leaf(id)?
        .trim()
        .parse::<u32>()
        .map_err(|_| AuthError::InvalidResponse)?;
    let generated = OffsetDateTime::parse(leaf(generation)?.trim(), &Rfc3339)
        .map_err(|_| AuthError::InvalidTicketTime)?;
    let expires_at = OffsetDateTime::parse(leaf(expiration)?.trim(), &Rfc3339)
        .map_err(|_| AuthError::InvalidTicketTime)?;

    // Allow small clock skew, but never extend validity past the server deadline.
    // The documented TA lifetime is 12 hours. Reject extreme values even if parseable.
    if generated > now + CLOCK_SKEW
        || expires_at <= now
        || expires_at <= generated
        || expires_at - generated > MAX_TICKET_LIFETIME
    {
        return Err(AuthError::InvalidTicketTime);
    }
    let [token, sign] = sequence(credentials, None, ["token", "sign"])?;
    Ok(Ticket {
        token: Zeroizing::new(leaf(token)?.to_owned()),
        sign: Zeroizing::new(leaf(sign)?.to_owned()),
        expires_at,
        deadline: Instant::now() + (expires_at - now).unsigned_abs(),
    })
}

// Exact direct children prevent duplicate or nested credentials from overriding
// the ticket. Restrict the inner XML to the unqualified WSAA schema.
fn sequence<'doc, const N: usize>(
    node: Node<'doc, '_>,
    namespace: Option<&str>,
    fields: [&str; N],
) -> Result<[Node<'doc, 'doc>; N], AuthError> {
    let mut result = [node; N];
    let mut children = node.children().filter(|n| {
        !n.is_comment() && !n.text().is_some_and(|s| n.is_text() && s.trim().is_empty())
    });
    for (field, entry) in fields.into_iter().zip(&mut result) {
        let next = children.next().ok_or(AuthError::InvalidResponse)?;
        if !next.has_tag_name(field) || next.tag_name().namespace() != namespace {
            return Err(AuthError::InvalidResponse);
        }
        *entry = next;
    }
    if children.next().is_some() {
        return Err(AuthError::InvalidResponse);
    }
    Ok(result)
}

fn leaf<'doc>(node: Node<'doc, '_>) -> Result<&'doc str, AuthError> {
    let text = node
        .first_child()
        .filter(Node::is_text)
        .ok_or(AuthError::InvalidResponse)?;
    if text.next_sibling().is_some() {
        return Err(AuthError::InvalidResponse);
    }
    text.text()
        .filter(|s| !s.trim().is_empty())
        .ok_or(AuthError::InvalidResponse)
}
