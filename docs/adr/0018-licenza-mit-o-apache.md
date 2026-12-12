# ADR 0018: Licenza MIT OR Apache-2.0

- **Stato:** Accettata
- **Data:** 12 dicembre 2026

## Contesto

Un progetto open source ha bisogno di una licenza chiara fin dal primo commit pubblico, altrimenti nessuno può usarlo legalmente.

## Decisione

Doppia licenza `MIT OR Apache-2.0`, come la maggior parte dei progetti Rust: chi usa il codice sceglie quale delle due seguire. File `LICENSE-MIT` e `LICENSE-APACHE` nella radice del repository. Ogni crate del workspace dichiara `license = "MIT OR Apache-2.0"` nel proprio `Cargo.toml`.

## Conseguenze

- Compatibile con l'ecosistema Rust e con l'uso da parte di aziende.
- Apache-2.0 aggiunge una concessione esplicita sui brevetti.
- Se si includono binari di ffmpeg nelle release (ADR 0010), vanno rispettate anche le licenze di ffmpeg.
- Confermata da Alessandro il 12 dicembre 2026.
