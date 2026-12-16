//! Mounting, unmounting and recovery of stale mounts.

use crate::filesystem::DriveFs;
use fuser::{BackgroundSession, Config, MountOption};
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

/// FUSE worker threads. Reads block on downloads and closes on uploads, so
/// several run in parallel and one long upload does not stop the listing.
const WORKER_THREADS: usize = 8;
/// Source name shown by `mount` and `findmnt`.
const FILESYSTEM_NAME: &str = "argvus-connect";
const FILESYSTEM_SUBTYPE: &str = "google-drive";
const UNMOUNT_HELPER: &str = "fusermount3";

#[derive(Debug, thiserror::Error)]
pub enum MountError {
  #[error("cannot create the mount point {path}: {source}")]
  CreateMountPoint { path: PathBuf, source: io::Error },
  #[error("{0} is not a directory")]
  NotADirectory(PathBuf),
  /// Mounting over files would hide them until the drive is unmounted.
  #[error("{0} is not empty")]
  NotEmpty(PathBuf),
  #[error("cannot mount on {path}: {source}")]
  Mount { path: PathBuf, source: io::Error },
}

/// A live mount. Dropping it also unmounts, but [`MountHandle::unmount`]
/// reports whether the unmount worked.
pub struct MountHandle {
  session: BackgroundSession,
  path: PathBuf,
}

impl MountHandle {
  pub fn path(&self) -> &Path {
    &self.path
  }

  /// Unmounts and waits for the FUSE threads to finish.
  pub fn unmount(self) -> io::Result<()> {
    self.session.umount_and_join()
  }
}

/// Mounts `filesystem` at `path`, creating the directory when missing. The
/// mount is read-only unless the filesystem accepts writes.
pub fn mount(filesystem: DriveFs, path: &Path) -> Result<MountHandle, MountError> {
  if is_stale_mount(path) {
    cleanup_stale_mount(path);
  }
  std::fs::create_dir_all(path).map_err(|source| MountError::CreateMountPoint {
    path: path.to_path_buf(),
    source,
  })?;
  if !path.is_dir() {
    return Err(MountError::NotADirectory(path.to_path_buf()));
  }
  let has_entries = std::fs::read_dir(path)
    .map_err(|source| MountError::Mount {
      path: path.to_path_buf(),
      source,
    })?
    .next()
    .is_some();
  if has_entries {
    return Err(MountError::NotEmpty(path.to_path_buf()));
  }

  let mut options = vec![
    if filesystem.is_writable() {
      MountOption::RW
    } else {
      MountOption::RO
    },
    MountOption::NoDev,
    MountOption::NoSuid,
    MountOption::NoExec,
    MountOption::DefaultPermissions,
    MountOption::FSName(FILESYSTEM_NAME.to_owned()),
    MountOption::Subtype(FILESYSTEM_SUBTYPE.to_owned()),
  ];
  // AutoUnmount lets fusermount3 remove the mount if the daemon dies without
  // unmounting (a crash or SIGKILL), so no "Transport endpoint is not
  // connected" directory is left behind.
  options.push(MountOption::AutoUnmount);
  let mut config = Config::default();
  config.mount_options = options;
  config.n_threads = Some(WORKER_THREADS);

  match fuser::spawn_mount(filesystem, path, &config) {
    Ok(session) => Ok(MountHandle {
      session,
      path: path.to_path_buf(),
    }),
    Err(source) => Err(MountError::Mount {
      path: path.to_path_buf(),
      source,
    }),
  }
}

/// Whether a filesystem is mounted at `path` (its device differs from its parent's).
pub fn is_mount_point(path: &Path) -> bool {
  use std::os::unix::fs::MetadataExt;
  let Some(parent) = path.parent() else {
    return false;
  };
  match (std::fs::metadata(path), std::fs::metadata(parent)) {
    (Ok(mounted), Ok(parent)) => mounted.dev() != parent.dev(),
    // A stale FUSE mount fails to stat, but is still in the mount table.
    (Err(_), Ok(_)) => is_stale_mount(path),
    _ => false,
  }
}

/// Whether `path` is a FUSE mount whose process is gone.
pub fn is_stale_mount(path: &Path) -> bool {
  match std::fs::metadata(path) {
    Ok(_) => false,
    Err(error) => error.raw_os_error() == Some(libc::ENOTCONN),
  }
}

/// Lazily unmounts a stale mount left by a previous daemon.
pub fn cleanup_stale_mount(path: &Path) {
  log::info!("removing stale mount {}", path.display());
  match Command::new(UNMOUNT_HELPER)
    .args(["-u", "-z", "--"])
    .arg(path)
    .status()
  {
    Ok(status) if status.success() => {}
    Ok(status) => log::warn!("{UNMOUNT_HELPER} -u {} ended with {status}", path.display()),
    Err(error) => log::warn!("cannot run {UNMOUNT_HELPER}: {error}"),
  }
}
