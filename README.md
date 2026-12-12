# VideoForge

*In italiano: Macchina di video.*

Pipeline open source in Rust che trasforma un video lungo in Shorts verticali per YouTube Shorts e Instagram Reels, e li pubblica solo dopo l'approvazione dell'autore.

- Trascrizione: Whisper (whisper.cpp via whisper-rs)
- Scelta dei momenti, titoli e descrizioni: Claude
- Tagli e formato verticale: ffmpeg
- Pubblicazione: YouTube Data API e Instagram Graph API, solo dopo approvazione

Due versioni sullo stesso motore: CLI da terminale (MVP) e, più avanti, un'app con interfaccia grafica (Tauri).

Stato: progettazione. Documenti:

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
