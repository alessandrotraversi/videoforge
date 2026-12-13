# VideoForge — Design doc

**Versione:** 0.1 (bozza) · **Data:** 12 dicembre 2026 · **Riferimenti:** [PRD](PRD.md), [ADR](adr/)

VideoForge è un motore Rust (`core`) che trasforma un video lungo in Shorts verticali approvati, usato da una CLI oggi e da un'app Tauri domani. Questo documento descrive come è fatto il motore per la Fase 1 (MVP) e come si estende alle fasi successive.

## 1. Obiettivi e non obiettivi

**Obiettivi della Fase 1**
- Da un file video locale produrre 3-5 Shorts verticali 9:16 con sottotitoli, titolo e descrizione.
- Revisione e approvazione da terminale di ogni Short.
- Ogni passo rieseguibile da solo, con file intermedi leggibili su disco.
- Lo stesso motore deve poter essere usato più avanti da un'interfaccia grafica senza riscritture.

**Non obiettivi della Fase 1**
- Pubblicazione su YouTube o Instagram (Fase 2).
- Lettura della newsletter, copioni, voce clonata, cattura di pagine web (Fasi 3-4).
- Interfaccia grafica e pacchetti di installazione (Fase 5).

## 2. Architettura

```
                ┌───────────────────────────┐
                │           core            │  libreria Rust
                │  job · transcribe · select│
                │  cut · review · publish   │
                └─────▲──────────────▲──────┘
                      │              │
              ┌───────┴────┐   ┌─────┴────────┐
              │    cli     │   │     app      │
              │  (clap)    │   │ (Tauri, dopo)│
              └────────────┘   └──────────────┘

 strumenti esterni:  ffmpeg / ffprobe (processo)   modello Whisper GGML (file)
 servizi esterni:    Claude API   YouTube Data API   Instagram Graph API
```

**Workspace Cargo**

I crate stanno in `crates/` e si chiamano `videoforge-core` e `videoforge-cli` (eseguibile `videoforge`): il nome `core` da solo è già quello della libreria standard di Rust.

| Crate | Tipo | Responsabilità |
|---|---|---|
| `core` | libreria | Tutta la logica: lavori, passi della pipeline, modello dati, client delle API. Nessun `println!`, nessuna dipendenza da terminale o interfaccia: comunica tramite valori di ritorno ed eventi di avanzamento. |
| `cli` | eseguibile `videoforge` | Legge argomenti e `config.toml`, chiama `core`, mostra avanzamento e risultati. |
| `app` | eseguibile Tauri (Fase 5) | Espone le stesse funzioni di `core` come comandi Tauri a un'interfaccia web. |

**Moduli di `core`**

| Modulo | Cosa fa |
|---|---|
| `job` | Crea e carica la cartella di lavoro di un video, tiene lo stato dei passi. |
| `media` | Wrapper attorno a `ffmpeg` e `ffprobe`: estrazione audio, durata, tagli, verticale, sottotitoli. |
| `transcribe` | Trascrizione con `whisper-rs`, timestamp a livello di parola. |
| `select` | Chiede a Claude i momenti migliori e valida la risposta. |
| `subtitles` | Genera i sottotitoli ASS di ogni clip dai timestamp delle parole. |
| `review` | Stato di approvazione di ogni clip, con la regola che senza approvazione non si pubblica. |
| `publish` | Client YouTube e Instagram (Fase 2). |
| `config` | Lettura di `config.toml` e delle variabili d'ambiente. |
| `progress` | Tipo `ProgressEvent` che CLI e app mostrano a modo loro. |

## 3. Pipeline e dati

Ogni video ha una cartella di lavoro `work/<job-id>/`. Ogni passo legge l'output del passo prima e scrive il suo. Se un file di output esiste già ed è valido, il passo viene saltato, a meno di `--force`.

