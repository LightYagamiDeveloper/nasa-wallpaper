---
repo: LightYagami28/nasa-wallpaper
tags: [roadmap]
---
# Roadmap

## Obiettivo
Impostare come sfondo del desktop un'immagine NASA, con sorgenti APOD, NASA Image Library e Unsplash.

## Fatto recente
- Versione 2.1.3: sottocomandi `apod`, `nasa_image`, `unsplash`, `license` e `status`; shorthand legacy `-a` e `-n` supportate.
- Recupero APOD dall'endpoint Basic di NASA con data opzionale e modalità a bassa risoluzione; ricerca nella NASA Image Library con parametri codificati e selezione casuale.
- Validazione HTTPS/host prima di impostare lo sfondo, timeout HTTP esplicito, gestione centralizzata degli errori senza `unwrap`/`expect` su dati esterni, test unitari e HTTP con server mock locale.
- Aggiornamento delle dipendenze e PR #12 unita su `master` (piano di manutenzione del 22/12).

## In corso
- PR #20 aperta: pulizia della configurazione SonarCloud.

## Prossimi passi
1. Aggiungere test mock per la paginazione e per la selezione dell'indice in `get_nasa_image`.
2. Documentare il formato di output di `nasa_image` e i criteri di validazione degli anni.
3. Verificare e aggiornare gli hash SHA-256 dei pacchetti AUR alle release correnti, sostituendo gli MD5 storici.
4. Estendere il comando `status` con un controllo di raggiungibilità dell'endpoint APOD, senza inviare dati personali.
5. Major arretrate: valutare Rust edition 2024 e aggiornare le dipendenze alle ultime stabili mantenendo `Cargo.lock` con checksum.

## Problemi noti
- `cargo fmt` non pulito: 6 differenze al piano di manutenzione del 22/12.
- Gli hash dei pacchetti AUR sono in parte MD5 storici.

## Blocchi
- Ambiente desktop per provare davvero il cambio di sfondo: NON VERIFICATO in questa roadmap.
- Chiave API NASA (o uso dell'endpoint demo) per le prove reali.

## Obiettivi
- Zero errori e zero warning in `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` e `cargo test`.
- Dipendenze alle ultime versioni stabili, con `Cargo.lock` e checksum, migrando le API quando richiesto.
- Tutte le GitHub Action pinnate a SHA-256 e aggiornate con Dependabot.
- Copertura test ampliata ai percorsi di errore della ricerca immagini.
