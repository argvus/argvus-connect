//! FUSE request handlers.

use crate::writes::{PendingFile, WriteAccess, Writes};
use argvus_connect_cache::BlockReader;
use argvus_connect_sync::{Node, NodeKind, TreeHandle};
use fuser::{
  Errno, FileAttr, FileHandle, FileType, Filesystem, FopenFlags, Generation, INodeNo, InitFlags,
  KernelConfig, LockOwner, OpenAccMode, OpenFlags, Owner, RenameFlags, ReplyAttr, ReplyCreate,
  ReplyData, ReplyDirectory, ReplyEmpty, ReplyEntry, ReplyOpen, ReplyStatfs, ReplyWrite, Request,
  TimeOrNow, WriteFlags,
};
use std::ffi::OsStr;
use std::io;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// How long the kernel may trust names and attributes. Short, because the tree
/// changes under the mount whenever the change feed reports something.
const ATTRIBUTE_TTL: Duration = Duration::from_secs(1);
const READ_ONLY_FOLDER_MODE: u16 = 0o555;
const READ_ONLY_FILE_MODE: u16 = 0o444;
const WRITABLE_FOLDER_MODE: u16 = 0o755;
const WRITABLE_FILE_MODE: u16 = 0o644;
/// Preferred I/O size reported to readers; matches the usual FUSE read size.
const PREFERRED_BLOCK_SIZE: u32 = 128 * 1024;
/// Block size of the space figures `df` and file managers show.
const STATFS_BLOCK_SIZE: u64 = 4096;
/// Space reported for an account without a storage limit: 1 PiB.
const UNLIMITED_SPACE: u64 = 1 << 50;
const MAXIMUM_NAME_LENGTH: u32 = 255;
/// Handle of files opened only for reading.
const READ_HANDLE: FileHandle = FileHandle(0);

pub struct DriveFs {
  tree: TreeHandle,
  reader: Arc<BlockReader>,
  writes: Option<Writes>,
  uid: u32,
  gid: u32,
}

impl DriveFs {
  /// A read-only filesystem. Files belong to the user running the daemon, the
  /// only user who can open the mount.
  pub fn new(tree: TreeHandle, reader: Arc<BlockReader>) -> Self {
    // SAFETY: getuid and getgid cannot fail and have no preconditions.
    let (uid, gid) = unsafe { (libc::getuid(), libc::getgid()) };
    Self {
      tree,
      reader,
      writes: None,
      uid,
      gid,
    }
  }

  /// Accepts new files, folders, renames, moves and trash through `access`.
  pub fn with_writes(mut self, access: WriteAccess) -> Self {
    self.writes = Some(Writes::new(access, Arc::clone(&self.reader)));
    self
  }

  pub fn is_writable(&self) -> bool {
    self.writes.is_some()
  }

  fn modes(&self) -> (u16, u16) {
    if self.is_writable() {
      (WRITABLE_FOLDER_MODE, WRITABLE_FILE_MODE)
    } else {
      (READ_ONLY_FOLDER_MODE, READ_ONLY_FILE_MODE)
    }
  }

  fn attributes(&self, node: &Node) -> FileAttr {
    let (folder_mode, file_mode) = self.modes();
    let (kind, perm, nlink) = match node.kind {
      NodeKind::Folder { .. } => (FileType::Directory, folder_mode, 2),
      NodeKind::File { .. } => (FileType::RegularFile, file_mode, 1),
      // The content of a link is generated: it cannot be written.
      NodeKind::Link { .. } => (FileType::RegularFile, READ_ONLY_FILE_MODE, 1),
    };
    // A file being written shows the size written so far.
    let pending = self
      .writes
      .as_ref()
      .and_then(|writes| writes.pending(node.inode));
    let size = pending
      .as_ref()
      .map_or_else(|| node.size(), |file| file.size);
    let modified = pending
      .as_ref()
      .map_or(node.modified_unix, |file| file.modified_unix);
    self.attributes_of(node.inode, kind, perm, nlink, size, modified)
  }