| # | Passo | Input | Output | Strumento |
|---|---|---|---|---|
| 0 | Nuovo lavoro | file video | `job.json` (percorso sorgente, hash, durata) | `ffprobe` |
| 1 | Audio | video sorgente | `audio.wav` (16 kHz mono) | `ffmpeg` |
| 2 | Trascrizione | `audio.wav` | `transcript.json` | `whisper-rs` |
| 3 | Selezione | `transcript.json` | `clips.json` | Claude API |
| 4 | Taglio | sorgente + `clips.json` | `shorts/<clip-id>.mp4`, `shorts/<clip-id>.ass` | `ffmpeg` |
| 5 | Revisione | `clips.json` + Shorts | `review.json` | CLI / app |
| 6 | Esportazione | `review.json` | `export/` con gli Shorts approvati e i loro testi | `core` |
| 7 | Pubblicazione (Fase 2) | `review.json` | `publish.json` (id dei post) | YouTube / Instagram API |

Il `job-id` è la data più le prime cifre dell'hash del file sorgente (es. `2026-12-12-a3f9c1`), così lo stesso video non crea due lavori.

### 3.1 Formati dei file

Tutti i file sono JSON con un campo `schema_version`, così il formato può cambiare senza rompere i lavori vecchi.

`transcript.json`
```json
{
  "schema_version": 1,
  "language": "it",
  "model": "ggml-medium",
  "segments": [
    { "start": 12.40, "end": 17.85, "text": "Oggi parliamo di...",
      "words": [ { "start": 12.40, "end": 12.71, "text": "Oggi" } ] }
  ]
}
```

`clips.json`
```json
{
  "schema_version": 1,
  "clips": [
    { "id": "c1", "start": 95.2, "end": 141.0,
      "reason": "Opinione forte e autonoma sulla notizia",
      "title": "...", "description": "...", "hashtags": ["#ai"] }
  ]
}
```

`review.json`
```json
{
  "schema_version": 1,
  "items": [
    { "clip_id": "c1", "status": "approved",
      "title": "titolo eventualmente modificato",
      "decided_at": "2026-12-12T15:02:00Z",
      "targets": ["youtube", "instagram"] }
  ]
}
```

Stati possibili di una clip: `proposed` → `approved` o `rejected`; `approved` → `published` (Fase 2). Solo `review` cambia lo stato, e solo su un comando esplicito di Alessandro.

## 4. Dettagli dei passi

### 4.1 Audio e trascrizione
- `ffmpeg -i <sorgente> -vn -ac 1 -ar 16000 audio.wav`.
- `whisper-rs` con un modello GGML scelto in `config.toml` (default `medium`, lingua `it` forzata).
- Timestamp per parola attivi: servono a tagliare su confini di frase e a creare sottotitoli precisi.
- Video lunghi: si trascrive a blocchi e si ricompongono i tempi, per non tenere tutto in memoria.

### 4.2 Selezione con Claude
- Input: la trascrizione compattata in righe `[mm:ss] testo`, più le regole del canale (durata 20-60 secondi, deve reggersi da sola, inizio forte, niente frasi tagliate a metà).
- Output: JSON con uno schema fisso, ottenuto con uno strumento (tool use) dichiarato nella richiesta, così la risposta è sempre strutturata.
- Validazione in `core`: tempi dentro la durata del video, durata nei limiti, nessuna sovrapposizione, titoli entro i limiti di lunghezza delle piattaforme. Una risposta non valida viene scartata e richiesta di nuovo una volta, poi il passo fallisce con un errore chiaro.
- Il modello e la temperatura stanno in `config.toml`.
- I tempi proposti vengono spostati al confine di parola più vicino usando `words`.

### 4.3 Taglio, verticale e sottotitoli
- Taglio preciso con ricodifica (`-ss`/`-to` dopo `-i`), per evitare fotogrammi neri all'inizio.
- Verticale 9:16, 1080×1920, due modalità:
  - `crop`: ritaglio centrale (`crop=ih*9/16:ih`), adatto quando Alessandro è al centro.
  - `blur`: video intero al centro, sfondo con lo stesso video sfocato. Adatto alle pagine web mostrate a schermo.
