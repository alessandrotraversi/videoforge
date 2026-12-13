# ADR 0016: Gitflow e protezione di main e develop

- **Stato:** Accettata, in parte sostituita da [ADR 0019](0019-main-solo-da-develop.md) (da dove si arriva in `main`)
- **Data:** 12 dicembre 2026

## Contesto

Alessandro vuole lavorare con Gitflow, pull request e validazioni automatiche, così che il progetto sia ordinato quando arrivano contributori esterni.

## Decisione

- `main` contiene solo versioni rilasciate, ognuna con un tag `vX.Y.Z` (SemVer).
- `develop` è la branch di integrazione e la branch predefinita del repository.
- `feature/<nome>` parte da `develop` e torna in `develop` con una pull request.
- `release/<versione>` parte da `develop`, va in `main` con una pull request, poi `main` viene riportata in `develop`.
- `hotfix/<versione>` parte da `main`, va in `main` con una pull request, poi `main` viene riportata in `develop`.
- Un controllo automatico (workflow `gitflow`) rifiuta le pull request verso `main` che non partono da `release/*` o `hotfix/*`.
- `main` e `develop` sono protette con i ruleset di GitHub (file in `.github/rulesets/`): niente push diretti, niente force-push, niente cancellazione, pull request obbligatoria con conversazioni risolte, controlli automatici obbligatori e aggiornati.
- Con un solo maintainer l'approvazione di un'altra persona non è obbligatoria; si alza a 1 quando ci sono altri maintainer.

## Conseguenze

- Storia leggibile e release tracciabili; ogni modifica passa dai controlli.
- Un po' di cerimonia in più anche per piccole modifiche.
- I ruleset sono gratuiti solo sui repository pubblici (o con un piano a pagamento): restano attivi finché il repository è pubblico.
