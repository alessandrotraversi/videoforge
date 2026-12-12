# ADR 0014: File intermedi JSON con versione dello schema

- **Stato:** Proposta
- **Data:** 12 dicembre 2026

## Contesto

I file intermedi sono il contratto tra i passi e tra CLI e app. Il loro formato cambierà con le fasi.

## Decisione

Tutti i file intermedi sono JSON con un campo `schema_version`, definiti come tipi Rust con `serde`. Un cambio di formato aumenta la versione e porta una conversione dal formato precedente.

## Conseguenze

- I lavori vecchi restano leggibili.
- Formati facili da leggere a mano e da usare in altri programmi.
- Un po' di codice di conversione da mantenere.
