//! The content of a file opened for writing, on its way to the provider.
//!
//! The content lives in one of three places, chosen by how the program writes:
//!
//! - **memory**, up to [`PART_SIZE`] bytes, written in any order;
//! - **streaming**: a program that only appends (`cp`, a file manager copy)
//!   goes past [`PART_SIZE`] and the content is sent in parts while it is
//!   written. Only the part not sent yet stays in memory, so nothing touches
//!   the disk. Writing again before the sent part fails;
//! - **spool**: a program that writes out of order, truncates, or edits an
//!   existing file gets an anonymous temporary file (`O_TMPFILE`). It has no
//!   name, so it disappears when the upload ends, even after a crash.

use argvus_connect_cache::BlockReader;
use argvus_connect_core::model::{EntryKind, RemoteEntry, RemoteId};
use argvus_connect_core::provider::{
  CloudWriter, MetadataChange, ProviderError, UPLOAD_PART_ALIGNMENT, UploadSession, UploadTarget,
};
use std::fs::{self, File};
use std::io;
use std::os::unix::fs::{DirBuilderExt, FileExt};
use std::path::Path;

/// Bytes kept in memory, and size of each streamed part: 8 MiB.
pub(crate) const PART_SIZE: u64 = 32 * UPLOAD_PART_ALIGNMENT;
const PART_LENGTH: usize = PART_SIZE as usize;
const SPOOL_DIRECTORY_MODE: u32 = 0o700;

#[derive(Debug, thiserror::Error)]
pub(crate) enum UploadError {
  #[error(transparent)]
  Provider(#[from] ProviderError),
  #[error("temporary file: {0}")]
  Spool(#[from] io::Error),
  /// The program went back to bytes that were already streamed.
  #[error("bytes before offset {sent} were already sent")]
  AlreadySent { sent: u64 },
}

/// What an upload needs from the outside.
pub(crate) struct UploadContext<'a> {
  pub writer: &'a dyn CloudWriter,
  pub reader: &'a BlockReader,
  pub spool_dir: &'a Path,
}

enum Content {
  /// The remote file, not read yet.
  Remote {
    id: RemoteId,
    revision: String,
  },
  Memory(Vec<u8>),
  /// Bytes before `sent` went to `session`; `window` holds the rest.
  Streaming {
    session: UploadSession,
    session_target: UploadTarget,
    sent: u64,
    window: Vec<u8>,
  },
  Spool(File),
}

pub(crate) struct Upload {
  /// Where the content goes. A rename of a file not created yet changes it.
  target: UploadTarget,
  content: Content,
  size: u64,
  /// Whether every write so far continued at the end of the file.
  sequential: bool,
  /// Whether the content differs from the remote file.
  dirty: bool,
  modified_unix: Option<i64>,
}

impl Upload {
  /// A new, empty file. It is created remotely even if nothing is written.
  pub(crate) fn new_file(parent: RemoteId, name: String) -> Self {
    Self {
      target: UploadTarget::New { parent, name },
      content: Content::Memory(Vec::new()),
      size: 0,
      sequential: true,
      dirty: true,
      modified_unix: None,
    }
  }

  /// An existing file. `truncate` (`O_TRUNC`) starts from an empty file
  /// without downloading the old content.
  pub(crate) fn existing(id: RemoteId, revision: String, size: u64, truncate: bool) -> Self {
    let target = UploadTarget::Replace { id: id.clone() };
    if truncate {
      return Self {
        target,
        content: Content::Memory(Vec::new()),
        size: 0,
        sequential: true,
        dirty: true,
        modified_unix: None,
      };
    }
    Self {
      target,
      content: Content::Remote { id, revision },
      size,
      sequential: true,
      dirty: false,
      modified_unix: None,
    }
  }

  pub(crate) fn size(&self) -> u64 {
    self.size
  }

  /// Whether the content has changes that did not reach the provider.
  pub(crate) fn is_dirty(&self) -> bool {
    self.dirty
  }

  pub(crate) fn target(&self) -> &UploadTarget {
    &self.target
  }

  pub(crate) fn set_target(&mut self, target: UploadTarget) {
    self.target = target;
  }

  pub(crate) fn set_modified(&mut self, unix_seconds: i64) {
    self.modified_unix = Some(unix_seconds);
    self.dirty = true;
  }

