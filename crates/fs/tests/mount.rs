//! Mounts the filesystem for real with an in-memory provider.
//!
//! Skipped when the machine cannot mount FUSE filesystems (no `/dev/fuse` or
//! no `fusermount3`), as in most containers.

use argvus_connect_cache::{BLOCK_SIZE, BlockCache, BlockReader};
use argvus_connect_core::model::{ChangeBatch, EntryKind, RemoteEntry, RemoteId};
use argvus_connect_core::provider::{CloudProvider, ProviderError};
use argvus_connect_fs::{DriveFs, mount};
use argvus_connect_sync::{Catalog, TreeHandle};
use std::fs;
use std::io::{ErrorKind, Read, Seek, SeekFrom};
use std::path::Path;
use std::process::Command;
use std::sync::Arc;

const BIG_FILE_SIZE: u64 = BLOCK_SIZE + 4096;

struct MemoryProvider;

fn big_file_byte(offset: u64) -> u8 {
  (offset % 253) as u8
}

impl CloudProvider for MemoryProvider {
  fn account_name(&self) -> Result<String, ProviderError> {
    Ok("test@example.com".to_owned())
  }
  fn root_id(&self) -> Result<RemoteId, ProviderError> {
    Ok("root".into())
  }
  fn list_all(&self) -> Result<Vec<RemoteEntry>, ProviderError> {
    Ok(Vec::new())
  }
  fn start_change_token(&self) -> Result<String, ProviderError> {
    Ok(String::new())
  }
  fn changes_since(&self, token: &str) -> Result<ChangeBatch, ProviderError> {
    Ok(ChangeBatch {
      changes: Vec::new(),
      next_token: token.to_owned(),
    })
  }
  fn read_range(&self, id: &RemoteId, offset: u64, length: u64) -> Result<Vec<u8>, ProviderError> {
    match id.as_str() {
      "hello" => Ok(b"hello, drive\n"[offset as usize..(offset + length) as usize].to_vec()),
      "big" => Ok((offset..offset + length).map(big_file_byte).collect()),
      other => Err(ProviderError::NotFound(other.to_owned())),
    }
  }
}

fn entry(id: &str, name: &str, parent: &str, kind: EntryKind) -> RemoteEntry {
  RemoteEntry {
    id: id.into(),
    name: name.to_owned(),
    parent: Some(parent.into()),
    kind,
    modified_unix: 1_700_000_000,
  }
}

fn can_mount() -> bool {
  Path::new("/dev/fuse").exists()
    && Command::new("fusermount3")
      .arg("--version")
      .output()
      .is_ok_and(|output| output.status.success())
}

#[test]
fn serves_folders_files_and_links_read_only() {
  if !can_mount() {
    eprintln!("skipped: FUSE is not available");
    return;
  }
  let workspace = tempfile::tempdir().expect("temporary directory");
  let mount_point = workspace.path().join("Google Drive");

  let mut catalog = Catalog::new(
    "root".into(),
    [
      entry("docs", "Documents", "root", EntryKind::Folder),
      entry(
        "hello",
        "hello.txt",
        "docs",
        EntryKind::File {
          size: 13,
          revision: "1".to_owned(),
        },
      ),
      entry(
        "big",
        "video.mp4",
        "root",
        EntryKind::File {
          size: BIG_FILE_SIZE,
          revision: "1".to_owned(),
        },
      ),
      entry(
        "sheet",
        "Budget",
        "root",
        EntryKind::Link {
          url: "https://docs.google.com/spreadsheets/d/sheet".to_owned(),
        },
      ),
    ],
  );
  let tree = TreeHandle::default();
  tree.replace(catalog.build_tree());
  let cache = Arc::new(BlockCache::open(workspace.path().join("blocks"), u64::MAX).expect("cache"));
  let reader = Arc::new(BlockReader::new(cache, Arc::new(MemoryProvider)));
  let handle = mount(DriveFs::new(tree, reader), &mount_point).expect("mount");

  let mut root_names: Vec<String> = fs::read_dir(&mount_point)
    .expect("list root")
    .map(|entry| {
      entry
        .expect("entry")
        .file_name()
        .into_string()
        .expect("utf-8")
    })
    .collect();
  root_names.sort();
  assert_eq!(root_names, ["Budget.desktop", "Documents", "video.mp4"]);

  let hello = mount_point.join("Documents").join("hello.txt");
  assert_eq!(
    fs::read_to_string(&hello).expect("read file"),
    "hello, drive\n"
  );
  assert_eq!(fs::metadata(&hello).expect("metadata").len(), 13);

  // A read that crosses the first block boundary, at an offset.
  let mut video = fs::File::open(mount_point.join("video.mp4")).expect("open video");
  let offset = BLOCK_SIZE - 16;
  video.seek(SeekFrom::Start(offset)).expect("seek");
  let mut buffer = vec![0; 64];
  video.read_exact(&mut buffer).expect("read across blocks");
  let expected: Vec<u8> = (offset..offset + 64).map(big_file_byte).collect();
  assert_eq!(buffer, expected);
  // An open file keeps the mount busy, and unmounting would report EBUSY.
  drop(video);

  let link = fs::read_to_string(mount_point.join("Budget.desktop")).expect("read link");
  assert!(link.contains("URL=https://docs.google.com/spreadsheets/d/sheet"));

  let write = fs::write(mount_point.join("new.txt"), b"x").expect_err("writes must fail");
  assert_eq!(write.raw_os_error(), Some(libc::EROFS));
  let missing = fs::metadata(mount_point.join("missing")).expect_err("missing file");
  assert_eq!(missing.kind(), ErrorKind::NotFound);

  handle.unmount().expect("unmount");
  assert_eq!(fs::read_dir(&mount_point).expect("empty dir").count(), 0);
}