  fn pending_attributes(&self, inode: u64, file: &PendingFile) -> FileAttr {
    let (_, file_mode) = self.modes();
    self.attributes_of(
      inode,
      FileType::RegularFile,
      file_mode,
      1,
      file.size,
      file.modified_unix,
    )
  }

  fn attributes_of(
    &self,
    inode: u64,
    kind: FileType,
    perm: u16,
    nlink: u32,
    size: u64,
    modified_unix: i64,
  ) -> FileAttr {
    let modified = unix_time(modified_unix);
    FileAttr {
      ino: INodeNo(inode),
      size,
      blocks: size.div_ceil(512),
      atime: modified,
      mtime: modified,
      ctime: modified,
      crtime: modified,
      kind,
      perm,
      nlink,
      uid: self.uid,
      gid: self.gid,
      rdev: 0,
      blksize: PREFERRED_BLOCK_SIZE,
      flags: 0,
    }
  }

  /// Attributes of `inode`, from the tree or from the files being written.
  fn attributes_by_inode(&self, inode: u64) -> Option<FileAttr> {
    if let Some(node) = self.tree.current().node(inode) {
      return Some(self.attributes(node));
    }
    let writes = self.writes.as_ref()?;
    let file = writes.pending(inode).filter(|file| file.created)?;
    Some(self.pending_attributes(inode, &file))
  }

  fn writes(&self) -> Result<&Writes, Errno> {
    self.writes.as_ref().ok_or(Errno::EROFS)
  }
}

/// Every name the tree holds is UTF-8, so a name that is not cannot be found
/// or created.
fn utf8(name: &OsStr) -> Result<&str, Errno> {
  name.to_str().ok_or(Errno::EINVAL)
}

impl Filesystem for DriveFs {
  fn init(&mut self, _request: &Request, config: &mut KernelConfig) -> io::Result<()> {
    // With atomic O_TRUNC, open(O_TRUNC) arrives as one request, so replacing
    // a file uploads it once instead of uploading an empty file first.
    if self.is_writable()
      && let Err(refused) = config.add_capabilities(InitFlags::FUSE_ATOMIC_O_TRUNC)
    {
      log::debug!("the kernel refused atomic O_TRUNC ({refused:?})");
    }
    Ok(())
  }

  fn lookup(&self, _request: &Request, parent: INodeNo, name: &OsStr, reply: ReplyEntry) {
    let Ok(name) = utf8(name) else {
      reply.error(Errno::ENOENT);
      return;
    };
    let tree = self.tree.current();
    if let Some(node) = tree.lookup(parent.0, name) {
      reply.entry(&ATTRIBUTE_TTL, &self.attributes(node), Generation(0));
      return;
    }
    match self
      .writes
      .as_ref()
      .and_then(|writes| writes.pending_child(parent.0, name))
    {
      Some((inode, file)) => reply.entry(
        &ATTRIBUTE_TTL,
        &self.pending_attributes(inode, &file),
        Generation(0),
      ),
      None => reply.error(Errno::ENOENT),
    }
  }

  fn getattr(&self, _request: &Request, inode: INodeNo, _: Option<FileHandle>, reply: ReplyAttr) {
    match self.attributes_by_inode(inode.0) {
      Some(attributes) => reply.attr(&ATTRIBUTE_TTL, &attributes),
      None => reply.error(Errno::ENOENT),
    }
  }

