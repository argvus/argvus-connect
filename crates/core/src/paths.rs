//! XDG locations of ARGVUS Connect.
//!
//! User-owned files live under the `argvus` XDG directories, next to the rest
//! of the desktop, so a user who also runs ARGVUS finds them in one place:
//!
//! - `$XDG_CONFIG_HOME/argvus/connect/config.toml`: configuration;
//! - `$XDG_CACHE_HOME/argvus/connect/`: index snapshots, file blocks and the
//!   anonymous files of uploads in progress.

use std::env;
use std::path::{Path, PathBuf};

/// Directory name of ARGVUS Connect inside the `argvus` XDG directories.
const APPLICATION_DIRECTORY: &str = "connect";

/// Default mount point, relative to the home directory.
const DEFAULT_MOUNT_DIRECTORY: &str = "Google Drive";

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum PathsError {
  #[error("HOME is not set to an absolute path")]
  MissingHome,
}

/// Resolved locations for the current user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paths {
  home: PathBuf,
  config_dir: PathBuf,
  cache_dir: PathBuf,
}

impl Paths {
  /// Reads `HOME`, `XDG_CONFIG_HOME` and `XDG_CACHE_HOME`.
  pub fn from_environment() -> Result<Self, PathsError> {
    Self::from_values(
      env::var_os("HOME").map(PathBuf::from),
      env::var_os("XDG_CONFIG_HOME").map(PathBuf::from),
      env::var_os("XDG_CACHE_HOME").map(PathBuf::from),
    )
  }

  /// Resolves the locations from explicit values. Relative XDG values are
  /// ignored, as the XDG Base Directory specification requires.
  pub fn from_values(
    home: Option<PathBuf>,
    config_home: Option<PathBuf>,
    cache_home: Option<PathBuf>,
  ) -> Result<Self, PathsError> {
    let home = home
      .filter(|home| home.is_absolute())
      .ok_or(PathsError::MissingHome)?;
    let config_home = config_home
      .filter(|path| path.is_absolute())
      .unwrap_or_else(|| home.join(".config"));
    let cache_home = cache_home
      .filter(|path| path.is_absolute())
      .unwrap_or_else(|| home.join(".cache"));
    Ok(Self {
      config_dir: config_home.join("argvus").join(APPLICATION_DIRECTORY),
      cache_dir: cache_home.join("argvus").join(APPLICATION_DIRECTORY),
      home,
    })
  }

  pub fn home(&self) -> &Path {
    &self.home
  }

  pub fn config_file(&self) -> PathBuf {
    self.config_dir.join("config.toml")
  }

  pub fn cache_dir(&self) -> &Path {
    &self.cache_dir
  }

  /// Directory of the file blocks downloaded for reading.
  pub fn blocks_dir(&self) -> PathBuf {
    self.cache_dir.join("blocks")
  }

  /// Directory of the anonymous files that hold uploads written out of order.
  /// They have no name, so nothing is left behind, not even after a crash.
  pub fn uploads_dir(&self) -> PathBuf {
    self.cache_dir.join("uploads")
  }

  /// Snapshot of the remote file index, so a restart does not list the whole drive again.
  pub fn index_snapshot(&self) -> PathBuf {
    self.cache_dir.join("index.json")
  }

  pub fn default_mount_point(&self) -> PathBuf {
    self.home.join(DEFAULT_MOUNT_DIRECTORY)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn follows_xdg_directories_when_they_are_absolute() {
    let paths = Paths::from_values(
      Some("/home/user".into()),
      Some("/xdg/config".into()),
      Some("relative/cache".into()),
    )
    .expect("paths");

    assert_eq!(
      paths.config_file(),
      PathBuf::from("/xdg/config/argvus/connect/config.toml")
    );
    assert_eq!(
      paths.cache_dir(),
      Path::new("/home/user/.cache/argvus/connect")
    );
    assert_eq!(
      paths.default_mount_point(),
      PathBuf::from("/home/user/Google Drive")
    );
  }

  #[test]
  fn rejects_missing_or_relative_home() {
    assert_eq!(
      Paths::from_values(None, None, None),
      Err(PathsError::MissingHome)
    );
    assert_eq!(
      Paths::from_values(Some("home".into()), None, None),
      Err(PathsError::MissingHome)
    );
  }
}
