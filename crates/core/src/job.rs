//! Cartella di lavoro di un video: `work/<job-id>/`.

use std::io::Read;
use std::path::{Path, PathBuf};

use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::fsutil::{read_versioned_json, write_json};
use crate::model::{
    CLIPS_SCHEMA, Clips, JOB_SCHEMA, JobFile, REVIEW_SCHEMA, Review, TRANSCRIPT_SCHEMA, Transcript,
};
use crate::progress::Step;
use crate::{Error, Result, clock};

/// Quante cifre dell'hash entrano nell'identificativo del lavoro.
const ID_HASH_CHARS: usize = 6;

/// Un lavoro aperto: la sua cartella e il contenuto di `job.json`.
#[derive(Debug, Clone, PartialEq)]
pub struct Job {
    dir: PathBuf,
    meta: JobFile,
}

/// Esito di un passo per [`Job::status`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StepState {
    /// L'output esiste ed è valido.
    Done,
    /// L'output non c'è ancora.
    Pending,
    /// L'output c'è ma non si legge: va rifatto con `--force`.
    Invalid,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StepStatus {
    pub step: Step,
    pub output: &'static str,
    pub state: StepState,
}

impl Job {
    /// Crea il lavoro per un video, oppure riapre quello esistente se lo
    /// stesso file (stesso hash) è già stato registrato in `work_dir`.
    /// Restituisce anche `true` se il lavoro è nuovo.
    pub fn create_or_open(
        work_dir: &Path,
        source: &Path,
        duration_seconds: impl FnOnce(&Path) -> Result<f64>,
    ) -> Result<(Job, bool)> {
        let source = std::fs::canonicalize(source).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                Error::NotFound(source.to_owned())
            } else {
                Error::io(source, e)
            }
        })?;
        if !source.is_file() {
            return Err(Error::NotFound(source));
        }
        let (sha256, bytes) = hash_file(&source)?;
        if let Some(job) = Self::find_by_hash(work_dir, &sha256)? {
            return Ok((job, false));
        }
        let duration_seconds = duration_seconds(&source)?;
        let now = clock::now_unix();
        let id = format!("{}-{}", clock::date_utc(now), &sha256[..ID_HASH_CHARS]);
        let dir = work_dir.join(&id);
        std::fs::create_dir_all(&dir).map_err(|e| Error::io(&dir, e))?;
        let meta = JobFile {
            schema_version: JOB_SCHEMA,
            id,
            source,
            source_sha256: sha256,
            source_bytes: bytes,
            duration_seconds,
            created_at: clock::rfc3339_utc(now),
        };
        write_json(&dir.join(Step::Job.output()), &meta)?;
        Ok((Job { dir, meta }, true))
    }

    /// Apre un lavoro dal suo identificativo (cercato in `work_dir`) o dal
    /// percorso della sua cartella.
    pub fn open(work_dir: &Path, id_or_dir: &str) -> Result<Job> {
        let as_path = Path::new(id_or_dir);
        let candidates = [as_path.to_owned(), work_dir.join(id_or_dir)];
        for dir in candidates {
            let file = dir.join(Step::Job.output());
            if file.is_file() {
                let meta: JobFile = read_versioned_json(&file, JOB_SCHEMA)?;
                return Ok(Job { dir, meta });
            }
        }
        Err(Error::JobNotFound(id_or_dir.to_owned()))
    }

    /// Cerca in `work_dir` un lavoro con lo stesso hash del sorgente.
    fn find_by_hash(work_dir: &Path, sha256: &str) -> Result<Option<Job>> {
        let entries = match std::fs::read_dir(work_dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(Error::io(work_dir, e)),
        };
        let mut dirs: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.join(Step::Job.output()).is_file())
            .collect();
        dirs.sort();
        for dir in dirs {
            // Un job.json illeggibile non deve bloccare la creazione di altri lavori.
            if let Ok(meta) =
                read_versioned_json::<JobFile>(&dir.join(Step::Job.output()), JOB_SCHEMA)
                && meta.source_sha256 == sha256
            {
                return Ok(Some(Job { dir, meta }));
            }
        }
        Ok(None)
    }

    pub fn id(&self) -> &str {
        &self.meta.id
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn meta(&self) -> &JobFile {
        &self.meta
    }

    /// Percorso del file prodotto da un passo.
    pub fn output(&self, step: Step) -> PathBuf {
        self.dir.join(step.output())
    }

    /// Legge `transcript.json`.
    pub fn transcript(&self) -> Result<Transcript> {
        read_versioned_json(&self.output(Step::Transcribe), TRANSCRIPT_SCHEMA)
    }

    /// Legge `clips.json`.
    pub fn clips(&self) -> Result<Clips> {
        read_versioned_json(&self.output(Step::Select), CLIPS_SCHEMA)
    }

    /// Legge `review.json`.
    pub fn review(&self) -> Result<Review> {
        read_versioned_json(&self.output(Step::Review), REVIEW_SCHEMA)
    }

    /// Stato di ogni passo, guardando i file nella cartella del lavoro.
    pub fn status(&self) -> Vec<StepStatus> {
        Step::ALL
            .iter()
            .map(|&step| StepStatus {
                step,
                output: step.output(),
                state: self.step_state(step),
            })
            .collect()
    }

    /// Stato di un singolo passo.
    pub fn step_state(&self, step: Step) -> StepState {
        let path = self.output(step);
        if !path.exists() {
            return StepState::Pending;
        }
        let valid = match step {
            Step::Job => true,
            Step::Audio => std::fs::metadata(&path).is_ok_and(|m| m.is_file() && m.len() > 44),
            Step::Transcribe => self.transcript().is_ok(),
            Step::Select => self.clips().is_ok(),
            Step::Review => self.review().is_ok(),
            Step::Cut | Step::Export => path.is_dir(),
            Step::Publish => path.is_file(),
        };
        if valid {
            StepState::Done
        } else {
            StepState::Invalid
        }
    }
}

