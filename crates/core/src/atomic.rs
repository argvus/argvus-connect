//! Atomic file replacement.
//!
//! Configuration, index snapshots and cache blocks are written to a temporary
//! file in the same directory and renamed over the target, so a crash or a full
//! disk never leaves a half-written file where a valid one was.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

/// Permission bits for files that may hold credentials or private file names.
pub const PRIVATE_FILE_MODE: u32 = 0o600;

static TEMPORARY_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// Writes `contents` to `path` atomically with the given permission bits.
///
/// The parent directory is created when missing. The previous file, if any,
/// stays untouched until the new contents are fully on disk.
pub fn write(path: &Path, contents: &[u8], mode: u32) -> io::Result<()> {
  let parent = path
    .parent()
    .filter(|parent| !parent.as_os_str().is_empty())
    .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path has no parent"))?;
  fs::create_dir_all(parent)?;
  let file_name = path
    .file_name()
    .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path has no file name"))?;
  // Threads of one process may write the same path at once (two readers
  // caching the same block), so each call needs its own temporary file.
  let sequence = TEMPORARY_SEQUENCE.fetch_add(1, Ordering::Relaxed);
  let mut temporary_name = file_name.to_os_string();
  temporary_name.push(format!(".tmp-{}-{sequence}", std::process::id()));
  let temporary_path = parent.join(temporary_name);

  let result = (|| {
    let mut file = OpenOptions::new()
      .write(true)
      .create(true)
      .truncate(true)
      .mode(mode)
      .open(&temporary_path)?;
    file.write_all(contents)?;
    file.sync_all()?;
    fs::rename(&temporary_path, path)
  })();
  if result.is_err() {
    // The temporary file is ours alone; a failed cleanup only leaves an orphan.
    let _ = fs::remove_file(&temporary_path);
  }
  result
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::os::unix::fs::PermissionsExt;

  #[test]
  fn replaces_existing_file_with_private_mode() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let target = directory.path().join("nested").join("file.toml");
    write(&target, b"first", PRIVATE_FILE_MODE).expect("first write");
    write(&target, b"second", PRIVATE_FILE_MODE).expect("second write");

    assert_eq!(fs::read(&target).expect("read back"), b"second");
    let mode = fs::metadata(&target)
      .expect("metadata")
      .permissions()
      .mode();
    assert_eq!(mode & 0o777, PRIVATE_FILE_MODE);
    let leftovers = fs::read_dir(target.parent().expect("parent"))
      .expect("list")
      .count();
    assert_eq!(leftovers, 1, "no temporary file stays behind");
  }

  #[test]
  fn threads_writing_the_same_path_all_succeed() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let target = directory.path().join("block");
    std::thread::scope(|scope| {
      for _ in 0..8 {
        scope.spawn(|| {
          for _ in 0..50 {
            write(&target, b"same block", PRIVATE_FILE_MODE).expect("concurrent write");
          }
        });
      }
    });
    assert_eq!(fs::read(&target).expect("read back"), b"same block");
    let leftovers = fs::read_dir(directory.path()).expect("list").count();
    assert_eq!(leftovers, 1, "no temporary file stays behind");
  }
}
