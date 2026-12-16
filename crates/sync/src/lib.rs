//! Remote file index of ARGVUS Connect.
//!
//! The [`Catalog`] is the master copy of what the provider reported. Each time
//! it changes, it builds a new immutable [`Tree`] with stable inode numbers and
//! file names that are valid on Linux. The filesystem reads the current tree
//! through a [`TreeHandle`]; the [`Synchronizer`] swaps in a new one after each
//! change batch, so readers never wait on network or disk work.

mod catalog;
mod names;
mod snapshot;
mod synchronizer;
mod tree;

pub use catalog::Catalog;
pub use names::LINK_EXTENSION;
pub use synchronizer::{LoadOrigin, LocalChanges, SyncError, Synchronizer};
pub use tree::{Node, NodeKind, ROOT_INODE, Tree, TreeHandle};
