# Decisioni architetturali (ADR)

Formato: Stato, Contesto, Decisione, Conseguenze. "Accettata" indica una decisione presa da Alessandro; "Proposta" una scelta tecnica da confermare.

| ADR | Decisione | Stato |
|---|---|---|
| [0001](0001-registrare-le-decisioni.md) | Registrare le decisioni architetturali con le ADR | Accettata |
| [0002](0002-rust-al-posto-di-python.md) | Rust al posto di Python | Accettata |
| [0003](0003-motore-condiviso-cli-e-interfaccia.md) | Un motore condiviso, prima la CLI, poi l'interfaccia Tauri | Accettata |
| [0004](0004-trascrizione-locale-whisper-rs.md) | Trascrizione locale con whisper-rs | Proposta |
| [0005](0005-ffmpeg-come-processo-esterno.md) | ffmpeg come processo esterno | Proposta |
| [0006](0006-client-http-diretti.md) | Client HTTP diretti per Claude, YouTube e Instagram | Proposta |
| [0007](0007-approvazione-prima-di-pubblicare.md) | Approvazione umana obbligatoria prima di ogni pubblicazione | Accettata |
| [0008](0008-elaborazione-locale-e-file-intermedi.md) | Elaborazione locale con file intermedi su disco | Proposta |
| [0009](0009-solo-api-ufficiali.md) | Pubblicazione solo tramite API ufficiali | Accettata |
| [0010](0010-release-con-github-actions.md) | Release con GitHub Actions, dipendenze scaricate al primo avvio | Proposta |
| [0011](0011-notizie-dalle-fonti-originali.md) | Notizie dalle fonti originali, non dalla newsletter | Accettata |
| [0012](0012-dichiarare-uso-ai.md) | Dichiarare sempre l'uso dell'AI | Accettata |
| [0013](0013-segreti-fuori-dal-repository.md) | Segreti solo in variabili d'ambiente e portachiavi | Proposta |
| [0014](0014-formati-json-versionati.md) | File intermedi JSON con versione dello schema | Proposta |
| [0015](0015-repository-pubblico-fin-dall-inizio.md) | Repository pubblico fin dall'inizio | Accettata |
| [0016](0016-gitflow-e-protezione-delle-branch.md) | Gitflow e protezione di main e develop | Accettata, in parte sostituita da 0019 |
| [0017](0017-sicurezza-open-source-solo-servizi-gratuiti.md) | Sicurezza per un progetto open source, solo con servizi gratuiti | Accettata |
| [0018](0018-licenza-mit-o-apache.md) | Licenza MIT OR Apache-2.0 | Accettata |
| [0019](0019-main-solo-da-develop.md) | In main si arriva solo da develop | Accettata |
