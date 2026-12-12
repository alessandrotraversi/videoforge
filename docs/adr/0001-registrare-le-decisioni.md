# ADR 0001: Registrare le decisioni architetturali con le ADR

- **Stato:** Accettata
- **Data:** 12 dicembre 2026

## Contesto

Il progetto è open source e pubblico fin dall'inizio. Chi arriva dopo, compreso Alessandro tra qualche mese, deve capire perché il codice è fatto così.

## Decisione

Ogni decisione che è costosa da cambiare viene scritta in un file `docs/adr/NNNN-titolo.md` con Stato, Contesto, Decisione e Conseguenze. Una decisione superata non si cancella: si scrive una nuova ADR e la vecchia passa a "Sostituita da NNNN".

## Conseguenze

- Le scelte restano spiegate nel repository, vicino al codice.
- Un piccolo costo di scrittura a ogni decisione importante.
- Le ADR sono anche materiale pronto per raccontare il progetto su Medium e LinkedIn.
