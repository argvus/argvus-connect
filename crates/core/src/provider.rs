//! Contract between the daemon and a cloud storage provider.
//!
//! Google Drive is the first implementation. The index, the cache and the
//! filesystem only see this trait, which keeps them testable with an
//! in-memory provider and leaves room for other providers.

use crate::model::{ChangeBatch, RemoteEntry, RemoteId};

#[derive(Debug, Clone, thiserror::Error, PartialEq, Eq)]
pub enum ProviderError {
  /// The account authorization is missing, expired or revoked.
  #[error("the account authorization was rejected")]
  Unauthorized,
  #[error("{0} does not exist")]
  NotFound(String),
  /// The provider asked to slow down, and retrying did not help.
  #[error("the provider limits requests; try again later")]
  RateLimited,
  #[error("network failure: {0}")]
  Network(String),
  /// The provider answered something this release does not understand.
  #[error("unexpected provider response: {0}")]
  Protocol(String),
}

/// Read-only access to one account of a cloud storage provider.
pub trait CloudProvider: Send + Sync {
  /// The account name shown to the user (an e-mail address for Google).
  fn account_name(&self) -> Result<String, ProviderError>;

  /// ID of the folder that becomes the root of the mount.
  fn root_id(&self) -> Result<RemoteId, ProviderError>;

  /// Every visible entry. Called once, when no index snapshot exists.
  fn list_all(&self) -> Result<Vec<RemoteEntry>, ProviderError>;

  /// Token that marks "now" in the change feed.
  fn start_change_token(&self) -> Result<String, ProviderError>;

  /// Changes since `token`.
  fn changes_since(&self, token: &str) -> Result<ChangeBatch, ProviderError>;

  /// Up to `length` bytes of the file `id`, starting at `offset`.
  fn read_range(&self, id: &RemoteId, offset: u64, length: u64) -> Result<Vec<u8>, ProviderError>;
}
