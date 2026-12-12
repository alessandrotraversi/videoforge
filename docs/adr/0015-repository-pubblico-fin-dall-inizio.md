# ADR 0015: Repository pubblico fin dall'inizio

- **Stato:** Accettata
- **Data:** 12 dicembre 2026

## Contesto

VideoForge è pensato come caso d'uso open source da mostrare e raccontare. All'inizio si era pensato di tenerlo privato fino alla Fase 5; Alessandro ha scelto di renderlo pubblico subito.

## Decisione

Il repository `videoforge` è pubblico dall'inizio. Il lavoro si fa in pubblico con Gitflow e pull request (ADR 0016), con le protezioni di sicurezza pensate per un progetto open source (ADR 0017). La licenza è proposta in ADR 0018.

## Conseguenze

- Su un repository pubblico le funzioni di GitHub che servono (protezione delle branch, Actions, CodeQL, segnalazione privata delle vulnerabilità, secret scanning) sono gratuite.
- Ogni commit è visibile a tutti: niente segreti, dati personali o informazioni di terzi nel repository, nemmeno temporaneamente.
- La storia del progetto diventa parte del racconto: decisioni e ADR sono leggibili da chiunque.
