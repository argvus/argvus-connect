//! Blocking connection to the daemon.

use argvus_connect_ipc::{ConnectError, ConnectProxyBlocking, Status};

#[derive(Debug, thiserror::Error)]
pub enum ClientError {
  /// The session bus is missing, or the daemon is neither running nor activatable.
  #[error("the ARGVUS Connect service is not available: {0}")]
  Unavailable(String),
  #[error(transparent)]
  Daemon(#[from] ConnectError),
}

impl From<zbus::Error> for ClientError {
  fn from(error: zbus::Error) -> Self {
    Self::Unavailable(error.to_string())
  }
}

impl ClientError {
  /// Key of the translated message for this error.
  pub fn message_key(&self) -> &'static str {
    match self {
      Self::Unavailable(_) => "error.service_unavailable",
      Self::Daemon(ConnectError::NotConfigured(_)) => "error.not_configured",
      Self::Daemon(ConnectError::NotSignedIn(_)) => "error.not_signed_in",
      Self::Daemon(ConnectError::InvalidArgument(_)) => "error.invalid_argument",
      Self::Daemon(ConnectError::Busy(_)) => "error.mount_busy",
      Self::Daemon(ConnectError::ZBus(_)) => "error.service_unavailable",
      Self::Daemon(ConnectError::Failed(_)) => "error.failed",
    }
  }
}

/// The daemon's methods, called on the session bus.
///
/// The first call starts the daemon through D-Bus activation when it is not
/// running yet.
pub struct DaemonClient {
  proxy: ConnectProxyBlocking<'static>,
}

impl DaemonClient {
  pub fn connect() -> Result<Self, ClientError> {
    let connection = zbus::blocking::Connection::session()?;
    let proxy = ConnectProxyBlocking::new(&connection)?;
    Ok(Self { proxy })
  }

  pub fn status(&self) -> Result<Status, ClientError> {
    Ok(self.proxy.status()?)
  }

  pub fn configure(&self, client_id: &str, client_secret: &str) -> Result<(), ClientError> {
    Ok(self.proxy.configure(client_id, client_secret)?)
  }

  pub fn begin_login(&self) -> Result<String, ClientError> {
    Ok(self.proxy.begin_login()?)
  }

  pub fn cancel_login(&self) -> Result<(), ClientError> {
    Ok(self.proxy.cancel_login()?)
  }

  pub fn logout(&self) -> Result<(), ClientError> {
    Ok(self.proxy.logout()?)
  }

  pub fn mount(&self) -> Result<(), ClientError> {
    Ok(self.proxy.mount()?)
  }

  pub fn unmount(&self) -> Result<(), ClientError> {
    Ok(self.proxy.unmount()?)
  }

  pub fn sync_now(&self) -> Result<(), ClientError> {
    Ok(self.proxy.sync_now()?)
  }

  pub fn clear_cache(&self) -> Result<(), ClientError> {
    Ok(self.proxy.clear_cache()?)
  }

  /// Subscribes to `StatusChanged`. Subscribe before the call whose result
  /// you wait for, or a fast change may come before the subscription.
  pub fn status_changes(&self) -> Result<StatusChanges, ClientError> {
    Ok(StatusChanges {
      signals: self.proxy.receive_status_changed()?,
    })
  }

  /// Calls `on_status` for every `StatusChanged` signal until the connection
  /// closes or `on_status` returns `false`.
  pub fn watch(&self, on_status: impl FnMut(Status) -> bool) -> Result<(), ClientError> {
    self.status_changes()?.watch(on_status)
  }
}

/// A `StatusChanged` subscription.
pub struct StatusChanges {
  signals: argvus_connect_ipc::StatusChangedIterator,
}

impl StatusChanges {
  /// Calls `on_status` for every signal until the connection closes or
  /// `on_status` returns `false`.
  pub fn watch(self, mut on_status: impl FnMut(Status) -> bool) -> Result<(), ClientError> {
    for signal in self.signals {
      if !on_status(signal.args()?.status) {
        break;
      }
    }
    Ok(())
  }
}