- Sottotitoli ASS generati dalle parole, a gruppi di 2-4 parole, incisi con il filtro `subtitles` (ffmpeg compilato con libass).
- Audio normalizzato con `loudnorm`.
- Seguire il volto (Fase 4) si aggiunge come terza modalità, senza cambiare il resto.

### 4.4 Revisione
- `videoforge review <job>` mostra per ogni clip: tempi, motivo, titolo, descrizione. Apre lo Short nel lettore video di sistema.
- Comandi: approva, scarta, modifica titolo o descrizione, scegli le piattaforme.
- Ogni decisione viene scritta subito in `review.json`, così si può interrompere e riprendere.

### 4.5 Pubblicazione (Fase 2)
- La funzione `publish` riceve solo clip con stato `approved` e rifiuta tutte le altre: la regola sta nel motore, non solo nell'interfaccia.
- **YouTube:** OAuth 2.0 per applicazioni installate (`yup-oauth2`), upload ripristinabile (resumable) di `videos.insert`, Short riconosciuto da formato verticale e durata. Ogni upload consuma molte unità della quota giornaliera: i valori correnti vanno verificati prima di automatizzare.
- **Instagram:** account Business o Creator collegato a una pagina Facebook. La Graph API vuole il video su un URL pubblico: si carica su uno spazio di storage, si crea il contenitore `REELS`, si aspetta che sia pronto, poi si pubblica. Il file temporaneo viene cancellato dopo la pubblicazione.
- Ogni pubblicazione viene registrata in `publish.json` con l'id del post, così non si pubblica due volte la stessa clip.
- I video con voce clonata o parti generate portano la dichiarazione di uso dell'AI nella descrizione e l'etichetta di contenuto alterato o sintetico di YouTube.

## 5. Interfaccia da terminale (MVP)

```
videoforge process <video>            # passi 0-4 in sequenza, poi propone la revisione
videoforge transcribe <job|video>
videoforge select <job>
videoforge cut <job> [--mode crop|blur]
videoforge review <job>
videoforge export <job>
videoforge publish <job> [--dry-run]  # Fase 2
videoforge status <job>               # stato di ogni passo e di ogni clip
videoforge doctor                     # controlla ffmpeg, modello Whisper, chiavi API
```

