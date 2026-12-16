//! D-Bus contract of ARGVUS Connect.
//!
//! The daemon owns `org.argvus.Connect1` on the session bus. The GTK window,
//! the TUI, the command line and any other client (the ARGVUS Control Center,
//! a panel widget) use the [`ConnectProxyBlocking`] or [`ConnectProxy`]
//! generated here, so the names and types live in one place.

use serde::{Deserialize, Serialize};
use zvariant::Type;

pub const BUS_NAME: &str = "org.argvus.Connect1";
pub const OBJECT_PATH: &str = "/org/argvus/Connect1";
pub const INTERFACE: &str = "org.argvus.Connect1";

/// Whether an account can be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[zvariant(signature = "s")]
#[serde(rename_all = "kebab-case")]
pub enum AccountState {
  /// No OAuth client is configured yet.
  NotConfigured,
  SignedOut,
  /// A consent page is open; [`Status::login_url`] holds its address.
  SigningIn,
  SignedIn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[zvariant(signature = "s")]
#[serde(rename_all = "kebab-case")]
pub enum MountState {
  Unmounted,
  Mounting,
  Mounted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[zvariant(signature = "s")]
#[serde(rename_all = "kebab-case")]
pub enum SyncState {
  /// Up to date, or never synchronized when [`Status::last_sync_unix`] is 0.
  Idle,
  Syncing,
  Failed,
}

/// Whether the mounted folder accepts changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[zvariant(signature = "s")]
#[serde(rename_all = "kebab-case")]
pub enum Access {
  /// New files, folders, renames, moves and trash reach the drive.
  ReadWrite,
  /// The configuration asks for a read-only folder, or no account is signed in.
  ReadOnly,
  /// The sign-in did not grant the permission to change the drive: signing in
  /// again (and allowing it on the consent page) makes the folder writable.
  NeedsSignIn,
}

/// The last problem the daemon hit. Interfaces translate it; the detail is
/// technical text for logs and advanced users.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[zvariant(signature = "s")]
#[serde(rename_all = "kebab-case")]
pub enum Problem {
  None,
  /// The configuration file could not be read or written.
  Configuration,
  /// No Secret Service provider runs in the session.
  SecretServiceUnavailable,
  /// The keyring stayed locked.
  KeyringLocked,
  /// Google refused the stored authorization; the user must sign in again.
  AuthorizationRevoked,
  LoginDenied,
  LoginTimedOut,
  Network,
  /// Google answered with an error that is neither of the above.
  Provider,
  MountFailed,
  /// Files on the mount are still open, so it cannot be unmounted.
  MountBusy,
  Cache,
  /// Google Drive refused a change made in the folder; the detail names it.
  ChangeFailed,
}

/// Everything an interface shows about the daemon.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct Status {
  pub account: AccountState,
  /// E-mail of the signed-in account; empty otherwise.
  pub account_name: String,
  /// Consent page of a running sign-in; empty otherwise.
  pub login_url: String,
  pub mount: MountState,
  /// Where the drive is (or will be) mounted.
  pub mount_path: String,
  pub access: Access,
  pub sync: SyncState,
  /// Last successful synchronization, in seconds since the Unix epoch; 0 for never.
  pub last_sync_unix: i64,
  /// Files and folders in the mount, the root excluded.
  pub entries: u64,
  pub cache_used_bytes: u64,
  pub cache_limit_bytes: u64,
  pub problem: Problem,
  pub problem_detail: String,
}

/// Errors returned by the daemon's methods.
#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "org.argvus.Connect1.Error")]
pub enum ConnectError {
  #[zbus(error)]
  ZBus(zbus::Error),
  /// The OAuth client is not configured.
  NotConfigured(String),
  /// The action needs a signed-in account.
  NotSignedIn(String),
  InvalidArgument(String),
  /// Files on the mount are still open.
  Busy(String),
  Failed(String),
}

#[zbus::proxy(
  interface = "org.argvus.Connect1",
  default_service = "org.argvus.Connect1",
  default_path = "/org/argvus/Connect1"
)]
pub trait Connect {
  fn status(&self) -> Result<Status, ConnectError>;

  /// Stores the OAuth client of the user. Signs out a previous account.
  fn configure(&self, client_id: &str, client_secret: &str) -> Result<(), ConnectError>;

  /// Starts a sign-in and returns the consent page to open in a browser.
  fn begin_login(&self) -> Result<String, ConnectError>;

  fn cancel_login(&self) -> Result<(), ConnectError>;

  /// Unmounts, forgets the stored authorization and clears the cache.
  fn logout(&self) -> Result<(), ConnectError>;

  fn mount(&self) -> Result<(), ConnectError>;

  fn unmount(&self) -> Result<(), ConnectError>;

  /// Checks for remote changes now instead of waiting for the next poll.
  fn sync_now(&self) -> Result<(), ConnectError>;

  fn clear_cache(&self) -> Result<(), ConnectError>;

  #[zbus(signal)]
  fn status_changed(&self, status: Status) -> zbus::Result<()>;
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn status_has_a_stable_dbus_signature() {
    // Changing this signature breaks every client that is not rebuilt with
    // the daemon. All of them ship in this package; once another one exists,
    // bump the interface name instead.
    assert_eq!(Status::SIGNATURE.to_string(), "(sssssssxtttss)");
  }
}
