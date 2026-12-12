# ADR 0010: Release con GitHub Actions, dipendenze scaricate al primo avvio

- **Stato:** Proposta
- **Data:** 12 dicembre 2026

## Contesto

Nella Fase 5 chiunque deve poter scaricare e installare il programma senza compilare nulla, su Windows, Mac e Linux.

## Decisione

Release versionate (SemVer) costruite da GitHub Actions: `cargo-dist` per la CLI e `tauri-action` per l'app. ffmpeg e il modello Whisper vengono scaricati al primo avvio da fonti ufficiali, con controllo dell'hash; in alternativa si includono nel pacchetto. Una guida di installazione accompagna ogni release.

## Conseguenze

- Pacchetti piccoli e aggiornabili; il modello si può cambiare senza nuova release.
- Il primo avvio richiede internet e qualche minuto.
- Includere ffmpeg richiede di rispettare la sua licenza (LGPL o GPL a seconda della build).
- Su Mac e Windows la firma dei pacchetti evita avvisi di sicurezza, ma ha un costo da valutare.
