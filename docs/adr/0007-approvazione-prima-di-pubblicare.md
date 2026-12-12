# ADR 0007: Approvazione umana obbligatoria prima di ogni pubblicazione

- **Stato:** Accettata
- **Data:** 12 dicembre 2026

## Contesto

Alessandro vuole che nulla venga pubblicato senza il suo sì. Un errore pubblicato sul canale costa reputazione e non si annulla del tutto.

## Decisione

Ogni clip ha uno stato in `review.json` (`proposed`, `approved`, `rejected`, `published`). Solo un comando esplicito di revisione cambia lo stato. La funzione di pubblicazione in `core` rifiuta qualsiasi clip che non sia `approved`, qualunque sia l'interfaccia che la chiama.

## Conseguenze

- La regola vale per la CLI, per l'app e per qualsiasi script futuro.
- Il daily non può essere completamente automatico: serve un modo rapido di approvare durante il lavoro (domanda aperta: telefono).
- Ogni approvazione ha data e ora, utile per capire cosa è stato pubblicato e quando.
