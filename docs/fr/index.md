---
title: ARGVUS Connect
description: Google Drive sur le bureau Linux, monté comme un dossier en lecture seule via FUSE.
---

# ARGVUS Connect

ARGVUS Connect affiche votre Google Drive comme un dossier du bureau Linux. Le dossier est monté avec FUSE3 et est en lecture seule : vous pouvez ouvrir, lire et copier des fichiers, mais écrire dedans échoue avec `Read-only file system`. L’envoi de fichiers et la synchronisation bidirectionnelle ne font pas partie de cette version.

ARGVUS Connect est un projet indépendant et facultatif. Il n’a pas besoin du bureau ARGVUS, mais il fonctionne avec lui : lorsque `argvus` est installé, `argvus connect` le démarre et il suit le thème et la langue d’ARGVUS.

```bash
argvus-connect                  # window (or the terminal interface without a display)
argvus-connect --tui            # terminal interface
argvus-connect status
argvus connect status           # same command through the ARGVUS CLI
```

## Limites

- Le dossier est en lecture seule. L’envoi, les modifications, les suppressions et les nouveaux dossiers ne sont pas pris en charge.
- Google Photos n’est pas pris en charge. Depuis le 31 mars 2025, l’API Google Photos Library ne donne accès qu’aux médias créés par l’application elle-même : une bibliothèque de photos complète ne peut donc pas être montée.
- Les Documents, Feuilles de calcul et Présentations Google apparaissent comme des fichiers de lien qui s’ouvrent dans le navigateur (voir la section sur le dossier ci-dessous).

## Paquets

| Paquet | Requis | Fournit |
|---|---|---|
| `argvus-connect` | Oui | La commande `argvus-connect`, la fenêtre, l’interface terminal, le service d’arrière-plan et l’entrée de bureau. Dépend de `dbus`, `fuse3`, `gtk4`, `glib2`, `hicolor-icon-theme`, `xdg-utils`, `gcc-libs` et `glibc`. Ne nécessite pas le bureau ARGVUS. |
| `argvus` | Facultatif | La commande `argvus connect`, ainsi que le thème et la langue d’ARGVUS. |
| `gnome-keyring` | Facultatif, recommandé | Conserve la connexion Google. Tout fournisseur Secret Service convient. |

```bash
sudo pacman -S argvus-connect
```

Lorsque `argvus-connect` n’est pas installé, `argvus connect` s’arrête et affiche la commande d’installation.

## Configurer le client Google

ARGVUS Connect ne fournit pas de client Google. Chaque utilisateur crée un client OAuth dans son propre projet Google Cloud, dans **Google Auth Platform**. Les modifications dans Google Auth Platform peuvent prendre quelques minutes pour être appliquées.

