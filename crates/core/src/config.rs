//! Lettura di `config.toml`.
//!
//! Il file contiene solo impostazioni, mai chiavi o token: i segreti arrivano
//! dalle variabili d'ambiente o dal portachiavi del sistema (ADR 0013). Per
//! questo i campi sconosciuti vengono rifiutati, così una chiave scritta per
//! sbaglio nel file non passa inosservata.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{Error, Result};

/// Configurazione completa. Ogni sezione ha valori predefiniti.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub paths: Paths,
    pub select: SelectConfig,
    pub cut: CutConfig,
}

/// Cartelle e file sul disco. `~` viene espanso nella cartella dell'utente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Paths {
    pub work_dir: PathBuf,
    pub whisper_model: PathBuf,
}

impl Default for Paths {
    fn default() -> Self {
        Self {
            work_dir: PathBuf::from("~/VideoForge/work"),
            whisper_model: PathBuf::from("~/VideoForge/models/ggml-medium.bin"),
        }
    }
}

/// Regole per la scelta dei momenti migliori.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SelectConfig {
    pub clips_min: u32,
    pub clips_max: u32,
    /// Durata minima e massima di uno Short, in secondi.
    pub clip_seconds: [u32; 2],
    /// Modello da usare per la selezione. Vuoto finché il passo non esiste.
    pub model: Option<String>,
}

impl Default for SelectConfig {
    fn default() -> Self {
        Self {
            clips_min: 3,
            clips_max: 5,
            clip_seconds: [20, 60],
            model: None,
        }
    }
}

/// Modalità del formato verticale 9:16.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CutMode {
    /// Ritaglio centrale.
    Crop,
    /// Video intero al centro, sfondo sfocato.
    Blur,
}

/// Impostazioni del taglio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CutConfig {
    pub mode: CutMode,
    /// Larghezza e altezza in pixel.
    pub resolution: [u32; 2],
}

impl Default for CutConfig {
    fn default() -> Self {
        Self {
            mode: CutMode::Blur,
            resolution: [1080, 1920],
        }
    }
}

impl Config {
    /// Legge la configurazione da un testo TOML. `origin` serve solo nei messaggi d'errore.
    pub fn from_toml_str(text: &str, origin: &str) -> Result<Self> {
        let config: Self = toml::from_str(text).map_err(|e| Error::Config {
            origin: origin.to_owned(),
            message: e.message().to_owned(),
        })?;
        config.validate(origin)?;
        Ok(config)
    }

    /// Legge la configurazione da un file.
    pub fn from_file(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                Error::NotFound(path.to_owned())
            } else {
                Error::io(path, e)
            }
        })?;
        Self::from_toml_str(&text, &path.display().to_string())
    }

    /// Controlla che i valori abbiano senso tra loro.
    pub fn validate(&self, origin: &str) -> Result<()> {
        let fail = |message: &str| {
            Err(Error::Config {
                origin: origin.to_owned(),
                message: message.to_owned(),
            })
        };
        let s = &self.select;
        if s.clips_min == 0 || s.clips_min > s.clips_max {
            return fail("select.clips_min deve essere almeno 1 e non più di select.clips_max");
        }
        if s.clip_seconds[0] == 0 || s.clip_seconds[0] >= s.clip_seconds[1] {
            return fail(
                "select.clip_seconds deve essere [minimo, massimo] con 0 < minimo < massimo",
            );
        }
        if self.cut.resolution.contains(&0) {
            return fail("cut.resolution deve avere larghezza e altezza maggiori di zero");
        }
        if self.paths.work_dir.as_os_str().is_empty() {
            return fail("paths.work_dir non può essere vuoto");
        }
        Ok(())
    }

    /// Cartella dei lavori con `~` espanso.
    pub fn work_dir(&self) -> PathBuf {
        expand_home(&self.paths.work_dir)
    }

    /// Percorso del modello Whisper con `~` espanso.
    pub fn whisper_model(&self) -> PathBuf {
        expand_home(&self.paths.whisper_model)
    }
}

/// Cartella dell'utente da `HOME` (Linux, Mac) o `USERPROFILE` (Windows).
fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .filter(|v| !v.is_empty())
        .or_else(|| std::env::var_os("USERPROFILE").filter(|v| !v.is_empty()))
        .map(PathBuf::from)
}

/// Sostituisce un `~` iniziale con la cartella dell'utente.
pub fn expand_home(path: &Path) -> PathBuf {
    expand_home_with(path, home_dir())
}

fn expand_home_with(path: &Path, home: Option<PathBuf>) -> PathBuf {
    let mut components = path.components();
    match (components.next(), home) {
        (Some(std::path::Component::Normal(first)), Some(home)) if first == "~" => {
            home.join(components.as_path())
        }
        _ => path.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn predefiniti_validi() {
        let c = Config::default();
        c.validate("predefiniti").unwrap();
        assert_eq!(c.select.clip_seconds, [20, 60]);
        assert_eq!(c.cut.mode, CutMode::Blur);
    }

    #[test]
    fn file_parziale_usa_i_predefiniti() {
        let c = Config::from_toml_str(
            "[paths]\nwork_dir = \"/tmp/lavori\"\n[cut]\nmode = \"crop\"\n",
            "test",
        )
        .unwrap();
        assert_eq!(c.work_dir(), PathBuf::from("/tmp/lavori"));
        assert_eq!(c.cut.mode, CutMode::Crop);
        assert_eq!(c.cut.resolution, [1080, 1920]);
        assert_eq!(c.select.clips_max, 5);
    }

    #[test]
    fn rifiuta_campi_sconosciuti_come_le_chiavi() {
        let err = Config::from_toml_str("[select]\napi_key = \"sk-...\"\n", "test").unwrap_err();
        assert!(matches!(err, Error::Config { .. }), "{err}");
    }

    #[test]
    fn rifiuta_valori_incoerenti() {
        assert!(Config::from_toml_str("[select]\nclips_min = 6\n", "t").is_err());
        assert!(Config::from_toml_str("[select]\nclip_seconds = [60, 20]\n", "t").is_err());
        assert!(Config::from_toml_str("[cut]\nresolution = [0, 1920]\n", "t").is_err());
        assert!(Config::from_toml_str("[cut]\nmode = \"zoom\"\n", "t").is_err());
    }

    #[test]
    fn espande_la_tilde() {
        let home = Some(PathBuf::from("/home/ale"));
        assert_eq!(
            expand_home_with(Path::new("~/VideoForge/work"), home.clone()),
            PathBuf::from("/home/ale/VideoForge/work")
        );
        assert_eq!(
            expand_home_with(Path::new("/srv/work"), home.clone()),
            PathBuf::from("/srv/work")
        );
        assert_eq!(
            expand_home_with(Path::new("~altro/x"), home),
            PathBuf::from("~altro/x")
        );
        assert_eq!(
            expand_home_with(Path::new("~/x"), None),
            PathBuf::from("~/x")
        );
    }
}
