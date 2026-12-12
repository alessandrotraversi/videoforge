# ADR 0013: Segreti solo in variabili d'ambiente e portachiavi

- **Stato:** Proposta
- **Data:** 12 dicembre 2026

## Contesto

Il programma usa chiavi API e token OAuth. Il repository diventerà pubblico.

## Decisione

Le chiavi si leggono da variabili d'ambiente; i token OAuth si salvano nel portachiavi del sistema (crate `keyring`). `config.toml` non contiene segreti. `.gitignore` esclude `.env`, `work/` e i file video.

## Conseguenze

- Nessun rischio di pubblicare segreti quando il repository si apre.
- Prima configurazione un po' più lunga; `videoforge doctor` aiuta a controllarla.
