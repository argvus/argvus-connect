---
title: ARGVUS Connect
description: Google Drive auf dem Linux-Desktop, eingehängt als schreibgeschützter Ordner über FUSE.
---

# ARGVUS Connect

ARGVUS Connect zeigt dein Google Drive als Ordner auf dem Linux-Desktop an. Der Ordner wird mit FUSE3 eingehängt und ist schreibgeschützt: Du kannst Dateien daraus öffnen, lesen und kopieren, aber Schreibzugriffe schlagen mit `Read-only file system` fehl. Hochladen und die Synchronisation in beide Richtungen gehören nicht zu dieser Version.

ARGVUS Connect ist ein eigenständiges, optionales Projekt. Es braucht den ARGVUS-Desktop nicht, arbeitet aber mit ihm zusammen: Wenn `argvus` installiert ist, startet `argvus connect` ARGVUS Connect, und es übernimmt das ARGVUS-Design und die Sprache.

```bash
argvus-connect                  # window (or the terminal interface without a display)
argvus-connect --tui            # terminal interface
argvus-connect status
argvus connect status           # same command through the ARGVUS CLI
```

## Einschränkungen

- Der Ordner ist schreibgeschützt. Hochladen, Bearbeiten, Löschen und neue Ordner werden nicht unterstützt.
- Google Fotos wird nicht unterstützt. Seit dem 31. März 2025 gewährt die Google-Photos-Library-API nur Zugriff auf Medien, die die App selbst erstellt hat. Eine ganze Fotomediathek kann daher nicht eingehängt werden.
- Google Docs, Sheets und Slides erscheinen als Verknüpfungsdateien, die das Dokument im Browser öffnen (siehe den Abschnitt zum Ordner weiter unten).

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
4. Gehe zu **Data Access** > **Add or remove scopes**, füge `https://www.googleapis.com/auth/drive.readonly` hinzu (es wird als Google Drive API, `.../auth/drive.readonly` aufgeführt) und wähle danach **Update** und **Save**. Dies ist ein eingeschränkter Bereich. ARGVUS Connect liest nur Dateien.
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

## Der Ordner

- Der Standard-Einhängepunkt ist `~/Google Drive`. Mit `mount.path` in der Konfiguration kannst du einen anderen absoluten Pfad festlegen. Der Ordner wird angelegt, wenn er fehlt. Ein Verzeichnis, das nicht leer ist, wird abgelehnt, weil die Dateien darunter sonst verdeckt würden.
- Schreibzugriffe auf den Ordner schlagen mit `Read-only file system` fehl.
- Google Docs, Sheets, Slides und andere native Google-Dateien erscheinen als `.desktop`-Verknüpfungsdateien, zum Beispiel `Plan.desktop`. Beim Öffnen wird das Dokument im Browser geöffnet. Native Dateien ohne Web-Link sowie gelöschte Dateien werden nicht angezeigt.
- Ein `/` im Dateinamen wird als `／` (Vollbreiten-Schrägstrich) dargestellt. Haben zwei Einträge desselben Ordners den gleichen Namen, bekommt der zweite eine Nummer: `Bericht (2).pdf`, oder `Fotos (2)` bei einem Ordner oder einem Namen ohne Endung. Die Nummern bleiben nach einem Neustart gleich.
- Änderungen in Google Drive werden standardmäßig alle 60 Sekunden geprüft. **Nach Änderungen suchen** im Fenster oder in der Terminal-Oberfläche bzw. `argvus-connect sync` prüft sofort.

## Oberflächen

| Befehl | Ergebnis |
|---|---|
| `argvus-connect` | Öffnet das GTK-Fenster, wenn eine Anzeige verfügbar ist. Sonst öffnet es die Terminal-Oberfläche. |
| `argvus-connect --gui` | Öffnet das GTK-Fenster. Das Fenster öffnet sich mit `1380 × 840`, der Größe des ARGVUS Control Centers; in ARGVUS schwebt es zentriert auf dem Bildschirm. |
| `argvus-connect --tui` | Öffnet die Terminal-Oberfläche. Außerhalb eines Terminals öffnet sie eines über `argvus tui-terminal`, wenn ARGVUS installiert ist. |
| `argvus-connect status [--json]` | Zeigt Konto, Einhängung, Aktualisierungen und Cache an. `--json` gibt den Status als JSON aus. |
| `argvus-connect configure` | Legt den Google-Client fest (`--client-id` mit `--client-secret` oder `--credentials-file`). |
| `argvus-connect login` | Meldet bei Google Drive an und wartet auf das Ergebnis. |
| `argvus-connect logout` | Meldet ab. |
| `argvus-connect mount`, `unmount` | Hängt den Ordner ein oder aus. |
| `argvus-connect sync` | Prüft Google Drive sofort auf Änderungen. |
| `argvus-connect clear-cache` | Entfernt die heruntergeladenen Dateiblöcke. |

