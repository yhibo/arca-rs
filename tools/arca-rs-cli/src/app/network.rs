//! Profiles select exactly one environment for WSAA, the ticket store and business calls.
mod catalogs;
#[cfg(feature = "checks")]
mod manual;
mod passphrase;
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

pub(super) fn builder(env: Environment) -> arca_rs::ClientBuilder {
    match env {
        Environment::Homologation => Client::builder(),
        Environment::Production => Client::builder().production(),
    }
}
const CRED: &str =
    "No se pudo validar el certificado y su clave. Revisá arca doctor y el formato de la clave.";
const LOGIN: &str = "Usá arca login --help para vincular las credenciales de este ambiente.";
const ACCESS: &str = "WSAA no confirmó el acceso. Verificá la asociación y si hay un ticket vigente para el servicio.";
const CACHE: &str = "No se pudo abrir la clave de tickets. Usá una clave privada de 32 bytes separada del directorio de datos.";

pub(super) fn hex_id(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut id = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(&mut id, "{byte:02x}").expect("writing to String");
    }
    id
}

struct Store {
    environment: Environment,
    directory: PathBuf,
    issuer: Cuit,
    signer: [u8; 32],
}
impl Store {
    fn name(&self, scope: &TicketScope) -> std::result::Result<PathBuf, StoreError> {
        if scope.environment() != self.environment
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
fn connect(
    home: &Home,
    p: &Profile,
    files: &Files,
    passphrase: Option<Zeroizing<Vec<u8>>>,
) -> Result<(Client, [u8; 32])> {
    let root = &home.root;
    let env = p.remote_environment()?;
    let cert = home::read(&files.cert, crate::MAX_FILE)?;
    let key = private(&files.key, crate::MAX_FILE)?;
    let id = p.issuer.to_string().parse::<Cuit>().map_err(|_| CRED)?;

    let credentials = if files.encrypted {
        let pass = passphrase.map_or_else(passphrase::read, Ok)?;
        Credentials::from_encrypted_pem(env, &cert, &key, &pass)
    } else {
        Credentials::from_pem(env, &cert, &key)
    }
    .map_err(|_| CRED)?;
    let signer = *credentials.certificate_sha256();
    if files.signer.is_some_and(|hash| hash != signer) {
        return Err("Cambió el certificado. Revisá la rotación y volvé a vincularlo con login --cert y --key.".into());
    }
    if home.state.profiles.values().any(|other| {
        other.environment != p.environment
            && other.login.as_ref().is_some_and(|linked| {
                linked.signer == Some(signer)
                    || linked.cert == files.cert
                    || linked.key == files.key
            })
    }) {
        return Err("El certificado o la clave ya están vinculados en otro ambiente. Usá archivos independientes.".into());
    }
    let directory = root.join("tickets");
    home::directory(&directory)?;
    let store = Store {
        environment: env,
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
    let builder = builder(env)
        .identity(id, credentials)
        .shared_tickets(Arc::new(store), secret);
    builder
        .build()
        .map(|client| (client, signer))
        .map_err(|_| "No se pudo configurar el cliente para el ambiente seleccionado.".into())
}
pub fn client(home: &Home) -> Result<Client> {
    invoice_client(home, None)
}

pub(super) fn invoice_client(
    home: &Home,
    passphrase: Option<Zeroizing<Vec<u8>>>,
) -> Result<Client> {
    let p = home.profile()?;
    let env = p.remote_environment()?;
    let files = p.login.as_ref().ok_or(LOGIN)?;
    if env == Environment::Production && files.signer.is_none() {
        return Err(LOGIN.into());
    }
    connect(home, p, files, passphrase).map(|(client, _)| client)
}
pub fn login(home: &mut Home, args: &[&str]) -> Result<Value> {
    let p = home.profile()?;
    p.remote_environment()?;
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
    let mut files = if let Some(cert) = options.take("--cert") {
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
            signer: None,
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
    let (client, signer) = connect(home, p, &files, None)?;
    files.signer = Some(signer);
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
            arca_rs::Error::SoapFault(fault) if fault.code() == "coe.alreadyAuthenticated" => "WSAA ya emitió un ticket para este certificado y servicio. Reutilizá la caché original o esperá antes de iniciar sesión otra vez.",
            _ => ACCESS,
        }
        .into());
    }
    home.profile_mut()?.login = Some(files);
    home.commit("login", "authenticated")?;
    Ok(
        json!({"title":"WSAA","service":service,"authenticated":true,"business_access":"unchecked","message":"Ticket disponible. La autorización de negocio se comprueba al consultar cada servicio."}),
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
        "WSFE informó errores ({}). Revisá la configuración del emisor en este ambiente.",
        codes.join(", ")
    ))
}
const NO_POINTS: &str = "WSFE no devolvió una lista utilizable de puntos de venta. Revisá el alta en este ambiente. No se infiere que no existan.";
const NO_ACTIVITIES: &str =
    "WSFE no devolvió una lista utilizable de actividades. Revisá el alta en este ambiente.";

