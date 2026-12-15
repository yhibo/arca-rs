//! Short-lived, read-only views of remote summaries. This module has no access
//! to journal transitions. Neither cached numbers nor rows authorize a write.
use super::{
    Home, MAX_NUMBER, Profile, Result, Value, billing, entry, home, json, listed, network,
    parse_id, summary,
};
use arca_rs_invoicing::Amount;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};
use time::{Duration, OffsetDateTime, format_description::well_known::Rfc3339};

const LIFETIME: Duration = Duration::hours(24);
const MAX_ROWS: usize = 200;
const MAX_BYTES: u64 = 256 * 1024;
const DEFAULT_LIMIT: u32 = 5;
const USAGE: &str = "Usá invoice lookup ID o invoice recent [TIPO [LÍMITE]]. Agregá solo una opción al final, --offline o --refresh.";
const MISSING: &str = "No hay una consulta local completa de las últimas 24 horas. Repetí el comando con --refresh y conexión a ARCA.";
const CORRUPT: &str =
    "La copia local de consultas es inválida. Volvé a consultar con --refresh para renovarla.";
const PRIVATE: &str = "Revisá la carpeta privada queries de ARCA_HOME. Se requieren archivos regulares de hasta 256 KiB y permisos privados.";
const INVALID: &str = "No se pudo verificar el resumen del comprobante solicitado.";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Normal,
    Offline,
    Refresh,
}

#[derive(Clone, Copy)]
enum Selection {
    One(u32),
    Recent(u32),
}

fn parse(p: &Profile, args: &[&str]) -> Result<(u16, Selection, Mode)> {
    let (args, mode) = match args {
        [args @ .., "--offline"] => (args, Mode::Offline),
        [args @ .., "--refresh"] => (args, Mode::Refresh),
        _ => (args, Mode::Normal),
    };
    let (kind, selection) = match args {
        ["lookup", id] => {
            let (_, kind, number) = parse_id(p, id)?;
            (kind, Selection::One(number))
        }
        ["recent", rest @ ..] if rest.len() <= 2 => {
            let kind = rest
                .first()
                .map(|s| s.parse())
                .transpose()
                .map_err(|_| USAGE)?
                .unwrap_or_else(|| p.kind());
            let limit = rest
                .get(1)
                .map(|s| s.parse())
                .transpose()
                .map_err(|_| USAGE)?
                .unwrap_or(DEFAULT_LIMIT);
            if !(1..=billing::MAX_RECENT).contains(&limit) {
                return Err(format!(
                    "Elegí entre 1 y {} comprobantes.",
                    billing::MAX_RECENT
                ));
            }
            (kind, Selection::Recent(limit))
        }
        _ => return Err(USAGE.into()),
    };
    billing::series(p.point_of_sale, kind)?;
    Ok((kind, selection, mode))
}

// A strict allowlist keeps raw service data, authorization codes, names and
// recipient IDs out of the cache, including after changes to billing::lookup.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Summary {
    service: String,
    point_of_sale: u32,
    voucher_type: u16,
    number: u32,
    issue_date: String,
    total: String,
    currency: String,
    state: billing::State,
}

