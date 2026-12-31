# Development

Guide for developers who build, test and package ARGVUS Connect (part of the [ARGVUS](https://github.com/argvus) organization).

## Layout

```text
crates/
  core/      shared model, configuration file (config.toml), XDG paths, texts
  google/    Google Drive provider: OAuth loopback flow with PKCE, Drive API v3,
             refresh token in the Secret Service keyring
  sync/      remote file index: Catalog -> immutable Tree with stable inodes and
             valid Linux names; Synchronizer swaps in each new tree
  cache/     disk cache of file content in fixed-size blocks, keyed by file ID and revision
  fs/        FUSE3 filesystem (reads and writes), mounted through fusermount3
  ipc/       D-Bus contract of org.argvus.Connect1
  daemon/    argvus-connect-daemon: owns org.argvus.Connect1 and the controller
  client/    logic shared by the interfaces: status view, actions, autostart
  gtk/       GTK 4 window
  tui/       terminal interface (Ratatui, ARGVUS shared chrome)
  main/      the argvus-connect command (window, terminal interface, CLI)
packaging/
  archlinux/
    pkgbuilds/
      local/   PKGBUILD for local builds (from the working tree)
      remote/  PKGBUILD for release builds (from a version tag)
    src/       package-owned files: systemd user unit, D-Bus service, desktop
               entry, icons and the i18n catalogs (usr/share/argvus/i18n)
tools/sh/      source archive and makepkg driver (pkgbuild_local.sh)
```

The package installs `/usr/bin/argvus-connect`, the daemon at `/usr/lib/argvus-connect/argvus-connect-daemon`, the systemd user unit `argvus-connect.service` and the D-Bus activation file `org.argvus.Connect1.service`.

## Requirements

- Arch Linux with `base-devel`, `git`, `make`, `pacman-contrib` and `shellcheck`.
- The Rust toolchain pinned in `rust-toolchain.toml` (with `clippy` and `rustfmt`).
- The ARGVUS workspace checked out next to this repository as `../argvus`. The crates `argvus-i18n-core`, `argvus-theme`, `argvus-theme-selector` and `argvus-tui` are path dependencies on `../argvus/crates/...` (see the root `Cargo.toml`).
- Optional: `cargo-audit`, `cargo-deny`, `cargo-machete` (for `make audit`, `make deny` and `make machete`) and `git-cliff` (for `make changelog`).

```sh
sudo pacman -S --needed base-devel cargo git make pacman-contrib shellcheck
```

## Build and check

```sh
cargo build --workspace --locked   # debug build (make rust-build)
make release                       # release build after make check
make check                         # shell lint, rustfmt check, clippy, tests
```

`.cargo/config.toml` sets `ARGVUS_I18N_DIR` to `packaging/archlinux/src/usr/share/argvus/i18n`, so `cargo run` and `cargo test` read the catalogs of this tree before the package is installed.

Run the window or the terminal interface from the build tree with the same environment:

```sh
cargo run -p argvus-connect -- status
```

## Test endpoints

The Google endpoints can be redirected to a local fake server (`crates/google/src/endpoints.rs`):

| Variable | Replaces |
|---|---|
| `ARGVUS_CONNECT_GOOGLE_AUTH_URL` | the OAuth authorization URL |
| `ARGVUS_CONNECT_GOOGLE_TOKEN_URL` | the OAuth token URL |
| `ARGVUS_CONNECT_GOOGLE_DRIVE_URL` | the Drive API v3 base URL |
| `ARGVUS_CONNECT_GOOGLE_UPLOAD_URL` | the Drive upload API base URL (default `https://www.googleapis.com/upload/drive/v3`) |

Use these variables only for a local fake server. Do not point a real account at one.

## Translations

The user interface strings are in `packaging/archlinux/src/usr/share/argvus/i18n/<locale>/connect.json`, one catalog per locale. `crates/core/tests/catalogs.rs` checks that every locale has every key of the English catalog. Add or change keys in every catalog.

## Documentation

The user documentation is in `docs/<locale>/index.md`, one page per language. Whenever user-visible behavior, configuration, commands or paths change, update every language folder in the same change. Do not create a locale folder without a full translation.

## Packaging

Both PKGBUILDs depend on `dbus`, `fuse3`, `gcc-libs`, `glib2`, `glibc`, `gtk4`, `hicolor-icon-theme` and `xdg-utils`. The optional dependencies are `argvus` and `gnome-keyring`. ARGVUS Connect does not require the ARGVUS desktop.

```sh
make validate   # skeleton sync check, shellcheck, cargo metadata, makepkg --printsrcinfo for both PKGBUILDs
make package    # the package in build/dist/ (make check runs first unless it is up to date)
make install    # install the local package with pacman
make clean      # remove build/ and cargo outputs
```

- `build/artifacts/` keeps the source archive and the `src/` and `pkg/` trees for inspection.
- `build/cargo-target/` caches Cargo artifacts between runs.
- `make package` (and `make build`) skips `make check` and the package build when nothing changed since the last build. The fingerprint covers the project sources, the `../argvus` crates it uses (its `docs/`, `tools/`, `build/`, `target/` and `.git`, among others, are left out), the build script, the makepkg configuration, the Rust toolchain and the `CARGO_*`/`RUST*` environment. `make build FORCE=1` always runs the checks and builds again.
- The local driver checks the `makedepends` and `checkdepends` with `pacman -T` and never installs them.

## Changelog and release

`CHANGELOG.md` is generated from Conventional Commits with git-cliff (`make changelog`). Pushing a tag `v*` starts `.github/workflows/release.yml`, which builds the package from the `remote` PKGBUILD. Set the version in both PKGBUILDs and in `Cargo.toml` before tagging. Read the workflow file for what it publishes.

## GitLab CI

`.gitlab-ci.yml` includes `ci/gitlab/arch-package.yml` from the GitLab project `orbitbits/packaging` (branch `main`). It sets only the inputs that differ from the defaults, such as `pkgbuild_dir` and `validate_command`.

- Merge request: `validate` runs `validate_command` as an unprivileged user, and `spellcheck` runs cspell on the changed files.
- Push to the default branch: the same two jobs are manual, to save GitLab compute minutes.
- Tag `v*`: `package` runs `make validate`, builds the Arch package, writes `SHA256SUMS` and keeps the artifact for one day. `release` creates the GitLab release. `publish` asks `orbitbits/packaging` to publish the package.

If the PKGBUILD names ARGVUS sources as GitHub archives, `package` creates them from the GitLab clones with `git archive`, so the PKGBUILD does not change. No secret is needed: `publish` uses `CI_JOB_TOKEN`.

GitLab and GitHub are independent. Push a tag to each platform to release there. Each platform builds its own copy, so the files of one version can differ. Configure only one of the two repositories as a package source.
