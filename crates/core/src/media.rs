//! ffmpeg e ffprobe lanciati come processi esterni (ADR 0005).
//!
//! Tutti gli argomenti sono costruiti qui, in un solo posto, così ogni
//! comando si può copiare e provare a mano.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde::Deserialize;

use crate::fsutil::temp_path;
use crate::{Error, Result};

/// Frequenza di campionamento dell'audio per Whisper.
pub const AUDIO_SAMPLE_RATE: u32 = 16_000;

/// Accesso a ffmpeg e ffprobe.
#[derive(Debug, Clone)]
pub struct Media {
    ffmpeg: PathBuf,
    ffprobe: PathBuf,
}

impl Default for Media {
    /// Usa `ffmpeg` e `ffprobe` dal PATH.
    fn default() -> Self {
        Self::with_tools("ffmpeg", "ffprobe")
    }
}

impl Media {
    /// Usa programmi indicati esplicitamente.
    pub fn with_tools(ffmpeg: impl Into<PathBuf>, ffprobe: impl Into<PathBuf>) -> Self {
        Self {
            ffmpeg: ffmpeg.into(),
            ffprobe: ffprobe.into(),
        }
    }

    pub fn ffmpeg(&self) -> &Path {
        &self.ffmpeg
    }

    pub fn ffprobe(&self) -> &Path {
        &self.ffprobe
    }

    /// Prima riga di `ffmpeg -version`, es. `ffmpeg version 7.1 ...`.
    pub fn ffmpeg_version(&self) -> Result<String> {
        version_line(&self.ffmpeg)
    }

    /// Prima riga di `ffprobe -version`.
    pub fn ffprobe_version(&self) -> Result<String> {
        version_line(&self.ffprobe)
    }

    /// `true` se ffmpeg ha il filtro indicato, es. `subtitles` (serve libass).
    pub fn has_filter(&self, name: &str) -> Result<bool> {
        let output = run(&self.ffmpeg, &["-hide_banner", "-filters"])?;
        Ok(String::from_utf8_lossy(&output.stdout)
            .lines()
            .any(|line| line.split_whitespace().nth(1) == Some(name)))
    }

    /// Argomenti di ffprobe per leggere le informazioni del contenitore in JSON.
    pub fn probe_args(input: &Path) -> Vec<OsString> {
        let mut args: Vec<OsString> = ["-v", "error", "-print_format", "json", "-show_format"]
            .iter()
            .map(OsString::from)
            .collect();
        args.push(input.as_os_str().to_owned());
        args
    }

    /// Durata del file in secondi.
    pub fn probe_duration(&self, input: &Path) -> Result<f64> {
        if !input.is_file() {
            return Err(Error::NotFound(input.to_owned()));
        }
        let output = run(&self.ffprobe, &Self::probe_args(input))?;
        parse_probe_duration(&output.stdout).ok_or_else(|| Error::ToolFailed {
            tool: tool_name(&self.ffprobe),
            message: format!(
                "durata non leggibile per {}: è un file video o audio?",
                input.display()
            ),
        })
    }

    /// Argomenti di ffmpeg per estrarre l'audio mono a 16 kHz in WAV.
    pub fn extract_audio_args(input: &Path, output: &Path) -> Vec<OsString> {
        let mut args: Vec<OsString> =
            ["-nostdin", "-hide_banner", "-loglevel", "error", "-y", "-i"]
                .iter()
                .map(OsString::from)
                .collect();
        args.push(input.as_os_str().to_owned());
        for a in [
            "-vn",
            "-ac",
            "1",
            "-ar",
            &AUDIO_SAMPLE_RATE.to_string(),
            "-c:a",
            "pcm_s16le",
            "-f",
            "wav",
        ] {
            args.push(OsString::from(a));
        }
        args.push(output.as_os_str().to_owned());
        args
    }

    /// Estrae l'audio di `input` in `output`, passando da un file temporaneo.
    pub fn extract_audio(&self, input: &Path, output: &Path) -> Result<()> {
        if !input.is_file() {
            return Err(Error::NotFound(input.to_owned()));
        }
        let tmp = temp_path(output);
        let result = run(&self.ffmpeg, &Self::extract_audio_args(input, &tmp));
        if let Err(e) = result {
            let _ = std::fs::remove_file(&tmp);
            return Err(e);
        }
        std::fs::rename(&tmp, output).map_err(|e| Error::io(output, e))
    }
}

#[derive(Deserialize)]
struct ProbeOutput {
    format: ProbeFormat,
}

#[derive(Deserialize)]
struct ProbeFormat {
    duration: Option<String>,
}

/// Legge la durata dall'output JSON di ffprobe.
fn parse_probe_duration(stdout: &[u8]) -> Option<f64> {
    let probe: ProbeOutput = serde_json::from_slice(stdout).ok()?;
    let duration: f64 = probe.format.duration?.trim().parse().ok()?;
    (duration.is_finite() && duration > 0.0).then_some(duration)
}

fn tool_name(program: &Path) -> String {
    program
        .file_stem()
        .unwrap_or(program.as_os_str())
        .to_string_lossy()
        .into_owned()
}

fn version_line(program: &Path) -> Result<String> {
    let output = run(program, &[OsString::from("-version")])?;
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .next()
        .unwrap_or_default()
        .trim()
        .to_owned())
}

/// Lancia un programma e trasforma gli errori in errori del motore.
fn run<S: AsRef<OsStr>>(program: &Path, args: &[S]) -> Result<Output> {
    let output = Command::new(program).args(args).output().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            Error::ToolMissing {
                tool: tool_name(program),
            }
        } else {
            Error::io(program, e)
        }
    })?;
    if output.status.success() {
        Ok(output)
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let message = stderr.trim();
        Err(Error::ToolFailed {
            tool: tool_name(program),
            message: if message.is_empty() {
                output.status.to_string()
            } else {
                message.to_owned()
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legge_la_durata() {
        let json = br#"{"format": {"filename": "a.mp4", "duration": "12.480000"}}"#;
        assert_eq!(parse_probe_duration(json), Some(12.48));
        assert_eq!(parse_probe_duration(br#"{"format": {}}"#), None);
        assert_eq!(
            parse_probe_duration(br#"{"format": {"duration": "N/A"}}"#),
            None
        );
        assert_eq!(parse_probe_duration(b"non json"), None);
    }

    #[test]
    fn argomenti_audio() {
        let args = Media::extract_audio_args(Path::new("in.mp4"), Path::new("out.wav.tmp"));
        let args: Vec<_> = args
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            args.join(" "),
            "-nostdin -hide_banner -loglevel error -y -i in.mp4 -vn -ac 1 -ar 16000 -c:a pcm_s16le -f wav out.wav.tmp"
        );
    }

    #[test]
    fn programma_mancante() {
        let media = Media::with_tools("/nessun/percorso/ffmpeg", "/nessun/percorso/ffprobe");
        assert!(matches!(
            media.ffmpeg_version(),
            Err(Error::ToolMissing { tool }) if tool == "ffmpeg"
        ));
    }
}
