//! Keeps the tree in step with the provider's change feed.

use crate::catalog::Catalog;
use crate::snapshot;
use crate::tree::TreeHandle;
use argvus_connect_core::provider::{CloudProvider, ProviderError};
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Debug, thiserror::Error)]
pub enum SyncError {
  #[error(transparent)]
  Provider(#[from] ProviderError),
  #[error("the index is not loaded yet")]
  NotLoaded,
}

/// Where the first tree of a session came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadOrigin {
  /// A snapshot of the same account, brought up to date with the change feed.
  Snapshot,
  /// A full listing of the drive.
  FullListing,
}

pub struct Synchronizer {
  provider: Arc<dyn CloudProvider>,
  account: String,
  snapshot_path: PathBuf,
  tree: TreeHandle,
  state: Option<LoadedState>,
}

struct LoadedState {
  catalog: Catalog,
  page_token: String,
}

impl Synchronizer {
  pub fn new(
    provider: Arc<dyn CloudProvider>,
    account: String,
    snapshot_path: PathBuf,
    tree: TreeHandle,
  ) -> Self {
    Self {
      provider,
      account,
      snapshot_path,
      tree,
      state: None,
    }
  }

  /// Builds the first tree, from the snapshot when possible.
  pub fn load(&mut self) -> Result<LoadOrigin, SyncError> {
    if let Some(snapshot) = snapshot::load(&self.snapshot_path, &self.account) {
      self.state = Some(LoadedState {
        catalog: snapshot.catalog,
        page_token: snapshot.page_token,
      });
      // The snapshot tree is published first, so it stays usable when the
      // catch-up below fails; the error still reaches the caller's status.
      self.publish();
      self.poll()?;
      return Ok(LoadOrigin::Snapshot);
    }

    // Take the token before listing: changes made during a long listing are
    // then replayed by the next poll instead of being lost.
    let page_token = self.provider.start_change_token()?;
    let root_id = self.provider.root_id()?;
    let entries = self.provider.list_all()?;
    log::info!("listed {} remote entries", entries.len());
    self.state = Some(LoadedState {
      catalog: Catalog::new(root_id, entries),
      page_token,
    });
    self.publish();
    self.save();
    Ok(LoadOrigin::FullListing)
  }

  /// Applies the changes since the last poll. Returns how many were received.
  pub fn poll(&mut self) -> Result<usize, SyncError> {
    let state = self.state.as_mut().ok_or(SyncError::NotLoaded)?;
    let batch = self.provider.changes_since(&state.page_token)?;
    let received = batch.changes.len();
    let token_moved = batch.next_token != state.page_token;
    state.page_token = batch.next_token;
    let changed = state.catalog.apply(batch.changes);
    if changed {
      self.publish();
    }
    if changed || token_moved {
      self.save();
    }
    Ok(received)
  }

  /// Number of entries in the current tree, the root included.
  pub fn entry_count(&self) -> usize {
    self.tree.current().len()
  }

  fn publish(&mut self) {
    if let Some(state) = self.state.as_mut() {
      self.tree.replace(state.catalog.build_tree());
    }
  }

