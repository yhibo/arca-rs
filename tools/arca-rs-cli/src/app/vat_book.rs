//! Offline sales import pair for IVA Simple. The sales layouts are on pp. 1
//! and 3 of ARCA's registration design. See docs/vat-book.md for the rules.
//! Never use query caches, mutable contacts, PDFs or simulated authorizations.
use super::{
    Home, Profile, Result, Value,
    home::{self, Entry},
    invoice, json,
};
use crate::billing::{self, State};
use arca_rs::{Decimal, Environment, Nillable};
use arca_rs_invoicing::{Amount, VatRate};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

const USAGE: &str = "Usá arca --profile Negocio vat-book sales AAAA-MM [--output CARPETA_NUEVA].";
const PERIOD: &str = "Indicá un mes calendario terminado en Argentina, con formato AAAA-MM.";
const MISMATCH: &str = "El historial no coincide con los comprobantes guardados. Revisá los originales y las copias de respaldo.";
const UNSUPPORTED: &str = "El mes incluye comprobantes fuera de alcance. Solo se exportan ventas nacionales A y B, incluidas las MiPyME.";
const INCOMPLETE: &str = "Hay operaciones pendientes o en conflicto. Revisá invoice list y usá invoice reconcile antes de exportar.";
const TAX: &str = "No se pudo determinar el código de operación o la composición del IVA. Revisá los comprobantes con alícuota cero o tratamientos especiales.";
const HEADER: &str = "LIBRO_IVA_DIGITAL_VENTAS_CBTE.txt";
const RATES: &str = "LIBRO_IVA_DIGITAL_VENTAS_ALICUOTAS.txt";
const HEADER_BYTES: usize = 266;
const RATE_BYTES: usize = 62;
const NAME_BYTES: usize = 30;
const END: &[u8] = b"\r\n";
const MAX_FILE: usize = 10_000_000; // Uncompressed TXT limit in IVA Simple.
const TOO_LARGE: &str =
    "Se excede el límite de 10 MB por TXT. No se generó una exportación parcial.";

pub(super) fn run(home: &Home, args: &[&str]) -> Result<Value> {
    let (month, path) = match args {
        ["sales", month] => (*month, None),
        ["sales", month, "--output", path] if !path.is_empty() && !path.starts_with('-') => {
            (*month, Some(Path::new(path)))
        }
        _ => return Err(USAGE.into()),
    };
    let period = period(month, &home::today())?;
    let book = collect(home.profile()?, &home.state.profiles, &period)?;
    if let Some(path) = path {
        book.save(path)?;
    }
    Ok(book.report(month, path.is_some()))
}

// Compare calendar months in the same Argentina offset used by invoice creation.
fn period(value: &str, today: &str) -> Result<String> {
    let Some((year, month)) = value.split_once('-') else {
        return Err(PERIOD.into());
    };
    if year.len() != 4 || month.len() != 2 {
        return Err(PERIOD.into());
    }
    let key = format!("{year}{month}");
    if billing::date(&format!("{key}01")).is_err()
        || key.as_str() >= today.get(..6).ok_or(PERIOD)?
    {
        return Err(PERIOD.into());
    }
    Ok(key)
}

#[derive(Default)]
struct Book {
    headers: Vec<u8>,
    rates: Vec<u8>,
    profiles: usize,
    observed: usize,
    rejected: usize,
}

