# Sicurezza / Security

## Versioni supportate

Il progetto è in fase di progettazione e non ha ancora release. Dalla prima release riceverà correzioni di sicurezza solo l'ultima versione pubblicata.

## Come segnalare una vulnerabilità

**Non aprire una issue pubblica.** Usa la segnalazione privata di GitHub: scheda **Security** del repository → **Report a vulnerability**. Solo i maintainer vedono la segnalazione.

Includi, se puoi:
- la versione o il commit interessato;
- i passi per riprodurre il problema;
- l'impatto che ti aspetti (es. esposizione di chiavi API, esecuzione di comandi, pubblicazione non approvata).

Cosa succede dopo:
- conferma di ricezione entro 7 giorni;
- valutazione e piano di correzione entro 30 giorni;
- correzione pubblicata con un advisory GitHub, con il tuo nome nei ringraziamenti se lo desideri.

## Cosa interessa di più

- Chiavi API o token OAuth (Claude, YouTube, Instagram) che finiscono su disco in chiaro, nei log o nel repository.
- Qualsiasi modo di pubblicare un contenuto senza approvazione esplicita (vedi `docs/adr/0007-approvazione-prima-di-pubblicare.md`).
- Iniezione di argomenti nei comandi `ffmpeg` costruiti dal programma.
- Download al primo avvio (ffmpeg, modelli Whisper) senza verifica dell'hash.

---

## English

Please **do not open a public issue** for security problems. Use GitHub's private vulnerability reporting: **Security** tab → **Report a vulnerability**. We aim to acknowledge reports within 7 days and to agree on a fix plan within 30 days. Fixes are published as GitHub Security Advisories.
