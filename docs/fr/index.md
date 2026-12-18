---
title: ARGVUS Connect
description: Google Drive sur le bureau Linux, monté comme un dossier via FUSE, avec accès en lecture et en écriture.
---

# ARGVUS Connect

ARGVUS Connect affiche votre Google Drive comme un dossier du bureau Linux. Le dossier est monté avec FUSE3 et accepte les modifications : vous pouvez ouvrir et copier des fichiers, y copier de nouveaux fichiers, modifier et écraser des fichiers, créer des dossiers, renommer et déplacer des fichiers et des dossiers, et les supprimer. Les modifications vont directement sur Google Drive. Une suppression envoie l’élément dans la corbeille de Google Drive. Il n’y a ni copie hors ligne ni synchronisation bidirectionnelle : les modifications faites ailleurs apparaissent dans le dossier lors de la vérification périodique.

ARGVUS Connect est un projet indépendant et facultatif. Il n’a pas besoin du bureau ARGVUS, mais il fonctionne avec lui : lorsque `argvus` est installé, `argvus connect` le démarre et il suit le thème et la langue d’ARGVUS.

```bash
argvus-connect                  # the interface chosen in ARGVUS, or the window
argvus-connect --gui            # window
argvus-connect --tui            # terminal interface
argvus-connect status
argvus connect status           # same command through the ARGVUS CLI
```

## Limites

- Google Photos n’est pas pris en charge. Depuis le 31 mars 2025, l’API Google Photos Library ne donne accès qu’aux médias créés par l’application elle-même : une bibliothèque de photos complète ne peut donc pas être montée.
- Les Documents, Feuilles de calcul et Présentations Google apparaissent comme des fichiers de lien qui s’ouvrent dans le navigateur (voir la section sur le dossier ci-dessous). Ils peuvent être renommés, déplacés et envoyés à la corbeille, mais leur contenu ne peut pas être modifié par le dossier.
- Un programme qui réécrit des octets déjà envoyés à Google Drive, dans un fichier de plus de 8 MiB écrit séquentiellement, reçoit une erreur d’E/S.
- `fsync` ne force pas l’envoi. L’envoi a lieu lorsque le programme ferme le fichier.
- Les changements de permissions et de propriétaire (`chmod`, `chown`) réussissent mais sont ignorés, car Google Drive ne les conserve pas.
- Si le dossier est démonté pendant qu’un fichier est encore en cours d’écriture, les dernières modifications de ce fichier sont perdues.
- Il n’y a pas d’accès hors ligne aux modifications ni de synchronisation bidirectionnelle.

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
4. Allez dans **Data Access** > **Add or remove scopes**, ajoutez `https://www.googleapis.com/auth/drive` (il apparaît sous le nom Google Drive API, `.../auth/drive`), puis choisissez **Update** et **Save**. C’est un périmètre restreint. Il donne à ARGVUS Connect un accès en lecture et en écriture aux fichiers de votre Google Drive. Si `https://www.googleapis.com/auth/drive.readonly` figure déjà dans la liste, vous pouvez le garder ; c’est le périmètre complet qui autorise les modifications.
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

Les comptes connectés avant la prise en charge de l’écriture n’ont qu’un accès en lecture. Le dossier reste en lecture seule, et la ligne **Accès** affiche **Lecture seule** avec une deuxième ligne « Reconnectez-vous et autorisez la modification de vos fichiers » (`argvus-connect status` affiche cette ligne sous la valeur). La fenêtre et l’interface terminal proposent alors de nouveau **Se connecter**. Ajoutez la portée `https://www.googleapis.com/auth/drive` dans **Data Access** (étape 4 ci-dessus), puis reconnectez-vous pour activer l’écriture.

Si vous vous reconnectez avec le **même** compte (par exemple pour autoriser les modifications), la liste des fichiers et le cache sont conservés. Le dossier est de nouveau monté avec la nouvelle autorisation s’il était monté auparavant, ou si `mount.automount` est activé, ce qui est la valeur par défaut. Se connecter avec **un autre** compte remplace tout.

## Le dossier

