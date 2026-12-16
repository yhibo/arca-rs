//! Private print preferences belong to one issuer profile. Commercial fields
//! are copied into a new request, never looked up again for a saved receipt.
use super::{Home, Options, Profile, Result, Value, home, json};
use crate::billing::{self, PrintDetails};
use serde::{Deserialize, Serialize};
use std::path::Path;

const MAX_SETTINGS: u64 = 8 * 1024;
const BAD: &str =
    "Revisá los datos de impresión. Usá arca profiles print example para ver el formato.";
const USAGE: &str = "Usá profiles print show, set ARCHIVO, example o clear --confirm.";

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Settings {
    pub issuer_name: String,
    #[serde(default)]
    pub details: PrintDetails,
    #[serde(default)]
    pub paper: Size,
}

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
pub(super) enum Size {
    #[default]
    #[serde(rename = "a4")]
    A4,
    #[serde(rename = "58")]
    Roll58,
    #[serde(rename = "80")]
    Roll80,
}

impl Size {
    pub fn select(p: &Profile, override_size: Option<&str>) -> Result<Self> {
        override_size.map_or_else(
            || Ok(p.printing.as_ref().map(|s| s.paper).unwrap_or_default()),
            Self::parse,
        )
    }
    fn parse(size: &str) -> Result<Self> {
        match size {
            "a4" => Ok(Self::A4),
            "58" => Ok(Self::Roll58),
            "80" => Ok(Self::Roll80),
            _ => Err("Usá --paper a4, 58 u 80.".into()),
        }
    }
    pub fn paper(self) -> crate::Paper {
        match self {
            Self::A4 => crate::Paper::A4,
            Self::Roll58 => crate::Paper::Roll58,
            Self::Roll80 => crate::Paper::Roll80,
        }
    }
}

impl Settings {
    fn parse(bytes: &[u8]) -> Result<Self> {
        let value: Self = serde_json::from_slice(bytes).map_err(|_| BAD)?;
        if !billing::text(&value.issuer_name, billing::ISSUER_NAME_LIMIT)
            || value.issuer_name.trim() != value.issuer_name
        {
            return Err("Revisá la razón social para el PDF.".into());
        }
        if value.details.customer_address.is_some() {
            return Err(
                "Guardá el domicilio del receptor en la agenda o en el comprobante.".into(),
            );
        }
        value.details.validate()?;
        Ok(value)
    }
}

impl Profile {
    pub(super) fn issuer_name(&self) -> &str {
        self.printing
            .as_ref()
            .map_or(&self.alias, |s| &s.issuer_name)
    }

    pub(super) fn print_details(&self, name: &str, export: bool) -> PrintDetails {
        let mut details = self
            .printing
            .as_ref()
            .filter(|s| s.issuer_name == name)
            .map(|s| s.details.clone())
            .unwrap_or_default();
        // WSFEX has its own terms of payment and destination address.
        if export {
            details.payment_terms = None;
        }
        details
    }
}

pub(super) fn sample(args: &[&str]) -> Result<Value> {
    const SAMPLE_USAGE: &str = "Usá arca invoice sample --output ejemplo.pdf [--paper a4|58|80].";
    let mut options =
        Options::new(args, &["--paper", "--output"], &[]).map_err(|_| SAMPLE_USAGE)?;
    let path = options
        .take("--output")
        .filter(|s| !s.is_empty() && *s != "-")
        .ok_or(SAMPLE_USAGE)?;
    let size = Size::parse(options.take("--paper").unwrap_or("a4"))?;
    let bytes = billing::sample(size.paper())?;
    home::save(Path::new(path), &bytes, false)?;
    Ok(json!({
        "title":"Factura A de ejemplo guardada",
        "state":"sample","paper":size,"bytes":bytes.len(),"pdf_saved":true,
        "submitted":false,"fiscal_validity":false,
        "message":"Datos ficticios y QR de ejemplo de ARCA. Sin validez fiscal."
    }))
}

pub(super) fn example() -> Value {
    json!({
        "issuer_name":"Taller Demo","paper":"a4",
        "details":{"issuer_address":"Calle de prueba 123","issuer_vat":"Monotributista",
            "activity_start":"20240101","payment_terms":"Transferencia",
            "note":"Ejemplo para simulación local"}
    })
}

pub(super) fn run(home: &mut Home, args: &[&str]) -> Result<Value> {
    let new = match args {
        ["show"] => {
            let p = home.profile()?;
            return Ok(json!({"title":"Impresión del perfil","profile":p.alias,
                "configured":p.printing.is_some(),"printing":p.printing}));
        }
        ["set", "-"] => {
            let bytes = crate::bounded(std::io::stdin().lock(), MAX_SETTINGS).map_err(|_| BAD)?;
            Some(Settings::parse(&bytes)?)
        }
        ["set", file] => Some(Settings::parse(&home::read(
            Path::new(file),
            MAX_SETTINGS,
        )?)?),
        ["clear", "--confirm"] => None,
        _ => return Err(USAGE.into()),
    };
    update(home, new)
}

// Called from the console in process, without passing private fields in argv.
pub(super) fn edit(home: &mut Home, data: &str) -> Result<Value> {
    update(home, Some(Settings::parse(data.as_bytes())?))
}

fn update(home: &mut Home, new: Option<Settings>) -> Result<Value> {
    let configured = new.is_some();
    home.profile_mut()?.printing = new;
    home.commit("profiles.print", if configured { "set" } else { "cleared" })?;
    Ok(
        json!({"title":"Preferencias de impresión actualizadas","configured":configured,
        "message":"El cambio se aplica a los nuevos borradores. Los comprobantes guardados conservan sus datos."}),
    )
}
