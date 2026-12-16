//! User configuration (`config.toml`).
//!
//! The daemon is the only writer: interfaces change the configuration through
//! its D-Bus methods, so two processes never race on the file. The file is
//! private (mode 0600) because it holds the OAuth client of the user.

use crate::atomic;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Schema version written to new files. Older files without the field are version 1.
pub const CONFIG_VERSION: u32 = 1;

const MIB: u64 = 1024 * 1024;
const DEFAULT_CACHE_LIMIT_MIB: u64 = 2048;
const MINIMUM_CACHE_LIMIT_MIB: u64 = 64;
const DEFAULT_POLL_INTERVAL_SECONDS: u64 = 60;
const MINIMUM_POLL_INTERVAL_SECONDS: u64 = 15;

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
  #[error("cannot read {path}: {source}")]
  Read { path: PathBuf, source: io::Error },
  #[error("cannot write {path}: {source}")]
  Write { path: PathBuf, source: io::Error },
  #[error("{path} is not valid: {message}")]
  Invalid { path: PathBuf, message: String },
}

/// The OAuth client that the user created in the Google Cloud console.
///
/// Google issues "Desktop app" clients with a secret that is not confidential
/// (it ships inside every installed copy), but the file stays private anyway.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GoogleClient {
  pub client_id: String,
  pub client_secret: String,
}

impl GoogleClient {
  pub fn is_configured(&self) -> bool {
    !self.client_id.is_empty() && !self.client_secret.is_empty()
  }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MountSettings {
  /// Mount point. Empty means `~/Google Drive`.
  pub path: Option<PathBuf>,
  /// Mount the drive as soon as the daemon starts with a signed-in account.
  pub automount: bool,
  /// Refuse every change, even when the sign-in allows writing.
  pub read_only: bool,
}

impl Default for MountSettings {
  fn default() -> Self {
    Self {
      path: None,
      automount: true,
      read_only: false,
    }
  }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CacheSettings {
  /// Disk space kept for downloaded file blocks, in MiB.
  pub limit_mib: u64,
}

impl Default for CacheSettings {
  fn default() -> Self {
    Self {
      limit_mib: DEFAULT_CACHE_LIMIT_MIB,
    }
  }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SyncSettings {
  /// Seconds between two checks for remote changes.
  pub poll_interval_seconds: u64,
}

impl Default for SyncSettings {
  fn default() -> Self {
    Self {
      poll_interval_seconds: DEFAULT_POLL_INTERVAL_SECONDS,
    }
  }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
  pub version: u32,
  pub google: GoogleClient,
  pub mount: MountSettings,
  pub cache: CacheSettings,
  pub sync: SyncSettings,
}

impl Default for Config {
  fn default() -> Self {
    Self {
      version: CONFIG_VERSION,
      google: GoogleClient::default(),
      mount: MountSettings::default(),
      cache: CacheSettings::default(),
      sync: SyncSettings::default(),
    }
  }
}

impl Config {
  /// Loads the file at `path`. A missing file is the default configuration.
  pub fn load(path: &Path) -> Result<Self, ConfigError> {
    let contents = match fs::read_to_string(path) {
      Ok(contents) => contents,
      Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
      Err(source) => {
        return Err(ConfigError::Read {
          path: path.to_path_buf(),
          source,
        });
      }
    };
    let invalid = |message: String| ConfigError::Invalid {
      path: path.to_path_buf(),
      message,
    };
    let config: Self = toml::from_str(&contents).map_err(|error| invalid(error.to_string()))?;
    config.validate().map_err(invalid)?;
    Ok(config)
  }

  /// Writes the configuration atomically with private permissions.
  pub fn save(&self, path: &Path) -> Result<(), ConfigError> {
    let write_error = |source| ConfigError::Write {
      path: path.to_path_buf(),
      source,
    };
    let contents = toml::to_string_pretty(self)
      .map_err(|error| write_error(io::Error::new(io::ErrorKind::InvalidData, error)))?;
    atomic::write(path, contents.as_bytes(), atomic::PRIVATE_FILE_MODE).map_err(write_error)
  }

  fn validate(&self) -> Result<(), String> {
    if self.version > CONFIG_VERSION {
      return Err(format!(
        "version {} is newer than this release supports ({CONFIG_VERSION})",
        self.version
      ));
    }
    if self.cache.limit_mib < MINIMUM_CACHE_LIMIT_MIB {
      return Err(format!(
        "cache.limit_mib must be at least {MINIMUM_CACHE_LIMIT_MIB}"
      ));
    }
    if self.sync.poll_interval_seconds < MINIMUM_POLL_INTERVAL_SECONDS {
      return Err(format!(
        "sync.poll_interval_seconds must be at least {MINIMUM_POLL_INTERVAL_SECONDS}"
      ));
    }
    if let Some(path) = &self.mount.path
      && !path.is_absolute()
    {
      return Err("mount.path must be an absolute path".to_owned());
    }
    Ok(())
  }

  pub fn cache_limit_bytes(&self) -> u64 {
    self.cache.limit_mib.saturating_mul(MIB)
  }

  /// The configured mount point, or `default` when none is set.
  pub fn mount_point(&self, default: PathBuf) -> PathBuf {
    self.mount.path.clone().unwrap_or(default)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn missing_file_is_default_configuration() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let config = Config::load(&directory.path().join("config.toml")).expect("load");
    assert_eq!(config, Config::default());
    assert!(!config.google.is_configured());
  }

  #[test]
  fn saved_configuration_loads_back() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let path = directory.path().join("config.toml");
    let mut config = Config {
      google: GoogleClient {
        client_id: "id.apps.googleusercontent.com".to_owned(),
        client_secret: "secret".to_owned(),
      },
      ..Config::default()
    };
    config.mount.path = Some("/mnt/drive".into());
    config.save(&path).expect("save");

    let loaded = Config::load(&path).expect("load");
    assert_eq!(loaded, config);
    assert!(loaded.google.is_configured());
  }

  #[test]
  fn partial_file_keeps_defaults_for_missing_sections() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let path = directory.path().join("config.toml");
    fs::write(&path, "[cache]\nlimit_mib = 512\n").expect("write");

    let loaded = Config::load(&path).expect("load");
    assert_eq!(loaded.cache_limit_bytes(), 512 * MIB);
    assert_eq!(loaded.sync, SyncSettings::default());
    assert!(loaded.mount.automount);
    assert!(!loaded.mount.read_only, "writing is on by default");
  }

  #[test]
  fn rejects_values_out_of_range() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let path = directory.path().join("config.toml");
    for contents in [
      "[cache]\nlimit_mib = 1\n",
      "[sync]\npoll_interval_seconds = 1\n",
      "[mount]\npath = \"relative\"\n",
      "version = 99\n",
      "unknown = true\n",
    ] {
      fs::write(&path, contents).expect("write");
      assert!(
        matches!(Config::load(&path), Err(ConfigError::Invalid { .. })),
        "{contents} must be rejected"
      );
    }
  }
}