  pub(crate) fn write(
    &mut self,
    context: &UploadContext<'_>,
    offset: u64,
    data: &[u8],
  ) -> Result<(), UploadError> {
    let end = offset + data.len() as u64;
    if offset != self.size {
      self.sequential = false;
    }
    if matches!(self.content, Content::Remote { .. }) {
      self.spool(context)?;
    }
    if matches!(self.content, Content::Memory(_)) && end > PART_SIZE {
      if self.sequential {
        self.start_streaming(context)?;
      } else {
        self.spool(context)?;
      }
    }
    match &mut self.content {
      Content::Remote { .. } => unreachable!("spooled above"),
      Content::Memory(buffer) => write_into(buffer, 0, offset, data),
      Content::Streaming { sent, window, .. } => {
        if offset < *sent {
          return Err(UploadError::AlreadySent { sent: *sent });
        }
        write_into(window, *sent, offset, data);
      }
      Content::Spool(file) => file.write_all_at(data, offset)?,
    }
    self.size = self.size.max(end);
    self.dirty = true;
    self.send_full_parts(context)
  }

  pub(crate) fn truncate(
    &mut self,
    context: &UploadContext<'_>,
    size: u64,
  ) -> Result<(), UploadError> {
    if size == self.size {
      return Ok(());
    }
    // Emptying the file keeps a copy "sequential": the writes that follow
    // start at the end again. Any other size breaks that.
    if size != 0 {
      self.sequential = false;
    }
    match self.content {
      Content::Remote { .. } if size == 0 => self.content = Content::Memory(Vec::new()),
      Content::Memory(ref mut buffer) if size <= PART_SIZE => {
        buffer.resize(usize::try_from(size).unwrap_or(usize::MAX), 0);
      }
      Content::Remote { .. } | Content::Memory(_) => {
        self.spool(context)?;
        self.truncate_spool(size)?;
      }
      Content::Streaming {
        sent,
        ref mut window,
        ..
      } => {
        if size < sent {
          return Err(UploadError::AlreadySent { sent });
        }
        window.resize(usize::try_from(size - sent).unwrap_or(usize::MAX), 0);
      }
      Content::Spool(ref file) => file.set_len(size)?,
    }
    self.size = size;
    self.dirty = true;
    Ok(())
  }

  pub(crate) fn read(
    &self,
    context: &UploadContext<'_>,
    offset: u64,
    length: u64,
  ) -> Result<Vec<u8>, UploadError> {
    let end = offset.saturating_add(length).min(self.size);
    if offset >= end {
      return Ok(Vec::new());
    }
    match &self.content {
      Content::Remote { id, revision } => Ok(
        context
          .reader
          .read(id, revision, self.size, offset, length)?,
      ),
      Content::Memory(buffer) => Ok(slice(buffer, 0, offset, end).to_vec()),
      Content::Streaming { sent, window, .. } => {
        if offset < *sent {
          return Err(UploadError::AlreadySent { sent: *sent });
        }
        Ok(slice(window, *sent, offset, end).to_vec())
      }
      Content::Spool(file) => {
        let mut buffer = vec![0; usize::try_from(end - offset).unwrap_or(usize::MAX)];
        let mut filled = 0;
        while filled < buffer.len() {
          match file.read_at(&mut buffer[filled..], offset + filled as u64)? {
            0 => break,
            count => filled += count,
          }
        }
        buffer.truncate(filled);
        Ok(buffer)
      }
    }
  }

  /// Sends what is left and returns the finished file, or `None` when nothing
  /// changed. Afterwards the upload stands for the new remote file, so the
  /// handle can be written again.
  pub(crate) fn finish(
    &mut self,
    context: &UploadContext<'_>,
  ) -> Result<Option<RemoteEntry>, UploadError> {
    if !self.dirty {
      return Ok(None);
    }
    let total = self.size;
    let (entry, session_target) = match &self.content {
      Content::Remote { id, .. } => {
        // Only the modification time changed.
        let change = MetadataChange {
          modified_unix: self.modified_unix,
          ..MetadataChange::default()
        };
        (context.writer.update(id, &change)?, self.target.clone())
      }
      Content::Memory(buffer) => {
        let session = context
          .writer
          .start_upload(&self.target, self.modified_unix)?;
        let entry = context
          .writer
          .upload_part(&session, 0, buffer, Some(total))?;
        (finished(entry)?, self.target.clone())
      }
      Content::Streaming {
        session,
        session_target,
        sent,
        window,
      } => {
        let entry = context
          .writer
          .upload_part(session, *sent, window, Some(total))?;
        (finished(entry)?, session_target.clone())
      }
      Content::Spool(file) => (
        upload_spool(context, file, &self.target, self.modified_unix, total)?,
        self.target.clone(),
      ),
    };
    let entry = self.follow_rename(context, entry, &session_target)?;
    let revision = match &entry.kind {
      EntryKind::File { revision, .. } => revision.clone(),
      _ => String::new(),
    };
    self.size = entry_size(&entry);
    self.target = UploadTarget::Replace {
      id: entry.id.clone(),
    };
    self.content = Content::Remote {
      id: entry.id.clone(),
      revision,
    };
    self.sequential = true;
    self.dirty = false;
    self.modified_unix = None;
    Ok(Some(entry))
  }

