//! Prove con il vero ffmpeg su un video generato al momento (nessun file di
//! terzi nel repository). Se ffmpeg manca le prove vengono saltate, a meno
//! che `VIDEOFORGE_REQUIRE_FFMPEG=1` (come in CI) le renda obbligatorie.

#![allow(clippy::print_stderr)]

use std::path::{Path, PathBuf};
use std::process::Command;

use videoforge_core::job::StepState;
use videoforge_core::media::Media;
use videoforge_core::pipeline::{self, Outcome};
use videoforge_core::progress::{ProgressEvent, Step};

fn ffmpeg_available() -> bool {
    let ok = Command::new("ffmpeg").arg("-version").output().is_ok()
        && Command::new("ffprobe").arg("-version").output().is_ok();
    if !ok {
        assert!(
            std::env::var_os("VIDEOFORGE_REQUIRE_FFMPEG").is_none(),
            "ffmpeg e ffprobe sono obbligatori in questo ambiente"
        );
        eprintln!("ffmpeg non trovato: prova saltata");
    }
    ok
}

/// Video di prova: 2 secondi di barre colorate con un tono a 440 Hz.
fn test_video(dir: &Path) -> PathBuf {
    let path = dir.join("prova.mp4");
    let status = Command::new("ffmpeg")
        .args(["-nostdin", "-hide_banner", "-loglevel", "error", "-y"])
        .args([
            "-f",
            "lavfi",
            "-i",
            "testsrc=duration=2:size=320x240:rate=25",
        ])
        .args(["-f", "lavfi", "-i", "sine=frequency=440:duration=2"])
        .args(["-shortest", "-pix_fmt", "yuv420p"])
        .arg(&path)
        .status()
        .expect("ffmpeg non parte");
    assert!(status.success(), "ffmpeg non ha creato il video di prova");
    path
}

#[test]
fn nuovo_lavoro_ed_estrazione_audio() {
    if !ffmpeg_available() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let work = dir.path().join("work");
    let video = test_video(dir.path());
    let media = Media::default();
    let mut events: Vec<ProgressEvent> = Vec::new();
    let mut progress = |e: ProgressEvent| events.push(e);

    let (job, outcome) = pipeline::new_job(&work, &video, &media, &mut progress).unwrap();
    assert_eq!(outcome, Outcome::Ran);
    let duration = job.meta().duration_seconds;
    assert!((1.9..=2.2).contains(&duration), "durata {duration}");

    assert_eq!(
        pipeline::extract_audio(&job, &media, false, &mut progress).unwrap(),
        Outcome::Ran
    );
    let audio = job.output(Step::Audio);
    assert_eq!(job.step_state(Step::Audio), StepState::Done);
    let audio_duration = media.probe_duration(&audio).unwrap();
    assert!(
        (audio_duration - duration).abs() < 0.2,
        "audio {audio_duration}"
    );

    // Rieseguire non rifà nulla, `force` sì.
    let (again, outcome) = pipeline::new_job(&work, &video, &media, &mut progress).unwrap();
    assert_eq!((again.id(), outcome), (job.id(), Outcome::Skipped));
    assert_eq!(
        pipeline::extract_audio(&job, &media, false, &mut progress).unwrap(),
        Outcome::Skipped
    );
    assert_eq!(
        pipeline::extract_audio(&job, &media, true, &mut progress).unwrap(),
        Outcome::Ran
    );
    assert!(events.iter().any(|e| e.step == Step::Audio));
}

#[test]
fn un_file_che_non_e_un_video() {
    if !ffmpeg_available() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let finto = dir.path().join("finto.mp4");
    std::fs::write(&finto, b"non sono un video").unwrap();
    let media = Media::default();
    let err = pipeline::new_job(&dir.path().join("work"), &finto, &media, &mut |_| {}).unwrap_err();
    assert!(
        matches!(err, videoforge_core::Error::ToolFailed { .. }),
        "{err}"
    );
    // Nessun lavoro a metà per un file non valido.
    assert!(!dir.path().join("work").exists());
}
