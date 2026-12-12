# ADR 0017: Sicurezza per un progetto open source, solo con servizi gratuiti

- **Stato:** Accettata
- **Data:** 12 dicembre 2026

## Contesto

Il progetto è pubblico e userà chiavi API e token di terzi. Alessandro ha posto un vincolo: nessun servizio a pagamento. Se una configurazione richiede un piano a pagamento, non si attiva.

## Decisione

Si usano solo funzioni gratuite per i repository pubblici:

| Area | Strumento | Dove |
|---|---|---|
| Segnalazione delle vulnerabilità | Private vulnerability reporting di GitHub | `SECURITY.md`, impostazioni del repository |
| Dipendenze vulnerabili | Dependabot alerts e security updates; `cargo audit` in CI | impostazioni, `.github/workflows/ci.yml` |
| Aggiornamento dipendenze | Dependabot version updates per Cargo e GitHub Actions | `.github/dependabot.yml` |
| Analisi del codice | CodeQL (Rust e workflow di GitHub Actions) | `.github/workflows/codeql.yml` |
| Nuove dipendenze nelle PR | Dependency review | `.github/workflows/dependency-review.yml` |
| Segreti | Secret scanning e push protection | impostazioni del repository |
| Catena di fornitura delle Actions | Actions fissate per hash del commit, permessi minimi (`contents: read`), `persist-credentials: false` | tutti i workflow |
| Revisione | `CODEOWNERS`, ruleset su `main` e `develop` | `.github/` |

CodeQL e dependency review funzionano gratis solo su repository pubblici: i workflow controllano la visibilità e si fermano se il repository è privato, invece di richiedere un piano a pagamento.

## Conseguenze

- Copertura di base buona senza costi.
- Alcune funzioni si accendono dalle impostazioni del repository e non da file: vanno attivate a mano una volta.
- Firma dei pacchetti di release su Mac e Windows esclusa per ora, perché i certificati sono a pagamento (vedi ADR 0010).
