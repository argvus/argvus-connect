//! Block storage with least-recently-used eviction.
//!
//! Layout: `<root>/<first two hex digits>/<sha256(id, revision)>/<block index>`.
//! Hashing keeps provider IDs out of file names and spreads the directories.

use argvus_connect_core::atomic;
use argvus_connect_core::model::RemoteId;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::SystemTime;

/// Bytes per cached block. Large enough to keep request overhead low for media,
/// small enough that opening a big file does not download all of it.
pub const BLOCK_SIZE: u64 = 8 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CacheUsage {
  pub used_bytes: u64,
  pub limit_bytes: u64,
}

#[derive(Debug)]
struct BlockInfo {
  size: u64,
  last_used: u64,
}

#[derive(Debug, Default)]
struct Bookkeeping {
  blocks: HashMap<PathBuf, BlockInfo>,
  used_bytes: u64,
  limit_bytes: u64,
  /// Logical clock for recency; cheaper and more reliable than file times.
  clock: u64,
}

impl Bookkeeping {
  fn touch(&mut self, path: &Path) {
    self.clock += 1;
    if let Some(info) = self.blocks.get_mut(path) {
      info.last_used = self.clock;
    }
  }

  fn insert(&mut self, path: PathBuf, size: u64) {
    self.clock += 1;
    let info = BlockInfo {
      size,
      last_used: self.clock,
    };
    if let Some(previous) = self.blocks.insert(path, info) {
      self.used_bytes -= previous.size;
    }
    self.used_bytes += size;
  }

  /// Removes the least recently used blocks from the books until the cache
  /// fits its limit, and returns their paths for deletion outside the lock.
  fn take_victims(&mut self) -> Vec<PathBuf> {
    if self.used_bytes <= self.limit_bytes {
      return Vec::new();
    }
    let mut by_age: Vec<(u64, PathBuf, u64)> = self
      .blocks
      .iter()
      .map(|(path, info)| (info.last_used, path.clone(), info.size))
      .collect();
    by_age.sort_unstable_by_key(|(last_used, _, _)| *last_used);
    let mut victims = Vec::new();
    for (_, path, size) in by_age {
      if self.used_bytes <= self.limit_bytes {
        break;
      }
      self.blocks.remove(&path);
      self.used_bytes -= size;
      victims.push(path);
    }
    victims
  }
}

#[derive(Debug)]
pub struct BlockCache {
  root: PathBuf,
  books: Mutex<Bookkeeping>,
}

impl BlockCache {
  /// Opens the cache at `root`, accounting for the blocks already on disk.
  pub fn open(root: PathBuf, limit_bytes: u64) -> io::Result<Self> {
    fs::create_dir_all(&root)?;
    let mut found = Vec::new();
    collect_blocks(&root, 0, &mut found)?;
    // Older modification time first, so the scan order matches recency.
    found.sort_by_key(|(modified, _, _)| *modified);
    let mut books = Bookkeeping {
      limit_bytes,
      ..Bookkeeping::default()
    };
    for (_, path, size) in found {
      books.insert(path, size);
    }
    let cache = Self {
      root,
      books: Mutex::new(books),
    };
    cache.evict();
    Ok(cache)
  }

  /// The cached block, or `None` when it must be downloaded.
  pub fn get(&self, id: &RemoteId, revision: &str, index: u64) -> Option<Vec<u8>> {
    let path = self.block_path(id, revision, index);
    match fs::read(&path) {
      Ok(data) => {
        self.books().touch(&path);
        Some(data)
      }
      Err(error) => {
        if error.kind() != io::ErrorKind::NotFound {
          log::warn!("cannot read cached block {}: {error}", path.display());
        }
        None
      }
    }
  }

  pub fn put(&self, id: &RemoteId, revision: &str, index: u64, data: &[u8]) -> io::Result<()> {
    let path = self.block_path(id, revision, index);
    atomic::write(&path, data, atomic::PRIVATE_FILE_MODE)?;
    self.books().insert(path, data.len() as u64);
    self.evict();
    Ok(())
  }

  pub fn usage(&self) -> CacheUsage {
    let books = self.books();
    CacheUsage {
      used_bytes: books.used_bytes,
      limit_bytes: books.limit_bytes,
    }
  }

  pub fn set_limit(&self, limit_bytes: u64) {
    self.books().limit_bytes = limit_bytes;
    self.evict();
  }

  /// Removes every cached block.
  pub fn clear(&self) -> io::Result<()> {
    let paths: Vec<PathBuf> = {
      let mut books = self.books();
      books.used_bytes = 0;
      books.blocks.drain().map(|(path, _)| path).collect()
    };
    for path in paths {
      remove_block(&path);
    }
    remove_empty_directories(&self.root)
  }

  fn evict(&self) {
    let victims = self.books().take_victims();
    for path in victims {
      remove_block(&path);
    }
  }

