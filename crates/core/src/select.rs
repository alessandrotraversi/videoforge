//! Controlli sulle clip proposte e allineamento ai confini di parola.
//!
//! La chiamata al modello che sceglie i momenti arriverà in una tappa
//! successiva; queste regole valgono per qualsiasi proposta, anche scritta a
//! mano in `clips.json`.

use std::collections::HashSet;

use serde::Serialize;

use crate::config::SelectConfig;
use crate::model::{Clip, Clips, Transcript};

/// Limiti che ogni clip deve rispettare.
#[derive(Debug, Clone, PartialEq)]
pub struct ClipRules {
    pub min_seconds: f64,
    pub max_seconds: f64,
    /// Lunghezza massima del titolo in caratteri (limite dei titoli YouTube, da verificare).
    pub title_max_chars: usize,
    /// Lunghezza massima della descrizione (limite delle didascalie Instagram, da verificare).
    pub description_max_chars: usize,
}

impl Default for ClipRules {
    fn default() -> Self {
        Self::from(&SelectConfig::default())
    }
}

impl From<&SelectConfig> for ClipRules {
    fn from(c: &SelectConfig) -> Self {
        Self {
            min_seconds: f64::from(c.clip_seconds[0]),
            max_seconds: f64::from(c.clip_seconds[1]),
            title_max_chars: 100,
            description_max_chars: 2_200,
        }
    }
}

/// Un problema trovato in una clip.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ClipIssue {
    pub clip_id: String,
    pub message: String,
}

/// Controlla tutte le clip rispetto alla durata del video e alle regole.
/// Restituisce l'elenco dei problemi, vuoto se è tutto valido.
pub fn validate_clips(clips: &Clips, video_seconds: f64, rules: &ClipRules) -> Vec<ClipIssue> {
    let mut issues = Vec::new();
    let mut push = |clip: &Clip, message: String| {
        issues.push(ClipIssue {
            clip_id: clip.id.clone(),
            message,
        });
    };

    let mut seen = HashSet::new();
    for clip in &clips.clips {
        if clip.id.trim().is_empty() {
            push(clip, "id vuoto".into());
        } else if !seen.insert(clip.id.as_str()) {
            push(clip, "id ripetuto".into());
        }
        if !(clip.start.is_finite() && clip.end.is_finite()) {
            push(clip, "tempi non validi".into());
            continue;
        }
        if clip.start < 0.0 || clip.end > video_seconds {
            push(
                clip,
                format!(
                    "{:.1}-{:.1}s esce dal video, che dura {video_seconds:.1}s",
                    clip.start, clip.end
                ),
            );
        }
        let d = clip.duration();
        if d < rules.min_seconds || d > rules.max_seconds {
            push(
                clip,
                format!(
                    "dura {d:.1}s, fuori dai limiti {}-{}s",
                    rules.min_seconds, rules.max_seconds
                ),
            );
        }
        let title_len = clip.title.trim().chars().count();
        if title_len == 0 {
            push(clip, "titolo vuoto".into());
        } else if title_len > rules.title_max_chars {
            push(
                clip,
                format!(
                    "titolo di {title_len} caratteri, il massimo è {}",
                    rules.title_max_chars
                ),
            );
        }
        let desc_len = clip.description.chars().count();
        if desc_len > rules.description_max_chars {
            push(
                clip,
                format!(
                    "descrizione di {desc_len} caratteri, il massimo è {}",
                    rules.description_max_chars
                ),
            );
        }
    }

    let mut ordered: Vec<&Clip> = clips
        .clips
        .iter()
        .filter(|c| c.start.is_finite() && c.end.is_finite())
        .collect();
    ordered.sort_by(|a, b| a.start.total_cmp(&b.start));
    for pair in ordered.windows(2) {
        if pair[1].start < pair[0].end {
            issues.push(ClipIssue {
                clip_id: pair[1].id.clone(),
                message: format!("si sovrappone alla clip {}", pair[0].id),
            });
        }
    }
    issues
}