  /// Abandons a streamed upload, so the provider drops the parts already sent.
  pub(crate) fn cancel(&self, context: &UploadContext<'_>) {
    if let Content::Streaming { session, .. } = &self.content {
      context.writer.cancel_upload(session);
    }
  }

  /// A file renamed while it streamed was created under its first name.
  fn follow_rename(
    &self,
    context: &UploadContext<'_>,
    entry: RemoteEntry,
    session_target: &UploadTarget,
  ) -> Result<RemoteEntry, UploadError> {
    let (
      UploadTarget::New {
        parent: first_parent,
        name: first_name,
      },
      UploadTarget::New { parent, name },
    ) = (session_target, &self.target)
    else {
      return Ok(entry);
    };
    if first_parent == parent && first_name == name {
      return Ok(entry);
    }
    let change = MetadataChange {
      name: (first_name != name).then(|| name.clone()),
      parent: (first_parent != parent).then(|| (first_parent.clone(), parent.clone())),
      modified_unix: None,
    };
    Ok(context.writer.update(&entry.id, &change)?)
  }

  /// Turns the memory content into the first window of a resumable upload.
  /// The session opens first, so a failure leaves the content in memory.
  fn start_streaming(&mut self, context: &UploadContext<'_>) -> Result<(), UploadError> {
    let session = context
      .writer
      .start_upload(&self.target, self.modified_unix)?;
    let window = match std::mem::replace(&mut self.content, Content::Memory(Vec::new())) {
      Content::Memory(buffer) => buffer,
      other => {
        self.content = other;
        return Ok(());
      }
    };
    self.content = Content::Streaming {
      session,
      session_target: self.target.clone(),
      sent: 0,
      window,
    };
    Ok(())
  }

  fn send_full_parts(&mut self, context: &UploadContext<'_>) -> Result<(), UploadError> {
    let Content::Streaming {
      session,
      sent,
      window,
      ..
    } = &mut self.content
    else {
      return Ok(());
    };
    while window.len() > PART_LENGTH {
      context
        .writer
        .upload_part(session, *sent, &window[..PART_LENGTH], None)?;
      window.drain(..PART_LENGTH);
      *sent += PART_SIZE;
    }
    Ok(())
  }

  /// Moves the content to an anonymous temporary file.
  fn spool(&mut self, context: &UploadContext<'_>) -> Result<(), UploadError> {
    fs::DirBuilder::new()
      .recursive(true)
      .mode(SPOOL_DIRECTORY_MODE)
      .create(context.spool_dir)?;
    let file = tempfile::tempfile_in(context.spool_dir)?;
    match &self.content {
      Content::Remote { id, revision } => {
        let mut offset = 0;
        while offset < self.size {
          let block = context
            .reader
            .read(id, revision, self.size, offset, PART_SIZE)?;
          if block.is_empty() {
            break;
          }
          file.write_all_at(&block, offset)?;
          offset += block.len() as u64;
        }
        file.set_len(self.size)?;
      }
      Content::Memory(buffer) => file.write_all_at(buffer, 0)?,
      Content::Streaming { sent, .. } => return Err(UploadError::AlreadySent { sent: *sent }),
      Content::Spool(_) => return Ok(()),
    }
    self.content = Content::Spool(file);
    Ok(())
  }

