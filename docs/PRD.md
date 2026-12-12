# VideoForge — PRD

**Versione:** 0.2 (bozza) · **Data:** 12 dicembre 2026 · **Autore:** Alessandro Traversi

## 1. Problema e obiettivo

Alessandro vuole costruire un canale YouTube in italiano, per il mercato italiano, con una presenza quotidiana. Lo scopo è creare una community e arrivare a collaborazioni pagate con aziende italiane. Il tempo però è poco.

**Obiettivo:** una pipeline open source in Rust, sul suo computer, che riduca a pochi minuti il lavoro manuale per ogni video. La pipeline prepara i contenuti, Alessandro li approva, e solo dopo il suo sì vengono pubblicati. Il progetto è anche un caso d'uso open source da mostrare su GitHub e raccontare.

**Una lingua per piattaforma:** YouTube in italiano, LinkedIn in portoghese, Medium in inglese.

**Principio di prodotto:** ogni prodotto che definiamo ha sempre due versioni, una programmatica da terminale (CLI) e una con interfaccia grafica. Entrambe usano lo stesso motore.

## 2. Pubblico

- Professionisti e appassionati italiani interessati a tecnologia, AI e business digitale.
- Aziende italiane che cercano creator competenti per collaborazioni (obiettivo di monetizzazione, pagamento in euro).

## 3. Formati

| Formato | Frequenza | Durata | Come |
|---|---|---|---|
| Rassegna stampa quotidiana | Lunedì-venerdì, verso mezzogiorno (fuso orario da decidere, vedi domande aperte) | 5-7 minuti | 3 notizie scelte, fonte originale mostrata a schermo con scroll, commento e opinione personale. Voce clonata con animazioni e card quando non può registrare. Uso dell'AI dichiarato apertamente. |
| Panoramica settimanale | Venerdì | da definire | Alessandro in camera. |
| Shorts / Reels | Da ogni video lungo | 30-60 secondi | Tagli verticali automatici per YouTube Shorts e Instagram Reels. |

**Tono:** veloce, diretto, come parlare ad amici, ma competente.

## 4. Flusso utente con punti di approvazione

1. **Ricezione (circa 11:00-11:30, ora di Brasília):** arriva la newsletter con 7-15 notizie, ognuna con la sua fonte.
2. **Selezione:** la pipeline propone le 3 notizie più rilevanti per il profilo di Alessandro. ✋ *Approvazione 1: Alessandro conferma o cambia le 3 notizie.*
3. **Ricerca fonti:** la pipeline trova gli articoli originali. Non si traduce né si copia la newsletter, che è lavoro di altri.
4. **Copione:** bozza di copione con le sue opinioni (prese da appunti vocali o testo veloce). ✋ *Approvazione 2: Alessandro rivede il copione e aggiunge la sua opinione.*
5. **Produzione:** registrazione propria oppure voce clonata, cattura della pagina con scroll, card e animazioni, montaggio.
6. **Revisione:** ✋ *Approvazione 3: Alessandro guarda il video, titolo, descrizione e miniatura.*
7. **Shorts:** la pipeline propone i momenti migliori come Shorts verticali. ✋ *Approvazione 4: Alessandro sceglie quali pubblicare.*
8. **Pubblicazione:** solo gli elementi approvati vanno su YouTube e Instagram tramite API ufficiali.

Nessun contenuto viene pubblicato senza un'approvazione esplicita per quel singolo elemento.

## 5. Requisiti funzionali

**MVP (Fase 1):**
- F1. Input: un file video lungo locale.
- F2. Trascrizione con timestamp a livello di parola (Whisper).
- F3. Scelta dei 3-5 momenti migliori con Claude, con motivazione, titolo e descrizione per ciascuno.
- F4. Taglio e conversione in verticale 9:16 con ffmpeg, con sottotitoli incisi.
- F5. Revisione da terminale: elenco degli Short con anteprima nel lettore video, approva / scarta / modifica titolo.
- F6. Esportazione dei file approvati in una cartella pronta per la pubblicazione.

**Fasi successive:**
- F7. Pubblicazione via YouTube Data API e Instagram Graph API dopo approvazione.
- F8. Lettura della newsletter dalla posta e proposta delle 3 notizie.
- F9. Bozza di copione dalle fonti originali e dagli appunti di Alessandro.
- F10. Cattura automatica della pagina web con scroll.
- F11. Voce clonata e video con card e animazioni per i giorni senza registrazione.
- F12. Registro delle pubblicazioni e metriche di base.
- F13. App con interfaccia grafica (Tauri: motore Rust, interfaccia web) che usa lo stesso motore della CLI.
- F14. Release versionate per Windows, Mac e Linux costruite con GitHub Actions, con guida di installazione; ffmpeg e il modello Whisper inclusi nel pacchetto o scaricati al primo avvio.

