//! Changes made through the mount: new files, folders, renames, moves and trash.
//!
//! Every change goes to the provider first and reaches the tree through
//! [`LocalChanges`] once the provider accepted it, so the tree never shows
//! something the drive does not have. The only exception is a file being
//! written: it is listed as *pending* until its upload finishes.

use crate::upload::{Upload, UploadContext, UploadError};
use argvus_connect_cache::BlockReader;
use argvus_connect_core::model::{Change, RemoteId};
use argvus_connect_core::provider::{
  CloudWriter, MetadataChange, ProviderError, StorageQuota, UploadTarget,
};
use argvus_connect_sync::{LINK_EXTENSION, LocalChanges, Node, NodeKind, ROOT_INODE, Tree};
use fuser::{Errno, RenameFlags};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// How long the storage quota shown by `df` and file managers is reused.
const QUOTA_TTL: Duration = Duration::from_secs(60);

/// Receives a short description of every change the provider refused.
pub type FailureReport = Arc<dyn Fn(String) + Send + Sync>;

/// What the mount needs to accept changes.
pub struct WriteAccess {
  pub writer: Arc<dyn CloudWriter>,
  pub changes: LocalChanges,
  /// Directory of the anonymous files of uploads written out of order.
  pub spool_dir: PathBuf,
  pub on_failure: FailureReport,
}

/// A file being written, as the filesystem shows it until its upload ends.
#[derive(Debug, Clone)]
pub(crate) struct PendingFile {
  pub parent: u64,
  pub name: String,
  pub size: u64,
  pub modified_unix: i64,
  /// Whether the file does not exist remotely yet, so it is not in the tree.
  pub created: bool,
  open_handles: usize,
}

struct OpenUpload {
  inode: u64,
  upload: Upload,
}

pub(crate) struct Writes {
  access: WriteAccess,
  reader: Arc<BlockReader>,
  handles: Mutex<HashMap<u64, Arc<Mutex<OpenUpload>>>>,
  pending: Mutex<HashMap<u64, PendingFile>>,
  /// Handle 0 stays for read-only opens.
  next_handle: AtomicU64,
  quota: Mutex<Option<(Instant, StorageQuota)>>,
}

impl Writes {
  pub(crate) fn new(access: WriteAccess, reader: Arc<BlockReader>) -> Self {
    Self {
      access,
      reader,
      handles: Mutex::new(HashMap::new()),
      pending: Mutex::new(HashMap::new()),
      next_handle: AtomicU64::new(1),
      quota: Mutex::new(None),
    }
  }

  // Pending files ---------------------------------------------------------

  /// A file being written, by inode.
  pub(crate) fn pending(&self, inode: u64) -> Option<PendingFile> {
    lock(&self.pending).get(&inode).cloned()
  }

  /// A created file not uploaded yet, by folder and name.
  pub(crate) fn pending_child(&self, parent: u64, name: &str) -> Option<(u64, PendingFile)> {
    lock(&self.pending)
      .iter()
      .find(|(_, file)| file.created && file.parent == parent && file.name == name)
      .map(|(inode, file)| (*inode, file.clone()))
  }

  /// Created files not uploaded yet in `parent`, sorted by name.
  pub(crate) fn pending_children(&self, parent: u64) -> Vec<(u64, String)> {
    let mut children: Vec<(u64, String)> = lock(&self.pending)
      .iter()
      .filter(|(_, file)| file.created && file.parent == parent)
      .map(|(inode, file)| (*inode, file.name.clone()))
      .collect();
    children.sort_by(|left, right| left.1.cmp(&right.1));
    children
  }

  // Opening, writing and closing ------------------------------------------

  /// Creates `name` in `parent` and opens it for writing.
  pub(crate) fn create(&self, tree: &Tree, parent: u64, name: &str) -> Result<(u64, u64), Errno> {
    let folder = folder(tree, parent)?;
    if tree.lookup(parent, name).is_some() || self.pending_child(parent, name).is_some() {
      return Err(Errno::EEXIST);
    }
    let inode = self.access.changes.reserve_inode().ok_or(Errno::EIO)?;
    lock(&self.pending).insert(
      inode,
      PendingFile {
        parent,
        name: name.to_owned(),
        size: 0,
        modified_unix: unix_now(),
        created: true,
        open_handles: 0,
      },
    );
    let upload = Upload::new_file(folder.id.clone(), name.to_owned());
    Ok((inode, self.open_handle(inode, upload)))
  }

