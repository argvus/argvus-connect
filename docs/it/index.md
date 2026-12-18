---
title: ARGVUS Connect
description: Google Drive sul desktop Linux, montato come cartella tramite FUSE, con accesso in lettura e scrittura.
---

# ARGVUS Connect

ARGVUS Connect mostra il tuo Google Drive come una cartella sul desktop Linux. La cartella viene montata con FUSE3 e accetta modifiche: puoi aprire e copiare file, copiarne di nuovi, modificare e sovrascrivere file, creare cartelle, rinominare e spostare file e cartelle, ed eliminarli. Le modifiche vanno direttamente su Google Drive. L’eliminazione invia l’elemento nel cestino di Google Drive. Non c’è una copia offline né una sincronizzazione bidirezionale: le modifiche fatte altrove compaiono nella cartella dopo il controllo periodico.

ARGVUS Connect è un progetto indipendente e facoltativo. Non richiede il desktop ARGVUS, ma funziona con esso: quando `argvus` è installato, `argvus connect` lo avvia e segue il tema e la lingua di ARGVUS.

```bash
argvus-connect                  # the interface chosen in ARGVUS, or the window
argvus-connect --gui            # window
argvus-connect --tui            # terminal interface
argvus-connect status
argvus connect status           # same command through the ARGVUS CLI
```

## Limitazioni

- Google Foto non è supportato. Dal 31 marzo 2025, l’API Google Photos Library dà accesso solo ai contenuti creati dall’applicazione stessa, quindi non è possibile montare un’intera libreria di foto.
- Documenti, Fogli e Presentazioni Google compaiono come file di collegamento che si aprono nel browser (vedi la sezione sulla cartella più sotto). Possono essere rinominati, spostati ed eliminati nel cestino, ma il loro contenuto non può essere modificato attraverso la cartella.
- Un programma che riscrive byte già inviati a Google Drive, in un file di oltre 8 MiB scritto in sequenza, riceve un errore di I/O.
- `fsync` non forza il caricamento. Il caricamento avviene quando il programma chiude il file.
- Le modifiche di permessi e proprietario (`chmod`, `chown`) hanno successo ma vengono ignorate, perché Google Drive non le conserva.
- Se la cartella viene smontata mentre un file è ancora in scrittura, si perdono le ultime modifiche di quel file.
- Non c’è accesso offline alle modifiche né sincronizzazione bidirezionale.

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
4. Vai su **Data Access** > **Add or remove scopes**, aggiungi `https://www.googleapis.com/auth/drive` (compare come Google Drive API, `.../auth/drive`), poi scegli **Update** e **Save**. È un ambito con restrizioni. Dà ad ARGVUS Connect accesso in lettura e scrittura ai file del tuo Google Drive. Se nell’elenco c’è già `https://www.googleapis.com/auth/drive.readonly`, puoi lasciarlo; l’ambito completo è quello che consente le modifiche.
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

Gli account che hanno effettuato l’accesso prima del supporto alla scrittura hanno solo l’accesso in lettura. La cartella resta in sola lettura e la riga **Accesso** mostra **Sola lettura** con una seconda riga «Accedi di nuovo e consenti di modificare i tuoi file» (`argvus-connect status` stampa quella riga sotto il valore). La finestra e l’interfaccia terminale offrono di nuovo **Accedi**. Aggiungi l’ambito `https://www.googleapis.com/auth/drive` in **Data Access** (passo 4 sopra), quindi accedi di nuovo per abilitare la scrittura.

Accedere di nuovo con lo **stesso** account (ad esempio per consentire le modifiche) mantiene l’elenco dei file e la cache. La cartella viene rimontata con il nuovo permesso se era montata in precedenza o se `mount.automount` è attivo, che è l’impostazione predefinita. Accedere con un **altro** account sostituisce tutto.

## La cartella

