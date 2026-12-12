# ADR 0008: Elaborazione locale con file intermedi su disco

- **Stato:** Proposta
- **Data:** 12 dicembre 2026

## Contesto

La pipeline ha passi lenti (trascrizione, codifica) e passi che costano (chiamate a Claude). Rifare tutto per un errore a metà è uno spreco.

## Decisione

Tutto gira sul computer di Alessandro. Ogni video ha una cartella `work/<job-id>/`; ogni passo legge i file del passo prima, scrive i suoi in modo atomico e viene saltato se l'output esiste già.

## Conseguenze

- Si può riprendere da qualsiasi passo e ripetere solo quello che serve.
- I file intermedi si leggono e si correggono a mano.
- Serve spazio su disco: va prevista una pulizia dei lavori vecchi.
- Nessun server da gestire.
