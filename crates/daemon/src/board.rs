//! The published status and its change signal.

use crate::service::ConnectService;
use argvus_connect_ipc::{Access, AccountState, MountState, Problem, Status, SyncState};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use zbus::blocking::object_server::InterfaceRef;

/// Holds the status that `Status()` returns and emits `StatusChanged` when it changes.
#[derive(Default)]
pub struct StatusBoard {
  status: Mutex<Option<Status>>,
  interface: OnceLock<InterfaceRef<ConnectService>>,
}

impl StatusBoard {
  /// Connects the board to the served object, so changes become signals.
  pub fn attach(&self, interface: InterfaceRef<ConnectService>) {
    // Called once at startup; a second call would change nothing.
    let _ = self.interface.set(interface);
  }

  pub fn snapshot(&self) -> Status {
    self.lock().clone().unwrap_or_else(initial_status)
  }

  /// Applies `change` and emits `StatusChanged` when the status differs.
  pub fn update(&self, change: impl FnOnce(&mut Status)) {
    let changed = {
      let mut guard = self.lock();
      let status = guard.get_or_insert_with(initial_status);
      let before = status.clone();
      change(status);
      (*status != before).then(|| status.clone())
    };
    // Emitted without the lock: a slow bus never blocks readers of the status.
    if let (Some(status), Some(interface)) = (changed, self.interface.get()) {
      let emitter = interface.signal_emitter();
      if let Err(error) = zbus::block_on(ConnectService::status_changed(emitter, status)) {
        log::warn!("cannot emit StatusChanged: {error}");
      }
    }
  }

  fn lock(&self) -> MutexGuard<'_, Option<Status>> {
    self.status.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

fn initial_status() -> Status {
  Status {
    account: AccountState::NotConfigured,
    account_name: String::new(),
    login_url: String::new(),
    mount: MountState::Unmounted,
    mount_path: String::new(),
    access: Access::ReadOnly,
    sync: SyncState::Idle,
    last_sync_unix: 0,
    entries: 0,
    cache_used_bytes: 0,
    cache_limit_bytes: 0,
    problem: Problem::None,
    problem_detail: String::new(),
  }
}
