# ARGVUS Connect

Google Drive on the Linux desktop, mounted as a read-only folder through FUSE3.

ARGVUS Connect shows your Google Drive as a folder, for example `~/Google Drive`, so that your file manager and other programs can open and read your files. The folder is read-only: writing to it fails with `Read-only file system`. Uploads and two-way synchronization are not part of this version. Google Docs, Sheets and Slides appear as link files that open in the browser. Google Photos is not supported.

ARGVUS Connect is an independent, optional part of ARGVUS. It does not need the ARGVUS desktop. When `argvus` is installed, `argvus connect` starts it.

## Features

- Read-only Google Drive folder through FUSE3, mounted by the background service.
- A GTK 4 window and a terminal interface (`--tui`) with the same status and actions.
- A command line: `status`, `configure`, `login`, `logout`, `mount`, `unmount`, `sync` and `clear-cache`.
- Start with the session through the `argvus-connect.service` systemd user unit.
- Your own Google OAuth client: no client is shipped with the project.

## Install

```sh
sudo pacman -S argvus-connect
```

Optional packages: `argvus` (theme, language and the `argvus connect` command) and `gnome-keyring` (or another Secret Service provider), which stores the Google sign-in.

## First steps

1. Create a Desktop app OAuth client in your Google Cloud project and enable the Google Drive API. The full steps are in the documentation.
2. Give the client to ARGVUS Connect:

   ```sh
   argvus-connect configure --credentials-file ~/Downloads/client_secret_….json
   ```

3. Sign in and mount:

   ```sh
   argvus-connect login
   ```

Run `argvus-connect` (or `argvus connect`) to open the window.

## Documentation

The user documentation is in [`docs/`](docs/), one folder per language, starting with [`docs/en/index.md`](docs/en/index.md).

For building, testing and packaging, see [DEVELOPMENT.md](DEVELOPMENT.md).

## Build from source

The workspace uses the shared ARGVUS crates from the `argvus` workspace, which must be checked out next to this repository as `../argvus`.

```sh
cargo build --workspace --locked
make check
make package
```

`make package` creates the Arch package in `build/dist/`, and keeps the current package without rebuilding when nothing changed since the last build.

## License

GPL-3.0-only. See [LICENSE](LICENSE).