  #[allow(clippy::too_many_arguments)] // Signature fixed by the fuser trait.
  fn setattr(
    &self,
    _request: &Request,
    inode: INodeNo,
    _mode: Option<u32>,
    _uid: Option<u32>,
    _gid: Option<u32>,
    size: Option<u64>,
    _atime: Option<TimeOrNow>,
    mtime: Option<TimeOrNow>,
    _ctime: Option<SystemTime>,
    handle: Option<FileHandle>,
    _crtime: Option<SystemTime>,
    _chgtime: Option<SystemTime>,
    _bkuptime: Option<SystemTime>,
    _flags: Option<fuser::BsdFileFlags>,
    _kill_suid_gid: bool,
    reply: ReplyAttr,
  ) {
    // Permissions and owners have no meaning on the drive: chmod and chown
    // succeed without changing anything, as cp -p and file managers expect.
    if size.is_some() || mtime.is_some() {
      let result = self.writes().and_then(|writes| {
        writes.set_attributes(
          &self.tree.current(),
          inode.0,
          handle.map(|handle| handle.0),
          size,
          mtime.map(unix_seconds),
        )
      });
      if let Err(error) = result {
        reply.error(error);
        return;
      }
    }
    match self.attributes_by_inode(inode.0) {
      Some(attributes) => reply.attr(&ATTRIBUTE_TTL, &attributes),
      None => reply.error(Errno::ENOENT),
    }
  }

  fn open(&self, _request: &Request, inode: INodeNo, flags: OpenFlags, _: bool, reply: ReplyOpen) {
    if flags.acc_mode() != OpenAccMode::O_RDONLY {
      let truncate = flags.0 & libc::O_TRUNC != 0;
      let result = self
        .writes()
        .and_then(|writes| writes.open(&self.tree.current(), inode.0, truncate));
      match result {
        Ok(handle) => reply.opened(FileHandle(handle), FopenFlags::empty()),
        Err(error) => reply.error(error),
      }
      return;
    }
    match self.tree.current().node(inode.0).map(|node| &node.kind) {
      Some(NodeKind::File { .. } | NodeKind::Link { .. }) => {
        reply.opened(READ_HANDLE, FopenFlags::empty());
      }
      Some(NodeKind::Folder { .. }) => reply.error(Errno::EISDIR),
      None
        if self
          .writes
          .as_ref()
          .is_some_and(|writes| writes.pending(inode.0).is_some()) =>
      {
        reply.opened(READ_HANDLE, FopenFlags::empty());
      }
      None => reply.error(Errno::ENOENT),
    }
  }

  #[allow(clippy::too_many_arguments)] // Signature fixed by the fuser trait.
  fn create(
    &self,
    _request: &Request,
    parent: INodeNo,
    name: &OsStr,
    _mode: u32,
    _umask: u32,
    _flags: i32,
    _kill_suid_gid: bool,
    _owner: Owner,
    reply: ReplyCreate,
  ) {
    let result = self.writes().and_then(|writes| {
      let name = utf8(name)?;
      let (inode, handle) = writes.create(&self.tree.current(), parent.0, name)?;
      let file = writes.pending(inode).ok_or(Errno::EIO)?;
      Ok((self.pending_attributes(inode, &file), handle))
    });
    match result {
      Ok((attributes, handle)) => reply.created(
        &ATTRIBUTE_TTL,
        &attributes,
        Generation(0),
        FileHandle(handle),
        FopenFlags::empty(),
      ),
      Err(error) => reply.error(error),
    }
  }

  #[allow(clippy::too_many_arguments)] // Signature fixed by the fuser trait.
  fn read(
    &self,
    _request: &Request,
    inode: INodeNo,
    handle: FileHandle,
    offset: u64,
    size: u32,
    _: OpenFlags,
    _: Option<LockOwner>,
    reply: ReplyData,
  ) {
    let tree = self.tree.current();
    let written = self.writes.as_ref().and_then(|writes| {
      // A write handle, or a file whose upload has not finished, reads what was written.
      let pending = writes.is_write_handle(handle.0)
        || writes.pending(inode.0).is_some_and(|file| file.created);
      pending.then(|| writes.read(handle.0, inode.0, offset, u64::from(size)))?
    });
    if let Some(result) = written {
      match result {
        Ok(data) => reply.data(&data),
        Err(error) => reply.error(error),
      }
      return;
    }
    let Some(node) = tree.node(inode.0) else {
      reply.error(Errno::ENOENT);
      return;
    };
    match &node.kind {
      NodeKind::File {
        size: file_size,
        revision,
      } => {
        // FUSE runs this on one of the session's worker threads, so a slow
        // download only holds this request.
        match self
          .reader
          .read(&node.id, revision, *file_size, offset, u64::from(size))
        {
          Ok(data) => reply.data(&data),
          Err(error) => {
            log::warn!("cannot read {}: {error}", node.name);
            reply.error(Errno::EIO);
          }
        }
      }
      NodeKind::Link { content } => {
        let bytes = content.as_bytes();
        let start = usize::try_from(offset)
          .unwrap_or(usize::MAX)
          .min(bytes.len());
        let end = start.saturating_add(size as usize).min(bytes.len());
        reply.data(&bytes[start..end]);
      }
      NodeKind::Folder { .. } => reply.error(Errno::EISDIR),
    }
  }

