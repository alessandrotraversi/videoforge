//! Errori tipizzati del motore.

use std::path::PathBuf;

/// Risultato con l'errore del motore.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Tutto ciò che può andare storto nel motore.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// Un file o una cartella necessari non esistono.
    #[error("file non trovato: {}", .0.display())]
    NotFound(PathBuf),

    /// Errore di lettura o scrittura su disco.
    #[error("errore di lettura o scrittura su {}: {source}", path.display())]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    /// Un file JSON non si legge o non rispetta il formato atteso.
    #[error("JSON non valido in {}: {source}", path.display())]
    Json {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },

    /// Il file `config.toml` non è valido.
    #[error("configurazione non valida ({origin}): {message}")]
    Config { origin: String, message: String },

    /// Un file intermedio ha una versione dello schema che questo motore non conosce.
    #[error(
        "{}: versione dello schema {found} non supportata (questo VideoForge legge fino alla {supported})",
        path.display()
    )]
    UnsupportedSchema {
        path: PathBuf,
        found: u64,
        supported: u32,
    },

    /// Uno strumento esterno (ffmpeg, ffprobe) non è installato o non si trova nel PATH.
    #[error(
        "`{tool}` non trovato: installalo e controlla che sia nel PATH (vedi `videoforge doctor`)"
    )]
    ToolMissing { tool: String },

    /// Uno strumento esterno è terminato con un errore.
    #[error("`{tool}` è terminato con un errore: {message}")]
    ToolFailed { tool: String, message: String },

    /// Nessun lavoro corrisponde all'identificativo o al percorso indicato.
    #[error("lavoro non trovato: {0}")]
    JobNotFound(String),

    /// Una clip nominata non esiste.
    #[error("clip non trovata: {0}")]
    ClipNotFound(String),

    /// Cambio di stato non permesso nella revisione.
    #[error("la clip {clip_id} non può passare da `{from}` a `{to}`")]
    InvalidTransition {
        clip_id: String,
        from: &'static str,
        to: &'static str,
    },

    /// Tentativo di pubblicare una clip senza approvazione (ADR 0007).
    #[error("la clip {0} non è approvata: senza approvazione non si pubblica")]
    NotApproved(String),
}

impl Error {
    pub(crate) fn io(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Self::Io {
            path: path.into(),
            source,
        }
    }
}
