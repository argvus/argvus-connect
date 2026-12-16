//! The synchronization thread of the signed-in account.

use crate::controller::Command;
use argvus_connect_core::provider::ProviderError;
use argvus_connect_sync::{SyncError, Synchronizer};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

enum SyncRequest {
  /// Check for changes now.
  Now,
  /// End the thread. With `purge_snapshot`, the index snapshot is removed
  /// after the last write, so a signed-out account leaves no file names behind.
  Stop { purge_snapshot: bool },
}

/// The result of one successful load or poll.
pub struct SyncReport {
  /// Entries in the tree, the root excluded.
  pub entries: u64,
}

pub struct SyncHandle {
  requests: Sender<SyncRequest>,
}

impl SyncHandle {
  pub fn sync_now(&self) {
    // A stopped thread has nothing left to do.
    let _ = self.requests.send(SyncRequest::Now);
  }

  pub fn stop(self, purge_snapshot: bool) {
    let _ = self.requests.send(SyncRequest::Stop { purge_snapshot });
  }
}

pub fn spawn(
  synchronizer: Synchronizer,
  snapshot_path: PathBuf,
  interval: Duration,
  generation: u64,
  commands: Sender<Command>,
) -> std::io::Result<SyncHandle> {
  let (requests, inbox) = mpsc::channel();
  std::thread::Builder::new()
    .name("sync".to_owned())
    .spawn(move || {
      run(
        synchronizer,
        &snapshot_path,
        interval,
        generation,
        &commands,
        &inbox,
      );
    })?;
  Ok(SyncHandle { requests })
}

fn run(
  mut synchronizer: Synchronizer,
  snapshot_path: &Path,
  interval: Duration,
  generation: u64,
  commands: &Sender<Command>,
  inbox: &Receiver<SyncRequest>,
) {
  let mut index_ready = false;
  let mut announce = true;
  loop {
    // Only the first load and requested checks show "syncing"; periodic polls
    // stay quiet so the status does not flicker every minute.
    if announce {
      let _ = commands.send(Command::SyncStarted { generation });
    }
    let result = if index_ready {
      synchronizer.poll().map(|_| ())
    } else {
      synchronizer.load().map(|_| ())
    };
    // A snapshot can be published even when its catch-up failed (offline start).
    index_ready |= synchronizer.entry_count() > 0;
    let revoked = matches!(
      result,
      Err(SyncError::Provider(ProviderError::Unauthorized))
    );
    let entries = synchronizer.entry_count().saturating_sub(1) as u64;
    let delivered = commands
      .send(Command::SyncFinished {
        generation,
        result: result.map(|()| SyncReport { entries }),
        index_ready,
      })
      .is_ok();
    if !delivered {
      return;
    }
    if revoked {
      // The controller ends the account and stops this thread.
      wait_for_stop(inbox, snapshot_path);
      return;
    }

    match inbox.recv_timeout(interval) {
      Ok(SyncRequest::Now) => announce = true,
      Err(RecvTimeoutError::Timeout) => announce = false,
      Ok(SyncRequest::Stop { purge_snapshot }) => {
        finish(snapshot_path, purge_snapshot);
        return;
      }
      Err(RecvTimeoutError::Disconnected) => return,
    }
  }
}

fn wait_for_stop(inbox: &Receiver<SyncRequest>, snapshot_path: &Path) {
  while let Ok(request) = inbox.recv() {
    if let SyncRequest::Stop { purge_snapshot } = request {
      finish(snapshot_path, purge_snapshot);
      return;
    }
  }
}

fn finish(snapshot_path: &Path, purge_snapshot: bool) {
  if !purge_snapshot {
    return;
  }
  match std::fs::remove_file(snapshot_path) {
    Ok(()) => {}
    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
    Err(error) => log::warn!("cannot remove {}: {error}", snapshot_path.display()),
  }
}