Opzioni comuni: `--config <file>`, `--force`, `--json` (output leggibile da altri programmi, per l'uso programmatico).

## 6. Configurazione e segreti

```toml
[paths]
work_dir = "~/VideoForge/work"
whisper_model = "~/VideoForge/models/ggml-medium.bin"

[select]
clips_min = 3
clips_max = 5
clip_seconds = [20, 60]
model = "<modello Claude>"

[cut]
mode = "blur"
resolution = [1080, 1920]
```

- Chiavi e token solo da variabili d'ambiente (`ANTHROPIC_API_KEY`, ecc.) o dal portachiavi del sistema; mai in `config.toml` né nel repository.
- I token OAuth di YouTube e Instagram vengono salvati nel portachiavi del sistema (crate `keyring`).

## 7. Errori, ripresa e avanzamento

- Errori tipizzati in `core` (`thiserror`), con messaggi chiari nella CLI (`anyhow`).
- Chiamate HTTP con ripetizione e attesa crescente sugli errori temporanei (429, 5xx), mai sugli errori di validazione.
- Un passo scrive prima un file temporaneo e poi lo rinomina: un'interruzione non lascia file a metà.
- `core` emette `ProgressEvent` (passo, percentuale, messaggio); la CLI li mostra con una barra, l'app li riceverà come eventi Tauri.
- Log con `tracing`, su file nella cartella del lavoro.

## 8. Test

- Test unitari per la validazione delle clip, l'allineamento ai confini di parola, la generazione dei sottotitoli.
- Un video di prova corto (pochi secondi, senza diritti di terzi) nel repository per i test end-to-end del taglio.
- Claude, YouTube e Instagram simulati con un server HTTP finto (`wiremock`) e risposte registrate.
- CI su GitHub Actions: `cargo fmt`, `clippy`, test su Linux, Mac e Windows.

## 9. Sicurezza e privacy

- Nessun dato lascia il computer tranne: la trascrizione inviata a Claude, i video pubblicati dopo approvazione, il file temporaneo per Instagram.
- Nessuna pubblicazione senza approvazione registrata (vedi ADR 0007).
- Nessun segreto nel repository; `.gitignore` esclude `work/`, `.env` e i file video.

## 10. Estensioni previste

| Fase | Cosa si aggiunge | Dove |
|---|---|---|
| 2 | Pubblicazione | modulo `publish` |
| 3 | Newsletter, scelta delle 3 notizie, fonti originali, copione | nuovo modulo `daily` |
| 4 | Voce clonata, cattura pagine con scroll, card, volto | moduli `voice`, `capture`, `render` |
| 5 | App Tauri, release | crate `app`, workflow di release |

## 11. Domande aperte

- Durata minima e massima degli Shorts per ogni piattaforma, da confermare.
- Dove tenere il file temporaneo per Instagram (quale storage, con quale costo).
- Modello Whisper adatto al computer di Alessandro (velocità contro precisione).
- Quanta parte della trascrizione mandare a Claude per video molto lunghi (tutta o a blocchi).

## 12. Decisioni (ADR)

| ADR | Decisione | Stato |
|---|---|---|
| [0001](adr/0001-registrare-le-decisioni.md) | Registrare le decisioni architetturali con le ADR | Accettata |
| [0002](adr/0002-rust-al-posto-di-python.md) | Rust al posto di Python | Accettata |
| [0003](adr/0003-motore-condiviso-cli-e-interfaccia.md) | Un motore condiviso, prima la CLI, poi l'interfaccia Tauri | Accettata |
| [0004](adr/0004-trascrizione-locale-whisper-rs.md) | Trascrizione locale con whisper-rs | Proposta |
| [0005](adr/0005-ffmpeg-come-processo-esterno.md) | ffmpeg come processo esterno | Proposta |
| [0006](adr/0006-client-http-diretti.md) | Client HTTP diretti per Claude, YouTube e Instagram | Proposta |
| [0007](adr/0007-approvazione-prima-di-pubblicare.md) | Approvazione umana obbligatoria prima di ogni pubblicazione | Accettata |
| [0008](adr/0008-elaborazione-locale-e-file-intermedi.md) | Elaborazione locale con file intermedi su disco | Proposta |
| [0009](adr/0009-solo-api-ufficiali.md) | Pubblicazione solo tramite API ufficiali | Accettata |
| [0010](adr/0010-release-con-github-actions.md) | Release con GitHub Actions, dipendenze scaricate al primo avvio | Proposta |
| [0011](adr/0011-notizie-dalle-fonti-originali.md) | Notizie dalle fonti originali, non dalla newsletter | Accettata |
| [0012](adr/0012-dichiarare-uso-ai.md) | Dichiarare sempre l'uso dell'AI | Accettata |
| [0013](adr/0013-segreti-fuori-dal-repository.md) | Segreti solo in variabili d'ambiente e portachiavi | Proposta |
| [0014](adr/0014-formati-json-versionati.md) | File intermedi JSON con versione dello schema | Proposta |
| [0015](adr/0015-repository-pubblico-fin-dall-inizio.md) | Repository pubblico fin dall'inizio | Accettata |
| [0016](adr/0016-gitflow-e-protezione-delle-branch.md) | Gitflow e protezione di main e develop | Accettata, in parte sostituita da 0019 |
| [0017](adr/0017-sicurezza-open-source-solo-servizi-gratuiti.md) | Sicurezza per un progetto open source, solo con servizi gratuiti | Accettata |
| [0018](adr/0018-licenza-mit-o-apache.md) | Licenza MIT OR Apache-2.0 | Accettata |
| [0019](adr/0019-main-solo-da-develop.md) | In main si arriva solo da develop | Accettata |

"Accettata" indica una decisione presa da Alessandro; "Proposta" una scelta tecnica da confermare.