  /// Opens an existing file for writing. With `truncate`, the file starts empty.
  pub(crate) fn open(&self, tree: &Tree, inode: u64, truncate: bool) -> Result<u64, Errno> {
    if let Some(file) = self.pending(inode)
      && file.created
    {
      return self.open_pending(inode, &file, truncate);
    }
    let node = tree.node(inode).ok_or(Errno::ENOENT)?;
    let NodeKind::File { size, revision } = &node.kind else {
      return Err(match node.kind {
        NodeKind::Folder { .. } => Errno::EISDIR,
        // A desktop link is generated from the document's address.
        _ => Errno::EACCES,
      });
    };
    let upload = Upload::existing(node.id.clone(), revision.clone(), *size, truncate);
    let mut pending = lock(&self.pending);
    let entry = pending.entry(inode).or_insert_with(|| PendingFile {
      parent: node.parent,
      name: node.name.clone(),
      size: *size,
      modified_unix: node.modified_unix,
      created: false,
      open_handles: 0,
    });
    if truncate {
      entry.size = 0;
    }
    drop(pending);
    Ok(self.open_handle(inode, upload))
  }

  /// A second handle on a file whose first upload has not finished: it
  /// starts from the content written so far.
  fn open_pending(&self, inode: u64, file: &PendingFile, truncate: bool) -> Result<u64, Errno> {
    let current = self.handle_for_inode(inode).ok_or(Errno::EBUSY)?;
    let snapshot = {
      let open = lock(&current);
      let context = self.context();
      open
        .upload
        .read(&context, 0, open.upload.size())
        .map_err(|error| self.fail("read", &file.name, &error))?
    };
    let UploadTarget::New { parent, name } = lock(&current).upload.target().clone() else {
      return Err(Errno::EBUSY);
    };
    let mut upload = Upload::new_file(parent, name);
    if !truncate {
      let context = self.context();
      upload
        .write(&context, 0, &snapshot)
        .map_err(|error| self.fail("write", &file.name, &error))?;
    }
    Ok(self.open_handle(inode, upload))
  }

  fn open_handle(&self, inode: u64, upload: Upload) -> u64 {
    let handle = self.next_handle.fetch_add(1, Ordering::Relaxed);
    if let Some(file) = lock(&self.pending).get_mut(&inode) {
      file.open_handles += 1;
    }
    lock(&self.handles).insert(handle, Arc::new(Mutex::new(OpenUpload { inode, upload })));
    handle
  }

  fn handle(&self, handle: u64) -> Option<Arc<Mutex<OpenUpload>>> {
    lock(&self.handles).get(&handle).cloned()
  }

  fn handle_for_inode(&self, inode: u64) -> Option<Arc<Mutex<OpenUpload>>> {
    lock(&self.handles)
      .values()
      .find(|open| lock(open).inode == inode)
      .cloned()
  }

  /// Whether `handle` was opened for writing.
  pub(crate) fn is_write_handle(&self, handle: u64) -> bool {
    lock(&self.handles).contains_key(&handle)
  }

  pub(crate) fn write(&self, handle: u64, offset: u64, data: &[u8]) -> Result<u32, Errno> {
    let open = self.handle(handle).ok_or(Errno::EBADF)?;
    let mut open = lock(&open);
    let context = self.context();
    if let Err(error) = open.upload.write(&context, offset, data) {
      let name = self.name_of(open.inode);
      return Err(self.fail("write", &name, &error));
    }
    self.set_pending_size(open.inode, open.upload.size());
    u32::try_from(data.len()).map_err(|_| Errno::EINVAL)
  }

  /// Reads through a write handle, or through any open upload of `inode`.
  pub(crate) fn read(
    &self,
    handle: u64,
    inode: u64,
    offset: u64,
    length: u64,
  ) -> Option<Result<Vec<u8>, Errno>> {
    let open = self
      .handle(handle)
      .or_else(|| self.handle_for_inode(inode))?;
    let open = lock(&open);
    let context = self.context();
    Some(
      open
        .upload
        .read(&context, offset, length)
        .map_err(|error| self.fail("read", &self.name_of(inode), &error)),
    )
  }

  /// Sends the content written through `handle`. Called on every `close()`,
  /// so the program learns whether its file reached the drive.
  pub(crate) fn flush(&self, handle: u64) -> Result<(), Errno> {
    let Some(open) = self.handle(handle) else {
      return Ok(());
    };
    let mut open = lock(&open);
    let inode = open.inode;
    let context = self.context();
    let entry = match open.upload.finish(&context) {
      Ok(Some(entry)) => entry,
      Ok(None) => return Ok(()),
      Err(error) => return Err(self.fail("upload", &self.name_of(inode), &error)),
    };
    drop(open);
    log::info!("uploaded {}", entry.name);
    let created = lock(&self.pending)
      .get(&inode)
      .is_some_and(|file| file.created);
    if created {
      // Other handles of the same new file now replace it instead of creating another.
      self.retarget(inode, &entry.id);
      if let Some(file) = lock(&self.pending).get_mut(&inode) {
        file.created = false;
      }
      self.access.changes.record_created(entry, inode);
    } else {
      self.access.changes.record(vec![Change::Upsert(entry)]);
    }
    Ok(())
  }

