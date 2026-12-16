//! FUSE request handlers.

use argvus_connect_cache::BlockReader;
use argvus_connect_sync::{Node, NodeKind, TreeHandle};
use fuser::{
  Errno, FileAttr, FileHandle, FileType, Filesystem, FopenFlags, Generation, INodeNo, LockOwner,
  OpenAccMode, OpenFlags, ReplyAttr, ReplyData, ReplyDirectory, ReplyEmpty, ReplyEntry, ReplyOpen,
  ReplyStatfs, Request,
};
use std::ffi::OsStr;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// How long the kernel may trust names and attributes. Short, because the tree
/// changes under the mount whenever the change feed reports something.
const ATTRIBUTE_TTL: Duration = Duration::from_secs(1);
const FOLDER_MODE: u16 = 0o555;
const FILE_MODE: u16 = 0o444;
/// Preferred I/O size reported to readers; matches the usual FUSE read size.
const PREFERRED_BLOCK_SIZE: u32 = 128 * 1024;
const MAXIMUM_NAME_LENGTH: u32 = 255;

pub struct DriveFs {
  tree: TreeHandle,
  reader: Arc<BlockReader>,
  uid: u32,
  gid: u32,
}

impl DriveFs {
  /// Files belong to the user running the daemon, the only user who can open the mount.
  pub fn new(tree: TreeHandle, reader: Arc<BlockReader>) -> Self {
    // SAFETY: getuid and getgid cannot fail and have no preconditions.
    let (uid, gid) = unsafe { (libc::getuid(), libc::getgid()) };
    Self {
      tree,
      reader,
      uid,
      gid,
    }
  }

  fn attributes(&self, node: &Node) -> FileAttr {
    let (kind, perm, nlink) = match node.kind {
      NodeKind::Folder { .. } => (FileType::Directory, FOLDER_MODE, 2),
      NodeKind::File { .. } | NodeKind::Link { .. } => (FileType::RegularFile, FILE_MODE, 1),
    };
    let size = node.size();
    let modified = unix_time(node.modified_unix);
    FileAttr {
      ino: INodeNo(node.inode),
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
}

impl Filesystem for DriveFs {
  fn lookup(&self, _request: &Request, parent: INodeNo, name: &OsStr, reply: ReplyEntry) {
    let tree = self.tree.current();
    // Every name in the tree is UTF-8, so a name that is not cannot exist.
    match name.to_str().and_then(|name| tree.lookup(parent.0, name)) {
      Some(node) => reply.entry(&ATTRIBUTE_TTL, &self.attributes(node), Generation(0)),
      None => reply.error(Errno::ENOENT),
    }
  }

  fn getattr(&self, _request: &Request, inode: INodeNo, _: Option<FileHandle>, reply: ReplyAttr) {
    match self.tree.current().node(inode.0) {
      Some(node) => reply.attr(&ATTRIBUTE_TTL, &self.attributes(node)),
      None => reply.error(Errno::ENOENT),
    }
  }

  fn open(&self, _request: &Request, inode: INodeNo, flags: OpenFlags, _: bool, reply: ReplyOpen) {
    // The mount is read-only; the kernel already refuses writes, this is the
    // same answer for any request that gets through.
    if flags.acc_mode() != OpenAccMode::O_RDONLY {
      reply.error(Errno::EROFS);
      return;
    }
    match self.tree.current().node(inode.0).map(|node| &node.kind) {
      Some(NodeKind::File { .. } | NodeKind::Link { .. }) => {
        reply.opened(FileHandle(0), FopenFlags::empty());
      }
      Some(NodeKind::Folder { .. }) => reply.error(Errno::EISDIR),
      None => reply.error(Errno::ENOENT),
    }
  }

  #[allow(clippy::too_many_arguments)] // Signature fixed by the fuser trait.
  fn read(
    &self,
    _request: &Request,
    inode: INodeNo,
    _: FileHandle,
    offset: u64,
    size: u32,
    _: OpenFlags,
    _: Option<LockOwner>,
    reply: ReplyData,
  ) {
    let tree = self.tree.current();
    let Some(node) = tree.node(inode.0) else {
      reply.error(Errno::ENOENT);
      return;
    };
    match &node.kind {
      NodeKind::File {
        id,
        size: file_size,
        revision,
      } => {
        // FUSE runs this on one of the session's worker threads, so a slow
        // download only holds this request.
        match self
          .reader
          .read(id, revision, *file_size, offset, u64::from(size))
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

  fn opendir(&self, _request: &Request, inode: INodeNo, _: OpenFlags, reply: ReplyOpen) {
    match self.tree.current().node(inode.0).map(|node| &node.kind) {
      Some(NodeKind::Folder { .. }) => reply.opened(FileHandle(0), FopenFlags::empty()),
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
      (folder.inode, FileType::Directory, "."),
      (folder.parent, FileType::Directory, ".."),
    ];
    let children = tree.children(folder.inode).map(|child| {
      let kind = match child.kind {
        NodeKind::Folder { .. } => FileType::Directory,
        _ => FileType::RegularFile,
      };
      (child.inode, kind, child.name.as_str())
    });
    // The offset of an entry is its position plus one: the kernel passes back
    // the offset of the last entry it received to continue after it.
    for (position, (child_inode, kind, name)) in special
      .into_iter()
      .chain(children)
      .enumerate()
      .skip(usize::try_from(offset).unwrap_or(usize::MAX))
    {
      if reply.add(INodeNo(child_inode), position as u64 + 1, kind, name) {
        break;
      }
    }
    reply.ok();
  }

  /// Called on every close(); a read-only file has nothing to write back.
  fn flush(&self, _request: &Request, _: INodeNo, _: FileHandle, _: LockOwner, reply: ReplyEmpty) {
    reply.ok();
  }

  fn statfs(&self, _request: &Request, _: INodeNo, reply: ReplyStatfs) {
    let files = self.tree.current().len() as u64;
    reply.statfs(
      0,
      0,
      0,
      files,
      0,
      PREFERRED_BLOCK_SIZE,
      MAXIMUM_NAME_LENGTH,
      PREFERRED_BLOCK_SIZE,
    );
  }
}

fn unix_time(seconds: i64) -> SystemTime {
  match u64::try_from(seconds) {
    Ok(seconds) => UNIX_EPOCH + Duration::from_secs(seconds),
    Err(_) => UNIX_EPOCH,
  }
}
