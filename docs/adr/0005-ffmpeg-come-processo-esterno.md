# ADR 0005: ffmpeg come processo esterno

- **Stato:** Proposta
- **Data:** 12 dicembre 2026

## Contesto

Estrazione audio, tagli, formato verticale, sottotitoli e normalizzazione dell'audio si fanno al meglio con ffmpeg. In Rust si può usare tramite binding (`ffmpeg-next`) o lanciando il programma.

## Decisione

Il modulo `media` lancia `ffmpeg` e `ffprobe` con `std::process::Command`, con argomenti costruiti in un solo posto e output di `ffprobe` letto in JSON.

## Conseguenze

- Semplice, stabile e facile da provare a mano copiando il comando.
- Nessun problema di compilazione con le librerie C di ffmpeg.
- ffmpeg deve essere presente sul computer: `videoforge doctor` lo controlla, e le release lo scaricano o lo includono (ADR 0010).
- Serve una versione con libass per i sottotitoli incisi.
