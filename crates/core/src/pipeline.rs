//! I passi della pipeline disponibili in questa versione.
//!
//! Ogni passo salta il lavoro se il suo output è già valido, a meno di
//! `force`, e scrive i file in modo atomico (ADR 0008).

use std::path::Path;

use serde::Serialize;

use crate::Result;
use crate::job::{Job, StepState};
use crate::media::Media;
use crate::progress::{Progress, ProgressEvent, Step};

/// Esito di un passo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// Il passo ha prodotto il suo output.
    Ran,
    /// L'output c'era già ed era valido.
    Skipped,
}

/// Passo 0: crea (o riapre) il lavoro per un video.
pub fn new_job(
    work_dir: &Path,
    source: &Path,
    media: &Media,
    progress: &mut dyn Progress,
) -> Result<(Job, Outcome)> {
    progress.event(ProgressEvent::new(
        Step::Job,
        None,
        format!("calcolo l'impronta di {}", source.display()),
    ));
    let (job, created) = Job::create_or_open(work_dir, source, |p| media.probe_duration(p))?;
    let outcome = if created {
        Outcome::Ran
    } else {
        Outcome::Skipped
    };
    progress.event(ProgressEvent::new(
        Step::Job,
        Some(100),
        match outcome {
            Outcome::Ran => format!("nuovo lavoro {}", job.id()),
            Outcome::Skipped => format!("video già registrato nel lavoro {}", job.id()),
        },
    ));
    Ok((job, outcome))
}

/// Passo 1: estrae l'audio mono a 16 kHz in `audio.wav`.
pub fn extract_audio(
    job: &Job,
    media: &Media,
    force: bool,
    progress: &mut dyn Progress,
) -> Result<Outcome> {
    if !force && job.step_state(Step::Audio) == StepState::Done {
        progress.event(ProgressEvent::new(
            Step::Audio,
            Some(100),
            "audio.wav c'è già, passo saltato",
        ));
        return Ok(Outcome::Skipped);
    }
    progress.event(ProgressEvent::new(Step::Audio, Some(0), "estraggo l'audio"));
    media.extract_audio(&job.meta().source, &job.output(Step::Audio))?;
    progress.event(ProgressEvent::new(
        Step::Audio,
        Some(100),
        "audio.wav pronto",
    ));
    Ok(Outcome::Ran)
}
