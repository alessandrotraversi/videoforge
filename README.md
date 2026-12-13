# VideoForge

*In italiano: Macchina di video.*

Pipeline open source in Rust che trasforma un video lungo in Shorts verticali per YouTube Shorts e Instagram Reels, e li pubblica solo dopo l'approvazione dell'autore.

- Trascrizione: Whisper (whisper.cpp via whisper-rs)
- Scelta dei momenti, titoli e descrizioni: Claude
- Tagli e formato verticale: ffmpeg
- Pubblicazione: YouTube Data API e Instagram Graph API, solo dopo approvazione

Due versioni sullo stesso motore: CLI da terminale (MVP) e, più avanti, un'app con interfaccia grafica (Tauri).

## Stato

Fase 1 (MVP da terminale) in corso. Oggi la CLI crea il lavoro per un video ed estrae l'audio; trascrizione, selezione dei momenti, taglio e revisione arrivano nelle prossime tappe.

## Provarlo

Servono [Rust](https://www.rust-lang.org/tools/install) e [ffmpeg](https://ffmpeg.org/download.html) (con `ffprobe`) nel PATH.

```bash
cargo build --release
cp config.example.toml config.toml   # facoltativo: senza file valgono i predefiniti
./target/release/videoforge doctor               # controlla ffmpeg, cartelle e modello Whisper
./target/release/videoforge process video.mp4    # crea il lavoro ed estrae l'audio
./target/release/videoforge status <id-lavoro>   # a che punto è ogni passo
```

Ogni comando accetta `--json` per l'uso da script e `--config <file>`. Il codice è un workspace Cargo con due crate: `crates/core` (il motore, `videoforge-core`) e `crates/cli` (l'eseguibile `videoforge`).

## Documenti


- [PRD](docs/PRD.md)
- [Design doc](docs/design.md)
- [Decisioni architetturali (ADR)](docs/adr/README.md)

## Contribuire

Il progetto usa Gitflow: si lavora su `feature/*` partendo da `develop` e si apre una pull request verso `develop`. Tutti i dettagli in [CONTRIBUTING.md](CONTRIBUTING.md).

## Sicurezza

Per segnalare una vulnerabilità segui [SECURITY.md](SECURITY.md). Non aprire issue pubbliche.

## Licenza

VideoForge è distribuito con doppia licenza `MIT OR Apache-2.0`: puoi scegliere tra [MIT](LICENSE-MIT) e [Apache 2.0](LICENSE-APACHE).

Salvo indicazione contraria, ogni contributo inviato al progetto è distribuito con la stessa doppia licenza, senza condizioni aggiuntive.
