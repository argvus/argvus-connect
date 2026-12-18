---
title: ARGVUS Connect
description: Google Drive auf dem Linux-Desktop, eingehängt als Ordner über FUSE, mit Lese- und Schreibzugriff.
---

# ARGVUS Connect

ARGVUS Connect zeigt dein Google Drive als Ordner auf dem Linux-Desktop an. Der Ordner wird mit FUSE3 eingehängt und nimmt Änderungen an: Du kannst Dateien daraus öffnen und kopieren, neue Dateien hineinkopieren, Dateien bearbeiten und überschreiben, Ordner anlegen, Dateien und Ordner umbenennen und verschieben sowie sie löschen. Änderungen gehen direkt an Google Drive. Gelöschte Elemente landen im Google-Drive-Papierkorb. Es gibt keine Offline-Kopie und keine Synchronisation in beide Richtungen: Änderungen, die anderswo vorgenommen werden, erscheinen nach der periodischen Prüfung im Ordner.

ARGVUS Connect ist ein eigenständiges, optionales Projekt. Es braucht den ARGVUS-Desktop nicht, arbeitet aber mit ihm zusammen: Wenn `argvus` installiert ist, startet `argvus connect` ARGVUS Connect, und es übernimmt das ARGVUS-Design und die Sprache.

```bash
argvus-connect                  # the interface chosen in ARGVUS, or the window
argvus-connect --gui            # window
argvus-connect --tui            # terminal interface
argvus-connect status
argvus connect status           # same command through the ARGVUS CLI
```

## Einschränkungen

- Google Fotos wird nicht unterstützt. Seit dem 31. März 2025 gewährt die Google-Photos-Library-API nur Zugriff auf Medien, die die App selbst erstellt hat. Eine ganze Fotomediathek kann daher nicht eingehängt werden.
- Google Docs, Sheets und Slides erscheinen als Verknüpfungsdateien, die das Dokument im Browser öffnen (siehe den Abschnitt zum Ordner weiter unten). Sie können umbenannt, verschoben und in den Papierkorb gelegt werden, ihr Inhalt lässt sich über den Ordner aber nicht bearbeiten.
- Ein Programm, das bereits an Google Drive gesendete Bytes in einer sequenziell geschriebenen Datei größer als 8 MiB zurückschreibt, erhält einen I/O-Fehler.
- `fsync` erzwingt kein Hochladen. Das Hochladen erfolgt, wenn das Programm die Datei schließt.
- Änderungen der Berechtigungen und des Besitzers (`chmod`, `chown`) gelingen, werden aber ignoriert, weil Google Drive sie nicht speichert.
- Wird der Ordner ausgehängt, während eine Datei noch geschrieben wird, gehen die letzten Änderungen dieser Datei verloren.
- Es gibt keinen Offline-Zugriff auf Änderungen und keine Synchronisation in beide Richtungen.

## Pakete

| Paket | Erforderlich | Stellt bereit |
|---|---|---|
| `argvus-connect` | Ja | Den Befehl `argvus-connect`, das Fenster, die Terminal-Oberfläche, den Hintergrunddienst und den Desktop-Eintrag. Hängt ab von `dbus`, `fuse3`, `gtk4`, `glib2`, `hicolor-icon-theme`, `xdg-utils`, `gcc-libs` und `glibc`. Braucht den ARGVUS-Desktop nicht. |
| `argvus` | Optional | Den Befehl `argvus connect` sowie das ARGVUS-Design und die Sprache. |
| `gnome-keyring` | Optional, empfohlen | Speichert die Google-Anmeldung. Jeder Secret-Service-Anbieter funktioniert. |

```bash
sudo pacman -S argvus-connect
```

Ist `argvus-connect` nicht installiert, beendet sich `argvus connect` und zeigt den Installationsbefehl an.

## Google-Client einrichten

ARGVUS Connect enthält keinen Google-Client. Jeder Benutzer legt einen OAuth-Client in einem eigenen Google-Cloud-Projekt an, unter **Google Auth Platform**. Änderungen in Google Auth Platform können einige Minuten brauchen, bis sie wirksam werden.

