//! On-disk snapshot of the catalog and the change-feed position.
//!
//! With a snapshot, a restart only asks the provider for the changes since the
//! saved token instead of listing the whole drive again.

use crate::catalog::Catalog;
use argvus_connect_core::atomic;
use argvus_connect_core::model::{RemoteEntry, RemoteId};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io;
use std::path::Path;

/// Bumped when the format changes; other versions are ignored and rebuilt.
const SNAPSHOT_VERSION: u32 = 1;

#[derive(Debug, Serialize, Deserialize)]
struct SnapshotFile {
  version: u32,
  /// Account that produced the snapshot. A different account starts from scratch.
  account: String,
  root_id: RemoteId,
  page_token: String,
  entries: Vec<RemoteEntry>,
  inodes: Vec<(RemoteId, u64)>,
}

pub(crate) struct Snapshot {
  pub catalog: Catalog,
  pub page_token: String,
}

/// Reads the snapshot of `account`. Missing, unreadable, outdated or foreign
/// snapshots all mean "no snapshot": the caller lists the drive again.
pub(crate) fn load(path: &Path, account: &str) -> Option<Snapshot> {
  let contents = match std::fs::read(path) {
    Ok(contents) => contents,
    Err(error) => {
      if error.kind() != io::ErrorKind::NotFound {
        log::warn!("ignoring index snapshot {}: {error}", path.display());
      }
      return None;
    }
  };
  let file: SnapshotFile = match serde_json::from_slice(&contents) {
    Ok(file) => file,
    Err(error) => {
      log::warn!(
        "ignoring malformed index snapshot {}: {error}",
        path.display()
      );
      return None;
    }
  };
  if file.version != SNAPSHOT_VERSION || file.account != account {
    return None;
  }
  let inodes: HashMap<RemoteId, u64> = file.inodes.into_iter().collect();
  Some(Snapshot {
    catalog: Catalog::restore(file.root_id, file.entries, inodes),
    page_token: file.page_token,
  })
}

pub(crate) fn save(
  path: &Path,
  account: &str,
  catalog: &Catalog,
  page_token: &str,
) -> io::Result<()> {
  let file = SnapshotFile {
    version: SNAPSHOT_VERSION,
    account: account.to_owned(),
    root_id: catalog.root_id().clone(),
    page_token: page_token.to_owned(),
    entries: catalog.entries().cloned().collect(),
    inodes: catalog
      .inodes()
      .iter()
      .map(|(id, inode)| (id.clone(), *inode))
      .collect(),
  };
  let contents = serde_json::to_vec(&file).map_err(io::Error::other)?;
  atomic::write(path, &contents, atomic::PRIVATE_FILE_MODE)
}
