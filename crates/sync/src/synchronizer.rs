//! Keeps the tree in step with the provider's change feed.

use crate::catalog::Catalog;
use crate::snapshot;
use crate::tree::TreeHandle;
use argvus_connect_core::model::{Change, RemoteEntry, RemoteId};
use argvus_connect_core::provider::{CloudProvider, ProviderError};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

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
  shared: Arc<Shared>,
}

/// What the synchronizer and the filesystem's [`LocalChanges`] both change.
struct Shared {
  tree: TreeHandle,
  state: Mutex<Option<LoadedState>>,
}

impl Shared {
  fn lock(&self) -> MutexGuard<'_, Option<LoadedState>> {
    self.state.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

struct LoadedState {
  catalog: Catalog,
  page_token: String,
  /// Counts the local changes; each one is stamped with the count after it.
  local_count: u64,
  /// The stamp of the last local change of each entry still newer than the
  /// last poll. A poll that started before such a change may carry an older
  /// state of the entry, which must not undo it.
  local_stamps: HashMap<RemoteId, u64>,
}

impl LoadedState {
  fn new(catalog: Catalog, page_token: String) -> Self {
    Self {
      catalog,
      page_token,
      local_count: 0,
      local_stamps: HashMap::new(),
    }
  }

  fn publish(&mut self, tree: &TreeHandle) {
    tree.replace(self.catalog.build_tree());
  }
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
      shared: Arc::new(Shared {
        tree,
        state: Mutex::new(None),
      }),
    }
  }

  /// The handle the filesystem uses to show its own changes at once.
  pub fn local_changes(&self) -> LocalChanges {
    LocalChanges {
      shared: Arc::clone(&self.shared),
    }
  }

  /// Builds the first tree, from the snapshot when possible.
  pub fn load(&mut self) -> Result<LoadOrigin, SyncError> {
    if let Some(snapshot) = snapshot::load(&self.snapshot_path, &self.account) {
      let mut state = LoadedState::new(snapshot.catalog, snapshot.page_token);
      // The snapshot tree is published first, so it stays usable when the
      // catch-up below fails; the error still reaches the caller's status.
      state.publish(&self.shared.tree);
      *self.shared.lock() = Some(state);
      self.poll()?;
      return Ok(LoadOrigin::Snapshot);
    }

    // Take the token before listing: changes made during a long listing are
    // then replayed by the next poll instead of being lost.
    let page_token = self.provider.start_change_token()?;
    let root_id = self.provider.root_id()?;
    let entries = self.provider.list_all()?;
    log::info!("listed {} remote entries", entries.len());
    let mut state = LoadedState::new(Catalog::new(root_id, entries), page_token);
    state.publish(&self.shared.tree);
    self.save(&state);
    *self.shared.lock() = Some(state);
    Ok(LoadOrigin::FullListing)
  }

  /// Applies the changes since the last poll. Returns how many were received.
  ///
  /// The provider is asked without the lock, so local changes never wait for
  /// the network.
  pub fn poll(&mut self) -> Result<usize, SyncError> {
    let (page_token, started_at) = {
      let guard = self.shared.lock();
      let state = guard.as_ref().ok_or(SyncError::NotLoaded)?;
      (state.page_token.clone(), state.local_count)
    };
    let batch = self.provider.changes_since(&page_token)?;
    let received = batch.changes.len();

    let mut guard = self.shared.lock();
    let state = guard.as_mut().ok_or(SyncError::NotLoaded)?;
    let token_moved = batch.next_token != state.page_token;
    state.page_token = batch.next_token;
    let local_stamps = &state.local_stamps;
    let changes: Vec<Change> = batch
      .changes
      .into_iter()
      .filter(|change| {
        local_stamps
          .get(change_id(change))
          .is_none_or(|stamp| *stamp <= started_at)
      })
      .collect();
    // This poll saw every change made before it started.
    state.local_stamps.retain(|_, stamp| *stamp > started_at);
    let changed = state.catalog.apply(changes);
    if changed {
      state.publish(&self.shared.tree);
    }
    if changed || token_moved {
      self.save(state);
    }
    Ok(received)
  }

  /// Number of entries in the current tree, the root included.
  pub fn entry_count(&self) -> usize {
    self.shared.tree.current().len()
  }

  fn save(&self, state: &LoadedState) {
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

fn change_id(change: &Change) -> &RemoteId {
  match change {
    Change::Upsert(entry) => &entry.id,
    Change::Removed(id) => id,
  }
}

/// Puts the filesystem's own changes in the tree right away, instead of
/// waiting for the change feed to report them.
///
/// The snapshot is not written here: the change feed reports the same changes
/// at the next poll, which saves them.
#[derive(Clone)]
pub struct LocalChanges {
  shared: Arc<Shared>,
}

impl LocalChanges {
  /// An inode for a file that is being written and does not exist remotely yet.
  /// `None` before the index is loaded.
  pub fn reserve_inode(&self) -> Option<u64> {
    let mut guard = self.shared.lock();
    guard.as_mut().map(|state| state.catalog.reserve_inode())
  }

  /// Records changes made through the provider and publishes the new tree.
  pub fn record(&self, changes: Vec<Change>) {
    self.record_with_inode(changes, None);
  }

  /// Records a file created with the inode it had while it was written.
  pub fn record_created(&self, entry: RemoteEntry, inode: u64) {
    let id = entry.id.clone();
    self.record_with_inode(vec![Change::Upsert(entry)], Some((id, inode)));
  }

  fn record_with_inode(&self, changes: Vec<Change>, adopted: Option<(RemoteId, u64)>) {
    let mut guard = self.shared.lock();
    let Some(state) = guard.as_mut() else {
      return;
    };
    if let Some((id, inode)) = adopted {
      state.catalog.adopt_inode(id, inode);
    }
    state.local_count += 1;
    for change in &changes {
      state
        .local_stamps
        .insert(change_id(change).clone(), state.local_count);
    }
    if state.catalog.apply(changes) {
      state.publish(&self.shared.tree);
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::tree::ROOT_INODE;
  use argvus_connect_core::model::{ChangeBatch, EntryKind};
  use std::sync::atomic::{AtomicUsize, Ordering};

  type PollHook = Box<dyn FnOnce() + Send>;

  /// Provider with a fixed listing and a queue of change batches.
  struct ScriptedProvider {
    listing: Vec<RemoteEntry>,
    batches: Mutex<Vec<Vec<Change>>>,
    listings: AtomicUsize,
    /// Runs while the next change batch is being fetched.
    during_poll: Mutex<Option<PollHook>>,
  }

  impl ScriptedProvider {
    fn new(listing: Vec<RemoteEntry>, batches: Vec<Vec<Change>>) -> Arc<Self> {
      Arc::new(Self {
        listing,
        batches: Mutex::new(batches),
        listings: AtomicUsize::new(0),
        during_poll: Mutex::new(None),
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
      if let Some(hook) = self.during_poll.lock().expect("hook").take() {
        hook();
      }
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
  fn local_changes_show_at_once_and_survive_a_stale_poll() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let provider = ScriptedProvider::new(
      vec![file("a", "a.txt")],
      vec![
        // Fetched while the rename below happens: still the old name.
        vec![Change::Upsert(file("a", "a.txt"))],
        vec![Change::Upsert(file("a", "renamed.txt"))],
      ],
    );
    let tree = TreeHandle::default();
    let mut synchronizer = Synchronizer::new(
      provider.clone(),
      "user@example.com".to_owned(),
      directory.path().join("index.json"),
      tree.clone(),
    );
    synchronizer.load().expect("load");
    let local = synchronizer.local_changes();

    let inode = local.reserve_inode().expect("loaded");
    local.record_created(file("new", "new.txt"), inode);
    assert_eq!(
      tree
        .current()
        .lookup(ROOT_INODE, "new.txt")
        .expect("new")
        .inode,
      inode,
      "the created file keeps the inode it was written with"
    );

    let renaming = local.clone();
    *provider.during_poll.lock().expect("hook") = Some(Box::new(move || {
      renaming.record(vec![Change::Upsert(file("a", "renamed.txt"))]);
    }));
    synchronizer.poll().expect("stale poll");
    let current = tree.current();
    assert!(current.lookup(ROOT_INODE, "renamed.txt").is_some());
    assert!(current.lookup(ROOT_INODE, "a.txt").is_none());

    synchronizer.poll().expect("next poll");
    assert!(tree.current().lookup(ROOT_INODE, "renamed.txt").is_some());

    local.record(vec![Change::Removed("new".into())]);
    assert!(tree.current().lookup(ROOT_INODE, "new.txt").is_none());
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
