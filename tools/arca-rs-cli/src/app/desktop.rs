//! Generate a private, opt-in shortcut. No process launch or desktop registration.
use super::{Result, Value, json};
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::{
    env, fs,
    io::{self, Write},
    path::Path,
};

const BAD_EXE: &str = "Elegí una ruta local simple y de confianza para el ejecutable de arca.";
const BAD_DIR: &str = "Elegí una carpeta nueva dentro de un directorio privado existente.";
const WRITE: &str = "No se pudo guardar el acceso directo. Revisá los permisos del destino.";

pub(super) fn create(path: &str) -> Result<Value> {
    let exe = env::current_exe()
        .and_then(fs::canonicalize)
        .map_err(|_| BAD_EXE)?;
    let metadata = exe.symlink_metadata().map_err(|_| BAD_EXE)?;
    if !metadata.is_file() {
        return Err(BAD_EXE.into());
    }
    #[cfg(unix)]
    if metadata.permissions().mode() & 0o002 != 0 {
        return Err(BAD_EXE.into());
    }
    let (name, content) = launcher(env::consts::OS, exe.to_str().ok_or(BAD_EXE)?)?;
    install(Path::new(path), name, &content)?;
    Ok(json!({
        "title": "Acceso directo creado",
        "launcher": name,
        "message": "Abrí el archivo para iniciar la consola. Si movés el ejecutable de arca, generá un acceso nuevo."
    }))
}

// Only the resolved executable is embedded. Never interpolate the destination,
// argv[0], a profile, a shell variable or the output of a command.
fn launcher(os: &str, exe: &str) -> Result<(&'static str, String)> {
    match os {
        "linux" | "macos" => {
            // Keep quoted paths literal in both /bin/sh and Desktop Entry Exec.
            // Reject field codes, interpolation, controls and extra entry keys.
            if !exe.starts_with('/')
                || exe.starts_with("//")
                || !exe.chars().all(|c| {
                    c.is_alphanumeric()
                        || "/ ._-+@()'".contains(c)
                        || ('\u{0300}'..='\u{036f}').contains(&c)
                })
            {
                return Err(BAD_EXE.into());
            }
            if os == "macos" {
                Ok(("Arca.command", format!("#!/bin/sh\nexec \"{exe}\" ui\n")))
            } else {
                Ok((
                    "arca.desktop",
                    format!(
                        "[Desktop Entry]\nType=Application\nName=Arca\n\
                     Comment=Open the arca console\nComment[es]=Abrir la consola de arca\n\
                     Icon=utilities-terminal\nTerminal=true\nExec=\"{exe}\" ui\n"
                    ),
                ))
            }
        }
        "windows" => {
            // canonicalize uses a verbatim prefix. Only accept local drive paths
            // representable without code-page conversion or cmd.exe expansion.
            let path = exe.strip_prefix(r"\\?\").unwrap_or(exe);
            let [drive, b':', b'\\', rest @ ..] = path.as_bytes() else {
                return Err(BAD_EXE.into());
            };
            if !drive.is_ascii_alphabetic()
                || !rest
                    .iter()
                    .all(|c| c.is_ascii_alphanumeric() || b"\\ ._-+@()'".contains(c))
                || !path.to_ascii_lowercase().ends_with(".exe")
            {
                return Err(BAD_EXE.into());
            }
            Ok((
                "Arca.cmd",
                format!("@echo off\r\nsetlocal DisableDelayedExpansion\r\n\"{path}\" ui\r\n"),
            ))
        }
        _ => Err("El acceso directo está disponible en macOS, Linux y Windows.".into()),
    }
}

fn install(dir: &Path, name: &str, content: &str) -> Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(false);
    #[cfg(unix)]
    builder.mode(0o700);
    builder.create(dir).map_err(|_| BAD_DIR)?;
    if write_launcher(dir, name, content).is_err() {
        // Remove only an empty folder created by this invocation.
        let _ = fs::remove_dir(dir);
        return Err(WRITE.into());
    }
    Ok(())
}

fn write_launcher(dir: &Path, name: &str, content: &str) -> io::Result<()> {
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    file.write_all(content.as_bytes())?;
    #[cfg(unix)]
    file.as_file()
        .set_permissions(fs::Permissions::from_mode(0o700))?;
    file.as_file().sync_all()?;
    file.persist_noclobber(dir.join(name))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unix_shortcuts_quote_one_absolute_executable_and_no_user_arguments() {
        let exe = "/Aplicaciones de prueba/Jose\u{301} (demo)/arca";
        let (name, mac) = launcher("macos", exe).unwrap();
        assert_eq!(name, "Arca.command");
        assert_eq!(mac, format!("#!/bin/sh\nexec \"{exe}\" ui\n"));
        let (name, linux) = launcher("linux", exe).unwrap();
        assert_eq!(name, "arca.desktop");
        assert!(linux.starts_with("[Desktop Entry]\nType=Application\nName=Arca\n"));
        assert!(linux.contains("\nIcon=utilities-terminal\nTerminal=true\n"));
        assert!(linux.ends_with(&format!("\nExec=\"{exe}\" ui\n")));
    }

    #[test]
    fn windows_accepts_local_verbatim_paths_without_shell_expansion() {
        let exe = r"C:\Program Files (x86)\Arca\arca.exe";
        let (name, text) = launcher("windows", exe).unwrap();
        assert_eq!(name, "Arca.cmd");
        assert_eq!(
            text,
            format!("@echo off\r\nsetlocal DisableDelayedExpansion\r\n\"{exe}\" ui\r\n")
        );
        assert_eq!(launcher("windows", &format!(r"\\?\{exe}")).unwrap().1, text);
        for path in [
            r"\\server\share\arca.exe",
            r"C:\%NAME%\arca.exe",
            r"C:\!NAME!\arca.exe",
            r"C:\á\arca.exe",
            r"C:\a & b\arca.exe",
            r"C:\arca.cmd",
            "C:\\a\r\nb.exe",
        ] {
            assert!(launcher("windows", path).is_err());
        }
    }

    #[test]
    fn refuses_ambiguous_paths_before_rendering() {
        for path in [
            "arca",
            "./arca",
            "/x/%f",
            "/x/=a",
            "/x/$NAME",
            "/x/\"a",
            "/x\nExec=a",
            "/x\\a",
            "/x/\u{202e}a",
        ] {
            assert!(launcher("linux", path).is_err());
            assert!(launcher("macos", path).is_err());
        }
        assert!(launcher("other", "/bin/arca").is_err());
    }

    #[test]
    fn installation_is_private_and_never_merges_into_existing_directories() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("Muestra 1");
        let (name, content) = launcher("linux", "/bin/arca").unwrap();
        assert!(install(root.path(), name, &content).is_err());
        assert!(install(&dir.join("nested"), name, &content).is_err());
        install(&dir, name, &content).unwrap();
        let file = dir.join(name);
        assert!(install(&dir, name, "different").is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), content);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        #[cfg(unix)]
        for path in [&dir, &file] {
            assert_eq!(
                fs::metadata(path).unwrap().permissions().mode() & 0o777,
                0o700
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn never_follows_an_existing_destination_link() {
        let root = tempfile::tempdir().unwrap();
        let link = root.path().join("shortcut");
        std::os::unix::fs::symlink(root.path(), &link).unwrap();
        assert!(install(&link, "Arca.command", "demo").is_err());
        assert!(!root.path().join("Arca.command").exists());
    }
}