- Le point de montage par défaut est `~/Google Drive`. Définissez `mount.path` dans la configuration pour utiliser un autre chemin absolu. Le dossier est créé s’il n’existe pas. Un répertoire non vide est refusé, car les fichiers qu’il contient seraient masqués.
- Les Documents, Feuilles de calcul, Présentations et autres fichiers natifs Google apparaissent comme des fichiers de lien `.desktop`, par exemple `Plan.desktop`. L’ouverture de l’un d’eux ouvre le document dans le navigateur. Les fichiers natifs sans lien web, ainsi que les fichiers dans la corbeille, ne sont pas affichés.
- Un `/` dans un nom de fichier s’affiche comme `／` (barre oblique pleine chasse). Lorsque deux entrées d’un même dossier portent le même nom, la seconde reçoit un numéro : `rapport (2).pdf`, ou `Photos (2)` pour un dossier ou un nom sans extension. Les numéros restent identiques après un redémarrage.
- Les modifications de Google Drive sont vérifiées toutes les 60 secondes par défaut. **Rechercher les modifications** dans la fenêtre ou l’interface terminal, ou `argvus-connect sync`, vérifie immédiatement.

### Écrire dans le dossier

- Vous pouvez créer des dossiers, copier de nouveaux fichiers dans le dossier, écraser ou modifier des fichiers existants, renommer et déplacer des fichiers et des dossiers (y compris entre dossiers), et supprimer des fichiers et des dossiers vides.
- La suppression envoie l’élément dans la **corbeille de Google Drive**, où il peut être récupéré. Renommer un fichier par-dessus un fichier existant déplace le fichier remplacé dans la corbeille.
- Un dossier non vide ne peut pas être supprimé. Le programme reçoit `Directory not empty` ; videz d’abord le dossier.
- Les envois ne sont pas conservés en copie locale. Un fichier écrit du début à la fin (par exemple par `cp`, `rsync` ou un gestionnaire de fichiers) est envoyé à Google Drive par tranches de 8 MiB pendant son écriture, en n’utilisant que la mémoire ; les fichiers jusqu’à 8 MiB restent en mémoire jusqu’à leur fermeture. Ce n’est que si un programme écrit dans le désordre ou modifie un fichier existant sur place que le contenu est conservé dans un fichier temporaire anonyme, sous `~/.cache/argvus/connect/uploads`, jusqu’à la fin de l’envoi. Ce fichier n’a pas de nom et il est supprimé automatiquement, même après un plantage.
- L’envoi est terminé lorsque le programme ferme le fichier. Les erreurs sont signalées au programme à la fermeture : un stockage Google Drive plein donne `No space left on device`, et une permission perdue donne `Permission denied`.
- L’espace libre affiché par `df` et par les gestionnaires de fichiers correspond au quota de stockage de Google Drive.
- Si Google Drive refuse une modification, l’état affiche le problème « Une modification dans le dossier n’a pas atteint Google Drive : … », avec la raison.

## Interfaces

| Commande | Résultat |
|---|---|
| `argvus-connect` | Ouvre l’interface choisie dans ARGVUS (voir la section ci-dessous). Sans ce choix, ouvre la fenêtre GTK lorsqu’un affichage est disponible, et l’interface terminal sinon. |
| `argvus-connect --gui` | Ouvre la fenêtre GTK. La fenêtre s'ouvre à `1380 × 840`, la taille du Centre de Contrôle d'ARGVUS ; dans ARGVUS, elle flotte, centrée à l'écran. |
| `argvus-connect --tui` | Ouvre l’interface terminal. Lancée hors d’un terminal, elle en ouvre un via `argvus tui-terminal` lorsque ARGVUS est installé. |
| `argvus-connect status [--json]` | Affiche le compte, le montage, l’accès, les mises à jour et le cache. `--json` affiche l’état au format JSON. |
| `argvus-connect configure` | Définit le client Google (`--client-id` avec `--client-secret`, ou `--credentials-file`). |
| `argvus-connect login` | Se connecte à Google Drive et attend le résultat. |
| `argvus-connect logout` | Se déconnecte. |
| `argvus-connect mount`, `unmount` | Monte ou démonte le dossier. |
| `argvus-connect sync` | Vérifie immédiatement les modifications sur Google Drive. |
| `argvus-connect clear-cache` | Supprime les blocs de fichiers téléchargés. |

`--gui` et `--tui` ne peuvent pas être combinés. Les mêmes commandes sont disponibles sous `argvus connect`, avec les mêmes arguments, par exemple `argvus connect --tui` ou `argvus connect sync`.