  /// Closes `handle`. A file that was not sent yet is sent now; a failure
  /// can only be logged, because `close()` already returned.
  pub(crate) fn release(&self, handle: u64) {
    if self.flush(handle).is_err() {
      log::warn!("a file closed before its upload finished was not uploaded");
    }
    let Some(open) = lock(&self.handles).remove(&handle) else {
      return;
    };
    let open = lock(&open);
    open.upload.cancel(&self.context());
    let mut pending = lock(&self.pending);
    if let Some(file) = pending.get_mut(&open.inode) {
      file.open_handles = file.open_handles.saturating_sub(1);
      if file.open_handles == 0 {
        pending.remove(&open.inode);
      }
    }
  }

  fn retarget(&self, inode: u64, id: &RemoteId) {
    for open in lock(&self.handles).values() {
      let mut open = lock(open);
      if open.inode == inode && matches!(open.upload.target(), UploadTarget::New { .. }) {
        open
          .upload
          .set_target(UploadTarget::Replace { id: id.clone() });
      }
    }
  }

  // Attributes ------------------------------------------------------------

  /// Applies a new size or modification time, through `handle` when given.
  pub(crate) fn set_attributes(
    &self,
    tree: &Tree,
    inode: u64,
    handle: Option<u64>,
    size: Option<u64>,
    modified_unix: Option<i64>,
  ) -> Result<(), Errno> {
    if size.is_none() && modified_unix.is_none() {
      return Ok(());
    }
    let open = handle
      .and_then(|handle| self.handle(handle))
      .or_else(|| self.handle_for_inode(inode));
    if let Some(open) = open {
      let mut open = lock(&open);
      let context = self.context();
      if let Some(size) = size {
        open
          .upload
          .truncate(&context, size)
          .map_err(|error| self.fail("truncate", &self.name_of(inode), &error))?;
        self.set_pending_size(inode, size);
      }
      if let Some(time) = modified_unix {
        open.upload.set_modified(time);
        if let Some(file) = lock(&self.pending).get_mut(&inode) {
          file.modified_unix = time;
        }
      }
      return Ok(());
    }

    let node = tree.node(inode).ok_or(Errno::ENOENT)?;
    if let Some(size) = size {
      // truncate(2) on a file nobody has open: one upload of the new content.
      let NodeKind::File {
        size: current,
        revision,
      } = &node.kind
      else {
        return Err(Errno::EISDIR);
      };
      let mut upload = Upload::existing(node.id.clone(), revision.clone(), *current, false);
      let context = self.context();
      let result = upload.truncate(&context, size).and_then(|()| {
        if let Some(time) = modified_unix {
          upload.set_modified(time);
        }
        upload.finish(&context)
      });
      match result {
        Ok(Some(entry)) => self.access.changes.record(vec![Change::Upsert(entry)]),
        Ok(None) => {}
        Err(error) => return Err(self.fail("truncate", &node.name, &error)),
      }
      return Ok(());
    }
    let change = MetadataChange {
      modified_unix,
      ..MetadataChange::default()
    };
    let entry = self
      .access
      .writer
      .update(&node.id, &change)
      .map_err(|error| self.provider_failed("update", &node.name, &error))?;
    self.access.changes.record(vec![Change::Upsert(entry)]);
    Ok(())
  }

  // Folders, renames and trash --------------------------------------------

  pub(crate) fn mkdir(&self, tree: &Tree, parent: u64, name: &str) -> Result<(), Errno> {
    let folder = folder(tree, parent)?;
    if tree.lookup(parent, name).is_some() || self.pending_child(parent, name).is_some() {
      return Err(Errno::EEXIST);
    }
    let entry = self
      .access
      .writer
      .create_folder(&folder.id, name)
      .map_err(|error| self.provider_failed("create folder", name, &error))?;
    self.access.changes.record(vec![Change::Upsert(entry)]);
    Ok(())
  }

  /// Moves a file to the trash.
  pub(crate) fn unlink(&self, tree: &Tree, parent: u64, name: &str) -> Result<(), Errno> {
    if self.pending_child(parent, name).is_some() {
      return Err(Errno::EBUSY);
    }
    let node = tree.lookup(parent, name).ok_or(Errno::ENOENT)?;
    if matches!(node.kind, NodeKind::Folder { .. }) {
      return Err(Errno::EISDIR);
    }
    self.trash(node)
  }