fn collect(selected: &Profile, profiles: &BTreeMap<String, Profile>, month: &str) -> Result<Book> {
    if selected.environment != "production" {
        return Err(
            "Elegí un perfil de producción. Las pruebas y simulaciones no integran el Libro IVA."
                .into(),
        );
    }
    let mut book = Book::default();
    let mut points = BTreeSet::new();
    let mut sales = BTreeMap::new();
    for p in profiles
        .values()
        .filter(|p| p.environment == "production" && p.issuer == selected.issuer)
    {
        if !points.insert(p.point_of_sale) {
            return Err(MISMATCH.into());
        }
        book.profiles += 1;
        for (id, entry) in &p.invoices {
            let req = &entry.invoice;
            if req.point_of_sale != p.point_of_sale
                || *id != invoice::identifier(p, req)
                || billing::date(&req.issue_date).is_err()
            {
                return Err(MISMATCH.into());
            }
            // Verify the date as part of the bound request before filtering.
            // A changed issue date must not quietly move an approval out of scope.
            let in_month = req.issue_date.starts_with(month);
            let outcome = entry.outcome.as_ref();
            match (entry.state.as_str(), outcome.map(|v| v.state)) {
                ("approved", Some(State::Approved)) | ("observed", Some(State::Observed)) => {
                    outcome
                        .ok_or(MISMATCH)?
                        .verify(Environment::Production, p.issuer, req)
                        .map_err(|_| MISMATCH)?;
                    if !in_month {
                        continue;
                    }
                }
                ("rejected", Some(State::Rejected))
                    if outcome.is_some_and(|v| v.cae.is_none() && v.expires.is_none()) =>
                {
                    book.rejected += usize::from(in_month);
                    continue;
                }
                ("pending", None | Some(State::Pending)) | ("conflict", Some(State::Conflict)) => {
                    if in_month {
                        return Err(INCOMPLETE.into());
                    }
                    continue;
                }
                _ => return Err(MISMATCH.into()),
            }
            let series = (p.point_of_sale, req.voucher_type);
            if sales.insert((series, req.number), entry).is_some() {
                return Err(MISMATCH.into());
            }
        }
    }
    if sales.is_empty() {
        return Err("No hay ventas autorizadas locales para ese mes. Verificá los demás sistemas antes de declarar sin movimiento.".into());
    }
    // Both files follow the same series and number order, regardless of the
    // profile's default voucher class or textual key format.
    let mut previous = None;
    for ((series, number), entry) in sales {
        if let Some((last, n)) = previous
            && series == last
            && number != n + 1
        {
            return Err("Faltan números intermedios en una serie del mes. Conciliá el historial antes de exportar.".into());
        }
        book.push(selected.issuer, entry)?;
        previous = Some((series, number));
    }
    Ok(book)
}

fn cents(value: &Decimal) -> Result<u64> {
    value
        .as_str()
        .parse::<Amount>()
        .map(Amount::cents)
        .map_err(|_| MISMATCH.into())
}

fn currency(code: &str, rate: &str) -> Result<String> {
    // The system table lists numeric currency codes without the leading zeros.
    let supported = matches!(code, "PES" | "DOL")
        || (code.len() == 3
            && code.bytes().all(|b| b.is_ascii_digit())
            && matches!(
                code.parse::<u8>(),
                Ok(
                    2
                    | 7
                    | 9..=12
                    | 14..=16
                    | 18
                    | 19
                    | 21
                    | 23..=36
                    | 39..=47
                    | 49
                    | 51..=57
                    | 59..=64,
                )
            ));
    if !supported || !billing::positive_rate(rate) {
        return Err(
            "La moneda o cotización no figura en el formato admitido por el Libro IVA.".into(),
        );
    }
    let (whole, fraction) = rate.split_once('.').unwrap_or((rate, ""));
    Ok(format!("{code}{whole:0>4}{fraction:0<6}"))
}

// The CLI restricts printed names to printable Latin-1. Its characters have
// identical byte values in Windows-1252. Never truncate or substitute a name.
fn buyer(name: &str) -> Result<[u8; NAME_BYTES]> {
    let mut bytes = [b' '; NAME_BYTES];
    let mut target = bytes.iter_mut();
    for c in name.trim().chars() {
        if c.is_control() || c > 'ÿ' {
            return Err("El nombre del comprador no admite codificación ANSI.".into());
        }
        *target.next().ok_or("La razón social del comprador supera 30 caracteres ANSI. El Libro IVA requiere una revisión manual.")?=c as u8;
    }
    if name.trim().is_empty() {
        return Err(MISMATCH.into());
    }
    Ok(bytes)
}

fn finish(file: &mut Vec<u8>, start: usize, width: usize) -> Result<()> {
    if file.len() != start + width {
        return Err(MISMATCH.into());
    }
    if file.len() + END.len() > MAX_FILE {
        return Err(TOO_LARGE.into());
    }
    file.extend_from_slice(END);
    Ok(())
}

impl Book {
    fn rate(&mut self, key: &str, base: u64, code: i32, tax: u64) -> Result<()> {
        let start = self.rates.len();
        self.rates
            .extend_from_slice(format!("{key}{base:015}{code:04}{tax:015}").as_bytes());
        finish(&mut self.rates, start, RATE_BYTES)
    }

