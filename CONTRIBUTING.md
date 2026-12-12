# Contribuire a VideoForge

Grazie per l'interesse. Il progetto usa **Gitflow** e accetta modifiche solo tramite pull request.

## Branch

| Branch | Parte da | Torna in | A cosa serve |
|---|---|---|---|
| `main` | — | — | Solo versioni rilasciate, con tag `vX.Y.Z`. Protetta. |
| `develop` | — | — | Integrazione, branch predefinita. Protetta. |
| `feature/<nome>` | `develop` | `develop` | Nuove funzioni e modifiche normali. |
| `release/<versione>` | `develop` | `main`, poi `main` → `develop` | Preparazione di una release. |
| `hotfix/<versione>` | `main` | `main`, poi `main` → `develop` | Correzioni urgenti su una versione rilasciata. |

Un controllo automatico rifiuta le pull request verso `main` che non partono da `release/*` o `hotfix/*`. Dettagli in `docs/adr/0016-gitflow-e-protezione-delle-branch.md`.

## Flusso tipico

```bash
git switch develop && git pull
git switch -c feature/taglio-verticale
# ... modifiche e commit ...
git push -u origin feature/taglio-verticale
# apri una pull request verso develop
```

## Prima di aprire una pull request

```bash
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all
cargo audit
```

Gli stessi controlli girano in automatico su ogni pull request e devono passare prima del merge.

## Regole

- Una pull request per argomento, con descrizione chiara (il template ti guida).
- Le decisioni architetturali nuove o cambiate hanno una ADR in `docs/adr/`.
- Niente segreti, chiavi, dati personali o video di terzi nel repository.
- Messaggi di commit brevi e al presente (es. "Aggiungi modalità blur al taglio verticale").
- Contribuendo accetti che il tuo codice sia distribuito con la doppia licenza del progetto, `MIT OR Apache-2.0` (vedi [README](README.md#licenza) e ADR 0018), senza condizioni aggiuntive.
- Ogni crate nuovo dichiara `license = "MIT OR Apache-2.0"` nel proprio `Cargo.toml`.
- Vale il [Codice di condotta](CODE_OF_CONDUCT.md). Per i problemi di sicurezza segui [SECURITY.md](SECURITY.md).