impl Summary {
    fn valid(&self, point: u32) -> bool {
        self.point_of_sale == point
            && billing::series(point, self.voucher_type).is_ok()
            && self.service
                == if billing::export_kind(self.voucher_type) {
                    "wsfexv1"
                } else {
                    "wsfev1"
                }
            && (1..=MAX_NUMBER).contains(&self.number)
            && billing::date(&self.issue_date).is_ok()
            && self
                .total
                .parse::<Amount>()
                .is_ok_and(|amount| amount.cents() > 0 && amount.to_string() == self.total)
            && self.currency.len() == 3
            && self
                .currency
                .bytes()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
            && matches!(
                self.state,
                billing::State::Approved | billing::State::Observed
            )
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Reading<T> {
    at: i64,
    value: T,
}

impl<T> Reading<T> {
    fn fresh(&self, now: i64) -> bool {
        (0..LIFETIME.whole_seconds()).contains(&now.saturating_sub(self.at))
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Cache {
    scope: String,
    // Only an online recent query can establish a series head. A single
    // lookup beyond that number invalidates it rather than guessing a new one.
    heads: BTreeMap<u16, Reading<u32>>,
    rows: Vec<Reading<Summary>>,
}

fn scope(p: &Profile) -> Result<String> {
    p.remote_environment()?;
    p.issuer
        .to_string()
        .parse::<arca_rs::Cuit>()
        .map_err(|_| INVALID)?;
    let bytes = serde_json::to_vec(&(
        "arca-cli/queries/v1",
        &p.environment,
        p.issuer,
        p.point_of_sale,
        &p.alias,
        &p.class,
    ))
    .map_err(|_| INVALID)?;
    Ok(network::hex_id(&Sha256::digest(bytes)))
}

fn metadata(path: &Path) -> Result<Option<fs::Metadata>> {
    match path.symlink_metadata() {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Ok(meta) => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if meta.permissions().mode() & 0o077 != 0 {
                    return Err(PRIVATE.into());
                }
            }
            Ok(Some(meta))
        }
        Err(_) => Err(PRIVATE.into()),
    }
}

impl Cache {
    fn path(&self, root: &Path) -> PathBuf {
        root.join("queries").join(format!("{}.json", self.scope))
    }

    fn load(root: &Path, p: &Profile, now: i64, mode: Mode) -> Result<Self> {
        let empty = Self {
            scope: scope(p)?,
            ..Self::default()
        };
        let Some(dir) = metadata(&root.join("queries"))? else {
            return Ok(empty);
        };
        if !dir.is_dir() {
            return Err(PRIVATE.into());
        }
        let path = empty.path(root);
        let Some(file) = metadata(&path)? else {
            return Ok(empty);
        };
        if !file.is_file() || file.len() > MAX_BYTES {
            return Err(PRIVATE.into());
        }
        let bytes = home::read(&path, MAX_BYTES)?;
        match serde_json::from_slice::<Self>(&bytes) {
            Ok(mut data) if data.valid(&empty.scope, p.point_of_sale) => {
                data.heads.retain(|_, head| head.fresh(now));
                data.rows.retain(|r| r.fresh(now));
                Ok(data)
            }
            _ if mode == Mode::Refresh => Ok(empty),
            _ => Err(CORRUPT.into()),
        }
    }

    fn valid(&self, expected: &str, point: u32) -> bool {
        let mut seen = BTreeSet::new();
        self.scope == expected
            && self.rows.len() <= MAX_ROWS
            && self
                .heads
                .iter()
                .all(|(&kind, h)| billing::series(point, kind).is_ok() && h.value <= MAX_NUMBER)
            && self.rows.iter().all(|r| {
                let s = &r.value;
                s.valid(point)
                    && seen.insert((s.voucher_type, s.number))
                    && self
                        .heads
                        .get(&s.voucher_type)
                        .is_none_or(|h| h.value >= s.number)
            })
    }

    fn save(mut self, root: &Path) -> Result<()> {
        // The workspace lock spans load, all reads and one atomic replacement.
        self.rows.drain(..self.rows.len().saturating_sub(MAX_ROWS));
        let bytes = serde_json::to_vec(&self).map_err(|_| PRIVATE)?;
        if bytes.len() as u64 > MAX_BYTES {
            return Err(PRIVATE.into());
        }
        home::directory(&root.join("queries"))?;
        home::save(&self.path(root), &bytes, true)
    }

    fn find(&self, kind: u16, number: u32) -> Option<usize> {
        self.rows
            .iter()
            .position(|r| r.value.voucher_type == kind && r.value.number == number)
    }
}

trait Reader {
    fn last(&self) -> Result<u32>;
    fn lookup(&mut self, number: u32) -> Result<Value>;
}

struct Live<'a> {
    profile: &'a Profile,
    kind: u16,
    client: arca_rs::Client,
    runtime: tokio::runtime::Runtime,
    started: bool,
}

impl Reader for Live<'_> {
    fn last(&self) -> Result<u32> {
        billing::client_scope(&self.client, self.profile.issuer)?;
        Ok(self.runtime.block_on(billing::last(
            &self.client,
            self.profile.point_of_sale,
            self.kind,
        ))?)
    }

    fn lookup(&mut self, number: u32) -> Result<Value> {
        // Keep the same sequential read budget for consecutive cache misses.
        self.runtime.block_on(async {
            if self.started {
                tokio::time::sleep(billing::RECENT_READ_INTERVAL).await;
            }
            self.started = true;
            Ok(billing::lookup(
                &self.client,
                self.profile.issuer,
                self.profile.point_of_sale,
                self.kind,
                number,
            )
            .await?)
        })
    }
}

