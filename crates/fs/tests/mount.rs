//! Mounts the filesystem for real with an in-memory drive.
//!
//! Skipped when the machine cannot mount FUSE filesystems (no `/dev/fuse` or
//! no `fusermount3`), as in most containers.

use argvus_connect_cache::{BLOCK_SIZE, BlockCache, BlockReader};
use argvus_connect_core::model::{ChangeBatch, EntryKind, RemoteEntry, RemoteId};
use argvus_connect_core::provider::{
  CloudProvider, CloudWriter, MetadataChange, ProviderError, StorageQuota, UploadSession,
  UploadTarget,
};
use argvus_connect_fs::{DriveFs, MountHandle, WriteAccess, mount};
use argvus_connect_sync::{Synchronizer, TreeHandle};
use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, UNIX_EPOCH};

const BIG_FILE_SIZE: u64 = BLOCK_SIZE + 4096;
/// Larger than the 8 MiB kept in memory, so uploads stream or spool.
const LARGE_FILE_SIZE: usize = 20 * 1024 * 1024 + 123;

fn pattern_byte(offset: u64) -> u8 {
  (offset % 253) as u8
}

fn pattern(length: usize) -> Vec<u8> {
  (0..length as u64).map(pattern_byte).collect()
}

/// A drive held in memory: entries, their content and the trash.
#[derive(Default)]
struct MemoryDrive {
  state: Mutex<DriveState>,
}

#[derive(Default)]
struct DriveState {
  entries: HashMap<RemoteId, (RemoteEntry, Vec<u8>)>,
  trashed: Vec<RemoteId>,
  sessions: HashMap<String, (UploadTarget, Vec<u8>)>,
  next_id: usize,
}

impl MemoryDrive {
  fn with(entries: Vec<(RemoteEntry, Vec<u8>)>) -> Arc<Self> {
    let drive = Self::default();
    drive.lock().entries = entries
      .into_iter()
      .map(|(entry, content)| (entry.id.clone(), (entry, content)))
      .collect();
    Arc::new(drive)
  }

  fn lock(&self) -> MutexGuard<'_, DriveState> {
    self.state.lock().expect("drive")
  }

  /// The entry called `name` under `parent`, with its content.
  fn find(&self, parent: &str, name: &str) -> Option<(RemoteEntry, Vec<u8>)> {
    self
      .lock()
      .entries
      .values()
      .find(|(entry, _)| entry.name == name && entry.parent == Some(parent.into()))
      .cloned()
  }

  fn is_trashed(&self, id: &str) -> bool {
    self.lock().trashed.contains(&id.into())
  }
}

impl CloudProvider for MemoryDrive {
  fn account_name(&self) -> Result<String, ProviderError> {
    Ok("test@example.com".to_owned())
  }
  fn root_id(&self) -> Result<RemoteId, ProviderError> {
    Ok("root".into())
  }
  fn list_all(&self) -> Result<Vec<RemoteEntry>, ProviderError> {
    Ok(
      self
        .lock()
        .entries
        .values()
        .map(|(entry, _)| entry.clone())
        .collect(),
    )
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
    let state = self.lock();
    let content = &state
      .entries
      .get(id)
      .ok_or_else(|| ProviderError::NotFound(id.0.clone()))?
      .1;
    let start = (offset as usize).min(content.len());
    let end = ((offset + length) as usize).min(content.len());
    Ok(content[start..end].to_vec())
  }
}

impl CloudWriter for MemoryDrive {
  fn create_folder(&self, parent: &RemoteId, name: &str) -> Result<RemoteEntry, ProviderError> {
    let mut state = self.lock();
    state.next_id += 1;
    let entry = entry(
      &format!("folder-{}", state.next_id),
      name,
      &parent.0,
      EntryKind::Folder,
    );
    state
      .entries
      .insert(entry.id.clone(), (entry.clone(), Vec::new()));
    Ok(entry)
  }

  fn start_upload(
    &self,
    target: &UploadTarget,
    _: Option<i64>,
  ) -> Result<UploadSession, ProviderError> {
    let mut state = self.lock();
    state.next_id += 1;
    let session = format!("session-{}", state.next_id);
    state
      .sessions
      .insert(session.clone(), (target.clone(), Vec::new()));
    Ok(UploadSession(session))
  }

