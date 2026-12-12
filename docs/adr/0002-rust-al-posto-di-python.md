# ADR 0002: Rust al posto di Python

- **Stato:** Accettata
- **Data:** 12 dicembre 2026

## Contesto

La prima bozza del PRD usava Python, che ha l'ecosistema più ricco per AI e video (faster-whisper, mediapipe, SDK ufficiali di Anthropic e Google). Alessandro ha scelto Rust il 12 dicembre 2026.

## Decisione

Il motore, la CLI e la futura app sono scritti in Rust. Le parti più difficili (codifica video, riconoscimento vocale) restano in programmi collaudati usati da Rust: ffmpeg e whisper.cpp.

## Conseguenze

- Un solo eseguibile per sistema operativo, facile da distribuire; avvio veloce, poca memoria, molti errori presi in compilazione.
- Coerente con Tauri per l'interfaccia (ADR 0003).
- Mancano SDK ufficiali per Claude, YouTube e Instagram: più codice HTTP da scrivere e mantenere (ADR 0006).
- Niente faster-whisper e mediapipe: si usano whisper.cpp e, per il volto, modelli ONNX.
- Sviluppo iniziale più lento rispetto a Python.
