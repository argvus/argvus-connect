---
title: ARGVUS Connect
description: Google Drive sul desktop Linux, montato come cartella di sola lettura tramite FUSE.
---

# ARGVUS Connect

ARGVUS Connect mostra il tuo Google Drive come una cartella sul desktop Linux. La cartella viene montata con FUSE3 ed è di sola lettura: puoi aprire, leggere e copiare file, ma scrivere al suo interno fallisce con `Read-only file system`. Il caricamento di file e la sincronizzazione bidirezionale non fanno parte di questa versione.

ARGVUS Connect è un progetto indipendente e facoltativo. Non richiede il desktop ARGVUS, ma funziona con esso: quando `argvus` è installato, `argvus connect` lo avvia e segue il tema e la lingua di ARGVUS.

```bash
argvus-connect                  # window (or the terminal interface without a display)
argvus-connect --tui            # terminal interface
argvus-connect status
argvus connect status           # same command through the ARGVUS CLI
```

## Limitazioni

- La cartella è di sola lettura. Caricamenti, modifiche, eliminazioni e nuove cartelle non sono supportati.
- Google Foto non è supportato. Dal 31 marzo 2025, l’API Google Photos Library dà accesso solo ai contenuti creati dall’applicazione stessa, quindi non è possibile montare un’intera libreria di foto.
- Documenti, Fogli e Presentazioni Google compaiono come file di collegamento che si aprono nel browser (vedi la sezione sulla cartella più sotto).

## Pacchetti

| Pacchetto | Obbligatorio | Fornisce |
|---|---|---|
| `argvus-connect` | Sì | Il comando `argvus-connect`, la finestra, l’interfaccia terminale, il servizio in background e la voce del desktop. Dipende da `dbus`, `fuse3`, `gtk4`, `glib2`, `hicolor-icon-theme`, `xdg-utils`, `gcc-libs` e `glibc`. Non richiede il desktop ARGVUS. |
| `argvus` | Facoltativo | Il comando `argvus connect`, e il tema e la lingua di ARGVUS. |
| `gnome-keyring` | Facoltativo, consigliato | Conserva l’accesso a Google. Funziona qualsiasi fornitore Secret Service. |

```bash
sudo pacman -S argvus-connect
```

Quando `argvus-connect` non è installato, `argvus connect` si interrompe e mostra il comando di installazione.

## Configurare il client Google

ARGVUS Connect non include un client Google. Ogni utente crea un client OAuth nel proprio progetto Google Cloud, in **Google Auth Platform**. Le modifiche in Google Auth Platform possono richiedere alcuni minuti per essere applicate.