  fn upload_part(
    &self,
    session: &UploadSession,
    offset: u64,
    data: &[u8],
    total: Option<u64>,
  ) -> Result<Option<RemoteEntry>, ProviderError> {
    let mut state = self.lock();
    let (target, received) = state.sessions.get_mut(&session.0).expect("session");
    assert_eq!(offset, received.len() as u64, "parts arrive in order");
    received.extend_from_slice(data);
    if total.is_none() {
      return Ok(None);
    }
    let (target, content) = (target.clone(), std::mem::take(received));
    state.next_id += 1;
    let revision = format!("r{}", state.next_id);
    let kind = EntryKind::File {
      size: content.len() as u64,
      revision,
    };
    let entry = match target {
      UploadTarget::New { parent, name } => {
        entry(&format!("file-{}", state.next_id), &name, &parent.0, kind)
      }
      UploadTarget::Replace { id } => {
        let mut entry = state.entries[&id].0.clone();
        entry.kind = kind;
        entry
      }
    };
    state
      .entries
      .insert(entry.id.clone(), (entry.clone(), content));
    Ok(Some(entry))
  }

  fn cancel_upload(&self, session: &UploadSession) {
    self.lock().sessions.remove(&session.0);
  }

  fn update(&self, id: &RemoteId, change: &MetadataChange) -> Result<RemoteEntry, ProviderError> {
    let mut state = self.lock();
    let (entry, _) = state
      .entries
      .get_mut(id)
      .ok_or_else(|| ProviderError::NotFound(id.0.clone()))?;
    if let Some(name) = &change.name {
      name.clone_into(&mut entry.name);
    }
    if let Some((from, to)) = &change.parent {
      assert_eq!(entry.parent.as_ref(), Some(from), "moved from its folder");
      entry.parent = Some(to.clone());
    }
    if let Some(time) = change.modified_unix {
      entry.modified_unix = time;
    }
    Ok(entry.clone())
  }

  fn trash(&self, id: &RemoteId) -> Result<(), ProviderError> {
    let mut state = self.lock();
    state
      .entries
      .remove(id)
      .ok_or_else(|| ProviderError::NotFound(id.0.clone()))?;
    state.trashed.push(id.clone());
    Ok(())
  }

