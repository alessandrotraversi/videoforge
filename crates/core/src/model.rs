//! Formati dei file intermedi (ADR 0014).
//!
//! Ogni file ha un campo `schema_version`. Quando un formato cambia, la
//! costante della versione sale e il codice di lettura converte i file vecchi.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Versione corrente di `job.json`.
pub const JOB_SCHEMA: u32 = 1;
/// Versione corrente di `transcript.json`.
pub const TRANSCRIPT_SCHEMA: u32 = 1;
/// Versione corrente di `clips.json`.
pub const CLIPS_SCHEMA: u32 = 1;
/// Versione corrente di `review.json`.
pub const REVIEW_SCHEMA: u32 = 1;

/// `job.json`: il video sorgente di un lavoro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JobFile {
    pub schema_version: u32,
    /// Identificativo: data di creazione più l'inizio dell'hash, es. `2026-12-12-a3f9c1`.
    pub id: String,
    /// Percorso assoluto del video sorgente.
    pub source: PathBuf,
    /// SHA-256 del file sorgente in esadecimale.
    pub source_sha256: String,
    pub source_bytes: u64,
    pub duration_seconds: f64,
    /// Data e ora di creazione in RFC 3339, UTC.
    pub created_at: String,
}

/// `transcript.json`: la trascrizione con i tempi di ogni parola.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Transcript {
    pub schema_version: u32,
    pub language: String,
    pub model: String,
    pub segments: Vec<Segment>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Segment {
    pub start: f64,
    pub end: f64,
    pub text: String,
    #[serde(default)]
    pub words: Vec<Word>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Word {
    pub start: f64,
    pub end: f64,
    pub text: String,
}

impl Transcript {
    /// Tutte le parole in ordine di tempo.
    pub fn words(&self) -> impl Iterator<Item = &Word> {
        self.segments.iter().flat_map(|s| s.words.iter())
    }
}

/// `clips.json`: i momenti proposti.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Clips {
    pub schema_version: u32,
    pub clips: Vec<Clip>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Clip {
    pub id: String,
    pub start: f64,
    pub end: f64,
    pub reason: String,
    pub title: String,
    pub description: String,
    #[serde(default)]
    pub hashtags: Vec<String>,
}

impl Clip {
    /// Durata in secondi.
    pub fn duration(&self) -> f64 {
        self.end - self.start
    }
}

/// Stato di una clip nella revisione (ADR 0007).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClipStatus {
    Proposed,
    Approved,
    Rejected,
    Published,
}

impl ClipStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            ClipStatus::Proposed => "proposed",
            ClipStatus::Approved => "approved",
            ClipStatus::Rejected => "rejected",
            ClipStatus::Published => "published",
        }
    }
}

impl std::fmt::Display for ClipStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Piattaforma di pubblicazione.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Target {
    Youtube,
    Instagram,
}

/// `review.json`: le decisioni di Alessandro su ogni clip.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Review {
    pub schema_version: u32,
    pub items: Vec<ReviewItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReviewItem {
    pub clip_id: String,
    pub status: ClipStatus,
    /// Titolo modificato in revisione; se manca vale quello di `clips.json`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Descrizione modificata in revisione; se manca vale quella di `clips.json`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Quando è stata presa l'ultima decisione, RFC 3339 UTC.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decided_at: Option<String>,
    #[serde(default)]
    pub targets: Vec<Target>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Gli esempi del design doc devono restare leggibili.
    #[test]
    fn esempi_del_design_doc() {
        let t: Transcript = serde_json::from_str(
            r#"{ "schema_version": 1, "language": "it", "model": "ggml-medium",
                 "segments": [ { "start": 12.40, "end": 17.85, "text": "Oggi parliamo di...",
                   "words": [ { "start": 12.40, "end": 12.71, "text": "Oggi" } ] } ] }"#,
        )
        .unwrap();
        assert_eq!(t.words().count(), 1);

        let c: Clips = serde_json::from_str(
            r##"{ "schema_version": 1, "clips": [ { "id": "c1", "start": 95.2, "end": 141.0,
                 "reason": "Opinione forte", "title": "...", "description": "...",
                 "hashtags": ["#ai"] } ] }"##,
        )
        .unwrap();
        assert!((c.clips[0].duration() - 45.8).abs() < 1e-9);

        let r: Review = serde_json::from_str(
            r#"{ "schema_version": 1, "items": [ { "clip_id": "c1", "status": "approved",
                 "title": "titolo eventualmente modificato",
                 "decided_at": "2026-12-12T15:02:00Z",
                 "targets": ["youtube", "instagram"] } ] }"#,
        )
        .unwrap();
        assert_eq!(r.items[0].status, ClipStatus::Approved);
        assert_eq!(r.items[0].targets, vec![Target::Youtube, Target::Instagram]);
    }
}
