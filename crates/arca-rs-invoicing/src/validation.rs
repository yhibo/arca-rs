use std::collections::BTreeSet;

use arca_rs::{Decimal, invoice::Buyer};
use time::{
    Date,
    macros::{date, format_description},
};

use crate::{
    Associated, Class, Concept, Currency, Draft, Error, Recipient, Validated, VatStatus, amounts,
};

pub(super) const MAX_POINT: u32 = 99_998; // WSFEv1 rules 10004 and 10058.
pub(super) const REFERENCE_LIMIT: u32 = 99_999_999; // Strict upper bound in 10059.
const FIRST_PERIOD_BOUNDARY: Date = date!(2006 - 01 - 01); // Rule 10206, exclusive.
const UNCATEGORIZED_ID: i64 = 23_000_000_000; // WSFEv1 rule 10067, special placeholder.
const UNCATEGORIZED_PERCEPTION: u8 = 13;
const CURRENCY_LENGTH: usize = 3;
const QUOTE_WIDTH: usize = 4;
const QUOTE_SCALE: usize = 6;

pub(super) fn date(s: &str, field: &'static str) -> Result<Date, Error> {
    let error = Error::new(field, "expected a calendar date in YYYYMMDD format");
    if s.len() != "YYYYMMDD".len()
        || !s.bytes().all(|b| b.is_ascii_digit())
        || s.starts_with("0000")
    {
        return Err(error);
    }
    Date::parse(s, format_description!("[year][month][day]")).map_err(|_| error)
}

fn customer(draft: Draft<'_>) -> Result<(Buyer, VatStatus), Error> {
    let (buyer, status) = match draft.recipient {
        Recipient::Taxpayer(id, status) => (
            Buyer::cuit(id).map_err(|_| Error::new("DocNro", "expected a numeric CUIT"))?,
            status,
        ),
        Recipient::Consumer(id) => {
            if id.document_number() == 0 {
                return Err(Error::new(
                    "DocNro",
                    "this workflow requires an identified consumer",
                ));
            }
            if draft.voucher.class() == Class::A {
                return Err(Error::new(
                    "DocTipo",
                    "10013 requires an eligible class A taxpayer with CUIT",
                ));
            }
            (id.clone(), VatStatus::Consumer)
        }
    };
    if draft.issuer.as_str().starts_with('0') {
        return Err(Error::new("Cuit", "issuer CUIT cannot start with zero"));
    }
    if draft.issuer.as_str().parse::<i64>().ok() == Some(buyer.document_number()) {
        return Err(Error::new("DocNro", "10069 prohibits billing the issuer"));
    }
    // WSFEv1 v4.8, final table of customer VAT conditions by class.
    let class_a = matches!(
        status,
        VatStatus::Registered
            | VatStatus::Monotributo
            | VatStatus::SocialMonotributo
            | VatStatus::PromotedWorker
    );
    match draft.voucher.class() {
        Class::A if !class_a => Err(Error::new(
            "CondicionIVAReceptorId",
            "10243 disallows this status for class A",
        )),
        Class::B if class_a => Err(Error::new(
            "CondicionIVAReceptorId",
            "10243 disallows this status for class B",
        )),
        _ => Ok((buyer, status)),
    }
}

pub(super) fn rate_parts(rate: &str) -> Result<(&str, &str), Error> {
    let invalid = Error::new(
        "MonCotiz",
        "10038 requires a positive exchange rate of up to 4+6 digits",
    );
    let (whole, fraction) =
        amounts::decimal_parts(rate, QUOTE_WIDTH, QUOTE_SCALE).ok_or(invalid)?;
    let parts = (
        whole.trim_start_matches('0'),
        fraction.trim_end_matches('0'),
    );
    if parts == ("", "") {
        return Err(invalid);
    }
    Ok(parts)
}

pub(super) fn active(from: Option<&str>, until: Option<&str>, on: Date) -> Result<(), Error> {
    let start = date(from.unwrap_or_default(), "FchDesde")?;
    let end = until.map(|day| date(day, "FchHasta")).transpose()?;
    if start > on || end.is_some_and(|last| last < on) {
        return Err(Error::new(
            "ResultGet",
            "catalog entry outside its validity dates",
        ));
    }
    Ok(())
}

fn quote(currency: Currency<'_>) -> Result<Option<Decimal>, Error> {
    if matches!(currency, Currency::Pesos) {
        return Ok(Some(1.into()));
    }
    let code = currency.code();
    if code == "PES"
        || code.len() != CURRENCY_LENGTH
        || !code
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
    {
        return Err(Error::new(
            "MonId",
            "expected a three-character foreign currency code",
        ));
    }
    let Currency::Foreign { rate, .. } = currency else {
        return Ok(None);
    };
    rate_parts(rate)?;
    rate.parse()
        .map(Some)
        .map_err(|_| Error::new("MonCotiz", "invalid decimal"))
}

