---
title: ARGVUS Connect
description: Google Drive on the Linux desktop, mounted as a read-only folder through FUSE.
---

# ARGVUS Connect

ARGVUS Connect shows your Google Drive as a folder on the Linux desktop. The folder is mounted with FUSE3 and is read-only: you can open, read and copy files from it, but writing to it fails with `Read-only file system`. Uploads and two-way synchronization are not part of this version.

ARGVUS Connect is an independent, optional project. It does not need the ARGVUS desktop, but it works with it: when `argvus` is installed, `argvus connect` starts it and it follows the ARGVUS theme and language.

```bash
argvus-connect                  # window (or the terminal interface without a display)
argvus-connect --tui            # terminal interface
argvus-connect status
argvus connect status           # same command through the ARGVUS CLI
```

## Limitations

- The folder is read-only. Uploads, edits, deletions and new folders are not supported.
- Google Photos is not supported. Since 31 March 2025 the Google Photos Library API only gives access to media created by the app itself, so a whole photo library cannot be mounted.
- Google Docs, Sheets and Slides appear as link files that open in the browser (see the folder section below).

## Packages

| Package | Required | Provides |
|---|---|---|
| `argvus-connect` | Yes | The `argvus-connect` command, the window, the terminal interface, the background service and its desktop entry. Depends on `dbus`, `fuse3`, `gtk4`, `glib2`, `hicolor-icon-theme`, `xdg-utils`, `gcc-libs` and `glibc`. Does not need the ARGVUS desktop. |
| `argvus` | Optional | The `argvus connect` command, and the ARGVUS theme and language. |
| `gnome-keyring` | Optional, recommended | Stores the Google sign-in. Any Secret Service provider works. |

```bash
sudo pacman -S argvus-connect
```

When `argvus-connect` is not installed, `argvus connect` stops and shows the install command.

## Set up the Google client

ARGVUS Connect does not ship a Google client. Each user creates an OAuth client in a Google Cloud project of their own, in **Google Auth Platform**. Changes in Google Auth Platform can take a few minutes to apply.