// WSFEv1 manual, general errors, code 602. An explicit no-data answer
// is different from an empty/malformed success or a mixed rejection.
fn no_results(errors: Option<&fe::ArrayOfErr>) -> bool {
    matches!(errors.map(|e| e.err.as_slice()),Some([Nillable::Value(e)]) if e.code == 602)
}
fn points(response: fe::FePtoVentaResponse) -> Result<Value> {
    if response
        .result_get
        .as_ref()
        .is_none_or(|r| r.pto_venta.is_empty())
        && no_results(response.errors.as_ref())
    {
        return Ok(
            json!({"title":"Puntos de venta","status":"no_results","code":602,"rows":[],"message":"WSFE no devolvió puntos para este emisor y ambiente. Revisá si hay puntos habilitados para Web Services. No se deduce la situación de otros ambientes."}),
        );
    }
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
    Ok(json!({"title":"Puntos de venta","status":"ok","rows":rows}))
}

fn activities(response: fe::FeActividadesResponse) -> Result<Value> {
    if response
        .result_get
        .as_ref()
        .is_none_or(|r| r.actividades_tipo.is_empty())
        && no_results(response.errors.as_ref())
    {
        return Ok(
            json!({"title":"Actividades","status":"no_results","code":602,"rows":[],"message":"WSFE no devolvió actividades para este emisor y ambiente. Revisá la inscripción en el ambiente elegido. No se deduce la situación de otros ambientes."}),
        );
    }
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
    Ok(json!({"title":"Actividades","status":"ok","rows":rows}))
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
    Ok(json!({"title":"Cotización","currency":code,"date":r.fch_cotiz,"rate":r.mon_cotiz.as_str()}))
}

pub fn query(home: &Home, args: &[&str]) -> Result<Value> {
    let c = client(home)?;
    runtime()?.block_on(async {
        match args {
            ["taxpayer","lookup",_] | ["monotributo","current"]=>{
                let id=match args {
                    ["taxpayer","lookup",number] if *number!="self"=>number.parse::<Cuit>().map_err(|_|"CUIT inválido.")?,
                    _=>c.represented_cuit().ok_or(LOGIN)?.clone(),
                };
                let r=arca_rs_registry::Lookup::new(&id).map_err(|_|"CUIT inválido.")?.registration(&c).await.map_err(|_|"No se pudo verificar la respuesta de Constancia v2.")?;
                if args[0]=="monotributo"{return Ok(super::monotributo::registration(&r))}
                let data=r.data().datos_generales.as_ref();
                let vat = match r.vat() {
                    arca_rs_registry::Inference::Inferred(ev) => json!({"status":"inferred","tax_code":ev.tax.code(),"tax":format!("{:?}",ev.tax),"period":ev.period,"source":format!("{:?}",ev.source),"timestamp":ev.timestamp}),
                    arca_rs_registry::Inference::Unknown(reason) => json!({"status":"unknown","reason":format!("{reason:?}")}),
                    _ => json!({"status":"unknown"}),
                };
                Ok(json!({"title":"Constancia","vat_evidence":vat,"status":format!("{:?}",r.status()),"timestamp":r.timestamp(),"name":data.and_then(|d|d.razon_social.as_deref()),"first_name":data.and_then(|d|d.nombre.as_deref()),"last_name":data.and_then(|d|d.apellido.as_deref())}))
            }
            ["points","list"]|["tables","points"] => fetch_points(&c).await,
            ["activities","list"]|["tables","activities"] => fetch_activities(&c).await,
            ["tables",name]=>catalogs::get(&c,name,&home.profile()?.class).await,
            ["fce","threshold",buyer,date]=>catalogs::threshold(&c,buyer,date).await,
            ["rates",code]=>quote(&c,code,None).await,
            ["rates",code,date]=>quote(&c,code,Some(date)).await,
            _=>Err("Usá arca points list, arca activities list, arca taxpayer lookup CUIT|self o arca rates DOL [AAAAMMDD].".into())
        }
    })
}

