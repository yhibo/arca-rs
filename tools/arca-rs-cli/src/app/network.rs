//! Explicit homologation only. A login warms the SDK cache without a business call.
use super::{
    Result, Value,
    home::{self, Files, Home, Profile},
    json,
};
use arca_rs::{
    Client, Credentials, Cuit, Environment, Nillable,
    auth::{MAX_RECORD_BYTES, StoreError, StoreFuture, TICKET_KEY_BYTES, TicketScope, TicketStore},
    services::{ws_sr_constancia_inscripcion as registry, wsfev1 as fe, wsfexv1 as fex},
};
use sha2::{Digest, Sha256};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};
use zeroize::Zeroizing;

const HOMO: &str = "Elegí un perfil de homologación. El simulador no accede a ARCA.";
const CRED: &str =
    "No se pudo validar el certificado y su clave. Revisá arca doctor y el formato de la clave.";
const LOGIN: &str = "Usá arca login --help para vincular las credenciales de homologación.";
const ACCESS: &str = "WSAA no confirmó el acceso. Verificá la asociación y si hay un ticket vigente para el servicio.";
const CACHE: &str = "No se pudo abrir la clave de tickets. Usá una clave privada de 32 bytes separada del directorio de datos.";

fn hex_id(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut id = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(&mut id, "{byte:02x}").expect("writing to String");
    }
    id
}

struct Store {
    directory: PathBuf,
    issuer: Cuit,
    signer: [u8; 32],
}
impl Store {
    fn name(&self, scope: &TicketScope) -> std::result::Result<PathBuf, StoreError> {
        if scope.environment() != Environment::Homologation
            || scope.represented_cuit() != &self.issuer
            || scope.certificate_sha256() != &self.signer
            || !matches!(
                scope.service(),
                "wsfe" | "wsfex" | "wsfecred" | "ws_sr_constancia_inscripcion" | "wscdc"
            )
        {
            return Err(StoreError::Denied);
        }
        let name = hex_id(&scope.storage_key());
        Ok(self.directory.join(name))
    }
    fn existing(&self, path: &Path) -> std::result::Result<Option<Vec<u8>>, StoreError> {
        match path.symlink_metadata() {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Ok(m) if m.is_file() => home::read(path, MAX_RECORD_BYTES as u64)
                .map(Some)
                .map_err(|_| StoreError::Unavailable),
            _ => Err(StoreError::Unavailable),
        }
    }
}
impl TicketStore for Store {
    fn authorize<'a>(&'a self, scope: &'a TicketScope) -> StoreFuture<'a, ()> {
        Box::pin(async move { self.name(scope).map(drop) })
    }
    fn load<'a>(&'a self, scope: &'a TicketScope) -> StoreFuture<'a, Option<Vec<u8>>> {
        Box::pin(async move { self.existing(&self.name(scope)?) })
    }
    fn compare_exchange<'a>(
        &'a self,
        scope: &'a TicketScope,
        expected: Option<&'a [u8]>,
        replacement: &'a [u8],
    ) -> StoreFuture<'a, bool> {
        Box::pin(async move {
            let path = self.name(scope)?;
            // All commands hold the workspace OS lock. Guard the CAS even if
            // two clients within the same process ever share this directory.
            let lock = std::fs::OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(false)
                .open(self.directory.join("cache.lock"))
                .map_err(|_| StoreError::Unavailable)?;
            lock.try_lock().map_err(|_| StoreError::Unavailable)?;
            if self.existing(&path)?.as_deref() != expected {
                return Ok(false);
            }
            home::save(&path, replacement, expected.is_some())
                .map_err(|_| StoreError::Unavailable)?;
            Ok(true)
        })
    }
}

