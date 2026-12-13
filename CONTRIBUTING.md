# Contribuire a VideoForge

Grazie per l'interesse. Il progetto usa **Gitflow** e accetta modifiche solo tramite pull request.

## Branch

| Branch | Parte da | Torna in | A cosa serve |
|---|---|---|---|
| `main` | — | — | Solo versioni rilasciate, con tag `vX.Y.Z`. Protetta. |
| `develop` | — | `main` | Integrazione e ambiente di omologazione, branch predefinita. Protetta. Una release è una pull request da `develop` verso `main`. |
| `feature/<nome>` | `develop` | `develop` | Nuove funzioni, modifiche normali e anche correzioni urgenti. |

Un controllo automatico rifiuta le pull request verso `main` che non partono da `develop`. Dettagli in `docs/adr/0016-gitflow-e-protezione-delle-branch.md` e `docs/adr/0019-main-solo-da-develop.md`.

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
