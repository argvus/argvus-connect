//! The `org.argvus.Connect1` object.
//!
//! Methods forward a command to the controller and wait for its answer. The
//! controller never does slow work on its own thread, so the wait is short.

use crate::board::StatusBoard;
use crate::controller::{Command, Reply};
use argvus_connect_ipc::{ConnectError, Status};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use zbus::object_server::SignalEmitter;

/// Upper bound for a controller answer. Unmounting waits up to five seconds
/// for busy files, so this leaves a margin.
const REPLY_TIMEOUT: Duration = Duration::from_secs(20);

pub struct ConnectService {
  // zbus requires the object to be Sync; Sender is only Send.
  commands: Mutex<Sender<Command>>,
  board: Arc<StatusBoard>,
}

impl ConnectService {
  pub fn new(commands: Sender<Command>, board: Arc<StatusBoard>) -> Self {
    Self {
      commands: Mutex::new(commands),
      board,
    }
  }

  fn request<T>(&self, make: impl FnOnce(Reply<T>) -> Command) -> Result<T, ConnectError> {
    let (reply, answer) = mpsc::channel();
    self
      .commands
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .send(make(reply))
      .map_err(|_| ConnectError::Failed("the daemon is shutting down".to_owned()))?;
    answer
      .recv_timeout(REPLY_TIMEOUT)
      .map_err(|_| ConnectError::Failed("the daemon did not answer in time".to_owned()))?
  }
}

#[zbus::interface(name = "org.argvus.Connect1")]
impl ConnectService {
  fn status(&self) -> Status {
    self.board.snapshot()
  }

  fn configure(&self, client_id: String, client_secret: String) -> Result<(), ConnectError> {
    self.request(|reply| Command::Configure {
      client_id,
      client_secret,
      reply,
    })
  }

  fn begin_login(&self) -> Result<String, ConnectError> {
    self.request(|reply| Command::BeginLogin { reply })
  }

  fn cancel_login(&self) -> Result<(), ConnectError> {
    self.request(|reply| Command::CancelLogin { reply })
  }

  fn logout(&self) -> Result<(), ConnectError> {
    self.request(|reply| Command::Logout { reply })
  }

  fn mount(&self) -> Result<(), ConnectError> {
    self.request(|reply| Command::Mount { reply })
  }

  fn unmount(&self) -> Result<(), ConnectError> {
    self.request(|reply| Command::Unmount { reply })
  }

  fn sync_now(&self) -> Result<(), ConnectError> {
    self.request(|reply| Command::SyncNow { reply })
  }

  fn clear_cache(&self) -> Result<(), ConnectError> {
    self.request(|reply| Command::ClearCache { reply })
  }

  #[zbus(signal)]
  pub async fn status_changed(emitter: &SignalEmitter<'_>, status: Status) -> zbus::Result<()>;
}