    fn push(&mut self, issuer: i64, entry: &Entry) -> Result<()> {
        let req = &entry.invoice;
        if !matches!(req.voucher_type,1..=4|6..=9|201..=203|206..=208)
            || !matches!(req.document_type, 80 | 86 | 87 | 96)
        {
            return Err(UNSUPPORTED.into());
        }
        // ARCA sales validation manual, field 3, ordinary points < 09998.
        if !(1..9_998).contains(&req.point_of_sale) {
            return Err("El punto de venta está fuera del intervalo ordinario de Libro IVA (00001 a 09997).".into());
        }
        let row = billing::sales_row(issuer, req).map_err(|_| MISMATCH)?;
        if entry.total != row.imp_total.as_str()
            || Some(entry.currency.as_str()) != row.mon_id.as_deref()
        {
            return Err(MISMATCH.into());
        }
        if row.tributos.is_some() || cents(&row.imp_trib)? != 0 {
            return Err(
                "El mes incluye tributos adicionales que requieren clasificación manual.".into(),
            );
        }
        let name = buyer(&req.customer_name)?;
        let total = cents(&row.imp_total)?;
        let other = cents(&row.imp_tot_conc)?;
        let exempt = cents(&row.imp_op_ex)?;
        let money = currency(
            &entry.currency,
            row.mon_cotiz.as_ref().ok_or(MISMATCH)?.as_str(),
        )?;
        let key = format!(
            "{:03}{:05}{:020}",
            req.voucher_type, req.point_of_sale, req.number
        );
        let mut net = 0;
        let mut vat = 0;
        let (count, operation) = if let Some(groups) = &row.iva {
            let n = groups.alic_iva.len();
            if !(1..=9).contains(&n) {
                return Err(TAX.into());
            }
            for group in &groups.alic_iva {
                let Nillable::Value(group) = group else {
                    return Err(MISMATCH.into());
                };
                // A taxable 0% rate does not identify the required operation code.
                if group.id == VatRate::Zero as i32 {
                    return Err(TAX.into());
                }
                let base = cents(&group.base_imp)?;
                let amount = cents(&group.importe)?;
                net += base;
                vat += amount;
                self.rate(&key, base, group.id, amount)?;
            }
            (n, ' ')
        } else {
            let code = match (exempt > 0, other > 0) {
                (true, false) => 'E',
                (false, true) => 'N',
                _ => return Err(TAX.into()),
            };
            self.rate(&key, 0, VatRate::Zero as i32, 0)?;
            (1, code)
        };
        // At most 9 groups of 15 digits each, comfortably within u64.
        if net != cents(&row.imp_neto)?
            || vat != cents(&row.imp_iva)?
            || net + vat + other + exempt != total
        {
            return Err(MISMATCH.into());
        }
        let start = self.headers.len();
        // Fields 1–7. One record per voucher, so the first and last numbers coincide.
        self.headers.extend_from_slice(
            format!(
                "{}{key}{:020}{:02}{:020}",
                req.issue_date, req.number, req.document_type, req.document_number
            )
            .as_bytes(),
        );
        self.headers.extend_from_slice(&name);
        // Fields 9–12. Then four unused 15-digit perception/internal-tax fields.
        self.headers
            .extend_from_slice(format!("{total:015}{other:015}{:015}{exempt:015}", 0).as_bytes());
        self.headers.extend([b'0'; 4 * 15]);
        self.headers
            .extend_from_slice(format!("{money}{count}{operation}").as_bytes());
        // No other taxes. Field 22 is a public utility date, not CAE expiry.
        self.headers.extend([b'0'; 15 + 8]);
        finish(&mut self.headers, start, HEADER_BYTES)?;
        self.observed += usize::from(entry.state == "observed");
        Ok(())
    }

    fn save(&self, path: &Path) -> Result<()> {
        // Claim a new directory exclusively only after validating the entire month.
        // No replace mode, including for an existing empty directory or symlink.
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        builder
            .create(path)
            .map_err(|_| "Elegí una carpeta nueva dentro de un directorio privado existente.")?;
        let rates = path.join(RATES);
        let header = path.join(HEADER);
        if let Err(error) = home::save(&rates, &self.rates, false) {
            let _ = fs::remove_dir(path);
            return Err(error);
        }
        if let Err(error) = home::save(&header, &self.headers, false) {
            let _ = fs::remove_file(rates);
            let _ = fs::remove_dir(path);
            return Err(error);
        }
        Ok(())
    }

    fn report(&self, month: &str, saved: bool) -> Value {
        json!({
            "title":if saved {"Libro IVA Ventas exportado"}else{"Libro IVA Ventas validado localmente"},
            "period":month, "scope":"all_local_production_profiles_for_issuer",
            "profiles":self.profiles,"vouchers":self.headers.len()/(HEADER_BYTES+END.len()),
            "rates":self.rates.len()/(RATE_BYTES+END.len()),"observed":self.observed,
            "excluded_rejections":self.rejected,"currency_mode":"original",
            "saved":saved,"submitted":false,
            "message":"Incluye todos los perfiles locales de producción del mismo emisor. Conciliá con ARCA y otros sistemas. Importes en moneda original. Sin presentación."
        })
    }
}

#[cfg(test)]
mod tests;