/// SHA-256 di un file letto a blocchi, e la sua dimensione in byte.
pub fn hash_file(path: &Path) -> Result<(String, u64)> {
    let mut file = std::fs::File::open(path).map_err(|e| Error::io(path, e))?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0_u8; 1 << 20];
    let mut total = 0_u64;
    loop {
        let n = file.read(&mut buf).map_err(|e| Error::io(path, e))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    let hex = hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    Ok((hex, total))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn video_finto(dir: &Path, name: &str, content: &[u8]) -> PathBuf {
        let p = dir.join(name);
        std::fs::write(&p, content).unwrap();
        p
    }

    #[test]
    fn hash_noto() {
        let dir = tempfile::tempdir().unwrap();
        let p = video_finto(dir.path(), "a.bin", b"abc");
        let (hex, len) = hash_file(&p).unwrap();
        assert_eq!(
            hex,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(len, 3);
    }

    #[test]
    fn stesso_video_stesso_lavoro() {
        let dir = tempfile::tempdir().unwrap();
        let work = dir.path().join("work");
        let src = video_finto(dir.path(), "video.mp4", b"contenuto");
        let (job, nuovo) = Job::create_or_open(&work, &src, |_| Ok(42.0)).unwrap();
        assert!(nuovo);
        assert!(job.id().ends_with(&job.meta().source_sha256[..6]));
        assert_eq!(job.id().len(), "2026-12-12-".len() + 6);
        assert_eq!(job.meta().duration_seconds, 42.0);
        assert!(job.meta().source.is_absolute());

        // stesso contenuto con un altro nome: stesso lavoro, durata non riletta
        let copia = video_finto(dir.path(), "copia.mp4", b"contenuto");
        let (again, nuovo) =
            Job::create_or_open(&work, &copia, |_| panic!("non deve rileggere")).unwrap();
        assert!(!nuovo);
        assert_eq!(again.id(), job.id());

        // contenuto diverso: lavoro diverso
        let altro = video_finto(dir.path(), "altro.mp4", b"altro");
        let (other, nuovo) = Job::create_or_open(&work, &altro, |_| Ok(1.0)).unwrap();
        assert!(nuovo);
        assert_ne!(other.id(), job.id());
    }

    #[test]
    fn apre_per_id_o_cartella() {
        let dir = tempfile::tempdir().unwrap();
        let work = dir.path().join("work");
        let src = video_finto(dir.path(), "video.mp4", b"x");
        let (job, _) = Job::create_or_open(&work, &src, |_| Ok(1.0)).unwrap();
        assert_eq!(Job::open(&work, job.id()).unwrap(), job);
        let by_dir = Job::open(Path::new("/altrove"), job.dir().to_str().unwrap()).unwrap();
        assert_eq!(by_dir.id(), job.id());
        assert!(matches!(
            Job::open(&work, "2000-01-01-000000"),
            Err(Error::JobNotFound(_))
        ));
    }

    #[test]
    fn stato_dei_passi() {
        let dir = tempfile::tempdir().unwrap();
        let work = dir.path().join("work");
        let src = video_finto(dir.path(), "video.mp4", b"x");
        let (job, _) = Job::create_or_open(&work, &src, |_| Ok(1.0)).unwrap();
        assert_eq!(job.step_state(Step::Job), StepState::Done);
        assert_eq!(job.step_state(Step::Audio), StepState::Pending);
        std::fs::write(job.output(Step::Select), "{ non valido").unwrap();
        assert_eq!(job.step_state(Step::Select), StepState::Invalid);
        assert_eq!(job.status().len(), Step::ALL.len());
    }

    #[test]
    fn sorgente_mancante() {
        let dir = tempfile::tempdir().unwrap();
        assert!(matches!(
            Job::create_or_open(dir.path(), &dir.path().join("no.mp4"), |_| Ok(1.0)),
            Err(Error::NotFound(_))
        ));
    }
}
