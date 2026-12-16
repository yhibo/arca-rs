//! A searchable index of local destinations. Typed input is only a filter.
//! It cannot become a subprocess command, a submission or a network call.
use super::{App, Code, Menu, Screen, navigate, printable};

const EXTRA: [Menu; 3] = [
    Menu {
        key: 'n',
        title: "Nuevo perfil",
        hint: "Configurá otro emisor o ambiente",
    },
    Menu {
        key: 'b',
        title: "Copia de respaldo",
        hint: "Guardar una copia privada de los perfiles",
    },
    Menu {
        key: 'r',
        title: "Actualizar inicio",
        hint: "Leer el registro local de nuevo",
    },
];

#[derive(Default)]
pub(super) struct Palette {
    pub query: String,
    pub selected: usize,
}

pub(super) fn normalize(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|ch| match ch {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            _ => ch,
        })
        .collect()
}

impl Palette {
    pub fn filter(&mut self, s: &str) -> Result<(), String> {
        if s.len() + self.query.len() > 96 || !s.chars().all(printable) {
            return Err("Usá una sola línea corta para buscar.".to_owned());
        }
        self.query.push_str(s);
        self.selected = 0;
        Ok(())
    }

    pub fn results(&self, menu: &'static [Menu]) -> Vec<&'static Menu> {
        let extra = if menu.iter().any(|m| m.key == 'n') {
            &[][..]
        } else {
            &EXTRA
        };
        let query = normalize(self.query.trim());
        let mut found: Vec<_> = menu
            .iter()
            .chain(extra)
            .filter(|m| {
                let keywords = match m.key {
                    'c' => "historial pdf credito debito",
                    'o' => "lotes batch",
                    't' => "exportacion factura electronica wsfe wsfex fce credito mipyme",
                    'g' => "impresion papel",
                    'l' => "certificado wsaa arca",
                    'a' => "contactos",
                    'f' => "venta emitir",
                    _ => "",
                };
                let line = normalize(&format!("{} {} {} {keywords}", m.key, m.title, m.hint));
                query.split_whitespace().all(|q| line.contains(q))
            })
            .collect();
        if !query.is_empty() {
            found.sort_by_key(|m| {
                (
                    m.key.to_string() != query,
                    !normalize(m.title).starts_with(&query),
                )
            });
        }
        found
    }
}

impl App<'_> {
    pub(super) fn palette_key(&mut self, key: Code, page: usize) -> Result<(), String> {
        let menu = self.menu();
        let Some(Screen::Palette(search)) = self.stack.last_mut() else {
            return Ok(());
        };
        let actions = search.results(menu);
        if navigate(key, &mut search.selected, actions.len(), page) {
            return Ok(());
        }
        match key {
            Code::Char(ch) if printable(ch) => search.filter(&ch.to_string())?,
            Code::Backspace => {
                search.query.pop();
                search.selected = 0;
            }
            Code::Delete => {
                *search = Palette::default();
            }
            Code::Enter => {
                let key = actions
                    .get(search.selected)
                    .ok_or("No hay una acción para abrir.")?
                    .key;
                self.back();
                self.open(key)?;
            }
            _ => {}
        }
        Ok(())
    }
}
