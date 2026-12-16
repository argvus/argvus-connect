//! Daemon calls off the interface thread.
//!
//! A D-Bus call can wait for the daemon (activation, an unmount that waits
//! for busy files), so neither the GTK main loop nor the TUI event loop calls
//! the daemon directly. They send a [`ClientRequest`] and read
//! [`ClientEvent`]s back.

use crate::autostart::Autostart;
use crate::connection::{ClientError, DaemonClient};
use argvus_connect_ipc::Status;
use std::sync::mpsc::{self, Receiver, Sender};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientRequest {
  Refresh,
  Configure {
    client_id: String,
    client_secret: String,
  },
  SignIn,
  CancelSignIn,
  SignOut,
  Mount,
  Unmount,
  SyncNow,
  ClearCache,
  SetAutostart(bool),
}

#[derive(Debug)]
pub enum ClientEvent {
  /// A new status, from a refresh or from the `StatusChanged` signal.
  Status(Status),
  /// Whether the daemon starts with the session (`None`: unknown).
  Autostart(Option<bool>),
  /// The sign-in page to open in the browser.
  SignInUrl(String),
  /// A request finished; the interface can drop its busy indicator.
  Done(ClientRequest),
  /// A request failed. `message_key` is the translated message to show.
  Failed {
    request: ClientRequest,
    message_key: &'static str,
    detail: String,
  },
}

/// Sends requests to the worker thread.
#[derive(Clone)]
pub struct ClientWorker {
  requests: Sender<ClientRequest>,
}

impl ClientWorker {
  /// Starts the worker and the signal watcher. `notify` runs after every
  /// event is queued, so an interface can wake its loop.
  pub fn spawn(
    notify: impl Fn() + Send + Sync + Clone + 'static,
  ) -> std::io::Result<(Self, Receiver<ClientEvent>)> {
    let (requests, inbox) = mpsc::channel();
    let (events, receiver) = mpsc::channel();
    let watcher_events = events.clone();
    let watcher_notify = notify.clone();
    std::thread::Builder::new()
      .name("connect-client".to_owned())
      .spawn(move || serve(&inbox, &events, &notify))?;
    std::thread::Builder::new()
      .name("connect-signals".to_owned())
      .spawn(move || watch(&watcher_events, &watcher_notify))?;
    let worker = Self { requests };
    worker.send(ClientRequest::Refresh);
    Ok((worker, receiver))
  }

  pub fn send(&self, request: ClientRequest) {
    // The worker only stops when the interface is closing.
    let _ = self.requests.send(request);
  }
}

fn serve(inbox: &Receiver<ClientRequest>, events: &Sender<ClientEvent>, notify: &dyn Fn()) {
  let mut client: Option<DaemonClient> = None;
  let emit = |event: ClientEvent| {
    let delivered = events.send(event).is_ok();
    notify();
    delivered
  };
  for request in inbox {
    if client.is_none() {
      match DaemonClient::connect() {
        Ok(connected) => client = Some(connected),
        Err(error) => {
          if !emit(failure(request, &error)) {
            return;
          }
          continue;
        }
      }
    }
    let Some(daemon) = &client else { continue };
    let result = run(daemon, &request, &emit);
    let event = match result {
      Ok(()) => ClientEvent::Done(request),
      Err(error) => {
        // A broken connection is rebuilt on the next request.
        if matches!(error, ClientError::Unavailable(_)) {
          client = None;
        }
        failure(request, &error)
      }
    };
    if !emit(event) {
      return;
    }
  }
}

fn run(
  daemon: &DaemonClient,
  request: &ClientRequest,
  emit: &dyn Fn(ClientEvent) -> bool,
) -> Result<(), ClientError> {
  match request {
    ClientRequest::Refresh => {
      emit(ClientEvent::Status(daemon.status()?));
      emit(ClientEvent::Autostart(Autostart::is_enabled()));
    }
    ClientRequest::Configure {
      client_id,
      client_secret,
    } => daemon.configure(client_id, client_secret)?,
    ClientRequest::SignIn => {
      let url = daemon.begin_login()?;
      emit(ClientEvent::SignInUrl(url));
    }
    ClientRequest::CancelSignIn => daemon.cancel_login()?,
    ClientRequest::SignOut => daemon.logout()?,
    ClientRequest::Mount => daemon.mount()?,
    ClientRequest::Unmount => daemon.unmount()?,
    ClientRequest::SyncNow => daemon.sync_now()?,
    ClientRequest::ClearCache => daemon.clear_cache()?,
    ClientRequest::SetAutostart(enabled) => {
      let result = Autostart::set_enabled(*enabled);
      emit(ClientEvent::Autostart(Autostart::is_enabled()));
      if let Err(error) = result {
        return Err(ClientError::Daemon(
          argvus_connect_ipc::ConnectError::Failed(error.to_string()),
        ));
      }
    }
  }
  Ok(())
}

fn failure(request: ClientRequest, error: &ClientError) -> ClientEvent {
  log::warn!("{error}");
  ClientEvent::Failed {
    request,
    message_key: error.message_key(),
    detail: error.to_string(),
  }
}

/// Forwards `StatusChanged` signals. Reconnects when the daemon restarts and
/// stops once the interface dropped its receiver.
fn watch(events: &Sender<ClientEvent>, notify: &dyn Fn()) {
  const RETRY: std::time::Duration = std::time::Duration::from_secs(2);
  let mut listening = true;
  while listening {
    let watched = DaemonClient::connect().and_then(|client| {
      client.watch(|status| {
        listening = events.send(ClientEvent::Status(status)).is_ok();
        notify();
        listening
      })
    });
    if let Err(error) = watched {
      log::debug!("status watcher: {error}");
    }
    if listening {
      std::thread::sleep(RETRY);
    }
  }
}
