//! Prove della riga di comando lanciando il vero eseguibile.

#![allow(clippy::print_stderr)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn videoforge(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_videoforge"))
        .current_dir(dir)
        .args(args)
        .output()
        .expect("videoforge non parte")
}

fn stdout_json(output: &Output) -> serde_json::Value {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|e| {
        panic!(
            "output non JSON ({e}): {}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

/// Cartella con un `config.toml` che punta a una cartella dei lavori temporanea.
fn workspace() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let work = dir.path().join("work");
    std::fs::write(
        dir.path().join("config.toml"),
        format!(
            "[paths]\nwork_dir = {:?}\nwhisper_model = {:?}\n",
            work.display().to_string(),
            dir.path().join("modello.bin").display().to_string()
        ),
    )
    .unwrap();
    (dir, work)
}

fn ffmpeg_available() -> bool {
    let ok = Command::new("ffmpeg").arg("-version").output().is_ok();
    if !ok {
        assert!(
            std::env::var_os("VIDEOFORGE_REQUIRE_FFMPEG").is_none(),
            "ffmpeg è obbligatorio in questo ambiente"
        );
        eprintln!("ffmpeg non trovato: prova saltata");
    }
    ok
}

#[test]
fn aiuto_e_versione() {
    let dir = tempfile::tempdir().unwrap();
    let help = videoforge(dir.path(), &["--help"]);
    assert!(help.status.success());
    let text = String::from_utf8_lossy(&help.stdout);
    for cmd in ["doctor", "process", "status"] {
        assert!(text.contains(cmd), "manca {cmd} in --help:\n{text}");
    }
    let version = videoforge(dir.path(), &["--version"]);
    assert!(String::from_utf8_lossy(&version.stdout).contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn configurazione_non_valida() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("config.toml"),
        "[select]\napi_key = \"x\"\n",
    )
    .unwrap();
    let out = videoforge(dir.path(), &["doctor"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("configurazione non valida"));

    let out = videoforge(dir.path(), &["--config", "manca.toml", "doctor"]);
    assert!(!out.status.success());
}

#[test]
fn doctor_in_json() {
    let (dir, _work) = workspace();
    let out = videoforge(dir.path(), &["doctor", "--json"]);
    let report = stdout_json(&out);
    assert_eq!(report["config"], "config.toml");
    let checks = report["checks"].as_array().unwrap();
    let names: Vec<&str> = checks.iter().map(|c| c["name"].as_str().unwrap()).collect();
    assert!(names.contains(&"ffmpeg") && names.contains(&"modello Whisper"));
    let whisper = checks
        .iter()
        .find(|c| c["name"] == "modello Whisper")
        .unwrap();
    assert_eq!(whisper["ok"], false);
    assert_eq!(whisper["required"], false);
    assert_eq!(report["ok"].as_bool().unwrap(), out.status.success());
}

#[test]
fn status_di_un_lavoro_che_non_esiste() {
    let (dir, _work) = workspace();
    let out = videoforge(dir.path(), &["status", "2000-01-01-000000", "--json"]);
    assert!(!out.status.success());
    assert!(
        stdout_json(&out)["error"]
            .as_str()
            .unwrap()
            .contains("lavoro non trovato")
    );
}

#[test]
fn process_poi_status() {
    if !ffmpeg_available() {
        return;
    }
    let (dir, work) = workspace();
    let video = dir.path().join("prova.mp4");
    let made = Command::new("ffmpeg")
        .args(["-nostdin", "-hide_banner", "-loglevel", "error", "-y"])
        .args([
            "-f",
            "lavfi",
            "-i",
            "testsrc=duration=1:size=160x120:rate=25",
        ])
        .args(["-f", "lavfi", "-i", "sine=frequency=440:duration=1"])
        .args(["-shortest", "-pix_fmt", "yuv420p"])
        .arg(&video)
        .status()
        .unwrap();
    assert!(made.success());

    let out = videoforge(dir.path(), &["process", "prova.mp4", "--json"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let report = stdout_json(&out);
    let id = report["job"].as_str().unwrap().to_owned();
    assert_eq!(report["job_step"], "ran");
    assert_eq!(report["audio_step"], "ran");
    assert!(work.join(&id).join("audio.wav").is_file());

    let again = stdout_json(&videoforge(dir.path(), &["process", "prova.mp4", "--json"]));
    assert_eq!(again["job"], id.as_str());
    assert_eq!(again["job_step"], "skipped");
    assert_eq!(again["audio_step"], "skipped");

    let status = stdout_json(&videoforge(dir.path(), &["status", &id, "--json"]));
    let steps = status["steps"].as_array().unwrap();
    let state = |name: &str| {
        steps
            .iter()
            .find(|s| s["step"] == name)
            .map(|s| s["state"].as_str().unwrap().to_owned())
            .unwrap()
    };
    assert_eq!(state("job"), "done");
    assert_eq!(state("audio"), "done");
    assert_eq!(state("transcribe"), "pending");

    let human = videoforge(dir.path(), &["status", &id]);
    assert!(String::from_utf8_lossy(&human.stdout).contains("Estrazione audio"));
}

#[test]
fn la_configurazione_di_esempio_e_valida() {
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../config.example.toml");
    let dir = tempfile::tempdir().unwrap();
    let out = videoforge(
        dir.path(),
        &["--config", example.to_str().unwrap(), "doctor", "--json"],
    );
    let report = stdout_json(&out);
    assert!(
        report["config"]
            .as_str()
            .unwrap()
            .ends_with("config.example.toml")
    );
}
