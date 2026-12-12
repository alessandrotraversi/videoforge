# ADR 0003: Un motore condiviso, prima la CLI, poi l'interfaccia Tauri

- **Stato:** Accettata
- **Data:** 12 dicembre 2026

## Contesto

Principio di prodotto di Alessandro: ogni prodotto ha sempre due versioni, una programmatica da terminale e una con interfaccia. Sul suo computer l'interfaccia non serve subito; serve quando il progetto diventerà un prodotto scaricabile.

## Decisione

Workspace Cargo con tre crate: `core` (libreria con tutta la logica, senza input/output da terminale), `cli` (eseguibile `videoforge`, l'MVP) e `app` (Tauri, backend Rust e interfaccia web, nella Fase 5). CLI e app chiamano le stesse funzioni di `core`; l'avanzamento passa da eventi `ProgressEvent`.

## Conseguenze

- Ogni funzione esiste una volta sola: le due versioni non possono divergere.
- La CLI con `--json` rende il motore usabile anche da script e da altri programmi.
- `core` deve restare pulito: niente `println!`, niente richieste interattive, errori tipizzati.
- Tauri porta una parte web (HTML/JS) da mantenere nella Fase 5.