- Il punto di montaggio predefinito è `~/Google Drive`. Imposta `mount.path` nella configurazione per usare un altro percorso assoluto. La cartella viene creata se non esiste. Una directory non vuota viene rifiutata, perché i file al suo interno resterebbero nascosti.
- Documenti, Fogli, Presentazioni e altri file nativi di Google compaiono come file di collegamento `.desktop`, per esempio `Piano.desktop`. Aprendone uno, il documento si apre nel browser. I file nativi senza collegamento web e i file nel cestino non vengono mostrati.
- Una `/` nel nome di un file viene mostrata come `／` (barra a larghezza piena). Quando due voci della stessa cartella hanno lo stesso nome, la seconda riceve un numero: `rapporto (2).pdf`, oppure `Foto (2)` per una cartella o per un nome senza estensione. I numeri restano uguali dopo i riavvii.
- Le modifiche su Google Drive vengono controllate ogni 60 secondi per impostazione predefinita. **Cerca modifiche** nella finestra o nell’interfaccia terminale, oppure `argvus-connect sync`, controlla subito.

### Scrivere nella cartella

- Puoi creare cartelle, copiare nuovi file nella cartella, sovrascrivere o modificare file esistenti, rinominare e spostare file e cartelle (anche tra cartelle diverse), ed eliminare file e cartelle vuote.
- L’eliminazione invia l’elemento nel **cestino di Google Drive**, da cui può essere recuperato. Rinominare un file sopra un file esistente sposta il file sostituito nel cestino.
- Una cartella che non è vuota non può essere rimossa. Il programma riceve `Directory not empty`; svuota prima la cartella.
- I caricamenti non vengono conservati come copia locale. Un file scritto dall’inizio alla fine (per esempio con `cp`, `rsync` o un gestore di file) viene inviato a Google Drive in parti da 8 MiB mentre viene scritto, usando solo la memoria; i file fino a 8 MiB restano in memoria fino alla chiusura. Solo quando un programma scrive fuori ordine o modifica sul posto un file esistente, il contenuto viene conservato in un file temporaneo anonimo, in `~/.cache/argvus/connect/uploads`, finché il caricamento non termina. Il file non ha un nome ed è rimosso automaticamente, anche dopo un arresto anomalo.
- Il caricamento è completato quando il programma chiude il file. Gli errori vengono segnalati al programma alla chiusura: uno spazio di Google Drive pieno dà `No space left on device`, e un permesso perso dà `Permission denied`.
- Lo spazio libero mostrato da `df` e dai gestori di file è la quota di archiviazione di Google Drive.
- Se Google Drive rifiuta una modifica, lo stato mostra il problema «Una modifica nella cartella non ha raggiunto Google Drive: …», con il motivo.

## Interfacce

| Comando | Risultato |
|---|---|
| `argvus-connect` | Apre l’interfaccia scelta in ARGVUS (vedi la sezione seguente). Senza quella scelta apre la finestra GTK quando è disponibile uno schermo, altrimenti l’interfaccia terminale. |
| `argvus-connect --gui` | Apre la finestra GTK. La finestra si apre a `1380 × 840`, la dimensione del Centro di Controllo di ARGVUS; in ARGVUS è flottante e centrata sullo schermo. |
| `argvus-connect --tui` | Apre l’interfaccia terminale. Se avviata fuori da un terminale, ne apre uno tramite `argvus tui-terminal` quando ARGVUS è installato. |
| `argvus-connect status [--json]` | Mostra account, montaggio, accesso, aggiornamenti e cache. `--json` stampa lo stato in JSON. |
| `argvus-connect configure` | Imposta il client Google (`--client-id` con `--client-secret`, oppure `--credentials-file`). |
| `argvus-connect login` | Accede a Google Drive e attende il risultato. |
| `argvus-connect logout` | Esce dall’account. |
| `argvus-connect mount`, `unmount` | Monta o smonta la cartella. |
| `argvus-connect sync` | Controlla subito se ci sono modifiche su Google Drive. |
| `argvus-connect clear-cache` | Rimuove i blocchi di file scaricati. |

`--gui` e `--tui` non possono essere usati insieme. Gli stessi comandi sono disponibili come `argvus connect`, con gli stessi argomenti, per esempio `argvus connect --tui` o `argvus connect sync`.