fn stamp(time: i64) -> Result<String> {
    OffsetDateTime::from_unix_timestamp(time)
        .map_err(|_| INVALID)?
        .format(&Rfc3339)
        .map_err(|_| INVALID.into())
}

fn sandbox(p: &Profile, kind: u16, selection: Selection, args: &[&str]) -> Result<Value> {
    let mut value = match selection {
        Selection::One(_) => {
            let (id, entry) = entry(p, args[1])?;
            summary(id, entry)
        }
        Selection::Recent(limit) => {
            let rows = listed(p)
                .into_iter()
                .filter(|row| row["voucher_type"] == kind)
                .take(limit as usize)
                .collect::<Vec<_>>();
            json!({"title":"Últimos comprobantes de la serie","rows":rows,"voucher_type":kind,"count":rows.len()})
        }
    };
    value["source"] = "sandbox".into();
    value["message"] = "Simulación local. Sin conexión ni validez fiscal.".into();
    Ok(value)
}

fn query<R: Reader>(
    root: &Path,
    p: &Profile,
    args: &[&str],
    now: i64,
    connect: impl FnOnce(u16) -> Result<R>,
) -> Result<Value> {
    let (kind, selection, mode) = parse(p, args)?;
    if p.sandbox() {
        return sandbox(p, kind, selection, args);
    }
    let mut cache = Cache::load(root, p, now, mode)?;
    // Do not even open the key files on an offline read or a lookup hit.
    let mut reader = match (mode, selection) {
        (Mode::Offline, _) => None,
        (Mode::Normal, Selection::One(n)) if cache.find(kind, n).is_some() => None,
        _ => Some(connect(kind)?),
    };
    let mut fetched = 0;
    let mut row = |cache: &mut Cache, reader: &mut Option<R>, number| -> Result<Value> {
        let existing = cache.find(kind, number).map(|i| cache.rows.remove(i));
        let (reading, source) = if let Some(hit) = existing.filter(|_| mode != Mode::Refresh) {
            (hit, "cache")
        } else {
            let data = reader.as_mut().ok_or(MISSING)?.lookup(number)?;
            let value: Summary = serde_json::from_value(data).map_err(|_| INVALID)?;
            if !value.valid(p.point_of_sale) || value.voucher_type != kind || value.number != number
            {
                return Err(INVALID.into());
            }
            fetched += 1;
            (Reading { at: now, value }, "arca")
        };
        let mut view = json!(reading.value);
        view["source"] = source.into();
        view["queried_at"] = stamp(reading.at)?.into();
        cache.rows.push(reading);
        Ok(view)
    };
    let mut result = match selection {
        Selection::One(n) => {
            let mut v = row(&mut cache, &mut reader, n)?;
            if cache.heads.get(&kind).is_some_and(|h| h.value < n) {
                cache.heads.remove(&kind);
            }
            if v["source"] == "cache" {
                v["message"] =
                    "Resumen en caché. Usá --refresh para volver a consultar ARCA.".into();
            }
            v
        }
        Selection::Recent(limit) => {
            if let Some(live) = &reader {
                let latest = live.last()?;
                if latest > MAX_NUMBER {
                    return Err(INVALID.into());
                }
                // Homologation data can reset. A rollback also invalidates
                // earlier rows if the old head has rotated out of the cache.
                if cache.heads.get(&kind).is_some_and(|h| h.value > latest)
                    || cache
                        .rows
                        .iter()
                        .any(|r| r.value.voucher_type == kind && r.value.number > latest)
                {
                    cache.rows.retain(|r| r.value.voucher_type != kind);
                }
                cache.heads.insert(
                    kind,
                    Reading {
                        at: now,
                        value: latest,
                    },
                );
            }
            let head = cache.heads.get(&kind).ok_or(MISSING)?;
            let at = stamp(head.at)?;
            let rows = billing::recent_numbers(head.value, limit)
                .map(|n| row(&mut cache, &mut reader, n))
                .collect::<Result<Vec<_>>>()?;
            let cached = rows.len() - fetched;
            json!({
                "title":"Últimos comprobantes de la serie", "rows": rows, "voucher_type":kind,
                "count":rows.len(), "cached_count":cached, "fetched_count":fetched,
                "source":if reader.is_some() { "arca" } else { "cache" }, "queried_at":at,
                "message":if reader.is_some() {
                    format!("Numeración consultada en ARCA. Resúmenes nuevos {fetched} · en caché {cached}.")
                } else { format!("Datos locales del {at}. Usá --refresh para actualizar la serie.") }
            })
        }
    };
    // Failed reads never publish partial lists or overwrite a prior snapshot.
    if reader.is_some() && cache.save(root).is_err() {
        result["cache_saved"] = false.into();
        result["message"] = "Consulta completa. No se pudo actualizar la copia local.".into();
    }
    Ok(result)
}

