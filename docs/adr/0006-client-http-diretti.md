# ADR 0006: Client HTTP diretti per Claude, YouTube e Instagram

- **Stato:** Proposta
- **Data:** 12 dicembre 2026

## Contesto

In Rust non esistono SDK ufficiali per l'API di Claude, la YouTube Data API e l'Instagram Graph API. Esistono crate della community, di qualità e manutenzione variabili.

## Decisione

Client scritti nel progetto con `reqwest` e `serde`, uno per servizio, con solo le chiamate che servono. Per l'autorizzazione Google si usa `yup-oauth2`. Il crate generato `google-youtube3` resta un'alternativa se il client fatto a mano diventa troppo grande.

## Conseguenze

- Controllo pieno su richieste, ripetizioni ed errori; poche dipendenze.
- Più codice da scrivere e da aggiornare quando le API cambiano.
- Test con un server HTTP finto (`wiremock`) per non dipendere dai servizi reali.