/// Sposta inizio e fine della clip al confine di parola più vicino, così uno
/// Short non comincia né finisce a metà parola. Senza parole non cambia nulla.
pub fn snap_to_words(clip: &mut Clip, transcript: &Transcript) {
    let nearest = |target: f64, edge: fn(&crate::model::Word) -> f64| {
        transcript
            .words()
            .map(edge)
            .min_by(|a, b| (a - target).abs().total_cmp(&(b - target).abs()))
    };
    let start = nearest(clip.start, |w| w.start);
    let end = nearest(clip.end, |w| w.end);
    if let (Some(start), Some(end)) = (start, end)
        && start < end
    {
        clip.start = start;
        clip.end = end;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{CLIPS_SCHEMA, Segment, TRANSCRIPT_SCHEMA, Word};

    fn clip(id: &str, start: f64, end: f64) -> Clip {
        Clip {
            id: id.into(),
            start,
            end,
            reason: "motivo".into(),
            title: "Un titolo".into(),
            description: "Una descrizione".into(),
            hashtags: vec![],
        }
    }

    fn clips(list: Vec<Clip>) -> Clips {
        Clips {
            schema_version: CLIPS_SCHEMA,
            clips: list,
        }
    }

    #[test]
    fn clip_valide() {
        let c = clips(vec![clip("c1", 10.0, 40.0), clip("c2", 50.0, 100.0)]);
        assert!(validate_clips(&c, 300.0, &ClipRules::default()).is_empty());
    }

    #[test]
    fn trova_ogni_problema() {
        let mut lungo = clip("c3", 100.0, 200.0);
        lungo.title = "x".repeat(101);
        let c = clips(vec![
            clip("c1", 10.0, 40.0),
            clip("c1", 30.0, 55.0),   // id ripetuto e sovrapposta
            lungo,                    // troppo lunga, titolo troppo lungo
            clip("c4", 280.0, 310.0), // oltre la fine
            clip("c5", f64::NAN, 3.0),
        ]);
        let issues = validate_clips(&c, 300.0, &ClipRules::default());
        let msgs: Vec<String> = issues
            .iter()
            .map(|i| format!("{}: {}", i.clip_id, i.message))
            .collect();
        let has = |s: &str| msgs.iter().any(|m| m.contains(s));
        assert!(has("c1: id ripetuto"), "{msgs:?}");
        assert!(has("c1: si sovrappone alla clip c1"), "{msgs:?}");
        assert!(has("c3: dura 100.0s"), "{msgs:?}");
        assert!(has("c3: titolo di 101 caratteri"), "{msgs:?}");
        assert!(has("c4: 280.0-310.0s esce dal video"), "{msgs:?}");
        assert!(has("c5: tempi non validi"), "{msgs:?}");
    }

    #[test]
    fn regole_dalla_configurazione() {
        let cfg = SelectConfig {
            clip_seconds: [15, 90],
            ..SelectConfig::default()
        };
        let rules = ClipRules::from(&cfg);
        assert_eq!((rules.min_seconds, rules.max_seconds), (15.0, 90.0));
    }

    #[test]
    fn allinea_ai_confini_di_parola() {
        let w = |s: f64, e: f64, t: &str| Word {
            start: s,
            end: e,
            text: t.into(),
        };
        let transcript = Transcript {
            schema_version: TRANSCRIPT_SCHEMA,
            language: "it".into(),
            model: "test".into(),
            segments: vec![Segment {
                start: 10.0,
                end: 13.0,
                text: "oggi parliamo di ai".into(),
                words: vec![
                    w(10.0, 10.4, "oggi"),
                    w(10.5, 11.2, "parliamo"),
                    w(11.3, 11.5, "di"),
                    w(11.6, 12.9, "ai"),
                ],
            }],
        };
        let mut c = clip("c1", 10.45, 12.5);
        snap_to_words(&mut c, &transcript);
        assert_eq!((c.start, c.end), (10.5, 12.9));

        let vuota = Transcript {
            segments: vec![],
            ..transcript
        };
        let mut c = clip("c1", 10.45, 12.5);
        snap_to_words(&mut c, &vuota);
        assert_eq!((c.start, c.end), (10.45, 12.5));
    }
}