pub(super) fn run(home: &Home, args: &[&str]) -> Result<Value> {
    let profile = home.profile()?;
    query(
        &home.root,
        profile,
        args,
        home::now().unix_timestamp(),
        |kind| {
            Ok(Live {
                profile,
                kind,
                client: network::client(home)?,
                runtime: network::runtime()?,
                started: false,
            })
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_800_000_000;
    const ONE: &[&str] = &["lookup", "1-1"];
    const OFFLINE: &[&str] = &["lookup", "1-1", "--offline"];
    const RECENT: &[&str] = &["recent", "11", "3"];
    const LOCAL: &[&str] = &["recent", "11", "3", "--offline"];

    fn profile() -> Profile {
        Profile {
            alias: "Perfil ficticio".into(),
            environment: "homologation".into(),
            issuer: super::super::EXAMPLE_ISSUER,
            point_of_sale: 1,
            class: "C".into(),
            ..Profile::default()
        }
    }

    struct Fake {
        latest: u32,
        kind: u16,
        fail: Option<u32>,
    }

    impl Reader for Fake {
        fn last(&self) -> Result<u32> {
            Ok(self.latest)
        }

        fn lookup(&mut self, number: u32) -> Result<Value> {
            if self.fail == Some(number) {
                return Err("lectura interrumpida".into());
            }
            Ok(json!({
                "service":if billing::export_kind(self.kind) { "wsfexv1" } else { "wsfev1" },
                "point_of_sale":1, "voucher_type":self.kind, "number":number,
                "issue_date":"20261215", "total":"123.45", "currency":"PES", "state":"observed"
            }))
        }
    }

    fn online(latest: u32) -> impl FnOnce(u16) -> Result<Fake> {
        move |kind| {
            Ok(Fake {
                latest,
                kind,
                fail: None,
            })
        }
    }

    fn disconnected(_: u16) -> Result<Fake> {
        panic!("an offline query opened credentials")
    }

    #[test]
    fn invalid_or_overly_detailed_responses_never_become_cache_entries() {
        let mut fake = online(1)(11).unwrap();
        let original = fake.lookup(1).unwrap();
        for (key, value) in [
            ("point_of_sale", json!(2)),
            ("service", json!("wsfexv1")),
            ("voucher_type", json!(5)),
            ("number", json!(0)),
            ("state", json!("pending")),
            ("total", json!("0.00")),
            ("currency", json!("PES\n")),
            ("issue_date", json!("20261235")),
            ("unexpected", json!("unrelated field")),
        ] {
            let mut modified = original.clone();
            modified[key] = value;
            assert!(
                !serde_json::from_value::<Summary>(modified).is_ok_and(|s| s.valid(1)),
                "{key}"
            );
        }
    }

    #[test]
    fn recents_only_fetch_missing_rows_and_preserve_their_original_timestamps() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let p = profile();
        let a = query(root, &p, ONE, NOW, online(1)).unwrap();
        assert_eq!(a["source"], "arca");
        assert!(query(root, &p, LOCAL, NOW, disconnected).is_err());
        let hit = query(root, &p, ONE, NOW + 1, disconnected).unwrap();
        assert_eq!(hit["source"], "cache");
        assert_eq!(a["queried_at"], hit["queried_at"]);
        let b = query(root, &p, RECENT, NOW + 2, online(3)).unwrap();
        assert_eq!(b["fetched_count"], 2);
        assert_eq!(b["cached_count"], 1);
        assert_eq!(b["rows"][0]["number"], 3);
        assert_eq!(b["rows"][2]["queried_at"], a["queried_at"]);
        let c = query(root, &p, LOCAL, NOW + 3, disconnected).unwrap();
        assert_eq!(c["cached_count"], 3);
        assert_eq!(c["source"], "cache");
        assert_eq!(c["queried_at"], b["queried_at"]);
        let d = query(root, &p, RECENT, NOW + 4, online(4)).unwrap();
        assert_eq!(d["rows"][0]["number"], 4);
        assert_eq!(d["fetched_count"], 1);
        let fresh = query(
            root,
            &p,
            &["recent", "11", "3", "--refresh"],
            NOW + 5,
            online(4),
        )
        .unwrap();
        assert_eq!(fresh["fetched_count"], 3);
        assert_eq!(fresh["rows"][2]["queried_at"], fresh["queried_at"]);
    }

    #[test]
    fn refreshing_one_series_preserves_other_series_and_unrequested_numbers() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let p = profile();
        query(root, &p, RECENT, NOW, online(3)).unwrap();
        query(root, &p, &["recent", "19"], NOW, online(2)).unwrap();
        query(
            root,
            &p,
            &["recent", "11", "1", "--refresh"],
            NOW + 1,
            online(3),
        )
        .unwrap();
        let local = query(root, &p, LOCAL, NOW + 2, disconnected).unwrap();
        assert_eq!(local["rows"][0]["queried_at"], stamp(NOW + 1).unwrap());
        assert_eq!(local["rows"][1]["queried_at"], stamp(NOW).unwrap());
        let export = query(
            root,
            &p,
            &["recent", "19", "--offline"],
            NOW + 2,
            disconnected,
        )
        .unwrap();
        assert_eq!(export["count"], 2);
        assert_eq!(export["queried_at"], stamp(NOW).unwrap());
    }

    #[test]
    fn incomplete_refresh_is_never_presented_as_a_success_or_a_cached_fallback() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let p = profile();
        query(root, &p, RECENT, NOW, online(3)).unwrap();
        let refresh = ["recent", "11", "3", "--refresh"];
        assert!(
            query(root, &p, &refresh, NOW + 1, |kind| Ok(Fake {
                kind,
                latest: 4,
                fail: Some(3)
            }))
            .is_err()
        );
        let prior = query(root, &p, LOCAL, NOW + 2, disconnected).unwrap();
        assert_eq!(prior["rows"][0]["number"], 3);
        assert_eq!(prior["rows"][0]["queried_at"], stamp(NOW).unwrap());
        query(root, &p, &["lookup", "1-4"], NOW + 3, online(4)).unwrap();
        assert!(query(root, &p, LOCAL, NOW + 4, disconnected).is_err());
        let reset = query(root, &p, RECENT, NOW + 5, online(0)).unwrap();
        assert_eq!(reset["count"], 0);
        assert!(query(root, &p, OFFLINE, NOW + 5, disconnected).is_err());
        assert_eq!(
            query(root, &p, LOCAL, NOW + 5, disconnected).unwrap()["count"],
            0
        );
    }

    #[test]
    fn cache_cannot_cross_profile_boundaries_or_masquerade_as_a_different_series() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let p = profile();
        query(root, &p, ONE, NOW, online(1)).unwrap();
        let path = Cache::load(root, &p, NOW, Mode::Offline)
            .unwrap()
            .path(root);
        let text = fs::read_to_string(&path).unwrap();
        assert!(!text.contains(&p.issuer.to_string()) && !text.contains(&p.alias));
        let variants = [
            Profile {
                alias: "Otra".into(),
                ..profile()
            },
            Profile {
                environment: "production".into(),
                ..profile()
            },
            Profile {
                point_of_sale: 2,
                ..profile()
            },
            Profile {
                issuer: super::super::EXAMPLE_BUYER,
                ..profile()
            },
            Profile {
                class: "A".into(),
                ..profile()
            },
        ];
        for other in variants {
            let wrong = Cache::load(root, &other, NOW, Mode::Offline)
                .unwrap()
                .path(root);
            assert_ne!(path, wrong);
            home::save(&wrong, text.as_bytes(), false).unwrap();
            assert!(Cache::load(root, &other, NOW, Mode::Offline).is_err());
        }
        assert!(
            query(
                root,
                &p,
                &["lookup", "019-1-1", "--offline"],
                NOW,
                disconnected
            )
            .is_err()
        );
        let export = query(root, &p, &["lookup", "019-1-1"], NOW, online(1)).unwrap();
        assert_eq!(export["service"], "wsfexv1");
        assert_eq!(
            query(root, &p, ONE, NOW, disconnected).unwrap()["service"],
            "wsfev1"
        );
    }

    #[test]
    fn expiry_checks_each_row_and_does_not_extend_on_hits() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let p = profile();
        let expiry = NOW + LIFETIME.whole_seconds();
        query(root, &p, ONE, NOW, online(1)).unwrap();
        assert!(query(root, &p, OFFLINE, NOW - 1, disconnected).is_err());
        query(root, &p, RECENT, expiry - 1, online(3)).unwrap();
        assert!(query(root, &p, LOCAL, expiry, disconnected).is_err());
        assert!(query(root, &p, OFFLINE, expiry, disconnected).is_err());
        let fresh = query(root, &p, RECENT, expiry, online(3)).unwrap();
        assert_eq!(fresh["fetched_count"], 1);
    }

    #[test]
    fn cache_bounds_cannot_be_bypassed_by_truncated_or_unexpected_data() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let p = profile();
        for end in [50, 100, 150, 200, 201] {
            query(root, &p, &["recent", "11", "50"], NOW, online(end)).unwrap();
        }
        let cache = Cache::load(root, &p, NOW, Mode::Offline).unwrap();
        assert_eq!(cache.rows.len(), MAX_ROWS);
        assert!(cache.find(11, 201).is_some());
        let file = cache.path(root);
        let mut broken = json!(cache);
        broken["rows"][0]["value"]["unexpected"] = true.into();
        home::save(&file, &serde_json::to_vec(&broken).unwrap(), true).unwrap();
        assert!(query(root, &p, LOCAL, NOW, disconnected).is_err());
        query(root, &p, &["lookup", "1-1", "--refresh"], NOW, online(1)).unwrap();
        query(root, &p, OFFLINE, NOW, disconnected).unwrap();
        fs::File::create(file)
            .unwrap()
            .set_len(MAX_BYTES + 1)
            .unwrap();
        assert!(query(root, &p, ONE, NOW, disconnected).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn paths_are_private_and_links_are_rejected_before_opening_the_reader() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let p = profile();
        let dir = root.join("queries");
        symlink(root, &dir).unwrap();
        assert!(query(root, &p, ONE, NOW, disconnected).is_err());
        fs::remove_file(&dir).unwrap();
        query(root, &p, ONE, NOW, online(1)).unwrap();
        let file = Cache::load(root, &p, NOW, Mode::Offline)
            .unwrap()
            .path(root);
        assert_eq!(dir.metadata().unwrap().permissions().mode() & 0o077, 0);
        assert_eq!(file.metadata().unwrap().permissions().mode() & 0o077, 0);
        fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
        assert!(query(root, &p, ONE, NOW, disconnected).is_err());
        fs::remove_file(&file).unwrap();
        symlink(root.join("missing.json"), &file).unwrap();
        assert!(query(root, &p, ONE, NOW, disconnected).is_err());
    }

    #[test]
    fn malformed_arguments_and_sandbox_queries_never_touch_cache_or_credentials() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let mut p = profile();
        for args in [
            &["lookup", "2-1"][..],
            &["lookup", "1-0"],
            &["lookup", "1-1", "--offline", "--refresh"],
            &["recent", "5"],
            &["recent", "11", "51"],
            &["recent", "--offline", "--refresh"],
        ] {
            assert!(query(root, &p, args, NOW, disconnected).is_err());
        }
        p.environment = "sandbox".into();
        let request = serde_json::from_value(super::super::example("C").unwrap()).unwrap();
        let mut example = super::super::prepare(&p, request).unwrap();
        example.state = "simulated".into();
        p.invoices.insert("0001-00000001".into(), example);
        assert_eq!(
            query(root, &p, ONE, NOW, disconnected).unwrap()["state"],
            "simulated"
        );
        assert_eq!(
            query(root, &p, LOCAL, NOW, disconnected).unwrap()["source"],
            "sandbox"
        );
        assert!(!root.join("queries").exists());
    }
}