  #[allow(clippy::too_many_arguments)] // Signature fixed by the fuser trait.
  fn write(
    &self,
    _request: &Request,
    _inode: INodeNo,
    handle: FileHandle,
    offset: u64,
    data: &[u8],
    _write_flags: WriteFlags,
    _flags: OpenFlags,
    _lock_owner: Option<LockOwner>,
    reply: ReplyWrite,
  ) {
    match self
      .writes()
      .and_then(|writes| writes.write(handle.0, offset, data))
    {
      Ok(written) => reply.written(written),
      Err(error) => reply.error(error),
    }
  }

  /// Called on every close(): a written file is uploaded here, so close()
  /// reports whether it reached the drive.
  fn flush(
    &self,
    _request: &Request,
    _: INodeNo,
    handle: FileHandle,
    _: LockOwner,
    reply: ReplyEmpty,
  ) {
    match self.writes.as_ref().map(|writes| writes.flush(handle.0)) {
      Some(Err(error)) => reply.error(error),
      _ => reply.ok(),
    }
  }

  fn release(
    &self,
    _request: &Request,
    _: INodeNo,
    handle: FileHandle,
    _: OpenFlags,
    _: Option<LockOwner>,
    _: bool,
    reply: ReplyEmpty,
  ) {
    if let Some(writes) = &self.writes {
      writes.release(handle.0);
    }
    reply.ok();
  }

  /// The content is sent when the file is closed; there is nothing to make
  /// durable before that.
  fn fsync(&self, _request: &Request, _: INodeNo, _: FileHandle, _: bool, reply: ReplyEmpty) {
    reply.ok();
  }

  #[allow(clippy::too_many_arguments)] // Signature fixed by the fuser trait.
  fn mkdir(
    &self,
    _request: &Request,
    parent: INodeNo,
    name: &OsStr,
    _mode: u32,
    _umask: u32,
    _owner: Owner,
    reply: ReplyEntry,
  ) {
    let result = self.writes().and_then(|writes| {
      let name = utf8(name)?;
      writes.mkdir(&self.tree.current(), parent.0, name)?;
      let tree = self.tree.current();
      let node = tree.lookup(parent.0, name).ok_or(Errno::EIO)?;
      Ok(self.attributes(node))
    });
    match result {
      Ok(attributes) => reply.entry(&ATTRIBUTE_TTL, &attributes, Generation(0)),
      Err(error) => reply.error(error),
    }
  }

  fn unlink(&self, _request: &Request, parent: INodeNo, name: &OsStr, reply: ReplyEmpty) {
    let result = self
      .writes()
      .and_then(|writes| writes.unlink(&self.tree.current(), parent.0, utf8(name)?));
    match result {
      Ok(()) => reply.ok(),
      Err(error) => reply.error(error),
    }
  }

  fn rmdir(&self, _request: &Request, parent: INodeNo, name: &OsStr, reply: ReplyEmpty) {
    let result = self
      .writes()
      .and_then(|writes| writes.rmdir(&self.tree.current(), parent.0, utf8(name)?));
    match result {
      Ok(()) => reply.ok(),
      Err(error) => reply.error(error),
    }
  }