Una sola finestra di ARGVUS Connect è in esecuzione alla volta. `argvus-connect --gui` porta in primo piano la finestra già aperta invece di aprirne un’altra: su Hyprland la finestra viene messa a fuoco e Hyprland passa al proprio workspace. Fuori da Hyprland, un secondo avvio passa il controllo alla finestra in esecuzione. `--tui` avviato fuori da un terminale, per esempio da un menu o da una scorciatoia da tastiera, mette a fuoco la finestra del terminale di ARGVUS Connect già aperta; se non c’è, ne apre una nuova, e un file di blocco `argvus-connect-tui.lock` in `$XDG_RUNTIME_DIR` impedisce che due avvii ravvicinati aprano due finestre. Fuori da Hyprland una finestra di terminale aperta non viene rilevata, quindi un avvio successivo ne apre un’altra. `--tui` avviato in un terminale viene eseguito in quel terminale e non viene controllato.

La finestra e l’interfaccia terminale mostrano lo stesso stato e offrono le stesse azioni. Lo stato comprende una riga **Accesso** con il valore «Lettura e scrittura» o «Sola lettura». Un accesso in sola lettura che richiede un nuovo accesso mostra «Sola lettura» con la seconda riga «Accedi di nuovo e consenti di modificare i tuoi file».

### Scegliere l’interfaccia

Senza `--gui` o `--tui`, `argvus-connect` (e `argvus connect`) apre l’interfaccia scelta in ARGVUS Control Center > Appearance > Application Style > Application Interfaces > ARGVUS Connect. La scelta è salvata come `gui` o `tui` in `/appearance/application_interfaces/connect`, e il valore predefinito è la finestra. In modalità finestra mobile di ARGVUS la finestra si apre sempre, perché quella modalità non consente applicazioni da terminale. Senza schermo si apre l’interfaccia terminale. Senza ARGVUS installato, la finestra si apre se c’è uno schermo. `--gui` e `--tui` hanno sempre la precedenza sulla scelta.

### Layout

La finestra e l’interfaccia terminale usano lo stesso layout:

Sotto l’intestazione, un titolo riassume lo stato.
A sinistra, la sezione **Connessione** (Account, Cartella, Accesso) e la sezione **Attività e cache** (Aggiornamenti, e Cache con una barra di utilizzo).
A destra, la sezione **Azioni**, una griglia di schede. La prima azione occupa tutta la larghezza, le altre sono mostrate due per riga.
Sotto, la sezione **Configurazione** (Avvia con la sessione, Configura client Google) e **Esci** da solo, in rosso.

I quattro tasti freccia si spostano tra le schede; l’interfaccia terminale accetta anche `h`, `j`, `k` e `l`. Invio esegue la scheda scelta, F5 aggiorna ed Esc chiude. I terminali stretti mostrano lo stato sopra le azioni. I terminali bassi nascondono le descrizioni delle schede e scorrono per mantenere visibile la scheda scelta.

## Avvio con la sessione

La finestra e l’interfaccia terminale offrono **Avvia con la sessione**, che attiva l’unità utente systemd `argvus-connect.service`. Con l’unità attiva, la cartella viene montata all’accesso. **Non avviare con la sessione** disattiva l’unità. Senza di essa, il servizio in background si avvia quando un’interfaccia o un comando ne ha bisogno.

## Uscita, smontaggio e cache

- **Esci** smonta la cartella, rimuove l’accesso salvato dal portachiavi e svuota la cache e lo snapshot dell’indice. ARGVUS Connect non chiede a Google di revocare l’autorizzazione.
- **Smonta** rimuove la cartella dal gestore dei file. I file restano su Google Drive. Se un file della cartella è aperto, la cartella viene staccata subito e il file aperto continua a essere letto fino alla sua chiusura. Se la cartella è ancora al suo posto, lo smontaggio segnala che ci sono file aperti: chiudili e smonta di nuovo. Un file ancora in scrittura perde le ultime modifiche allo smontaggio.
- **Svuota cache** elimina le copie scaricate. Vengono riscaricate quando vengono aperte.