  fn truncate_spool(&mut self, size: u64) -> Result<(), UploadError> {
    if let Content::Spool(file) = &self.content {
      file.set_len(size)?;
    }
    Ok(())
  }
}

/// Writes `data` at file `offset` into `buffer`, which starts at file offset
/// `start`, filling a gap with zeros like a sparse file.
fn write_into(buffer: &mut Vec<u8>, start: u64, offset: u64, data: &[u8]) {
  let from = usize::try_from(offset - start).unwrap_or(usize::MAX);
  let to = from + data.len();
  if buffer.len() < to {
    buffer.resize(to, 0);
  }
  buffer[from..to].copy_from_slice(data);
}

fn slice(buffer: &[u8], start: u64, offset: u64, end: u64) -> &[u8] {
  let from = usize::try_from(offset - start)
    .unwrap_or(usize::MAX)
    .min(buffer.len());
  let to = usize::try_from(end - start)
    .unwrap_or(usize::MAX)
    .min(buffer.len());
  &buffer[from..to]
}

fn upload_spool(
  context: &UploadContext<'_>,
  file: &File,
  target: &UploadTarget,
  modified_unix: Option<i64>,
  total: u64,
) -> Result<RemoteEntry, UploadError> {
  let session = context.writer.start_upload(target, modified_unix)?;
  let mut buffer = vec![0; PART_LENGTH];
  let mut offset = 0;
  loop {
    let length = (total - offset).min(PART_SIZE) as usize;
    file.read_exact_at(&mut buffer[..length], offset)?;
    let last = offset + length as u64 == total;
    let entry =
      context
        .writer
        .upload_part(&session, offset, &buffer[..length], last.then_some(total))?;
    if last {
      return finished(entry);
    }
    offset += length as u64;
  }
}

fn finished(entry: Option<RemoteEntry>) -> Result<RemoteEntry, UploadError> {
  entry.ok_or_else(|| {
    UploadError::Provider(ProviderError::Protocol(
      "the upload ended without a file".to_owned(),
    ))
  })
}

fn entry_size(entry: &RemoteEntry) -> u64 {
  match entry.kind {
    EntryKind::File { size, .. } => size,
    _ => 0,
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::test_drive::MemoryDrive;
  use argvus_connect_cache::BlockCache;
  use std::sync::Arc;

  /// Writes of 128 KiB, the usual FUSE write size.
  const WRITE_SIZE: usize = 128 * 1024;

  struct Fixture {
    drive: Arc<MemoryDrive>,
    reader: BlockReader,
    spool_dir: std::path::PathBuf,
    directory: tempfile::TempDir,
  }

  impl Fixture {
    fn new() -> Self {
      let directory = tempfile::tempdir().expect("temporary directory");
      let drive = Arc::new(MemoryDrive::default());
      let cache =
        Arc::new(BlockCache::open(directory.path().join("blocks"), u64::MAX).expect("cache"));
      let reader = BlockReader::new(cache, drive.clone());
      Self {
        drive,
        reader,
        spool_dir: directory.path().join("uploads"),
        directory,
      }
    }

    fn spool_dir(&self) -> &Path {
      &self.spool_dir
    }

    fn context(&self) -> UploadContext<'_> {
      UploadContext {
        writer: self.drive.as_ref(),
        reader: &self.reader,
        spool_dir: &self.spool_dir,
      }
    }
  }

  fn pattern(length: usize) -> Vec<u8> {
    (0..length).map(|index| (index % 251) as u8).collect()
  }

  fn copy_sequentially(upload: &mut Upload, context: &UploadContext<'_>, content: &[u8]) {
    for (index, chunk) in content.chunks(WRITE_SIZE).enumerate() {
      upload
        .write(context, (index * WRITE_SIZE) as u64, chunk)
        .expect("write");
    }
  }

  #[test]
  fn small_files_stay_in_memory_and_go_in_one_part() {
    let fixture = Fixture::new();
    let context = fixture.context();
    let mut upload = Upload::new_file("root".into(), "notes.txt".to_owned());
    upload.write(&context, 6, b"world").expect("write");
    upload.write(&context, 0, b"hello ").expect("write back");

    let entry = upload.finish(&context).expect("finish").expect("file");
    assert_eq!(fixture.drive.content(&entry.id), b"hello world");
    assert_eq!(fixture.drive.parts(), [(0, 11, true)]);
    assert!(!fixture.spool_dir().exists(), "nothing touched the disk");
    assert!(upload.finish(&context).expect("again").is_none(), "clean");
  }

  #[test]
  fn an_empty_new_file_is_still_created() {
    let fixture = Fixture::new();
    let context = fixture.context();
    let mut upload = Upload::new_file("root".into(), "empty".to_owned());
    let entry = upload.finish(&context).expect("finish").expect("file");
    assert!(fixture.drive.content(&entry.id).is_empty());
  }

  #[test]
  fn sequential_copies_stream_without_a_temporary_file() {
    let fixture = Fixture::new();
    let context = fixture.context();
    let content = pattern(2 * PART_LENGTH + 3 * WRITE_SIZE + 17);
    let mut upload = Upload::new_file("root".into(), "video.mp4".to_owned());
    copy_sequentially(&mut upload, &context, &content);

    let parts = fixture.drive.parts();
    assert_eq!(
      parts,
      [(0, PART_LENGTH, false), (PART_SIZE, PART_LENGTH, false)],
      "full parts leave while the file is written"
    );
    let entry = upload.finish(&context).expect("finish").expect("file");
    assert_eq!(fixture.drive.content(&entry.id), content);
    assert!(!fixture.spool_dir().exists(), "nothing touched the disk");
  }

  #[test]
  fn streamed_bytes_cannot_be_written_again() {
    let fixture = Fixture::new();
    let context = fixture.context();
    let mut upload = Upload::new_file("root".into(), "big.bin".to_owned());
    copy_sequentially(
      &mut upload,
      &context,
      &pattern(PART_LENGTH + 2 * WRITE_SIZE),
    );
    let error = upload
      .write(&context, 0, b"header")
      .expect_err("already sent");
    assert!(matches!(error, UploadError::AlreadySent { sent } if sent == PART_SIZE));
    // The part not sent yet can still change.
    upload
      .write(&context, PART_SIZE + 1, b"x")
      .expect("unsent part");
  }

  #[test]
  fn out_of_order_writes_use_an_anonymous_spool() {
    let fixture = Fixture::new();
    let context = fixture.context();
    let mut upload = Upload::new_file("root".into(), "archive.zip".to_owned());
    let mut content = pattern(PART_LENGTH + WRITE_SIZE);
    upload
      .write(&context, 0, &content[..WRITE_SIZE])
      .expect("first");
    // A gap, as a program that reserves space for a header does.
    upload
      .write(&context, 2 * WRITE_SIZE as u64, &content[2 * WRITE_SIZE..])
      .expect("past the memory limit");
    upload
      .write(
        &context,
        WRITE_SIZE as u64,
        &content[WRITE_SIZE..2 * WRITE_SIZE],
      )
      .expect("fill the gap");
    content.truncate(content.len() - 1);
    upload
      .truncate(&context, content.len() as u64)
      .expect("truncate");
    assert_eq!(
      upload.read(&context, 0, 4).expect("read back"),
      content[..4]
    );

    let entry = upload.finish(&context).expect("finish").expect("file");
    assert_eq!(fixture.drive.content(&entry.id), content);
    let names = std::fs::read_dir(fixture.spool_dir())
      .expect("spool directory")
      .count();
    assert_eq!(names, 0, "the temporary file has no name");
  }

  #[test]
  fn editing_an_existing_file_downloads_it_first() {
    let fixture = Fixture::new();
    fixture.drive.insert("doc", b"version one");
    let context = fixture.context();
    let mut upload = Upload::existing("doc".into(), "r0".to_owned(), 11, false);
    assert_eq!(upload.read(&context, 0, 7).expect("read"), b"version");
    upload.write(&context, 8, b"two").expect("edit");
    upload.truncate(&context, 11).expect("same size");

    let entry = upload.finish(&context).expect("finish").expect("file");
    assert_eq!(entry.id, RemoteId::from("doc"), "the same file, replaced");
    assert_eq!(fixture.drive.content(&entry.id), b"version two");
  }

  #[test]
  fn opening_with_truncate_never_downloads() {
    let fixture = Fixture::new();
    fixture.drive.insert("doc", b"old content");
    let context = fixture.context();
    let mut upload = Upload::existing("doc".into(), "r0".to_owned(), 11, true);
    upload.write(&context, 0, b"new").expect("write");
    let entry = upload.finish(&context).expect("finish").expect("file");
    assert_eq!(fixture.drive.content(&entry.id), b"new");
    assert!(
      fixture.directory.path().join("blocks").read_dir().is_err()
        || fixture
          .directory
          .path()
          .join("blocks")
          .read_dir()
          .expect("blocks")
          .next()
          .is_none(),
      "no block of the old content was downloaded"
    );
  }

  #[test]
  fn a_rename_while_streaming_reaches_the_drive() {
    let fixture = Fixture::new();
    let context = fixture.context();
    let mut upload = Upload::new_file("root".into(), "download.part".to_owned());
    copy_sequentially(&mut upload, &context, &pattern(PART_LENGTH + WRITE_SIZE));
    upload.set_target(UploadTarget::New {
      parent: "root".into(),
      name: "download.iso".to_owned(),
    });
    let entry = upload.finish(&context).expect("finish").expect("file");
    assert_eq!(entry.name, "download.iso");
  }
}