1. Open the [Google Cloud console](https://console.cloud.google.com/) and create a project, or select an existing one in the project picker at the top of the page.
2. Enable the Google Drive API: go to **APIs & Services** > **Library**, search for **Google Drive API**, and choose **Enable**.
3. Open **Google Auth Platform**. If the project has no configuration yet, choose **Get started** and fill in:
   - **App information**: an app name (for example "ARGVUS Connect") and your support email address;
   - **Audience**: **External**;
   - **Contact information**: your email address.

   Accept the user data policy and choose **Create**.
4. Go to **Data Access** > **Add or remove scopes**, add `https://www.googleapis.com/auth/drive.readonly` (it is listed as Google Drive API, `.../auth/drive.readonly`), then choose **Update** and **Save**. This is a restricted scope. ARGVUS Connect only reads files.
5. Choose how the app is published in **Audience**. There are two options:
   - **Testing** (the default): under **Test users**, choose **Add users** and add the exact Google account you will sign in with. Only the listed accounts can sign in. Google expires the sign-in of apps in Testing after 7 days, so you must sign in again every week.
   - **In production**: choose **Publish app**. No test users are needed, and the sign-in does not expire every week. Google has not verified the app, so the browser shows "Google hasn't verified this app": choose **Advanced**, go to the app, and allow access. Verification is not needed for your own use.
6. Go to **Clients** > **Create client**, set **Application type** to **Desktop app**, enter any name, and choose **Create**. Download the JSON file of the client, with the download button in the dialog or later from the client list.
7. Give the client to ARGVUS Connect in one of these ways:

```bash
argvus-connect configure --credentials-file ~/Downloads/client_secret_….json
argvus-connect configure --client-id YOUR_CLIENT_ID --client-secret YOUR_CLIENT_SECRET
```

In the window, use **Set up Google client** and then **Import client file**, or paste the client ID and secret. Changing the client signs you out, because a sign-in belongs to the client that issued it. Then sign in with `argvus-connect login`, as described in the next section.

## Sign in and mount

```bash
argvus-connect login
```

The command prints the sign-in address and opens it in the browser when a display is available. The sign-in finishes on a page served on `127.0.0.1`. The command waits for the result. A sign-in that is not finished gives up by itself after five minutes.

After a successful sign-in, Google Drive is mounted at `~/Google Drive` when `mount.automount` is enabled, which is the default. You can also mount and unmount by hand:

```bash
argvus-connect mount
argvus-connect unmount
```

## The folder

- The default mount point is `~/Google Drive`. Set `mount.path` in the configuration to use another absolute path. The folder is created when it does not exist. A directory that is not empty is refused, because files under a mount point would be hidden.
- Writing to the folder fails with `Read-only file system`.
- Google Docs, Sheets, Slides and other native Google files appear as `.desktop` link files, for example `Plan.desktop`. Opening one opens the document in the browser. Native files without a web link, and trashed files, are not shown.
- A `/` in a file name is shown as `／` (full-width solidus). When two entries of one folder have the same name, the second one gets a number: `report (2).pdf`, or `Photos (2)` for a folder or a name without an extension. The numbers stay the same across restarts.
- Changes on Google Drive are checked every 60 seconds by default. **Check for changes** in the window, the terminal interface or `argvus-connect sync` checks now.

## Interfaces

| Command | Result |
|---|---|
| `argvus-connect` | Opens the GTK window when a display is available. Otherwise it opens the terminal interface. |
| `argvus-connect --gui` | Opens the GTK window. The window opens at `1380 × 840`, the size of the ARGVUS Control Center; in ARGVUS it floats, centered on the screen. |
| `argvus-connect --tui` | Opens the terminal interface. Started outside a terminal, it opens one through `argvus tui-terminal` when ARGVUS is installed. |
| `argvus-connect status [--json]` | Shows the account, the mount, the updates and the cache. `--json` prints the status as JSON. |
| `argvus-connect configure` | Sets the Google client (`--client-id` with `--client-secret`, or `--credentials-file`). |
| `argvus-connect login` | Signs in to Google Drive and waits for the result. |
| `argvus-connect logout` | Signs out. |
| `argvus-connect mount`, `unmount` | Mounts or unmounts the folder. |
| `argvus-connect sync` | Checks Google Drive for changes now. |
| `argvus-connect clear-cache` | Removes the downloaded file blocks. |

`--gui` and `--tui` cannot be combined. The same commands are available as `argvus connect`, with the same arguments, for example `argvus connect --tui` or `argvus connect sync`.

The window and the terminal interface show the same status and offer the same actions.

## Start with the session

The window and the terminal interface offer **Start with the session**, which enables the `argvus-connect.service` systemd user unit. With it enabled, the drive is mounted when you log in. **Do not start with the session** disables the unit. Without it, the background service starts when an interface or a command needs it.

## Sign out, unmount and cache

- **Sign out** unmounts the folder, removes the saved sign-in from the keyring, and clears the cache and the index snapshot. ARGVUS Connect does not call Google to revoke the authorization.
- **Unmount** removes the folder from the file manager. Files stay in Google Drive. If a file in the folder is open, the folder is detached at once and the open file keeps reading until it is closed. If the folder is still in place, the unmount reports that files are still open: close them and unmount again.
- **Clear cache** deletes the downloaded copies. They download again when opened.

The cache and the index snapshot are stored under `$XDG_CACHE_HOME/argvus/connect` (default `~/.cache/argvus/connect`). The cache keeps up to `cache.limit_mib` MiB of file blocks.

## Configuration

The configuration file is `$XDG_CONFIG_HOME/argvus/connect/config.toml` (default `~/.config/argvus/connect/config.toml`). It is private (mode 0600) because it holds your OAuth client. The background service writes it; the window, the terminal interface and the command line change it through the service.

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

| Key | Default | Meaning |
|---|---|---|
| `google.client_id`, `google.client_secret` | empty | Your OAuth client (Desktop app). |
| `mount.path` | `~/Google Drive` | Mount point. Must be an absolute path. |
| `mount.automount` | `true` | Mounts the drive when the service starts with a signed-in account. |
| `cache.limit_mib` | `2048` | Disk space for downloaded file blocks, in MiB. The minimum is 64. |
| `sync.poll_interval_seconds` | `60` | Seconds between checks for remote changes. The minimum is 15. |

The refresh token is not in this file. It is stored in the Secret Service keyring, for example GNOME Keyring.

## Troubleshooting

- **"ARGVUS Connect has not completed the Google verification process. The app is currently being tested, and can only be accessed by developer-approved testers."** (Error 403: access_denied). The Google account chosen in the browser is not a test user. Add it under **Audience** > **Test users**, or publish the app, then run `argvus-connect login` again.
- **Signed out every week.** The app is in **Testing** status, and Google expires its sign-in after 7 days. Sign in again with `argvus-connect login`, or publish the app (**Audience** > **Publish app**).
- **"Google hasn't verified this app".** Expected for an app you created yourself, including in production. Choose **Advanced**, then continue for your own use.
- **"No keyring service is running".** Install and start `gnome-keyring`, or another Secret Service provider, then sign in again. If the message says the keyring is locked, unlock it and try again.
- **"Files … are still open", or "Device or resource busy" when unmounting.** A program is using a file in the folder. Close it and unmount again.
- **"is not empty" when mounting.** The mount point already has files. Move or empty that folder, or set `mount.path` to another directory.
- **"Google Drive cannot be reached".** Check the network connection, then run `argvus-connect sync`.
- **"The cache cannot be used".** Run `argvus-connect clear-cache`. If it persists, check the free disk space in `$XDG_CACHE_HOME/argvus/connect`.
- **Service logs.** Run `journalctl --user -u argvus-connect.service`.