1. Apri la [console di Google Cloud](https://console.cloud.google.com/) e crea un progetto, oppure seleziona un progetto esistente nel selettore dei progetti in alto nella pagina.
2. Attiva la Google Drive API: vai su **APIs & Services** > **Library**, cerca **Google Drive API** e scegli **Enable**.
3. Apri **Google Auth Platform**. Se il progetto non ha ancora una configurazione, scegli **Get started** e compila:
   - **App information**: un nome per l’app (per esempio «ARGVUS Connect») e la tua email di supporto;
   - **Audience**: **External**;
   - **Contact information**: la tua email.

   Accetta la politica sui dati utente e scegli **Create**.
4. Vai su **Data Access** > **Add or remove scopes**, aggiungi `https://www.googleapis.com/auth/drive.readonly` (compare come Google Drive API, `.../auth/drive.readonly`), poi scegli **Update** e **Save**. È un ambito con restrizioni: ARGVUS Connect legge solo i file.
5. Scegli in **Audience** come pubblicare l’app. Due opzioni:
   - **Testing** (predefinita): in **Test users** scegli **Add users** e aggiungi l’account Google esatto con cui accederai. Possono accedere solo gli account elencati. Google fa scadere l’accesso delle app in Testing dopo 7 giorni, quindi dovrai accedere di nuovo ogni settimana.
   - **In production**: scegli **Publish app**. Non servono utenti di prova e l’accesso non scade ogni settimana. Poiché Google non ha verificato l’app, il browser mostra «Google hasn't verified this app»: scegli **Advanced**, vai all’app e consenti l’accesso. La verifica non è necessaria per uso personale.
6. Vai su **Clients** > **Create client**, imposta **Application type** su **Desktop app**, inserisci un nome qualsiasi e scegli **Create**. Scarica il file JSON del client, con il pulsante di download nella finestra o più tardi dall’elenco dei client.
7. Fornisci il client ad ARGVUS Connect in uno di questi modi:

```bash
argvus-connect configure --credentials-file ~/Downloads/client_secret_….json
argvus-connect configure --client-id YOUR_CLIENT_ID --client-secret YOUR_CLIENT_SECRET
```

Nella finestra, usa **Configura client Google** e poi **Importa file del client**, oppure incolla l’ID e il segreto del client. Cambiare client ti disconnette, perché un accesso appartiene al client che lo ha emesso. Poi accedi con `argvus-connect login`, come descritto nella sezione successiva.

## Accedere e montare

```bash
argvus-connect login
```

Il comando mostra l’indirizzo di accesso e lo apre nel browser quando è disponibile uno schermo. L’accesso termina su una pagina servita su `127.0.0.1`. Il comando attende il risultato. Un accesso non completato si interrompe da solo dopo cinque minuti.

Dopo un accesso riuscito, Google Drive viene montato in `~/Google Drive` se `mount.automount` è attivo, che è il valore predefinito. Puoi anche montare e smontare manualmente:

```bash
argvus-connect mount
argvus-connect unmount
```

## La cartella

- Il punto di montaggio predefinito è `~/Google Drive`. Imposta `mount.path` nella configurazione per usare un altro percorso assoluto. La cartella viene creata se non esiste. Una directory non vuota viene rifiutata, perché i file al suo interno resterebbero nascosti.
- Scrivere nella cartella fallisce con `Read-only file system`.
- Documenti, Fogli, Presentazioni e altri file nativi di Google compaiono come file di collegamento `.desktop`, per esempio `Piano.desktop`. Aprendone uno, il documento si apre nel browser. I file nativi senza collegamento web e i file nel cestino non vengono mostrati.
- Una `/` nel nome di un file viene mostrata come `／` (barra a larghezza piena). Quando due voci della stessa cartella hanno lo stesso nome, la seconda riceve un numero: `rapporto (2).pdf`, oppure `Foto (2)` per una cartella o per un nome senza estensione. I numeri restano uguali dopo i riavvii.
- Le modifiche su Google Drive vengono controllate ogni 60 secondi per impostazione predefinita. **Cerca modifiche** nella finestra o nell’interfaccia terminale, oppure `argvus-connect sync`, controlla subito.

## Interfacce

| Comando | Risultato |
|---|---|
| `argvus-connect` | Apre la finestra GTK quando è disponibile uno schermo. Altrimenti apre l’interfaccia terminale. |
| `argvus-connect --gui` | Apre la finestra GTK. La finestra si apre a `1380 × 840`, la dimensione del Centro di Controllo di ARGVUS; in ARGVUS è flottante e centrata sullo schermo. |
| `argvus-connect --tui` | Apre l’interfaccia terminale. Se avviata fuori da un terminale, ne apre uno tramite `argvus tui-terminal` quando ARGVUS è installato. |
| `argvus-connect status [--json]` | Mostra account, montaggio, aggiornamenti e cache. `--json` stampa lo stato in JSON. |
| `argvus-connect configure` | Imposta il client Google (`--client-id` con `--client-secret`, oppure `--credentials-file`). |
| `argvus-connect login` | Accede a Google Drive e attende il risultato. |
| `argvus-connect logout` | Esce dall’account. |
| `argvus-connect mount`, `unmount` | Monta o smonta la cartella. |
| `argvus-connect sync` | Controlla subito se ci sono modifiche su Google Drive. |
| `argvus-connect clear-cache` | Rimuove i blocchi di file scaricati. |

`--gui` e `--tui` non possono essere usati insieme. Gli stessi comandi sono disponibili come `argvus connect`, con gli stessi argomenti, per esempio `argvus connect --tui` o `argvus connect sync`.

La finestra e l’interfaccia terminale mostrano lo stesso stato e offrono le stesse azioni.

## Avvio con la sessione

La finestra e l’interfaccia terminale offrono **Avvia con la sessione**, che attiva l’unità utente systemd `argvus-connect.service`. Con l’unità attiva, la cartella viene montata all’accesso. **Non avviare con la sessione** disattiva l’unità. Senza di essa, il servizio in background si avvia quando un’interfaccia o un comando ne ha bisogno.

## Uscita, smontaggio e cache

- **Esci** smonta la cartella, rimuove l’accesso salvato dal portachiavi e svuota la cache e lo snapshot dell’indice. ARGVUS Connect non chiede a Google di revocare l’autorizzazione.
- **Smonta** rimuove la cartella dal gestore dei file. I file restano su Google Drive. Se un file della cartella è aperto, la cartella viene staccata subito e il file aperto continua a essere letto fino alla sua chiusura. Se la cartella è ancora al suo posto, lo smontaggio segnala che ci sono file aperti: chiudili e smonta di nuovo.
- **Svuota cache** elimina le copie scaricate. Vengono riscaricate quando vengono aperte.

La cache e lo snapshot dell’indice sono in `$XDG_CACHE_HOME/argvus/connect` (predefinito `~/.cache/argvus/connect`). La cache conserva fino a `cache.limit_mib` MiB di blocchi di file.

## Configurazione

Il file di configurazione è `$XDG_CONFIG_HOME/argvus/connect/config.toml` (predefinito `~/.config/argvus/connect/config.toml`). È privato (modalità 0600) perché contiene il tuo client OAuth. Lo scrive il servizio in background; la finestra, l’interfaccia terminale e la riga di comando cambiano la configurazione tramite il servizio.

```toml
version = 1

[google]
client_id = "YOUR_CLIENT_ID.apps.googleusercontent.com"
client_secret = "YOUR_CLIENT_SECRET"

[mount]
# path = "/home/you/Google Drive"   # empty: ~/Google Drive
automount = true

[cache]
limit_mib = 2048

[sync]
poll_interval_seconds = 60
```

| Chiave | Predefinito | Significato |
|---|---|---|
| `google.client_id`, `google.client_secret` | vuoto | Il tuo client OAuth (App desktop). |
| `mount.path` | `~/Google Drive` | Punto di montaggio. Deve essere un percorso assoluto. |
| `mount.automount` | `true` | Monta il drive quando il servizio parte con un account connesso. |
| `cache.limit_mib` | `2048` | Spazio su disco per i blocchi di file scaricati, in MiB. Il minimo è 64. |
| `sync.poll_interval_seconds` | `60` | Secondi tra due controlli delle modifiche remote. Il minimo è 15. |

Il token di aggiornamento non è in questo file. È conservato nel portachiavi Secret Service, per esempio GNOME Keyring.

## Risoluzione dei problemi

- **"ARGVUS Connect has not completed the Google verification process. The app is currently being tested, and can only be accessed by developer-approved testers."** (Error 403: access_denied). L’account Google scelto nel browser non è un utente di prova. Aggiungilo in **Audience** > **Test users**, oppure pubblica l’app, poi esegui di nuovo `argvus-connect login`.
- **Disconnessione ogni settimana.** L’app è nello stato **Testing** (test), e Google fa scadere l’accesso dopo 7 giorni. Accedi di nuovo con `argvus-connect login`, oppure pubblica l’app (**Audience** > **Publish app**).
- **Avviso «Google hasn't verified this app».** Previsto per un’app creata da te, anche in produzione. Scegli **Advanced**, poi prosegui per uso personale.
- **«No keyring service is running» (nessun servizio portachiavi in esecuzione).** Installa e avvia `gnome-keyring` o un altro fornitore Secret Service, poi accedi di nuovo. Se il portachiavi è bloccato («Il portachiavi è bloccato»), sbloccalo e riprova.
- **«Files … are still open» (ci sono ancora file aperti), o «Device or resource busy» durante lo smontaggio.** Un programma sta usando un file della cartella. Chiudilo e smonta di nuovo.
- **«is not empty» durante il montaggio.** Il punto di montaggio contiene già dei file. Sposta o svuota quella cartella, oppure imposta `mount.path` su un’altra directory.
- **«Google Drive cannot be reached» (Google Drive non raggiungibile).** Controlla la connessione di rete, poi esegui `argvus-connect sync`.
- **«The cache cannot be used» (la cache non può essere usata).** Esegui `argvus-connect clear-cache`. Se il problema persiste, controlla lo spazio libero in `$XDG_CACHE_HOME/argvus/connect`.
- **Log del servizio.** Esegui `journalctl --user -u argvus-connect.service`.