**Requisiti non funzionali:**
- Due versioni sullo stesso motore: una CLI da terminale (un comando semplice, tipo `videoforge process video.mp4`, più un file `config.toml`) e, più avanti, un'app con interfaccia grafica.
- Chiavi API solo in variabili d'ambiente, mai nel repository.
- Ogni passo è rieseguibile da solo (file intermedi su disco).
- Codice open source e documentato, in un repository pubblico fin dall'inizio (licenza proposta: MIT OR Apache-2.0).

## 6. Architettura e passi della pipeline

```
video lungo
   │
   ▼
[1] estrazione audio (ffmpeg)
   ▼
[2] trascrizione con timestamp (Whisper via whisper.cpp / whisper-rs)
   ▼
[3] selezione momenti + titoli + descrizioni (Claude API)
   ▼
[4] taglio + verticale 9:16 + sottotitoli (ffmpeg)
   ▼
[5] coda di revisione locale  ✋ approvazione
   ▼
[6] pubblicazione (YouTube Data API, Instagram Graph API)  — solo approvati
```

Ogni passo legge e scrive file in una cartella di lavoro per video (`work/<id-video>/`): `audio.wav`, `transcript.json`, `clips.json`, `shorts/*.mp4`, `review.json`.

**Struttura del codice (workspace Cargo):**

- `core`: libreria con tutta la pipeline (trascrizione, selezione, taglio, revisione, pubblicazione). Non sa nulla di terminale o interfaccia.
- `cli`: eseguibile da terminale (clap) che chiama `core`. È l'MVP.
- `app`: interfaccia grafica con Tauri (backend Rust, interfaccia web) che chiama lo stesso `core`. Arriva dopo l'MVP.

Così ogni funzione esiste una volta sola e le due versioni restano allineate.

## 7. Linguaggio, librerie e dipendenze

**Linguaggio: Rust** (scelta di Alessandro del 12 dicembre 2026, al posto di Python).

