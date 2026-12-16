//! Remote file model shared by providers, the index and the filesystem.

use serde::{Deserialize, Serialize};

/// Stable identifier the provider gives a file or folder.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RemoteId(pub String);

impl RemoteId {
  pub fn as_str(&self) -> &str {
    &self.0
  }
}

impl From<&str> for RemoteId {
  fn from(value: &str) -> Self {
    Self(value.to_owned())
  }
}

/// What a remote entry is, with the data each kind needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum EntryKind {
  Folder,
  /// Downloadable file. `revision` changes whenever the content changes, so
  /// cached blocks of an older revision are never served.
  File {
    size: u64,
    revision: String,
  },
  /// Provider-native document without downloadable bytes (Google Docs,
  /// Sheets…). Exposed as a desktop link that opens `url`.
  Link {
    url: String,
  },
}

/// One file or folder as the provider reports it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteEntry {
  pub id: RemoteId,
  pub name: String,
  pub parent: Option<RemoteId>,
  pub kind: EntryKind,
  /// Last modification, in seconds since the Unix epoch.
  pub modified_unix: i64,
}

/// One entry of a change feed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
  /// The entry was created, renamed, moved or modified.
  Upsert(RemoteEntry),
  /// The entry was deleted, trashed or is no longer visible to the account.
  Removed(RemoteId),
}

/// Changes since a page token, and the token to ask from next time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeBatch {
  pub changes: Vec<Change>,
  pub next_token: String,
}
