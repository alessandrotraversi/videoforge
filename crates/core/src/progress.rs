//! Passi della pipeline ed eventi di avanzamento.
//!
//! Il motore non stampa nulla: segnala l'avanzamento con [`ProgressEvent`] e
//! ogni interfaccia lo mostra a modo suo (barra nella CLI, eventi nell'app).

use serde::Serialize;

/// I passi della pipeline, nell'ordine in cui girano.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    Job,
    Audio,
    Transcribe,
    Select,
    Cut,
    Review,
    Export,
    Publish,
}

impl Step {
    /// Tutti i passi in ordine.
    pub const ALL: [Step; 8] = [
        Step::Job,
        Step::Audio,
        Step::Transcribe,
        Step::Select,
        Step::Cut,
        Step::Review,
        Step::Export,
        Step::Publish,
    ];

    /// Nome breve del passo, uguale al comando della CLI dove esiste.
    pub fn name(self) -> &'static str {
        match self {
            Step::Job => "job",
            Step::Audio => "audio",
            Step::Transcribe => "transcribe",
            Step::Select => "select",
            Step::Cut => "cut",
            Step::Review => "review",
            Step::Export => "export",
            Step::Publish => "publish",
        }
    }

    /// Descrizione in italiano.
    pub fn label(self) -> &'static str {
        match self {
            Step::Job => "Nuovo lavoro",
            Step::Audio => "Estrazione audio",
            Step::Transcribe => "Trascrizione",
            Step::Select => "Selezione dei momenti",
            Step::Cut => "Taglio verticale",
            Step::Review => "Revisione",
            Step::Export => "Esportazione",
            Step::Publish => "Pubblicazione",
        }
    }

    /// File (o cartella) che il passo produce nella cartella del lavoro.
    pub fn output(self) -> &'static str {
        match self {
            Step::Job => "job.json",
            Step::Audio => "audio.wav",
            Step::Transcribe => "transcript.json",
            Step::Select => "clips.json",
            Step::Cut => "shorts",
            Step::Review => "review.json",
            Step::Export => "export",
            Step::Publish => "publish.json",
        }
    }
}

impl std::fmt::Display for Step {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label())
    }
}

/// Un evento di avanzamento: passo, percentuale se nota, messaggio.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProgressEvent {
    pub step: Step,
    pub percent: Option<u8>,
    pub message: String,
}

impl ProgressEvent {
    pub fn new(step: Step, percent: Option<u8>, message: impl Into<String>) -> Self {
        Self {
            step,
            percent,
            message: message.into(),
        }
    }
}

/// Chi riceve gli eventi di avanzamento.
pub trait Progress {
    fn event(&mut self, event: ProgressEvent);
}

impl<F: FnMut(ProgressEvent)> Progress for F {
    fn event(&mut self, event: ProgressEvent) {
        self(event);
    }
}

/// Ricevitore che ignora gli eventi.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoProgress;

impl Progress for NoProgress {
    fn event(&mut self, _event: ProgressEvent) {}
}