  fn quota(&self) -> Result<StorageQuota, ProviderError> {
    Ok(StorageQuota {
      used: 1024 * 1024 * 1024,
      limit: Some(15 * 1024 * 1024 * 1024),
    })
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

fn file(id: &str, name: &str, parent: &str, content: &[u8]) -> (RemoteEntry, Vec<u8>) {
  let kind = EntryKind::File {
    size: content.len() as u64,
    revision: "1".to_owned(),
  };
  (entry(id, name, parent, kind), content.to_vec())
}

fn sample_drive() -> Arc<MemoryDrive> {
  MemoryDrive::with(vec![
    (
      entry("docs", "Documents", "root", EntryKind::Folder),
      Vec::new(),
    ),
    file("hello", "hello.txt", "docs", b"hello, drive\n"),
    file(
      "big",
      "video.mp4",
      "root",
      &pattern(usize::try_from(BIG_FILE_SIZE).expect("size")),
    ),
    (
      entry(
        "sheet",
        "Budget",
        "root",
        EntryKind::Link {
          url: "https://docs.google.com/spreadsheets/d/sheet".to_owned(),
        },
      ),
      Vec::new(),
    ),
  ])
}

fn can_mount() -> bool {
  Path::new("/dev/fuse").exists()
    && Command::new("fusermount3")
      .arg("--version")
      .output()
      .is_ok_and(|output| output.status.success())
}

/// A mounted drive and what the assertions look at.
struct Mounted {
  drive: Arc<MemoryDrive>,
  mount_point: PathBuf,
  spool_dir: PathBuf,
  failures: Arc<Mutex<Vec<String>>>,
  handle: Option<MountHandle>,
  _workspace: tempfile::TempDir,
}

impl Mounted {
  fn new(writable: bool) -> Self {
    let workspace = tempfile::tempdir().expect("temporary directory");
    let mount_point = workspace.path().join("Google Drive");
    let spool_dir = workspace.path().join("uploads");
    let drive = sample_drive();
    let tree = TreeHandle::default();
    let mut synchronizer = Synchronizer::new(
      drive.clone(),
      "test@example.com".to_owned(),
      workspace.path().join("index.json"),
      tree.clone(),
    );
    synchronizer.load().expect("load");
    let cache =
      Arc::new(BlockCache::open(workspace.path().join("blocks"), u64::MAX).expect("cache"));
    let reader = Arc::new(BlockReader::new(cache, drive.clone()));
    let failures = Arc::new(Mutex::new(Vec::new()));
    let mut filesystem = DriveFs::new(tree, reader);
    if writable {
      let reported = Arc::clone(&failures);
      filesystem = filesystem.with_writes(WriteAccess {
        writer: drive.clone(),
        changes: synchronizer.local_changes(),
        spool_dir: spool_dir.clone(),
        on_failure: Arc::new(move |message| reported.lock().expect("failures").push(message)),
      });
    }
    let handle = mount(filesystem, &mount_point).expect("mount");
    Self {
      drive,
      mount_point,
      spool_dir,
      failures,
      handle: Some(handle),
      _workspace: workspace,
    }
  }

  fn path(&self, relative: &str) -> PathBuf {
    self.mount_point.join(relative)
  }

  fn names(&self, relative: &str) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(self.path(relative))
      .expect("list folder")
      .map(|entry| {
        entry
          .expect("entry")
          .file_name()
          .into_string()
          .expect("utf-8")
      })
      .collect();
    names.sort();
    names
  }

  fn unmount(mut self) {
    if let Some(handle) = self.handle.take() {
      handle.unmount().expect("unmount");
    }
    assert_eq!(
      fs::read_dir(&self.mount_point).expect("empty dir").count(),
      0
    );
  }
}

#[test]
fn serves_folders_files_and_links_read_only() {
  if !can_mount() {
    eprintln!("skipped: FUSE is not available");
    return;
  }
  let mounted = Mounted::new(false);
  assert_eq!(
    mounted.names(""),
    ["Budget.desktop", "Documents", "video.mp4"]
  );

  let hello = mounted.path("Documents/hello.txt");
  assert_eq!(
    fs::read_to_string(&hello).expect("read file"),
    "hello, drive\n"
  );
  assert_eq!(fs::metadata(&hello).expect("metadata").len(), 13);

  // A read that crosses the first block boundary, at an offset.
  let mut video = fs::File::open(mounted.path("video.mp4")).expect("open video");
  let offset = BLOCK_SIZE - 16;
  video.seek(SeekFrom::Start(offset)).expect("seek");
  let mut buffer = vec![0; 64];
  video.read_exact(&mut buffer).expect("read across blocks");
  let expected: Vec<u8> = (offset..offset + 64).map(pattern_byte).collect();
  assert_eq!(buffer, expected);
  // An open file keeps the mount busy, and unmounting would report EBUSY.
  drop(video);

  let link = fs::read_to_string(mounted.path("Budget.desktop")).expect("read link");
  assert!(link.contains("URL=https://docs.google.com/spreadsheets/d/sheet"));

  let write = fs::write(mounted.path("new.txt"), b"x").expect_err("writes must fail");
  assert_eq!(write.raw_os_error(), Some(libc::EROFS));
  let missing = fs::metadata(mounted.path("missing")).expect_err("missing file");
  assert_eq!(missing.kind(), ErrorKind::NotFound);

  mounted.unmount();
}

#[test]
fn creates_copies_edits_moves_and_trashes() {
  if !can_mount() {
    eprintln!("skipped: FUSE is not available");
    return;
  }
  let mounted = Mounted::new(true);

  // A small new file, written and read back.
  fs::write(mounted.path("notes.txt"), b"first note\n").expect("create");
  assert_eq!(
    fs::read(mounted.path("notes.txt")).expect("read back"),
    b"first note\n"
  );
  let (notes, content) = mounted.drive.find("root", "notes.txt").expect("uploaded");
  assert_eq!(content, b"first note\n");

  // A large sequential copy streams: no temporary file is ever made.
  let large = pattern(LARGE_FILE_SIZE);
  fs::write(mounted.path("large.bin"), &large).expect("copy");
  assert!(!mounted.spool_dir.exists(), "the copy streamed");
  assert_eq!(
    mounted.drive.find("root", "large.bin").expect("uploaded").1,
    large
  );
  assert_eq!(
    fs::metadata(mounted.path("large.bin"))
      .expect("metadata")
      .len(),
    LARGE_FILE_SIZE as u64
  );

  // Out-of-order writes past the memory limit go through a nameless spool.
  let mut scattered = OpenOptions::new()
    .create_new(true)
    .write(true)
    .open(mounted.path("scattered.bin"))
    .expect("create scattered");
  scattered
    .seek(SeekFrom::Start(9 * 1024 * 1024))
    .expect("seek");
  scattered.write_all(b"tail").expect("write tail");
  scattered.seek(SeekFrom::Start(0)).expect("seek start");
  scattered.write_all(b"head").expect("write head");
  drop(scattered);
  let (_, scattered) = mounted
    .drive
    .find("root", "scattered.bin")
    .expect("uploaded");
  assert_eq!(scattered.len(), 9 * 1024 * 1024 + 4);
  assert_eq!(&scattered[..4], b"head");
  assert_eq!(&scattered[9 * 1024 * 1024..], b"tail");
  assert_eq!(
    fs::read_dir(&mounted.spool_dir)
      .expect("spool directory")
      .count(),
    0,
    "the temporary file had no name"
  );

  // Replacing and appending keep the same remote file.
  fs::write(mounted.path("Documents/hello.txt"), b"replaced\n").expect("replace");
  let mut append = OpenOptions::new()
    .append(true)
    .open(mounted.path("Documents/hello.txt"))
    .expect("open for append");
  append.write_all(b"appended\n").expect("append");
  drop(append);
  let (hello, content) = mounted.drive.find("docs", "hello.txt").expect("hello");
  assert_eq!(hello.id, RemoteId::from("hello"));
  assert_eq!(content, b"replaced\nappended\n");
  assert_eq!(
    fs::read(mounted.path("Documents/hello.txt")).expect("read"),
    b"replaced\nappended\n"
  );

  // The modification time of a file reaches the drive.
  let time = UNIX_EPOCH + Duration::from_secs(1_710_000_000);
  fs::File::options()
    .write(true)
    .open(mounted.path("notes.txt"))
    .expect("open notes")
    .set_modified(time)
    .expect("set time");
  assert_eq!(
    mounted
      .drive
      .find("root", "notes.txt")
      .expect("notes")
      .0
      .modified_unix,
    1_710_000_000
  );

  // Folders, moves and renames.
  fs::create_dir(mounted.path("Projects")).expect("mkdir");
  let projects = mounted.drive.find("root", "Projects").expect("folder").0;
  fs::rename(mounted.path("notes.txt"), mounted.path("Projects/plan.txt")).expect("move");
  assert_eq!(mounted.names("Projects"), ["plan.txt"]);
  let moved = mounted
    .drive
    .find(&projects.id.0, "plan.txt")
    .expect("moved");
  assert_eq!(moved.0.id, notes.id, "a move keeps the file");

  // A rename over an existing file sends the replaced one to the trash.
  fs::write(mounted.path("Projects/old.txt"), b"old").expect("old");
  let old = mounted
    .drive
    .find(&projects.id.0, "old.txt")
    .expect("old")
    .0;
  fs::rename(
    mounted.path("Projects/plan.txt"),
    mounted.path("Projects/old.txt"),
  )
  .expect("replace by rename");
  assert!(mounted.drive.is_trashed(&old.id.0));
  assert_eq!(mounted.names("Projects"), ["old.txt"]);

  // A desktop link keeps its extension and stays read-only.
  fs::rename(mounted.path("Budget.desktop"), mounted.path("Plan.desktop")).expect("rename link");
  assert_eq!(
    mounted.drive.find("root", "Plan").expect("document").0.id,
    RemoteId::from("sheet")
  );
  let link_write = fs::write(mounted.path("Plan.desktop"), b"x").expect_err("links are generated");
  assert_eq!(link_write.raw_os_error(), Some(libc::EACCES));

  // Trash: files, then folders once empty.
  let not_empty = fs::remove_dir(mounted.path("Projects")).expect_err("not empty");
  assert_eq!(not_empty.raw_os_error(), Some(libc::ENOTEMPTY));
  fs::remove_file(mounted.path("Projects/old.txt")).expect("remove file");
  fs::remove_dir(mounted.path("Projects")).expect("remove folder");
  assert!(mounted.drive.is_trashed(&notes.id.0));
  assert!(mounted.drive.is_trashed(&projects.id.0));
  assert!(!mounted.names("").contains(&"Projects".to_owned()));

  // File managers check the free space before copying.
  let statistics = nix_statvfs(&mounted.mount_point);
  assert!(statistics.0 > statistics.1 && statistics.1 > 0);

  assert!(
    mounted.failures.lock().expect("failures").is_empty(),
    "no change was refused"
  );
  mounted.unmount();
}

/// Total and available bytes of the filesystem at `path`.
fn nix_statvfs(path: &Path) -> (u64, u64) {
  let path = std::ffi::CString::new(path.as_os_str().as_encoded_bytes()).expect("path");
  // SAFETY: `path` is a valid NUL-terminated string and `statistics` is
  // written by statvfs before it is read.
  let statistics = unsafe {
    let mut statistics = std::mem::zeroed::<libc::statvfs>();
    assert_eq!(libc::statvfs(path.as_ptr(), &mut statistics), 0, "statvfs");
    statistics
  };
  (
    statistics.f_blocks * statistics.f_frsize,
    statistics.f_bavail * statistics.f_frsize,
  )
}
