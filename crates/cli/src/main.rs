//! `videoforge`: la riga di comando di VideoForge.
//!
//! Legge gli argomenti e `config.toml`, chiama il motore `videoforge-core` e
//! mostra i risultati. Con `--json` l'output è leggibile da altri programmi.

#![allow(clippy::print_stdout, clippy::print_stderr)]

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use serde::Serialize;
use videoforge_core::config::Config;
use videoforge_core::job::{Job, StepState, StepStatus};
use videoforge_core::media::Media;
use videoforge_core::model::{ClipStatus, JobFile};
use videoforge_core::pipeline::{self, Outcome};
use videoforge_core::progress::{ProgressEvent, Step};

/// Trasforma un video lungo in Shorts verticali, pubblicati solo dopo la tua approvazione.
#[derive(Debug, Parser)]
#[command(name = "videoforge", version, about)]
struct Cli {
    /// File di configurazione (predefinito: ./config.toml se esiste).
    #[arg(long, global = true, value_name = "FILE")]
    config: Option<PathBuf>,

    /// Output in JSON, per script e altri programmi.
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Controlla ffmpeg, ffprobe, cartelle e modello Whisper.
    Doctor,

    /// Elabora un video: crea il lavoro ed estrae l'audio.
    ///
    /// In questa versione si ferma dopo l'audio; trascrizione, selezione e
    /// taglio arrivano nelle prossime tappe.
    Process {
        /// File video da elaborare.
        video: PathBuf,
        /// Rifà i passi anche se il loro output esiste già.
        #[arg(long)]
        force: bool,
    },