`--gui` und `--tui` lassen sich nicht zusammen verwenden. Dieselben Befehle gibt es als `argvus connect` mit denselben Argumenten, zum Beispiel `argvus connect --tui` oder `argvus connect sync`.

Fenster und Terminal-Oberfläche zeigen denselben Status und bieten dieselben Aktionen an.

## Mit der Sitzung starten

Fenster und Terminal-Oberfläche bieten **Mit der Sitzung starten** an. Diese Aktion aktiviert die systemd-Benutzereinheit `argvus-connect.service`. Ist sie aktiv, wird der Ordner beim Anmelden eingehängt. **Nicht mit der Sitzung starten** deaktiviert die Einheit. Ohne sie startet der Hintergrunddienst, sobald eine Oberfläche oder ein Befehl ihn braucht.

## Abmelden, Aushängen und Cache

- **Abmelden** hängt den Ordner aus, entfernt die gespeicherte Anmeldung aus dem Schlüsselbund und leert den Cache sowie den Indexschnappschuss. ARGVUS Connect fordert Google nicht auf, die Autorisierung zu widerrufen.
- **Aushängen** entfernt den Ordner aus dem Dateimanager. Die Dateien bleiben in Google Drive. Ist eine Datei im Ordner geöffnet, wird der Ordner sofort gelöst, und die geöffnete Datei kann weiter gelesen werden, bis sie geschlossen wird. Bleibt der Ordner eingehängt, meldet das Aushängen, dass Dateien noch geöffnet sind: Schließe sie und hänge erneut aus.
- **Cache leeren** löscht die heruntergeladenen Kopien. Sie werden beim nächsten Öffnen erneut geladen.

Der Cache und der Indexschnappschuss liegen unter `$XDG_CACHE_HOME/argvus/connect` (Standard `~/.cache/argvus/connect`). Der Cache hält bis zu `cache.limit_mib` MiB Dateiblöcke vor.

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
| `cache.limit_mib` | `2048` | Speicherplatz für heruntergeladene Dateiblöcke in MiB. Das Minimum ist 64. |
| `sync.poll_interval_seconds` | `60` | Sekunden zwischen den Prüfungen auf Änderungen. Das Minimum ist 15. |

Das Aktualisierungs-Token steht nicht in dieser Datei. Es wird im Secret-Service-Schlüsselbund gespeichert, zum Beispiel im GNOME Keyring.

## Fehlerbehebung

- **"ARGVUS Connect has not completed the Google verification process. The app is currently being tested, and can only be accessed by developer-approved testers."** (Error 403: access_denied). Das im Browser gewählte Google-Konto ist kein Testnutzer. Füge es unter **Audience** > **Test users** hinzu oder veröffentliche die App und führe danach `argvus-connect login` erneut aus.
- **Wöchentliche Abmeldung.** Die App ist im Status **Testing**, und Google läuft die Anmeldung nach 7 Tagen ab. Melde dich mit `argvus-connect login` erneut an oder veröffentliche die App (**Audience** > **Publish app**).
- **„Google hasn't verified this app“.** Erwartet bei einer App, die du selbst angelegt hast, auch im Produktionsmodus. Wähle **Advanced** und fahre dann für die eigene Nutzung fort.
- **„No keyring service is running“ (kein Schlüsselbunddienst aktiv).** Installiere und starte `gnome-keyring` oder einen anderen Secret-Service-Anbieter und melde dich dann erneut an. Ist der Schlüsselbund gesperrt („Der Schlüsselbund ist gesperrt“), entsperre ihn und versuche es erneut.
- **„Files … are still open“ (Dateien noch geöffnet) oder „Device or resource busy“ beim Aushängen.** Ein Programm verwendet eine Datei im Ordner. Schließe sie und hänge erneut aus.
- **„is not empty“ beim Einhängen.** Der Einhängepunkt enthält bereits Dateien. Verschiebe oder leere diesen Ordner oder setze `mount.path` auf ein anderes Verzeichnis.
- **„Google Drive cannot be reached“ (Google Drive nicht erreichbar).** Prüfe die Netzwerkverbindung und führe dann `argvus-connect sync` aus.
- **„The cache cannot be used“ (Cache nicht verwendbar).** Führe `argvus-connect clear-cache` aus. Bleibt das Problem, prüfe den freien Speicherplatz unter `$XDG_CACHE_HOME/argvus/connect`.
- **Protokolle des Dienstes.** Führe `journalctl --user -u argvus-connect.service` aus.
