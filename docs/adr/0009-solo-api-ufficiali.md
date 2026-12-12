# ADR 0009: Pubblicazione solo tramite API ufficiali

- **Stato:** Accettata
- **Data:** 12 dicembre 2026

## Contesto

Esistono strumenti che pubblicano simulando un browser. Violano le condizioni d'uso delle piattaforme e mettono a rischio gli account.

## Decisione

La pubblicazione usa solo la YouTube Data API v3 e l'Instagram Graph API, con autorizzazione OAuth del proprietario degli account.

## Conseguenze

- Account al sicuro e comportamento prevedibile.
- Limiti da rispettare: quota giornaliera di YouTube, account Instagram Business o Creator collegato a una pagina Facebook, possibile revisione dell'app da parte di Meta.
- Instagram richiede il video su un URL pubblico temporaneo.