| Passo | Libreria (crate) | Note |
|---|---|---|
| Riga di comando | `clap` | Comandi `transcribe`, `select`, `cut`, `review`, `publish`. |
| Configurazione | `serde`, `toml` | File `config.toml`, chiavi API solo da variabili d'ambiente. |
| Asincrono e HTTP | `tokio`, `reqwest`, `serde_json` | Base per tutte le chiamate alle API. |
| Audio, tagli, verticale, sottotitoli | `ffmpeg` da riga di comando via `std::process::Command` | Più semplice e stabile dei binding (`ffmpeg-next`), che restano un'opzione. |
| Trascrizione | `whisper-rs` (binding di whisper.cpp) | Locale, con timestamp; i modelli GGML si scaricano a parte. |
| Scelta momenti e testi | Claude API (Messages) via `reqwest` | Nessun SDK Rust ufficiale di Anthropic a quanto mi risulta: chiamate HTTP dirette, o un crate della community. |
| YouTube | YouTube Data API v3 via `reqwest` + `yup-oauth2` (oppure il crate generato `google-youtube3`) | Google non ha un SDK Rust ufficiale. Upload "resumable" da implementare con attenzione. |
| Instagram | Instagram Graph API via `reqwest` | Il video va prima reso raggiungibile da un URL pubblico (es. uno storage), poi pubblicato. |
| Revisione | Nella CLI per l'MVP, poi nell'app Tauri | Anteprima e approvazione degli Shorts. |
| Interfaccia grafica (dopo l'MVP) | `tauri` | Backend Rust che chiama `core`, interfaccia web; app installabile su Windows, Mac e Linux. |
| Release | GitHub Actions (es. `cargo-dist` per la CLI, `tauri-action` per l'app) | Pacchetti versionati per Windows, Mac e Linux. |
| Log ed errori | `tracing`, `anyhow` | |
| In seguito | `chromiumoxide` o `fantoccini` per catturare le pagine con scroll; `ort` (ONNX Runtime) per seguire il volto nel ritaglio verticale | |

**Rust rispetto a Python, onestamente:**
- **A favore:** un solo eseguibile facile da distribuire, veloce, poca memoria, errori presi in compilazione. Come progetto open source da mostrare è più distintivo.
- **Contro:** l'ecosistema per AI e video è più povero. Mancano SDK ufficiali per Claude, YouTube e Instagram, quindi più codice HTTP da scrivere e mantenere. `faster-whisper` e `mediapipe` non esistono in Rust: si usa whisper.cpp, e il tracciamento del volto richiede ONNX. Sviluppo iniziale più lento, soprattutto se si impara Rust strada facendo.
- **Compromesso possibile:** tutto in Rust, ma con ffmpeg e whisper.cpp come strumenti esterni ben isolati, così la parte difficile resta nei programmi collaudati e Rust fa da orchestratore.

## 8. Pubblicazione e approvazione

- Solo API ufficiali: YouTube Data API v3 e Instagram Graph API (serve un account Instagram Business o Creator collegato a una pagina Facebook).
- La quota della YouTube Data API è limitata: un upload consuma molte unità, va verificata prima di automatizzare.
- Ogni pubblicazione richiede un'approvazione registrata in `review.json`. Senza approvazione il passo di pubblicazione si ferma.
- Nei video realizzati con voce clonata o generati con AI, l'uso dell'AI è dichiarato nella descrizione e con l'apposita etichetta di YouTube per i contenuti alterati o sintetici.

## 9. Metriche di successo dopo 3 mesi

Valori da confermare con Alessandro:
- Costanza: almeno l'80% dei giorni feriali con un video pubblicato.
- Tempo manuale per il daily: sotto i 30 minuti.
- Iscritti al canale: obiettivo da fissare (es. 1.000).
- Tempo medio di visione: almeno il 40% della durata del video.
- Almeno un contatto concreto da un'azienda italiana.
- Repository: README chiaro, demo funzionante, prime stelle o contributi esterni.

## 10. Rischi

- **Contenuto ripetitivo:** YouTube penalizza i contenuti prodotti in serie e ripetitivi. Ogni daily deve avere un'opinione vera di Alessandro, non solo una lettura delle notizie.
- **Tempo disponibile:** Alessandro non ha molto tempo per il daily, quindi deve essere in gran parte automatico, con approvazioni rapide da telefono.
- **Diritto d'autore:** la newsletter è lavoro di altri. Si usa solo come spunto: si va alle fonti originali e si commenta. Mostrare a schermo pagine di testate va fatto con brevi estratti e commento (uso di citazione), mai riproducendo articoli interi.
- **Voce clonata e trasparenza:** dichiarare sempre l'uso dell'AI. Usare solo la propria voce, con un servizio che lo consente.
- **Limiti delle API:** quote YouTube, requisiti di account per Instagram, possibili revisioni dell'app.
- **Costi:** chiamate a Claude e servizi di voce: da stimare per video.

## 11. Fasi

1. **Fase 1 — MVP (CLI):** motore `core` più CLI. Video lungo in ingresso, Shorts verticali in uscita, revisione da terminale. Nessuna pubblicazione automatica. Gira sul computer di Alessandro; il codice è pubblico fin dall'inizio.
2. **Fase 2 — Pubblicazione:** upload su YouTube e Instagram dopo approvazione, dalla CLI.
3. **Fase 3 — Daily assistito:** newsletter → 3 notizie → fonti originali → bozza copione.
4. **Fase 4 — Daily senza camera:** voce clonata, cattura pagine con scroll, card e animazioni.
5. **Fase 5 — Prodotto e open source:** app con interfaccia grafica (Tauri) sullo stesso motore, release versionate per Windows, Mac e Linux con guida di installazione, prima release pubblica, articolo su Medium e post su LinkedIn che raccontano il progetto.

## 12. Domande aperte

- Nome definitivo del canale (il progetto si chiama VideoForge).
- Licenza definitiva (proposta: MIT OR Apache-2.0, vedi ADR 0018).
- Quale servizio di voce clonata, con quali condizioni d'uso.
- Come approvare da telefono durante il lavoro (es. una piccola pagina web locale o un bot di messaggi).
- Durata e struttura del video del venerdì.
- Orario esatto di uscita in Italia (mezzogiorno italiano corrisponde alle 8:00 di Brasília: con la newsletter alle 11:00 Brasília il daily uscirebbe nel pomeriggio italiano).
- Hardware: il computer regge Whisper in locale (whisper.cpp, con GPU o solo CPU), o serve una trascrizione in cloud?
- Livello di esperienza con Rust: decide quanto tempo dare alla Fase 1.