La cache e lo snapshot dell’indice sono in `$XDG_CACHE_HOME/argvus/connect` (predefinito `~/.cache/argvus/connect`). La cache conserva fino a `cache.limit_mib` MiB di blocchi di file. I caricamenti in corso che richiedono un file temporaneo sono conservati nella sottocartella `uploads` della stessa directory.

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
read_only = false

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
| `mount.read_only` | `false` | `true` mantiene la cartella di sola lettura, anche se l’account ha il permesso di scrittura. |
| `cache.limit_mib` | `2048` | Spazio su disco per i blocchi di file scaricati, in MiB. Il minimo è 64. |
| `sync.poll_interval_seconds` | `60` | Secondi tra due controlli delle modifiche remote. Il minimo è 15. |

Il token di aggiornamento non è in questo file. È conservato nel portachiavi Secret Service, per esempio GNOME Keyring.

## Risoluzione dei problemi

- **"ARGVUS Connect has not completed the Google verification process. The app is currently being tested, and can only be accessed by developer-approved testers."** (Error 403: access_denied). L’account Google scelto nel browser non è un utente di prova. Aggiungilo in **Audience** > **Test users**, oppure pubblica l’app, poi esegui di nuovo `argvus-connect login`.
- **Disconnessione ogni settimana.** L’app è nello stato **Testing** (test), e Google fa scadere l’accesso dopo 7 giorni. Accedi di nuovo con `argvus-connect login`, oppure pubblica l’app (**Audience** > **Publish app**).
- **Avviso «Google hasn't verified this app».** Previsto per un’app creata da te, anche in produzione. Scegli **Advanced**, poi prosegui per uso personale.
- **La scrittura fallisce con «Read-only file system».** L’account è stato connesso solo con permesso di lettura, oppure `mount.read_only` vale `true`. Accedi di nuovo con `argvus-connect login` e consenti la modifica dei tuoi file, oppure imposta `read_only = false` nella sezione `[mount]`. `argvus-connect status` mostra la riga Accesso.
- **La cartella è vuota in tutti i programmi** (Nautilus, yazi, superfile, `ls`). Il servizio non è montato. Di solito non è configurato (lo stato dice «Nessun client Google configurato», oppure manca `~/.config/argvus/connect/config.toml`) oppure non hai effettuato l’accesso. Esegui `argvus-connect status`. Configura il client con `argvus-connect configure --credentials-file <file>`, poi esegui `argvus-connect login`. I gestori di file da terminale come yazi e superfile lavorano con la cartella come con qualsiasi altra directory.
- **«No space left on device» durante copia o salvataggio.** Lo spazio di Google Drive è esaurito. Libera spazio in Google Drive o svuota il cestino, poi copia di nuovo il file.
- **«Permission denied» durante la scrittura.** L’accesso non consente più le modifiche. Esegui di nuovo `argvus-connect login`.
- **Google mostra una casella per ogni permesso durante l’accesso.** Seleziona il permesso che consente ad ARGVUS Connect di vedere, modificare, creare ed eliminare i tuoi file di Google Drive. Altrimenti **Accesso** resta su **Sola lettura**. Esegui di nuovo `argvus-connect login` dopo averla selezionata.
- **«A change in the folder did not reach Google Drive: …» (una modifica nella cartella non ha raggiunto Google Drive).** Google Drive ha rifiutato una modifica fatta nella cartella. Il messaggio indica il motivo. Correggilo e ripeti la modifica.
- **«Directory not empty» durante la rimozione di una cartella.** Solo le cartelle vuote possono essere rimosse. Rimuovi prima i file che contiene.
- **«Files … are still open» (ci sono ancora file aperti), o «Device or resource busy» durante lo smontaggio.** Un programma sta usando un file della cartella. Chiudilo e smonta di nuovo.
- **«is not empty» durante il montaggio.** Il punto di montaggio contiene già dei file. Sposta o svuota quella cartella, oppure imposta `mount.path` su un’altra directory.
- **«Google Drive cannot be reached» (Google Drive non raggiungibile).** Controlla la connessione di rete, poi esegui `argvus-connect sync`.
- **«The cache cannot be used» (la cache non può essere usata).** Esegui `argvus-connect clear-cache`. Se il problema persiste, controlla lo spazio libero in `$XDG_CACHE_HOME/argvus/connect`.
- **Log del servizio.** Esegui `journalctl --user -u argvus-connect.service`.
