//! A single-user workspace. A short OS lock serializes changes across CLI processes.
use super::{Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
};
use time::{
    OffsetDateTime,
    macros::{format_description, offset},
};

pub const NO_PROFILE: &str =
    "No hay perfil activo. Empezá con arca init --demo o arca init --help.";
const STATE_VERSION: u16 = 1;
const LIMIT: u64 = 64 * 1024 * 1024;
pub(super) const LOCKED: &str =
    "Hay otro comando en curso. Esperá a que termine y repetí la consulta.";
pub const IO: &str =
    "No se pudo abrir el espacio de trabajo privado. Revisá ARCA_HOME y los permisos.";
const BAD: &str = "Archivo de estado inválido o incompatible. Conservá el original y revisá las copias de respaldo.";
const EVENTS: usize = 2000;

#[derive(Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct State {
    pub version: u16,
    pub active: Option<String>,
    pub profiles: BTreeMap<String, Profile>,
    pub events: Vec<Value>,
    seq: u64,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub alias: String,
    pub environment: String,
    pub issuer: i64,
    pub point_of_sale: u32,
    pub class: String,
    pub contacts: BTreeMap<String, Value>,
    pub templates: BTreeMap<String, Value>,
    pub invoices: BTreeMap<String, Entry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rejected_attempts: Vec<super::invoice::Record>,
    pub login: Option<Files>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) printing: Option<super::printing::Settings>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Files {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signer: Option<[u8; 32]>,
    pub cert: PathBuf,
    pub key: PathBuf,
    pub encrypted: bool,
    pub ticket_key: PathBuf,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub invoice: crate::billing::Request,
    pub total: String,
    pub currency: String,
    pub state: String,
    pub outcome: Option<crate::billing::Outcome>,
}
impl Profile {
    pub fn remote_environment(&self) -> Result<arca_rs::Environment> {
        match self.environment.as_str() {
            "homologation" => Ok(arca_rs::Environment::Homologation),
            "production" => Ok(arca_rs::Environment::Production),
            _ => Err(
                "Elegí un perfil de homologación o producción. El simulador no accede a ARCA."
                    .into(),
            ),
        }
    }
    pub fn kind(&self) -> u16 {
        match self.class.as_str() {
            "A" => 1,
            "B" => 6,
            _ => 11,
        }
    }
    pub fn next(&self, kind: u16) -> u32 {
        self.invoices
            .values()
            .filter(|i| i.invoice.voucher_type == kind && i.state != "rejected")
            .map(|i| i.invoice.number)
            .max()
            .unwrap_or(0)
            .saturating_add(1)
    }
    pub fn sandbox(&self) -> bool {
        self.environment == "sandbox"
    }
}
// Unlock explicitly. A concurrent subprocess launch can briefly share the
// open file description even after the last local handle has been closed.
struct WorkspaceLock(File);