pub fn runtime() -> Result<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|_| "No se pudo iniciar la red.".into())
}
fn private(path: &Path, limit: u64) -> Result<Zeroizing<Vec<u8>>> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if path
            .symlink_metadata()
            .map_err(|_| CRED)?
            .permissions()
            .mode()
            & 0o077
            != 0
        {
            return Err("El archivo privado requiere permisos 600 o 400.".into());
        }
    }
    home::read(path, limit).map(Zeroizing::new)
}
fn connect(root: &Path, p: &Profile, files: &Files) -> Result<Client> {
    if p.environment != "homologation" {
        return Err(HOMO.into());
    }
    let cert = home::read(&files.cert, crate::MAX_FILE)?;
    let key = private(&files.key, crate::MAX_FILE)?;
    let id = p.issuer.to_string().parse::<Cuit>().map_err(|_| CRED)?;
    let env = Environment::Homologation;
    let credentials = if files.encrypted {
        let pass = crate::identity::secret()
            .map_err(|_| "Pasá la contraseña por entrada estándar desde tu gestor.")?;
        Credentials::from_encrypted_pem(env, &cert, &key, &pass)
    } else {
        Credentials::from_pem(env, &cert, &key)
    }
    .map_err(|_| CRED)?;
    let signer = *credentials.certificate_sha256();
    let directory = root.join("tickets");
    home::directory(&directory)?;
    let store = Store {
        directory,
        issuer: id.clone(),
        signer,
    };
    let ticket_key = files.ticket_key.canonicalize().map_err(|_| CACHE)?;
    if ticket_key.starts_with(root.canonicalize().map_err(|_| CACHE)?) {
        return Err(CACHE.into());
    }
    let raw = private(&files.ticket_key, TICKET_KEY_BYTES as u64).map_err(|_| CACHE)?;
    let secret: &[u8; TICKET_KEY_BYTES] = raw.as_slice().try_into().map_err(|_| CACHE)?;
    let builder = Client::builder()
        .identity(id, credentials)
        .shared_tickets(Arc::new(store), secret);
    builder
        .build()
        .map_err(|_| "No se pudo configurar el cliente de homologación.".into())
}
pub fn client(home: &Home) -> Result<Client> {
    let p = home.profile()?;
    if p.sandbox() {
        return Err(HOMO.into());
    }
    connect(&home.root, p, p.login.as_ref().ok_or(LOGIN)?)
}
pub fn login(home: &mut Home, args: &[&str]) -> Result<Value> {
    let p = home.profile()?;
    if p.environment != "homologation" {
        return Err(HOMO.into());
    }
    let mut options = super::Options::new(
        args,
        &["--cert", "--key", "--ticket-key", "--service"],
        &["--encrypted"],
    )?;
    let service = options.take("--service").unwrap_or("wsfev1");
    if !matches!(
        service,
        "wsfev1" | "wsfexv1" | "wsfecred" | "ws_sr_constancia_inscripcion" | "wscdc"
    ) {
        return Err(LOGIN.into());
    }
    let absolute = |name: &str| std::fs::canonicalize(name).map_err(|_| CRED.to_string());
    let files = if let Some(cert) = options.take("--cert") {
        let cert = absolute(cert)?;
        let key = absolute(options.take("--key").ok_or(LOGIN)?)?;
        let ticket_key = if let Some(path) = options.take("--ticket-key") {
            absolute(path)?
        } else if let Some(existing) = &p.login {
            existing.ticket_key.clone()
        } else {
            let dir = PathBuf::from(std::env::var_os("ARCA_KEY_HOME").unwrap_or_else(|| {
                home.root
                    .with_file_name(".arca-session-keys")
                    .into_os_string()
            }));
            if !dir.is_absolute() {
                return Err(CACHE.into());
            }
            home::directory(&dir)?;
            let dir = dir.canonicalize().map_err(|_| CACHE)?;
            let root = home.root.canonicalize().map_err(|_| CACHE)?;
            if dir.starts_with(&root) {
                return Err(CACHE.into());
            }
            let path = dir.join(hex_id(&Sha256::digest(root.as_os_str().as_encoded_bytes())));
            if !path.try_exists().map_err(|_| CACHE)? {
                let mut secret = Zeroizing::new([0u8; TICKET_KEY_BYTES]);
                getrandom::fill(secret.as_mut()).map_err(|_| CACHE)?;
                home::save(&path, secret.as_ref(), false)?;
            }
            path
        };
        Files {
            cert,
            key,
            ticket_key,
            encrypted: options.flag("--encrypted"),
        }
    } else {
        if !options.empty() {
            return Err(LOGIN.into());
        }
        p.login.clone().ok_or(LOGIN)?
    };
    let client = connect(&home.root, p, &files)?;
    let result =
        runtime()?.block_on(async {
            match service {
                "wsfev1" => client.authenticate::<fe::FeCompUltimoAutorizado>().await,
                "wsfexv1" => client.authenticate::<fex::FexGetLastId>().await,
                "wsfecred" => client
                    .authenticate::<arca_rs::services::wsfecred::ConsultarMontoObligadoRecepcion>()
                    .await,
                "wscdc" => {
                    client
                        .authenticate::<arca_rs::services::wscdc::ComprobanteConstatar>()
                        .await
                }
                _ => client.authenticate::<registry::GetPersonaV2>().await,
            }
        });
    if let Err(e) = result {
        home.commit("login", "failed")?;
        return Err(match e {
            arca_rs::Error::Connect => {
                "No se pudo conectar a WSAA. Revisá la conectividad y la confianza TLS."
            }
            arca_rs::Error::Timeout => {
                "Tiempo de espera agotado en WSAA. Revisá el estado antes de volver a intentar."
            }
            arca_rs::Error::Auth(arca_rs::auth::AuthError::Store(_)) => {
                "El almacén local no confirmó el acceso. Conservá el registro y su clave original."
            }
            _ => ACCESS,
        }
        .into());
    }
    home.profile_mut()?.login = Some(files);
    home.commit("login", "authenticated")?;
    Ok(
        json!({"title":"WSAA · homologación","service":service,"authenticated":true,"business_access":"unchecked","message":"Ticket disponible. La autorización de negocio se comprueba al consultar cada servicio."}),
    )
}
// Do not log server-provided descriptions. A valid HTTP exchange may still be
// a business rejection. Only publish the numeric codes, never raw SOAP.
fn business_errors(errors: Option<&fe::ArrayOfErr>) -> Result<()> {
    let Some(errors) = errors.filter(|e| !e.err.is_empty()) else {
        return Ok(());
    };
    let codes = errors
        .err
        .iter()
        .take(8)
        .map(|item| match item {
            Nillable::Value(e) => e.code.to_string(),
            _ => "sin código".into(),
        })
        .collect::<Vec<_>>();
    Err(format!(
        "WSFE informó errores ({}). Revisá la configuración del emisor en homologación.",
        codes.join(", ")
    ))
}
const NO_POINTS: &str = "WSFE no devolvió una lista utilizable de puntos de venta. Revisá el alta en homologación. No se infiere que no existan.";
const NO_ACTIVITIES: &str =
    "WSFE no devolvió una lista utilizable de actividades. Revisá el alta en homologación.";