#[cfg(feature = "checks")]
pub fn verify(home: &Home, path: &str, manual_input: bool) -> Result<Value> {
    let data = home::read(Path::new(path), crate::MAX_FILE)?;
    let request = if manual_input {
        manual::parse(&data)?
    } else {
        let doc = crate::document(
            std::str::from_utf8(&data)
                .map_err(|_| "QR inválido.")?
                .trim(),
        )
        .map_err(|_| "QR inválido.")?;
        arca_rs_checks::Check::from_document(&doc)
            .map_err(|_| "El comprobante no es apto para esta consulta WSCDC en pesos.")?
    };
    let c = client(home)?;
    let report = runtime()?
        .block_on(request.execute(&c))
        .map_err(|_| "No se pudo constatar en WSCDC.")?;
    Ok(
        json!({"title":"WSCDC","outcome":format!("{:?}",report.outcome()),"observations":report.observations().len(),"errors":report.errors().len()}),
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

async fn fetch_points(client: &Client) -> Result<Value> {
    points(
        client
            .execute(&fe::FeParamGetPtosVenta {})
            .await
            .map_err(|_| NO_POINTS)?
            .fe_param_get_ptos_venta_result
            .ok_or(NO_POINTS)?,
    )
}

async fn fetch_activities(client: &Client) -> Result<Value> {
    activities(
        client
            .execute(&fe::FeParamGetActividades {})
            .await
            .map_err(|_| NO_ACTIVITIES)?
            .fe_param_get_actividades_result
            .ok_or(NO_ACTIVITIES)?,
    )
}

fn check_list(reply: &Result<Value>, point: Option<u32>) -> &'static str {
    let Ok(data) = reply else { return "error" };
    if data["status"] == "no_results" {
        return "no_results";
    }
    let Some(rows) = data["rows"].as_array().filter(|v| !v.is_empty()) else {
        return "error";
    };
    if let Some(pos) = point
        && !rows.iter().any(|row| {
            row["point"] == pos
                && row["blocked"] == "N"
                && (row["closed"].is_null() || row["closed"] == "" || row["closed"] == "NULL")
        })
    {
        return "unconfirmed";
    }
    "ok"
}

pub fn readiness(home: &Home) -> Result<Value> {
    let p = home.profile()?;
    let c = client(home)?;
    runtime()?.block_on(async {
        c.authenticate::<fe::FeCompUltimoAutorizado>().await.map_err(|_|ACCESS)?;
        let points=check_list(&fetch_points(&c).await,Some(p.point_of_sale));
        let activities=check_list(&fetch_activities(&c).await,None);
        let series=crate::billing::last(&c,p.point_of_sale,p.kind()).await;
        let numbering=match series {Ok(0..=99_999_998) => "ok",Ok(_)=>"unconfirmed",Err(_)=>"error"};
        let ready = [points,activities,numbering].iter().all(|s|*s=="ok");
        let message=if ready {
            "Lecturas correctas. Revisá la fecha y el número antes de emitir. Esto no garantiza autorización."
        } else if points=="no_results" || activities=="no_results" {
            "WSFE 602 · Sin resultados en este ambiente. Revisá points list y activities list. Una numeración válida por sí sola no confirma el alta."
        } else {
            "Hay controles sin confirmar. Revisá el punto, las actividades y la serie por separado."
        };
        Ok(json!({"title":"Preparación para facturar · WSFE","ready":ready,"authenticated":true,"submitted":false,
            "rows":[{"check":"WSAA","status":"ok"},{"check":"Punto de venta","status":points},
                    {"check":"Actividades","status":activities},{"check":"Numeración","status":numbering}],"message":message}))
    })
}

#[cfg(test)]
mod diagnostics {
    use super::*;
    fn errors(codes: &[i32]) -> Option<fe::ArrayOfErr> {
        Some(fe::ArrayOfErr {
            err: codes
                .iter()
                .map(|&code| {
                    Nillable::Value(fe::Err {
                        code,
                        msg: Some("private reason".into()),
                    })
                })
                .collect(),
        })
    }

    #[test]
    fn no_matching_records_is_a_business_answer_only_for_a_clean_602() {
        for codes in [&[602][..], &[602, 500], &[500], &[]] {
            let p = points(fe::FePtoVentaResponse {
                result_get: None,
                events: None,
                errors: errors(codes),
            });
            let a = activities(fe::FeActividadesResponse {
                result_get: None,
                events: None,
                errors: errors(codes),
            });
            for result in [a, p] {
                if codes == [602] {
                    assert_eq!(check_list(&result, None), "no_results");
                    let r = result.unwrap();
                    assert_eq!(r["rows"], json!([]));
                    assert_eq!(r["code"], 602);
                    assert!(!r.to_string().contains("private reason"));
                } else {
                    assert!(!result.unwrap_err().contains("private reason"));
                }
            }
        }
    }
    #[test]
    fn blocked_closed_or_different_points_do_not_confirm_readiness() {
        for (blocked, closed, point, expected) in [
            ("S", "", 1, "unconfirmed"),
            ("N", "20230101", 1, "unconfirmed"),
            ("N", "", 2, "unconfirmed"),
            ("N", "", 1, "ok"),
        ] {
            let v = Ok(json!({"rows":[{"point":point,"blocked":blocked,"closed":closed}]}));
            assert_eq!(check_list(&v, Some(1)), expected);
        }
    }
    #[test]
    fn explicit_environment_is_preserved_without_network_calls() {
        for env in [Environment::Production, Environment::Homologation] {
            let c = builder(env).build().unwrap();
            assert_eq!(c.environment(), env);
            assert!(c.represented_cuit().is_none());
        }
    }
}