  #[allow(clippy::too_many_arguments)] // Signature fixed by the fuser trait.
  fn rename(
    &self,
    _request: &Request,
    parent: INodeNo,
    name: &OsStr,
    new_parent: INodeNo,
    new_name: &OsStr,
    flags: RenameFlags,
    _owner: Option<Owner>,
    reply: ReplyEmpty,
  ) {
    let result = self.writes().and_then(|writes| {
      writes.rename(
        &self.tree.current(),
        (parent.0, utf8(name)?),
        (new_parent.0, utf8(new_name)?),
        flags,
      )
    });
    match result {
      Ok(()) => reply.ok(),
      Err(error) => reply.error(error),
    }
  }

  fn opendir(&self, _request: &Request, inode: INodeNo, _: OpenFlags, reply: ReplyOpen) {
    match self.tree.current().node(inode.0).map(|node| &node.kind) {
      Some(NodeKind::Folder { .. }) => reply.opened(READ_HANDLE, FopenFlags::empty()),
      Some(_) => reply.error(Errno::ENOTDIR),
      None => reply.error(Errno::ENOENT),
    }
  }

  fn readdir(
    &self,
    _request: &Request,
    inode: INodeNo,
    _: FileHandle,
    offset: u64,
    mut reply: ReplyDirectory,
  ) {
    let tree = self.tree.current();
    let Some(folder) = tree.node(inode.0) else {
      reply.error(Errno::ENOENT);
      return;
    };
    if !matches!(folder.kind, NodeKind::Folder { .. }) {
      reply.error(Errno::ENOTDIR);
      return;
    }
    let special = [
      (folder.inode, FileType::Directory, ".".to_owned()),
      (folder.parent, FileType::Directory, "..".to_owned()),
    ];
    let children = tree.children(folder.inode).map(|child| {
      let kind = match child.kind {
        NodeKind::Folder { .. } => FileType::Directory,
        _ => FileType::RegularFile,
      };
      (child.inode, kind, child.name.clone())
    });
    let pending = self
      .writes
      .as_ref()
      .map(|writes| writes.pending_children(folder.inode))
      .unwrap_or_default()
      .into_iter()
      .map(|(inode, name)| (inode, FileType::RegularFile, name));
    // The offset of an entry is its position plus one: the kernel passes back
    // the offset of the last entry it received to continue after it.
    for (position, (child_inode, kind, name)) in special
      .into_iter()
      .chain(children)
      .chain(pending)
      .enumerate()
      .skip(usize::try_from(offset).unwrap_or(usize::MAX))
    {
      if reply.add(INodeNo(child_inode), position as u64 + 1, kind, &name) {
        break;
      }
    }
    reply.ok();
  }

  fn statfs(&self, _request: &Request, _: INodeNo, reply: ReplyStatfs) {
    let files = self.tree.current().len() as u64;
    // Without the quota, a writable mount would look full: file managers
    // check the free space before they copy.
    let (total, free) = match self.writes.as_ref().and_then(Writes::quota) {
      Some(quota) => {
        let total = quota.limit.unwrap_or(UNLIMITED_SPACE);
        (total, total.saturating_sub(quota.used))
      }
      None => (0, 0),
    };
    let block = u32::try_from(STATFS_BLOCK_SIZE).unwrap_or(u32::MAX);
    reply.statfs(
      total / STATFS_BLOCK_SIZE,
      free / STATFS_BLOCK_SIZE,
      free / STATFS_BLOCK_SIZE,
      files,
      0,
      block,
      MAXIMUM_NAME_LENGTH,
      block,
    );
  }
}

fn unix_time(seconds: i64) -> SystemTime {
  match u64::try_from(seconds) {
    Ok(seconds) => UNIX_EPOCH + Duration::from_secs(seconds),
    Err(_) => UNIX_EPOCH,
  }
}

fn unix_seconds(time: TimeOrNow) -> i64 {
  let time = match time {
    TimeOrNow::SpecificTime(time) => time,
    TimeOrNow::Now => SystemTime::now(),
  };
  time.duration_since(UNIX_EPOCH).map_or(0, |elapsed| {
    i64::try_from(elapsed.as_secs()).unwrap_or(i64::MAX)
  })
}