    /// Mostra a che punto è un lavoro.
    Status {
        /// Identificativo del lavoro (es. 2026-12-12-a3f9c1) o percorso della sua cartella.
        job: String,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let json = cli.json;
    match run(cli) {
        Ok(code) => code,
        Err(err) => {
            if json {
                let body = serde_json::json!({ "error": format!("{err:#}") });
                println!("{body}");
            }
            eprintln!("errore: {err:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<ExitCode> {
    let (config, config_source) = load_config(cli.config.as_deref())?;
    let media = Media::default();
    match cli.command {
        Command::Doctor => doctor(&config, &config_source, &media, cli.json),
        Command::Process { video, force } => process(&config, &media, &video, force, cli.json),
        Command::Status { job } => status(&config, &job, cli.json),
    }
}

/// Configurazione da `--config`, da `./config.toml` o predefinita.
fn load_config(explicit: Option<&Path>) -> Result<(Config, String)> {
    if let Some(path) = explicit {
        let config = Config::from_file(path)?;
        return Ok((config, path.display().to_string()));
    }
    let local = Path::new("config.toml");
    if local.is_file() {
        let config = Config::from_file(local)?;
        return Ok((config, local.display().to_string()));
    }
    Ok((Config::default(), "predefinita".to_owned()))
}

fn print_json<T: Serialize>(value: &T) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}

fn show_progress(event: ProgressEvent) {
    match event.percent {
        Some(p) => eprintln!("[{}] {p:>3}% {}", event.step.name(), event.message),
        None => eprintln!("[{}]      {}", event.step.name(), event.message),
    }
}

// ---------------------------------------------------------------- doctor

#[derive(Debug, Serialize)]
struct Check {
    name: &'static str,
    ok: bool,
    /// Se manca, VideoForge non può lavorare.
    required: bool,
    detail: String,
}

#[derive(Debug, Serialize)]
struct DoctorReport {
    version: &'static str,
    config: String,
    ok: bool,
    checks: Vec<Check>,
}

fn doctor(config: &Config, config_source: &str, media: &Media, json: bool) -> Result<ExitCode> {
    let mut checks = Vec::new();

    let tool = |name, version: videoforge_core::Result<String>| match version {
        Ok(v) => Check {
            name,
            ok: true,
            required: true,
            detail: v,
        },
        Err(e) => Check {
            name,
            ok: false,
            required: true,
            detail: e.to_string(),
        },
    };
    checks.push(tool("ffmpeg", media.ffmpeg_version()));
    checks.push(tool("ffprobe", media.ffprobe_version()));

    checks.push(match media.has_filter("subtitles") {
        Ok(true) => Check {
            name: "sottotitoli (libass)",
            ok: true,
            required: false,
            detail: "filtro `subtitles` disponibile".into(),
        },
        Ok(false) => Check {
            name: "sottotitoli (libass)",
            ok: false,
            required: false,
            detail: "ffmpeg senza il filtro `subtitles`: servirà una versione con libass per incidere i sottotitoli".into(),
        },
        Err(e) => Check {
            name: "sottotitoli (libass)",
            ok: false,
            required: false,
            detail: e.to_string(),
        },
    });

    let work_dir = config.work_dir();
    checks.push(if work_dir.is_dir() {
        Check {
            name: "cartella dei lavori",
            ok: true,
            required: true,
            detail: work_dir.display().to_string(),
        }
    } else if work_dir.exists() {
        Check {
            name: "cartella dei lavori",
            ok: false,
            required: true,
            detail: format!("{} esiste ma non è una cartella", work_dir.display()),
        }
    } else {
        Check {
            name: "cartella dei lavori",
            ok: true,
            required: true,
            detail: format!("{} (verrà creata al primo lavoro)", work_dir.display()),
        }
    });

    let model = config.whisper_model();
    checks.push(Check {
        name: "modello Whisper",
        ok: model.is_file(),
        required: false,
        detail: if model.is_file() {
            model.display().to_string()
        } else {
            format!(
                "{} non trovato: servirà dalla trascrizione, non ancora disponibile",
                model.display()
            )
        },
    });

    let ok = checks.iter().all(|c| c.ok || !c.required);
    let report = DoctorReport {
        version: videoforge_core::VERSION,
        config: config_source.to_owned(),
        ok,
        checks,
    };

    if json {
        print_json(&report)?;
    } else {
        println!(
            "VideoForge {} · configurazione: {}",
            report.version, report.config
        );
        for c in &report.checks {
            let mark = match (c.ok, c.required) {
                (true, _) => "✓",
                (false, true) => "✗",
                (false, false) => "!",
            };
            println!("  {mark} {:<22} {}", c.name, c.detail);
        }
        println!(
            "{}",
            if ok {
                "Tutto pronto per i passi disponibili."
            } else {
                "Manca qualcosa di obbligatorio (✗): sistemalo e rilancia `videoforge doctor`."
            }
        );
    }
    Ok(if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

// ---------------------------------------------------------------- process

#[derive(Debug, Serialize)]
struct ProcessReport {
    job: String,
    dir: PathBuf,
    duration_seconds: f64,
    job_step: Outcome,
    audio_step: Outcome,
}

fn process(
    config: &Config,
    media: &Media,
    video: &Path,
    force: bool,
    json: bool,
) -> Result<ExitCode> {
    let work_dir = config.work_dir();
    let mut progress = show_progress;
    let (job, job_step) = pipeline::new_job(&work_dir, video, media, &mut progress)
        .with_context(|| format!("non riesco a creare il lavoro per {}", video.display()))?;
    let audio_step = pipeline::extract_audio(&job, media, force, &mut progress)?;

    let report = ProcessReport {
        job: job.id().to_owned(),
        dir: job.dir().to_owned(),
        duration_seconds: job.meta().duration_seconds,
        job_step,
        audio_step,
    };
    if json {
        print_json(&report)?;
    } else {
        println!(
            "Lavoro {} ({})",
            report.job,
            format_duration(report.duration_seconds)
        );
        println!("Cartella: {}", report.dir.display());
        println!("Audio pronto per la trascrizione.");
        println!(
            "Trascrizione, selezione e taglio arrivano nelle prossime versioni. \
             `videoforge status {}` mostra a che punto è il lavoro.",
            report.job
        );
    }
    Ok(ExitCode::SUCCESS)
}

// ---------------------------------------------------------------- status

#[derive(Debug, Default, Serialize)]
struct ClipCounts {
    proposed: usize,
    approved: usize,
    rejected: usize,
    published: usize,
}

#[derive(Debug, Serialize)]
struct StatusReport {
    job: JobFile,
    dir: PathBuf,
    steps: Vec<StepStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    clips: Option<ClipCounts>,
}

fn status(config: &Config, id: &str, json: bool) -> Result<ExitCode> {
    let job = Job::open(&config.work_dir(), id)?;
    let clips = if job.step_state(Step::Review) == StepState::Done {
        let review = job.review()?;
        Some(ClipCounts {
            proposed: review.count(ClipStatus::Proposed),
            approved: review.count(ClipStatus::Approved),
            rejected: review.count(ClipStatus::Rejected),
            published: review.count(ClipStatus::Published),
        })
    } else {
        None
    };
    let report = StatusReport {
        job: job.meta().clone(),
        dir: job.dir().to_owned(),
        steps: job.status(),
        clips,
    };
    if json {
        print_json(&report)?;
        return Ok(ExitCode::SUCCESS);
    }
    println!("Lavoro {}", report.job.id);
    println!(
        "Video: {} ({}, {})",
        report.job.source.display(),
        format_duration(report.job.duration_seconds),
        format_bytes(report.job.source_bytes)
    );
    println!("Cartella: {}", report.dir.display());
    for s in &report.steps {
        let mark = match s.state {
            StepState::Done => "✓",
            StepState::Pending => "·",
            StepState::Invalid => "✗",
        };
        let note = if s.state == StepState::Invalid {
            "  (non leggibile: va rifatto)"
        } else {
            ""
        };
        println!("  {mark} {:<22} {}{note}", s.step.label(), s.output);
    }
    if let Some(c) = &report.clips {
        println!(
            "Clip: {} da decidere, {} approvate, {} scartate, {} pubblicate",
            c.proposed, c.approved, c.rejected, c.published
        );
    }
    Ok(ExitCode::SUCCESS)
}

// ---------------------------------------------------------------- formato

/// Durata leggibile, es. `1:02:03` o `2:05`.
fn format_duration(seconds: f64) -> String {
    let total = if seconds.is_finite() && seconds > 0.0 {
        seconds.round() as u64
    } else {
        0
    };
    let (h, m, s) = (total / 3600, (total % 3600) / 60, total % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

/// Dimensione leggibile in unità decimali, es. `12.3 MB`.
fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "kB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1000.0 && unit < UNITS.len() - 1 {
        value /= 1000.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn argomenti_coerenti() {
        Cli::command().debug_assert();
    }

    #[test]
    fn formati() {
        assert_eq!(format_duration(125.4), "2:05");
        assert_eq!(format_duration(3723.0), "1:02:03");
        assert_eq!(format_duration(f64::NAN), "0:00");
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(12_345_678), "12.3 MB");
    }
}