fn points(response: fe::FePtoVentaResponse) -> Result<Value> {
    business_errors(response.errors.as_ref())?;
    let list = response.result_get.ok_or(NO_POINTS)?.pto_venta;
    let mut seen = std::collections::BTreeSet::new();
    let mut rows = Vec::with_capacity(list.len());
    for row in list {
        let Nillable::Value(p) = row else {
            return Err(NO_POINTS.into());
        };
        if !(1..=99_998).contains(&p.nro)
            || !seen.insert(p.nro)
            || p.emision_tipo
                .as_deref()
                .is_none_or(|name| name.trim().is_empty())
            || !matches!(p.bloqueado.as_deref(), Some("S" | "N"))
        {
            return Err(NO_POINTS.into());
        }
        rows.push(
            json!({"point":p.nro,"type":p.emision_tipo,"blocked":p.bloqueado,"closed":p.fch_baja}),
        );
    }
    if rows.is_empty() {
        return Err(NO_POINTS.into());
    }
    Ok(json!({"title":"Puntos de venta · homologación","rows":rows}))
}

fn activities(response: fe::FeActividadesResponse) -> Result<Value> {
    business_errors(response.errors.as_ref())?;
    let list = response.result_get.ok_or(NO_ACTIVITIES)?.actividades_tipo;
    let mut rows = Vec::with_capacity(list.len());
    for row in list {
        let Nillable::Value(a) = row else {
            return Err(NO_ACTIVITIES.into());
        };
        if a.id <= 0 || a.desc.as_deref().is_none_or(|s| s.trim().is_empty()) {
            return Err(NO_ACTIVITIES.into());
        }
        rows.push(json!({"id":a.id,"order":a.orden,"description":a.desc}));
    }
    if rows.is_empty() {
        return Err(NO_ACTIVITIES.into());
    }
    Ok(json!({"title":"Actividades · homologación","rows":rows}))
}

