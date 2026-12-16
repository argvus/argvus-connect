//! Refresh token storage in the Secret Service keyring.
//!
//! The refresh token gives lasting access to the drive, so it is never written
//! to a plain file: it goes to the keyring of the session (gnome-keyring,
//! KeePassXC or any `org.freedesktop.secrets` provider). The account e-mail is
//! kept as an item attribute so the status can show it without unlocking.

use secret_service::EncryptionType;
use secret_service::blocking::SecretService;
use std::collections::HashMap;

const ATTRIBUTE_APPLICATION: &str = "application";
const ATTRIBUTE_PROVIDER: &str = "provider";
const ATTRIBUTE_ACCOUNT: &str = "account";
/// Permission granted at sign-in. Items saved before writing existed have no
/// such attribute: they hold a read-only sign-in.
const ATTRIBUTE_ACCESS: &str = "access";
const ACCESS_READ_WRITE: &str = "read-write";
const ACCESS_READ_ONLY: &str = "read-only";
const APPLICATION: &str = argvus_connect_core::APPLICATION_ID;
const PROVIDER: &str = "google-drive";
const ITEM_LABEL: &str = "ARGVUS Connect: Google Drive";
const CONTENT_TYPE: &str = "text/plain";

#[derive(Debug, thiserror::Error)]
pub enum SecretError {
  /// No Secret Service provider runs in the session.
  #[error("no Secret Service provider is running")]
  Unavailable,
  /// The keyring is locked and the user dismissed the unlock prompt.
  #[error("the keyring stayed locked")]
  Locked,
  #[error("Secret Service error: {0}")]
  Failed(String),
}

impl From<secret_service::Error> for SecretError {
  fn from(error: secret_service::Error) -> Self {
    match error {
      secret_service::Error::Unavailable => Self::Unavailable,
      secret_service::Error::Locked
      | secret_service::Error::Prompt
      | secret_service::Error::PromptDisconnected => Self::Locked,
      // A session bus without any provider fails at connect time with a D-Bus error.
      secret_service::Error::Zbus(zbus::Error::MethodError(name, _, _))
        if name.as_str() == "org.freedesktop.DBus.Error.ServiceUnknown" =>
      {
        Self::Unavailable
      }
      other => Self::Failed(other.to_string()),
    }
  }
}

/// The signed-in account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredAccount {
  pub email: String,
  pub refresh_token: String,
  /// Whether the sign-in allows changing the drive.
  pub writable: bool,
}

/// Where the refresh token lives. The daemon uses [`SecretServiceStore`];
/// tests use an in-memory store.
pub trait SecretStore: Send + Sync {
  fn load(&self) -> Result<Option<StoredAccount>, SecretError>;
  fn save(&self, account: &StoredAccount) -> Result<(), SecretError>;
  fn delete(&self) -> Result<(), SecretError>;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct SecretServiceStore;

fn search_attributes() -> HashMap<&'static str, &'static str> {
  HashMap::from([
    (ATTRIBUTE_APPLICATION, APPLICATION),
    (ATTRIBUTE_PROVIDER, PROVIDER),
  ])
}

impl SecretStore for SecretServiceStore {
  fn load(&self) -> Result<Option<StoredAccount>, SecretError> {
    let service = SecretService::connect(EncryptionType::Dh)?;
    let found = service.search_items(search_attributes())?;
    let Some(item) = found.unlocked.into_iter().chain(found.locked).next() else {
      return Ok(None);
    };
    item.ensure_unlocked()?;
    let mut attributes = item.get_attributes()?;
    let email = attributes.remove(ATTRIBUTE_ACCOUNT).unwrap_or_default();
    let writable = attributes.get(ATTRIBUTE_ACCESS).map(String::as_str) == Some(ACCESS_READ_WRITE);
    let refresh_token = String::from_utf8(item.get_secret()?)
      .map_err(|_| SecretError::Failed("the stored token is not UTF-8".to_owned()))?;
    Ok(Some(StoredAccount {
      email,
      refresh_token,
      writable,
    }))
  }

  fn save(&self, account: &StoredAccount) -> Result<(), SecretError> {
    // One account at a time: remove any earlier item before storing the new one.
    self.delete()?;
    let service = SecretService::connect(EncryptionType::Dh)?;
    let collection = match service.get_default_collection() {
      Ok(collection) => collection,
      Err(_) => service.get_any_collection()?,
    };
    collection.ensure_unlocked()?;
    let mut attributes = search_attributes();
    attributes.insert(ATTRIBUTE_ACCOUNT, &account.email);
    attributes.insert(
      ATTRIBUTE_ACCESS,
      if account.writable {
        ACCESS_READ_WRITE
      } else {
        ACCESS_READ_ONLY
      },
    );
    collection.create_item(
      ITEM_LABEL,
      attributes,
      account.refresh_token.as_bytes(),
      true,
      CONTENT_TYPE,
    )?;
    Ok(())
  }

  fn delete(&self) -> Result<(), SecretError> {
    let service = SecretService::connect(EncryptionType::Dh)?;
    let found = service.search_items(search_attributes())?;
    for item in found.unlocked.iter().chain(&found.locked) {
      item.delete()?;
    }
    Ok(())
  }
}