fn references(draft: Draft<'_>, issued: Date) -> Result<(), Error> {
    match (draft.voucher.is_note(), draft.associated) {
        (true, None) => Err(Error::new(
            "CbtesAsoc",
            "10197 requires associated vouchers or a period for notes",
        )),
        (false, None) => Ok(()),
        (false, Some(_)) => Err(Error::new(
            "CbtesAsoc",
            "this workflow supports associations on notes only",
        )),
        (true, Some(Associated::Period { start, end })) => {
            let first = date(start, "PeriodoAsoc.FchDesde")?;
            let last = date(end, "PeriodoAsoc.FchHasta")?;
            if first <= FIRST_PERIOD_BOUNDARY || last < first || last > issued {
                return Err(Error::new(
                    "PeriodoAsoc",
                    "10206–10208 require a period after 20060101 ending no later than issue",
                ));
            }
            Ok(())
        }
        (true, Some(Associated::Vouchers(entries))) => {
            if entries.is_empty() {
                return Err(Error::new(
                    "CbtesAsoc",
                    "10062 requires at least one voucher",
                ));
            }
            let mut seen = BTreeSet::new();
            for original in entries {
                if original.voucher.class() != draft.voucher.class() {
                    return Err(Error::new(
                        "CbteAsoc.Tipo",
                        "10040 requires compatible voucher classes",
                    ));
                }
                if original.issuer != draft.issuer {
                    return Err(Error::new(
                        "CbteAsoc.Cuit",
                        "this workflow requires the same issuer",
                    ));
                }
                if original.currency != draft.currency.code() {
                    return Err(Error::new(
                        "CbteAsoc.MonId",
                        "this workflow requires the same currency",
                    ));
                }
                if !(1..=MAX_POINT).contains(&original.point_of_sale) {
                    return Err(Error::new(
                        "CbteAsoc.PtoVta",
                        "10058 requires a value from 1 to 99998",
                    ));
                }
                if !(1..REFERENCE_LIMIT).contains(&original.number) {
                    return Err(Error::new(
                        "CbteAsoc.Nro",
                        "10059 requires a number from 1 to 99999998",
                    ));
                }
                if date(original.issue_date, "CbteAsoc.CbteFch")? > issued {
                    return Err(Error::new(
                        "CbteAsoc.CbteFch",
                        "this workflow requires an earlier or same-day voucher",
                    ));
                }
                if !seen.insert((original.voucher, original.point_of_sale, original.number)) {
                    return Err(Error::new(
                        "CbtesAsoc",
                        "10060 prohibits duplicate vouchers",
                    ));
                }
            }
            Ok(())
        }
    }
}

pub(super) fn validate(draft: Draft<'_>) -> Result<Validated<'_>, Error> {
    if !(1..=MAX_POINT).contains(&draft.point_of_sale) {
        return Err(Error::new(
            "PtoVta",
            "10004 requires a value from 1 to 99998",
        ));
    }
    let issued = date(draft.issue_date, "CbteFch")?;
    let (buyer, status) = customer(draft)?;
    if let Concept::Services(period) | Concept::Mixed(period) = draft.concept {
        let first = date(period.start, "FchServDesde")?;
        let last = date(period.end, "FchServHasta")?;
        if last < first {
            return Err(Error::new(
                "FchServHasta",
                "10032 requires an ordered service period",
            ));
        }
        if date(period.payment_due, "FchVtoPago")? < issued {
            return Err(Error::new(
                "FchVtoPago",
                "10036 prohibits payment due before issue",
            ));
        }
    }
    let quote = quote(draft.currency)?;
    references(draft, issued)?;
    let totals = amounts::calculate(draft)?;
    if buyer.document_number() == UNCATEGORIZED_ID
        && (draft.voucher.class() != Class::B
            || status != VatStatus::Uncategorized
            || (totals.net.cents() > 0
                && !draft
                    .taxes
                    .iter()
                    .any(|tax| tax.id == UNCATEGORIZED_PERCEPTION)))
    {
        return Err(Error::new(
            "DocNro",
            "10067 requires the class B uncategorized status and applicable perception",
        ));
    }
    Ok(Validated {
        draft,
        date: issued,
        buyer,
        status,
        quote,
        quote_cutoff: None,
        totals,
        buyers: None,
        options: None,
        activities: None,
    })
}