  /// Moves an empty folder to the trash.
  pub(crate) fn rmdir(&self, tree: &Tree, parent: u64, name: &str) -> Result<(), Errno> {
    let node = tree.lookup(parent, name).ok_or(Errno::ENOENT)?;
    if !matches!(node.kind, NodeKind::Folder { .. }) {
      return Err(Errno::ENOTDIR);
    }
    if tree.children(node.inode).next().is_some() || !self.pending_children(node.inode).is_empty() {
      return Err(Errno::ENOTEMPTY);
    }
    self.trash(node)
  }

  fn trash(&self, node: &Node) -> Result<(), Errno> {
    self
      .access
      .writer
      .trash(&node.id)
      .map_err(|error| self.provider_failed("trash", &node.name, &error))?;
    log::info!("moved {} to the trash", node.name);
    self
      .access
      .changes
      .record(vec![Change::Removed(node.id.clone())]);
    Ok(())
  }

  pub(crate) fn rename(
    &self,
    tree: &Tree,
    from: (u64, &str),
    to: (u64, &str),
    flags: RenameFlags,
  ) -> Result<(), Errno> {
    if flags.contains(RenameFlags::RENAME_EXCHANGE) || flags.contains(RenameFlags::RENAME_WHITEOUT)
    {
      return Err(Errno::EINVAL);
    }
    let destination = folder(tree, to.0)?;
    let replaced = tree.lookup(to.0, to.1);
    if replaced.is_some() && flags.contains(RenameFlags::RENAME_NOREPLACE) {
      return Err(Errno::EEXIST);
    }
    if self.pending_child(to.0, to.1).is_some() {
      return Err(Errno::EBUSY);
    }
    if let Some((inode, _)) = self.pending_child(from.0, from.1) {
      return self.rename_pending(inode, replaced, destination, to);
    }

    let source = tree.lookup(from.0, from.1).ok_or(Errno::ENOENT)?;
    if replaced.is_some_and(|replaced| replaced.inode == source.inode) {
      return Ok(());
    }
    check_replacement(tree, source, replaced)?;
    if is_inside(tree, to.0, source.inode) {
      return Err(Errno::EINVAL);
    }
    let name = match source.kind {
      // The drive name of a document has no ".desktop"; the link must keep it.
      NodeKind::Link { .. } => to.1.strip_suffix(LINK_EXTENSION).ok_or(Errno::EINVAL)?,
      _ => to.1,
    };
    let source_folder = tree.node(from.0).ok_or(Errno::ENOENT)?;
    let change = MetadataChange {
      name: (from.1 != to.1).then(|| name.to_owned()),
      parent: (from.0 != to.0).then(|| (source_folder.id.clone(), destination.id.clone())),
      modified_unix: None,
    };
    // Moving first and trashing the replaced entry second never loses a file:
    // a failure in between leaves two entries with the same name, which Drive allows.
    let entry = self
      .access
      .writer
      .update(&source.id, &change)
      .map_err(|error| self.provider_failed("rename", &source.name, &error))?;
    let mut changes = vec![Change::Upsert(entry)];
    if let Some(replaced) = replaced {
      self
        .access
        .writer
        .trash(&replaced.id)
        .map_err(|error| self.provider_failed("trash", &replaced.name, &error))?;
      changes.push(Change::Removed(replaced.id.clone()));
    }
    self.access.changes.record(changes);
    Ok(())
  }

  /// Renames a file whose upload has not finished: only its target changes.
  fn rename_pending(
    &self,
    inode: u64,
    replaced: Option<&Node>,
    destination: &Node,
    to: (u64, &str),
  ) -> Result<(), Errno> {
    if let Some(replaced) = replaced {
      if matches!(replaced.kind, NodeKind::Folder { .. }) {
        return Err(Errno::EISDIR);
      }
      self.trash(replaced)?;
    }
    if let Some(file) = lock(&self.pending).get_mut(&inode) {
      file.parent = to.0;
      to.1.clone_into(&mut file.name);
    }
    let target = UploadTarget::New {
      parent: destination.id.clone(),
      name: to.1.to_owned(),
    };
    for open in lock(&self.handles).values() {
      let mut open = lock(open);
      if open.inode == inode && matches!(open.upload.target(), UploadTarget::New { .. }) {
        open.upload.set_target(target.clone());
      }
    }
    Ok(())
  }

  // Storage ---------------------------------------------------------------

