//! Immutable directory tree served by the filesystem.

use argvus_connect_core::model::RemoteId;
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, PoisonError, RwLock};

/// Inode of the mount root, as FUSE requires.
pub const ROOT_INODE: u64 = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeKind {
  /// Children by file name, sorted so directory listings are stable.
  Folder {
    children: BTreeMap<String, u64>,
  },
  File {
    size: u64,
    revision: String,
  },
  /// A desktop link generated locally; `content` is the whole file.
  Link {
    content: Arc<str>,
  },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
  pub inode: u64,
  /// The provider's ID of the entry; the root folder has the drive root's ID.
  pub id: RemoteId,
  pub parent: u64,
  pub name: String,
  pub kind: NodeKind,
  pub modified_unix: i64,
}

impl Node {
  pub fn size(&self) -> u64 {
    match &self.kind {
      NodeKind::Folder { .. } => 0,
      NodeKind::File { size, .. } => *size,
      NodeKind::Link { content } => content.len() as u64,
    }
  }
}

/// One consistent view of the drive.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tree {
  nodes: HashMap<u64, Node>,
}

impl Tree {
  pub(crate) fn from_nodes(nodes: HashMap<u64, Node>) -> Self {
    Self { nodes }
  }

  pub fn node(&self, inode: u64) -> Option<&Node> {
    self.nodes.get(&inode)
  }

  /// The child called `name` of the folder `parent`.
  pub fn lookup(&self, parent: u64, name: &str) -> Option<&Node> {
    match &self.node(parent)?.kind {
      NodeKind::Folder { children } => children.get(name).and_then(|inode| self.node(*inode)),
      _ => None,
    }
  }

  /// Children of `folder` in name order; empty for anything that is not a folder.
  pub fn children(&self, folder: u64) -> impl Iterator<Item = &Node> {
    let children = match self.node(folder).map(|node| &node.kind) {
      Some(NodeKind::Folder { children }) => Some(children),
      _ => None,
    };
    children
      .into_iter()
      .flat_map(|children| children.values())
      .filter_map(|inode| self.node(*inode))
  }

  /// Number of entries, the root included.
  pub fn len(&self) -> usize {
    self.nodes.len()
  }

  pub fn is_empty(&self) -> bool {
    self.nodes.is_empty()
  }
}

/// Shared pointer to the current tree.
///
/// Readers take a cheap `Arc` clone and keep a consistent view while the
/// synchronizer replaces the tree; the lock is held only for the pointer swap.
#[derive(Debug, Clone, Default)]
pub struct TreeHandle {
  current: Arc<RwLock<Arc<Tree>>>,
}

impl TreeHandle {
  pub fn current(&self) -> Arc<Tree> {
    Arc::clone(&self.current.read().unwrap_or_else(PoisonError::into_inner))
  }

  pub fn replace(&self, tree: Tree) {
    *self.current.write().unwrap_or_else(PoisonError::into_inner) = Arc::new(tree);
  }
}
