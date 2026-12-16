//! "Start with the session": the systemd user unit of the daemon.

use argvus_connect_core::SERVICE_UNIT;
use std::process::Command;

#[derive(Debug, thiserror::Error)]
pub enum AutostartError {
  #[error("cannot run systemctl: {0}")]
  Spawn(std::io::Error),
  #[error("systemctl --user {action} {SERVICE_UNIT} failed: {output}")]
  Failed {
    action: &'static str,
    output: String,
  },
}

/// Reads and changes whether the daemon starts with the graphical session.
pub struct Autostart;

impl Autostart {
  /// `None` when systemd is not available (the daemon then runs on demand
  /// through D-Bus activation only).
  pub fn is_enabled() -> Option<bool> {
    let output = Command::new("systemctl")
      .args(["--user", "is-enabled", SERVICE_UNIT])
      .output()
      .ok()?;
    let state = String::from_utf8_lossy(&output.stdout);
    match state.trim() {
      "enabled" | "enabled-runtime" => Some(true),
      "disabled" => Some(false),
      // "not-found" (unit not installed), "masked" and the like: not ours to change.
      _ => None,
    }
  }

  pub fn set_enabled(enabled: bool) -> Result<(), AutostartError> {
    let action = if enabled { "enable" } else { "disable" };
    let output = Command::new("systemctl")
      .args(["--user", action, SERVICE_UNIT])
      .output()
      .map_err(AutostartError::Spawn)?;
    if output.status.success() {
      return Ok(());
    }
    Err(AutostartError::Failed {
      action,
      output: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
    })
  }
}