  fn save(&self) {
    let Some(state) = &self.state else {
      return;
    };
    // The snapshot is an optimization: a failed write costs a full listing on
    // the next start, never data, so it is logged and not propagated.
    if let Err(error) = snapshot::save(
      &self.snapshot_path,
      &self.account,
      &state.catalog,
      &state.page_token,
    ) {
      log::warn!(
        "cannot save the index snapshot {}: {error}",
        self.snapshot_path.display()
      );
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::tree::ROOT_INODE;
  use argvus_connect_core::model::{Change, ChangeBatch, EntryKind, RemoteEntry, RemoteId};
  use std::sync::Mutex;
  use std::sync::atomic::{AtomicUsize, Ordering};

  /// Provider with a fixed listing and a queue of change batches.
  struct ScriptedProvider {
    listing: Vec<RemoteEntry>,
    batches: Mutex<Vec<Vec<Change>>>,
    listings: AtomicUsize,
  }

  impl ScriptedProvider {
    fn new(listing: Vec<RemoteEntry>, batches: Vec<Vec<Change>>) -> Arc<Self> {
      Arc::new(Self {
        listing,
        batches: Mutex::new(batches),
        listings: AtomicUsize::new(0),
      })
    }
  }

  impl CloudProvider for ScriptedProvider {
    fn account_name(&self) -> Result<String, ProviderError> {
      Ok("user@example.com".to_owned())
    }
    fn root_id(&self) -> Result<RemoteId, ProviderError> {
      Ok("root".into())
    }
    fn list_all(&self) -> Result<Vec<RemoteEntry>, ProviderError> {
      self.listings.fetch_add(1, Ordering::SeqCst);
      Ok(self.listing.clone())
    }
    fn start_change_token(&self) -> Result<String, ProviderError> {
      Ok("token-0".to_owned())
    }
    fn changes_since(&self, token: &str) -> Result<ChangeBatch, ProviderError> {
      let mut batches = self.batches.lock().expect("batches");
      let changes = if batches.is_empty() {
        Vec::new()
      } else {
        batches.remove(0)
      };
      let next_token = if changes.is_empty() {
        token.to_owned()
      } else {
        format!("{token}+")
      };
      Ok(ChangeBatch {
        changes,
        next_token,
      })
    }
    fn read_range(&self, _: &RemoteId, _: u64, _: u64) -> Result<Vec<u8>, ProviderError> {
      Ok(Vec::new())
    }
  }

  fn file(id: &str, name: &str) -> RemoteEntry {
    RemoteEntry {
      id: id.into(),
      name: name.to_owned(),
      parent: Some("root".into()),
      kind: EntryKind::File {
        size: 3,
        revision: "1".to_owned(),
      },
      modified_unix: 0,
    }
  }

  #[test]
  fn full_listing_then_snapshot_on_restart() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let snapshot_path = directory.path().join("index.json");
    let provider = ScriptedProvider::new(
      vec![file("a", "a.txt")],
      vec![vec![Change::Upsert(file("b", "b.txt"))]],
    );

    let tree = TreeHandle::default();
    let mut first = Synchronizer::new(
      provider.clone(),
      "user@example.com".to_owned(),
      snapshot_path.clone(),
      tree.clone(),
    );
    assert_eq!(first.load().expect("load"), LoadOrigin::FullListing);
    assert!(tree.current().lookup(ROOT_INODE, "a.txt").is_some());

    assert_eq!(first.poll().expect("poll"), 1);
    let b_inode = tree.current().lookup(ROOT_INODE, "b.txt").expect("b").inode;

    let restarted_tree = TreeHandle::default();
    let mut restarted = Synchronizer::new(
      provider.clone(),
      "user@example.com".to_owned(),
      snapshot_path,
      restarted_tree.clone(),
    );
    assert_eq!(restarted.load().expect("reload"), LoadOrigin::Snapshot);
    assert_eq!(
      provider.listings.load(Ordering::SeqCst),
      1,
      "no second listing"
    );
    let current = restarted_tree.current();
    assert_eq!(
      current.lookup(ROOT_INODE, "b.txt").expect("b").inode,
      b_inode
    );
  }

  #[test]
  fn snapshot_of_another_account_is_ignored() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let snapshot_path = directory.path().join("index.json");
    let provider = ScriptedProvider::new(vec![file("a", "a.txt")], Vec::new());
    Synchronizer::new(
      provider.clone(),
      "first@example.com".to_owned(),
      snapshot_path.clone(),
      TreeHandle::default(),
    )
    .load()
    .expect("first load");

    let mut other = Synchronizer::new(
      provider.clone(),
      "second@example.com".to_owned(),
      snapshot_path,
      TreeHandle::default(),
    );
    assert_eq!(other.load().expect("load"), LoadOrigin::FullListing);
    assert_eq!(provider.listings.load(Ordering::SeqCst), 2);
  }

  #[test]
  fn poll_before_load_is_an_error() {
    let provider = ScriptedProvider::new(Vec::new(), Vec::new());
    let mut synchronizer = Synchronizer::new(
      provider,
      String::new(),
      PathBuf::from("/nonexistent/index.json"),
      TreeHandle::default(),
    );
    assert!(matches!(synchronizer.poll(), Err(SyncError::NotLoaded)));
  }
}