1. Öffne die [Google-Cloud-Konsole](https://console.cloud.google.com/) und erstelle ein Projekt oder wähle oben im Projektauswahl-Menü ein vorhandenes Projekt aus.
2. Aktiviere die Google Drive API: Gehe zu **APIs & Services** > **Library**, suche nach **Google Drive API** und wähle **Enable**.
3. Öffne **Google Auth Platform**. Hat das Projekt noch keine Konfiguration, wähle **Get started** und fülle aus:
   - **App information**: ein App-Name (zum Beispiel „ARGVUS Connect“) und deine Support-E-Mail-Adresse;
   - **Audience**: **External**;
   - **Contact information**: deine E-Mail-Adresse.

   Akzeptiere die Richtlinie zu Nutzerdaten und wähle **Create**.
4. Gehe zu **Data Access** > **Add or remove scopes**, füge `https://www.googleapis.com/auth/drive` hinzu (es wird als Google Drive API, `.../auth/drive` aufgeführt) und wähle danach **Update** und **Save**. Dies ist ein eingeschränkter Bereich. Er gibt ARGVUS Connect Lese- und Schreibzugriff auf die Dateien in deinem Google Drive. Steht in der Liste bereits `https://www.googleapis.com/auth/drive.readonly`, kannst du ihn dort belassen; der volle Bereich ist der, der Änderungen erlaubt.
5. Wähle unter **Audience**, wie die App veröffentlicht wird. Es gibt zwei Optionen:
   - **Testing** (Standard): Wähle unter **Test users** die Option **Add users** und füge das genaue Google-Konto hinzu, mit dem du dich anmelden wirst. Nur aufgeführte Konten können sich anmelden. Google läuft die Anmeldung von Apps im Testing-Status nach 7 Tagen ab, daher musst du dich jede Woche neu anmelden.
   - **In production**: Wähle **Publish app**. Es werden keine Testnutzer benötigt, und die Anmeldung läuft nicht jede Woche ab. Da Google die App nicht verifiziert hat, zeigt der Browser „Google hasn't verified this app“: Wähle **Advanced**, gehe zur App und erlaube den Zugriff. Für die eigene Nutzung ist keine Verifizierung nötig.
6. Gehe zu **Clients** > **Create client**, wähle als **Application type** **Desktop app**, vergib einen beliebigen Namen und wähle **Create**. Lade die JSON-Datei des Clients herunter, über die Download-Schaltfläche im Dialog oder später aus der Client-Liste.
7. Übergib den Client auf einem dieser Wege an ARGVUS Connect:

```bash
argvus-connect configure --credentials-file ~/Downloads/client_secret_….json
argvus-connect configure --client-id YOUR_CLIENT_ID --client-secret YOUR_CLIENT_SECRET
```

Im Fenster verwendest du **Google-Client einrichten** und dann **Client-Datei importieren**, oder du fügst Client-ID und Secret ein. Ein Wechsel des Clients meldet dich ab, weil eine Anmeldung zu dem Client gehört, der sie ausgestellt hat. Melde dich danach mit `argvus-connect login` an, wie im nächsten Abschnitt beschrieben.

## Anmelden und einhängen

```bash
argvus-connect login
```

Der Befehl zeigt die Anmelde-Adresse an und öffnet sie im Browser, wenn eine Anzeige verfügbar ist. Die Anmeldung endet auf einer Seite, die auf `127.0.0.1` läuft. Der Befehl wartet auf das Ergebnis. Eine Anmeldung, die nicht von selbst endet, wird nach fünf Minuten abgebrochen.

Nach erfolgreicher Anmeldung wird Google Drive unter `~/Google Drive` eingehängt, wenn `mount.automount` aktiv ist, was der Standard ist. Du kannst auch manuell ein- und aushängen:

```bash
argvus-connect mount
argvus-connect unmount
```

Konten, die vor der Unterstützung von Schreibzugriffen angemeldet wurden, haben nur Lesezugriff. Der Ordner bleibt schreibgeschützt, und die Zeile **Zugriff** zeigt **Nur Lesen** mit einer zweiten Zeile „Melde dich erneut an und erlaube Änderungen an deinen Dateien“ (`argvus-connect status` gibt diese Zeile unter dem Wert aus). Fenster und Terminal-Oberfläche bieten dann erneut **Anmelden** an. Füge in **Data Access** den Bereich `https://www.googleapis.com/auth/drive` hinzu (Schritt 4 oben) und melde dich anschließend erneut an, um das Schreiben zu aktivieren.

Meldest du dich erneut mit **demselben** Konto an (zum Beispiel, um Änderungen zu erlauben), bleiben die Dateiliste und der Cache erhalten. Der Ordner wird mit der neuen Berechtigung erneut eingehängt, wenn er vorher eingehängt war oder wenn `mount.automount` aktiv ist, was der Standard ist. Eine Anmeldung mit **einem anderen** Konto ersetzt Dateiliste und Cache.

## Der Ordner

- Der Standard-Einhängepunkt ist `~/Google Drive`. Mit `mount.path` in der Konfiguration kannst du einen anderen absoluten Pfad festlegen. Der Ordner wird angelegt, wenn er fehlt. Ein Verzeichnis, das nicht leer ist, wird abgelehnt, weil die Dateien darunter sonst verdeckt würden.
- Google Docs, Sheets, Slides und andere native Google-Dateien erscheinen als `.desktop`-Verknüpfungsdateien, zum Beispiel `Plan.desktop`. Beim Öffnen wird das Dokument im Browser geöffnet. Native Dateien ohne Web-Link sowie gelöschte Dateien werden nicht angezeigt.
- Ein `/` im Dateinamen wird als `／` (Vollbreiten-Schrägstrich) dargestellt. Haben zwei Einträge desselben Ordners den gleichen Namen, bekommt der zweite eine Nummer: `Bericht (2).pdf`, oder `Fotos (2)` bei einem Ordner oder einem Namen ohne Endung. Die Nummern bleiben nach einem Neustart gleich.
- Änderungen in Google Drive werden standardmäßig alle 60 Sekunden geprüft. **Nach Änderungen suchen** im Fenster oder in der Terminal-Oberfläche bzw. `argvus-connect sync` prüft sofort.

### Schreiben im Ordner

- Du kannst Ordner anlegen, neue Dateien in den Ordner kopieren, vorhandene Dateien überschreiben oder bearbeiten, Dateien und Ordner umbenennen und verschieben (auch zwischen Ordnern) sowie Dateien und leere Ordner löschen.
- Gelöschte Elemente landen im **Google-Drive-Papierkorb** und lassen sich dort wiederherstellen. Wird eine Datei über eine vorhandene Datei umbenannt, wandert die ersetzte Datei in den Papierkorb.
- Ein Ordner, der nicht leer ist, kann nicht entfernt werden. Das Programm erhält `Directory not empty`; leere zuerst den Ordner.
- Uploads werden nicht lokal zwischengespeichert. Eine Datei, die von Anfang bis Ende geschrieben wird (zum Beispiel durch `cp`, `rsync` oder einen Dateimanager), wird während des Schreibens in Teilen von 8 MiB an Google Drive gesendet, und zwar nur mit Arbeitsspeicher; Dateien bis 8 MiB bleiben bis zum Schließen im Speicher. Nur wenn ein Programm außer der Reihe schreibt oder eine vorhandene Datei an Ort und Stelle bearbeitet, wird der Inhalt bis zum Abschluss des Uploads in einer anonymen temporären Datei unter `~/.cache/argvus/connect/uploads` gehalten. Die Datei hat keinen Namen und wird automatisch entfernt, auch nach einem Absturz.
- Der Upload ist abgeschlossen, wenn das Programm die Datei schließt. Fehler werden dem Programm beim Schließen gemeldet: Ist der Speicher von Google Drive voll, erscheint `No space left on device`; geht die Berechtigung verloren, erscheint `Permission denied`.
- Der freie Speicherplatz, den `df` und Dateimanager anzeigen, ist das Speicherkontingent von Google Drive.
- Lehnt Google Drive eine Änderung ab, zeigt der Status das Problem „Eine Änderung im Ordner hat Google Drive nicht erreicht: …“ mit dem Grund.

## Oberflächen

| Befehl | Ergebnis |
|---|---|
| `argvus-connect` | Öffnet die in ARGVUS gewählte Oberfläche (siehe den Abschnitt „Oberfläche wählen“ unten). Ohne diese Wahl öffnet es das GTK-Fenster, wenn eine Anzeige verfügbar ist, sonst die Terminal-Oberfläche. |
| `argvus-connect --gui` | Öffnet das GTK-Fenster. Das Fenster öffnet sich mit `1380 × 840`, der Größe des ARGVUS Control Centers; in ARGVUS schwebt es zentriert auf dem Bildschirm. |
| `argvus-connect --tui` | Öffnet die Terminal-Oberfläche. Außerhalb eines Terminals öffnet sie eines über `argvus tui-terminal`, wenn ARGVUS installiert ist. |
| `argvus-connect status [--json]` | Zeigt Konto, Einhängung, Zugriff, Aktualisierungen und Cache an. `--json` gibt den Status als JSON aus. |
| `argvus-connect configure` | Legt den Google-Client fest (`--client-id` mit `--client-secret` oder `--credentials-file`). |
| `argvus-connect login` | Meldet bei Google Drive an und wartet auf das Ergebnis. |
| `argvus-connect logout` | Meldet ab. |
| `argvus-connect mount`, `unmount` | Hängt den Ordner ein oder aus. |
| `argvus-connect sync` | Prüft Google Drive sofort auf Änderungen. |
| `argvus-connect clear-cache` | Entfernt die heruntergeladenen Dateiblöcke. |

`--gui` und `--tui` lassen sich nicht zusammen verwenden. Dieselben Befehle gibt es als `argvus connect` mit denselben Argumenten, zum Beispiel `argvus connect --tui` oder `argvus connect sync`.

Es läuft immer nur ein Fenster von ARGVUS Connect. `argvus-connect --gui` holt das bereits offene Fenster nach vorn, statt ein weiteres zu öffnen: unter Hyprland wird das Fenster fokussiert und Hyprland wechselt in dessen Arbeitsbereich. Außerhalb von Hyprland übergibt ein zweiter Start an das laufende Fenster. `--tui`, das außerhalb eines Terminals gestartet wird (zum Beispiel aus einem Menü oder einem Tastenkürzel), fokussiert das offene Terminalfenster von ARGVUS Connect; gibt es keines, öffnet es ein neues. Eine Sperrdatei `argvus-connect-tui.lock` in `$XDG_RUNTIME_DIR` verhindert, dass zwei schnelle Starts zwei Fenster öffnen. Außerhalb von Hyprland wird ein offenes Terminalfenster nicht erkannt, daher öffnet ein späterer Start ein weiteres. `--tui` in einem Terminal läuft in diesem Terminal und wird nicht geprüft.

Fenster und Terminal-Oberfläche zeigen denselben Status und bieten dieselben Aktionen an. Der Status enthält die Zeile **Zugriff** mit dem Wert „Lesen und Schreiben“ oder „Nur Lesen“. Eine Schreibgeschützt-Anmeldung, die eine erneute Anmeldung braucht, zeigt „Nur Lesen“ mit der zweiten Zeile „Melde dich erneut an und erlaube Änderungen an deinen Dateien“.

### Oberfläche wählen

Ohne `--gui` oder `--tui` öffnet `argvus-connect` (und `argvus connect`) die Oberfläche, die im Pfad ARGVUS Control Center > Appearance > Application Style > Application Interfaces > ARGVUS Connect gewählt wurde. Die Wahl wird als `gui` oder `tui` unter `/appearance/application_interfaces/connect` gespeichert; der Standard ist das Fenster. Im schwebenden ARGVUS-Fenstermodus öffnet sich immer das Fenster, weil dieser Modus keine Terminal-Anwendungen erlaubt. Ohne Anzeige öffnet sich die Terminal-Oberfläche. Ohne installiertes ARGVUS öffnet sich das Fenster, wenn eine Anzeige verfügbar ist. `--gui` und `--tui` setzen die Wahl immer außer Kraft.

### Aufbau

Fenster und Terminal-Oberfläche verwenden denselben Aufbau:

- Unter dem Kopf fasst eine Überschrift den Zustand zusammen.
- Links stehen der Abschnitt **Verbindung** (Konto, Ordner, Zugriff) und der Abschnitt **Aktivität & Cache** (Aktualisierungen sowie Cache mit einer Auslastungsanzeige).
- Rechts steht der Abschnitt **Aktionen**, ein Raster aus Karten. Die erste Aktion nimmt die volle Breite ein, die übrigen stehen zu zweit pro Zeile.
- Darunter stehen der Abschnitt **Einstellungen** (Mit der Sitzung starten, Google-Client einrichten) und **Abmelden** allein, in Rot dargestellt.

Die vier Pfeiltasten bewegen die Auswahl zwischen den Karten. Die Terminal-Oberfläche akzeptiert außerdem `h`, `j`, `k` und `l`. Enter führt die gewählte Karte aus, F5 aktualisiert, und Esc schließt. Schmale Terminals zeigen den Status über den Aktionen. Kurze Terminals blenden die Beschreibungen der Karten aus und scrollen, damit die gewählte Karte sichtbar bleibt.

## Mit der Sitzung starten

Fenster und Terminal-Oberfläche bieten **Mit der Sitzung starten** an. Diese Aktion aktiviert die systemd-Benutzereinheit `argvus-connect.service`. Ist sie aktiv, wird der Ordner beim Anmelden eingehängt. **Nicht mit der Sitzung starten** deaktiviert die Einheit. Ohne sie startet der Hintergrunddienst, sobald eine Oberfläche oder ein Befehl ihn braucht.

## Abmelden, Aushängen und Cache

- **Abmelden** hängt den Ordner aus, entfernt die gespeicherte Anmeldung aus dem Schlüsselbund und leert den Cache sowie den Indexschnappschuss. ARGVUS Connect fordert Google nicht auf, die Autorisierung zu widerrufen.
- **Aushängen** entfernt den Ordner aus dem Dateimanager. Die Dateien bleiben in Google Drive. Ist eine Datei im Ordner geöffnet, wird der Ordner sofort gelöst, und die geöffnete Datei kann weiter gelesen werden, bis sie geschlossen wird. Bleibt der Ordner eingehängt, meldet das Aushängen, dass Dateien noch geöffnet sind: Schließe sie und hänge erneut aus. Eine Datei, die noch geschrieben wird, verliert beim Aushängen ihre letzten Änderungen.
- **Cache leeren** löscht die heruntergeladenen Kopien. Sie werden beim nächsten Öffnen erneut geladen.

Der Cache und der Indexschnappschuss liegen unter `$XDG_CACHE_HOME/argvus/connect` (Standard `~/.cache/argvus/connect`). Der Cache hält bis zu `cache.limit_mib` MiB Dateiblöcke vor. Uploads, die eine temporäre Datei brauchen, werden im Unterordner `uploads` desselben Verzeichnisses gehalten.

## Konfiguration

Die Konfigurationsdatei ist `$XDG_CONFIG_HOME/argvus/connect/config.toml` (Standard `~/.config/argvus/connect/config.toml`). Sie ist privat (Modus 0600), weil sie deinen OAuth-Client enthält. Der Hintergrunddienst schreibt sie; Fenster, Terminal-Oberfläche und Befehlszeile ändern die Einstellungen über den Dienst.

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

| Schlüssel | Standard | Bedeutung |
|---|---|---|
| `google.client_id`, `google.client_secret` | leer | Dein OAuth-Client (Desktopanwendung). |
| `mount.path` | `~/Google Drive` | Einhängepunkt. Muss ein absoluter Pfad sein. |
| `mount.automount` | `true` | Hängt das Laufwerk ein, wenn der Dienst mit angemeldetem Konto startet. |
| `mount.read_only` | `false` | `true` hält den Ordner schreibgeschützt, auch wenn das Konto Schreibrechte hat. |
| `cache.limit_mib` | `2048` | Speicherplatz für heruntergeladene Dateiblöcke in MiB. Das Minimum ist 64. |
| `sync.poll_interval_seconds` | `60` | Sekunden zwischen den Prüfungen auf Änderungen. Das Minimum ist 15. |

Das Aktualisierungs-Token steht nicht in dieser Datei. Es wird im Secret-Service-Schlüsselbund gespeichert, zum Beispiel im GNOME Keyring.

## Fehlerbehebung

- **"ARGVUS Connect has not completed the Google verification process. The app is currently being tested, and can only be accessed by developer-approved testers."** (Error 403: access_denied). Das im Browser gewählte Google-Konto ist kein Testnutzer. Füge es unter **Audience** > **Test users** hinzu oder veröffentliche die App und führe danach `argvus-connect login` erneut aus.
- **Wöchentliche Abmeldung.** Die App ist im Status **Testing**, und Google läuft die Anmeldung nach 7 Tagen ab. Melde dich mit `argvus-connect login` erneut an oder veröffentliche die App (**Audience** > **Publish app**).
- **„Google hasn't verified this app“.** Erwartet bei einer App, die du selbst angelegt hast, auch im Produktionsmodus. Wähle **Advanced** und fahre dann für die eigene Nutzung fort.
- **Schreiben schlägt mit „Read-only file system“ fehl.** Das Konto wurde nur mit Leseberechtigung angemeldet, oder `mount.read_only` ist `true`. Melde dich mit `argvus-connect login` erneut an und erlaube Änderungen an deinen Dateien, oder setze `read_only = false` im Abschnitt `[mount]`. `argvus-connect status` zeigt die Zeile „Zugriff“.
- **Der Ordner ist in allen Programmen leer** (Nautilus, yazi, superfile, `ls`). Der Dienst ist nicht eingehängt. Meist ist er nicht eingerichtet (der Status lautet „Kein Google-Client eingerichtet“, oder `~/.config/argvus/connect/config.toml` fehlt) oder man ist nicht angemeldet. Führe `argvus-connect status` aus. Richte den Client mit `argvus-connect configure --credentials-file <Datei>` ein und führe danach `argvus-connect login` aus. Terminal-Dateimanager wie yazi und superfile arbeiten mit dem Ordner wie mit jedem anderen Verzeichnis.
- **„No space left on device“ beim Kopieren oder Speichern.** Der Speicher von Google Drive ist voll. Gib Platz in Google Drive frei oder leere den Papierkorb und kopiere die Datei erneut.
- **„Permission denied“ beim Schreiben.** Die Anmeldung erlaubt keine Änderungen mehr. Führe `argvus-connect login` erneut aus.
- **Google zeigt bei der Anmeldung ein Kontrollkästchen pro Berechtigung.** Aktiviere die Berechtigung, mit der ARGVUS Connect deine Google-Drive-Dateien sehen, bearbeiten, erstellen und löschen darf. Sonst bleibt die Zeile **Zugriff** auf **Nur Lesen**. Führe danach `argvus-connect login` erneut aus.
- **„A change in the folder did not reach Google Drive: …“ (Eine Änderung im Ordner hat Google Drive nicht erreicht).** Google Drive hat eine Änderung aus dem Ordner abgelehnt. Die Meldung nennt den Grund. Behebe ihn und nimm die Änderung erneut vor.
- **„Directory not empty“ beim Entfernen eines Ordners.** Nur leere Ordner lassen sich entfernen. Entferne zuerst die Dateien darin.
- **„Files … are still open“ (Dateien noch geöffnet) oder „Device or resource busy“ beim Aushängen.** Ein Programm verwendet eine Datei im Ordner. Schließe sie und hänge erneut aus.
- **„is not empty“ beim Einhängen.** Der Einhängepunkt enthält bereits Dateien. Verschiebe oder leere diesen Ordner oder setze `mount.path` auf ein anderes Verzeichnis.
- **„Google Drive cannot be reached“ (Google Drive nicht erreichbar).** Prüfe die Netzwerkverbindung und führe dann `argvus-connect sync` aus.
- **„The cache cannot be used“ (Cache nicht verwendbar).** Führe `argvus-connect clear-cache` aus. Bleibt das Problem, prüfe den freien Speicherplatz unter `$XDG_CACHE_HOME/argvus/connect`.
- **Protokolle des Dienstes.** Führe `journalctl --user -u argvus-connect.service` aus.