async fn quote(c: &Client, code: &str, date: Option<&str>) -> Result<Value> {
    if code.len() != 3
        || !code
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
    {
        return Err("Usá el código de tres caracteres de WSFE, por ejemplo DOL.".into());
    }
    if let Some(date) = date {
        time::Date::parse(
            date,
            time::macros::format_description!("[year][month][day]"),
        )
        .map_err(|_| "Fecha inválida. Usá AAAAMMDD.")?;
    }
    let response = c
        .execute(&fe::FeParamGetCotizacion {
            mon_id: Some(code.to_owned()),
            fch_cotiz: date.map(str::to_owned),
        })
        .await
        .map_err(|_| ACCESS)?
        .fe_param_get_cotizacion_result
        .ok_or("Respuesta de cotización incompleta.")?;
    business_errors(response.errors.as_ref())?;
    let r = response
        .result_get
        .filter(|r| r.mon_id.as_deref() == Some(code))
        .ok_or("No hay cotización para esa moneda y fecha.")?;
    Ok(
        json!({"title":"Cotización · homologación","currency":code,"date":r.fch_cotiz,"rate":r.mon_cotiz.as_str()}),
    )
}

pub fn query(home: &Home, args: &[&str]) -> Result<Value> {
    let c = client(home)?;
    runtime()?.block_on(async {
        match args {
            ["taxpayer","lookup",number]=>{
                let number=if *number=="self"{home.profile()?.issuer.to_string()}else{number.to_string()};
                let id=number.parse::<Cuit>().map_err(|_|"CUIT inválido.")?;
                let r=arca_rs_registry::Lookup::new(&id).map_err(|_|"CUIT inválido.")?.registration(&c).await.map_err(|_|"No se pudo verificar la respuesta de Constancia v2.")?;
                let data=r.data().datos_generales.as_ref();
                Ok(json!({"title":"Constancia · homologación","status":format!("{:?}",r.status()),"timestamp":r.timestamp(),"name":data.and_then(|d|d.razon_social.as_deref()),"first_name":data.and_then(|d|d.nombre.as_deref()),"last_name":data.and_then(|d|d.apellido.as_deref())}))
            }
            ["points","list"]=>points(c.execute(&fe::FeParamGetPtosVenta{}).await.map_err(|_|ACCESS)?.fe_param_get_ptos_venta_result.ok_or(NO_POINTS)?),
            ["activities","list"]=>activities(c.execute(&fe::FeParamGetActividades{}).await.map_err(|_|ACCESS)?.fe_param_get_actividades_result.ok_or(NO_ACTIVITIES)?),
            ["rates",code]=>quote(&c,code,None).await,
            ["rates",code,date]=>quote(&c,code,Some(date)).await,
            _=>Err("Usá arca points list, arca activities list, arca taxpayer lookup CUIT|self o arca rates DOL [AAAAMMDD].".into())
        }
    })
}

#[cfg(feature = "checks")]
pub fn verify(home: &Home, path: &str) -> Result<Value> {
    let data = home::read(Path::new(path), crate::MAX_FILE)?;
    let doc = crate::document(
        std::str::from_utf8(&data)
            .map_err(|_| "QR inválido.")?
            .trim(),
    )
    .map_err(|_| "QR inválido.")?;
    let request = arca_rs_checks::Check::from_document(&doc)
        .map_err(|_| "El comprobante no es apto para esta consulta WSCDC en pesos.")?;
    let c = client(home)?;
    let report = runtime()?
        .block_on(request.execute(&c))
        .map_err(|_| "No se pudo constatar en WSCDC.")?;
    Ok(
        json!({"title":"WSCDC · homologación","outcome":format!("{:?}",report.outcome()),"observations":report.observations().len(),"errors":report.errors().len()}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn points_distinguish_empty_errors_from_an_unusable_or_rejected_list() {
        let make_point = || {
            Nillable::Value(fe::PtoVenta {
                nro: 1,
                emision_tipo: Some("Prueba".into()),
                bloqueado: Some("N".into()),
                fch_baja: None,
            })
        };
        let reply = |pto_venta| fe::FePtoVentaResponse {
            result_get: Some(fe::ArrayOfPtoVenta { pto_venta }),
            errors: Some(fe::ArrayOfErr { err: vec![] }),
            events: None,
        };
        assert!(points(reply(vec![])).is_err());
        assert!(points(reply(vec![make_point(), make_point()])).is_err());
        assert_eq!(
            points(reply(vec![make_point()])).unwrap()["rows"][0]["point"],
            1
        );
        let mut rejection = reply(vec![make_point()]);
        rejection.errors = Some(fe::ArrayOfErr {
            err: vec![Nillable::Value(fe::Err {
                code: 123,
                msg: Some("private text".into()),
            })],
        });
        let msg = points(rejection).unwrap_err();
        assert!(msg.contains("123") && !msg.contains("private text"));
    }
}