Une seule fenêtre d’ARGVUS Connect fonctionne à la fois. `argvus-connect --gui` met au premier plan la fenêtre déjà ouverte au lieu d’en ouvrir une autre : sous Hyprland, la fenêtre est activée et Hyprland passe à son espace de travail. Hors Hyprland, un second lancement transmet l’action à la fenêtre en cours. `--tui` lancé hors d’un terminal, par exemple depuis un menu ou un raccourci clavier, active la fenêtre de terminal ouverte d’ARGVUS Connect ; s’il n’y en a pas, il en ouvre une, et un fichier de verrouillage `argvus-connect-tui.lock` dans `$XDG_RUNTIME_DIR` empêche deux lancements rapprochés d’ouvrir deux fenêtres. Hors Hyprland, une fenêtre de terminal ouverte n’est pas détectée : un lancement ultérieur en ouvre une autre. `--tui` lancé dans un terminal s’exécute dans ce terminal et n’est pas vérifié.

La fenêtre et l’interface terminal affichent le même état et proposent les mêmes actions. L’état comprend une ligne **Accès** dont la valeur est « Lecture et écriture » ou « Lecture seule ». Une connexion en lecture seule qui nécessite une nouvelle connexion affiche « Lecture seule » avec la deuxième ligne « Reconnectez-vous et autorisez la modification de vos fichiers ».

### Choisir l’interface

Sans `--gui` ni `--tui`, `argvus-connect` (et `argvus connect`) ouvre l’interface choisie dans ARGVUS Control Center > Appearance > Application Style > Application Interfaces > ARGVUS Connect. Le choix est enregistré sous la forme `gui` ou `tui` à `/appearance/application_interfaces/connect`, et la fenêtre est la valeur par défaut. En mode fenêtre flottante d’ARGVUS, la fenêtre s’ouvre toujours, car ce mode n’autorise pas les applications terminal. Sans affichage, l’interface terminal s’ouvre. Sans ARGVUS installé, la fenêtre s’ouvre lorsqu’un affichage est disponible. `--gui` et `--tui` ont toujours priorité sur ce choix.

### Disposition

La fenêtre et l’interface terminal utilisent la même disposition :

Sous l’en-tête, un titre résume l’état.
À gauche, la section **Connexion** (Compte, Dossier, Accès) et la section **Activité et cache** (Mises à jour, et Cache avec une barre d’utilisation).
À droite, la section **Actions**, une grille de cartes. La première action occupe toute la largeur, les autres sont affichées deux par ligne.
En dessous, la section **Configuration** (Démarrer avec la session, Configurer le client Google) et **Se déconnecter** seul, en rouge.

Les quatre touches fléchées se déplacent entre les cartes ; l’interface terminal accepte aussi `h`, `j`, `k` et `l`. Entrée exécute la carte choisie, F5 actualise et Échap ferme. Les terminaux étroits affichent l’état au-dessus des actions. Les terminaux courts masquent les descriptions des cartes et défilent pour garder la carte choisie visible.

## Démarrer avec la session

La fenêtre et l’interface terminal proposent **Démarrer avec la session**, qui active l’unité utilisateur systemd `argvus-connect.service`. Une fois activée, le dossier est monté à la connexion. **Ne pas démarrer avec la session** désactive l’unité. Sans elle, le service d’arrière-plan démarre lorsqu’une interface ou une commande en a besoin.

## Déconnexion, démontage et cache

- **Se déconnecter** démonte le dossier, supprime la connexion enregistrée dans le trousseau et vide le cache ainsi que l’instantané de l’index. ARGVUS Connect ne demande pas à Google de révoquer l’autorisation.
- **Démonter** retire le dossier du gestionnaire de fichiers. Les fichiers restent dans Google Drive. Si un fichier du dossier est ouvert, le dossier est détaché immédiatement et le fichier ouvert reste lisible jusqu’à sa fermeture. Si le dossier est toujours en place, le démontage signale que des fichiers sont encore ouverts : fermez-les et démontez à nouveau. Un fichier encore en cours d’écriture perd ses dernières modifications lors du démontage.
- **Vider le cache** supprime les copies téléchargées. Elles sont téléchargées de nouveau à leur prochaine ouverture.