  fn books(&self) -> MutexGuard<'_, Bookkeeping> {
    // The books hold plain counters; a panic elsewhere cannot leave them unusable.
    self.books.lock().unwrap_or_else(PoisonError::into_inner)
  }

  fn block_path(&self, id: &RemoteId, revision: &str, index: u64) -> PathBuf {
    let mut hasher = Sha256::new();
    hasher.update(id.as_str().as_bytes());
    hasher.update([0]);
    hasher.update(revision.as_bytes());
    let key: String = hasher
      .finalize()
      .iter()
      .map(|byte| format!("{byte:02x}"))
      .collect();
    self.root.join(&key[..2]).join(&key).join(index.to_string())
  }
}

fn remove_block(path: &Path) {
  if let Err(error) = fs::remove_file(path)
    && error.kind() != io::ErrorKind::NotFound
  {
    log::warn!("cannot remove cached block {}: {error}", path.display());
  }
  // Drop the file directory once its last block is gone; failure means it is not empty.
  if let Some(parent) = path.parent() {
    let _ = fs::remove_dir(parent);
  }
}

/// Walks the two directory levels of the layout and collects block files.
fn collect_blocks(
  directory: &Path,
  depth: usize,
  found: &mut Vec<(SystemTime, PathBuf, u64)>,
) -> io::Result<()> {
  for entry in fs::read_dir(directory)? {
    let entry = entry?;
    let file_type = entry.file_type()?;
    if depth < 2 && file_type.is_dir() {
      collect_blocks(&entry.path(), depth + 1, found)?;
    } else if depth == 2 && file_type.is_file() {
      let is_block = entry
        .file_name()
        .to_str()
        .is_some_and(|name| name.parse::<u64>().is_ok());
      if is_block {
        let metadata = entry.metadata()?;
        let modified = metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH);
        found.push((modified, entry.path(), metadata.len()));
      }
    }
  }
  Ok(())
}

fn remove_empty_directories(root: &Path) -> io::Result<()> {
  for entry in fs::read_dir(root)? {
    let path = entry?.path();
    if path.is_dir() {
      remove_empty_directories(&path)?;
      // Not empty when a block was written concurrently; that is fine.
      let _ = fs::remove_dir(&path);
    }
  }
  Ok(())
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn stores_and_reads_blocks_per_revision() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let cache = BlockCache::open(directory.path().join("blocks"), 1024).expect("open");
    let id = RemoteId::from("file");
    cache.put(&id, "r1", 0, b"old").expect("put");

    assert_eq!(cache.get(&id, "r1", 0).as_deref(), Some(&b"old"[..]));
    assert_eq!(cache.get(&id, "r2", 0), None, "a new revision misses");
    assert_eq!(cache.get(&id, "r1", 1), None);
    assert_eq!(cache.usage().used_bytes, 3);
  }

  #[test]
  fn evicts_least_recently_used_blocks() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let cache = BlockCache::open(directory.path().join("blocks"), 10).expect("open");
    let id = RemoteId::from("file");
    cache.put(&id, "r", 0, &[0; 4]).expect("put 0");
    cache.put(&id, "r", 1, &[1; 4]).expect("put 1");
    // Reading block 0 makes block 1 the oldest.
    assert!(cache.get(&id, "r", 0).is_some());
    cache.put(&id, "r", 2, &[2; 4]).expect("put 2");

    assert!(cache.get(&id, "r", 1).is_none(), "block 1 was evicted");
    assert!(cache.get(&id, "r", 0).is_some());
    assert!(cache.get(&id, "r", 2).is_some());
    assert_eq!(cache.usage().used_bytes, 8);
  }

  #[test]
  fn reopening_accounts_existing_blocks_and_clear_empties_them() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let root = directory.path().join("blocks");
    let id = RemoteId::from("file");
    BlockCache::open(root.clone(), 100)
      .expect("open")
      .put(&id, "r", 0, &[7; 5])
      .expect("put");

    let reopened = BlockCache::open(root.clone(), 100).expect("reopen");
    assert_eq!(reopened.usage().used_bytes, 5);
    reopened.clear().expect("clear");
    assert_eq!(reopened.usage().used_bytes, 0);
    assert!(reopened.get(&id, "r", 0).is_none());
    assert_eq!(fs::read_dir(&root).expect("list").count(), 0);
  }

  #[test]
  fn lowering_the_limit_evicts_immediately() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let cache = BlockCache::open(directory.path().join("blocks"), 100).expect("open");
    let id = RemoteId::from("file");
    cache.put(&id, "r", 0, &[0; 30]).expect("put 0");
    cache.put(&id, "r", 1, &[1; 30]).expect("put 1");
    cache.set_limit(40);

    assert_eq!(cache.usage().used_bytes, 30);
    assert!(cache.get(&id, "r", 1).is_some());
  }
}
