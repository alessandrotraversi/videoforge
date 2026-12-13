//! Scrittura atomica e lettura dei file JSON versionati.

use std::io::Write;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::{Error, Result};

/// Percorso del file temporaneo usato per scrivere `path` in modo atomico.
pub fn temp_path(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".tmp");
    path.with_file_name(name)
}

/// Scrive `bytes` in `path` passando da un file temporaneo e poi rinominandolo,
/// così un'interruzione non lascia mai un file a metà (ADR 0008).
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let tmp = temp_path(path);
    let mut file = std::fs::File::create(&tmp).map_err(|e| Error::io(&tmp, e))?;
    file.write_all(bytes).map_err(|e| Error::io(&tmp, e))?;
    file.sync_all().map_err(|e| Error::io(&tmp, e))?;
    drop(file);
    std::fs::rename(&tmp, path).map_err(|e| Error::io(path, e))
}

/// Scrive un valore come JSON leggibile, in modo atomico.
pub fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    let mut bytes = serde_json::to_vec_pretty(value).map_err(|source| Error::Json {
        path: path.to_owned(),
        source,
    })?;
    bytes.push(b'\n');
    write_atomic(path, &bytes)
}

/// Legge un file JSON con il campo `schema_version` e controlla che la
/// versione sia una di quelle che questo motore conosce (ADR 0014).
pub fn read_versioned_json<T: DeserializeOwned>(path: &Path, supported: u32) -> Result<T> {
    let bytes = std::fs::read(path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            Error::NotFound(path.to_owned())
        } else {
            Error::io(path, e)
        }
    })?;
    let json_err = |source| Error::Json {
        path: path.to_owned(),
        source,
    };
    let value: serde_json::Value = serde_json::from_slice(&bytes).map_err(json_err)?;
    let found = value
        .get("schema_version")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(0);
    if found == 0 || found > u64::from(supported) {
        return Err(Error::UnsupportedSchema {
            path: path.to_owned(),
            found,
            supported,
        });
    }
    serde_json::from_value(value).map_err(json_err)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq, Serialize, serde::Deserialize)]
    struct Prova {
        schema_version: u32,
        nome: String,
    }

    #[test]
    fn scrive_e_rilegge() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("prova.json");
        let v = Prova {
            schema_version: 1,
            nome: "ciao".into(),
        };
        write_json(&path, &v).unwrap();
        assert!(!temp_path(&path).exists());
        assert_eq!(read_versioned_json::<Prova>(&path, 1).unwrap(), v);
    }

    #[test]
    fn rifiuta_versioni_future_o_mancanti() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("x.json");
        std::fs::write(&path, r#"{"schema_version": 2, "nome": "a"}"#).unwrap();
        assert!(matches!(
            read_versioned_json::<Prova>(&path, 1),
            Err(Error::UnsupportedSchema { found: 2, .. })
        ));
        std::fs::write(&path, r#"{"nome": "a"}"#).unwrap();
        assert!(matches!(
            read_versioned_json::<Prova>(&path, 1),
            Err(Error::UnsupportedSchema { found: 0, .. })
        ));
    }

    #[test]
    fn file_mancante() {
        let dir = tempfile::tempdir().unwrap();
        assert!(matches!(
            read_versioned_json::<Prova>(&dir.path().join("no.json"), 1),
            Err(Error::NotFound(_))
        ));
    }
}