impl Drop for WorkspaceLock {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

pub struct Home {
    pub root: PathBuf,
    _lock: WorkspaceLock,
    pub state: State,
    selected: Option<String>,
}
pub fn now() -> OffsetDateTime {
    OffsetDateTime::now_utc().to_offset(offset!(-3))
}
pub fn today() -> String {
    now()
        .format(format_description!("[year][month][day]"))
        .expect("date fits a string")
}
pub fn label(input: &str, limit: usize) -> Result<String> {
    if input.trim().is_empty()
        || input != input.trim()
        || input.chars().count() > limit
        || input
            .chars()
            .any(|c| c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
    {
        return Err("Texto vacío, demasiado largo o con caracteres de control.".into());
    }
    Ok(input.to_string())
}

pub fn directory(path: &Path) -> Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(path).map_err(|_| IO)?;
    let m = path.symlink_metadata().map_err(|_| IO)?;
    if !m.is_dir() {
        return Err(IO.into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if m.permissions().mode() & 0o077 != 0 {
            return Err("El directorio de datos debe ser privado (modo 700).".into());
        }
    }
    Ok(())
}
pub fn read(path: &Path, max: u64) -> Result<Vec<u8>> {
    let m = path
        .symlink_metadata()
        .map_err(|_| "No se pudo leer el archivo.")?;
    if !m.is_file() || m.len() > max {
        return Err("Se esperaba un archivo regular dentro del límite de tamaño.".into());
    }
    let mut data = Vec::new();
    File::open(path)
        .and_then(|f| f.take(max + 1).read_to_end(&mut data))
        .map_err(|_| IO)?;
    if data.len() as u64 > max {
        return Err(IO.into());
    }
    Ok(data)
}
pub fn save(path: &Path, data: &[u8], replace: bool) -> Result<()> {
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut f = tempfile::NamedTempFile::new_in(dir)
        .map_err(|_| "No se puede crear un archivo temporal en el destino.")?;
    f.write_all(data)
        .and_then(|_| f.as_file().sync_all())
        .map_err(|_| "No se pudo guardar el contenido completo.")?;
    if replace {
        f.persist(path).map_err(|_| IO)?;
    } else {
        f.persist_noclobber(path)
            .map_err(|_| "El archivo de destino ya existe o no se puede crear. Elegí otra ruta.")?;
    }
    #[cfg(unix)]
    File::open(dir).and_then(|d| d.sync_all()).map_err(|_| IO)?;
    Ok(())
}
impl Home {
    pub fn open(selected: Option<String>) -> Result<Self> {
        let root = if let Some(p) = std::env::var_os("ARCA_HOME") {
            PathBuf::from(p)
        } else {
            PathBuf::from(
                std::env::var_os("HOME")
                    .or_else(|| std::env::var_os("USERPROFILE"))
                    .ok_or(IO)?,
            )
            .join(".arca")
        };
        Self::open_at(root, selected)
    }
    pub(super) fn open_at(root: PathBuf, selected: Option<String>) -> Result<Self> {
        if !root.is_absolute() {
            return Err("ARCA_HOME debe ser una ruta absoluta privada.".into());
        }
        directory(&root)?;
        let lock = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(root.join("workspace.lock"))
            .map_err(|_| IO)?;
        lock.try_lock().map_err(|e| match e {
            fs::TryLockError::WouldBlock => LOCKED,
            fs::TryLockError::Error(_) => IO,
        })?;
        let lock = WorkspaceLock(lock);
        let path = root.join("workspace.json");
        let state = if path.try_exists().map_err(|_| IO)? {
            let state: State = serde_json::from_slice(&read(&path, LIMIT)?).map_err(|_| BAD)?;
            if state.version != STATE_VERSION
                || state.profiles.iter().any(|(name, p)| {
                    name != &p.alias
                        || (!p.sandbox() && p.remote_environment().is_err())
                        || p.sandbox() && p.login.is_some()
                })
                || state
                    .active
                    .as_ref()
                    .is_some_and(|a| !state.profiles.contains_key(a))
            {
                return Err(BAD.into());
            }
            state
        } else {
            State {
                version: STATE_VERSION,
                ..Default::default()
            }
        };
        Ok(Self {
            root,
            _lock: lock,
            state,
            selected,
        })
    }
    pub(super) fn explicitly_selected(&self) -> bool {
        self.selected.is_some()
    }

    pub fn follow_active(&mut self) {
        self.selected = None;
    }
    pub fn alias(&self) -> Result<&str> {
        self.selected
            .as_ref()
            .or(self.state.active.as_ref())
            .map(String::as_str)
            .ok_or_else(|| NO_PROFILE.into())
    }
    pub fn profile(&self) -> Result<&Profile> {
        self.state
            .profiles
            .get(self.alias()?)
            .ok_or_else(|| "El perfil elegido no existe. Revisá arca profiles list.".into())
    }
    pub fn profile_mut(&mut self) -> Result<&mut Profile> {
        let alias = self.alias()?.to_string();
        self.state
            .profiles
            .get_mut(&alias)
            .ok_or_else(|| NO_PROFILE.into())
    }
    pub fn commit(&mut self, event: &str, result: &str) -> Result<()> {
        self.state.seq = self.state.seq.checked_add(1).ok_or(BAD)?;
        self.state.events.push(json!({"seq":self.state.seq,"timestamp":now().unix_timestamp(),"action":event,"result":result}));
        if self.state.events.len() > EVENTS {
            self.state.events.drain(..self.state.events.len() - EVENTS);
        }
        let data = serde_json::to_vec(&self.state).map_err(|_| BAD)?;
        if data.len() as u64 > LIMIT {
            return Err("El espacio local llegó al límite de 64 MiB. Conservá un respaldo antes de continuar.".into());
        }
        let path = self.root.join("workspace.json");
        if path.try_exists().map_err(|_| IO)? {
            let backups = self.root.join("backups");
            directory(&backups)?;
            let daily = backups.join(format!("{}.json", today()));
            if !daily.try_exists().map_err(|_| IO)? {
                save(&daily, &read(&path, LIMIT)?, false)?;
            }
        }
        save(&path, &data, true)
    }
    pub fn backup(&self, path: &str) -> Result<()> {
        if self.state.profiles.is_empty() {
            return Err(NO_PROFILE.into());
        }
        let data = serde_json::to_vec(&self.state).map_err(|_| Error::from(BAD))?;
        if data.len() as u64 > LIMIT {
            return Err(BAD.into());
        }
        save(Path::new(path), &data, false)
    }
    pub fn restore(&mut self, path: &str) -> Result<()> {
        if !self.state.profiles.is_empty() {
            return Err("Restaurá en un ARCA_HOME nuevo para conservar el espacio actual.".into());
        }
        let mut data: State =
            serde_json::from_slice(&read(Path::new(path), LIMIT)?).map_err(|_| BAD)?;
        if data.version != STATE_VERSION
            || !data
                .active
                .as_ref()
                .is_some_and(|a| data.profiles.contains_key(a))
        {
            return Err(BAD.into());
        }
        for (key, p) in &mut data.profiles {
            label(key, 64)?;
            if key != &p.alias
                || (!p.sandbox() && p.remote_environment().is_err())
                || p.issuer.to_string().parse::<arca_rs::Cuit>().is_err()
                || !(1..=99_998).contains(&p.point_of_sale)
                || !matches!(p.class.as_str(), "A" | "B" | "C")
            {
                return Err(BAD.into());
            }
            p.login = None;
        }
        self.state = data;
        self.commit("restore", "local")
    }
}

impl Home {
    /// Only report workspace sizes and backup dates. Do not enumerate key
    /// files, profile names or paths provided by the operator.
    pub(super) fn inventory(&self, action: &str) -> Result<Value> {
        if !matches!(action, "status" | "backups") {
            return Err(super::USAGE.into());
        }
        let mut backups = Vec::new();
        let dir = self.root.join("backups");
        if dir.try_exists().map_err(|_| IO)? {
            if !dir.symlink_metadata().map_err(|_| IO)?.is_dir() {
                return Err(IO.into());
            }
            for file in fs::read_dir(&dir).map_err(|_| IO)? {
                let item = file.map_err(|_| IO)?;
                if !item.file_type().map_err(|_| IO)?.is_file() {
                    continue;
                }
                let name = item.file_name();
                let Some(day) = name.to_str().and_then(|n| n.strip_suffix(".json")) else {
                    continue;
                };
                if time::Date::parse(day, format_description!("[year][month][day]")).is_ok() {
                    backups.push((day.to_string(), item.metadata().map_err(|_| IO)?.len()));
                }
            }
        }
        backups.sort_unstable_by(|a, b| b.0.cmp(&a.0));
        if action == "backups" {
            let rows = backups
                .into_iter()
                .map(|(date, bytes)| json!({"date":date,"bytes":bytes}))
                .collect::<Vec<_>>();
            return Ok(
                json!({"title":"Copias diarias","rows":rows,"message":"Para recuperar una copia, usá arca restore RUTA en un ARCA_HOME vacío. Conservá el original."}),
            );
        }
        let path = self.root.join("workspace.json");
        let bytes = if path.try_exists().map_err(|_| IO)? {
            path.symlink_metadata().map_err(|_| IO)?.len()
        } else {
            0
        };
        let saved = backups.iter().map(|(_, size)| size).sum::<u64>();
        let count = self
            .state
            .profiles
            .values()
            .map(|p| p.invoices.len())
            .sum::<usize>();
        Ok(
            json!({"title":"Almacenamiento local","profiles":self.state.profiles.len(),"invoice_count":count,
            "workspace_bytes":bytes,"workspace_limit":LIMIT,"backups":backups.len(),"backup_bytes":saved,
            "message":"ARCA_HOME o ~/.arca. Las copias y los datos del espacio son privados. La clave de tickets se guarda por separado."}),
        )
    }
}
