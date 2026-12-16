//! Contract between the daemon and a cloud storage provider.
//!
//! Google Drive is the first implementation. The index, the cache and the
//! filesystem only see these traits, which keeps them testable with an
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
  /// The account has no storage left for the upload.
  #[error("the account storage is full")]
  QuotaExceeded,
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

/// Where the content of an upload goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UploadTarget {
  /// A new file called `name` in the folder `parent`.
  New { parent: RemoteId, name: String },
  /// New content for the existing file `id`.
  Replace { id: RemoteId },
}

/// A resumable upload that the provider accepted; the value is the session address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UploadSession(pub String);

/// Metadata changes of one entry. Fields left `None` keep their value.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MetadataChange {
  pub name: Option<String>,
  /// Moves the entry from the first folder to the second.
  pub parent: Option<(RemoteId, RemoteId)>,
  /// Modification time, in seconds since the Unix epoch.
  pub modified_unix: Option<i64>,
}

/// Storage of the account, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StorageQuota {
  pub used: u64,
  /// `None` for accounts without a limit.
  pub limit: Option<u64>,
}

/// Changes to the drive of the account.
///
/// Kept apart from [`CloudProvider`]: an account signed in without write
/// permission has no writer, and read-only code never needs one.
pub trait CloudWriter: Send + Sync {
  fn create_folder(&self, parent: &RemoteId, name: &str) -> Result<RemoteEntry, ProviderError>;

  /// Opens a resumable upload. `modified_unix` becomes the file's modification time.
  fn start_upload(
    &self,
    target: &UploadTarget,
    modified_unix: Option<i64>,
  ) -> Result<UploadSession, ProviderError>;

  /// Sends `data`, which starts at byte `offset` of the file. With `total`,
  /// `data` is the last part and the finished file is returned.
  ///
  /// Every part but the last must be a multiple of [`UPLOAD_PART_ALIGNMENT`] bytes.
  fn upload_part(
    &self,
    session: &UploadSession,
    offset: u64,
    data: &[u8],
    total: Option<u64>,
  ) -> Result<Option<RemoteEntry>, ProviderError>;

  /// Abandons an upload; the file stays as it was.
  fn cancel_upload(&self, session: &UploadSession);

  fn update(&self, id: &RemoteId, change: &MetadataChange) -> Result<RemoteEntry, ProviderError>;

  /// Moves the entry to the trash, where the user can still restore it.
  fn trash(&self, id: &RemoteId) -> Result<(), ProviderError>;

  fn quota(&self) -> Result<StorageQuota, ProviderError>;
}

/// Size unit of resumable upload parts (256 KiB, as Google Drive requires).
pub const UPLOAD_PART_ALIGNMENT: u64 = 256 * 1024;
