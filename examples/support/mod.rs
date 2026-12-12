//! Restricted on-disk sandbox credential layout for local examples.
use std::{env, fs, io::Read, path::Path};

use arca_rs::{Client, Credentials, Environment};
use zeroize::Zeroizing;

const MAX_CREDENTIAL_BYTES: usize = 64 * 1024;
// Read one extra byte to detect growth after the metadata check.
const CREDENTIAL_READ_LIMIT: usize = MAX_CREDENTIAL_BYTES + 1;
#[cfg(unix)]
const GROUP_OR_OTHER_ACCESS: u32 = 0o077;

fn private_file(path: &Path) -> Result<Zeroizing<Vec<u8>>, &'static str> {
    let kind = fs::symlink_metadata(path).map_err(|_| "missing sandbox credential file")?;
    if !kind.is_file() {
        return Err("credential files must be regular files and cannot be symlinks");
    }
    let mut file = fs::File::open(path).map_err(|_| "missing sandbox credential file")?;
    let metadata = file.metadata().map_err(|_| "cannot inspect sandbox file")?;
    if !metadata.is_file() || metadata.len() > MAX_CREDENTIAL_BYTES as u64 {
        return Err("expected a regular credential file of at most 64 KiB");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        // Validate the opened file before reading any of it. A different
        // inode or another hard link defeats the private-file contract.
        if kind.dev() != metadata.dev() || kind.ino() != metadata.ino() || metadata.nlink() != 1 {
            return Err("credential files must be private, single-link files");
        }
        if metadata.permissions().mode() & GROUP_OR_OTHER_ACCESS != 0 {
            return Err("restrict access to the sandbox files with chmod 600");
        }
    }
    let mut buf = Zeroizing::new(Vec::with_capacity(CREDENTIAL_READ_LIMIT));
    (&mut file)
        .take(CREDENTIAL_READ_LIMIT as u64)
        .read_to_end(&mut buf)
        .map_err(|_| "cannot load sandbox file")?;
    if buf.len() > MAX_CREDENTIAL_BYTES {
        return Err("sandbox file too large");
    }
    Ok(buf)
}

pub fn sandbox() -> Result<Client, Box<dyn std::error::Error>> {
    let path = env::var_os("ARCA_HOMO_DIR")
        .ok_or("set ARCA_HOMO_DIR to a private homologación directory")?;
    let dir = Path::new(&path);
    if !dir.is_absolute() {
        return Err("use an absolute directory outside the checkout".into());
    }
    let dir = dir
        .canonicalize()
        .map_err(|_| "missing sandbox directory")?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .canonicalize()
        .map_err(|_| "cannot determine checkout path")?;
    if dir.starts_with(root) {
        return Err("keep credentials outside the checkout".into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let info = dir
            .metadata()
            .map_err(|_| "cannot inspect sandbox directory")?;
        if info.permissions().mode() & GROUP_OR_OTHER_ACCESS != 0 {
            return Err("restrict access to the sandbox directory with chmod 700".into());
        }
    }
    let certificate = private_file(&dir.join("cert.pem"))?;
    let key = private_file(&dir.join("key.pem"))?;
    let issuer = private_file(&dir.join("represented.txt"))?;
    let cuit = std::str::from_utf8(&issuer)
        .map_err(|_| "invalid represented CUIT")?
        .trim()
        .parse()?;
    let credentials = Credentials::from_pem(Environment::Homologation, &certificate, &key)?;
    Ok(Client::builder().identity(cuit, credentials).build()?)
}