1. Ouvrez la [console Google Cloud](https://console.cloud.google.com/) et créez un projet, ou sélectionnez un projet existant dans le sélecteur de projets en haut de la page.
2. Activez l’API Google Drive : allez dans **APIs & Services** > **Library**, recherchez **Google Drive API**, puis choisissez **Enable**.
3. Ouvrez **Google Auth Platform**. Si le projet n’a pas encore de configuration, choisissez **Get started** et renseignez :
   - **App information** : un nom d’application (par exemple « ARGVUS Connect ») et votre adresse e-mail de support ;
   - **Audience** : **External** ;
   - **Contact information** : votre adresse e-mail.

   Acceptez la politique relative aux données utilisateur, puis choisissez **Create**.
4. Allez dans **Data Access** > **Add or remove scopes**, ajoutez `https://www.googleapis.com/auth/drive.readonly` (il apparaît sous le nom Google Drive API, `.../auth/drive.readonly`), puis choisissez **Update** et **Save**. C’est un périmètre restreint : ARGVUS Connect ne fait que lire les fichiers.
5. Choisissez dans **Audience** le mode de publication de l’application. Deux options :
   - **Testing** (par défaut) : sous **Test users**, choisissez **Add users** et ajoutez le compte Google exact avec lequel vous vous connecterez. Seuls les comptes listés peuvent se connecter. Google fait expirer la connexion des applications en Testing au bout de 7 jours : vous devez donc vous reconnecter chaque semaine.
   - **In production** : choisissez **Publish app**. Aucun utilisateur test n’est nécessaire, et la connexion n’expire pas chaque semaine. Comme Google n’a pas vérifié l’application, le navigateur affiche « Google hasn't verified this app » : choisissez **Advanced**, accédez à l’application et autorisez l’accès. La vérification n’est pas nécessaire pour un usage personnel.
6. Allez dans **Clients** > **Create client**, réglez **Application type** sur **Desktop app**, saisissez un nom quelconque et choisissez **Create**. Téléchargez le fichier JSON du client, avec le bouton de téléchargement de la boîte de dialogue ou plus tard depuis la liste des clients.
7. Transmettez le client à ARGVUS Connect de l’une de ces façons :

```bash
argvus-connect configure --credentials-file ~/Downloads/client_secret_….json
argvus-connect configure --client-id YOUR_CLIENT_ID --client-secret YOUR_CLIENT_SECRET
```

Dans la fenêtre, utilisez **Configurer le client Google**, puis **Importer le fichier du client**, ou collez l’ID et le secret du client. Changer de client vous déconnecte, car une connexion appartient au client qui l’a émise. Connectez-vous ensuite avec `argvus-connect login`, comme décrit dans la section suivante.

## Se connecter et monter

```bash
argvus-connect login
```

La commande affiche l’adresse de connexion et l’ouvre dans le navigateur lorsqu’un affichage est disponible. La connexion se termine sur une page servie sur `127.0.0.1`. La commande attend le résultat. Une connexion non terminée est interrompue d’elle-même au bout de cinq minutes.

Après une connexion réussie, Google Drive est monté dans `~/Google Drive` si `mount.automount` est activé, ce qui est la valeur par défaut. Vous pouvez aussi monter et démonter manuellement :

```bash
argvus-connect mount
argvus-connect unmount
```

## Le dossier

- Le point de montage par défaut est `~/Google Drive`. Définissez `mount.path` dans la configuration pour utiliser un autre chemin absolu. Le dossier est créé s’il n’existe pas. Un répertoire non vide est refusé, car les fichiers qu’il contient seraient masqués.
- Écrire dans le dossier échoue avec `Read-only file system`.
- Les Documents, Feuilles de calcul, Présentations et autres fichiers natifs Google apparaissent comme des fichiers de lien `.desktop`, par exemple `Plan.desktop`. L’ouverture de l’un d’eux ouvre le document dans le navigateur. Les fichiers natifs sans lien web, ainsi que les fichiers dans la corbeille, ne sont pas affichés.
- Un `/` dans un nom de fichier s’affiche comme `／` (barre oblique pleine chasse). Lorsque deux entrées d’un même dossier portent le même nom, la seconde reçoit un numéro : `rapport (2).pdf`, ou `Photos (2)` pour un dossier ou un nom sans extension. Les numéros restent identiques après un redémarrage.
- Les modifications de Google Drive sont vérifiées toutes les 60 secondes par défaut. **Rechercher les modifications** dans la fenêtre ou l’interface terminal, ou `argvus-connect sync`, vérifie immédiatement.

## Interfaces

| Commande | Résultat |
|---|---|
| `argvus-connect` | Ouvre la fenêtre GTK lorsqu’un affichage est disponible. Sinon, ouvre l’interface terminal. |
| `argvus-connect --gui` | Ouvre la fenêtre GTK. La fenêtre s'ouvre à `1380 × 840`, la taille du Centre de Contrôle d'ARGVUS ; dans ARGVUS, elle flotte, centrée à l'écran. |
| `argvus-connect --tui` | Ouvre l’interface terminal. Lancée hors d’un terminal, elle en ouvre un via `argvus tui-terminal` lorsque ARGVUS est installé. |
| `argvus-connect status [--json]` | Affiche le compte, le montage, les mises à jour et le cache. `--json` affiche l’état au format JSON. |
| `argvus-connect configure` | Définit le client Google (`--client-id` avec `--client-secret`, ou `--credentials-file`). |
| `argvus-connect login` | Se connecte à Google Drive et attend le résultat. |
| `argvus-connect logout` | Se déconnecte. |
| `argvus-connect mount`, `unmount` | Monte ou démonte le dossier. |
| `argvus-connect sync` | Vérifie immédiatement les modifications sur Google Drive. |
| `argvus-connect clear-cache` | Supprime les blocs de fichiers téléchargés. |

`--gui` et `--tui` ne peuvent pas être combinés. Les mêmes commandes sont disponibles sous `argvus connect`, avec les mêmes arguments, par exemple `argvus connect --tui` ou `argvus connect sync`.

La fenêtre et l’interface terminal affichent le même état et proposent les mêmes actions.

## Démarrer avec la session

La fenêtre et l’interface terminal proposent **Démarrer avec la session**, qui active l’unité utilisateur systemd `argvus-connect.service`. Une fois activée, le dossier est monté à la connexion. **Ne pas démarrer avec la session** désactive l’unité. Sans elle, le service d’arrière-plan démarre lorsqu’une interface ou une commande en a besoin.

## Déconnexion, démontage et cache

- **Se déconnecter** démonte le dossier, supprime la connexion enregistrée dans le trousseau et vide le cache ainsi que l’instantané de l’index. ARGVUS Connect ne demande pas à Google de révoquer l’autorisation.
- **Démonter** retire le dossier du gestionnaire de fichiers. Les fichiers restent dans Google Drive. Si un fichier du dossier est ouvert, le dossier est détaché immédiatement et le fichier ouvert reste lisible jusqu’à sa fermeture. Si le dossier est toujours en place, le démontage signale que des fichiers sont encore ouverts : fermez-les et démontez à nouveau.
- **Vider le cache** supprime les copies téléchargées. Elles sont téléchargées de nouveau à leur prochaine ouverture.

Le cache et l’instantané de l’index sont stockés dans `$XDG_CACHE_HOME/argvus/connect` (par défaut `~/.cache/argvus/connect`). Le cache conserve jusqu’à `cache.limit_mib` MiB de blocs de fichiers.

## Configuration

Le fichier de configuration est `$XDG_CONFIG_HOME/argvus/connect/config.toml` (par défaut `~/.config/argvus/connect/config.toml`). Il est privé (mode 0600) car il contient votre client OAuth. C’est le service d’arrière-plan qui l’écrit ; la fenêtre, l’interface terminal et la ligne de commande modifient la configuration par l’intermédiaire du service.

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

| Clé | Par défaut | Signification |
|---|---|---|
| `google.client_id`, `google.client_secret` | vide | Votre client OAuth (Application de bureau). |
| `mount.path` | `~/Google Drive` | Point de montage. Doit être un chemin absolu. |
| `mount.automount` | `true` | Monte le lecteur lorsque le service démarre avec un compte connecté. |
| `cache.limit_mib` | `2048` | Espace disque pour les blocs de fichiers téléchargés, en MiB. Le minimum est 64. |
| `sync.poll_interval_seconds` | `60` | Secondes entre deux vérifications des modifications distantes. Le minimum est 15. |

Le jeton d’actualisation ne figure pas dans ce fichier. Il est stocké dans le trousseau Secret Service, par exemple GNOME Keyring.

## Dépannage

- **"ARGVUS Connect has not completed the Google verification process. The app is currently being tested, and can only be accessed by developer-approved testers."** (Error 403: access_denied). Le compte Google choisi dans le navigateur n’est pas un utilisateur test. Ajoutez-le sous **Audience** > **Test users**, ou publiez l’application, puis relancez `argvus-connect login`.
- **Déconnexion chaque semaine.** L’application est en statut **Testing** (test), et Google fait expirer la connexion au bout de 7 jours. Reconnectez-vous avec `argvus-connect login`, ou publiez l’application (**Audience** > **Publish app**).
- **« Google hasn't verified this app ».** Attendu pour une application que vous avez créée vous-même, y compris en production. Choisissez **Advanced**, puis continuez pour un usage personnel.
- **« No keyring service is running » (aucun service de trousseau en cours d’exécution).** Installez et démarrez `gnome-keyring` ou un autre fournisseur Secret Service, puis reconnectez-vous. Si le trousseau est verrouillé (« Le trousseau est verrouillé »), déverrouillez-le et réessayez.
- **« Files … are still open » (des fichiers sont encore ouverts), ou « Device or resource busy » au démontage.** Un programme utilise un fichier du dossier. Fermez-le et démontez à nouveau.
- **« is not empty » au montage.** Le point de montage contient déjà des fichiers. Déplacez ou videz ce dossier, ou définissez `mount.path` sur un autre répertoire.
- **« Google Drive cannot be reached » (Google Drive injoignable).** Vérifiez la connexion réseau, puis exécutez `argvus-connect sync`.
- **« The cache cannot be used » (le cache est inutilisable).** Exécutez `argvus-connect clear-cache`. Si le problème persiste, vérifiez l’espace libre dans `$XDG_CACHE_HOME/argvus/connect`.
- **Journaux du service.** Exécutez `journalctl --user -u argvus-connect.service`.