Le cache et l’instantané de l’index sont stockés dans `$XDG_CACHE_HOME/argvus/connect` (par défaut `~/.cache/argvus/connect`). Le cache conserve jusqu’à `cache.limit_mib` MiB de blocs de fichiers. Les envois en cours qui ont besoin d’un fichier temporaire sont conservés dans le sous-dossier `uploads` du même répertoire.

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
read_only = false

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
| `mount.read_only` | `false` | `true` maintient le dossier en lecture seule, même si le compte a le droit d’écriture. |
| `cache.limit_mib` | `2048` | Espace disque pour les blocs de fichiers téléchargés, en MiB. Le minimum est 64. |
| `sync.poll_interval_seconds` | `60` | Secondes entre deux vérifications des modifications distantes. Le minimum est 15. |

Le jeton d’actualisation ne figure pas dans ce fichier. Il est stocké dans le trousseau Secret Service, par exemple GNOME Keyring.

## Dépannage

- **"ARGVUS Connect has not completed the Google verification process. The app is currently being tested, and can only be accessed by developer-approved testers."** (Error 403: access_denied). Le compte Google choisi dans le navigateur n’est pas un utilisateur test. Ajoutez-le sous **Audience** > **Test users**, ou publiez l’application, puis relancez `argvus-connect login`.
- **Déconnexion chaque semaine.** L’application est en statut **Testing** (test), et Google fait expirer la connexion au bout de 7 jours. Reconnectez-vous avec `argvus-connect login`, ou publiez l’application (**Audience** > **Publish app**).
- **« Google hasn't verified this app ».** Attendu pour une application que vous avez créée vous-même, y compris en production. Choisissez **Advanced**, puis continuez pour un usage personnel.
- **L’écriture échoue avec « Read-only file system ».** Le compte a été connecté avec une permission de lecture seule, ou `mount.read_only` vaut `true`. Reconnectez-vous avec `argvus-connect login` et autorisez la modification de vos fichiers, ou définissez `read_only = false` dans la section `[mount]`. `argvus-connect status` affiche la ligne Accès.
- **Le dossier est vide dans tous les programmes** (Nautilus, yazi, superfile, `ls`). Le service n’est pas monté. Il n’est généralement pas configuré (l’état indique « Aucun client Google configuré », ou `~/.config/argvus/connect/config.toml` est absent) ou vous n’êtes pas connecté. Exécutez `argvus-connect status`. Configurez le client avec `argvus-connect configure --credentials-file <fichier>`, puis exécutez `argvus-connect login`. Les gestionnaires de fichiers en terminal comme yazi et superfile travaillent avec le dossier comme avec n’importe quel répertoire.
- **« No space left on device » lors d’une copie ou d’un enregistrement.** Le stockage de Google Drive est plein. Libérez de la place dans Google Drive ou videz la corbeille, puis copiez à nouveau le fichier.
- **« Permission denied » lors de l’écriture.** La connexion ne permet plus les modifications. Exécutez de nouveau `argvus-connect login`.
- **Google affiche une case à cocher pour chaque autorisation pendant la connexion.** Cochez l’autorisation qui permet à ARGVUS Connect de voir, modifier, créer et supprimer vos fichiers Google Drive. Sinon, **Accès** reste sur **Lecture seule**. Exécutez de nouveau `argvus-connect login` après avoir coché.
- **« A change in the folder did not reach Google Drive: … » (une modification dans le dossier n’a pas atteint Google Drive).** Google Drive a refusé une modification faite dans le dossier. Le message indique la raison. Corrigez-la et refaites la modification.
- **« Directory not empty » lors de la suppression d’un dossier.** Seuls les dossiers vides peuvent être supprimés. Supprimez d’abord les fichiers qu’il contient.
- **« Files … are still open » (des fichiers sont encore ouverts), ou « Device or resource busy » au démontage.** Un programme utilise un fichier du dossier. Fermez-le et démontez à nouveau.
- **« is not empty » au montage.** Le point de montage contient déjà des fichiers. Déplacez ou videz ce dossier, ou définissez `mount.path` sur un autre répertoire.
- **« Google Drive cannot be reached » (Google Drive injoignable).** Vérifiez la connexion réseau, puis exécutez `argvus-connect sync`.
- **« The cache cannot be used » (le cache est inutilisable).** Exécutez `argvus-connect clear-cache`. Si le problème persiste, vérifiez l’espace libre dans `$XDG_CACHE_HOME/argvus/connect`.
- **Journaux du service.** Exécutez `journalctl --user -u argvus-connect.service`.
