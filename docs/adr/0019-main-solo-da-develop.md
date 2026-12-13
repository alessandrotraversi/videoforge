# ADR 0019: In main si arriva solo da develop

- **Stato:** Accettata
- **Data:** 13 dicembre 2026
- **Sostituisce in parte:** [ADR 0016](0016-gitflow-e-protezione-delle-branch.md), per le branch ammesse verso `main`

## Contesto

Con l'ADR 0016 verso `main` si arrivava solo da `release/*` o `hotfix/*`. Per portare in `main` la prima versione da riga di comando Alessandro ha aperto una pull request direttamente da `develop`, e ha deciso di cambiare la regola.

## Decisione

- `develop` è l'ambiente di omologazione: lì si prova e si approva quello che andrà in produzione.
- Le pull request verso `main` sono accettate solo se partono da `develop` di questo repository. Qualsiasi altra branch, comprese `release/*` e `hotfix/*`, viene rifiutata dal controllo `Gitflow`.
- `feature/<nome>` continua a partire da `develop` e a tornare in `develop` con una pull request.
- Una release si prepara in `develop` (versione SemVer nei `Cargo.toml`, ad esempio `0.1.0-beta.1` per una beta, e note), poi `develop` va in `main` con una pull request e la versione su `main` riceve il tag `vX.Y.Z`.
- Le correzioni urgenti passano anche loro da `develop`: una `feature/<nome>` con la correzione, la pull request verso `develop`, poi `develop` verso `main`.
- Il resto dell'ADR 0016 (protezione di `main` e `develop`, pull request obbligatorie, controlli obbligatori) resta valido.

## Conseguenze

- Un solo percorso verso `main`, facile da capire e da controllare.
- Non serve più riportare `main` in `develop` dopo una release, perché `main` riceve solo da `develop`.
- Una correzione urgente porta in `main` anche tutto quello che è già in `develop`: prima di aprire la pull request verso `main`, `develop` deve essere in uno stato rilasciabile.
