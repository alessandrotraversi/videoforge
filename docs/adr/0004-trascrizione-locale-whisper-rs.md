# ADR 0004: Trascrizione locale con whisper-rs

- **Stato:** Proposta
- **Data:** 12 dicembre 2026

## Contesto

Servono trascrizioni in italiano con tempi per parola, per scegliere i momenti, tagliare su confini di frase e creare sottotitoli. Le opzioni sono un servizio cloud o Whisper in locale.

## Decisione

Trascrizione in locale con `whisper-rs` (binding Rust di whisper.cpp) e modelli GGML; modello scelto in configurazione, lingua forzata a italiano, tempi per parola attivi.

## Conseguenze

- Nessun costo per minuto e nessun audio inviato a terzi.
- La velocità dipende dal computer: va scelto il modello giusto (domanda aperta sull'hardware).
- Il modello (centinaia di MB) non sta nel repository: si scarica a parte o al primo avvio (ADR 0010).
- Se il computer non basta, un servizio cloud si aggiunge dietro la stessa interfaccia del modulo `transcribe`.