  /// The storage quota, asked again once a minute.
  pub(crate) fn quota(&self) -> Option<StorageQuota> {
    let mut cached = lock(&self.quota);
    if let Some((asked_at, quota)) = *cached
      && asked_at.elapsed() < QUOTA_TTL
    {
      return Some(quota);
    }
    match self.access.writer.quota() {
      Ok(quota) => {
        *cached = Some((Instant::now(), quota));
        Some(quota)
      }
      Err(error) => {
        log::debug!("cannot read the storage quota: {error}");
        cached.map(|(_, quota)| quota)
      }
    }
  }

  // Helpers ---------------------------------------------------------------

  fn context(&self) -> UploadContext<'_> {
    UploadContext {
      writer: self.access.writer.as_ref(),
      reader: &self.reader,
      spool_dir: &self.access.spool_dir,
    }
  }

  fn set_pending_size(&self, inode: u64, size: u64) {
    if let Some(file) = lock(&self.pending).get_mut(&inode) {
      file.size = size;
      file.modified_unix = unix_now();
    }
  }

  fn name_of(&self, inode: u64) -> String {
    lock(&self.pending)
      .get(&inode)
      .map_or_else(|| format!("inode {inode}"), |file| file.name.clone())
  }

  fn fail(&self, action: &str, name: &str, error: &UploadError) -> Errno {
    match error {
      UploadError::Provider(error) => self.provider_failed(action, name, error),
      UploadError::Spool(error) => {
        self.report(action, name, &error.to_string());
        Errno::from_i32(error.raw_os_error().unwrap_or(libc::EIO))
      }
      UploadError::AlreadySent { .. } => {
        self.report(action, name, &error.to_string());
        Errno::EIO
      }
    }
  }

  fn provider_failed(&self, action: &str, name: &str, error: &ProviderError) -> Errno {
    self.report(action, name, &error.to_string());
    match error {
      ProviderError::NotFound(_) => Errno::ENOENT,
      ProviderError::QuotaExceeded => Errno::ENOSPC,
      ProviderError::Unauthorized => Errno::EACCES,
      ProviderError::RateLimited | ProviderError::Network(_) | ProviderError::Protocol(_) => {
        Errno::EIO
      }
    }
  }

  fn report(&self, action: &str, name: &str, detail: &str) {
    let message = format!("{action} {name}: {detail}");
    log::warn!("{message}");
    (self.access.on_failure)(message);
  }
}

impl Drop for Writes {
  /// The mount went away with files still open: their last changes are lost.
  fn drop(&mut self) {
    let unsent = lock(&self.handles)
      .values()
      .filter(|open| lock(open).upload.is_dirty())
      .count();
    if unsent > 0 {
      log::warn!(
        "{unsent} files open for writing were not uploaded before the folder was unmounted"
      );
    }
  }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
  mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The folder `inode`, or the error a file operation inside it gets.
fn folder(tree: &Tree, inode: u64) -> Result<&Node, Errno> {
  match tree.node(inode) {
    Some(node) if matches!(node.kind, NodeKind::Folder { .. }) => Ok(node),
    Some(_) => Err(Errno::ENOTDIR),
    None => Err(Errno::ENOENT),
  }
}

/// The POSIX rules for replacing `replaced` with `source`.
fn check_replacement(tree: &Tree, source: &Node, replaced: Option<&Node>) -> Result<(), Errno> {
  if source.inode == ROOT_INODE {
    return Err(Errno::EBUSY);
  }
  let Some(replaced) = replaced else {
    return Ok(());
  };
  match (&source.kind, &replaced.kind) {
    (NodeKind::Folder { .. }, NodeKind::Folder { .. }) => {
      if tree.children(replaced.inode).next().is_some() {
        Err(Errno::ENOTEMPTY)
      } else {
        Ok(())
      }
    }
    (NodeKind::Folder { .. }, _) => Err(Errno::ENOTDIR),
    (_, NodeKind::Folder { .. }) => Err(Errno::EISDIR),
    _ => Ok(()),
  }
}

/// Whether `folder` is `ancestor` or inside it: a folder cannot move into itself.
fn is_inside(tree: &Tree, folder: u64, ancestor: u64) -> bool {
  let mut current = folder;
  loop {
    if current == ancestor {
      return true;
    }
    match tree.node(current) {
      Some(node) if node.inode != ROOT_INODE => current = node.parent,
      _ => return false,
    }
  }
}

fn unix_now() -> i64 {
  std::time::SystemTime::now()
    .duration_since(std::time::UNIX_EPOCH)
    .map_or(0, |elapsed| {
      i64::try_from(elapsed.as_secs()).unwrap_or(i64::MAX)
    })
}
